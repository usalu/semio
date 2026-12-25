//! 🖼️ The shared 2D canvas of the DWG editor and viewers: an incrementally updated scene cache, the canvas records of its
//! items (level of detail, lineweights, linetypes, text, light and dark) and the [cached picture](picture) they are published as.
//! [Canvas paths](https://html.spec.whatwg.org/multipage/canvas.html#dom-path2d)

use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSceneItem, DwgSceneText, DwgSegment, DwgSpace, DwgTextAlign};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::fmt::Write;
use std::rc::Rc;

#[path = "🗺️picture/🦀️.rs"]
pub mod picture;

/// 🔤️ The catalog font DWG text is drawn with, monospaced at [`ADVANCE`] em.
pub const FONT: &str = "Share Tech Mono";
/// 📏️ The advance of one character in ems.
pub const ADVANCE: f64 = 0.55;
const PIXELS_PER_MILLIMETRE: f64 = 96.0 / 25.4;
const READABLE_TEXT_PIXELS: f64 = 3.0;
const CACHE_ENTRIES: usize = 4;

/// 🎛️ What the canvas records depend on besides the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DwgCanvasStyle {
    /// 🌗️ `None` follows the theme.
    pub dark: Option<bool>,
    pub lineweights: bool,
    /// 🔍️ Zoom rounded to a power of two, so a camera move rarely repaints.
    pub zoom: f64,
    /// 🔬️ Keeps sub-pixel objects and small texts, for a canvas whose camera never reaches the plugin.
    pub detail: bool,
}

/// 🪣️ Rounds a zoom to the nearest power of two.
pub fn zoom_bucket(zoom: f64) -> f64 {
    2f64.powi(zoom.max(1e-9).log2().round() as i32)
}

struct SceneEntry {
    snapshot: DwgSnapshot,
    space: u64,
    scene: Rc<DwgScene>,
    revision: Option<[u8; 32]>,
    bounds: OnceCell<Option<[f64; 4]>>,
    build: u64,
    basis: Option<u64>,
    changed: Rc<[u64]>,
}

thread_local! {
    static SCENES: RefCell<Vec<SceneEntry>> = const { RefCell::new(Vec::new()) };
    static REVISION: Cell<Option<[u8; 32]>> = const { Cell::new(None) };
    static BUILDS: Cell<u64> = const { Cell::new(0) };
}

/// 📌️ Runs `run` knowing the content revision of the document it reads, so caches recognise it without comparing the drawing.
pub fn pinned<T>(revision: Option<[u8; 32]>, run: impl FnOnce() -> T) -> T {
    let outer = REVISION.replace(revision.filter(|revision| *revision != [0; 32]));
    let out = run();
    REVISION.set(outer);
    out
}

/// 🪪️ The pinned content revision.
pub fn revision() -> Option<[u8; 32]> {
    REVISION.get()
}

/// 📦️ The bounds of a cached scene, measured once.
pub fn bounds(scene: &Rc<DwgScene>) -> Option<[f64; 4]> {
    SCENES.with(|cell| cell.borrow().iter().find(|entry| Rc::ptr_eq(&entry.scene, scene)).map(|entry| *entry.bounds.get_or_init(|| entry.scene.bounds()))).unwrap_or_else(|| scene.bounds())
}

/// 🗺️ The scene space of a session space handle.
pub fn space_of(space: u64) -> DwgSpace {
    if space == 0 { DwgSpace::Model } else { DwgSpace::Layout(space) }
}

/// 🔁️ Handles that were put, changed or removed between two object lists.
pub fn changed_handles(before: &DwgSnapshot, after: &DwgSnapshot) -> Vec<u64> {
    let mut old: std::collections::HashMap<u64, _> = before.drawing.objects.iter().map(|object| (object.handle, object)).collect();
    let mut changed: Vec<u64> = after.drawing.objects.iter().filter(|object| old.remove(&object.handle) != Some(object)).map(|object| object.handle).collect();
    changed.extend(old.into_keys());
    changed
}

/// 🎬️ The scene of `snapshot` in `space`, updated only for what changed since it was last asked for.
pub fn scene(snapshot: &DwgSnapshot, space: u64) -> Rc<DwgScene> {
    SCENES.with(|cell| {
        let mut entries = cell.borrow_mut();
        let pinned = REVISION.get();
        let known = entries.iter().position(|entry| entry.space == space && pinned.is_some() && entry.revision == pinned && entry.snapshot.drawing.objects.len() == snapshot.drawing.objects.len());
        if let Some(at) = known.or_else(|| entries.iter().position(|entry| entry.space == space && entry.snapshot.drawing == snapshot.drawing && entry.snapshot.header == snapshot.header)) {
            let mut entry = entries.remove(at);
            entry.revision = pinned.or(entry.revision);
            let scene = entry.scene.clone();
            entries.insert(0, entry);
            return scene;
        }
        let reusable = entries.iter().position(|entry| entry.space == space && entry.scene.accepts(&snapshot.header));
        let updated = reusable.and_then(|at| {
            let entry = entries.remove(at);
            let changed = changed_handles(&entry.snapshot, snapshot);
            if changed.len() * 2 > snapshot.drawing.objects.len() { return None; }
            let mut scene = Rc::unwrap_or_clone(entry.scene);
            let touched = scene.update(&snapshot.drawing, &changed);
            Some((scene, touched.map(|touched| (entry.build, touched))))
        });
        let (scene, touched) = updated.unwrap_or_else(|| (DwgScene::build(&snapshot.drawing, &snapshot.header, space_of(space)), None));
        let scene = Rc::new(scene);
        let (basis, changed) = touched.map_or_else(|| (None, Vec::new()), |(basis, touched)| (Some(basis), touched));
        let build = BUILDS.get() + 1;
        BUILDS.set(build);
        entries.insert(0, SceneEntry { snapshot: snapshot.clone(), space, scene: scene.clone(), revision: pinned, bounds: OnceCell::new(), build, basis, changed: changed.into() });
        entries.truncate(CACHE_ENTRIES);
        scene
    })
}

/// 🧾️ The build of a cached scene, the build it patched and the handles that patch touched.
pub fn changes(scene: &Rc<DwgScene>) -> Option<(u64, Option<u64>, Rc<[u64]>)> {
    SCENES.with(|cell| cell.borrow().iter().find(|entry| Rc::ptr_eq(&entry.scene, scene)).map(|entry| (entry.build, entry.basis, entry.changed.clone())))
}

/// 🫥️ `selection` without the objects the drawing no longer holds, which a flat selection domain keeps.
pub fn live_selection<'a>(snapshot: &DwgSnapshot, scene: &DwgScene, selection: &'a [u64]) -> std::borrow::Cow<'a, [u64]> {
    let mut missing: HashSet<u64> = selection.iter().copied().filter(|&handle| scene.items_of(handle).is_empty()).collect();
    if missing.is_empty() { return selection.into(); }
    for object in &snapshot.drawing.objects { missing.remove(&object.handle); }
    selection.iter().copied().filter(|handle| !missing.contains(handle)).collect::<Vec<_>>().into()
}

/// 📍️ World (y up) to canvas (y down, relative to the scene origin).
pub fn to_canvas(origin: [f64; 2], point: [f64; 2]) -> [f64; 2] {
    [point[0] - origin[0], origin[1] - point[1]]
}

/// 📍️ Canvas back to world.
pub fn to_world(origin: [f64; 2], point: [f64; 2]) -> [f64; 2] {
    [point[0] + origin[0], origin[1] - point[1]]
}

/// 🔲️ World bounds `[min x, min y, max x, max y]` as a canvas rectangle.
pub fn canvas_bounds(origin: [f64; 2], bounds: [f64; 4]) -> [f64; 4] {
    let (low, high) = (to_canvas(origin, [bounds[0], bounds[3]]), to_canvas(origin, [bounds[2], bounds[1]]));
    [low[0], low[1], high[0], high[1]]
}

/// 🔤️ A JSON string literal.
pub fn quoted(text: &str) -> String {
    semio_framework_pack_json::to_json_string(&text.to_string())
}

fn number(value: f64) -> f64 {
    let rounded = (value * 1e4).round() / 1e4;
    if rounded == 0.0 || !rounded.is_finite() { 0.0 } else { rounded }
}

fn point(out: &mut String, origin: [f64; 2], at: [f64; 2]) {
    let at = to_canvas(origin, at);
    let _ = write!(out, "[{},{}]", number(at[0]), number(at[1]));
}

/// ✒️ The canvas path records of `segments`.
pub fn path(origin: [f64; 2], segments: &[DwgSegment]) -> String {
    let mut out = String::from("[");
    for (index, segment) in segments.iter().enumerate() {
        if index > 0 { out.push(','); }
        match segment {
            DwgSegment::Move(to) => { out.push_str("{\"kind\":\"move\",\"to\":"); point(&mut out, origin, *to); }
            DwgSegment::Line(to) => { out.push_str("{\"kind\":\"line\",\"to\":"); point(&mut out, origin, *to); }
            DwgSegment::Cubic(first, second, to) => {
                out.push_str("{\"kind\":\"cubic\",\"ctrl1\":");
                point(&mut out, origin, *first);
                out.push_str(",\"ctrl2\":");
                point(&mut out, origin, *second);
                out.push_str(",\"to\":");
                point(&mut out, origin, *to);
            }
            DwgSegment::Close => out.push_str("{\"kind\":\"close\""),
        }
        out.push('}');
    }
    out.push(']');
    out
}

fn paint_of(color: [f64; 4], foreground: bool, dark: Option<bool>) -> String {
    if foreground && dark.is_none() { return "\"ink\":{\"role\":\"foreground\"},\"color\":[0.5,0.5,0.5,1]".into(); }
    format!("\"color\":[{},{},{},{}]", number(color[0]), number(color[1]), number(color[2]), number(color[3]))
}

fn text_node(out: &mut String, origin: [f64; 2], handle: u64, index: usize, text: &DwgSceneText, color: &str, style: DwgCanvasStyle) -> bool {
    let content: String = text.runs.iter().map(|run| run.text.as_str()).collect();
    if content.is_empty() || text.height <= 0.0 { return false; }
    let size = text.height;
    if !style.detail && size * style.zoom < READABLE_TEXT_PIXELS {
        let (from, to) = (text.corners[0], text.corners[1]);
        let _ = write!(out, ",{{\"id\":\"{handle}-t{index}\",\"pickId\":\"{handle}\",\"segments\":{},\"stroke\":{{{color},\"width\":1,\"screenSpace\":true}}}}", path(origin, &[DwgSegment::Move(from), DwgSegment::Line(to)]));
        return true;
    }
    let natural = content.chars().count() as f64 * ADVANCE * size;
    let width_factor = match text.fit_width {
        Some(width) if natural > 0.0 => width / natural,
        _ => text.width_factor.max(1e-3),
    };
    let shift = match text.align {
        DwgTextAlign::Left => 0.0,
        DwgTextAlign::Center => -natural * width_factor / 2.0,
        DwgTextAlign::Right => -natural * width_factor,
    };
    let (sin, cos) = text.rotation.sin_cos();
    let anchor = to_canvas(origin, [text.anchor[0] + shift * cos, text.anchor[1] + shift * sin]);
    let mirror = if text.mirrored { -1.0 } else { 1.0 };
    let _ = write!(
        out,
        ",{{\"id\":\"{handle}-t{index}\",\"pickId\":\"{handle}\",\"transform\":[{},{},{},{},{},{}],\"x\":0,\"y\":{},\"text\":{{\"content\":{},\"fontFamily\":\"{FONT}\",\"size\":{}}},\"fill\":{{{color}}}}}",
        number(cos * width_factor * mirror), number(-sin * width_factor * mirror), number(sin + cos * text.oblique.tan() * -1.0), number(cos), number(anchor[0]), number(anchor[1]), number(-size), quoted(&content), number(size)
    );
    true
}

/// ✂️ The clip rectangle of a layout viewport as the canvas record's `clipRect`.
fn clipped(out: &mut String, origin: [f64; 2], clip: Option<[f64; 4]>) {
    let Some(clip) = clip else { return };
    let [left, top, right, bottom] = canvas_bounds(origin, clip);
    let _ = write!(out, ",\"clipRect\":[{},{},{},{}]", number(left), number(top), number(right - left), number(bottom - top));
}

/// 🖍️ One scene item as canvas records, each prefixed with a comma; returns how many.
pub fn item_nodes(out: &mut String, origin: [f64; 2], item: &DwgSceneItem, style: DwgCanvasStyle) -> usize {
    let mut records = usize::from(!item.segments.is_empty());
    let dark = style.dark.unwrap_or(false);
    let color = paint_of(item.resolved_color(dark), item.foreground, style.dark);
    if !item.segments.is_empty() {
        let width = if style.lineweights { (item.width * PIXELS_PER_MILLIMETRE).max(1.0) } else { 1.0 };
        let _ = write!(out, ",{{\"id\":\"{0}\",\"pickId\":\"{0}\",\"segments\":{1}", item.handle, path(origin, &item.segments));
        if item.stroke {
            let _ = write!(out, ",\"stroke\":{{{color},\"width\":{},\"screenSpace\":true", number(width));
            if !item.dashes.is_empty() && item.dashes.iter().sum::<f64>() * style.zoom >= 3.0 {
                let dashes: Vec<String> = item.dashes.iter().map(|dash| number((dash.abs() * style.zoom).max(0.5)).to_string()).collect();
                let _ = write!(out, ",\"dash\":[{}]", dashes.join(","));
            }
            out.push('}');
        }
        if let Some(fill) = &item.fill {
            let _ = write!(out, ",\"fill\":{{{}}},\"fillRule\":\"evenodd\"", paint_of(if fill.foreground { item.resolved_color(dark) } else { fill.color }, fill.foreground, style.dark));
        }
        clipped(out, origin, item.clip);
        out.push('}');
    }
    for (index, text) in item.texts.iter().enumerate() {
        records += usize::from(text_node(out, origin, item.handle, index, text, &color, style));
    }
    records
}

/// 🗺️ Every object a canvas can select, in whichever space it lies.
pub fn selectable_objects(snapshot: &DwgSnapshot) -> impl Iterator<Item = u64> + '_ {
    snapshot.drawing.objects.iter().filter(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::Entity(_)))).map(|object| object.handle)
}

/// 🔁️ A framing revision that changes with the document, the shown space and a moved scene origin, not with an edit of the
/// same document.
pub fn framing_seed(snapshot: &DwgSnapshot, space: u64, scene: &DwgScene) -> u32 {
    let strings = &snapshot.header.strings;
    snapshot.version.bytes().chain(strings.fingerprint_guid.bytes()).chain(strings.version_guid.bytes()).chain(space.to_le_bytes()).chain(scene.anchors().to_le_bytes()).fold(2_166_136_261u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619))
}

/// 👥️ What every other user selects in `domain`, with the colour each was given.
pub fn peer_selections(interaction: &semio_plugin::app::InteractionView<'_>, domain: &str) -> Vec<(u8, Vec<u64>)> {
    interaction.peers.iter().filter_map(|(_, peer)| {
        let selected = &peer.interaction.as_ref()?.domains.iter().find(|candidate| candidate.domain == domain)?.selected;
        let handles: Vec<u64> = selected.iter().filter_map(|id| id.parse().ok()).collect();
        (!handles.is_empty()).then(|| (peer.color.unwrap_or(0), handles))
    }).collect()
}

/// 🌈️ The outline colour of one peer.
pub fn peer_color(color: u8) -> [f64; 4] {
    const COLORS: [[f64; 4]; 6] = [[0.91, 0.30, 0.24, 1.0], [0.18, 0.70, 0.36, 1.0], [0.61, 0.35, 0.71, 1.0], [0.95, 0.61, 0.07, 1.0], [0.09, 0.63, 0.72, 1.0], [0.84, 0.20, 0.55, 1.0]];
    COLORS[usize::from(color) % COLORS.len()]
}
