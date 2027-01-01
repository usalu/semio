//! 🖌️ Drawing session: the retained gesture session with its previews, grab preparation, point queries and the pointer entry points of the canvas tool.

use super::*;
use semio_s_artifact_draw_drawing_geometry::pick_depth::{below, picked};

//#region 🔖️DrawingSession
/// 🕹️ Owned snapshot of the framework's `"strokes"` and `"points"` selections, read once per dispatch and threaded through
/// `DrawingSession` to every command handler — decouples handlers from `semio_plugin::app::InteractionView`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingInteractionSnapshot {
    pub ids: Vec<String>,
    pub points: Vec<String>,
    /// ⚙️ The panel settings held as ids of the `"options"` domain.
    pub options: Vec<String>,
}

/// 🧪️ `app_commands!` dispatch context — the canvas tool, the preview tick counter, the current selections, the Canvas
/// window's state, the committed base of this dispatch and the retained hit-test and trace jobs.
pub struct DrawingSession {
    /// 🗣️ The label set of the locale the command was dispatched under, naming the layers it creates.
    pub labels: &'static semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels,
    pub identity_cancel:Option<semio_framework_job::CancelToken>,
    pub identity_checkpoints:u64,
    /// 🛠️ The canvas tool driving pointer gestures (ephemeral tool state, never history).
    pub tool: DrawingTool,
    /// 👻️ Monotone preview counter.
    pub(super) preview_seq: u64,
    /// 🕹️ Current `"strokes"` / `"points"` selection — set before every dispatch.
    pub interaction: DrawingInteractionSnapshot,
    pub active_utility_id: String,
    pub window_id: Option<String>,
    pub pending_retry: Option<(u64, Vec<String>)>,
    pub window_config: DrawingCanvasWindowConfig,
    pub window_transient: DrawingCanvasWindowTransient,
    /// 👆️ Whether the running gesture comes from a finger.
    pub touch: bool,
    /// 📢️ What the next dispatch tells the author about changes other authors made under the gesture.
    pub notice: Option<String>,
    /// 💡️ The hovered pen edit of a selected path, ephemeral.
    pub pen_hint: Option<DrawingPenHint>,
    /// 🗺️ The selected paths the pen hovers over, ephemeral.
    pub pen_lookup: Option<DrawingPenLookup>,
    /// 🧱️ The committed document and admission of the current dispatch, shared without a copy when the retained owner has it.
    pub base: Option<DrawingToolBase>,
    pub trace_pointer: Option<TracePointerJob>,
    pub source_identity:Option<semio_s_artifact_draw_drawing_scene::identity::SceneIdentity>,
    pub point_query: Option<DrawingPointQuery>,
    move_sample_cursor: usize,
    /// ✋️ Space is held: the running shape drag moves instead of resizing.
    pub translating: bool,
    pub node_marquee: Option<NodeMarquee>,
    pub snapping: DrawingSnapping,
    /// 🎚️ Inspector edits a drag is previewing, never history.
    pub field_preview: Vec<DrawingMutation>,
    /// ⏸️ The press of a held arrow key, painted like a drag until its release commits it.
    pub held_nudge: Option<HeldNudge>,
}

/// ⏸️ A held keyboard nudge: the selection and tool it started with, how far it has gone and what to paint.
#[derive(Clone, Debug, Default)]
pub struct HeldNudge {
    pub utility: String,
    pub ids: Vec<String>,
    pub points: Vec<String>,
    pub total: [f64; 2],
    pub transformation: Option<(Vec<String>, [f64; 6])>,
    pub node_translation: Option<DrawingNodeTranslation>,
}

type HeldNudges = (u64, std::collections::BTreeMap<u32, std::collections::BTreeMap<String, (HeldNudge, u64, String)>>);
static HELD_NUDGES: std::sync::Mutex<Option<HeldNudges>> = std::sync::Mutex::new(None);

fn with_held_nudges<R>(f: impl FnOnce(&mut HeldNudges) -> R) -> R {
    let mut store = HELD_NUDGES.lock().unwrap_or_else(|error| error.into_inner());
    f(store.get_or_insert_with(Default::default))
}

/// 🫴️ The held arrow-key press of one canvas window and the turn that last moved it.
pub fn held_nudge(instance: u32, window: Option<&str>, document: &str) -> Option<(HeldNudge, u64)> {
    let window = window?;
    with_held_nudges(|store| store.1.get(&instance).and_then(|windows| windows.get(window)).filter(|entry| entry.2 == document).map(|(held, turn, _)| (held.clone(), *turn)))
}

/// 📌️ Keeps one canvas press between its commands; `None` ends that window's press.
pub fn keep_held_nudge(instance: u32, window: Option<&str>, document: &str, held: Option<HeldNudge>) {
    let Some(window) = window else { return };
    with_held_nudges(|store| match held {
        Some(held) => {
            store.0 += 1;
            let turn = store.0;
            store.1.entry(instance).or_default().insert(window.to_owned(), (held, turn, document.to_owned()));
        }
        None => { if let Some(windows) = store.1.get_mut(&instance) { windows.remove(window); if windows.is_empty() { store.1.remove(&instance); } } }
    })
}

/// 🧹️ Removes only the exact held press observed by the failing command.
pub fn clear_held_nudge_if_turn(instance:u32,window:Option<&str>,document:&str,turn:u64) {
    let Some(window)=window else {return};
    with_held_nudges(|store| {
        if let Some(windows)=store.1.get_mut(&instance) {
            if windows.get(window).is_some_and(|entry|entry.1==turn && entry.2==document) {windows.remove(window);}
            if windows.is_empty() {store.1.remove(&instance);}
        }
    });
}

type OpenDrafts = std::collections::BTreeMap<u32, std::collections::BTreeMap<String, (String, String)>>;
static OPEN_DRAFTS: std::sync::Mutex<Option<OpenDrafts>> = std::sync::Mutex::new(None);

fn with_open_drafts<R>(f: impl FnOnce(&mut OpenDrafts) -> R) -> R {
    let mut drafts = OPEN_DRAFTS.lock().unwrap_or_else(|error| error.into_inner());
    f(drafts.get_or_insert_with(Default::default))
}

/// 🖊️ Remembers the tool of an open draft in one canvas window.
pub fn keep_open_draft(instance: u32, window: Option<&str>, document: &str, utility: Option<&str>) {
    let Some(window) = window else { return };
    with_open_drafts(|drafts| match utility {
        Some(utility) => {
            let windows = drafts.entry(instance).or_default();
            if !windows.get(window).is_some_and(|(owner, open)| owner == document && open == utility) {
                windows.insert(window.to_owned(), (document.to_owned(), utility.to_owned()));
            }
        }
        None => { if let Some(windows) = drafts.get_mut(&instance) { windows.remove(window); if windows.is_empty() { drafts.remove(&instance); } } }
    })
}

/// 🔑️ Whether this canvas window's draft owns its editing keys.
pub fn draft_is_open(instance: u32, window: Option<&str>, document: &str, utility: &str) -> bool {
    let Some(window) = window else { return false };
    with_open_drafts(|drafts| drafts.get(&instance).and_then(|windows| windows.get(window)).is_some_and(|(owner, open)| owner == document && open == utility))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawingGesturePreviewPhase {
    Move,
    Marquee,
    Shape,
    Draft,
    Sketch,
    Paint,
    #[default]
    Idle,
}

/// 👁️ What the Canvas window paints of an in-flight gesture — derived from the tool's context only, never history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingGesturePreview {
    /// 🪪️ The program instance that shows the drawing; with the drawing's id it names what the layers show.
    pub instance: u32,
    /// 👻️ Outlines, in drawing coordinates, of a path operation that is not applied yet.
    pub outlines: Vec<Vec<PathSegment>>,
    pub sequence: u64,
    pub phase: DrawingGesturePreviewPhase,
    pub context: DrawingToolContext,
    pub transformation: Option<(Vec<String>,[f64;6])>,
    /// 👯️ The drag holds the duplicate modifier: the originals stay and the transformation places their copies.
    pub duplicate: bool,
    pub node_translation: Option<DrawingNodeTranslation>,
    /// 🌈️ The layer, paint slot and gradient a handle drag would commit.
    pub gradient: Option<(String, DrawingPaintSlot, FillStyle)>,
    /// 🧵️ The text whose start-offset handle is dragged, with the reference it would commit.
    pub text_path: Option<(String, semio_s_artifact_draw_drawing_model::text_path::DrawingTextPath)>,
    /// 🧲️ The snapping guide lines `[x1, y1, x2, y2]` of the current sample.
    pub guides: Vec<[f64;4]>,
    /// 🖱️ Whether the button is down on a pen anchor, so no rubber band follows the pointer.
    pub pressed: bool,
    /// 💡️ What the pen under the pointer would do.
    pub pen_hint: Option<DrawingPenHint>,
    /// 🔤️ The text the window is typing; its layer is not painted underneath.
    pub text_edit: Option<DrawingTextEdit>,
    /// ✂️ The image being cropped on the canvas.
    pub crop: Option<DrawingCropPreview>,
    /// 👥️ What other authors have selected and are doing right now.
    pub peers: Vec<DrawingPeerGesture>,
    /// 🎚️ The inspector edits a drag is previewing.
    pub effect: Vec<DrawingMutation>,
}

/// 👤️ One other author's selection and gesture in flight, painted in their colour and never stored.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingPeerGesture {
    pub color: u8,
    pub name: String,
    pub selected: Vec<String>,
    pub outline: Vec<f64>,
    pub breaks: Vec<f64>,
    pub transform: Option<[f64; 6]>,
}

/// 〰️ The polylines `segments` draw, one per contour, curves flattened and closed contours closed.
pub fn contours(segments: &[PathSegment]) -> Vec<Vec<[f64; 2]>> {
    let mut contours: Vec<Vec<[f64; 2]>> = Vec::new();
    for segment in semio_s_artifact_draw_drawing_geometry::flatten_segments_to_lines(segments) {
        match segment {
            PathSegment::Move { to } => contours.push(vec![to]),
            PathSegment::Line { to } => match contours.last_mut() { Some(contour) => contour.push(to), None => contours.push(vec![to]) },
            PathSegment::Close => { if let Some(contour) = contours.last_mut() { let start = contour.first().copied(); contour.extend(start); } }
            _ => {}
        }
    }
    contours
}

/// 👻️ What other authors see of one gesture in flight: its outline as flat `[x, y, …]` points in drawing coordinates with
/// the point index where each further contour starts, or the matrix it applies to the selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingSharedGesture {
    pub outline: Vec<f64>,
    pub breaks: Vec<f64>,
    pub transform: Vec<f64>,
}

/// 🪢️ The most points and contours a shared gesture outline carries.
pub const DRAWING_PRESENCE_POINTS: usize = 256;
pub const DRAWING_PRESENCE_CONTOURS: usize = 32;

/// 🪡️ At most DRAWING_PRESENCE_CONTOURS `contours` as one bounded outline to a tenth of a drawing unit: every `stride`-th
/// point of each, the first and last of each kept.
pub fn presence_outline(contours: &[Vec<[f64; 2]>]) -> DrawingSharedGesture {
    let kept: Vec<&Vec<[f64; 2]>> = contours.iter().filter(|contour| !contour.is_empty()).take(DRAWING_PRESENCE_CONTOURS).collect();
    let stride = kept.iter().map(|contour| contour.len()).sum::<usize>().div_ceil(DRAWING_PRESENCE_POINTS - 2 * DRAWING_PRESENCE_CONTOURS).max(1);
    let mut shared = DrawingSharedGesture::default();
    for contour in kept {
        if !shared.outline.is_empty() { shared.breaks.push((shared.outline.len() / 2) as f64); }
        let last = contour.len() - 1;
        let tail = (last % stride != 0).then(|| contour[last]);
        shared.outline.extend(contour.iter().copied().step_by(stride).chain(tail).flat_map(|point| point.map(|value| (value * 10.0).round() / 10.0)));
    }
    shared
}

/// 📍️ The points a node drag moves and its world offset so far.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingNodeTranslation {
    pub targets:Vec<DrawingPathPointTarget>,
    pub delta:[f64;2],
}

pub struct NodeMarquee {
    layer_ids:Vec<String>,
    pub current:Vec<String>,
    pub mode:points::PointPickMode,
}

/// ✊️ Resolves what a select press grabs, in bounded steps: every selected layer found in document order, a layer inside
/// an already grabbed group dropped (it moves with the group). A removed, locked or hidden one drops out while others
/// remain and is reported; a grab of only locked or hidden layers, and a singular ancestry, are refused.
pub(super) struct LayerGrabPreparation {
    pub ids: Vec<String>,
    pub next: Option<TracePath>,
    pub found: usize,
    pub targets: Vec<(TracePath, PagedUtf8<{usize::MAX}>)>,
    pub handle: Option<(usize, [f64; 4])>,
    pub(super) blocked: bool,
}

fn next_layer_path(document: &DrawingSnapshot, mut path: TracePath) -> Option<TracePath> {
    if matches!(drawing_layer_at_path(&document.layers,&path),Some(DrawingLayerNode::Group(group)) if !group.children.is_empty()) { return path.child(0); }
    loop {
        let depth=usize::from(path.len).checked_sub(1)?;
        let count=if depth==0 { document.layers.len() } else {
            let mut parent=path; parent.len-=1;
            match drawing_layer_at_path(&document.layers,&parent)? { DrawingLayerNode::Group(group)=>group.children.len(),_=>0 }
        };
        if usize::from(path.indices[depth])+1<count {
            path.indices[depth]=path.indices[depth].checked_add(1)?;
            return Some(path);
        }
        path.len-=1;
    }
}

/// 🧵️ Path vertices one press step samples while it looks for the start-offset handle.
const TEXT_PATH_PRESS_STEP: usize = 2048;
/// ✏️ The tools a person keeps drawing with: they stay active after a creation, whatever `keep_tool_active` says.
const FREEHAND_UTILITIES: [&str; 4] = ["pencil", "brush", "eraser", "pen"];

/// 🌈️ The gradient handle a select press hits on the one selected, unlocked and visible layer with a gradient fill.
pub(super) fn gradient_grab(document: &DrawingSnapshot, ids: &[String], paths: &[TracePath], start: [f64; 2], tolerance: f64, slot: DrawingPaintSlot) -> Option<DrawingGrab> {
    let [layer_id] = ids else { return None };
    let path = *paths.iter().find(|path| drawing_layer_at_path(&document.layers, path).is_some_and(|layer| trace_layer_base(layer).id.eq_str(layer_id)))?;
    let mut prefix = path;
    while prefix.len > 0 {
        let base = trace_layer_base(drawing_layer_at_path(&document.layers, &prefix)?);
        if base.locked || !base.visible { return None; }
        prefix.len -= 1;
    }
    let attributes = &trace_layer_base(drawing_layer_at_path(&document.layers, &path)?).attributes;
    let source = slot.paint(attributes)?;
    let matrix = trace_path_matrix(&document.layers, &path)?;
    let part = gradient_hit(&gradient_handles(source, matrix, tolerance)?, start, tolerance)?;
    Some(DrawingGrab::Gradient { layer_id: layer_id.clone(), slot, path: path.indices().collect(), source: source.clone(), matrix, part, tolerance })
}

impl LayerGrabPreparation {
    pub fn new(document: &DrawingSnapshot, ids: Vec<String>, handle: Option<(usize, [f64; 4])>) -> Self {
        Self { ids, next: (!document.layers.is_empty()).then(|| TracePath::root(0)).flatten(), found: 0, targets: Vec::new(), handle, blocked: false }
    }

    pub(super) fn advance(&mut self, document: &DrawingSnapshot) -> Result<bool,Fault> {
        let next=if self.found==self.ids.len() { None } else { self.next };
        let Some(path)=next else {
            if self.blocked && self.targets.is_empty() { return Err(Fault::from("drawing.layer.unlock-and-show-the-selected-layers-before-moving")); }
            return Ok(true);
        };
        let layer=drawing_layer_at_path(&document.layers,&path).ok_or_else(||Fault::from("drawing.operation.selected-ancestry-changed"))?;
        if matches!(layer,DrawingLayerNode::Group(group) if !group.children.is_empty()) && usize::from(path.len)>=TRACE_POINTER_MAX_DEPTH { return Err(Fault::from("drawing.selection.selection-exceeds-the-gesture-traversal-depth")); }
        self.next=next_layer_path(document,path);
        let base=trace_layer_base(layer);
        if !self.ids.iter().any(|id|base.id.eq_str(id)) { return Ok(false); }
        self.found+=1;
        if self.targets.iter().any(|(target,_)|semio_s_artifact_draw_drawing_geometry::translation::path_contains(&target.indices[..usize::from(target.len)],&path.indices[..usize::from(path.len)])) { return Ok(false); }
        let mut prefix=path;
        while prefix.len>0 {
            let ancestor=trace_layer_base(drawing_layer_at_path(&document.layers,&prefix).ok_or_else(||Fault::from("drawing.operation.selected-ancestry-changed"))?);
            if ancestor.locked || !ancestor.visible { self.blocked=true; return Ok(false); }
            prefix.len-=1;
        }
        let mut parent_path=path; parent_path.len-=1;
        let parent=trace_path_matrix(&document.layers,&parent_path).ok_or_else(||Fault::from("drawing.transform.selected-parent-transform-is-unavailable"))?;
        if semio_s_artifact_draw_drawing_geometry::inverse(parent).is_none() { return Err(Fault::from("drawing.transform.cannot-move-through-a-singular-transform")); }
        self.targets.push((path,base.id.clone()));
        Ok(false)
    }

    pub fn grab(self) -> DrawingGrab {
        DrawingGrab::Layers { targets: self.targets.into_iter().map(|(_, id)| id).collect(), handle: self.handle }
    }
}

pub struct DrawingPointQuery {
    pub command_id: &'static str,
    pub cursor: TracePointerJob,
    pub hover: bool,
    pub merge: String,
    pub marquee: bool,
    pub traversal_complete: bool,
    pub drag_start: Option<[f64;2]>,
    pub constrained: bool,
    pub centered: bool,
    grab_preparation: Option<LayerGrabPreparation>,
    text_path: Option<semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathPreparation>,
    text_path_checked: bool,
    grab_prepared: bool,
    pub preserve_selection: bool,
    /// 🪆️ A Ctrl/Cmd pick reaches the leaf inside groups; an Alt pick reaches the layer under the selected one.
    pub pick_deep: bool,
    pub pick_below: bool,
    /// 🚪️ A double-click on the selected group reaches the layer of it under the pointer.
    pub pick_enter: bool,
    pub pick_resolved: bool,
    pub sample: bool,
    /// 🔤️ Where the text tool was clicked: edit the text hit there, else place a new one.
    pub text_at: Option<[f64;2]>,
    pub node_selection: Option<Vec<String>>,
    area_current:Vec<String>,
    pub point_pick_mode: points::PointPickMode,
    target_cursor: usize,
    pub targets: String,
}

pub enum DrawingQueryPublication {
    Pending,
    Complete(String),
    Fault,
}

impl DrawingPointQuery {
    pub fn new(command_id: &'static str, cursor: TracePointerJob, hover: bool, merge: String, marquee: bool) -> Self {
        Self { text_path: None, text_path_checked: false, command_id, cursor, hover, merge, marquee, traversal_complete: false, pick_deep: false, pick_below: false, pick_enter: false, pick_resolved: false, sample: false, text_at: None, drag_start: None, constrained:false, centered:false, grab_preparation: None, grab_prepared: false, preserve_selection: false, node_selection:None, area_current:Vec::new(), point_pick_mode:points::PointPickMode::Replace, target_cursor: 0, targets: String::with_capacity(DRAWING_QUERY_TARGET_BYTES) }
    }

    pub fn publication_step(&mut self) -> DrawingQueryPublication {
        if self.targets.is_empty() {
            self.targets.push('[');
        }
        let id = if let Some(selection)=&self.node_selection {
            selection.get(self.target_cursor)
        } else if self.marquee {
            self.cursor.hits.get(self.target_cursor)
        } else if self.target_cursor == 0 {
            self.cursor.best.as_ref().map(|candidate| &candidate.layer_id)
        } else {
            None
        };
        if let Some(id) = id {
            let id = semio_framework_pack_json::to_json_string(id);
            let prefix = if self.target_cursor == 0 { "" } else { "," };
            let granularity=if self.node_selection.is_some() {DRAWING_POINT_GRANULARITY}else {DRAWING_INTERACTION_GRANULARITY};
            let item = format!("{prefix}{{\"granularity\":\"{granularity}\",\"id\":{id}}}");
            if self.targets.len().checked_add(item.len()).is_none_or(|bytes| bytes >= DRAWING_QUERY_TARGET_BYTES) {
                return DrawingQueryPublication::Fault;
            }
            self.targets.push_str(&item);
            self.target_cursor += 1;
            return DrawingQueryPublication::Pending;
        }
        if self.targets.len().checked_add(1).is_none_or(|bytes| bytes > DRAWING_QUERY_TARGET_BYTES) {
            return DrawingQueryPublication::Fault;
        }
        self.targets.push(']');
        DrawingQueryPublication::Complete(std::mem::take(&mut self.targets))
    }
}

/// 🔓️ The layer `id` while it and every group around it exist, are visible and unlocked.
fn reachable_layer<'a>(document: &'a DrawingSnapshot, id: &str) -> Option<&'a DrawingLayerNode> {
    for link in layer_chain(document, id) {
        let base = semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(document, &link)?);
        if base.locked || !base.visible { return None; }
    }
    semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id)
}

/// 🧬️ Whether `id` is still a reachable path with the segments it had in `previous`.
fn unchanged_path(previous: &DrawingSnapshot, next: &DrawingSnapshot, id: &str) -> bool {
    matches!((semio_s_artifact_draw_drawing_model::find_drawing_layer(previous, id), reachable_layer(next, id)), (Some(DrawingLayerNode::Path(before)), Some(DrawingLayerNode::Path(after))) if before.segments == after.segments)
}

/// 🚪️ The group the author has entered: the reachable group around the first selected layer, `None` at the top level.
pub fn entered_group(document: &DrawingSnapshot, selection: &[String]) -> Option<String> {
    let mut chain = layer_chain(document, selection.first()?);
    chain.pop()?;
    let group = chain.pop()?;
    reachable_layer(document, &group).is_some().then_some(group)
}

/// 👨‍👩‍👧️ Every layer id inside the group `id`, at any depth.
pub fn group_members(document: &DrawingSnapshot, id: &str) -> std::collections::BTreeSet<String> {
    let mut members = std::collections::BTreeSet::new();
    let mut stack: Vec<&DrawingLayerNode> = semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id).into_iter().collect();
    while let Some(layer) = stack.pop() {
        if let DrawingLayerNode::Group(group) = layer {
            for child in group.children.iter() {
                members.insert(semio_s_artifact_draw_drawing_model::layer_base(child).id.to_string_owner());
                stack.push(child);
            }
        }
    }
    members
}

/// 🌍️ The matrix that takes the coordinates of layer `id` to the drawing: its own transform under every group's.
pub fn layer_world_matrix(document: &DrawingSnapshot, id: &str) -> [f64; 6] {
    layer_chain(document, id).iter().filter_map(|link| semio_s_artifact_draw_drawing_model::find_drawing_layer(document, link)).fold([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |world, layer| {
        semio_s_artifact_draw_drawing_geometry::multiply(world, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&semio_s_artifact_draw_drawing_model::layer_base(layer).transform))
    })
}

/// 📍️ `point` under the affine matrix `[a, b, c, d, e, f]`.
pub fn placed_point([a, b, c, d, e, f]: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

/// 🔲️ The four corners of the box around `local` points, carried by `matrix`: a box that turns and shears with its group.
pub fn transformed_box(local: impl IntoIterator<Item = [f64; 2]>, matrix: [f64; 6]) -> Option<[[f64; 2]; 4]> {
    let [x, y, r, b] = local.into_iter().fold(None, |bounds: Option<[f64; 4]>, [px, py]| Some(bounds.map_or([px, py, px, py], |[x, y, r, b]| [x.min(px), y.min(py), r.max(px), b.max(py)])))?;
    Some([[x, y], [r, y], [r, b], [x, b]].map(|corner| placed_point(matrix, corner)))
}

/// 📥️ Lands the layers `emit` creates at the top level inside the entered group instead, where they keep their place on
/// the canvas.
pub fn place_in_entered_group(document: &DrawingSnapshot, selection: &[String], emit: &mut Emit<DrawingMutation, NoConfigMutation>) {
    let Some(group) = entered_group(document, selection) else { return };
    let Some(DrawingLayerNode::Group(body)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(document, &group) else { return };
    let world = layer_world_matrix(document, &group);
    let Some(inverse) = semio_s_artifact_draw_drawing_geometry::inverse(world) else { return };
    let mut index = body.children.len();
    for mutation in emit.artifact_mutations.iter_mut() {
        let DrawingMutation::CreateLayer(create) = mutation else { continue };
        if create.parent_id.is_some() { continue; }
        create.parent_id = Some(group.as_str().into());
        create.index = Some(index);
        index += 1;
        if world != [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
            let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut create.layer);
            let placed = semio_s_artifact_draw_drawing_geometry::multiply(inverse, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
            base.transform = semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(placed);
        }
    }
}

/// 🪆️ The ids from the top level down to `id`.
pub fn layer_chain(document: &DrawingSnapshot, id: &str) -> Vec<String> {
    let mut chain = Vec::new();
    let mut next = semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id).map(|layer| semio_s_artifact_draw_drawing_model::layer_base(layer).id.clone());
    while let Some(id) = next {
        next = semio_s_artifact_draw_drawing_model::find_drawing_layer_location(document, &id).and_then(|location| location.parent_id);
        chain.push(id.to_string_owner());
    }
    chain.reverse();
    chain
}

/// 🎯️ Turns the leaves a layer pick hit into the layers it selects: the child of the group the selection lives in (else
/// the top-level layer), the leaf itself for a deep pick, or the layer under the selected one.
fn resolve_pick(query: &mut DrawingPointQuery, document: &DrawingSnapshot, ids: &[String]) {
    if query.pick_resolved || query.cursor.node_editing || query.cursor.node_area || query.sample || query.text_at.is_some() { return; }
    query.pick_resolved = true;
    let context = if query.pick_enter { ids.first().cloned() } else { ids.first().map(|id| layer_chain(document, id)).and_then(|chain| chain.len().checked_sub(2).map(|at| chain[at].clone())) };
    let resolve = |id: &str, deep: bool| {
        let chain = layer_chain(document, id);
        let chain = chain.iter().map(String::as_str).collect::<Vec<_>>();
        picked(&chain, context.as_deref(), deep).map(str::to_string)
    };
    if query.marquee {
        let mut chosen: Vec<String> = Vec::new();
        let deep = query.pick_deep;
        for hit in query.cursor.hits.iter() {
            if let Some(id) = resolve(hit, deep) { if !chosen.contains(&id) { chosen.push(id); } }
        }
        let mut hits = semio_plugin::UiFixedList::default();
        for id in chosen { let _ = hits.try_push(id); }
        query.cursor.hits = hits;
        return;
    }
    let under = if query.pick_below { query.cursor.hits.iter().filter_map(|hit| resolve(hit, false)).collect::<Vec<_>>() } else { Vec::new() };
    let under = under.iter().rev().map(String::as_str).collect::<Vec<_>>();
    let deep = query.pick_deep;
    let Some(best) = query.cursor.best.as_mut() else { return };
    let current = ids.first().map(String::as_str);
    let lower = if query.drag_start.is_some() { current.filter(|current| under.contains(current)) } else { below(&under, current) };
    if let Some(id) = lower.map(str::to_string).or_else(|| resolve(&best.layer_id, deep)) { best.layer_id = id; }
}

/// 🖱️ The query of one click: Shift adds, Ctrl/Cmd picks inside groups (toggling with Shift), Alt picks under the
/// selected layer. Node editing keeps its own modifiers.
fn clicked(command_id: &'static str, cursor: TracePointerJob, pointer: &DrawingPointer) -> DrawingPointQuery {
    let deep = (pointer.ctrl || pointer.meta) && pointer.utility != "editNodes";
    let merge = if !deep { selection_merge_mode(pointer.shift, pointer.ctrl, pointer.meta) } else if pointer.shift { "invertive" } else { "replace" };
    let mut query = DrawingPointQuery::new(command_id, cursor, false, merge.into(), false);
    query.pick_deep = deep;
    query.pick_below = pointer.alt && pointer.utility != "editNodes";
    query
}

/// 📍️ The point ids a committed node drag leaves selected: every dragged point re-bound to its path's moved geometry.
pub fn drawing_rebound_points(base: &DrawingSnapshot, leaf: &DrawingMutation) -> Result<Vec<String>, Fault> {
    let DrawingMutation::DragPathPoints(drag) = leaf else { return Ok(Vec::new()) };
    let mut moved = base.clone();
    semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut moved, leaf).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    let mut rebound = Vec::with_capacity(drag.targets.len());
    for target in &drag.targets {
        let Some(DrawingLayerNode::Path(path)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(&moved, &target.layer_id) else { continue };
        let geometry = points::geometry_id(&path.segments).ok_or_else(|| Fault::from("drawing.path.invalid-moved-path-geometry"))?;
        rebound.push(points::point_id(&target.layer_id, &geometry, target.index, target.point).ok_or_else(|| Fault::from("drawing.path.invalid-selected-point"))?);
    }
    Ok(rebound)
}

impl Default for DrawingSession {
    fn default() -> Self {
        Self::new(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_DEFAULT_UTILITY, "")
    }
}

impl DrawingSession {
    pub fn with_identity_control<T>(&mut self,operation:impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>)->Result<T,Fault>)->Result<T,Fault>{
        let cancel=self.identity_cancel.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing identity requires its caller cancellation scope"))?;
        let checkpoints=&mut self.identity_checkpoints;
        let mut observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|{*checkpoints=checkpoints.saturating_add(1);};
        semio_s_artifact_draw_drawing_io::text::identity::control::with_identity_control(cancel,1024*1024,&mut observer,operation)
    }

    /// 🚀️ A session at rest for `active_utility_id`, its canvas tool minting from `authoring_seed`.
    pub fn new(active_utility_id: &str, authoring_seed: &str) -> Self {
        Self {
            labels: &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,
            tool: DrawingTool::start(active_utility_id, authoring_seed),
            identity_cancel:None,identity_checkpoints:0,
            preview_seq: 0,
            field_preview: Vec::new(),
            held_nudge: None,
            interaction: DrawingInteractionSnapshot::default(),
            active_utility_id: active_utility_id.into(),
            window_id: None,
            pending_retry: None,
            window_config: DrawingCanvasWindowConfig::default(),
            window_transient: DrawingCanvasWindowTransient::default(),
            touch: false,
            notice: None,
            pen_hint: None,
            pen_lookup: None,
            base: None,
            trace_pointer: None,
            source_identity:None,
            point_query: None,
            move_sample_cursor: 0,
            translating: false,
            node_marquee: None,
            snapping: DrawingSnapping::default(),
        }
    }

    /// 🧱️ The committed base a tool commit yields against: the retained owner's shared document, else a copy of `doc`.
    pub fn tool_base(&self, doc: &ArtifactView<'_, DrawingSnapshot>) -> DrawingToolBase {
        self.base.clone().unwrap_or_else(|| DrawingToolBase { document: Arc::new(doc.snapshot.clone()), operation: doc.operation_optional().cloned() })
    }

    /// 👆️ How many screen pixels around a point a press hits: the wider radius under a finger.
    pub fn pick_pixels(&self) -> f64 {
        if self.touch { DRAWING_TOUCH_PICK_TOLERANCE_PX } else { DRAWING_PICK_TOLERANCE_PX }
    }

    /// 🖱️ Whether this window still owns an unfinished gesture or a deferred press.
    pub fn has_live_gesture(&self) -> bool {
        !self.tool.at_rest() || self.point_query.is_some() || self.trace_pointer.is_some() || self.pending_retry.is_some()
    }

    pub fn continues_unarmed_tool(&self) -> bool {
        self.has_live_gesture() && semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&self.active_utility_id.as_str())
    }

    pub(super) fn threshold(&self) -> f64 {
        DRAWING_MARQUEE_THRESHOLD_PX / self.window_config.viewport.zoom.max(1e-6)
    }

    pub(super) fn tolerance(&self) -> f64 {
        self.pick_pixels() / self.window_config.viewport.zoom.max(1e-6)
    }

    pub(super) fn step(&mut self, event: canvas_tool::Event) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let step = self.tool.send(event);
        self.preview_seq = self.preview_seq.wrapping_add(1);
        let mut emit = drawing_tool_emit(step)?;
        if self.window_config.keep_tool_active || FREEHAND_UTILITIES.contains(&self.active_utility_id.as_str()) {
            emit.effects.retain(|effect| !matches!(effect, semio_plugin::kernel::Effect::SetActiveTool { .. }));
        }
        Ok(emit)
    }

    /// 🖱️ One press on the canvas.
    pub fn press(&mut self, mut pointer: DrawingPointer) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        if self.tool.matches("cropping") {
            self.snapping.guides.clear();
            let press = DrawingCropPress { world: pointer.world, tolerance: self.tolerance() };
            return self.step(canvas_tool::Event::CropPress(press));
        }
        let raw = pointer.world;
        self.snap_press(&mut pointer);
        if pointer.utility == "pen" {
            return self.press_pen(pointer, raw);
        }
        self.step(canvas_tool::Event::PointerDown(pointer))
    }

    /// ↔️ One pointer sample with the live transform modifiers (shift constrains, alt centres).
    pub fn sample(&mut self, world: [f64; 2], constrained: bool, centered: bool) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        if !world.iter().all(|value| value.is_finite()) {
            return Ok(Emit::default());
        }
        let threshold = self.threshold();
        let world = if ["pressing", "dragging", "shaping", "drafting"].iter().any(|state| self.tool.matches(state)) { self.snap_pointer(world, constrained, centered) } else { world };
        self.step(canvas_tool::Event::PointerMove(DrawingPointerMove { world, threshold, constrained, centered, skewed: self.snapping.suspended, translating: self.translating }))
    }

    /// ✍️ One batch of freehand samples, fitted to two screen pixels.
    pub fn sketch(&mut self, samples: Vec<[f64; 2]>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        self.snapping.guides.clear();
        let tolerance = self.threshold() / 2.0;
        self.step(canvas_tool::Event::Sketch(DrawingSketch { samples, tolerance }))
    }

    /// 🖌️ One batch of brush or eraser samples; only the brush answers to pen pressure.
    pub fn paint(&mut self, samples: Vec<([f64; 2], Option<f64>)>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        self.snapping.guides.clear();
        let pixel = self.threshold() / 4.0;
        let erasing = self.tool.context().utility == "eraser";
        let options = if erasing { BrushOptions { size: self.window_config.eraser_size, smoothing: 0.0, thinning: 0.0 } } else { self.window_config.brush_options() };
        let samples = if erasing { samples.into_iter().map(|(point, _)| (point, None)).collect() } else { samples };
        self.step(canvas_tool::Event::Paint(DrawingPaint { samples, options, pixel }))
    }

    /// 🧽️ Ends an eraser trail: the gesture leaves no trace itself and asks for one cancellable `erasePaths` operation.
    fn release_eraser(&mut self, end: [f64; 2]) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let Some(mut stroke) = self.tool.context().brush.clone() else { return Ok(self.cancel()) };
        stroke.end(end);
        let trail = stroke.nodes().iter().map(|node| [node[0], node[1]]).collect::<Vec<_>>();
        let mut emit = self.step(canvas_tool::Event::Escape)?;
        emit.effects.push(erase_effect(trail, self.window_config.eraser_size / 2.0));
        Ok(emit)
    }

    /// 🎚️ The newest value wins: the canvas paints these edits until they commit or Escape drops them.
    pub fn preview_fields(&mut self, operations: Vec<DrawingMutation>) {
        if self.field_preview != operations {
            self.field_preview = operations;
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
    }

    /// ⏸️ Keeps the held nudge and repaints it.
    pub fn hold_nudge(&mut self, held: HeldNudge) {
        self.held_nudge = Some(held);
        self.preview_seq = self.preview_seq.wrapping_add(1);
    }

    /// ⏏️ Takes the held nudge off the canvas.
    pub fn drop_held_nudge(&mut self) -> Option<HeldNudge> {
        let held = self.held_nudge.take();
        if held.is_some() {
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
        held
    }

    /// 🚪️ Escape: a drag aborts with zero trace, a marquee, shape or draft is dropped, a node marquee forgotten.
    pub fn escape(&mut self) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        self.node_marquee = None;
        self.preview_fields(Vec::new());
        self.drop_held_nudge();
        self.step(canvas_tool::Event::Escape)
    }

    /// 🚫️ A cancelled release (pointer left the canvas, capture lost): the live gesture aborts with zero trace and nothing
    /// is selected, picked or committed; a click-sequenced draft keeps its anchors.
    pub fn cancel(&mut self) -> Emit<DrawingMutation, NoConfigMutation> {
        if self.tool.matches("pulling") || self.tool.matches("cropping") {
            let _ = self.tool.send(canvas_tool::Event::PressLost);
            self.preview_seq = self.preview_seq.wrapping_add(1);
        } else if !self.tool.matches("drafting") {
            self.node_marquee = None;
            let _ = self.tool.abort(ToolAbortReason::CaptureLost);
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
        Emit::default()
    }

    /// 📡️ What other authors see of the gesture in flight: its outline, or the matrix it applies to the selection.
    pub fn shared_gesture(&self) -> DrawingSharedGesture {
        let preview = self.preview();
        let context = &preview.context;
        let segments = match preview.phase {
            DrawingGesturePreviewPhase::Move => {
                let mut shared = presence_outline(&self.reshaped_contours(preview.node_translation.as_ref()));
                shared.transform = preview.transformation.map(|(_, matrix)| matrix.to_vec()).unwrap_or_default();
                return shared;
            }
            DrawingGesturePreviewPhase::Marquee => {
                let ([x, y], [r, b]) = (context.start, context.cursor);
                let points = if context.method == "lasso" { context.points.iter().copied().chain([context.cursor]).collect() } else { vec![[x, y], [r, y], [r, b], [x, b], [x, y]] };
                return presence_outline(&[points]);
            }
            DrawingGesturePreviewPhase::Paint => return presence_outline(&[context.brush.as_ref().map(semio_s_artifact_draw_drawing_geometry::brush::BrushStroke::outline).unwrap_or_default()]),
            DrawingGesturePreviewPhase::Shape => {
                let (start, end) = semio_s_artifact_draw_drawing_geometry::generators::constrain_drag(&context.utility, context.start, context.cursor, context.constrained, context.centered);
                semio_s_artifact_draw_drawing_geometry::generators::generator_segments(&context.utility, start, end, self.window_config.generator_options()).unwrap_or_else(|| crate::shape_preview_segments(&context.utility, start, end).iter().cloned().collect())
            }
            DrawingGesturePreviewPhase::Sketch => context.sketch.as_ref().map(crate::sketch_preview_segments).unwrap_or_default(),
            DrawingGesturePreviewPhase::Draft => crate::draft_preview_segments(context, preview.pressed),
            DrawingGesturePreviewPhase::Idle => Vec::new(),
        };
        presence_outline(&contours(&segments))
    }

    /// 🔷️ Every path a node drag reshapes, as it would look after the drag, in drawing coordinates; bounded in contours.
    fn reshaped_contours(&self, movement: Option<&DrawingNodeTranslation>) -> Vec<Vec<[f64; 2]>> {
        let Some((movement, base)) = movement.zip(self.base.as_ref()) else { return Vec::new() };
        let mut reshaped = Vec::new();
        let layers: std::collections::BTreeSet<String> = movement.targets.iter().map(|target| target.layer_id.to_string_owner()).collect();
        for id in &layers {
            if reshaped.len() >= DRAWING_PRESENCE_CONTOURS { break; }
            let Some(DrawingLayerNode::Path(path)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(&base.document, id) else { continue };
            let matrix = layer_world_matrix(&base.document, id);
            let points: Vec<_> = movement.targets.iter().filter(|target| target.layer_id.eq_str(id)).map(|target| semio_s_artifact_draw_drawing_geometry::editing::PathPointRef { index: target.index, point: target.point }).collect();
            let Ok(moved) = semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(path.segments.iter(), &points, matrix, movement.delta) else { continue };
            let moved: Vec<PathSegment> = moved.into_iter().collect();
            reshaped.extend(contours(&moved).into_iter().map(|contour| contour.into_iter().map(|point| placed_point(matrix, point)).collect()));
        }
        reshaped
    }

    /// 🔀️ Carries the gesture in flight onto `next`, a document another author (or an undo) changed underneath it since the
    /// last dispatch: grabbed layers that are removed, locked or hidden and grabbed points of a reshaped path drop out, a
    /// layer moved into another grabbed group follows that group, and a pen draft forgets a path it can no longer extend. A
    /// gesture with nothing left aborts.
    pub fn rebase(&mut self, next: &DrawingSnapshot) {
        let Some(previous) = self.base.as_ref().map(|base| base.document.clone()) else { return };
        self.pen_hint = None;
        self.pen_lookup = None;
        if self.tool.context().pen.continuation.as_ref().is_some_and(|continuation| !unchanged_path(&previous, next, &continuation.layer_id)) {
            let _ = self.step(canvas_tool::Event::ForgetContinuation);
            self.notice = Some(self.labels.path_continuation_unavailable.as_str().to_owned());
        }
        if self.tool.context().crop.as_ref().is_some_and(|crop| !crop.holds(next)) {
            let _ = self.step(canvas_tool::Event::Escape);
            self.notice = Some(self.labels.selection_unavailable.as_str().to_owned());
        }
        if let Some(grab @ DrawingGrab::Gradient { .. }) = self.tool.context().grab.as_ref() {
            if !gradient_grab_matches(grab,next) { self.cancel(); self.notice=Some(self.labels.selection_unavailable.as_str().to_owned()); }
            return;
        }
        if !self.tool.matches("dragging") { return; }
        let Some(grab) = self.tool.context().grab.clone() else { return };
        let (kept, lost) = match grab {
            DrawingGrab::Layers { targets, handle } => {
                let ids: Vec<String> = targets.iter().map(|id| id.to_string_owner()).collect();
                let reachable: Vec<&String> = ids.iter().filter(|id| reachable_layer(next, id).is_some()).collect();
                let kept: Vec<&String> = reachable.iter().copied().filter(|id| !layer_chain(next, id).iter().any(|ancestor| ancestor != *id && ids.contains(ancestor))).collect();
                if kept.len() == ids.len() { return; }
                let lost = reachable.len() < ids.len();
                ((!kept.is_empty()).then(|| DrawingGrab::Layers { targets: kept.into_iter().map(|id| id.as_str().into()).collect(), handle }), lost)
            }
            DrawingGrab::Points { targets } => {
                let count = targets.len();
                let kept: Vec<_> = targets.into_iter().filter(|target| unchanged_path(&previous, next, &target.layer_id.to_string_owner())).collect();
                if kept.len() == count { return; }
                ((!kept.is_empty()).then(|| DrawingGrab::Points { targets: kept }), true)
            }
            DrawingGrab::Gradient { ref layer_id, .. } | DrawingGrab::TextPath { ref layer_id, .. } => {
                if reachable_layer(next, layer_id).is_some() { return; }
                (None, true)
            }
        };
        if lost {
            self.notice = Some(if kept.is_some() { self.labels.selection_partly_unavailable } else { self.labels.selection_unavailable }.as_str().to_owned());
        }
        match kept {
            Some(grab) => { let _ = self.step(canvas_tool::Event::Regrab(grab)); }
            None => { self.cancel(); }
        }
    }

    /// ✅️ Commits the open pen or polygon draft as one transaction.
    pub fn finish_draft(&mut self, base: DrawingToolBase) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let context=self.tool.context().clone();
        let identity=self.draft_identity(&base,&context)?;
        self.step(canvas_tool::Event::CommitDraft(DrawingDraftCommit {base,identity}))
    }

    /// 🪪️ The identity a finished draft needs: none below two points or when it continues an existing path.
    fn draft_identity(&mut self, base: &DrawingToolBase, context: &DrawingToolContext) -> Result<Option<semio_s_artifact_draw_drawing_model::identity::DrawingIdentity>, Fault> {
        if context.points.len()<2 || context.pen.continuation.is_some() { return Ok(None); }
        let operation=base.operation.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing draft lacks original operation admission"))?;
        Ok(Some(self.with_identity_control(|control|crate::prepare_identity(&base.document,if context.utility=="pen"{"path"}else{"shape:polygon"},operation,control))?))
    }

    /// 🖼️ Commits a finished trace as one transaction.
    pub(super) fn traced(&mut self, base: DrawingToolBase, source_key: Option<String>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let identity=if source_key.is_none(){None}else{let operation=base.operation.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing trace lacks original operation admission"))?;Some(self.with_identity_control(|control|crate::prepare_identity(&base.document,"trace",operation,control))?)};
        self.step(canvas_tool::Event::Traced(DrawingTraced { base, source_key,identity }))
    }

    /// ⬆️ One release. A marquee's or a resting select utility's release is interaction: it arms the bounded selection query
    /// (`None` until it publishes). Every other release goes to the tool, which commits a drag or a shape as ONE transaction;
    /// a committed node drag re-binds the point selection to the moved geometry.
    pub fn release(&mut self, command_id: &'static str, mut pointer: DrawingPointer, base: DrawingToolBase) -> Result<Option<Emit<DrawingMutation, NoConfigMutation>>, Fault> {
        if self.tool.matches("cropping") {
            return self.step(canvas_tool::Event::CropRelease).map(Some);
        }
        self.snap_release(&mut pointer);
        let (threshold, tolerance) = (self.threshold(), self.tolerance());
        let document = base.document.clone();
        if self.tool.matches("painting") && self.tool.context().utility == "eraser" {
            return self.release_eraser(pointer.world).map(Some);
        }
        if self.tool.matches("shaping") && self.tool.context().utility == "text" {
            let start = self.tool.context().start;
            let end = pointer.world;
            let _ = self.cancel();
            let (width, height) = ((end[0] - start[0]).abs(), (end[1] - start[1]).abs());
            if width.max(height) >= threshold {
                let operation = base.operation.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing text lacks original operation admission"))?;
                self.place_text([start[0].min(end[0]), start[1].min(end[1])], Some(width.max(DRAWING_TEXT_EDIT_SIZE)), operation);
                return Ok(Some(Emit::default()));
            }
            let mut query = DrawingPointQuery::new(command_id, TracePointerJob::new_query(&document, end, tolerance, false), false, "replace".into(), false);
            query.text_at = Some(end);
            self.point_query = Some(query);
            return Ok(None);
        }
        if self.tool.matches("marqueeing") {
            let context = self.tool.context().clone();
            self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer: pointer.clone(), threshold, base,identity:None,options:self.window_config.generator_options() }))?;
            let end = pointer.world;
            if let Some(selection) = self.node_marquee.take() {
                if !context.active {
                    let ids = points::merge_point_selection(&selection.current, &[], selection.mode);
                    let mut emit = Emit::default();
                    emit.effects.push(point_selection_effect(&ids));
                    return Ok(Some(emit));
                }
                let mut cursor = TracePointerJob::new_marquee(&document, context.start, end, false);
                cursor.node_editing = true;
                cursor.node_area = true;
                cursor.selected_ids = selection.layer_ids.into_iter().collect();
                let mut query = DrawingPointQuery::new(command_id, cursor, false, "replace".into(), true);
                query.preserve_selection = true;
                query.area_current = selection.current;
                query.point_pick_mode = selection.mode;
                self.point_query = Some(query);
                return Ok(None);
            }
            self.point_query = Some(if context.active {
                let query = if context.method == "lasso" { TracePointerJob::new_lasso(&document, LassoPolygon::from_points(&context.points, end)) } else { TracePointerJob::new_marquee(&document, context.start, end, end[0] < context.start[0]) };
                let deep = (pointer.ctrl || pointer.meta) && pointer.utility == "selectDirect";
                let merge = if !deep { context.merge.clone() } else if pointer.shift { "invertive".into() } else { "replace".into() };
                let mut query = DrawingPointQuery::new(command_id, query, false, merge, true);
                query.pick_deep = deep;
                query
            } else {
                clicked(command_id, TracePointerJob::new_query(&document, end, tolerance, false), &pointer)
            });
            return Ok(None);
        }
        if self.tool.at_rest() && matches!(pointer.utility.as_str(), "selectDirect" | "editNodes") {
            self.point_query = Some(clicked(command_id, TracePointerJob::new_query(&document, pointer.world, tolerance, true), &pointer));
            return Ok(None);
        }
        if self.tool.matches("pulling") {
            let context=self.tool.context().clone();
            let identity=if context.pen.closing {self.draft_identity(&base,&context)?} else {None};
            let options=self.window_config.generator_options();
            return Ok(Some(self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base, identity, options }))?));
        }
        let context=self.tool.context();let utility=context.utility.clone();let (start,end)=constrain_drag(&utility,context.start,pointer.world,pointer.shift,pointer.alt);
        let pathed=self.tool.matches("sketching")||self.tool.matches("painting")||self.tool.matches("shaping")&&GENERATOR_UTILITIES.contains(&utility.as_str());
        let identity=if pathed{let operation=base.operation.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing path lacks original operation admission"))?;Some(self.with_identity_control(|control|crate::prepare_identity(&base.document,"path",operation,control))?)}else if self.tool.matches("shaping") && ((end[0]-start[0]).abs()>=1.0||(end[1]-start[1]).abs()>=1.0){let operation=base.operation.as_ref().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing shape lacks original operation admission"))?;let x=start[0].min(end[0]);let y=start[1].min(end[1]);let width=(end[0]-start[0]).abs();let height=(end[1]-start[1]).abs();let geometry=match utility.as_str(){"shapeLine"=>[start[0],start[1],end[0],end[1]],"shapeEllipse"=>[x+width/2.0,y+height/2.0,width/2.0,height/2.0],_=>[x,y,width,height]};Some(self.with_identity_control(|control|semio_s_artifact_draw_drawing_io::text::identity::creation::shape_identity(&utility,geometry,base.document.layers.len(),operation,control).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error)))?)}else{None};
        let mut emit = self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base,identity,options:self.window_config.generator_options() }))?;
        if let Some(leaf @ DrawingMutation::DragPathPoints(_)) = emit.artifact_mutations.first() {
            let rebound = drawing_rebound_points(&document, leaf)?;
            emit.effects.push(point_selection_effect(&rebound));
        }
        Ok(Some(emit))
    }

    /// ✊️ Resolves what the pending select press grabbed, in bounded steps, and hands it to the tool: path points under
    /// `editNodes`, else the hit layer or the whole selection (a hit transform handle keeps the selection). An empty node
    /// press starts a node marquee instead. `Ok(false)` while more document remains to walk.
    pub fn prepare_grab(&mut self, document: &DrawingSnapshot, ids: &[String], point_ids:&[String]) -> Result<bool,Fault> {
        let tolerance=self.tolerance();
        let Some(query)=self.point_query.as_mut() else { return Ok(true); };
        resolve_pick(query,document,ids);
        if query.cursor.node_area && !query.grab_prepared {
            let hits=query.cursor.hits.iter().cloned().collect::<Vec<_>>();
            let selected=points::merge_point_selection(&query.area_current,&hits,query.point_pick_mode);
            if selected.len()>DRAWING_QUERY_HIT_CAPACITY || selected.iter().map(String::len).sum::<usize>()>DRAWING_QUERY_TARGET_BYTES {return Err(super::trace_pointer_job::selection_capacity());}
            query.node_selection=Some(selected);query.grab_prepared=true;return Ok(true);
        }
        if query.grab_prepared || query.drag_start.is_none() { return Ok(true); }
        if query.cursor.node_editing {
            query.grab_prepared=true;
            query.preserve_selection=true;
            if point_ids.len()>DRAWING_QUERY_HIT_CAPACITY || point_ids.iter().map(String::len).sum::<usize>()>DRAWING_QUERY_TARGET_BYTES {return Err(super::trace_pointer_job::selection_capacity());}
            let current=point_ids.iter().filter(|id|points::parse_point_id(id).is_some_and(|point|ids.iter().any(|id|id==point.layer_id))).cloned().collect::<Vec<_>>();
            let hit=if let Some((path,index,point,_))=query.cursor.node_hit {
                let Some(DrawingLayerNode::Path(layer))=drawing_layer_at_path(&document.layers,&path) else {return Err(Fault::from("drawing.path.missing-selected-path"));};
                let geometry=points::geometry_id(&layer.segments).ok_or_else(||Fault::from("drawing.path.invalid-path-geometry"))?;
                Some(points::point_id(&layer.base.id,&geometry,index,point).ok_or_else(||Fault::from("drawing.path.invalid-selected-point"))?)
            } else {None};
            let selected=points::pick_point_selection(&current,hit.as_deref(),query.point_pick_mode);
            if selected.len()>DRAWING_QUERY_HIT_CAPACITY || selected.iter().map(String::len).sum::<usize>()>DRAWING_QUERY_TARGET_BYTES {return Err(super::trace_pointer_job::selection_capacity());}
            let start=query.drag_start.expect("a grab preparation starts at its press");
            if hit.is_none() {
                self.node_marquee=Some(NodeMarquee {layer_ids:ids.to_vec(),current,mode:query.point_pick_mode});
                self.step(canvas_tool::Event::NodeMarquee(DrawingPointer { utility:"selectMarquee".into(),world:start,shift:false,alt:false,ctrl:false,meta:false }))?;
                return Ok(true);
            }
            query.node_selection=Some(selected.clone());
            if hit.as_ref().is_some_and(|hit|selected.contains(hit)) {
                let targets=crate::drawing_point_targets(document,ids,&selected)?;
                self.step(canvas_tool::Event::Grab(DrawingGrab::Points { targets }))?;
            }
            return Ok(true);
        }
        if !query.text_path_checked {
            query.text_path_checked=true;
            if let ([layer_id],false)=(&ids[..],query.constrained) {query.text_path=semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathPreparation::new(document,layer_id);}
        }
        if let Some(preparation)=query.text_path.as_mut() {
            if !preparation.advance(TEXT_PATH_PRESS_STEP) { return Ok(false); }
            let preparation=query.text_path.take().expect("a finished baseline remains retained");
            let pressed=query.drag_start.expect("a grab preparation starts at its press");
            let layer_id=preparation.layer_id.clone();
            let baseline=preparation.finish();
            if baseline.handle(&baseline.path).is_some_and(|[x,y]|(pressed[0]-x).hypot(pressed[1]-y)<=tolerance) {
                query.grab_prepared=true;
                query.preserve_selection=true;
                self.step(canvas_tool::Event::Grab(DrawingGrab::TextPath { layer_id, baseline }))?;
                return Ok(true);
            }
        }
        if query.grab_preparation.is_none() {
            if let Some(grab)=gradient_grab(document,ids,&query.cursor.selected_paths,query.drag_start.expect("a grab preparation starts at its press"),tolerance,DrawingPaintSlot::from_options(&self.interaction.options)).filter(|_|!query.constrained) {
                query.grab_prepared=true;
                query.preserve_selection=true;
                self.step(canvas_tool::Event::Grab(grab))?;
                return Ok(true);
            }
            let start=query.drag_start.expect("a grab preparation starts at its press");
            let handle=query.cursor.selection_bounds.and_then(|bounds|semio_s_artifact_draw_drawing_geometry::handles::hit_handle(bounds,start,self.window_config.viewport.zoom).map(|handle|(handle,bounds)));
            let mut selected=if handle.is_some() {
                query.preserve_selection=true;
                ids.to_vec()
            } else {
                let Some(candidate)=query.cursor.best.as_ref() else {
                    query.grab_prepared=true;
                    query.preserve_selection|=query.constrained;
                    let mode=query.point_pick_mode;
                    self.step(canvas_tool::Event::NodeMarquee(DrawingPointer { utility:"selectMarquee".into(),world:start,shift:mode==points::PointPickMode::Toggle,alt:false,ctrl:false,meta:false }))?;
                    let marqueeing=self.tool.matches("marqueeing");
                    if let Some(query)=self.point_query.as_mut() {query.preserve_selection|=marqueeing;}
                    return Ok(true);
                };
                let mut prefix=candidate.path;
                while prefix.len>0 {
                    if drawing_layer_at_path(&document.layers,&prefix).is_some_and(|layer|ids.iter().any(|id|trace_layer_base(layer).id.eq_str(id))) {query.preserve_selection=true;break;}
                    prefix.len-=1;
                }
                if query.constrained && !query.preserve_selection {query.grab_prepared=true;query.preserve_selection=true;return Ok(true);}
                if query.preserve_selection {ids.to_vec()} else {vec![candidate.layer_id.clone()]}
            };
            selected.sort();selected.dedup();
            query.grab_preparation=Some(LayerGrabPreparation::new(document,selected,handle));
            return Ok(false);
        }
        let preparation=query.grab_preparation.as_mut().expect("a started grab preparation remains retained");
        if !preparation.advance(document)? { return Ok(false); }
        let preparation=query.grab_preparation.take().expect("a finished grab preparation remains retained");
        let lost=preparation.blocked || preparation.found<preparation.ids.len();
        let grab=preparation.grab();
        if lost {
            let empty=matches!(&grab,DrawingGrab::Layers { targets, .. } if targets.is_empty());
            self.notice=Some(if empty {self.labels.selection_unavailable} else {self.labels.selection_partly_unavailable}.as_str().to_owned());
        }
        query.grab_prepared=true;
        self.step(canvas_tool::Event::Grab(grab))?;
        Ok(true)
    }

    pub fn advance_lasso_move(&mut self, payload: &crate::canvas_pointer_move::CanvasPointerMove) -> Result<Option<Emit<DrawingMutation,NoConfigMutation>>,Fault> {
        let [x,y]=payload.samples.get(self.move_sample_cursor).copied().unwrap_or([payload.x,payload.y]);
        let (x,y)=canvas_point_to_world(&self.window_config.viewport,x,y,payload.width,payload.height);
        let emit=self.sample([x,y],payload.shift,payload.alt)?;
        self.move_sample_cursor+=1;
        if self.move_sample_cursor<payload.samples.len() { return Ok(None); }
        self.move_sample_cursor=0;
        Ok(Some(emit))
    }

    pub(super) fn retain_trace_pointer(&mut self, job: TracePointerJob) -> Result<(), TracePointerJob> {
        if self.trace_pointer.is_some() {
            return Err(job);
        }
        self.trace_pointer = Some(job);
        Ok(())
    }

    pub(super) fn take_trace_pointer(&mut self, app_instance_id: u32, document_id: &(impl Utf8Text+?Sized), operation_id: u64, generation: u64, base_revision: &str) -> Option<TracePointerJob> {
        let job = self.trace_pointer.as_ref()?;
        if job.app_instance_id != app_instance_id || !job.document_id.eq_text(document_id) || job.operation_id != operation_id || job.generation != generation || job.base_revision != base_revision {
            return None;
        }
        self.trace_pointer.take()
    }

    pub fn cancel_trace_pointer(&mut self, app_instance_id: u32, document_id: &(impl Utf8Text+?Sized), generation: u64) -> bool {
        let matches = self.trace_pointer.as_ref().is_some_and(|job| job.app_instance_id == app_instance_id && job.document_id.eq_text(document_id) && generation != 0 && job.generation == generation);
        if matches {
            self.trace_pointer = None;
        }
        matches
    }

    /// 👁️ The in-flight gesture as the Canvas window paints it, derived from the tool's context only.
    pub fn preview(&self) -> DrawingGesturePreview {
        let phase = if self.tool.matches("pressing") || self.tool.matches("dragging") {
            DrawingGesturePreviewPhase::Move
        } else if self.tool.matches("marqueeing") {
            DrawingGesturePreviewPhase::Marquee
        } else if self.tool.matches("shaping") {
            DrawingGesturePreviewPhase::Shape
        } else if self.drafting() {
            DrawingGesturePreviewPhase::Draft
        } else if self.tool.matches("sketching") {
            DrawingGesturePreviewPhase::Sketch
        } else if self.tool.matches("painting") {
            DrawingGesturePreviewPhase::Paint
        } else {
            DrawingGesturePreviewPhase::Idle
        };
        let context = self.tool.context();
        let dragging = self.tool.matches("dragging") && context.active;
        let (transformation, node_translation) = match context.grab.as_ref().filter(|_| dragging) {
            Some(DrawingGrab::Layers { targets, handle }) => {
                let matrix = match handle {
                    None => Some([1.0, 0.0, 0.0, 1.0, context.cursor[0] - context.start[0], context.cursor[1] - context.start[1]]),
                    Some((handle, bounds)) => transform_motion(*handle, *bounds, context.start, context.cursor, context.constrained, context.centered, context.skewed).map(HandleMotion::matrix),
                };
                (matrix.map(|matrix| (targets.iter().map(PagedUtf8::to_string_owner).collect(), matrix)), None)
            }
            Some(grab @ DrawingGrab::Points { targets }) => match drawing_grab_leaf(grab, context.start, context.cursor, context.constrained, context.centered) {
                Some(DrawingMutation::DragPathPoints(drag)) => (None, Some(DrawingNodeTranslation { targets: targets.clone(), delta: [drag.dx, drag.dy] })),
                _ => (None, None),
            },
            Some(DrawingGrab::Gradient { .. } | DrawingGrab::TextPath { .. }) | None => (None, None),
        };
        let (transformation, node_translation) = match &self.held_nudge {
            Some(held) => (held.transformation.clone(), held.node_translation.clone()),
            None => (transformation, node_translation),
        };
        let gradient = context.grab.as_ref().filter(|grab| dragging || matches!(grab, DrawingGrab::Gradient { part: GradientPart::Line, .. })).and_then(|grab| match grab {
            DrawingGrab::Gradient { layer_id, slot, source, matrix, part, tolerance, .. } => gradient_drag(source, *part, *matrix, context.start, context.cursor, *tolerance).map(|fill| (layer_id.clone(), *slot, fill)),
            _ => None,
        });
        let text_path = match context.grab.as_ref().filter(|_| dragging) {
            Some(DrawingGrab::TextPath { layer_id, baseline }) => baseline.drag(context.start, context.cursor).map(|path| (layer_id.clone(), path)),
            _ => None,
        };
        let duplicate = transformation.is_some() && context.centered && matches!(context.grab, Some(DrawingGrab::Layers { handle: None, .. }));
        DrawingGesturePreview { instance: 0, text_path, peers: Vec::new(), crop: context.crop.as_ref().and_then(DrawingCropDraft::preview), duplicate, outlines: Vec::new(), sequence: self.preview_seq, phase, context: context.clone(), transformation, node_translation, gradient, guides: if self.tool.at_rest() { Vec::new() } else { self.snapping.guides.clone() }, pressed: self.tool.matches("pulling"), pen_hint: self.visible_pen_hint(), text_edit: None, effect: self.field_preview.clone() }
    }
}
//#endregion 🔖️DrawingSession

/// 🧽️ The follow-up command a released eraser trail queues.
fn erase_effect(trail: Vec<[f64; 2]>, radius: f64) -> Effect {
    let args = Some(semio_framework_value::DslValue::object([
        ("trail".to_string(), semio_framework_value::ToValue::to_value(&trail)),
        ("radius".to_string(), semio_framework_value::ToValue::to_value(&radius)),
    ]));
    Effect::DispatchAction { req: RequestId(NEXT_ERASE_REQUEST.fetch_add(1, Ordering::Relaxed)), action: "erasePaths".into(), args, delay_ms: 0 }
}

static NEXT_ERASE_REQUEST: AtomicU64 = AtomicU64::new(1);
