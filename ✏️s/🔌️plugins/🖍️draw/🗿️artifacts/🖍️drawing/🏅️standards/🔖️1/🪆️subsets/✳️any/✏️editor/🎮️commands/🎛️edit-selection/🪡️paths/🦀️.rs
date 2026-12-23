//! 🪡️ Path operations on the current selection: join, compound paths and scissors, each one undo step.
use semio_plugin::{AppOperationContext, Fault};
use semio_s_artifact_draw_drawing_editor_interaction::points;
use semio_s_artifact_draw_drawing_geometry::{contours, editing::{cut_at, PathPoint}, inverse, layer_to_path_segments, multiply, transform_path_by_matrix};
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentityKind;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, find_drawing_layer_location, layer_base, selected_drawing_layers, DrawingLayerBase, DrawingLayerNode, DrawingPathBody, PathSegment};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

/// 🎛️ The `editSelection` operations this module plans.
pub const OPERATIONS: [&str; 4] = ["joinPaths", "combinePaths", "releaseCompound", "cutPath"];

/// 📍️ One editable layer with its place in the tree and its matrices.
pub struct Placed<'a> {
    pub layer: &'a DrawingLayerNode,
    pub parent_id: Option<String>,
    pub index: usize,
    pub parent: [f64; 6],
    pub world: [f64; 6],
}

/// 🔐️ Resolves a layer, refusing locked or hidden layers and ancestors.
pub fn placed<'a>(document: &'a DrawingSnapshot, id: &str) -> Result<Placed<'a>, Fault> {
    let missing = || Fault::from("drawing.selection.a-selected-layer-no-longer-exists");
    let layer = find_drawing_layer(document, id).ok_or_else(missing)?;
    let location = find_drawing_layer_location(document, id).ok_or_else(missing)?;
    let mut chain = vec![layer];
    let mut current = location.parent_id.clone();
    while let Some(ancestor) = current {
        let ancestor = ancestor.to_string();
        chain.push(find_drawing_layer(document, &ancestor).ok_or_else(missing)?);
        current = find_drawing_layer_location(document, &ancestor).and_then(|location| location.parent_id);
        if chain.len() > 64 { return Err(Fault::from("drawing.layer.layer-nesting-is-too-deep")); }
    }
    if chain.iter().any(|node| layer_base(node).locked || !layer_base(node).visible) { return Err(Fault::from("drawing.layer.unlock-and-show-the-selected-layers-and-their-groups")); }
    let parent = chain.iter().skip(1).rev().fold([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |matrix, node| multiply(matrix, drawing_transform_to_matrix(&layer_base(node).transform)));
    let world = multiply(parent, drawing_transform_to_matrix(&layer_base(layer).transform));
    Ok(Placed { layer, parent_id: location.parent_id.map(|id| id.to_string()), index: location.index, parent, world })
}

/// 🛤️ A path layer carrying `base` and `segments`.
pub fn path_layer(base: DrawingLayerBase, segments: Vec<PathSegment>) -> DrawingLayerNode {
    DrawingLayerNode::Path(DrawingPathBody { base, segments: segments.into_iter().collect() })
}

/// 🪪️ A new layer identity unique to this command, source layer and ordinal.
pub fn fresh_identity(document: &DrawingSnapshot, source: &str, ordinal: usize, admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_s_artifact_draw_drawing_model::identity::DrawingIdentity, Fault> {
    let document_id = document.id.to_string_owner();
    let operation = format!("{}:{}:{}:{}:{ordinal}", admission.authoring_seed, admission.app_instance_id, admission.operation_id, admission.generation);
    let parts: [&[u8]; 4] = [document_id.as_bytes(), admission.parent_document_id.as_bytes(), operation.as_bytes(), source.as_bytes()];
    semio_s_artifact_draw_drawing_io::text::identity::publication::admit_identity(DrawingIdentityKind::Path, &parts, control).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))
}

/// 🗑️ Removes a layer.
pub fn delete(id: &str) -> DrawingMutation {
    semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(id.into())
}

/// ➕️ Inserts a layer at `index` of its parent.
pub fn create(parent_id: Option<&str>, index: usize, layer: DrawingLayerNode) -> DrawingMutation {
    semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(parent_id.map(Into::into), Some(index), layer)
}

fn geometry(layer: &DrawingLayerNode) -> Result<Vec<PathSegment>, Fault> {
    if !matches!(layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)) { return Err(Fault::from("drawing.path.shapes-or-paths")); }
    let segments = layer_to_path_segments(layer);
    if segments.is_empty() || !segments.iter().all(semio_s_artifact_draw_drawing_model::valid_path_segment) { return Err(Fault::from("drawing.path.invalid-path-geometry")); }
    Ok(segments)
}

fn merge(document: &DrawingSnapshot, ids: &[String], join: bool) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let selected = selected_drawing_layers(document, ids);
    if selected.is_empty() || !join && selected.len() < 2 { return Err(Fault::from("drawing.path.combine-selection")); }
    let targets = selected.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect::<Vec<_>>();
    let target = placed(document, &targets[0])?;
    let into = inverse(target.world).ok_or_else(|| Fault::from("drawing.transform.the-target-layer-has-a-singular-transform"))?;
    let mut paths = Vec::with_capacity(targets.len());
    for (ordinal, id) in targets.iter().enumerate() {
        let source = placed(document, id)?;
        let segments = geometry(source.layer)?;
        paths.push(if ordinal == 0 { segments } else { transform_path_by_matrix(&segments, multiply(into, source.world)) });
    }
    let segments = if join { contours::join(&paths).map_err(Fault::from)? } else { paths.concat() };
    let mut base = layer_base(target.layer).clone();
    if !join { base.attributes.fill_rule = FillRule::Evenodd; }
    let mut mutations = targets.iter().map(|id| delete(id)).collect::<Vec<_>>();
    mutations.push(create(target.parent_id.as_deref(), target.index, path_layer(base, segments)));
    Ok((mutations, vec![targets[0].clone()]))
}

/// ✂️ Publishes pieces of one layer: `kept` stays in the layer, every `extra` path becomes a new layer directly above.
pub fn separate(document: &DrawingSnapshot, id: &str, kept: Vec<PathSegment>, extra: Vec<Vec<PathSegment>>, admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let source = placed(document, id)?;
    let DrawingLayerNode::Path(path) = source.layer else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
    let mut mutations = vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), kept.into())];
    let mut selection = vec![id.to_string()];
    for (ordinal, segments) in extra.into_iter().enumerate() {
        let mut base = path.base.clone();
        base.id = fresh_identity(document, id, ordinal, admission, control)?.into_key();
        selection.push(base.id.to_string_owner());
        mutations.push(create(source.parent_id.as_deref(), source.index + 1 + ordinal, path_layer(base, segments)));
    }
    Ok((mutations, selection))
}

fn release(document: &DrawingSnapshot, ids: &[String], admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let (mut mutations, mut selection) = (Vec::new(), Vec::new());
    for layer in selected_drawing_layers(document, ids).into_iter().rev() {
        let id = layer_base(layer).id.to_string_owner();
        let DrawingLayerNode::Path(path) = layer else { return Err(Fault::from("drawing.path.select-compound-paths-to-release")); };
        let segments = path.segments.iter().cloned().collect::<Vec<_>>();
        let mut pieces = contours::contours(&segments).map_err(Fault::from)?.into_iter().filter(|contour| !contour.edges.is_empty()).map(|contour| contour.segments());
        let kept = pieces.next().ok_or_else(|| Fault::from("drawing.path.no-edges"))?;
        let extra = pieces.collect::<Vec<_>>();
        if extra.is_empty() { continue; }
        let (changes, selected) = separate(document, &id, kept, extra, admission, control)?;
        mutations.extend(changes);
        selection.extend(selected);
    }
    if mutations.is_empty() { return Err(Fault::from("drawing.path.the-selection-has-no-compound-path")); }
    Ok((mutations, selection))
}

fn scissors(document: &DrawingSnapshot, point_ids: &[String], admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let mut anchors: Vec<(String, Vec<usize>)> = Vec::new();
    for id in point_ids {
        let Some(point) = points::parse_point_id(id) else { continue; };
        if point.point != PathPoint::Anchor { continue; }
        let Some(DrawingLayerNode::Path(path)) = find_drawing_layer(document, point.layer_id) else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
        if points::geometry_id(&path.segments).is_none_or(|geometry| geometry != point.geometry) { return Err(Fault::from("drawing.path.the-selected-anchors-are-outdated")); }
        match anchors.iter_mut().find(|(layer, _)| layer == point.layer_id) {
            Some((_, indices)) => indices.push(point.index),
            None => anchors.push((point.layer_id.to_string(), vec![point.index])),
        }
    }
    if anchors.is_empty() { return Err(Fault::from("drawing.path.select-anchors-to-cut-at")); }
    let order = selected_drawing_layers(document, &anchors.iter().map(|(layer, _)| layer.clone()).collect::<Vec<_>>()).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect::<Vec<_>>();
    let (mut mutations, mut selection) = (Vec::new(), Vec::new());
    for id in order.iter().rev() {
        let Some(DrawingLayerNode::Path(path)) = find_drawing_layer(document, id) else { continue; };
        let Some((_, indices)) = anchors.iter().find(|(layer, _)| layer == id) else { continue; };
        let segments = path.segments.iter().cloned().collect::<Vec<_>>();
        let (kept, extra) = contours::cut(&segments, indices).map_err(Fault::from)?;
        let (changes, selected) = separate(document, id, kept, extra, admission, control)?;
        mutations.extend(changes);
        selection.extend(selected);
    }
    Ok((mutations, selection))
}

/// ✂️ Cuts one path at segment parameter `t` into separate layers.
pub fn cut_parameter(document: &DrawingSnapshot, id: &str, index: usize, t: f64, admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let source = placed(document, id)?;
    let DrawingLayerNode::Path(path) = source.layer else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
    let segments = path.segments.iter().cloned().collect::<Vec<_>>();
    let (kept, extra) = cut_at(&segments, index, t).map_err(Fault::from)?;
    separate(document, id, kept, extra, admission, control)
}

/// 🧭️ Plans one path operation and the layers to select afterwards.
pub fn plan(document: &DrawingSnapshot, ids: &[String], operation: &str, point_ids: &[String], admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    match operation {
        "joinPaths" => merge(document, ids, true),
        "combinePaths" => merge(document, ids, false),
        "releaseCompound" => release(document, ids, admission, control),
        "cutPath" => scissors(document, point_ids, admission, control),
        _ => Err(Fault::from("drawing.operation.unknown-path-operation")),
    }
}
