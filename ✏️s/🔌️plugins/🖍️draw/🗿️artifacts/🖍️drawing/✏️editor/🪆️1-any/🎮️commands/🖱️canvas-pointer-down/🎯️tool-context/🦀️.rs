//! 🎯️ Drawing tool context: the lasso polygon, the grab and tool context records, the interaction effects and the gesture preview layers.

use super::*;
pub use semio_s_artifact_draw_drawing_geometry::handles::gradient::DrawingPaintSlot;

//#region 🔖️ToolContext
pub const DRAWING_GESTURE_PREVIEW_POINT_CAPACITY: usize = 256;

/// 🪢 Bounded lasso polygon retained during incremental document traversal.
#[derive(Clone, Debug)]
pub struct LassoPolygon {
    pub points: [[f64;2];DRAWING_GESTURE_PREVIEW_POINT_CAPACITY],
    pub len: usize,
}

impl LassoPolygon {
    pub fn from_points(points: &UiFixedList<[f64;2],DRAWING_GESTURE_PREVIEW_POINT_CAPACITY>, end: [f64;2]) -> Self {
        let mut polygon=Self { points: [[0.0;2];DRAWING_GESTURE_PREVIEW_POINT_CAPACITY],len: points.len() };
        for (index,point) in points.iter().enumerate() { polygon.points[index]=*point; }
        if polygon.len==0 || polygon.points[polygon.len-1]!=end {
            let index=polygon.len.min(DRAWING_GESTURE_PREVIEW_POINT_CAPACITY-1);
            polygon.points[index]=end;
            polygon.len=(index+1).min(DRAWING_GESTURE_PREVIEW_POINT_CAPACITY);
        }
        while polygon.len<3 { polygon.points[polygon.len]=end; polygon.len+=1; }
        polygon
    }
    pub fn as_slice(&self) -> &[[f64;2]] { &self.points[..self.len] }
}

pub(super) fn append_lasso_point(context: &mut DrawingToolContext, point: [f64;2], spacing: f64) {
    context.lasso_spacing=context.lasso_spacing.max(spacing).max(1e-9);
    if let Some(previous)=context.points.get(context.points.len().saturating_sub(1)) {
        if (point[0]-previous[0]).hypot(point[1]-previous[1])<context.lasso_spacing { return; }
    }
    if context.points.len()==DRAWING_GESTURE_PREVIEW_POINT_CAPACITY {
        let retained=context.points.len()/2;
        for index in 0..retained { let point=context.points[index*2]; context.points[index]=point; }
        while context.points.len()>retained { context.points.pop(); }
        context.lasso_spacing*=2.0;
    }
    if context.points.try_push(point).is_err() { context.points_overflowed=true; }
}

/// ✊️ What a press grabbed once the session resolved it against the document: layers — with the handle and the
/// selection bounds when a transform handle was hit — or path points.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingGrab {
    Layers { targets: PagedList<PagedUtf8<{usize::MAX}>,{usize::MAX}>, handle: Option<(usize, [f64; 4])> },
    Points { targets: Vec<DrawingPathPointTarget> },
    Gradient { layer_id: String, slot: DrawingPaintSlot, path: Vec<usize>, source: FillStyle, matrix: [f64; 6], part: GradientPart, tolerance: f64 },
    TextPath { layer_id: String, baseline: semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathBaseline },
}

/// 🎛️ The canvas tool's context — one flat record (XState convention: context is machine-global, never per-state):
/// the press, the cursor, the marquee or draft points, and what a drag grabbed. Tool state, never history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingToolContext {
    pub method: String,
    pub(super) lasso_spacing: f64,
    pub merge: String,
    pub utility: String,
    pub start: [f64; 2],
    pub cursor: [f64; 2],
    pub points: UiFixedList<[f64; 2], DRAWING_GESTURE_PREVIEW_POINT_CAPACITY>,
    pub points_overflowed: bool,
    pub handles: UiFixedList<[[f64; 2]; 2], DRAWING_GESTURE_PREVIEW_POINT_CAPACITY>,
    pub pen: DrawingPenDraft,
    pub active: bool,
    pub grab: Option<DrawingGrab>,
    pub constrained: bool,
    pub centered: bool,
    pub skewed: bool,
    pub sketch: Option<StrokeFitter>,
    pub brush: Option<BrushStroke>,
    pub crop: Option<DrawingCropDraft>,
}

pub(super) fn tool_context_from_input(_input: ()) -> DrawingToolContext {
    DrawingToolContext::default()
}
//#endregion 🔖️ToolContext

//#region 🔖️DocumentHelpers
pub fn canvas_point_to_world(viewport: &store::Viewport2d, x: f64, y: f64, viewport_w: f64, viewport_h: f64) -> (f64, f64) {
    let zoom = viewport.zoom.max(0.01);
    ((x - viewport_w * 0.5) / zoom + viewport.x, (y - viewport_h * 0.5) / zoom + viewport.y)
}

/// 🎯️ Maps shift/ctrl/meta modifiers to a framework `MergeMode` wire string (matches
/// `@semio-tech/ui-react`'s `marqueeModeFromModifiers`) — the actual set algebra runs inside the framework's
/// `next_selection` machine; this crate only ever computes WHICH ids were hit and asks the framework to apply them.
pub fn selection_merge_mode(shift: bool, ctrl: bool, meta: bool) -> &'static str {
    let ctrl_or_meta = ctrl || meta;
    if shift && ctrl_or_meta {
        "invertive"
    } else if shift {
        "additive"
    } else if ctrl_or_meta {
        "subtractive"
    } else {
        "replace"
    }
}

/// 🕹️ Requests the shell to redispatch a framework-owned interaction verb (`interactionSelect`/`interactionHover`)
/// through its normal action funnel — selection and hover are framework-owned state, never a document mutation.
pub fn request_interaction_action(action_id: &str, args: semio_framework_value::DslValue) -> Effect {
    Effect::ReplayShellCommand { action_id: action_id.into(), args: Some(args) }
}

pub fn interaction_select_effect_from_targets(targets: String, merge: &str) -> Effect {
    request_interaction_action(
        semio_framework::INTERACTION_SELECT_ACTION_ID,
        semio_framework_value::DslValue::object([
            ("domainId".to_string(), semio_framework_value::DslValue::String(DRAWING_INTERACTION_DOMAIN.to_string())),
            ("targets".to_string(), semio_framework_value::DslValue::String(targets)),
            ("merge".to_string(), semio_framework_value::DslValue::String(merge.to_string())),
            ("method".to_string(), semio_framework_value::DslValue::String("pick".to_string())),
        ]),
    )
}

pub fn interaction_hover_effect_from_targets(targets: String) -> Effect {
    request_interaction_action(
        semio_framework::INTERACTION_HOVER_ACTION_ID,
        semio_framework_value::DslValue::object([("domainId".to_string(), semio_framework_value::DslValue::String(DRAWING_INTERACTION_DOMAIN.to_string())), ("channel".to_string(), semio_framework_value::DslValue::String("pointer".to_string())), ("targets".to_string(), semio_framework_value::DslValue::String(targets))]),
    )
}

pub fn interaction_select_effect(ids: &[String], merge: &str) -> Effect {
    let items = ids.iter().map(|id| semio_framework_value::DslValue::object([("granularity".to_string(), semio_framework_value::DslValue::String(DRAWING_INTERACTION_GRANULARITY.to_string())), ("id".to_string(), semio_framework_value::DslValue::String(id.clone()))])).collect::<Vec<_>>();
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(items));
    interaction_select_effect_from_targets(targets, merge)
}

pub fn point_selection_effect(ids:&[String])->Effect {
    let targets=ids.iter().map(|id|semio_framework_value::DslValue::object([("granularity".into(),semio_framework_value::DslValue::String(DRAWING_POINT_GRANULARITY.into())),("id".into(),semio_framework_value::DslValue::String(id.clone()))])).collect::<Vec<_>>();
    point_selection_effect_from_targets(semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets)))
}

pub fn point_selection_effect_from_targets(targets:String)->Effect {
    request_interaction_action(semio_framework::INTERACTION_SELECT_ACTION_ID,semio_framework_value::DslValue::object([
        ("domainId".into(),semio_framework_value::DslValue::String(DRAWING_POINT_DOMAIN.into())),
        ("targets".into(),semio_framework_value::DslValue::String(targets)),
        ("merge".into(),semio_framework_value::DslValue::String("replace".into())),
        ("method".into(),semio_framework_value::DslValue::String("pick".into())),
    ]))
}

/// ⚙️ Holds the panel settings `ids` in the `"options"` domain, the framework's ephemeral per-user store.
pub fn option_selection_effect(ids:&[String])->Effect {
    let targets=ids.iter().map(|id|semio_framework_value::DslValue::object([("granularity".into(),semio_framework_value::DslValue::String(DRAWING_OPTION_GRANULARITY.into())),("id".into(),semio_framework_value::DslValue::String(id.clone()))])).collect::<Vec<_>>();
    request_interaction_action(semio_framework::INTERACTION_SELECT_ACTION_ID,semio_framework_value::DslValue::object([
        ("domainId".into(),semio_framework_value::DslValue::String(DRAWING_OPTION_DOMAIN.into())),
        ("targets".into(),semio_framework_value::DslValue::String(semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets)))),
        ("merge".into(),semio_framework_value::DslValue::String("replace".into())),
        ("method".into(),semio_framework_value::DslValue::String("pick".into())),
    ]))
}

pub const DRAWING_MARQUEE_THRESHOLD_PX: f64 = 4.0;

pub const DRAWING_PICK_TOLERANCE_PX: f64 = 8.0;
/// 👆️ The pick radius under a finger, half of a 44 px touch target.
pub const DRAWING_TOUCH_PICK_TOLERANCE_PX: f64 = 22.0;

pub fn shape_preview_segments(utility: &str, start: [f64; 2], end: [f64; 2]) -> UiFixedList<PathSegment, 7> {
    let mut segments = UiFixedList::default();
    if utility == "shapeLine" {
        let _ = segments.try_push(PathSegment::Move { to: start });
        let _ = segments.try_push(PathSegment::Line { to: end });
        return segments;
    }
    let x = start[0].min(end[0]);
    let y = start[1].min(end[1]);
    let width = (end[0] - start[0]).abs();
    let height = (end[1] - start[1]).abs();
    if utility == "shapeRect" || utility == "text" {
        for segment in [PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close] {
            let _ = segments.try_push(segment);
        }
        return segments;
    }
    let cx = x + width / 2.0;
    let cy = y + height / 2.0;
    let rx = width / 2.0;
    let ry = height / 2.0;
    let k = 0.552_284_749_8;
    for segment in [
        PathSegment::Move { to: [cx, cy - ry] },
        PathSegment::Cubic { ctrl1: [cx + rx * k, cy - ry], ctrl2: [cx + rx, cy - ry * k], to: [cx + rx, cy] },
        PathSegment::Cubic { ctrl1: [cx + rx, cy + ry * k], ctrl2: [cx + rx * k, cy + ry], to: [cx, cy + ry] },
        PathSegment::Cubic { ctrl1: [cx - rx * k, cy + ry], ctrl2: [cx - rx, cy + ry * k], to: [cx - rx, cy] },
        PathSegment::Cubic { ctrl1: [cx - rx, cy - ry * k], ctrl2: [cx - rx * k, cy - ry], to: [cx, cy - ry] },
        PathSegment::Close,
    ] {
        let _ = segments.try_push(segment);
    }
    segments
}

/// ✍️ The outline of a stroke in flight: its frozen curves followed by the unfitted samples.
pub fn sketch_preview_segments(stroke: &StrokeFitter) -> Vec<PathSegment> {
    let Some(start) = stroke.curves().first().map(|curve| curve[0]).or_else(|| stroke.pending().first().copied()) else { return Vec::new() };
    let mut segments = vec![PathSegment::Move { to: start }];
    segments.extend(stroke.curves().iter().map(|curve| PathSegment::Cubic { ctrl1: curve[1], ctrl2: curve[2], to: curve[3] }));
    segments.extend(stroke.pending().iter().map(|point| PathSegment::Line { to: *point }));
    segments
}

/// 🖌️ The `create-layer` of a brush stroke: an ordinary path filled with the nonzero rule, without a stroke.
pub(crate) fn brush_layer(doc: &DrawingSnapshot, segments: Vec<PathSegment>, identity: semio_s_artifact_draw_drawing_model::identity::DrawingIdentity) -> DrawingMutation {
    let mut layer = create_drawing_path_layer(identity, "", segments.into_iter().collect());
    let attributes = &mut semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes;
    attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [0.1, 0.15, 0.2, 1.0] });
    attributes.fill_rule = semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero;
    semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(doc.layers.len()), layer)
}

/// 🌟️ The `create-layer` of a path a tool drew; `filled` paints its interior like the other shapes.
pub(super) fn path_layer(doc: &DrawingSnapshot, segments: Vec<PathSegment>, filled: bool, identity: semio_s_artifact_draw_drawing_model::identity::DrawingIdentity) -> DrawingMutation {
    let mut layer = create_drawing_path_layer(identity, "", segments.into_iter().collect());
    crate::initialize_appearance(&mut layer);
    if filled {
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [0.2, 0.7, 0.65, 1.0] });
    }
    semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(doc.layers.len()), layer)
}

/// 📐️ The extent of a shape made from the keyboard, in world units.
pub const DRAWING_DEFAULT_SHAPE_SIZE: [f64; 2] = [128.0, 96.0];

/// ⌨️ The `create-layer` of a shape made without a pointer: what `utility` draws by dragging the default size around
/// `centre`, `None` for a utility that draws no shape.
pub fn default_shape_layer(doc: &DrawingSnapshot, utility: &str, centre: [f64; 2], options: GeneratorOptions, identity: semio_s_artifact_draw_drawing_model::identity::DrawingIdentity) -> Option<DrawingMutation> {
    if !matches!(utility, "shapeRect" | "shapeEllipse" | "shapeLine") && !GENERATOR_UTILITIES.contains(&utility) { return None; }
    let [width, height] = DRAWING_DEFAULT_SHAPE_SIZE;
    let height = if utility == "shapeLine" { 0.0 } else { height };
    shape_drag_layer(doc, utility, [centre[0] - width / 2.0, centre[1] - height / 2.0], [centre[0] + width / 2.0, centre[1] + height / 2.0], options, identity)
}

/// 🔷️ The `create-layer` a shape drag yields, `None` when the drag is too small to commit.
pub(super) fn shape_drag_layer(doc: &DrawingSnapshot, utility: &str, start: [f64; 2], end: [f64; 2], options: GeneratorOptions, identity:semio_s_artifact_draw_drawing_model::identity::DrawingIdentity) -> Option<DrawingMutation> {
    if let Some(segments) = generator_segments(utility, start, end, options) {
        return Some(path_layer(doc, segments, !matches!(utility, "shapeArc" | "shapeSpiral"), identity));
    }
    let x = start[0].min(end[0]);
    let y = start[1].min(end[1]);
    let width = (end[0] - start[0]).abs();
    let height = (end[1] - start[1]).abs();
    if width < 1.0 && height < 1.0 {
        return None;
    }
    let shape_kind = match utility {
        "shapeLine" => "line",
        "shapeEllipse" => "ellipse",
        _ => "rect",
    };
    let base=semio_s_artifact_draw_drawing_model::default_layer_base(identity,"");
    let mut layer = DrawingLayerNode::Shape(semio_s_artifact_draw_drawing_model::DrawingShapeBody {
        base,
        shape_kind: shape_kind.into(),
        rect: if utility == "shapeRect" { Some(semio_s_artifact_draw_drawing_model::DrawingRect { x, y, width, height }) } else { None },
        ellipse: if utility == "shapeEllipse" { Some(semio_s_artifact_draw_drawing_model::DrawingEllipse { cx: x + width / 2.0, cy: y + height / 2.0, rx: width / 2.0, ry: height / 2.0 }) } else { None },
        circle: None,
        line: if utility == "shapeLine" { Some(semio_s_artifact_draw_drawing_model::DrawingLine { x1: start[0], y1: start[1], x2: end[0], y2: end[1] }) } else { None },
        polygon: None,
    });
    crate::initialize_appearance(&mut layer);
    Some(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(doc.layers.len()), layer))
}

/// 🖼️ The `create-layer` a finished trace yields, `None` without an image source.
pub(super) fn trace_layer(doc: &DrawingSnapshot, source_key: Option<&str>,identity:semio_s_artifact_draw_drawing_model::identity::DrawingIdentity) -> Option<DrawingMutation> {
    let source_key=source_key?;
    let mut layer = create_drawing_trace_layer(identity, "", source_key);
    crate::initialize_appearance(&mut layer);
    Some(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(doc.layers.len()), layer))
}

/// 🧰️ The host effects a committed creation carries beside its one edit: the created layers become the selection and the
/// app tool is cleared so each window can fall back to selection.
pub fn created_layer_effects(mutations: &[DrawingMutation]) -> Vec<Effect> {
    let created = mutations.iter().filter_map(|mutation| match mutation {
        DrawingMutation::CreateLayer(create) => Some(layer_id(&create.layer).to_string()),
        _ => None,
    }).collect::<Vec<_>>();
    if created.is_empty() {
        return Vec::new();
    }
    vec![interaction_select_effect(&created, "replace"), Effect::SetActiveTool { tool_id: String::new() }]
}

/// 📏️ The travel of a move: `constrained` keeps only the axis it has travelled further along.
pub fn held_delta(start: [f64; 2], cursor: [f64; 2], constrained: bool) -> [f64; 2] {
    let mut delta = [cursor[0] - start[0], cursor[1] - start[1]];
    if constrained {
        delta[usize::from(delta[0].abs() >= delta[1].abs())] = 0.0;
    }
    delta
}

/// 🎚️ The world-space motion a drag grabbed so far, as the parametric leaf it yields — `None` for the identity or a
/// motion no leaf admits (a non-finite offset, a collapsing zero scale).
pub fn drawing_grab_leaf(grab: &DrawingGrab, start: [f64; 2], cursor: [f64; 2], constrained: bool, centered: bool) -> Option<DrawingMutation> {
    match grab {
        DrawingGrab::Layers { targets, handle: None } => {
            let [dx, dy] = held_delta(start, cursor, constrained);
            (!targets.is_empty() && dx.is_finite() && dy.is_finite() && (dx, dy) != (0.0, 0.0)).then(|| drag_layers(targets.clone(), dx, dy))
        }
        DrawingGrab::Layers { targets, handle: Some((handle, bounds)) } => match handle_motion(*handle, *bounds, start, cursor, constrained, centered)? {
            HandleMotion::Rotate { pivot, angle } => (angle != 0.0).then(|| rotate_layers(targets.clone(), pivot[0], pivot[1], angle)),
            HandleMotion::Skew { .. } => None,
            HandleMotion::Scale { pivot, scale } => (scale != [1.0, 1.0] && scale[0] != 0.0 && scale[1] != 0.0).then(|| scale_layers(targets.clone(), pivot[0], pivot[1], scale[0], scale[1])),
        },
        DrawingGrab::Points { targets } => {
            let delta = held_delta(start, cursor, constrained);
            (delta.iter().all(|value| value.is_finite()) && delta != [0.0, 0.0]).then(|| drag_path_points(targets.clone().into(), delta[0], delta[1]))
        }
        DrawingGrab::TextPath { layer_id, baseline } => baseline.drag(start, cursor).map(|path| semio_s_artifact_draw_drawing_style::replace_text_path::mutation::replace_text_path(layer_id.clone().into(), Some(path))),
        DrawingGrab::Gradient { .. } => None,
    }
}
/// 🔐️ The exact editable layer and captured paint, only while its bounded ancestry still matches.
fn gradient_target<'a>(grab:&DrawingGrab,document:&'a DrawingSnapshot)->Option<&'a DrawingLayerNode>{
    let DrawingGrab::Gradient{layer_id,slot,path,source,matrix,..}=grab else{return None};
    if path.is_empty()||path.len()>32{return None;}
    let mut layers=&document.layers;let mut world=[1.0,0.0,0.0,1.0,0.0,0.0];
    for (depth,index) in path.iter().enumerate(){
        let layer=layers.get(*index)?;let base=layer_base(layer);
        if base.locked||!base.visible{return None;}
        world=multiply(world,semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
        if depth+1==path.len(){
            if !base.id.eq_str(layer_id)||world!=*matrix{return None;}
            let paint=slot.paint(&base.attributes);
            return (paint==Some(source)).then_some(layer);
        }
        let DrawingLayerNode::Group(group)=layer else{return None};layers=&group.children;
    }
    None
}

/// 🔐️ Whether the original gradient target is still safe to edit.
pub fn gradient_grab_matches(grab:&DrawingGrab,document:&DrawingSnapshot)->bool{gradient_target(grab,document).is_some()}

/// 🌈️ Builds a final gradient mutation against the live stroke, preserving unrelated concurrent stroke edits.
pub fn drawing_gradient_leaf(grab:&DrawingGrab,document:&DrawingSnapshot,start:[f64;2],cursor:[f64;2])->Option<DrawingMutation>{
    let DrawingGrab::Gradient{layer_id,slot,source,matrix,part,tolerance,..}=grab else{return None};
    let layer=gradient_target(grab,document)?;let paint=gradient_drag(source,*part,*matrix,start,cursor,*tolerance)?;
    match slot{
        DrawingPaintSlot::Fill=>Some(replace_layer_fill(layer_id.clone().into(),Some(paint))),
        DrawingPaintSlot::Stroke=>{let mut stroke=layer_base(layer).attributes.stroke.as_ref()?.clone();stroke.paint=Some(paint);Some(semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke(layer_id.clone().into(),Some(stroke)))}
    }
}
//#endregion 🔖️DocumentHelpers
