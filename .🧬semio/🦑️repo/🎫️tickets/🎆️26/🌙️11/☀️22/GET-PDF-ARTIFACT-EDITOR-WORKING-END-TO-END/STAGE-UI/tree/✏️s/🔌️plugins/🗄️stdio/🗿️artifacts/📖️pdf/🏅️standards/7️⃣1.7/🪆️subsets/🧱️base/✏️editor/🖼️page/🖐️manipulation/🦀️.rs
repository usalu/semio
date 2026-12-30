//! 🖐️ Direct manipulation on the page canvas as pure logic over a snapshot: press, drag and release of move, resize and marquee gestures, keyboard nudges, the overlay layers that preview them and the in-place text editor's field.
//! [Pointer events](https://www.w3.org/TR/pointerevents3/)

use super::*;
use serde::{Deserialize, Serialize};

#[path = "✒️drawing/🦀️.rs"]
mod drawing;
pub use self::drawing::*;

//#region 🖐️Manipulation
/// 📏️ Screen pixels a press has to travel before it becomes a drag.
pub const DRAG_THRESHOLD: f64 = 3.0;
/// 🎯️ Hit radius of a resize handle in screen pixels, for a fine pointer and for touch.
pub const HANDLE_HIT_RADIUS: (f64, f64) = (12.0, 22.0);
/// 🧭️ Which edges a handle moves, clockwise from the top left corner.
pub const HANDLES: [(i8, i8); 8] = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];
/// 📦️ The overlay lane travels inline, so a preview past these bounds shows frames only.
const PREVIEW_BYTE_LIMIT: usize = 64 * 1024;
const PREVIEW_FRAME_LIMIT: usize = 100;
const ACCENT: [f64; 4] = [0.1, 0.45, 0.95, 1.0];

/// 👆️ One pointer sample: canvas and screen position, camera zoom and modifiers.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pointer {
    pub x: f64,
    pub y: f64,
    pub screen_x: f64,
    pub screen_y: f64,
    pub zoom: f64,
    pub button: f64,
    pub shift: bool,
    pub toggle: bool,
    pub cancelled: bool,
    pub coarse: bool,
    pub held: bool,
    /// 🐾️ Every canvas position since the last move, oldest first, as a host that batches moves reports it.
    pub trail: Vec<[f64; 2]>,
}

impl Pointer {
    pub fn parse(payload: &str) -> Result<Self, Fault> {
        serde_json::from_str(payload).map_err(|error| fault(error.to_string()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GestureKind {
    Move,
    Resize,
    Marquee,
    Ink,
    Crop,
}

/// ✋️ The open gesture, held in the ephemeral local transient from press to release.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gesture {
    pub kind: GestureKind,
    /// 📖️ The [`PageLayout::flags`] the gesture started on; on another arrangement it is cancelled.
    pub arranged: [bool; 2],
    pub origin: [f64; 2],
    pub screen: [f64; 2],
    pub at: [f64; 2],
    pub travelled: bool,
    pub shift: bool,
    pub additive: bool,
    pub ids: Vec<String>,
    pub handle: usize,
    pub collapse: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[f64; 2]>,
}

impl Gesture {
    fn new(kind: GestureKind, sheet: &PageSheet, pointer: &Pointer, ids: Vec<String>) -> Self {
        Self { kind, arranged: sheet.layout().flags(), origin: [pointer.x, pointer.y], screen: [pointer.screen_x, pointer.screen_y], at: [pointer.x, pointer.y], travelled: false, shift: pointer.shift, additive: pointer.shift || pointer.toggle, ids, handle: 0, collapse: None, points: Vec::new() }
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn decode(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }
}

/// 📐️ New geometry of one object in its page's user space; a size only for a resize.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub object: String,
    pub x: f64,
    pub y: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
}

/// 🎬️ What a press or a release asks of the host: selection effects, document changes and the gesture that stays open.
#[derive(Default)]
pub struct Manipulation {
    focus_page: Option<usize>,
    pub effects: Vec<semio_plugin::Effect>,
    pub changes: Vec<Change>,
    pub gesture: Option<Gesture>,
}

struct Target {
    id: String,
    kind: ObjectKind,
    bounds: [f64; 4],
    frame: [f64; 4],
    viewport: PageViewport,
    layers: Vec<Value>,
}

fn targets(snapshot: &PdfSnapshot, sheet: &PageSheet, ids: &[String], toggled: &str) -> Vec<Target> {
    let mut pages: Vec<usize> = ids.iter().filter(|id| !id.ends_with(":paper")).filter_map(|id| object_page_index(id)).collect();
    pages.sort_unstable();
    pages.dedup();
    painted_pages(snapshot, sheet, &pages, toggled).into_iter().flat_map(|(viewport, painted)| {
        painted.objects.iter().filter(|object| object.displayed && ids.contains(&object.id)).map(|object| {
            let [x, y, width, height] = object.bounds;
            let (left, top, across, down) = viewport.rect(x, y, width, height);
            Target { id: object.id.clone(), kind: object.kind, bounds: object.bounds, frame: [left, top, across, down], viewport, layers: object.layers.clone() }
        }).collect::<Vec<_>>()
    }).collect()
}

fn selected_objects(selected: &[String]) -> Vec<String> {
    selected.iter().filter(|id| !id.ends_with(":paper")).cloned().collect()
}

fn select_many(ids: &[String]) -> semio_plugin::Effect {
    let targets: Vec<Value> = ids.iter().map(|id| json!({ "granularity": "object", "id": id })).collect();
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(115),
        action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework_value::DslValue::from(json!({ "domainId": OBJECT_DOMAIN, "targets": Value::Array(targets).to_string(), "merge": "replace", "method": "pick" }))),
        delay_ms: 0,
    }
}

/// 🧱️ `ids` with every line of the text blocks they touch.
fn with_blocks(snapshot: &PdfSnapshot, ids: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for id in ids {
        if all.contains(&id) { continue; }
        all.extend(block_ids(snapshot, &id));
    }
    all
}

/// 🪢️ Whether `ids` are exactly the lines of one multi-line text block.
pub fn is_block(snapshot: &PdfSnapshot, ids: &[String]) -> bool {
    let Some(first) = ids.first().filter(|_| ids.len() > 1) else { return false };
    let block = block_ids(snapshot, first);
    block.len() == ids.len() && block.iter().all(|id| ids.contains(id))
}

fn pick_effects(group: &[String], merge: &str) -> Vec<semio_plugin::Effect> {
    match group {
        [one] => vec![select_effect(one, merge)],
        _ if merge == "replace" => vec![select_many(group)],
        _ => group.iter().map(|id| select_effect(id, merge)).collect(),
    }
}

fn handle_point([x, y, width, height]: [f64; 4], (across, down): (i8, i8)) -> [f64; 2] {
    [x + width * f64::from(across + 1) / 2.0, y + height * f64::from(down + 1) / 2.0]
}

/// 🧱️ A text block offers its corners and sides: a side wraps the words again, a corner scales them.
fn block_handle(index: usize) -> bool { HANDLES[index].0 != 0 }

fn handle_at(frame: [f64; 4], pointer: &Pointer, offered: impl Fn(usize) -> bool) -> Option<usize> {
    let [x, y, width, height] = frame;
    let radius = if pointer.coarse { HANDLE_HIT_RADIUS.1 } else { HANDLE_HIT_RADIUS.0 } / if pointer.zoom > 0.0 { pointer.zoom } else { 1.0 };
    let inside = pointer.x > x && pointer.x < x + width && pointer.y > y && pointer.y < y + height;
    let reach = if inside { radius.min(width.min(height) / 4.0) } else { radius };
    HANDLES.iter().enumerate().filter(|(index, _)| offered(*index)).map(|(index, handle)| {
        let [across, down] = handle_point(frame, *handle);
        (index, (across - pointer.x).abs().max((down - pointer.y).abs()))
    }).filter(|(_, distance)| *distance <= reach).min_by(|left, right| left.1.total_cmp(&right.1)).map(|(index, _)| index)
}

/// 👇️ A pointer press: picks or toggles, and opens the move, resize or marquee gesture the primary button starts.
pub fn press(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: &[String], pointer: &Pointer) -> Manipulation {
    press_layers(snapshot, sheet, selected, pointer, "")
}

/// 👇️ [`press`] with the view's `toggled` layers: hidden objects are not picked.
pub fn press_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: &[String], pointer: &Pointer, toggled: &str) -> Manipulation {
    let chosen = selected_objects(selected);
    let primary = pointer.button == 0.0;
    let opened = |gesture: Gesture| primary.then_some(gesture);
    if let [only] = chosen.as_slice() {
        if let Some(handle) = targets(snapshot, sheet, &chosen, toggled).first().and_then(|target| handle_at(target.frame, pointer, |_| true)) {
            let gesture = Gesture { handle, ..Gesture::new(GestureKind::Resize, sheet, pointer, vec![only.clone()]) };
            return Manipulation { gesture: opened(gesture), ..Default::default() };
        }
    }
    if is_block(snapshot, &chosen) {
        let frame = union(targets(snapshot, sheet, &chosen, toggled).iter().map(|target| target.frame));
        if let Some(handle) = frame.and_then(|frame| handle_at(frame, pointer, block_handle)) {
            let gesture = Gesture { handle, ..Gesture::new(GestureKind::Resize, sheet, pointer, block_ids(snapshot, &chosen[0])) };
            return Manipulation { gesture: opened(gesture), ..Default::default() };
        }
    }
    let extend = pointer.shift || pointer.toggle;
    if let Some(hit) = hit_test_layers(snapshot, sheet, pointer.x, pointer.y, toggled) {
        let block = block_ids(snapshot, &hit);
        let entered = matches!(chosen.as_slice(), [only] if block.len() > 1 && block.contains(only));
        let group = if entered { vec![hit.clone()] } else { block };
        let held = group.iter().all(|id| chosen.contains(id));
        let effects = match (held, extend, primary) {
            (true, true, true) => return Manipulation { effects: pick_effects(&group, "invertive"), ..Default::default() },
            (true, _, _) => Vec::new(),
            (false, true, _) => pick_effects(&group, "invertive"),
            (false, false, _) => pick_effects(&group, "replace"),
        };
        let ids = match (held, extend) {
            (true, _) => chosen.clone(),
            (false, true) => chosen.iter().filter(|id| !group.contains(id)).chain(&group).cloned().collect(),
            (false, false) => group.clone(),
        };
        let focus_page = (!extend).then(|| object_page_index(&hit)).flatten();
        let collapse = (held && ids.len() > group.len()).then_some(hit);
        return Manipulation { effects, focus_page, gesture: opened(Gesture { collapse, ..Gesture::new(GestureKind::Move, sheet, pointer, ids) }), ..Default::default() };
    }
    let paper = sheet.page_at(pointer.x, pointer.y);
    let effects = match paper {
        _ if extend => Vec::new(),
        Some(page) => vec![select_effect(&format!("p{page}:paper"), "replace")],
        None => vec![semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(113), action: semio_plugin::CLEAR_SELECTION_ACTION_ID.into(), args: None, delay_ms: 0 }],
    };
    Manipulation { effects, focus_page: if primary && !extend { paper } else { None }, gesture: opened(Gesture::new(GestureKind::Marquee, sheet, pointer, chosen)), ..Default::default() }
}

/// 🤚️ A pointer move of an open gesture: it travels once it left the threshold and then follows the pointer.
pub fn drag(gesture: &mut Gesture, pointer: &Pointer) {
    gesture.at = [pointer.x, pointer.y];
    gesture.shift = pointer.shift;
    gesture.travelled |= (pointer.screen_x - gesture.screen[0]).hypot(pointer.screen_y - gesture.screen[1]) >= DRAG_THRESHOLD;
}

/// 👆️ A pointer release: the changes to commit, or the selection a click or marquee leaves. A cancelled gesture does nothing.
pub fn release(snapshot: &PdfSnapshot, sheet: &PageSheet, gesture: Gesture, pointer: &Pointer) -> Manipulation {
    release_layers(snapshot, sheet, gesture, pointer, "")
}

/// 👆️ [`release`] with the view's `toggled` layers: a marquee skips hidden objects.
pub fn release_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, mut gesture: Gesture, pointer: &Pointer, toggled: &str) -> Manipulation {
    if pointer.cancelled || gesture.arranged != sheet.layout().flags() {
        return Manipulation::default();
    }
    drag(&mut gesture, pointer);
    if !gesture.travelled {
        let effects = gesture.collapse.iter().flat_map(|id| pick_effects(&block_ids(snapshot, id), "replace")).collect();
        return Manipulation { effects, ..Default::default() };
    }
    if gesture.kind == GestureKind::Marquee {
        let mut ids = if gesture.additive { gesture.ids.clone() } else { Vec::new() };
        for hit in with_blocks(snapshot, marquee_hits(snapshot, sheet, &gesture, toggled)) {
            if !ids.contains(&hit) {
                ids.push(hit);
            }
        }
        return Manipulation { effects: if ids.is_empty() { Vec::new() } else { vec![select_many(&ids)] }, ..Default::default() };
    }
    Manipulation { changes: changes(&gesture, &placed_frames(snapshot, sheet, &gesture, toggled)), ..Default::default() }
}

fn marquee_frame(gesture: &Gesture) -> [f64; 4] {
    let ([x0, y0], [x1, y1]) = (gesture.origin, gesture.at);
    [x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs()]
}

fn overlaps([x, y, width, height]: [f64; 4], [left, top, across, down]: [f64; 4]) -> bool {
    x <= left + across && left <= x + width && y <= top + down && top <= y + height
}

fn marquee_hits(snapshot: &PdfSnapshot, sheet: &PageSheet, gesture: &Gesture, toggled: &str) -> Vec<String> {
    let marquee = marquee_frame(gesture);
    let pages: Vec<usize> = sheet.viewports().iter().enumerate().filter(|(_, viewport)| overlaps(viewport.clip_rect(), marquee)).map(|(page, _)| page).collect();
    painted_pages(snapshot, sheet, &pages, toggled).into_iter().flat_map(|(viewport, painted)| {
        painted.objects.iter().filter(|object| {
            let [x, y, width, height] = object.bounds;
            let (left, top, across, down) = viewport.rect(x, y, width, height);
            object.displayed && overlaps([left, top, across, down], marquee) && overlaps([left, top, across, down], viewport.clip_rect())
        }).map(|object| object.id.clone()).collect::<Vec<_>>()
    }).collect()
}

fn placed_frames(snapshot: &PdfSnapshot, sheet: &PageSheet, gesture: &Gesture, toggled: &str) -> Vec<(Target, [f64; 4])> {
    let found = targets(snapshot, sheet, &gesture.ids, toggled);
    let delta = [gesture.at[0] - gesture.origin[0], gesture.at[1] - gesture.origin[1]];
    let whole = union(found.iter().map(|target| target.frame)).filter(|_| gesture.kind == GestureKind::Resize && found.len() > 1);
    let block = whole.map(|from| {
        let handle = HANDLES[gesture.handle.min(7)];
        (from, resized(from, handle, delta, handle.0 != 0 && handle.1 != 0 && !gesture.shift))
    });
    found.into_iter().map(|target| {
        let [x, y, width, height] = target.frame;
        let frame = match gesture.kind {
            GestureKind::Move => {
                let [dx, dy] = if !gesture.shift { delta } else if delta[0].abs() >= delta[1].abs() { [delta[0], 0.0] } else { [0.0, delta[1]] };
                [x + dx, y + dy, width, height]
            }
            GestureKind::Resize => match block {
                Some((from, to)) if from[2] > 0.0 && from[3] > 0.0 => {
                    let (across, down) = (to[2] / from[2], to[3] / from[3]);
                    [to[0] + (x - from[0]) * across, to[1] + (y - from[1]) * down, width * across, height * down]
                }
                _ => resized(target.frame, HANDLES[gesture.handle.min(7)], delta, keeps_aspect(target.kind, HANDLES[gesture.handle.min(7)], gesture.shift)),
            },
            GestureKind::Marquee | GestureKind::Ink | GestureKind::Crop => target.frame,
        };
        (target, frame)
    }).collect()
}

/// 🖼️ Corner handles keep an image's proportions, shift inverts that; every other handle keeps them only with shift.
pub fn keeps_aspect(kind: ObjectKind, (across, down): (i8, i8), shift: bool) -> bool {
    (kind == ObjectKind::Image && across != 0 && down != 0) != shift
}

/// ↔️ The frame a handle drag of `delta` leaves; an edge never crosses its opposite and a degenerate extent stays.
pub fn resized([x, y, width, height]: [f64; 4], (across, down): (i8, i8), [dx, dy]: [f64; 2], aspect: bool) -> [f64; 4] {
    let span = |start: f64, extent: f64, side: i8, delta: f64| if extent > 0.0 { (extent + f64::from(side) * delta).max(extent.min(1.0)) } else { extent };
    let (mut wide, mut tall) = (span(x, width, across, dx), span(y, height, down, dy));
    if aspect && width > 0.0 && height > 0.0 {
        let (sx, sy) = (wide / width, tall / height);
        let scale = match (across, down) {
            (0, _) => sy,
            (_, 0) => sx,
            _ if (sx - 1.0).abs() >= (sy - 1.0).abs() => sx,
            _ => sy,
        };
        (wide, tall) = (width * scale, height * scale);
    }
    let origin = |start: f64, extent: f64, next: f64, side: i8| start + (extent - next) * f64::from(1 - side) / 2.0;
    [origin(x, width, wide, across), origin(y, height, tall, down), wide, tall]
}

/// ↔️ The one change a block's handle drag makes: the box around all its lines, in page units.
fn block_change(placed: &[(Target, [f64; 4])]) -> Option<Change> {
    let before = union(placed.iter().map(|(target, _)| target.frame))?;
    let after = union(placed.iter().map(|(_, frame)| *frame))?;
    if before.iter().zip(&after).all(|(before, after)| (before - after).abs() <= 1e-9) { return None; }
    let viewport = placed.first()?.0.viewport;
    let [left, top, across, down] = after;
    let (first, second) = (viewport.user_point(left, top), viewport.user_point(left + across, top + down));
    let object = placed.iter().map(|(target, _)| target.id.as_str()).collect::<Vec<_>>().join(",");
    Some(Change { object, x: first.0.min(second.0), y: first.1.min(second.1), width: Some((second.0 - first.0).abs()), height: Some((second.1 - first.1).abs()) })
}

fn changes(gesture: &Gesture, placed: &[(Target, [f64; 4])]) -> Vec<Change> {
    if gesture.kind == GestureKind::Resize && placed.len() > 1 { return block_change(placed).into_iter().collect(); }
    placed.iter().filter(|(target, frame)| target.frame.iter().zip(frame).any(|(before, after)| (before - after).abs() > 1e-9)).map(|(target, frame)| {
        let [x, y, width, height] = target.bounds;
        let [left, top, across, down] = *frame;
        if gesture.kind == GestureKind::Move {
            let (before, after) = (target.viewport.user_point(target.frame[0], target.frame[1]), target.viewport.user_point(left, top));
            return Change { object: target.id.clone(), x: x + after.0 - before.0, y: y + after.1 - before.1, width: None, height: None };
        }
        let (first, second) = (target.viewport.user_point(left, top), target.viewport.user_point(left + across, top + down));
        let kept = |extent: f64, next: f64| if extent > 0.0 { next } else { extent };
        Change { object: target.id.clone(), x: first.0.min(second.0), y: first.1.min(second.1), width: Some(kept(width, (second.0 - first.0).abs())), height: Some(kept(height, (second.1 - first.1).abs())) }
    }).collect()
}

/// ⌨️ The changes that move every selected object by `delta` canvas units, one unit being one point on an unscaled page.
pub fn nudge(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: &[String], delta: [f64; 2], toggled: &str) -> Vec<Change> {
    let gesture = Gesture { at: delta, travelled: true, ..Gesture::new(GestureKind::Move, sheet, &Pointer::default(), selected_objects(selected)) };
    changes(&gesture, &placed_frames(snapshot, sheet, &gesture, toggled))
}

/// 📨️ The `transform-objects` arguments that commit `changes` as one edit.
pub fn change_args(changes: &[Change]) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::from(json!({ "text": serde_json::to_string(changes).unwrap_or_else(|_| "[]".into()) }))
}

/// 🪢️ `changes` with the moves of every line of one block by one distance joined into a single change of the block.
fn joined_blocks(snapshot: &PdfSnapshot, changes: Vec<Change>) -> Vec<Change> {
    let delta = |change: &Change| find_object(snapshot, &change.object).filter(|_| change.width.is_none()).map(|object| [change.x - object.x, change.y - object.y]);
    let mut joined: Vec<Change> = Vec::new();
    for change in &changes {
        if joined.iter().any(|held| held.object.split(',').any(|id| id == change.object)) { continue; }
        let block = block_ids(snapshot, &change.object);
        let moved = delta(change).filter(|_| block.len() > 1).filter(|by| {
            block.iter().all(|id| changes.iter().find(|other| &other.object == id).and_then(delta).is_some_and(|other| (other[0] - by[0]).abs() < 1e-6 && (other[1] - by[1]).abs() < 1e-6))
        });
        match (moved, find_object(snapshot, &block[0])) {
            (Some([dx, dy]), Some(first)) => joined.push(Change { object: block.join(","), x: first.x + dx, y: first.y + dy, width: None, height: None }),
            _ => joined.push(change.clone()),
        }
    }
    joined
}

/// 🧱️ The document mutations of all `changes`, later positions first so no change shifts another target, one content mutation per page.
pub fn apply_changes(snapshot: &PdfSnapshot, text: &str) -> Result<Vec<PdfMutation>, Fault> {
    let changes: Vec<Change> = serde_json::from_str(text).map_err(|error| fault(error.to_string()))?;
    let changes = joined_blocks(snapshot, changes);
    let mut ordered = Vec::with_capacity(changes.len());
    for change in &changes {
        let object = find_object(snapshot, change.object.split(',').next().unwrap_or_default()).ok_or_else(|| fault(format!("pdf object '{}' is not on the page", change.object)))?;
        ordered.push(((object.page, object.start), change));
    }
    ordered.sort_by(|left, right| right.0.cmp(&left.0));
    let mut working = None::<PdfSnapshot>;
    let mut mutations: Vec<PdfMutation> = Vec::new();
    for (_, change) in ordered {
        let current = working.as_ref().unwrap_or(snapshot);
        let (action, width, height) = match (change.width, change.height) {
            (Some(width), Some(height)) => ("resize", width, height),
            _ => ("move", 0.0, 0.0),
        };
        let made = edit_object(current, action, &change.object, change.x, change.y, width, height, 0.0, 0.0, 0.0, "")?;
        let next = working.get_or_insert_with(|| snapshot.clone());
        for mut mutation in made {
            absorb(next, &mutation)?;
            if let PdfMutation::SetPageContent(new) = &mut mutation {
                let index = new.index;
                *new = SetPageContent::over(snapshot, index, next.pages[index].content.clone());
                mutations.retain(|held| !matches!(held, PdfMutation::SetPageContent(old) if old.index == index));
            }
            mutations.push(mutation);
        }
    }
    Ok(mutations)
}

fn absorb(snapshot: &mut PdfSnapshot, mutation: &PdfMutation) -> Result<(), Fault> {
    let held = match mutation {
        PdfMutation::SetPageContent(set) => snapshot.pages.get_mut(set.index).and_then(|page| set.splice(&page.content).map(|content| page.content = content)),
        PdfMutation::SetAnnotation(set) => snapshot.pages.get_mut(set.index).and_then(|page| page.annotations.get_mut(set.at)).map(|annotation| *annotation = set.annotation.clone()),
        PdfMutation::SetShading(set) => snapshot.shadings.iter_mut().find(|shading| shading.id == set.shading.id).map(|shading| *shading = set.shading.clone()),
        _ => None,
    };
    held.ok_or_else(|| fault("pdf transformation produced an edit it cannot compose"))
}

fn compose([a, b, c, d, e, f]: [f64; 6], from: [f64; 4], to: [f64; 4]) -> [f64; 6] {
    let scale = |before: f64, after: f64| if before > 0.0 { after / before } else { 1.0 };
    let (sx, sy) = (scale(from[2], to[2]), scale(from[3], to[3]));
    let (tx, ty) = (to[0] - from[0] * sx, to[1] - from[1] * sy);
    [sx * a, sy * b, sx * c, sy * d, sx * e + tx, sy * f + ty]
}

fn ghost(layer: &Value, from: [f64; 4], to: [f64; 4], clip: [f64; 4]) -> Value {
    let mut layer = layer.clone();
    let held: Option<Vec<f64>> = layer["transform"].as_array().map(|values| values.iter().filter_map(Value::as_f64).collect());
    let transform = held.and_then(|values| <[f64; 6]>::try_from(values).ok()).unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    let id = format!("{}.preview", layer["id"].as_str().unwrap_or_default());
    let opacity = layer["opacity"].as_f64().unwrap_or(1.0) * 0.7;
    if let Some(entries) = layer.as_object_mut() {
        for key in ["clipPolygons", "clipPaths", "groups"] {
            entries.remove(key);
        }
    }
    layer["id"] = json!(id);
    layer["opacity"] = json!(opacity);
    layer["clipRect"] = json!(clip);
    layer["transform"] = json!(compose(transform, from, to));
    layer
}

fn outline(id: &str, [x, y, width, height]: [f64; 4], fill: Option<[f64; 4]>) -> Value {
    let mut layer = json!({ "id": id, "segments": rect_segments(x, y, width, height), "stroke": { "color": ACCENT, "width": 1.5, "dash": [4.0, 3.0], "screenSpace": true } });
    if let Some(color) = fill {
        layer["fill"] = json!({ "color": color });
    }
    layer
}

fn handle_layers<'a>(id: &'a str, frame: [f64; 4], offered: impl Fn(usize) -> bool + 'a) -> impl Iterator<Item = Value> + 'a {
    HANDLES.iter().enumerate().filter(move |(index, _)| offered(*index)).flat_map(move |(index, handle)| {
        let [x, y] = handle_point(frame, *handle);
        [(10.0, ACCENT, "rim"), (6.0, [1.0, 1.0, 1.0, 1.0], "core")].map(|(size, color, part)| {
            json!({ "id": format!("{id}.handle{index}.{part}"), "segments": [{ "kind": "move", "to": [x - 0.001, y] }, { "kind": "line", "to": [x + 0.001, y] }], "stroke": { "color": color, "width": size, "cap": "square", "screenSpace": true } })
        })
    })
}

/// 🫧️ The overlay over the painted pages: the gesture's preview, or the resize handles of a single selected object.
pub fn manipulation_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: &[String], gesture: Option<&Gesture>, toggled: &str) -> Vec<Value> {
    let Some(gesture) = gesture.filter(|gesture| gesture.travelled) else {
        let chosen = selected_objects(selected);
        return match chosen.as_slice() {
            [only] => targets(snapshot, sheet, &chosen, toggled).first().map_or_else(Vec::new, |target| handle_layers(only, target.frame, |_| true).collect()),
            _ if is_block(snapshot, &chosen) => union(targets(snapshot, sheet, &chosen, toggled).iter().map(|target| target.frame)).map(|frame| std::iter::once(outline("selection.block-frame", frame, None)).chain(handle_layers("selection.block", frame, block_handle)).collect()).unwrap_or_default(),
            _ => Vec::new(),
        };
    };
    if gesture.kind == GestureKind::Marquee {
        return vec![outline("marquee", marquee_frame(gesture), Some([ACCENT[0], ACCENT[1], ACCENT[2], 0.12]))];
    }
    let placed = placed_frames(snapshot, sheet, gesture, toggled);
    if placed.len() > PREVIEW_FRAME_LIMIT && !is_block(snapshot, &gesture.ids) {
        return union(placed.iter().map(|(_, frame)| *frame)).map(|frame| outline("selection.preview-frame", frame, None)).into_iter().collect();
    }
    let ghosts: Vec<Value> = placed.iter().flat_map(|(target, frame)| target.layers.iter().map(|layer| ghost(layer, target.frame, *frame, target.viewport.clip_rect()))).collect();
    let mut layers = if ghosts.iter().map(|layer| layer.to_string().len()).sum::<usize>() > PREVIEW_BYTE_LIMIT { Vec::new() } else { ghosts };
    if is_block(snapshot, &gesture.ids) {
        layers.extend(union(placed.iter().map(|(_, frame)| *frame)).map(|frame| outline("selection.block-frame", frame, None)));
    } else {
        layers.extend(placed.iter().map(|(target, frame)| outline(&format!("{}.preview-frame", target.id), *frame, None)));
    }
    if let [(target, frame)] = placed.as_slice() {
        layers.extend(handle_layers(&target.id, *frame, |_| true));
    }
    layers
}

fn union(mut frames: impl Iterator<Item = [f64; 4]>) -> Option<[f64; 4]> {
    let first = frames.next()?;
    Some(frames.fold(first, |[x, y, width, height], [left, top, across, down]| {
        let (from_x, from_y) = (x.min(left), y.min(top));
        [from_x, from_y, (x + width).max(left + across) - from_x, (y + height).max(top + down) - from_y]
    }))
}

/// ✏️ The text run the selection lets the user edit in place: exactly one displayed text object.
pub fn editable_text(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: &[String], toggled: &str) -> Option<String> {
    let [only] = selected else { return None };
    targets(snapshot, sheet, selected, toggled).first().filter(|target| target.kind == ObjectKind::Text || form_widget(snapshot, &target.id).is_some_and(|widget| widget_press(&widget) == FormPress::Type)).map(|_| only.clone())
}

/// ⌨️ The in-place field over the text run `id`: its place, turn and size in canvas units, its value and the actions that keep or drop it.
pub fn text_edit_layer(snapshot: &PdfSnapshot, sheet: &PageSheet, id: &str, locale: Locale, toggled: &str) -> Option<Value> {
    if let Some(widget) = form_widget(snapshot, id) {
        return widget_edit_layer(snapshot, sheet, id, &widget);
    }
    let target = targets(snapshot, sheet, &[id.to_owned()], toggled).into_iter().find(|target| target.kind == ObjectKind::Text)?;
    let object = find_object(snapshot, id)?;
    let [_, _, width, height] = target.frame;
    let [a, b, c, d, e, f] = object.text_transform;
    let display = |x: f64, y: f64| target.viewport.point(a * x - c * y + e, b * x - d * y + f);
    let (origin, along, down) = (display(0.0, 0.0), display(1.0, 0.0), display(0.0, 1.0));
    let (along, down) = ([along.0 - origin.0, along.1 - origin.1], [down.0 - origin.0, down.1 - origin.1]);
    let font_size = object.font_size.max(1.0);
    let base_font = snapshot.font(&object.font).map(|font| font.base_font()).unwrap_or(&object.font);
    let family = if base_font.starts_with("Courier") { "Share Tech Mono" } else if base_font.starts_with("Times") { "Kelly Slab" } else { "Anta" };
    let (x, y) = (origin.0 - down[0] * font_size, origin.1 - down[1] * font_size);
    let (extent, angle, size) = (if along[1].abs() > along[0].abs() { height } else { width }, along[1].atan2(along[0]).to_degrees(), font_size * down[0].hypot(down[1]));
    let label = pick(locale, "Edit text", "Text bearbeiten");
    Some(json!({ "id": "text-edit", "role": "meta", "textEdit": {
        "id": id, "x": x, "y": y, "width": extent, "height": size * 1.25, "angle": angle, "fontSize": size, "fontFamily": family, "value": object.text, "label": label,
        "commit": { "action": "commit-text-edit", "args": { "object": id } },
        "cancel": { "action": "cancel-text-edit", "args": {} },
    } }))
}

/// ⌨️ The in-place field over a single-line text widget, named after its form field.
fn widget_edit_layer(snapshot: &PdfSnapshot, sheet: &PageSheet, id: &str, widget: &FormWidget) -> Option<Value> {
    let FormControl::Text { value, multiline: false, password: false } = &widget.control else { return None };
    let viewport = sheet.viewport(widget.page)?;
    let [left, bottom, right, top] = widget.rect;
    let (origin, along, down) = (viewport.point(left, top), viewport.point(right, top), viewport.point(left, bottom));
    let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (down.0 - origin.0).hypot(down.1 - origin.1));
    let size = (height * 0.65).clamp(4.0, 14.0);
    Some(json!({ "id": "text-edit", "role": "meta", "textEdit": {
        "id": id, "x": origin.0, "y": origin.1, "width": width, "height": height, "angle": (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees(), "fontSize": size, "fontFamily": "Anta", "value": value, "label": widget.label,
        "commit": { "action": "commit-text-edit", "args": { "object": id } },
        "cancel": { "action": "cancel-text-edit", "args": {} },
    } }))
}

/// 🫧️ The whole overlay lane of the page window for one view: the text field while editing, otherwise preview or handles.
pub fn interaction_overlay(snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, locale: Locale) -> Option<String> {
    if ToolSettings::decode(&view.tools).presenting {
        return None;
    }
    let sheet = PageSheet::of(snapshot, view);
    let gesture = Gesture::decode(&view.gesture).filter(|gesture| gesture.arranged == sheet.layout().flags());
    if let Some(held) = TextGesture::decode(&view.gesture) {
        let layers = selection_layers(snapshot, &sheet, &held.selection, view.page, &shown_pages(snapshot, view));
        return (!layers.is_empty()).then(|| Value::Array(layers).to_string());
    }
    if view.placement == TEXT_TOOL { return None; }
    let layers = match text_edit_layer(snapshot, &sheet, &view.editing, locale, &view.layers) {
        Some(field) => vec![field],
        None if view.fixed => Vec::new(),
        None if draws(&view.placement) || view.placement == CROP_MODE => tool_layers(&sheet, view).unwrap_or_default(),
        None => manipulation_layers(snapshot, &sheet, selected, gesture.as_ref(), &view.layers),
    };
    (!layers.is_empty()).then(|| Value::Array(layers).to_string())
}
/// 🧾️ What one pointer tool run asks for: selection effects, document changes, an armed insert to run and the next view if the transient changes.
#[derive(Default)]
pub struct PointerStep {
    pub effects: Vec<semio_plugin::Effect>,
    pub changes: Vec<Change>,
    pub placement: Option<(&'static str, semio_framework_value::DslValue)>,
    pub view: Option<ViewState>,
    pub follow: Option<FollowTarget>,
}

/// 👁️ A reader always uses text selection after handling a potential link activation.
#[derive(Clone, Copy)]
pub enum PointerMode {
    Edit,
    Read,
}

/// 🖱️ Reduces one pointer tool over the view and the selection. A press with an armed insert places it and disarms; outside every page it stays armed.
pub fn pointer_step(snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, mode: PointerMode, tool: &str, payload: &str) -> Result<PointerStep, Fault> {
    let pointer = Pointer::parse(payload)?;
    if view.gesture.is_empty() && matches!(tool, "canvasPointerMove" | "canvasPointerUp") {
        if tool == "canvasPointerUp" && pointer.cancelled && matches!(mode, PointerMode::Edit) && view.placement == CROP_MODE {
            let mut settings = ToolSettings::decode(&view.tools);
            if settings.crop.take().is_some() {
                let next = ViewState { tools: settings.encode(), ..view.clone() };
                return Ok(PointerStep { view: Some(next), ..Default::default() });
            }
        }
        return Ok(PointerStep::default());
    }
    let layout = PageLayout::of(view);
    let arranged = std::cell::OnceCell::new();
    let sheet = || arranged.get_or_init(|| PageSheet::arranged(snapshot, layout));
    if tool == "canvasPointerDown" && pointer.toggle && pointer.button == 0.0
        && (view.placement.is_empty() || view.placement == TEXT_TOOL)
    {
        let target = hit_test_layers(snapshot, sheet(), pointer.x, pointer.y, &view.layers)
            .filter(|id| link_annotation(snapshot, id).is_some())
            .and_then(|id| follow_target(snapshot, &id));
        if target.is_some() {
            return Ok(PointerStep { follow: target, ..Default::default() });
        }
    }

    let reading;
    let view = match mode {
        PointerMode::Edit => view,
        PointerMode::Read => {
            reading = ViewState { placement: TEXT_TOOL.into(), ..view.clone() };
            &reading
        }
    };
    if tool != "canvasPointerDown" && Gesture::decode(&view.gesture).is_some_and(|gesture| gesture.arranged != layout.flags()) {
        return Ok(PointerStep { view: Some(ViewState { gesture: String::new(), ..view.clone() }), ..Default::default() });
    }
    if let Some(step) = presentation_step(snapshot, view, tool, &pointer) {
        return Ok(step);
    }
    if view.placement == TEXT_TOOL {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
        return Ok(text_pointer(snapshot, sheet(), view, tool, &pointer, now));
    }
    let next = |change: &dyn Fn(&mut ViewState)| {
        let mut next = view.clone();
        change(&mut next);
        (next != *view).then_some(next)
    };
    let open = || Gesture::decode(&view.gesture);
    if let Some(step) = tool_step(sheet, view, tool, &pointer) {
        return Ok(step);
    }
    Ok(match tool {
        "canvasPointerDown" if !view.placement.is_empty() && pointer.button == 0.0 => match placement_call(snapshot, sheet(), &view.placement, pointer.x, pointer.y) {
            Some(call) => PointerStep { placement: Some(call), view: next(&|view| view.placement.clear()), ..Default::default() },
            None => PointerStep::default(),
        },
        "canvasPointerDown" => {
            let pressed = press_layers(snapshot, sheet(), selected, &pointer, &view.layers);
            let gesture = pressed.gesture.map_or_else(String::new, |gesture| gesture.encode());
            let view = next(&|view| {
                view.gesture.clone_from(&gesture);
                if let Some(page) = pressed.focus_page.filter(|page| *page != view.page) {
                    view.page = page;
                    view.anchor = None;
                    view.comment_offset = None;
                }
            });
            PointerStep { effects: pressed.effects, view, ..Default::default() }
        }
        "canvasPointerMove" => {
            let gesture = open().map(|mut gesture| {
                drag(&mut gesture, &pointer);
                gesture
            });
            match gesture.filter(|gesture| gesture.travelled) {
                Some(gesture) => PointerStep { view: next(&|view| view.gesture = gesture.encode()), ..Default::default() },
                None => PointerStep::default(),
            }
        }
        "canvasPointerUp" => match open() {
            Some(gesture) if !gesture.travelled && pointer.button == 0.0 && !pointer.cancelled && !pointer.shift && !pointer.toggle && filled(snapshot, sheet(), &pointer, &view.layers).is_some() => {
                let (id, widget) = filled(snapshot, sheet(), &pointer, &view.layers).expect("a fillable widget under the pointer");
                form_step(view, &id, &widget)
            }
            Some(gesture) => {
                let released = release_layers(snapshot, sheet(), gesture, &pointer, &view.layers);
                PointerStep { effects: released.effects, changes: released.changes, view: next(&|view| view.gesture.clear()), ..Default::default() }
            }
            None => PointerStep::default(),
        },
        "canvasDoubleClick" => match hit_test_layers(snapshot, sheet(), pointer.x, pointer.y, &view.layers).and_then(|hit| editable_text(snapshot, sheet(), &[hit], &view.layers)) {
            Some(id) => PointerStep { effects: vec![select_effect(&id, "replace")], view: next(&|view| (view.editing, view.gesture) = (id.clone(), String::new())), ..Default::default() },
            None => PointerStep::default(),
        },
        _ => PointerStep::default(),
    })
}

/// 📝️ The fillable widget under the pointer, when pressing it does more than select it.
fn filled(snapshot: &PdfSnapshot, sheet: &PageSheet, pointer: &Pointer, toggled: &str) -> Option<(String, FormWidget)> {
    let id = hit_test_layers(snapshot, sheet, pointer.x, pointer.y, toggled)?;
    let widget = form_widget(snapshot, &id).filter(|widget| widget_press(widget) != FormPress::Select)?;
    Some((id, widget))
}

/// 👆️ Selects the clicked widget and either fills it or opens its field on the page.
fn form_step(view: &ViewState, id: &str, widget: &FormWidget) -> PointerStep {
    let mut next = ViewState { gesture: String::new(), editing: String::new(), ..view.clone() };
    let press = widget_press(widget);
    if press == FormPress::Type { next.editing = id.to_owned(); }
    let placement = match press {
        FormPress::Fill(args) => Some(("fill-form-field", semio_framework_value::DslValue::from(args))),
        FormPress::Type | FormPress::Select => None,
    };
    PointerStep { effects: vec![select_effect(id, "replace")], placement, view: (next != *view).then_some(next), ..Default::default() }
}

/// 🎯️ What a menu request at a canvas position is about, from the arguments the painted page window handed the host: the position, the layout and the hidden layers.
/// `None` when the request carries no position on a painted page window, `Some(None)` for a position that holds no object.
pub fn menu_subject(snapshot: &PdfSnapshot, args: Option<&semio_framework_value::DslValue>) -> Option<Option<String>> {
    let entries = args?.as_object()?;
    let entry = |key: &str| entries.iter().find(|(name, _)| name == key).map(|(_, value)| value);
    let number = |key: &str| entry(key).and_then(semio_framework_value::DslValue::as_f64);
    let flag = |key: &str| match entry(key) {
        Some(semio_framework_value::DslValue::Bool(flag)) => Some(*flag),
        _ => None,
    };
    let layout = PageLayout { spread: flag("spread")?, cover: flag("cover")? };
    let toggled = entry("layers").and_then(semio_framework_value::DslValue::as_str)?;
    Some(hit_test_layers(snapshot, &PageSheet::arranged(snapshot, layout), number("worldX")?, number("worldY")?, toggled))
}

/// 🖱️ The selection effect that picks or toggles one object.
pub fn select_effect(id: &str, merge: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(115),
        action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework_value::DslValue::from(json!({ "domainId": OBJECT_DOMAIN, "targets": json!([{ "granularity": "object", "id": id }]).to_string(), "merge": merge, "method": "pick" }))),
        delay_ms: 0,
    }
}

//#endregion 🖐️Manipulation
