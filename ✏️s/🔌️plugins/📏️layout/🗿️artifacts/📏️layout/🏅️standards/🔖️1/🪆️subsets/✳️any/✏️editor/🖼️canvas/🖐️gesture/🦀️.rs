//! 🖐️ The Blueprint pointer gesture: marquee, move, resize, guide and draw drags. It is ephemeral local state in the window
//! transient from press to release; the release is the only step that emits, as ONE transaction.

use super::marquee::{intersects, ordered, selectable, visible, MarqueeIndex};
use super::snap::{candidates, extent, snap_move, SnapIndex, SNAP_TOLERANCE_PX};
use crate::add_frame::{built, default_size};
use crate::duplicate_selection::{copy_of, OFFSET};
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_framework_surface_paint_rulers::{guide_at, GUIDE_GRAB_DISTANCE};
use semio_framework_surface_paint_snapping::{Guide, GuideAxis};
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::{chrome_layer, rect_segments};
use semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::hit_test_page_frames;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, FrameBoundsPreview, LayoutBounds, LayoutRect, Page, TextStory};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::create_story::CreateStory;
use semio_s_artifact_layout_layout_mutations_content::set_page_guides::SetPageGuides;
use semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame;
use semio_s_artifact_layout_layout_mutations_frames::drag_frames::DragFrames;
use semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame;
use semio_s_artifact_layout_layout_mutations_frames::resize_frame::ResizeFrame;
use semio_s_artifact_layout_layout_mutations_frames::scale_frames::ScaleFrames;
use semio_framework_value_derive::{FromValue, ToValue};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// 🎯️ The least screen size of a target: a resize handle and a thin frame take a press this wide.
pub const TARGET_PX: f64 = 24.0;
/// 📏️ The most guides one page holds.
pub const GUIDE_LIMIT: usize = 64;
const MINIMUM_EXTENT: f64 = 1.0;
const SNAP_COLOR: [f32; 4] = [0.93, 0.15, 0.6, 1.0];
const GESTURE_COLOR: [f32; 4] = [0.1, 0.45, 0.95, 1.0];

/// 🖊️ The kind of pointer that presses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerDevice {
    #[default]
    Mouse,
    Pen,
    Touch,
}

impl PointerDevice {
    /// 🔎️ The device a host `pointerType` names; a host sends none for a mouse.
    pub fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("pen") => Self::Pen,
            Some("touch") => Self::Touch,
            _ => Self::Mouse,
        }
    }

    /// 🤏️ Screen pixels a press may wander before it is a drag.
    pub fn drag_threshold(self) -> f64 {
        match self {
            Self::Mouse => 3.0,
            Self::Pen => 6.0,
            Self::Touch => 10.0,
        }
    }
}

/// 🖱️ One pointer sample of the Blueprint window with the keys held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerSample {
    pub screen: [f64; 2],
    pub world: [f64; 2],
    pub extend: bool,
    pub duplicate: bool,
    pub free: bool,
    pub ruler: Option<GuideAxis>,
    pub device: PointerDevice,
}

impl PointerSample {
    /// 🧭️ The sample of one host command: the host's own world position when it sends one, else the window camera's.
    pub fn at(config: &LayoutWindowConfig, screen: [f64; 2], viewport: [f64; 2], world: [Option<f64>; 2]) -> Self {
        let camera = semio_framework_canvas::camera::Camera { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom.max(0.0001) };
        let viewport = semio_framework_canvas::camera::Viewport { width: viewport[0].max(1.0) as u32, height: viewport[1].max(1.0) as u32, dpr: 1.0 };
        let projected = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(screen[0], screen[1]));
        let world = match world {
            [Some(x), Some(y)] => [x, y],
            _ => [projected.x, projected.y],
        };
        Self { screen, world, ..Self::default() }
    }
}

/// 🎚️ Where a sample sits in the gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerPhase {
    Press,
    Drag,
    Release,
    Cancel,
}

/// 💾️ The gesture in flight, as the window transient holds it between pointer events.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutPointerGesture {
    pub kind: String,
    pub serial: String,
    pub revision: String,
    pub page_id: String,
    pub press_screen: Vec<f64>,
    pub press: Vec<f64>,
    pub zoom: f64,
    pub threshold: f64,
    pub travelled: bool,
    pub extend: bool,
    pub duplicate: bool,
    pub targets: Vec<String>,
    pub pressed: String,
    pub frame: Vec<f64>,
    pub rotation: f64,
    pub handle: Vec<f64>,
    pub delta: Vec<f64>,
    pub guide: Option<u32>,
    pub axis: String,
    pub position: f64,
    pub lines: Vec<Vec<f64>>,
    pub marquee: Vec<f64>,
}

semio_framework_value::artifact_retire_struct!(LayoutPointerGesture { kind, serial, revision, page_id, press_screen, press, zoom, threshold, travelled, extend, duplicate, targets, pressed, frame, rotation, handle, delta, guide, axis, position, lines, marquee });

impl LayoutPointerGesture {
    /// 📄️ The page the gesture runs on.
    pub fn page(&self) -> &str {
        &self.page_id
    }

    /// 🔲️ The upright box `[x, y, width, height]` the gesture currently draws, in page units: the marquee, the moved or
    /// resized frames or the dragged guide; `None` before the pointer has travelled.
    pub fn outline(&self, document: &LayoutSnapshot) -> Option<[f64; 4]> {
        if !self.travelled {
            return None;
        }
        let frame = <[f64; 4]>::try_from(self.frame.as_slice()).ok();
        match self.kind.as_str() {
            "marquee" | "draw" => <[f64; 4]>::try_from(self.marquee.as_slice()).ok().map(|rect| { let [x0, y0, x1, y1] = ordered(rect); [x0, y0, x1 - x0, y1 - y0] }),
            "move" => frame.zip(<[f64; 2]>::try_from(self.delta.as_slice()).ok()).map(|([x, y, width, height], [dx, dy])| [x + dx, y + dy, width, height]),
            "resize" => resized(self).and_then(|[x, y, width, height]| extent([&LayoutBounds { x, y, width, height, rotation: self.rotation }])),
            "guide" => {
                let page = document.pages.iter().find(|page| page.id == self.page_id)?;
                Some(if self.axis == GuideAxis::Horizontal.name() { [0.0, self.position, page.width, 0.0] } else { [self.position, 0.0, 0.0, page.height] })
            }
            _ => None,
        }
    }
}

/// 🧠️ The candidate indices of the gesture in flight, built on its first move and reused by every later one.
#[derive(Default)]
pub struct GestureCache {
    key: String,
    snap: Option<Arc<SnapIndex>>,
    marquee: Option<Arc<MarqueeIndex>>,
    pub builds: usize,
}

impl GestureCache {
    fn keyed(&mut self, key: String) {
        if self.key != key {
            (self.key, self.snap, self.marquee) = (key, None, None);
        }
    }

    pub(crate) fn snap(&mut self, key: String, build: impl FnOnce() -> SnapIndex) -> Arc<SnapIndex> {
        self.keyed(key);
        let builds = &mut self.builds;
        self.snap.get_or_insert_with(|| { *builds += 1; Arc::new(build()) }).clone()
    }

    fn marquee(&mut self, key: String, build: impl FnOnce() -> MarqueeIndex) -> Arc<MarqueeIndex> {
        self.keyed(key);
        let builds = &mut self.builds;
        self.marquee.get_or_insert_with(|| { *builds += 1; Arc::new(build()) }).clone()
    }
}

/// 🗝️ Runs `work` on the one gesture cache of this app instance.
pub fn with_cache<R>(work: impl FnOnce(&mut GestureCache) -> R) -> R {
    static CACHE: Mutex<Option<GestureCache>> = Mutex::new(None);
    work(CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(GestureCache::default))
}

/// 🧾️ What one pointer event reads.
pub struct GestureContext<'a> {
    pub document: &'a LayoutSnapshot,
    pub page: &'a Page,
    pub config: &'a LayoutWindowConfig,
    pub selected: &'a [String],
    pub serial: &'a str,
    pub revision: &'a str,
    /// 🔳️ Whether the selection shows resize handles: under the Select tool only, the Transform tool has its gumball.
    pub resizable: bool,
    /// 🖊️ The frame the armed draw tool creates, `None` under any other tool.
    pub draw: Option<FrameDraw<'a>>,
}

/// 🖊️ The kind a draw tool creates and the identities its frame and, for text, its story take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameDraw<'a> {
    pub kind: &'a str,
    pub frame_id: &'a str,
    pub story_id: &'a str,
}

/// 📤️ What one pointer event publishes: document mutations, host effects and the gesture to keep (`None` ends it).
#[derive(Default)]
pub struct GestureStep {
    pub mutations: Vec<LayoutMutation>,
    pub effects: Vec<semio_framework::kernel::Effect>,
    pub gesture: Option<Box<LayoutPointerGesture>>,
    /// 🔤️ The `[frame, story]` of a drawn text frame, to open in text editing.
    pub edit: Option<[String; 2]>,
}

/// 🚦️ Advances the gesture by one pointer event.
pub fn step(context: &GestureContext<'_>, phase: PointerPhase, sample: PointerSample, open: Option<&LayoutPointerGesture>, cache: &mut GestureCache) -> GestureStep {
    if phase == PointerPhase::Press {
        return press(context, sample);
    }
    let Some(open) = open.filter(|open| open.revision == context.revision && open.page_id == context.page.id && phase != PointerPhase::Cancel) else {
        return GestureStep::default();
    };
    let gesture = advance(context, open.clone(), sample, cache);
    match phase {
        PointerPhase::Release => release(context, gesture, sample),
        _ => GestureStep { gesture: Some(Box::new(gesture)), ..GestureStep::default() },
    }
}

/// 🎯️ The local frames of `ids` a gesture may change.
fn movable<'a>(context: &GestureContext<'a>, ids: &[String]) -> Vec<&'a Frame> {
    let ids: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
    context.page.frames.iter().filter(|frame| ids.contains(frame.id()) && selectable(context.document, context.page, frame)).collect()
}

fn ids(frames: &[&Frame]) -> Vec<String> {
    frames.iter().map(|frame| frame.id().to_owned()).collect()
}

/// 🔳️ The box resize handles sit on and its turn: one frame keeps its own rotation, several share their upright extent.
fn handle_box(frames: &[&Frame]) -> Option<([f64; 4], f64)> {
    match frames {
        [frame] => { let b = frame.bounds(); Some(([b.x, b.y, b.width, b.height], b.rotation)) }
        _ => extent(frames.iter().map(|frame| frame.bounds())).map(|area| (area, 0.0)),
    }
}

/// 📍️ The eight handles `(direction, point)` of a box turned about its centre.
pub fn handles([x, y, width, height]: [f64; 4], rotation: f64) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    let (sin, cos) = rotation.sin_cos();
    [[-1.0, -1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0]].into_iter().map(move |direction: [f64; 2]| {
        let (dx, dy) = (direction[0] * width * 0.5, direction[1] * height * 0.5);
        (direction, [x + width * 0.5 + dx * cos - dy * sin, y + height * 0.5 + dx * sin + dy * cos])
    })
}

/// 🔳️ The handle nearest to `point` within `reach`. Inside the box the reach shrinks to a quarter of each side, so a
/// small frame can still be moved.
fn handle_at([x, y, width, height]: [f64; 4], rotation: f64, point: [f64; 2], reach: f64) -> Option<[f64; 2]> {
    let (sin, cos) = rotation.sin_cos();
    let (dx, dy) = (point[0] - x - width * 0.5, point[1] - y - height * 0.5);
    let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
    let inside = u.abs() <= width * 0.5 && v.abs() <= height * 0.5;
    let (reach_u, reach_v) = if inside { (reach.min(width * 0.25), reach.min(height * 0.25)) } else { (reach, reach) };
    handles([x, y, width, height], 0.0)
        .map(|(direction, _)| (direction, (u - direction[0] * width * 0.5).abs(), (v - direction[1] * height * 0.5).abs()))
        .filter(|(_, across, down)| *across <= reach_u && *down <= reach_v)
        .min_by(|a, b| a.1.hypot(a.2).total_cmp(&b.1.hypot(b.2)))
        .map(|(direction, ..)| direction)
}

/// 🪡️ The frame a press takes: the one drawn under it, unless a frame thinner than `target` lies above that one within
/// reach.
fn frame_at(context: &GestureContext<'_>, point: [f64; 2], target: f64) -> Option<String> {
    let page = context.page;
    let under = hit_test_page_frames(context.document, page, point[0] as f32, point[1] as f32);
    let thin = page.frames.iter().enumerate().rev().find(|(_, frame)| {
        let bounds = frame.bounds();
        let (width, height) = (bounds.width.max(target), bounds.height.max(target));
        let reached = LayoutBounds { x: bounds.x - (width - bounds.width) * 0.5, y: bounds.y - (height - bounds.height) * 0.5, width, height, rotation: bounds.rotation };
        bounds.width.min(bounds.height) < target && visible(context.document, page, frame) && intersects(&reached, [point[0], point[1], point[0], point[1]])
    });
    match thin {
        Some((index, frame)) if under.as_ref().is_none_or(|under| page.frames.iter().position(|frame| frame.id() == under) < Some(index)) => Some(frame.id().to_owned()),
        _ => under,
    }
}

fn guide_lines(page: &Page) -> impl Iterator<Item = (usize, Guide)> + '_ {
    page.guides.iter().enumerate().filter_map(|(index, guide)| {
        if guide.height == 0.0 {
            Some((index, Guide { axis: GuideAxis::Horizontal, position: guide.y }))
        } else {
            (guide.width == 0.0).then_some((index, Guide { axis: GuideAxis::Vertical, position: guide.x }))
        }
    })
}

fn press(context: &GestureContext<'_>, sample: PointerSample) -> GestureStep {
    let zoom = context.config.camera.zoom.max(0.0001);
    let base = LayoutPointerGesture { serial: context.serial.into(), revision: context.revision.into(), page_id: context.page.id.clone(), press_screen: sample.screen.into(), press: sample.world.into(), zoom, threshold: sample.device.drag_threshold(), extend: sample.extend, delta: vec![0.0, 0.0], ..LayoutPointerGesture::default() };
    let keep = |gesture: LayoutPointerGesture| GestureStep { gesture: Some(Box::new(gesture)), ..GestureStep::default() };
    if let Some(axis) = sample.ruler.filter(|_| context.config.show_rulers) {
        let position = sample.world[axis.coordinate()].round();
        return keep(LayoutPointerGesture { kind: "guide".into(), axis: axis.name().into(), position, ..base });
    }
    if let Some(draw) = context.draw {
        return keep(LayoutPointerGesture { kind: "draw".into(), pressed: draw.kind.into(), marquee: [sample.world, sample.world].concat(), ..base });
    }
    let chosen = movable(context, context.selected);
    if let Some((area, rotation)) = handle_box(&chosen).filter(|_| context.resizable) {
        if let Some(direction) = handle_at(area, rotation, sample.world, TARGET_PX * 0.5 / zoom) {
            return keep(LayoutPointerGesture { kind: "resize".into(), targets: ids(&chosen), frame: area.into(), rotation, handle: direction.into(), ..base });
        }
    }
    if let Some(hit) = frame_at(context, sample.world, TARGET_PX / zoom) {
        let was_selected = context.selected.contains(&hit);
        let unit = crate::selection_scope::clicked_unit(context.page, &hit, context.selected);
        if sample.extend {
            let effect = crate::layout_select_effect(&unit, "invertive");
            if was_selected {
                return GestureStep { effects: vec![effect], ..GestureStep::default() };
            }
        }
        let selection: Vec<String> = match (was_selected, sample.extend) {
            (true, _) => context.selected.to_vec(),
            (false, true) => context.selected.iter().cloned().chain(unit.iter().cloned()).collect(),
            (false, false) => unit.clone(),
        };
        let effects = if was_selected { Vec::new() } else { vec![crate::layout_select_effect(&unit, if sample.extend { "invertive" } else { "replace" })] };
        let targets = movable(context, &selection);
        let gesture = extent(targets.iter().map(|frame| frame.bounds())).filter(|_| targets.iter().any(|frame| frame.id() == hit)).map(|area| Box::new(LayoutPointerGesture { kind: "move".into(), targets: ids(&targets), pressed: hit.clone(), frame: area.into(), ..base }));
        return GestureStep { effects, gesture, ..GestureStep::default() };
    }
    if context.config.show_guides {
        let guides: Vec<(usize, Guide)> = guide_lines(context.page).collect();
        let lines: Vec<Guide> = guides.iter().map(|(_, guide)| *guide).collect();
        let reach = if sample.device == PointerDevice::Mouse { GUIDE_GRAB_DISTANCE } else { TARGET_PX * 0.5 };
        if let Some(at) = guide_at(&lines, sample.world, zoom * GUIDE_GRAB_DISTANCE / reach) {
            let (index, guide) = guides[at];
            return keep(LayoutPointerGesture { kind: "guide".into(), guide: Some(index as u32), axis: guide.axis.name().into(), position: guide.position, ..base });
        }
    }
    let seed = if sample.extend { context.selected.to_vec() } else { Vec::new() };
    keep(LayoutPointerGesture { kind: "marquee".into(), targets: seed, marquee: [sample.world, sample.world].concat(), ..base })
}

/// 🧲️ The key one gesture's candidates are cached under.
fn cache_key(gesture: &LayoutPointerGesture) -> String {
    format!("{}/{}/{}/{}/{}", gesture.serial, gesture.revision, gesture.page_id, gesture.kind, gesture.duplicate)
}

fn advance(context: &GestureContext<'_>, mut gesture: LayoutPointerGesture, sample: PointerSample, cache: &mut GestureCache) -> LayoutPointerGesture {
    let screen = [sample.screen[0] - gesture.press_screen[0], sample.screen[1] - gesture.press_screen[1]];
    let raw = [sample.world[0] - gesture.press[0], sample.world[1] - gesture.press[1]];
    let (pixels, units) = (screen[0].hypot(screen[1]), raw[0].hypot(raw[1]));
    gesture.travelled |= pixels >= gesture.threshold;
    if pixels >= 8.0 && units > 0.0 {
        gesture.zoom = pixels / units;
    }
    if !gesture.travelled {
        return gesture;
    }
    gesture.duplicate = gesture.kind == "move" && sample.duplicate;
    let snapping = context.config.snapping && !sample.free;
    gesture.lines.clear();
    match gesture.kind.as_str() {
        "marquee" => {
            gesture.marquee = [[gesture.press[0], gesture.press[1]], sample.world].concat();
        }
        "draw" => {
            let mut ends = [[gesture.press[0], gesture.press[1]], sample.world];
            let mut lines = Vec::new();
            if snapping {
                let index = cache.snap(cache_key(&gesture), || candidates(context.document, context.page, &[], None));
                ends[0] = snap_point(&index, ends[0], gesture.zoom).0;
                (ends[1], lines) = snap_point(&index, ends[1], gesture.zoom);
            }
            let [x0, y0, x1, y1] = drawn(ends[0], ends[1], sample.extend, sample.duplicate);
            if sample.extend {
                let [across, down] = [(ends[1][0] - ends[0][0]).abs(), (ends[1][1] - ends[0][1]).abs()];
                lines.retain(|line| if across >= down { line[0] == line[2] } else { line[1] == line[3] });
            }
            gesture.marquee = [x0, y0, x1, y1].into();
            gesture.lines = lines;
        }
        "move" => {
            let mut delta = raw;
            if snapping {
                let excluded = if gesture.duplicate { Vec::new() } else { gesture.targets.clone() };
                let index = cache.snap(cache_key(&gesture), || candidates(context.document, context.page, &excluded, None));
                (delta, gesture.lines) = snap_move(&index, [gesture.frame[0], gesture.frame[1], gesture.frame[2], gesture.frame[3]], delta, gesture.zoom);
            }
            gesture.delta = delta.into();
        }
        "resize" => {
            let (sin, cos) = gesture.rotation.sin_cos();
            let mut local = [raw[0] * cos + raw[1] * sin, raw[1] * cos - raw[0] * sin];
            if snapping && gesture.rotation == 0.0 {
                let index = cache.snap(cache_key(&gesture), || candidates(context.document, context.page, &gesture.targets, None));
                let edge = |axis: usize| (gesture.handle[axis] != 0.0).then(|| gesture.frame[axis] + gesture.frame[axis + 2] * (gesture.handle[axis] + 1.0) * 0.5 + local[axis]);
                let (x, y) = (edge(0), edge(1));
                let snapped = index.snap([x.as_slice(), y.as_slice()], None, SNAP_TOLERANCE_PX, gesture.zoom);
                local = [local[0] + snapped.delta[0], local[1] + snapped.delta[1]];
                gesture.lines = snapped.guides.iter().map(|line| line.to_vec()).collect();
            }
            gesture.delta = local.into();
        }
        "guide" => {
            let Some(axis) = GuideAxis::from_name(&gesture.axis) else { return gesture };
            let coordinate = axis.coordinate();
            gesture.position = sample.world[coordinate].round();
            if snapping {
                let dragged = gesture.guide.map(|index| index as usize);
                let index = cache.snap(cache_key(&gesture), || candidates(context.document, context.page, &[], dragged));
                let mut anchors: [&[f64]; 2] = [&[], &[]];
                let value = [sample.world[coordinate]];
                anchors[coordinate] = &value;
                let snapped = index.snap(anchors, None, SNAP_TOLERANCE_PX, gesture.zoom);
                if !snapped.guides.is_empty() {
                    gesture.position = sample.world[coordinate] + snapped.delta[coordinate];
                    gesture.lines = snapped.guides.iter().map(|line| line.to_vec()).collect();
                }
            }
        }
        _ => {}
    }
    gesture
}

fn snap_point(index: &SnapIndex, point: [f64; 2], zoom: f64) -> ([f64; 2], Vec<Vec<f64>>) {
    let snapped = index.snap([&point[..1], &point[1..]], None, SNAP_TOLERANCE_PX, zoom);
    ([point[0] + snapped.delta[0], point[1] + snapped.delta[1]], snapped.guides.iter().map(|line| line.to_vec()).collect())
}

/// 📐️ The box `[x0, y0, x1, y1]` a drag from `press` to `corner` draws: `square` takes the longer side for both, `centred`
/// grows about `press`.
pub fn drawn(press: [f64; 2], corner: [f64; 2], square: bool, centred: bool) -> [f64; 4] {
    let mut reach = [corner[0] - press[0], corner[1] - press[1]];
    if square {
        let side = reach[0].abs().max(reach[1].abs());
        reach = reach.map(|value| if value < 0.0 { -side } else { side });
    }
    let from = if centred { [press[0] - reach[0], press[1] - reach[1]] } else { press };
    ordered([from[0], from[1], press[0] + reach[0], press[1] + reach[1]])
}

/// 🖊️ The frame a released draw gesture creates: its dragged box, or the default size at the press for a click.
fn place(context: &GestureContext<'_>, gesture: &LayoutPointerGesture, draw: FrameDraw<'_>, snapping: bool, cache: &mut GestureCache) -> GestureStep {
    let mut step = GestureStep::default();
    let Ok([x0, y0, x1, y1]) = <[f64; 4]>::try_from(gesture.marquee.as_slice()) else { return step };
    let area = if gesture.travelled && (x1 - x0 >= MINIMUM_EXTENT || y1 - y0 >= MINIMUM_EXTENT) {
        [x0, y0, (x1 - x0).max(MINIMUM_EXTENT), (y1 - y0).max(MINIMUM_EXTENT)]
    } else {
        let mut at = [gesture.press[0], gesture.press[1]];
        if snapping {
            let index = cache.snap(cache_key(gesture), || candidates(context.document, context.page, &[], None));
            at = snap_point(&index, at, gesture.zoom).0;
        }
        let [width, height] = default_size(draw.kind);
        [at[0], at[1], width, height]
    };
    let source = match draw.kind {
        "text" => draw.story_id.to_owned(),
        "image" => match context.document.links.first() {
            Some(link) => link.id.clone(),
            None => return step,
        },
        _ => String::new(),
    };
    let Some(layer_id) = super::owning_layer(context.page, &mut step.mutations) else { return GestureStep::default() };
    if draw.kind == "text" {
        step.mutations.push(LayoutMutation::CreateStory(CreateStory { story: TextStory { id: source.clone(), content: String::new(), style_runs: Vec::new() }, index: None }));
        step.edit = Some([draw.frame_id.to_owned(), source.clone()]);
    }
    let frame = built(draw.kind, draw.frame_id.to_owned(), layer_id.clone(), area, source);
    step.mutations.push(LayoutMutation::CreateFrame(CreateFrame { page_id: context.page.id.clone(), frame, index: Some(context.page.frames.len()), layer_id: Some(layer_id) }));
    step.effects.push(crate::layout_select_effect(&[draw.frame_id.to_owned()], "replace"));
    step.effects.push(semio_framework::kernel::Effect::SetActiveTool { tool_id: crate::modes::edit::tools::select::TOOL_ID.into() });
    step
}

/// 🔲️ The ids a marquee gesture selects: its seed and the frames the rectangle touches, in page order after the seed.
pub fn marquee_selection(document: &LayoutSnapshot, page: &Page, gesture: &LayoutPointerGesture, cache: &mut GestureCache) -> Vec<String> {
    crate::selection_scope::whole_units(page, &marquee_hits(document, page, gesture, cache), None)
}

/// 🔲️ The frames the marquee itself reaches.
fn marquee_hits(document: &LayoutSnapshot, page: &Page, gesture: &LayoutPointerGesture, cache: &mut GestureCache) -> Vec<String> {
    let mut selection = gesture.targets.clone();
    let Ok(rect) = <[f64; 4]>::try_from(gesture.marquee.as_slice()) else { return selection };
    if !gesture.travelled {
        return selection;
    }
    let index = cache.marquee(cache_key(gesture), || MarqueeIndex::new(document, page));
    let seed: std::collections::HashSet<&str> = gesture.targets.iter().map(String::as_str).collect();
    selection.extend(index.query(rect).into_iter().filter_map(|at| page.frames.get(at)).map(|frame| frame.id().to_owned()).filter(|id| !seed.contains(id.as_str())));
    selection
}

/// 🔳️ The box a resize gesture leaves: the dragged edges follow the pointer and the opposite ones stay where they are.
pub fn resized(gesture: &LayoutPointerGesture) -> Option<[f64; 4]> {
    let ([x, y, width, height], [hx, hy], [du, dv]) = (<[f64; 4]>::try_from(gesture.frame.as_slice()).ok()?, <[f64; 2]>::try_from(gesture.handle.as_slice()).ok()?, <[f64; 2]>::try_from(gesture.delta.as_slice()).ok()?);
    let (next_width, next_height) = ((width + hx * du).max(MINIMUM_EXTENT), (height + hy * dv).max(MINIMUM_EXTENT));
    let (sin, cos) = gesture.rotation.sin_cos();
    let (shift_u, shift_v) = (hx * (next_width - width) * 0.5, hy * (next_height - height) * 0.5);
    let (cx, cy) = (x + width * 0.5 + shift_u * cos - shift_v * sin, y + height * 0.5 + shift_u * sin + shift_v * cos);
    Some([cx - next_width * 0.5, cy - next_height * 0.5, next_width, next_height])
}

/// 🗜️ The scaling about the fixed corner that turns a multi-frame box into its resized one.
fn scaling(gesture: &LayoutPointerGesture) -> Option<ScaleFrames> {
    let ([x, y, width, height], [next_x, next_y, next_width, next_height]) = (<[f64; 4]>::try_from(gesture.frame.as_slice()).ok()?, resized(gesture)?);
    let pivot = |at: f64, size: f64, next: f64, direction: f64| if direction < 0.0 { at + size } else if direction > 0.0 { at } else { next };
    Some(ScaleFrames { page_id: gesture.page_id.clone(), targets: gesture.targets.clone(), pivot_x: pivot(x, width, next_x + next_width * 0.5, gesture.handle[0]), pivot_y: pivot(y, height, next_y + next_height * 0.5, gesture.handle[1]), sx: next_width / width.max(MINIMUM_EXTENT), sy: next_height / height.max(MINIMUM_EXTENT) })
}

/// 🛡️ A provisional row that would be invalid keeps its committed bounds, so one bad frame never drops the preview.
pub fn sane(next: LayoutBounds, committed: &LayoutBounds) -> LayoutBounds {
    if [next.x, next.y, next.rotation, next.width, next.height].iter().all(|value| value.is_finite()) && next.width > 0.0 && next.height > 0.0 { next } else { committed.clone() }
}

/// 👁️ The provisional frame bounds of a move or resize gesture.
pub fn preview(document: &LayoutSnapshot, gesture: &LayoutPointerGesture) -> Option<FrameBoundsPreview> {
    if !gesture.travelled || gesture.duplicate {
        return None;
    }
    let project = |transform: &dyn Fn(&LayoutBounds) -> LayoutBounds| FrameBoundsPreview::for_transform(document, &gesture.page_id, &gesture.targets, |bounds| sane(transform(bounds), bounds));
    match gesture.kind.as_str() {
        "move" => project(&|bounds| LayoutBounds { x: bounds.x + gesture.delta[0], y: bounds.y + gesture.delta[1], ..bounds.clone() }),
        "resize" if gesture.targets.len() == 1 => {
            let [x, y, width, height] = resized(gesture)?;
            project(&|bounds| LayoutBounds { x, y, width, height, rotation: bounds.rotation })
        }
        "resize" => {
            let scale = scaling(gesture)?;
            project(&|bounds| scale.scaled(bounds))
        }
        _ => None,
    }
}

fn copy_id(page: &Page, id: &str, taken: &mut std::collections::HashSet<String>) -> String {
    let existing = |candidate: &str| page.frames.iter().any(|frame| frame.id() == candidate) || taken.contains(candidate);
    let mut candidate = format!("{id}-copy");
    let mut number = 2;
    while existing(&candidate) {
        candidate = format!("{id}-copy-{number}");
        number += 1;
    }
    taken.insert(candidate.clone());
    candidate
}

/// 👯️ The copies `duplicateSelection` makes of the targets, moved to where they were dragged.
fn duplicates(context: &GestureContext<'_>, gesture: &LayoutPointerGesture) -> (Vec<LayoutMutation>, Vec<String>) {
    let taken = std::cell::RefCell::new(std::collections::HashSet::new());
    let mint = |source: &str| Ok(copy_id(context.page, source, &mut taken.borrow_mut()));
    let Ok((mut arranged, _)) = crate::duplicate_selection::apply(context.document, &gesture.targets, None, mint) else { return Default::default() };
    let shift = (gesture.delta[0] - OFFSET, gesture.delta[1] - OFFSET);
    for mutation in &mut arranged.mutations {
        if let LayoutMutation::CreateFrame(create) = mutation {
            let thread = match &create.frame {
                Frame::Text { thread_next, .. } => thread_next.clone(),
                _ => None,
            };
            let id = create.frame.id().to_owned();
            create.frame = copy_of(&create.frame, &id, shift, thread);
        }
    }
    (arranged.mutations, arranged.select)
}

/// 📏️ The page's guides after the release: added, moved, or removed when dragged off the page or back onto a ruler.
fn released_guides(context: &GestureContext<'_>, gesture: &LayoutPointerGesture, sample: PointerSample) -> Option<Vec<LayoutRect>> {
    let axis = GuideAxis::from_name(&gesture.axis)?;
    let limit = if axis == GuideAxis::Horizontal { context.page.height } else { context.page.width };
    let off = sample.ruler.is_some() || gesture.position < 0.0 || gesture.position > limit;
    let line = match axis {
        GuideAxis::Horizontal => LayoutRect { x: 0.0, y: gesture.position, width: context.page.width, height: 0.0 },
        GuideAxis::Vertical => LayoutRect { x: gesture.position, y: 0.0, width: 0.0, height: context.page.height },
    };
    let mut guides = context.page.guides.clone();
    match (gesture.guide.map(|index| index as usize).filter(|index| *index < guides.len()), off) {
        (Some(index), true) => { guides.remove(index); }
        (Some(index), false) if (guides[index].x, guides[index].y) != (line.x, line.y) => guides[index] = line,
        (None, false) if gesture.travelled && guides.len() < GUIDE_LIMIT => guides.push(line),
        _ => return None,
    }
    Some(guides)
}

fn release(context: &GestureContext<'_>, gesture: LayoutPointerGesture, sample: PointerSample) -> GestureStep {
    let mut step = GestureStep::default();
    match gesture.kind.as_str() {
        "draw" => {
            if let Some(draw) = context.draw.filter(|draw| draw.kind == gesture.pressed) {
                return place(context, &gesture, draw, context.config.snapping && !sample.free, &mut GestureCache::default());
            }
        }
        "marquee" => {
            let mut cache = GestureCache::default();
            let selection = marquee_selection(context.document, context.page, &gesture, &mut cache);
            if !selection.is_empty() && gesture.travelled {
                step.effects.push(crate::layout_select_effect(&selection, "replace"));
            } else if !gesture.extend {
                step.effects.push(crate::layout_clear_selection_effect());
            }
        }
        "move" if !gesture.travelled => {
            let unit = crate::selection_scope::clicked_unit(context.page, &gesture.pressed, context.selected);
            if !gesture.extend && context.selected.len() > unit.len() {
                step.effects.push(crate::layout_select_effect(&unit, "replace"));
            }
        }
        "move" if gesture.duplicate => {
            let (mutations, copies) = duplicates(context, &gesture);
            step.mutations = mutations;
            step.effects.push(crate::layout_select_effect(&copies, "replace"));
        }
        "move" if gesture.delta != [0.0, 0.0] => step.mutations.push(LayoutMutation::DragFrames(DragFrames { page_id: gesture.page_id.clone(), targets: gesture.targets.clone(), dx: gesture.delta[0], dy: gesture.delta[1] })),
        "resize" if gesture.travelled && resized(&gesture).map(|next| next.to_vec()) != Some(gesture.frame.clone()) => {
            if let ([frame_id], Some([x, y, width, height])) = (gesture.targets.as_slice(), resized(&gesture)) {
                let (page_id, frame_id) = (gesture.page_id.clone(), frame_id.clone());
                step.mutations.push(LayoutMutation::ResizeFrame(ResizeFrame { page_id: page_id.clone(), frame_id: frame_id.clone(), new_width: width, new_height: height }));
                step.mutations.push(LayoutMutation::MoveFrame(MoveFrame { page_id, frame_id, new_x: x, new_y: y }));
            } else if let Some(scale) = scaling(&gesture) {
                step.mutations.push(LayoutMutation::ScaleFrames(scale));
            }
        }
        "guide" => {
            if let Some(guides) = released_guides(context, &gesture, sample) {
                step.mutations.push(LayoutMutation::SetPageGuides(SetPageGuides { id: gesture.page_id.clone(), guides }));
            }
        }
        _ => {}
    }
    step
}

fn line(id: String, [x0, y0, x1, y1]: [f64; 4], color: [f32; 4]) -> Value {
    chrome_layer(id, &json!([{ "kind": "move", "to": [x0, y0] }, { "kind": "line", "to": [x1, y1] }]), None, Some((color, 1.0, None)))
}

/// 🧲️ The lines a drag snapped to.
pub fn snap_layers(lines: &[Vec<f64>]) -> impl Iterator<Item = Value> + '_ {
    lines.iter().enumerate().filter_map(|(index, ends)| Some(line(format!("layout.gesture.snap.{index}"), <[f64; 4]>::try_from(ends.as_slice()).ok()?, SNAP_COLOR)))
}

/// 🖌️ The editor chrome of the gesture: marquee rectangle, snap lines, dragged guide, duplicate ghosts and, at rest or
/// while resizing, the resize handles of the selection.
pub fn overlay(document: &LayoutSnapshot, page: &Page, zoom: f64, gesture: Option<&LayoutPointerGesture>, selected: &[String]) -> Vec<Value> {
    let zoom = zoom.max(0.0001);
    let mut layers = Vec::new();
    let dragging = gesture.filter(|gesture| gesture.travelled);
    if let Some(gesture) = dragging {
        if let (true, Ok(rect)) = (matches!(gesture.kind.as_str(), "marquee" | "draw"), <[f64; 4]>::try_from(gesture.marquee.as_slice())) {
            let [x0, y0, x1, y1] = ordered(rect);
            layers.push(chrome_layer("layout.gesture.marquee", &rect_segments(x0, y0, x1 - x0, y1 - y0), Some([0.1, 0.45, 0.95, 0.12]), Some((GESTURE_COLOR, 1.0, Some([4.0, 3.0])))));
        }
        if gesture.duplicate {
            let chosen: std::collections::HashSet<&str> = gesture.targets.iter().map(String::as_str).collect();
            for frame in page.frames.iter().filter(|frame| chosen.contains(frame.id()) && selectable(document, page, frame)) {
                let [x, y, width, height] = extent([frame.bounds()]).unwrap_or_default();
                layers.push(chrome_layer(format!("layout.gesture.copy.{}", frame.id()), &rect_segments(x + gesture.delta[0], y + gesture.delta[1], width, height), None, Some((GESTURE_COLOR, 1.0, Some([4.0, 3.0])))));
            }
        }
        if gesture.kind == "guide" {
            let ends = match GuideAxis::from_name(&gesture.axis) {
                Some(GuideAxis::Horizontal) => [0.0, gesture.position, page.width, gesture.position],
                _ => [gesture.position, 0.0, gesture.position, page.height],
            };
            layers.push(line("layout.gesture.guide".into(), ends, GESTURE_COLOR));
        }
        layers.extend(snap_layers(&gesture.lines));
    }
    if gesture.is_none_or(|gesture| !gesture.travelled || gesture.kind == "resize") {
        let ids: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
        let chosen: Vec<&Frame> = page.frames.iter().filter(|frame| ids.contains(frame.id()) && selectable(document, page, frame)).collect();
        let area = match dragging.filter(|gesture| gesture.kind == "resize") {
            Some(gesture) => resized(gesture).map(|area| (area, gesture.rotation)),
            None => handle_box(&chosen),
        };
        if let Some((area, rotation)) = area {
            let size = 8.0 / zoom;
            layers.extend(handles(area, rotation).enumerate().map(|(index, (_, point))| chrome_layer(format!("layout.gesture.handle.{index}"), &rect_segments(point[0] - size * 0.5, point[1] - size * 0.5, size, size), Some([1.0, 1.0, 1.0, 1.0]), Some((GESTURE_COLOR, 1.0, None)))));
        }
    }
    layers
}
