//! 🧵️ Retains cancellable outline stroke, path offset, Boolean flattening and text measuring until one undoable edit is ready.
use semio_s_artifact_draw_drawing_editor_interaction::DrawingApp;
use crate::{DrawingCommand, RegionCommandSource, DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_REGION_PUBLICATION_CONTRACTS, DRAWING_REGION_TOOL_IDS};
use semio_framework::Fault;
use semio_framework_value::{retirement::controlled::ControlledRetirement, retained_clone::RetainedCloneProgress, ValueError};
use semio_plugin::component::Emit;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::AppOperationContext;
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::paths::{create, delete, fresh_identity, path_layer, placed};
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN, DRAWING_POINT_DOMAIN};
use semio_s_artifact_draw_drawing_editor_tool::{interaction_select_effect, DrawingSession};
use semio_s_artifact_draw_drawing_geometry::fitting::{assemble_rings, fit_span, ring_spans, RingSpan};
use semio_s_artifact_draw_drawing_geometry::{contours, inverse, layer_to_path_segments, multiply, transform_path_by_matrix};
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::stroke::StrokeJoin;
use semio_s_artifact_draw_drawing_model::{drawing_layer_is_locked, find_drawing_layer, find_drawing_layer_location, flatten_drawing_layers, layer_base, selected_drawing_layers, DrawingLayerNode, FillStyle, PathSegment, DRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use crate::glyph_outline;
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_draw_drawing_editor_commands::{artboard, edit_selection};
use semio_s_artifact_draw_drawing_editor_commands::{offset_path::OffsetPath, preview_path_operation::PreviewPathOperation};
use semio_s_artifact_draw_drawing_editor_tool::region_preview::{self, PreviewRequest};
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene, SceneUnit};
use semio_s_artifact_draw_drawing_scene::text::{DocumentTextJob, DocumentTextProgress};
use semio_s_artifact_draw_drawing_scene_paint::region_operations::{BooleanOperation, RegionJob, RegionNode, RegionOperand, RegionRequest};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🧽️erase/🦀️.rs"]
mod erase;
#[path = "📉️simplify/🦀️.rs"]
mod simplify;

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
/// ⛽️ Work units one worker step may spend: a step runs units of its jobs until its deadline or grant ends, long before this quantum.
const WORK_UNITS: u64 = 1 << 16;
/// 🤝️ The one execution contract of the path operations, shared by the factory and its proof.
pub const CONTRACT: semio_framework::ToolExecutionContract = semio_framework::ToolExecutionContract::resumable(65536, 4096, WORK_UNITS, 262144, 7500, 64, 1);
const MAX_TARGETS: usize = 64;
const MAX_SEGMENTS: usize = 65_536;
/// 📏️ Largest distance, in drawing units, between a curve and the polyline a region kernel flattens it to.
pub const FLATTEN_TOLERANCE: f64 = 0.02;
/// 📏️ Fitting tolerance in drawing units; with [`FLATTEN_TOLERANCE`] and the measured factor 1.5 a result stays within 0.1 of the true curve.
pub const FIT_TOLERANCE: f64 = 0.05;

/// 🌍️ Parent and world matrices of a layer, regardless of its lock and visibility.
fn matrices(document: &DrawingSnapshot, id: &str) -> Result<([f64; 6], [f64; 6]), Fault> {
    let missing = || Fault::from("drawing.selection.a-selected-layer-no-longer-exists");
    let mut chain = Vec::new();
    let mut current = Some(id.to_string());
    while let Some(id) = current {
        chain.push(drawing_transform_to_matrix(&layer_base(find_drawing_layer(document, &id).ok_or_else(missing)?).transform));
        current = find_drawing_layer_location(document, &id).and_then(|location| location.parent_id).map(|id| id.to_string());
        if chain.len() > 64 { return Err(Fault::from("drawing.layer.layer-nesting-is-too-deep")); }
    }
    let parent = chain.iter().skip(1).rev().fold(IDENTITY, |matrix, local| multiply(matrix, *local));
    Ok((parent, multiply(parent, chain[0])))
}

fn scale_of(matrix: [f64; 6]) -> f64 {
    matrix[0].hypot(matrix[1]).max(matrix[2].hypot(matrix[3])).max(1e-6)
}

/// 🪞️ The fitting tolerance in the coordinates `command` receives its result contours in.
fn fit_tolerance(document: &DrawingSnapshot, command: &DrawingCommand, id: &str) -> Result<f64, Fault> {
    let (parent, world) = matrices(document, id)?;
    Ok(match command {
        DrawingCommand::OutlineStroke(_) => FIT_TOLERANCE / scale_of(world),
        DrawingCommand::FlattenBoolean(_) => FIT_TOLERANCE / scale_of(parent),
        _ => FIT_TOLERANCE,
    })
}

fn path_segments(layer: &DrawingLayerNode) -> Result<Vec<PathSegment>, Fault> {
    if !matches!(layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)) { return Err(Fault::from("drawing.path.shapes-or-paths")); }
    let segments = layer_to_path_segments(layer);
    if segments.is_empty() || segments.len() > MAX_SEGMENTS { return Err(Fault::from("drawing.path.the-layer-has-no-usable-path-geometry")); }
    Ok(segments)
}

fn boolean_operation(name: &str) -> Result<BooleanOperation, Fault> {
    Ok(match name {
        "union" => BooleanOperation::Union,
        "difference" => BooleanOperation::Difference,
        "intersection" => BooleanOperation::Intersection,
        "xor" => BooleanOperation::Xor,
        _ => return Err(Fault::from("drawing.boolean.the-boolean-operation-is-unknown")),
    })
}

struct Flattening<'a> {
    document: &'a DrawingSnapshot,
    into: [f64; 6],
    nodes: Vec<RegionNode>,
    visited: usize,
}

impl Flattening<'_> {
    fn node(&mut self, layer: &DrawingLayerNode, correction: [f64; 6], depth: usize) -> Result<Option<usize>, Fault> {
        let id = layer_base(layer).id.to_string_owner();
        let (operation, children, correction) = match layer {
            DrawingLayerNode::Boolean(boolean) => {
                let operation = boolean_operation(&boolean.operation.to_string_owner())?;
                let (parent, world) = matrices(self.document, &id)?;
                let own = if depth == 0 { IDENTITY } else { multiply(world, inverse(parent).ok_or_else(|| Fault::from("drawing.transform.a-boolean-layer-has-a-singular-transform"))?) };
                let mut children = Vec::new();
                for child in boolean.children.iter() {
                    children.push(find_drawing_layer(self.document, &child.to_string_owner()).ok_or_else(|| Fault::from("drawing.boolean.operands-gone"))?);
                }
                (operation, children, multiply(correction, own))
            }
            DrawingLayerNode::Group(group) => (BooleanOperation::Union, group.children.iter().filter(|child| layer_base(child).visible).collect::<Vec<_>>(), correction),
            _ => return Err(Fault::from("drawing.boolean.flatten-kind")),
        };
        self.operands(operation, children, correction, depth)
    }

    fn operands(&mut self, operation: BooleanOperation, children: Vec<&DrawingLayerNode>, correction: [f64; 6], depth: usize) -> Result<Option<usize>, Fault> {
        if depth > 32 { return Err(Fault::from("drawing.layer.boolean-nesting-is-too-deep")); }
        let mut operands = Vec::new();
        for child in children {
            self.visited += 1;
            if self.visited > 1024 { return Err(Fault::from("drawing.boolean.operands-many")); }
            if matches!(child, DrawingLayerNode::Group(_) | DrawingLayerNode::Boolean(_)) {
                if let Some(index) = self.node(child, correction, depth + 1)? { operands.push(RegionOperand::Node(index)); }
                continue;
            }
            let (_, world) = matrices(self.document, &layer_base(child).id.to_string_owner())?;
            operands.push(RegionOperand::Path { segments: path_segments(child)?, transform: multiply(self.into, multiply(correction, world)), fill_rule: layer_base(child).attributes.fill_rule.clone() });
        }
        if operands.is_empty() { return Ok(None); }
        self.nodes.push(RegionNode { operation, operands });
        Ok(Some(self.nodes.len() - 1))
    }
}

fn segment_count(request: &RegionRequest) -> usize {
    match request {
        RegionRequest::Outline { segments, .. } | RegionRequest::Offset { segments, .. } => segments.len(),
        RegionRequest::Resolve { nodes, .. } => nodes.iter().flat_map(|node| &node.operands).map(|operand| match operand { RegionOperand::Path { segments, .. } => segments.len(), RegionOperand::Node(_) => 0 }).sum(),
    }
}

/// 🎯️ The region one selected layer asks for under `command`.
pub fn request(document: &DrawingSnapshot, command: &DrawingCommand, id: &str) -> Result<RegionRequest, Fault> {
    let source = placed(document, id)?;
    match command {
        DrawingCommand::OutlineStroke(_) => {
            let stroke = layer_base(source.layer).attributes.stroke.as_ref().filter(|stroke| stroke.width > 0.0).ok_or_else(|| Fault::from("drawing.path.stroke-required"))?;
            Ok(RegionRequest::Outline { segments: path_segments(source.layer)?, transform: source.world, fill_rule: layer_base(source.layer).attributes.fill_rule.clone(), stroke: stroke.clone(), flatness: FLATTEN_TOLERANCE })
        }
        DrawingCommand::OffsetPath(payload) => {
            if !payload.distance.is_finite() || payload.distance == 0.0 || payload.distance.abs() > 1e6 { return Err(Fault::from("drawing.input.distance")); }
            let segments = transform_path_by_matrix(&path_segments(source.layer)?, source.world);
            let closed = contours::closedness(&segments).map_err(Fault::from)?.ok_or_else(|| Fault::from("drawing.path.offset-mixed"))?;
            if !closed && payload.distance < 0.0 { return Err(Fault::from("drawing.path.offset-open")); }
            let join = StrokeJoin::parse(&payload.join).map_err(Fault::from)?;
            Ok(RegionRequest::Offset { segments, fill_rule: layer_base(source.layer).attributes.fill_rule.clone(), closed, distance: payload.distance, join, flatness: FLATTEN_TOLERANCE })
        }
        DrawingCommand::FlattenBoolean(_) => {
            if !matches!(source.layer, DrawingLayerNode::Boolean(_)) { return Err(Fault::from("drawing.boolean.flatten-selection")); }
            let into = inverse(source.parent).ok_or_else(|| Fault::from("drawing.transform.a-group-has-a-singular-transform"))?;
            let mut flattening = Flattening { document, into, nodes: Vec::new(), visited: 0 };
            flattening.node(source.layer, IDENTITY, 0)?;
            Ok(RegionRequest::Resolve { nodes: flattening.nodes, flatness: (FLATTEN_TOLERANCE / scale_of(source.parent)).max(1e-4) })
        }
        _ => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-command-required")),
    }
}

/// 👻️ The preview `payload` asks for, keeping the distance and corners of the preview it replaces.
pub fn preview_request(payload: &PreviewPathOperation, previous: Option<PreviewRequest>, ids: Vec<String>) -> PreviewRequest {
    let distance = payload.distance.or_else(|| previous.as_ref().map(|previous| previous.distance)).unwrap_or(10.0);
    let join = payload.join.clone().or_else(|| previous.map(|previous| previous.join)).unwrap_or_else(|| "miter".to_owned());
    PreviewRequest { operation: payload.operation.clone(), ids, distance, join }
}

/// 🗺️ The regions a preview computes, all in drawing coordinates.
pub fn preview_regions(document: &DrawingSnapshot, preview: &PreviewRequest) -> Result<Vec<RegionRequest>, Fault> {
    if preview.operation == "offset" {
        let payload = OffsetPath { distance: preview.distance, join: preview.join.clone(), ids: preview.ids.clone() };
        let command = DrawingCommand::OffsetPath(&payload);
        return preview.ids.iter().map(|id| request(document, &command, id)).collect();
    }
    let operation = boolean_operation(&preview.operation)?;
    if preview.ids.len() < 2 { return Err(Fault::from("drawing.selection.select-at-least-two-layers")); }
    let mut layers = preview.ids.iter().map(|id| find_drawing_layer(document, id).ok_or_else(|| Fault::from("drawing.selection.a-layer-no-longer-exists"))).collect::<Result<Vec<_>, _>>()?;
    layers.retain(|layer| semio_s_artifact_draw_drawing_geometry::boolean_operand(layer));
    if layers.len() < 2 { return Err(Fault::from("drawing.boolean.two-shapes-needed")); }
    let mut flattening = Flattening { document, into: IDENTITY, nodes: Vec::new(), visited: 0 };
    flattening.operands(operation, layers, IDENTITY, 0)?;
    Ok(vec![RegionRequest::Resolve { nodes: flattening.nodes, flatness: FLATTEN_TOLERANCE }])
}

/// 🪜️ Sibling order per parent, replayed while mutations are planned so every insert index stays exact.
struct Order<'a> {
    document: &'a DrawingSnapshot,
    siblings: BTreeMap<Option<String>, Vec<String>>,
}

impl Order<'_> {
    fn of(&mut self, parent: &Option<String>) -> &mut Vec<String> {
        let document = self.document;
        self.siblings.entry(parent.clone()).or_insert_with(|| {
            let layers = match parent.as_deref().and_then(|id| find_drawing_layer(document, id)) {
                Some(DrawingLayerNode::Group(group)) => &group.children,
                _ => &document.layers,
            };
            layers.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect()
        })
    }

    fn remove(&mut self, parent: &Option<String>, id: &str, mutations: &mut Vec<DrawingMutation>) -> usize {
        let siblings = self.of(parent);
        let index = siblings.iter().position(|sibling| sibling == id).unwrap_or(siblings.len());
        if index < siblings.len() { siblings.remove(index); }
        mutations.push(delete(id));
        index
    }

    fn insert(&mut self, parent: &Option<String>, index: usize, layer: DrawingLayerNode, mutations: &mut Vec<DrawingMutation>) {
        let siblings = self.of(parent);
        let index = index.min(siblings.len());
        siblings.insert(index, layer_base(&layer).id.to_string_owner());
        mutations.push(create(parent.as_deref(), index, layer));
    }
}

/// 🧾️ Publishes every finished region of one command as one edit and the layers to select afterwards.
pub fn publish(document: &DrawingSnapshot, command: &DrawingCommand, ids: &[String], results: &[Vec<PathSegment>], admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let mut order = Order { document, siblings: BTreeMap::new() };
    let (mut mutations, mut selection) = (Vec::new(), Vec::new());
    let mut operands = BTreeSet::new();
    for (ordinal, (id, fitted)) in ids.iter().zip(results).enumerate() {
        let source = placed(document, id)?;
        let parent = source.parent_id.clone();
        let mut base = layer_base(source.layer).clone();
        let empty = || Fault::from("drawing.path.nothing-remains");
        match command {
            DrawingCommand::OutlineStroke(_) => {
                if fitted.is_empty() { return Err(empty()); }
                let segments = fitted.clone();
                let stroke = base.attributes.stroke.as_ref().ok_or_else(|| Fault::from("drawing.eraser.stroke-gone"))?;
                let paint = stroke.paint.clone().unwrap_or(FillStyle::Solid { color: stroke.color });
                let filled = base.attributes.fill.is_some();
                let mut outline = base.clone();
                outline.attributes.fill = Some(paint);
                outline.attributes.stroke = None;
                outline.attributes.fill_rule = FillRule::Nonzero;
                let index = order.remove(&parent, id, &mut mutations);
                if filled {
                    base.attributes.stroke = None;
                    let mut below = source.layer.clone();
                    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut below).attributes = base.attributes.clone();
                    order.insert(&parent, index, below, &mut mutations);
                    outline.id = fresh_identity(document, id, ordinal, admission, control)?.into_key();
                    selection.push(outline.id.to_string_owner());
                    order.insert(&parent, index + 1, path_layer(outline, segments), &mut mutations);
                } else {
                    selection.push(id.clone());
                    order.insert(&parent, index, path_layer(outline, segments), &mut mutations);
                }
            }
            DrawingCommand::OffsetPath(_) => {
                let into = inverse(source.world).ok_or_else(|| Fault::from("drawing.transform.the-layer-has-a-singular-transform"))?;
                if fitted.is_empty() { return Err(empty()); }
                let segments = transform_path_by_matrix(fitted, into);
                base.id = fresh_identity(document, id, ordinal, admission, control)?.into_key();
                base.attributes.fill_rule = FillRule::Evenodd;
                selection.push(base.id.to_string_owner());
                let siblings = order.of(&parent);
                let index = siblings.iter().position(|sibling| sibling == id).map_or(siblings.len(), |index| index + 1);
                order.insert(&parent, index, path_layer(base, segments), &mut mutations);
            }
            DrawingCommand::FlattenBoolean(_) => {
                if fitted.is_empty() { return Err(empty()); }
                let segments = fitted.clone();
                base.attributes.fill_rule = FillRule::Evenodd;
                collect_operands(document, source.layer, &mut operands, 0)?;
                let index = order.remove(&parent, id, &mut mutations);
                order.insert(&parent, index, path_layer(base, segments), &mut mutations);
                selection.push(id.clone());
            }
            _ => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-command-required")),
        }
    }
    let shared = shared_reachable(document, ids, &operands);
    for operand in operands.iter().filter(|operand| !shared.contains(*operand) && !ids.contains(*operand)) {
        let Some(location) = find_drawing_layer_location(document, operand) else { continue; };
        let parent = location.parent_id.map(|id| id.to_string());
        if parent.as_ref().is_some_and(|parent| operands.contains(parent)) { continue; }
        order.remove(&parent, operand, &mut mutations);
    }
    Ok((mutations, selection))
}

/// 🔗️ Preserves every nested operand reached by a surviving Boolean.
fn shared_reachable(document: &DrawingSnapshot, selected: &[String], operands: &BTreeSet<String>) -> BTreeSet<String> {
    let layers = flatten_drawing_layers(&document.layers);
    let booleans = layers.into_iter().filter_map(|layer| match layer {
        DrawingLayerNode::Boolean(boolean) => Some((boolean.base.id.to_string_owner(), boolean)),
        _ => None,
    }).collect::<BTreeMap<_, _>>();
    let mut shared = BTreeSet::new();
    let mut pending = Vec::new();
    for (id, boolean) in &booleans {
        if selected.contains(id) || operands.contains(id) { continue; }
        for child in boolean.children.iter() {
            let child = child.to_string_owner();
            if shared.insert(child.clone()) { pending.push(child); }
        }
    }
    while let Some(id) = pending.pop() {
        if selected.contains(&id) { continue; }
        if let Some(boolean) = booleans.get(&id) {
            for child in boolean.children.iter() {
                let child = child.to_string_owner();
                if shared.insert(child.clone()) { pending.push(child); }
            }
        }
    }
    shared
}

/// 🗑️ Every operand a flattened Boolean consumes, refusing locked ones.
fn collect_operands(document: &DrawingSnapshot, layer: &DrawingLayerNode, out: &mut BTreeSet<String>, depth: usize) -> Result<(), Fault> {
    let DrawingLayerNode::Boolean(boolean) = layer else { return Ok(()); };
    if depth > 32 { return Err(Fault::from("drawing.layer.boolean-nesting-is-too-deep")); }
    for child in boolean.children.iter().map(|child| child.to_string_owner()) {
        if drawing_layer_is_locked(document, &child) { return Err(Fault::from("drawing.boolean.operands-locked")); }
        if let Some(node) = find_drawing_layer(document, &child) { collect_operands(document, node, out, depth + 1)?; }
        out.insert(child);
    }
    Ok(())
}

fn selected_ids<A: DrawingApp>(payload: &[String], input: &ArtifactCommandInputs<'_, A>) -> Vec<String> {
    if payload.is_empty() { input.interaction.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default() } else { payload.to_vec() }
}

/// 🔤️ The text layers whose rectangles `command` reads: those under the arranged selection, or every visible one when fitting the artboard.
pub fn measured_texts(document: &DrawingSnapshot, command: &DrawingCommand, selected: &[String]) -> Vec<String> {
    let (mut layers, visible_only) = match command {
        DrawingCommand::EditSelection(payload) if payload.operation.ends_with("ToArtboard") && document.artboard.is_none() => (document.layers.iter().collect(), false),
        DrawingCommand::EditSelection(payload) if edit_selection::measures(&payload.operation) => (selected_drawing_layers(document, selected), false),
        DrawingCommand::FitArtboardToDrawing(_) => (document.layers.iter().collect(), true),
        DrawingCommand::SetArtboardSize(_) if document.artboard.is_none() => (document.layers.iter().collect(), false),
        _ => return Vec::new(),
    };
    let mut texts = BTreeSet::new();
    while let Some(layer) = layers.pop() {
        if visible_only && !layer_base(layer).visible { continue; }
        match layer {
            DrawingLayerNode::Text(_) => { texts.insert(layer_base(layer).id.to_string_owner()); }
            DrawingLayerNode::Group(group) => layers.extend(group.children.iter()),
            _ => {}
        }
    }
    texts.into_iter().collect()
}

/// 📏️ The exact rectangles of finished glyph jobs, keyed by layer.
fn measured(jobs: &[Step]) -> Result<BTreeMap<String, [f64; 4]>, Fault> {
    let mut rectangles = BTreeMap::new();
    for step in jobs {
        if let Step::Glyphs(job) = step { rectangles.extend(semio_s_artifact_draw_drawing_scene::view::text_rectangles(job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?)); }
    }
    Ok(rectangles)
}

/// 🏁️ The edit of an arrangement, a fit or any other selection operation once every text it reads is measured.
fn finish_selection<A: DrawingApp>(input: &ArtifactCommandInputs<'_, A>, command: &DrawingCommand, texts: &BTreeMap<String, [f64; 4]>, cancel: semio_framework_job::CancelToken) -> Result<(Emit<DrawingMutation, semio_plugin::NoConfigMutation>, u64), Fault> {
    let mut session = DrawingSession::new(crate::DRAWING_DEFAULT_UTILITY, &input.operation.authoring_seed);
    session.identity_cancel = Some(cancel);
    if let Some(view) = input.context.and_then(|context| context.view_state.as_deref()) { session.labels = semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>(view); }
    session.interaction.ids = selected_ids(&[], input);
    session.interaction.points = input.interaction.selection.get(DRAWING_POINT_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
    session.interaction.options = input.interaction.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
    let emit = match command {
        DrawingCommand::FitArtboardToDrawing(_) => Emit::mutations(artboard::plan_fit_measured(input.snapshot, texts)?),
        DrawingCommand::SetArtboardSize(payload) => Emit::mutations(artboard::plan_size_measured(input.snapshot, &payload.dimension, payload.value, texts)?),
        DrawingCommand::EditSelection(payload) if edit_selection::measures(&payload.operation) => {
            let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
            edit_selection::handle_measured(payload, &doc, &mut session, texts)?
        }
        DrawingCommand::EditSelection(payload) => {
            let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
            let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
            edit_selection::handle(payload, &doc, &cfg, &mut session)?
        }
        _ => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-command-required")),
    };
    Ok((emit, session.identity_checkpoints))
}

fn payload_ids<'a>(command: &'a DrawingCommand<'_>) -> Option<&'a [String]> {
    match command {
        DrawingCommand::EditSelection(payload) => Some(&payload.ids),
        DrawingCommand::FitArtboardToDrawing(_) | DrawingCommand::SetArtboardSize(_) => Some(&[]),
        DrawingCommand::OutlineStroke(payload) => Some(&payload.ids),
        DrawingCommand::OffsetPath(payload) => Some(&payload.ids),
        DrawingCommand::FlattenBoolean(payload) => Some(&payload.ids),
        DrawingCommand::ErasePaths(payload) => Some(&payload.ids),
        DrawingCommand::SimplifyPaths(payload) => Some(&payload.ids),
        DrawingCommand::PreviewPathOperation(payload) => Some(&payload.ids),
        _ => None,
    }
}

/// 🔤️ One bounded turn of a glyph job; `true` once every line is resolved.
fn advance_glyphs(job: &mut DocumentTextJob, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, Fault> {
    let (mut cpu, mut semantic) = (0, 0);
    Ok(advance_original_scene(cx, DocumentTextProgress { phase: "nodes", nodes: 0, work: 0, done: false }, |work, effect| {
        let result = job.advance(1, work, effect);
        SceneUnit::new(result, job.last_turn_work(), job.last_turn_semantic_work(), |progress| progress.done)
    }).settle(&mut cpu, &mut semantic).map_err(|error| Fault::from(semio_framework_job::OriginalDomainFailure::domain_message(&error)))?.done)
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
enum Step {
    Region(Region),
    Glyphs(DocumentTextJob),
    Split(erase::Split),
    Simplify(simplify::Simplify),
}

/// 〰️ One region job followed by fitting its contours back to curves, one bounded span per turn.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Region {
    job: RegionJob,
    tolerance: f64,
    prepared: bool,
    spans: Vec<RingSpan>,
    curves: Vec<Vec<PathSegment>>,
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Workspace {
    jobs: Vec<Step>,
    at: usize,
}

pub struct Work<A> {
    app: std::marker::PhantomData<fn() -> A>,
    tool_id: &'static str,
    ids: Vec<String>,
    workspace: Option<ControlledRetirement<Workspace>>,
    identity: Option<usize>,
    known: BTreeMap<String, [f64; 4]>,
    preview: Option<u64>,
    gathered: bool,
    crossed_text: bool,
    complete: bool,
    closing: bool,
}

impl<A> Work<A> {
    pub fn new(tool_id: &'static str) -> Self {
        Self { app: std::marker::PhantomData, tool_id, ids: Vec::new(), workspace: None, identity: None, known: BTreeMap::new(), preview: None, gathered: false, crossed_text: false, complete: false, closing: false }
    }
}

impl<A: DrawingApp> ArtifactCommandWork<A> for Work<A> where A::Command: RegionCommandSource {
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn tool_id(&self) -> &'static str { self.tool_id }
    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, A>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }
    fn extent(&self, source: &A::Command, snapshot: &DrawingSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        let command = source.region_command()?;
        let ids = payload_ids(&command)?;
        (!self.complete && source.region_command_id() == self.tool_id && ids.len() <= 4096 && snapshot.layers.len() + snapshot.assets.len() <= 4096 && interaction.selection.values().all(|value| value.ids.len() <= 4096)).then_some(1)
    }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if self.complete || self.closing { return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-work-terminal").into()); }
        if cx.is_cancelled() { return Err(Fault::from("drawing.operation.cancelled").into()); }
        let command = &input.command.region_command().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-command-required"))?;
        let identity = input.snapshot as *const DrawingSnapshot as usize;
        if self.identity.is_some_and(|previous| previous != identity) { return Err(Fault::from("drawing.operation.path-operation-source-changed").into()); }
        self.identity = Some(identity);
        let owner = self.workspace.get_or_insert_with(|| ControlledRetirement::new(Workspace { jobs: Vec::new(), at: 0 }).unwrap_or_else(|_| unreachable!()));
        let workspace = owner.original_mut().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-retirement-started"))?;
        if matches!(command, DrawingCommand::EditSelection(_) | DrawingCommand::FitArtboardToDrawing(_) | DrawingCommand::SetArtboardSize(_)) {
            if workspace.jobs.is_empty() {
                let selected = selected_ids(payload_ids(command).unwrap_or_default(), input);
                let texts = measured_texts(input.snapshot, command, &selected);
                if !texts.is_empty() { self.known = semio_s_artifact_draw_drawing_scene_mounted::text_rectangles(input.operation.app_instance_id, input.operation.canonical_base_revision); }
                for id in texts.iter().filter(|id| !self.known.contains_key(*id)) {
                    workspace.jobs.push(Step::Glyphs(glyph_outline::measure(input.snapshot, id, 1_000_000_000)?));
                }
                if !workspace.jobs.is_empty() {
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "text-measure-gather", preview: br#"{"en":"Measuring text","de":"Text wird gemessen"}"# });
                }
            }
            if let Some(Step::Glyphs(job)) = workspace.jobs.get_mut(workspace.at) {
                if advance_glyphs(job, cx)? { workspace.at += 1; }
                return Ok(ArtifactCommandWorkStep::Progress { stage: "text-measure", preview: br#"{"en":"Measuring text","de":"Text wird gemessen"}"# });
            }
            let mut texts = std::mem::take(&mut self.known);
            texts.extend(measured(&workspace.jobs)?);
            let (emit, checkpoints) = finish_selection(input, command, &texts, cx.cancel_token())?;
            cx.consume_fuel(checkpoints.min(cx.fuel_remaining()));
            semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot, &emit.artifact_mutations)?;
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        if let Some(command) = match command { DrawingCommand::ErasePaths(command) if !self.gathered => Some(command), _ => None } {
            let selected = selected_ids(&command.ids, input);
            if workspace.jobs.is_empty() {
                let texts = erase::text_layers(input.snapshot, &selected);
                if !texts.is_empty() { self.known = semio_s_artifact_draw_drawing_scene_mounted::text_rectangles(input.operation.app_instance_id, input.operation.canonical_base_revision); }
                for id in texts.iter().filter(|id| !self.known.contains_key(*id)) {
                    workspace.jobs.push(Step::Glyphs(glyph_outline::measure(input.snapshot, id, 1_000_000_000)?));
                    self.ids.push(id.clone());
                }
                if !workspace.jobs.is_empty() {
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "text-measure-gather", preview: br#"{"en":"Measuring text","de":"Text wird gemessen"}"# });
                }
            }
            if let Some(Step::Glyphs(job)) = workspace.jobs.get_mut(workspace.at) {
                if advance_glyphs(job, cx)? { workspace.at += 1; }
                return Ok(ArtifactCommandWorkStep::Progress { stage: "text-measure", preview: br#"{"en":"Measuring text","de":"Text wird gemessen"}"# });
            }
            let mut texts = std::mem::take(&mut self.known);
            texts.extend(measured(&workspace.jobs)?);
            let erasure = erase::gather(input.snapshot, command, &selected, &texts)?;
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            (self.gathered, self.crossed_text) = (true, erasure.crossed_text);
            if erasure.targets.is_empty() {
                self.complete = true;
                return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
            }
            for (id, step) in erasure.targets {
                self.ids.push(id);
                workspace.jobs.push(step);
            }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region-gather", preview: br#"{"en":"Reading paths","de":"Pfade werden gelesen"}"# });
        }
        if matches!(command, DrawingCommand::PreviewPathOperation(command) if command.operation == "cancel") {
            region_preview::cancel(input.operation.app_instance_id);
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
        }
        if workspace.jobs.is_empty() {
            let payload = payload_ids(command).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-region-command-required"))?;
            let selected = selected_ids(payload, input);
            let simplifying = match command {
                DrawingCommand::SimplifyPaths(command) => Some(command.tolerance),
                DrawingCommand::PreviewPathOperation(command) if command.operation == "simplify" => Some(command.distance.unwrap_or(1.0)),
                _ => None,
            };
            if let Some(tolerance) = simplifying {
                let (ids, jobs): (Vec<_>, Vec<_>) = simplify::gather(input.snapshot, &selected, tolerance)?.into_iter().unzip();
                if let DrawingCommand::PreviewPathOperation(payload) = command {
                    let (instance, revision) = (input.operation.app_instance_id, input.operation.canonical_base_revision);
                    let preview = PreviewRequest { operation: payload.operation.clone(), ids: selected.clone(), distance: tolerance, join: "miter".to_owned() };
                    self.preview = Some(region_preview::begin(instance, revision, preview));
                }
                (self.ids, workspace.jobs) = (ids, jobs);
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region-gather", preview: br#"{"en":"Reading paths","de":"Pfade werden gelesen"}"# });
            }
            self.ids = selected_drawing_layers(input.snapshot, &selected).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect();
            if self.ids.is_empty() || self.ids.len() > MAX_TARGETS { return Err(Fault::from("drawing.selection.range").into()); }
            let mut segments = 0;
            if let DrawingCommand::PreviewPathOperation(payload) = command {
                let (instance, revision) = (input.operation.app_instance_id, input.operation.canonical_base_revision);
                let preview = preview_request(payload, region_preview::request(instance, revision), self.ids.clone());
                for request in preview_regions(input.snapshot, &preview)? {
                    segments += segment_count(&request);
                    if segments > MAX_SEGMENTS { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large").into()); }
                    workspace.jobs.push(Step::Region(Region { job: RegionJob::new(request), tolerance: FIT_TOLERANCE, prepared: false, spans: Vec::new(), curves: Vec::new() }));
                }
                self.preview = Some(region_preview::begin(instance, revision, preview));
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region-gather", preview: br#"{"en":"Reading paths","de":"Pfade werden gelesen"}"# });
            }
            for id in &self.ids {
                if matches!(command, DrawingCommand::OutlineStroke(_)) && glyph_outline::is_text(input.snapshot, id) {
                    workspace.jobs.push(Step::Glyphs(glyph_outline::job(input.snapshot, id, 1_000_000_000)?));
                    continue;
                }
                let request = request(input.snapshot, command, id)?;
                segments += segment_count(&request);
                if segments > MAX_SEGMENTS { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large").into()); }
                let tolerance = fit_tolerance(input.snapshot, command, id)?;
                workspace.jobs.push(Step::Region(Region { job: RegionJob::new(request), tolerance, prepared: false, spans: Vec::new(), curves: Vec::new() }));
            }
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region-gather", preview: br#"{"en":"Reading paths","de":"Pfade werden gelesen"}"# });
        }
        if let Some(ticket) = self.preview {
            if !region_preview::is_current(input.operation.app_instance_id, ticket) {
                self.complete = true;
                return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
            }
        }
        if workspace.at < workspace.jobs.len() {
            let mut shown: &'static [u8] = b"";
            while let Some(step) = workspace.jobs.get_mut(workspace.at) {
                let spent = (cx.fuel_remaining(), cx.retained_progress());
                let (mut cpu, mut semantic) = (0, 0);
                let (done, preview): (bool, &'static [u8]) = match step {
                    Step::Region(region) if region.job.result().is_err() => {
                        let job = &mut region.job;
                        advance_original_scene(cx, false, |work, effect| {
                            let result = job.advance(work, effect);
                            SceneUnit::new(result, job.last_turn_work(), job.last_turn_semantic_work(), |done| *done)
                        }).settle(&mut cpu, &mut semantic).map_err(|error| Fault::from(semio_framework_job::OriginalDomainFailure::domain_message(&error)))?;
                        (false, br#"{"en":"Computing outline","de":"Kontur wird berechnet"}"#)
                    }
                    Step::Region(_) if self.preview.is_some() => (true, br#"{"en":"Drawing preview","de":"Vorschau wird gezeichnet"}"#),
                    Step::Region(region) => {
                        if !region.prepared {
                            region.spans = ring_spans(region.job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?, region.tolerance);
                            region.prepared = true;
                        } else if let Some(span) = region.spans.get(region.curves.len()) {
                            region.curves.push(fit_span(span, region.tolerance));
                        }
                        cx.consume_fuel(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                        (region.curves.len() == region.spans.len(), br#"{"en":"Fitting curves","de":"Kurven werden angepasst"}"#)
                    }
                    Step::Glyphs(job) => (advance_glyphs(job, cx)?, br#"{"en":"Creating outlines","de":"Umrisse werden erzeugt"}"#),
                    Step::Split(split) => {
                        cx.consume_fuel(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                        (split.advance(), br#"{"en":"Erasing","de":"Wird radiert"}"#)
                    }
                    Step::Simplify(job) => {
                        cx.consume_fuel(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                        (job.advance(), br#"{"en":"Simplifying","de":"Wird vereinfacht"}"#)
                    }
                };
                shown = preview;
                if done { workspace.at += 1; }
                if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || (!done && spent == (cx.fuel_remaining(), cx.retained_progress())) { break; }
            }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region", preview: shown });
        }
        if let Some(ticket) = self.preview {
            let mut rings = Vec::new();
            for step in &workspace.jobs {
                if let Step::Region(region) = step { rings.extend(region.job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?.iter().cloned()); }
            }
            let outlines = workspace.jobs.iter().filter_map(|step| if let Step::Simplify(job) = step { Some(job.outline()) } else { None }).collect::<Vec<_>>();
            if outlines.is_empty() {
                region_preview::finish(input.operation.app_instance_id, ticket, &rings);
            } else {
                region_preview::finish_paths(input.operation.app_instance_id, ticket, outlines);
            }
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
        }
        let (mut texts, mut selected, mut region_ids, mut results) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (id, step) in self.ids.iter().zip(&workspace.jobs) {
            match step {
                Step::Region(region) => { region_ids.push(id.clone()); results.push(assemble_rings(&region.spans, &region.curves)); }
                Step::Glyphs(_) if matches!(command, DrawingCommand::ErasePaths(_)) => {}
                Step::Glyphs(job) => { glyph_outline::replace(input.snapshot, id, job, &mut texts)?; selected.push(id.clone()); }
                Step::Split(split) => if split.touched { region_ids.push(id.clone()); results.push(split.segments.clone()); }
                Step::Simplify(job) => if job.changed() { region_ids.push(id.clone()); results.push(job.segments.clone()); }
            }
        }
        if matches!(command, DrawingCommand::SimplifyPaths(_)) {
            let mutations = simplify::publish(input.snapshot, &region_ids, &results)?;
            self.complete = true;
            semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot, &mutations)?;
            return Ok(ArtifactCommandWorkStep::Complete(Emit::mutations(mutations)));
        }
        if matches!(command, DrawingCommand::ErasePaths(_)) {
            let emit = erase::publish(input.snapshot, self.crossed_text, input.context.and_then(|context| context.view_state.as_deref()).map_or(&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN, |view| semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>(view)), &region_ids, &results)?;
            semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot, &emit.artifact_mutations)?;
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        let mut session = DrawingSession::new(crate::DRAWING_DEFAULT_UTILITY, &input.operation.authoring_seed);
        session.identity_cancel = Some(cx.cancel_token());
        let (mutations, selection) = session.with_identity_control(|control| publish(input.snapshot, command, &region_ids, &results, &input.operation, control))?;
        cx.consume_fuel(session.identity_checkpoints.min(cx.fuel_remaining()));
        self.complete = true;
        texts.extend(mutations);
        selected.extend(selection);
        let mut emit = Emit::mutations(texts);
        emit.effects.push(interaction_select_effect(&selected, "replace"));
        semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot, &emit.artifact_mutations)?;
        Ok(ArtifactCommandWorkStep::Complete(emit))
    }
    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let Some(workspace) = self.workspace.as_mut().filter(|workspace| !workspace.terminal_is_empty()) else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = workspace.next_demand(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| workspace.step(body, effect))?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { self.workspace.as_ref().map(|owner| owner.next_copy_byte_demand()).unwrap_or(Ok(0)) }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { self.workspace.as_ref().map(|owner| owner.next_capacity_byte_demand(copy)).unwrap_or(Ok(0)) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { self.workspace.as_ref().map(|owner| owner.next_release_byte_demand()).unwrap_or(Ok(0)) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { self.workspace.as_ref().map(|owner| owner.next_depth_demand()).unwrap_or(Ok(0)) }
    fn terminal_is_empty(&self) -> bool { self.closing && self.workspace.as_ref().is_none_or(|owner| owner.terminal_is_empty()) }
}

pub struct DrawingRegionCommandJobFactory<A> {
    keys: Vec<semio_framework::ToolFactoryKey>,
    app: std::marker::PhantomData<fn() -> A>,
}

impl<A> DrawingRegionCommandJobFactory<A> {
    pub fn new(controller: &str) -> Self {
        Self { keys: DRAWING_REGION_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect(), app: std::marker::PhantomData }
    }
}

impl<A: DrawingApp> semio_framework::ToolJobFactory for DrawingRegionCommandJobFactory<A> where A::Command: RegionCommandSource + 'static {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<A>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<A>;
    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { DRAWING_BOUNDED_PAYLOAD_SCHEMA }
    fn classification(&self) -> semio_framework::InteractiveJobClassification { semio_framework::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { CONTRACT }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:65536,checkpoint_resume:false);
}

impl<A: DrawingApp> semio_plugin::ArtifactOwnedToolJobFactory for DrawingRegionCommandJobFactory<A> where A::Command: RegionCommandSource + 'static {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = DRAWING_REGION_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = DRAWING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = DRAWING_REGION_PUBLICATION_CONTRACTS;
}

pub fn build<A: DrawingApp>(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<A>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> where A::Command: RegionCommandSource + 'static {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original path operation request is absent"))?;
    let tool_id = DRAWING_REGION_TOOL_IDS.iter().copied().find(|id| *id == original.tool_id).ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "unknown path operation"))?;
    let work = Work::<A>::new(tool_id);
    if <Work<A> as ArtifactCommandWork<A>>::extent(&work, &original.command, &original.snapshot, &original.interaction_state, Some(&original.context)) != Some(1) { return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit, "Path operation exceeds its registered source capacity").into()); }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, <A::Command as RegionCommandSource>::region_command_id, 65536, 4096, false, |_| work)
}
