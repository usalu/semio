//! 🖊️ Drawing pen draft: the pen's context and events, its statechart guards and actions, continuing a selected open path,
//! the one mutation a finished draft yields and the draft preview.

use super::*;

//#region 🖊️PenDraft
/// ➕️ The open path a draft grows: the layer, which end drafting started on and where its other end lies in the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingPenContinuation {
    pub layer_id: String,
    pub from_start: bool,
    pub start: [f64; 2],
    pub other: [f64; 2],
}

/// 🖱️ One pen press: the (snapped) pointer, the raw position it was made at, the anchor hit tolerance in world units and,
/// for a first press on an endpoint of a selected open path, that path.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingPenPress {
    pub pointer: DrawingPointer,
    pub raw: [f64; 2],
    pub tolerance: f64,
    pub continuation: Option<DrawingPenContinuation>,
}

/// 🎛️ What the pen knows beyond its anchor points: the continued path and the anchor whose handles the press shapes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingPenDraft {
    pub continuation: Option<DrawingPenContinuation>,
    pub anchor: usize,
    pub pull: PenPull,
    pub press: [f64; 2],
    pub closing: bool,
}

/// 📍️ The drafted anchors in drawing order.
pub fn pen_anchors(ctx: &DrawingToolContext) -> Vec<PenAnchor> {
    ctx.points.iter().zip(ctx.handles.iter()).map(|(point, handles)| PenAnchor { point: *point, incoming: handles[0], outgoing: handles[1] }).collect()
}

fn push_anchor(ctx: &mut DrawingToolContext, point: [f64; 2]) -> bool {
    if ctx.points.try_push(point).is_err() || ctx.handles.try_push([point, point]).is_err() {
        ctx.points_overflowed = true;
        return false;
    }
    true
}

fn clear_draft(ctx: &mut DrawingToolContext) {
    ctx.points = UiFixedList::default();
    ctx.handles = UiFixedList::default();
    ctx.pen = DrawingPenDraft::default();
}

pub fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn pen_press(event: Option<&canvas_tool::Event>) -> Option<&DrawingPenPress> {
    match event {
        Some(canvas_tool::Event::PenDown(press)) => Some(press),
        _ => None,
    }
}

pub(super) fn pen_drafting(ctx: &DrawingToolContext, _event: Option<&canvas_tool::Event>) -> bool {
    ctx.utility == "pen" && !ctx.points.is_empty()
}

pub(super) fn pen_fresh(ctx: &DrawingToolContext, event: Option<&canvas_tool::Event>) -> bool {
    !pen_drafting(ctx, event)
}

/// 🔁️ Whether the release ends the draft by closing the path.
pub(super) fn pen_closing(ctx: &DrawingToolContext, _event: Option<&canvas_tool::Event>) -> bool {
    ctx.pen.closing
}

/// 🔙️ Whether removing the last anchor leaves a draft behind.
pub(super) fn draft_keeps_anchors(ctx: &DrawingToolContext, _event: Option<&canvas_tool::Event>) -> bool {
    ctx.points.len() > 1
}

/// 🌱️ The first press of a pen draft: an anchor where it was made, or on the endpoint of the path it continues.
pub(super) fn start_pen(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(press) = pen_press(event) else { return };
    clear_draft(ctx);
    ctx.utility = press.pointer.utility.clone();
    let point = press.continuation.as_ref().map_or(press.pointer.world, |continuation| continuation.start);
    ctx.pen = DrawingPenDraft { continuation: press.continuation.clone(), anchor: 0, pull: if press.continuation.is_some() { PenPull::Continue } else { PenPull::Place }, press: press.raw, closing: false };
    ctx.cursor = point;
    push_anchor(ctx, point);
}

/// ➕️ A further press: on the first anchor (or the continued path's other end) it closes, on the last anchor it reshapes
/// that anchor's outgoing handle, elsewhere it places the next anchor (`shift` constrains it to 45° steps).
pub(super) fn place_anchor(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(press) = pen_press(event) else { return };
    let Some(last) = ctx.points.len().checked_sub(1) else { return };
    ctx.pen.press = press.raw;
    ctx.pen.closing = false;
    let target = match &ctx.pen.continuation {
        Some(continuation) => Some(continuation.other),
        None => (last > 0).then(|| ctx.points[0]),
    };
    if let Some(target) = target.filter(|target| distance(*target, press.raw) <= press.tolerance) {
        ctx.pen.closing = true;
        ctx.pen.pull = PenPull::Close;
        ctx.cursor = target;
        if ctx.pen.continuation.is_none() {
            ctx.pen.anchor = 0;
        } else if push_anchor(ctx, target) {
            ctx.pen.anchor = last + 1;
        }
        return;
    }
    if distance(ctx.points[last], press.raw) <= press.tolerance {
        ctx.handles[last][1] = ctx.points[last];
        ctx.pen.anchor = last;
        ctx.pen.pull = PenPull::Continue;
        ctx.cursor = ctx.points[last];
        return;
    }
    let point = if press.pointer.shift { constrain_angle(ctx.points[last], press.pointer.world) } else { press.pointer.world };
    ctx.cursor = point;
    if push_anchor(ctx, point) {
        ctx.pen.anchor = last + 1;
        ctx.pen.pull = PenPull::Place;
    }
}

/// 🤏️ One drag sample of a pressed anchor: past the threshold the pointer shapes its handles (`shift` constrains them to
/// 45° steps, `alt` breaks the pair).
pub(super) fn pull_anchor(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::PointerMove(sample)) = event else { return };
    let index = ctx.pen.anchor;
    if index >= ctx.points.len() || !sample.world.iter().all(|value| value.is_finite()) || distance(sample.world, ctx.pen.press) < sample.threshold {
        return;
    }
    let point = ctx.points[index];
    let pointer = if sample.constrained { constrain_angle(point, sample.world) } else { sample.world };
    let anchor = pull_handles(PenAnchor { point, incoming: ctx.handles[index][0], outgoing: ctx.handles[index][1] }, pointer, ctx.pen.pull, sample.centered);
    ctx.handles[index] = [anchor.incoming, anchor.outgoing];
    ctx.cursor = pointer;
}

/// 👻️ A hover sample of an open draft: the rubber band's end (`shift` constrains it from the last anchor).
pub(super) fn track_draft(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::PointerMove(sample)) = event else { return };
    ctx.cursor = match ctx.points.len().checked_sub(1) {
        Some(last) if ctx.utility == "pen" && sample.constrained => constrain_angle(ctx.points[last], sample.world),
        _ => sample.world,
    };
}

pub(super) fn remove_anchor(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    ctx.points.pop();
    ctx.handles.pop();
    ctx.pen.closing = false;
    ctx.pen.anchor = ctx.points.len().saturating_sub(1);
}

/// 🫳️ A lost press keeps the anchor it shaped and closes nothing.
pub(super) fn end_press(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    if ctx.pen.closing && ctx.pen.continuation.is_some() {
        ctx.points.pop();
        ctx.handles.pop();
        ctx.pen.anchor = ctx.points.len().saturating_sub(1);
    }
    ctx.pen.closing = false;
}

pub(super) fn discard_draft(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    clear_draft(ctx);
}

fn publish_draft(ctx: &mut DrawingToolContext, leaf: Option<DrawingMutation>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    if let Some(leaf) = leaf {
        sink.push(Command::Effect(ToolYield::upsert(DRAWING_TOOL_LEAF_KEY, leaf)));
        sink.push(Command::Effect(ToolYield::Commit));
    }
    clear_draft(ctx);
}

/// ✅️ Enter or a double click: the open pen path or polygon commits — fewer than two points yield nothing.
pub(super) fn yield_draft(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::CommitDraft(commit)) = event else { return };
    let leaf = draft_layer(&commit.base.document, ctx, false, commit.identity.clone());
    publish_draft(ctx, leaf, sink);
}

/// 🔁️ The release of the closing press commits the closed path.
pub(super) fn close_draft(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::PointerUp(release)) = event else { return };
    let leaf = draft_layer(&release.base.document, ctx, true, release.identity.clone());
    publish_draft(ctx, leaf, sink);
}

/// 🔎️ The path layer `id` with its world matrix, `None` when it is missing, hidden or locked through its ancestry.
fn editable_path<'a>(document: &'a DrawingSnapshot, id: &str) -> Option<(&'a semio_s_artifact_draw_drawing_model::DrawingPathBody, [f64; 6])> {
    let mut stack = vec![(&document.layers, 0usize, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0])];
    let mut remaining = 4_096usize;
    while let Some((layers, index, parent)) = stack.last_mut() {
        let Some(layer) = layers.get(*index) else {
            stack.pop();
            continue;
        };
        *index += 1;
        remaining = remaining.checked_sub(1)?;
        let parent = *parent;
        let base = semio_s_artifact_draw_drawing_model::layer_base(layer);
        if !base.visible || base.locked {
            continue;
        }
        let matrix = multiply(parent, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
        match layer {
            DrawingLayerNode::Path(path) if base.id.eq_str(id) => return Some((path, matrix)),
            DrawingLayerNode::Group(group) => stack.push((&group.children, 0, matrix)),
            _ => {}
        }
    }
    None
}

fn map_point([a, b, c, d, e, f]: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

const PEN_LOOKUP_NODES: usize = 16_384;
const PEN_LOOKUP_SEGMENTS: usize = 262_144;
/// ⏱️ Segments one pointer move adds to the pen lookup.
pub const PEN_LOOKUP_SLICE: usize = 4_096;
pub const PEN_LOOKUP_PRESS: usize = 65_536;

/// 🗺️ The selected editable paths under the pen: found by one walk of the document, then indexed a slice of segments per
/// pointer event. `document` tells documents without a scene identity apart.
pub struct DrawingPenLookup {
    pub ids: Vec<String>,
    pub document: usize,
    pub sources: Vec<(String, Vec<usize>, [f64; 6])>,
    pub path: usize,
    pub segment: usize,
    pub taken: usize,
    pub index: PenIndex,
}

fn path_at<'a>(document: &'a DrawingSnapshot, place: &[usize]) -> Option<&'a semio_s_artifact_draw_drawing_model::DrawingPathBody> {
    let (last, groups) = place.split_last()?;
    let mut layers = &document.layers;
    for index in groups {
        let DrawingLayerNode::Group(group) = layers.get(*index)? else { return None };
        layers = &group.children;
    }
    let DrawingLayerNode::Path(path) = layers.get(*last)? else { return None };
    Some(path)
}

impl DrawingPenLookup {
    pub fn new(document: &DrawingSnapshot, ids: &[String], key: usize) -> Self {
        let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let mut sources = Vec::new();
        let mut place = Vec::new();
        let mut stack = vec![(&document.layers, 0usize, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0])];
        let mut remaining = PEN_LOOKUP_NODES;
        while let Some((layers, next, parent)) = stack.last_mut() {
            let (index, parent) = (*next, *parent);
            let Some(layer) = layers.get(index).filter(|_| remaining > 0) else {
                stack.pop();
                place.pop();
                continue;
            };
            *next += 1;
            remaining -= 1;
            let base = semio_s_artifact_draw_drawing_model::layer_base(layer);
            if !base.visible || base.locked {
                continue;
            }
            let matrix = multiply(parent, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
            match layer {
                DrawingLayerNode::Path(_) => {
                    let id = base.id.to_string_owner();
                    if wanted.contains(id.as_str()) && semio_s_artifact_draw_drawing_geometry::inverse(matrix).is_some() {
                        sources.push((id, place.iter().copied().chain([index]).collect(), matrix));
                    }
                }
                DrawingLayerNode::Group(group) => {
                    place.push(index);
                    stack.push((&group.children, 0, matrix));
                }
                _ => {}
            }
        }
        Self { ids: ids.to_vec(), document: key, sources, path: 0, segment: 0, taken: 0, index: PenIndex::default() }
    }

    pub fn advance(&mut self, document: &DrawingSnapshot, mut budget: usize) {
        while budget > 0 && self.taken < PEN_LOOKUP_SEGMENTS {
            let Some((_, place, matrix)) = self.sources.get(self.path) else { return };
            let Some(path) = path_at(document, place) else { return };
            if self.segment == 0 {
                self.index.open_path(*matrix);
            }
            while budget > 0 {
                let Some(segment) = path.segments.get(self.segment) else { break };
                self.index.push(segment.clone());
                (self.segment, self.taken, budget) = (self.segment + 1, self.taken + 1, budget - 1);
            }
            if self.segment >= path.segments.len() {
                (self.path, self.segment) = (self.path + 1, 0);
            }
        }
    }
}

/// 🎯️ The selected open path with an endpoint within `tolerance` of `world`.
pub fn pen_continuation(lookup: &DrawingPenLookup, world: [f64; 2], tolerance: f64) -> Option<DrawingPenContinuation> {
    let (path, from_start, [start, other]) = lookup.index.open_end(world, tolerance)?;
    Some(DrawingPenContinuation { layer_id: lookup.sources.get(path)?.0.clone(), from_start, start, other })
}

/// 💡️ What the pen under the pointer would do, painted as a marker of its own shape at `at`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingPenHintKind {
    Close,
    Add,
    Remove,
    Convert,
}

/// 💡️ The pen marker and its world position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingPenHint {
    pub kind: DrawingPenHintKind,
    pub at: [f64; 2],
}

/// 🔎️ The anchor or edge of a selected path under `world`, with what a press there does: the ends of an open path are
/// left to continuing it unless `convert` is held.
pub fn selected_pen_target(lookup: &DrawingPenLookup, world: [f64; 2], tolerance: f64, convert: bool) -> Option<(usize, PenTarget, DrawingPenHint)> {
    let (path, target) = lookup.index.nearest(world, tolerance)?;
    let hint = match target {
        PenTarget::Segment { at, .. } => DrawingPenHint { kind: DrawingPenHintKind::Add, at },
        PenTarget::Anchor { at, .. } if convert => DrawingPenHint { kind: DrawingPenHintKind::Convert, at },
        PenTarget::Anchor { at, .. } if lookup.index.open_end(at, tolerance).is_some() => return None,
        PenTarget::Anchor { at, .. } => DrawingPenHint { kind: DrawingPenHintKind::Remove, at },
    };
    Some((path, target, hint))
}

/// ✒️ The geometry edit a pen press on a selected path makes.
pub fn pen_selection_edit(lookup: &DrawingPenLookup, document: &DrawingSnapshot, world: [f64; 2], tolerance: f64, convert: bool) -> Option<DrawingMutation> {
    let (ordinal, target, _) = selected_pen_target(lookup, world, tolerance, convert)?;
    let path = path_at(document, &lookup.sources.get(ordinal)?.1)?;
    let source = path.segments.iter().cloned().collect::<Vec<_>>();
    let segments = pen_path_edit(&source, target, convert)?;
    (segments != source).then(|| semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), segments.into()))
}

fn continued_geometry(document: &DrawingSnapshot, continuation: &DrawingPenContinuation, anchors: &[PenAnchor], closed: bool) -> Option<DrawingMutation> {
    let (path, matrix) = editable_path(document, &continuation.layer_id)?;
    let inverse = semio_s_artifact_draw_drawing_geometry::inverse(matrix)?;
    let local = anchors.iter().map(|anchor| PenAnchor { point: map_point(inverse, anchor.point), incoming: map_point(inverse, anchor.incoming), outgoing: map_point(inverse, anchor.outgoing) }).collect::<Vec<_>>();
    let source = path.segments.iter().cloned().collect::<Vec<_>>();
    let segments = continue_path(&source, continuation.from_start, &local, closed).ok()?;
    Some(semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), segments.into()))
}

/// 🖊️ The one mutation a finished draft yields: a continued path's new geometry, else a `create-layer` — `None` below two
/// points or without the identity a new layer needs.
pub(super) fn draft_layer(document: &DrawingSnapshot, ctx: &DrawingToolContext, closed: bool, identity: Option<semio_s_artifact_draw_drawing_model::identity::DrawingIdentity>) -> Option<DrawingMutation> {
    if ctx.points.len() < 2 {
        return None;
    }
    if let Some(continuation) = &ctx.pen.continuation {
        return continued_geometry(document, continuation, &pen_anchors(ctx), closed);
    }
    let identity = identity?;
    let mut layer = if ctx.utility == "pen" {
        create_drawing_path_layer(identity, "", pen_segments(&pen_anchors(ctx), closed).into_iter().collect())
    } else {
        DrawingLayerNode::Shape(semio_s_artifact_draw_drawing_model::DrawingShapeBody {
            base: semio_s_artifact_draw_drawing_model::default_layer_base(identity, ""),
            shape_kind: "polygon".into(),
            rect: None,
            ellipse: None,
            circle: None,
            line: None,
            polygon: Some(semio_s_artifact_draw_drawing_model::DrawingPolygon { points: ctx.points.iter().copied().collect() }),
        })
    };
    crate::initialize_appearance(&mut layer);
    Some(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(document.layers.len()), layer))
}

/// 👁️ The draft as the canvas paints it: the drafted curve, the rubber band to the pointer while no button is down and the
/// closing segment while closing.
pub fn draft_preview_segments(ctx: &DrawingToolContext, pressed: bool) -> Vec<PathSegment> {
    if ctx.points.is_empty() {
        return Vec::new();
    }
    if ctx.utility == "pen" {
        let mut anchors = pen_anchors(ctx);
        if !pressed {
            anchors.push(PenAnchor::corner(ctx.cursor));
        }
        return pen_segments(&anchors, ctx.pen.closing && ctx.pen.continuation.is_none());
    }
    let mut segments = pen_segments(&ctx.points.iter().copied().chain([ctx.cursor]).map(PenAnchor::corner).collect::<Vec<_>>(), false);
    if ctx.points.len() > 1 {
        segments.push(PathSegment::Close);
    }
    segments
}

//#endregion 🖊️PenDraft
