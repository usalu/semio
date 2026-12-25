"""✂️ Splits the picking, turned view, view aids and transform tool of surface paint into their own crates; the raster host keeps thin adapters."""
import os, re, sys

ROOT = '/private/tmp/l3'
PAINT = '🧰️framework/🔨️modules/🗺️surface/🎨️paint'


def path(p):
    return os.path.join(ROOT, p)


def read(p):
    return open(path(p), encoding='utf-8').read()


def write(p, s):
    os.makedirs(os.path.dirname(path(p)), exist_ok=True)
    open(path(p), 'w', encoding='utf-8').write(s)


def sub(s, old, new, count=1):
    assert s.count(old) == count, (old, s.count(old), count)
    return s.replace(old, new)


def between(s, start, end=None):
    a = s.index(start)
    return s[a:] if end is None else s[a:s.index(end, a)]


def cut(s, start, end):
    a = s.index(start)
    b = s.index(end, a)
    return s[:a] + s[b:]


CANVAS = 'canvas = { path = "../../../../../🖼️canvas/📦️packages/🦀️rust", package = "semio-framework-canvas" }'


def dependency(name, at, extra=''):
    return f'{name} = {{ path = "{at}"{extra} }}'


PIXELS = dependency('semio-framework-pixels', '../../../../../🔲️pixels/📦️packages/🦀️rust')
VALUE = dependency('semio-framework-value', '../../../../../🌱️value/📦️packages/🦀️rust')
SERDE = 'serde = { version = "1.0.219", features = ["derive"] }\nserde_json = "1.0.140"'
DOCUMENT = dependency('semio-framework-surface-paint-document', '../../../📄️document-json/📦️packages/🦀️rust')
SNAPPING = dependency('semio-framework-surface-paint-snapping', '../../../🧲️snapping/📦️packages/🦀️rust')
RULERS = dependency('semio-framework-surface-paint-rulers', '../../../📏️rulers/📦️packages/🦀️rust')
KEYS = dependency('semio-framework-surface-paint-pixel-keys', '../../../🎹️pixel-keys/📦️packages/🦀️rust')
GESTURE = dependency('semio-framework-surface-paint-transform-gesture', '../../../🔄️transform-gesture/📦️packages/🦀️rust')


def manifest(folder, name, description, dependencies, dev=()):
    body = f'''[package]
workspace = "../../../../../.."
name = "{name}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "{description}"

[package.metadata.semio]
role = "framework"
id = "{name.removeprefix('semio-framework-')}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + '\n'.join(dependencies) + '\n'
    if dev:
        body += '\n[dev-dependencies]\n' + '\n'.join(dev) + '\n'
    write(f'{PAINT}/{folder}/📦️packages/🦀️rust/Cargo.toml', body)


# region picking
source = read(f'{PAINT}/🎯️picking/🦀️.rs')
body = between(source, "/// 📐️ Axis-aligned screen/world rect", "// #endregion 🔖️Picking")
body = body.replace('pub(super) ', 'pub ')
body = sub(body, 'struct PickTargetJson', 'struct PickTargetJson') if False else body
body = sub(body, '    fn from_points(', '    pub fn from_points(')
body = sub(body, '    domain: String,\n    pub id: String,\n    generality: u8,', '    pub domain: String,\n    pub id: String,\n    pub generality: u8,')
body = sub(body, 'impl RasterHost {', '''/// 🗺️ What hit testing reads of the raster host: the live camera, its viewport and the document's layers.
pub struct PickScene<'a> {
    pub camera: &'a Camera,
    pub viewport: &'a Viewport,
    pub layers: &'a [LayerNode],
}

impl PickScene<'_> {''')
body = body.replace('&self.camera, &self.viewport', 'self.camera, self.viewport')
body = sub(body, 'walk(&self.document.layers,', 'walk(self.layers,', 2)
body = sub(body, '''    pub fn pick_targets_at_screen_json(&self, sx: f64, sy: f64) -> String {
        let (sx, sy) = self.frame_point(sx, sy);
''', '''    pub fn pick_targets_json(&self, sx: f64, sy: f64) -> String {
''')
body = sub(body, 'pub fn marquee_hits_json(&self, query_json: &str) -> Result<String, FrameworkSurfacePaintError> {',
           'pub fn marquee_hits_json(&self, query_json: &str, frame: impl Fn(f64, f64) -> (f64, f64)) -> Result<String, FrameworkSurfacePaintError> {')
body = sub(body, '.map(|p| self.frame_point(p.x, p.y))', '.map(|p| frame(p.x, p.y))')
write(f'{PAINT}/🎯️picking/🦀️.rs', '''//! 🎯️ Picking of surface paint: the screen rectangle, the pick and query wire records and hit testing, marquee hits and the
//! navigator's fit and overlay over a camera, a viewport and a layer tree.

use canvas::camera::{self, Camera, Viewport};
use canvas::{Affine, Point};
use semio_framework_surface_paint_document::{FrameworkSurfacePaintError, LayerNode};

''' + body.rstrip() + '''

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''')

unit = f'{PAINT}/🧪️tests/🔬️unit/🦀️.rs'
tests = read(unit)
moved = between(tests, '#[test]\nfn screen_rect_contains_and_intersects', '#[test]\nfn navigator_fit_camera_json_falls_back')
write(f'{PAINT}/🎯️picking/🧪️tests/🦀️.rs', '//! 🧪️ Screen rectangle containment, intersection and union.\n\nuse super::ScreenRect;\n\n' + moved.rstrip() + '\n')
write(unit, sub(tests, moved, ''))
manifest('🎯️picking', 'semio-framework-surface-paint-picking', 'Surface paint: hit testing, marquee hits and navigator framing over a layer tree', [CANVAS, VALUE, DOCUMENT, SERDE])

write(f'{PAINT}/🖥️raster-host/🎯️picking/🦀️.rs', '''//! 🎯️ Hit testing on the raster host: surface positions turned back into the frame and handed to the picking crate.

use super::super::{FrameworkSurfacePaintError, RasterHost};
use semio_framework_surface_paint_picking::PickScene;

impl RasterHost {
    fn pick_scene(&self) -> PickScene<'_> {
        PickScene { camera: &self.camera, viewport: &self.viewport, layers: &self.document.layers }
    }

    /// 🎯️ Stacked pick targets at a screen point, topmost first.
    pub fn pick_targets_at_screen_json(&self, sx: f64, sy: f64) -> String {
        let (sx, sy) = self.frame_point(sx, sy);
        self.pick_scene().pick_targets_json(sx, sy)
    }

    /// 🖱️ Pixel layer ids hit by a screen-space marquee.
    pub fn marquee_hits_json(&self, query_json: &str) -> Result<String, FrameworkSurfacePaintError> {
        self.pick_scene().marquee_hits_json(query_json, |x, y| self.frame_point(x, y))
    }

    /// 🧭️ Fits a camera to the document content.
    pub fn navigator_fit_camera_json(&self, viewport_w: f64, viewport_h: f64) -> String {
        self.pick_scene().navigator_fit_camera_json(viewport_w, viewport_h)
    }

    /// 🧭️ The composite viewport as a rectangle on the navigator.
    pub fn navigator_viewport_overlay_json(&self, content_camera_json: &str, content_viewport_json: &str) -> Result<String, FrameworkSurfacePaintError> {
        self.pick_scene().navigator_viewport_overlay_json(content_camera_json, content_viewport_json)
    }
}
''')
# endregion

# region view turn
source = read(f'{PAINT}/🧭️view-turn/🦀️.rs')
write(f'{PAINT}/🧭️view-turn/🦀️.rs', '''//! 🧭️ The turned view, the native twin of `🖌️Paint2dHost/🧭️view-rotation/🟦️.tsx`. While turned the host computes in the frame
//! that covers the surface: pointer positions are turned back at the public entry, the finished scene is turned as one, and
//! the rulers stay on the surface edges. Only the view turns, never the document.

use canvas::camera::{Camera, Viewport};
use canvas::{Affine, BezPath, Color, FillRule, Point, Rect, Scene, Stroke, Vec2};
use semio_framework_surface_paint_pixel_keys::{PixelKeyInput, PixelKeyOutcome};
use semio_framework_surface_paint_rulers::{line_positions, ruler_minor_count, ruler_step, RULER_SIZE};
use semio_framework_view_rotation as kernel;

const LABEL_PX: f64 = 9.0;

/// 🔄️ The view turn: the clockwise degrees, the surface it was set on, and the armed drag.
#[derive(Default)]
pub struct ViewTurn {
    pub degrees: f64,
    pub surface: [u32; 2],
    pub armed: bool,
    pub drag: Option<(f64, [f64; 2])>,
}

impl ViewTurn {
    fn surface_size(&self, viewport: &Viewport) -> [f64; 2] {
        if self.surface == [0, 0] {
            return [f64::from(viewport.width), f64::from(viewport.height)];
        }
        [f64::from(self.surface[0]), f64::from(self.surface[1])]
    }

    /// 🧭️ Turns the view; the viewport becomes the frame that covers the turned surface.
    pub fn set_rotation(&mut self, viewport: &mut Viewport, degrees: f64) {
        let surface = self.surface_size(viewport);
        self.surface = [surface[0] as u32, surface[1] as u32];
        self.degrees = kernel::normalize(degrees);
        self.fit_frame(viewport);
    }

    /// 🖼️ Sizes the viewport to the frame of the turned surface.
    pub fn fit_frame(&self, viewport: &mut Viewport) {
        let frame = kernel::frame_size(self.surface_size(viewport), self.degrees);
        viewport.width = (frame[0] as u32).max(1);
        viewport.height = (frame[1] as u32).max(1);
    }

    /// 🖱️ A surface position in the frame the host computes in; unchanged while the view is upright.
    pub fn frame_point(&self, viewport: &Viewport, sx: f64, sy: f64) -> (f64, f64) {
        if self.degrees == 0.0 {
            return (sx, sy);
        }
        let [x, y] = kernel::surface_to_frame([sx, sy], self.surface_size(viewport), self.degrees);
        (x, y)
    }

    fn kernel_view(&self, camera: &Camera) -> kernel::View {
        kernel::View { x: camera.x, y: camera.y, zoom: camera.zoom.max(f64::EPSILON), rotation: self.degrees }
    }

    /// 📏️ Whether the ruler along the top (`true`) or left edge of a turned view measures the other image axis.
    pub fn ruler_swapped(&self, camera: &Camera, viewport: &Viewport, top: bool) -> bool {
        if self.degrees == 0.0 {
            return false;
        }
        let edge = if top { kernel::Edge::Top } else { kernel::Edge::Left };
        let axis = kernel::ruler_axis(self.kernel_view(camera), self.surface_size(viewport), edge).axis;
        axis != usize::from(!top)
    }

    /// 🕹️ A drag while armed turns the view about the middle; `true` when it was taken.
    pub fn pointer_down(&mut self, sx: f64, sy: f64) -> bool {
        if !self.armed {
            return false;
        }
        self.drag = Some((self.degrees, [sx, sy]));
        true
    }

    /// 🏃️ Follows the turn drag, in steps of 15° when `stepped`; `true` while one is in flight.
    pub fn pointer_move(&mut self, viewport: &mut Viewport, sx: f64, sy: f64, stepped: bool) -> bool {
        let Some((start, from)) = self.drag else { return false };
        let surface = self.surface_size(viewport);
        let centre = [surface[0] / 2.0, surface[1] / 2.0];
        self.set_rotation(viewport, kernel::drag_rotation(start, centre, from, [sx, sy], stepped));
        true
    }

    /// 🏁️ Releases the turn drag; `true` when one was in flight.
    pub fn pointer_up(&mut self) -> bool {
        self.drag.take().is_some()
    }

    fn announcement(&self, german: bool) -> String {
        let degrees = self.degrees.round();
        match (german, degrees == 0.0) {
            (false, true) => "View upright".to_owned(),
            (true, true) => "Ansicht aufrecht".to_owned(),
            (false, false) => format!("View rotated to {degrees} degrees"),
            (true, false) => format!("Ansicht auf {degrees} Grad gedreht"),
        }
    }

''' + sub(sub(sub(sub(sub(sub(between(source, '    /// ⌨️ R arms and leaves the view turn', '    /// 🎬️ The finished scene'),
    'pub(super) fn view_turn_key(&mut self, input: &PixelKeyInput<\'_>, locale: &str) -> Option<PixelKeyOutcome> {',
    'pub fn key(&mut self, viewport: &mut Viewport, input: &PixelKeyInput<\'_>, locale: &str) -> Option<(PixelKeyOutcome, Option<String>)> {'),
    '''            self.view_turn.armed = !self.view_turn.armed;
            self.view_turn.drag = None;
            if self.view_turn.armed {
                self.announce(if german {''', '''            self.armed = !self.armed;
            self.drag = None;
            let spoken = if self.armed {
                (if german {'''),
    '''0 sets upright, R finishes" });
            } else {
                self.announce_turn(german);
            }
            return Some(PixelKeyOutcome::Consumed);''' if False else '''            } else {
                self.announce_turn(german);
            }
            return Some(PixelKeyOutcome::Consumed);''', '''            } else {
                self.announcement(german)
            };
            return Some((PixelKeyOutcome::Consumed, Some(spoken)));'''),
    '''            return Some(PixelKeyOutcome::Consumed);
        }
        if matches!(input.key, "Escape" | "Enter") {
            self.view_turn.armed = false;
            self.announce_turn(german);
            return Some(PixelKeyOutcome::Consumed);
        }''', '''            return Some((PixelKeyOutcome::Consumed, None));
        }
        if matches!(input.key, "Escape" | "Enter") {
            self.armed = false;
            return Some((PixelKeyOutcome::Consumed, Some(self.announcement(german))));
        }'''),
    '''        let next = kernel::turn_key(self.view_turn.degrees, input.key, input.shift)?;
        self.set_view_rotation(next);
        self.announce_turn(german);
        Some(PixelKeyOutcome::Consumed)''', '''        let next = kernel::turn_key(self.degrees, input.key, input.shift)?;
        self.set_rotation(viewport, next);
        Some((PixelKeyOutcome::Consumed, Some(self.announcement(german))))'''),
    'if !self.view_turn.armed {', 'if !self.armed {') + sub(sub(sub(sub(sub(between(source, '    /// 🎬️ The finished scene'),
    'pub(super) fn turned_scene(&self, inner: Scene) -> Scene {\n        if self.view_turn.degrees == 0.0 {',
    'pub fn turned_scene(&self, camera: &Camera, viewport: &Viewport, rulers: bool, inner: Scene) -> Scene {\n        if self.degrees == 0.0 {'),
    '''        let surface = self.surface_size();
        let frame = [f64::from(self.viewport.width), f64::from(self.viewport.height)];
        let [cos, sin] = kernel::turn(self.view_turn.degrees);''', '''        let surface = self.surface_size(viewport);
        let frame = [f64::from(viewport.width), f64::from(viewport.height)];
        let [cos, sin] = kernel::turn(self.degrees);'''),
    'super::Vec2::new', 'Vec2::new'),
    '''        if self.turned_rulers_shown() {
            self.append_turned_rulers(&mut scene);''', '''        if rulers {
            self.append_turned_rulers(camera, viewport, &mut scene);'''),
    '''    fn append_turned_rulers(&self, scene: &mut Scene) {
        let surface = self.surface_size();''', '''    fn append_turned_rulers(&self, camera: &Camera, viewport: &Viewport, scene: &mut Scene) {
        let surface = self.surface_size(viewport);''').replace('ruler_step(self.camera.zoom)', 'ruler_step(camera.zoom)').replace('self.kernel_view()', 'self.kernel_view(camera)'))
s = read(f'{PAINT}/🧭️view-turn/🦀️.rs')
assert 'self.view_turn' not in s and 'self.camera' not in s and 'self.viewport' not in s and 'self.announce_turn' not in s and 'self.announce(' not in s, 'view turn leftovers'
manifest('🧭️view-turn', 'semio-framework-surface-paint-view-turn', 'Surface paint: the turned view, its pointer and keyboard handling and the rulers on the surface edges', [
    CANVAS, KEYS, RULERS, dependency('semio-framework-view-rotation', '../../../../../🧭️view-rotation/📦️packages/🦀️rust')])

write(f'{PAINT}/🖥️raster-host/🧭️view-turn/🦀️.rs', '''//! 🧭️ The turned view on the raster host: its public switches and how pointer, keys and scene reach the view turn crate.

use super::super::{PixelKeyInput, PixelKeyOutcome, RasterHost, Scene};

impl RasterHost {
    /// 🔄️ The clockwise turn of the view in degrees.
    pub fn view_rotation(&self) -> f64 {
        self.view_turn.degrees
    }

    /// 🕹️ Whether R armed the view turn, so the next drag turns the view instead of using the tool.
    pub fn view_turn_armed(&self) -> bool {
        self.view_turn.armed
    }

    /// 🧭️ Turns the view; the viewport becomes the frame that covers the turned surface.
    pub fn set_view_rotation(&mut self, degrees: f64) {
        self.view_turn.set_rotation(&mut self.viewport, degrees);
    }

    pub(crate) fn fit_frame(&mut self) {
        self.view_turn.fit_frame(&mut self.viewport);
    }

    /// 🖱️ A surface position in the frame the host computes in; unchanged while the view is upright.
    pub(crate) fn frame_point(&self, sx: f64, sy: f64) -> (f64, f64) {
        self.view_turn.frame_point(&self.viewport, sx, sy)
    }

    pub(crate) fn ruler_swapped(&self, top: bool) -> bool {
        self.view_turn.ruler_swapped(&self.camera, &self.viewport, top)
    }

    pub(crate) fn view_turn_down(&mut self, sx: f64, sy: f64) -> bool {
        self.view_turn.pointer_down(sx, sy)
    }

    pub(crate) fn view_turn_move(&mut self, sx: f64, sy: f64) -> bool {
        let stepped = self.transform.modifiers().shift;
        self.view_turn.pointer_move(&mut self.viewport, sx, sy, stepped)
    }

    pub(crate) fn view_turn_up(&mut self) -> bool {
        self.view_turn.pointer_up()
    }

    pub(crate) fn view_turn_key(&mut self, input: &PixelKeyInput<'_>, locale: &str) -> Option<PixelKeyOutcome> {
        let (outcome, spoken) = self.view_turn.key(&mut self.viewport, input, locale)?;
        if let Some(text) = spoken {
            self.announce(&text);
        }
        Some(outcome)
    }

    pub(crate) fn turned_scene(&self, inner: Scene) -> Scene {
        self.view_turn.turned_scene(&self.camera, &self.viewport, self.turned_rulers_shown(), inner)
    }
}
''')
# endregion

# region view aids
source = read(f'{PAINT}/🧭️view-aids/🦀️.rs')
head = between(source, "/// 📏️ The default grid distance", 'impl ViewAidState {')
head = sub(head, '#[derive(Default)]\npub(super) struct ViewAidState {', '#[derive(Default)]\npub struct ViewAidState {')
helpers = between(source, 'fn layer_boxes(', 'impl RasterHost {')
append = between(source, '    /// 🖍️ Draws grid, guides and rulers', '    fn append_rulers(')
rulers = between(source, '    fn append_rulers(')
append = sub(append, '''    pub(super) fn append_view_aids(&self, scene: &mut Scene) {
        let aids = &self.view_aids;
        let settings = aids.settings;
        let (width, height) = (f64::from(self.viewport.width), f64::from(self.viewport.height));
        let (low, high) = (self.screen_to_world(0.0, 0.0), self.screen_to_world(width, height));
        let screen = |x: f64, y: f64| self.world_to_screen_point(x, y);
        let zoom = self.camera.zoom.max(f64::EPSILON);''', '''    pub fn append(&self, camera: &Camera, viewport: &Viewport, upright: bool, scene: &mut Scene) {
        let aids = self;
        let settings = aids.settings;
        let (width, height) = (f64::from(viewport.width), f64::from(viewport.height));
        let (low, high) = (camera::screen_to_world(camera, viewport, Point::new(0.0, 0.0)), camera::screen_to_world(camera, viewport, Point::new(width, height)));
        let screen = |x: f64, y: f64| on_screen(camera, viewport, x, y);
        let zoom = camera.zoom.max(f64::EPSILON);''')
append = sub(append, '''        if settings.rulers && self.view_turn.degrees == 0.0 {
            self.append_rulers(scene, [low.x, low.y], [high.x, high.y]);''', '''        if settings.rulers && upright {
            append_rulers(camera, viewport, scene, [low.x, low.y], [high.x, high.y]);''')
rulers = rulers[:rulers.rindex('\n}')]
rulers = '\n'.join(line[4:] for line in rulers.split('\n'))
rulers = sub(rulers, 'fn append_rulers(&self, scene: &mut Scene, low: [f64; 2], high: [f64; 2]) {', 'fn append_rulers(camera: &Camera, viewport: &Viewport, scene: &mut Scene, low: [f64; 2], high: [f64; 2]) {')
rulers = sub(rulers, 'f64::from(self.viewport.width), f64::from(self.viewport.height)', 'f64::from(viewport.width), f64::from(viewport.height)')
rulers = sub(rulers, 'ruler_step(self.camera.zoom)', 'ruler_step(camera.zoom)')
rulers = sub(rulers, 'self.world_to_screen_point(position, 0.0).0', 'on_screen(camera, viewport, position, 0.0).0')
rulers = sub(rulers, 'self.world_to_screen_point(0.0, position).1', 'on_screen(camera, viewport, 0.0, position).1')
down = between(source, '        let ruler = (settings.rulers', '        self.view_aids.drag.is_some()\n    }')
down = sub(down, 'if self.ruler_swapped(sy < RULER_SIZE)', 'if swapped(sy < RULER_SIZE)')
down = sub(down, 'self.active_utility == "selectLayers"', 'utility == "selectLayers"')
down = down.replace('self.view_aids.', 'self.').replace('self.camera.zoom', 'zoom')
move = between(source, '        let mut snapper = self.snapper(&[]);', '        drag.follow(')
move = sub(move, 'let mut snapper = self.snapper(&[]);', 'let mut snapper = self.snapper(zoom, layer_tree, &[], ctrl);')
move = sub(move, '!self.transform.modifiers.ctrl', '!ctrl')
move = sub(move, 'layer_boxes(&self.document.layers,', 'layer_boxes(layer_tree,')
move = move.replace('self.view_aids.', 'self.').replace('self.camera.zoom', 'zoom')
crate = '''//! 🧭️ Rulers, grid, guides and snapping of surface paint: the switches, the document's canvas and guides, the guide drag
//! and the overlay they draw.

use canvas::camera::{self, Camera, Viewport};
use canvas::{Affine, BezPath, Color, FillRule, Point, Rect, Scene, Stroke};
use semio_framework_surface_paint_document::LayerNode;
use semio_framework_surface_paint_rulers::{grid_step, guide_at, line_positions, ruler_axis_at, ruler_minor_count, ruler_step, GuideDrag, GuideEdit, RULER_SIZE};
use semio_framework_surface_paint_snapping::{Guide, GuideAxis, SnapBox, SnapScene, Snapper};
use semio_framework_surface_paint_transform_gesture::surround;

''' + head + '''impl ViewAidState {
''' + between(source, '    /// 📄️ Mirrors `canvas`', '\n}\n\nfn layer_boxes(').replace('pub(super) fn sync_document', 'pub fn sync_document') + '''

    /// 🎛️ Takes the window's view switches; `true` when something changed.
    pub fn set_settings(&mut self, settings: RasterViewAids) -> bool {
        let changed = self.settings != settings;
        if changed {
            self.settings = settings;
            self.drag = None;
        }
        changed
    }

    pub fn settings(&self) -> RasterViewAids {
        self.settings
    }

    /// 🖼️ The document canvas, as the last synced document carries it.
    pub fn canvas(&self) -> Option<SnapBox> {
        self.canvas
    }

    /// 🔲️ Dims what lies outside the document canvas and draws its boundary, in screen pixels.
    pub fn append_canvas_frame(&self, camera: &Camera, viewport: &Viewport, scene: &mut Scene) {
        let Some(canvas) = self.canvas else { return };
        let (left, top) = on_screen(camera, viewport, canvas.x, canvas.y);
        let (right, bottom) = on_screen(camera, viewport, canvas.x + canvas.width, canvas.y + canvas.height);
        for [x0, y0, x1, y1] in surround([left, top, right, bottom], [f64::from(viewport.width), f64::from(viewport.height)]) {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &Rect::new(x0, y0, x1, y1));
        }
        scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(128, 128, 128, 255), None, &Rect::new(left, top, right, bottom));
    }

    /// 📐️ The document's guides.
    pub fn guides(&self) -> &[Guide] {
        &self.guides
    }

    /// 🧲️ The snapper for a gesture at `zoom`; `exclude` names the layers being dragged, and nothing snaps while `ctrl` is held.
    pub fn snapper(&self, zoom: f64, layer_tree: &[LayerNode], exclude: &[String], ctrl: bool) -> Snapper {
        if !self.settings.snapping || ctrl {
            return Snapper::off();
        }
        let mut layers = Vec::new();
        layer_boxes(layer_tree, Affine::IDENTITY, exclude, &mut layers);
        let guides: &[Guide] = if self.settings.guides { &self.guides } else { &[] };
        Snapper::new(&SnapScene { canvas: self.canvas, guides, layers: &layers, grid: self.settings.grid.then(|| f64::from(self.settings.grid_spacing)) }, zoom)
    }

    /// 🖱️ A primary press at surface `(sx, sy)` and document `world`: pulls a guide out of a ruler or takes hold of one.
    pub fn pointer_down(&mut self, [sx, sy]: [f64; 2], world: Point, zoom: f64, utility: &str, swapped: impl Fn(bool) -> bool) -> bool {
        let settings = self.settings;
''' + down + '''        self.drag.is_some()
    }

    /// 📌️ Whether a guide drag is in flight.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// 🏃️ Follows a guide drag to `world`; `true` while one is in flight.
    pub fn pointer_move(&mut self, world: Point, zoom: f64, layer_tree: &[LayerNode], ctrl: bool) -> bool {
        let Some(mut drag) = self.drag else { return false };
''' + move + '''        drag.follow([world.x, world.y], &snapper);
        self.drag = Some(drag);
        true
    }

    /// 🏁️ Ends the guide drag at surface `(sx, sy)`, queueing its [`GuideEdit`].
    pub fn release(&mut self, [sx, sy]: [f64; 2]) {
        let rulers = self.settings.rulers;
        self.edit = self.drag.take().and_then(|drag| drag.release([sx, sy], rulers));
    }

    pub fn pointer_cancel(&mut self) {
        self.drag = None;
    }

    /// 📤️ The queued guide change, once.
    pub fn take_edit(&mut self) -> Option<GuideEdit> {
        self.edit.take()
    }

''' + append.rstrip() + '''
}

fn on_screen(camera: &Camera, viewport: &Viewport, x: f64, y: f64) -> (f64, f64) {
    let point = camera::world_to_screen(camera, viewport, Point::new(x, y));
    (point.x, point.y)
}

''' + helpers + rulers.rstrip() + '\n'
assert not re.search(r'self\.(view_aids|camera|viewport|document|view_turn|transform|active_utility)', crate), 'view aids leftovers'
write(f'{PAINT}/🧭️view-aids/🦀️.rs', crate)
manifest('🧭️view-aids', 'semio-framework-surface-paint-view-aids', 'Surface paint: rulers, grid, guides and snapping of a view and the overlay they draw', [
    CANVAS, DOCUMENT, RULERS, SNAPPING, GESTURE, 'serde_json = "1.0.140"'])

write(f'{PAINT}/🖥️raster-host/🧭️view-aids/🦀️.rs', '''//! 🧭️ Rulers, grid, guides and snapping on the raster host: the public switches and how pointer and scene reach the view aids crate.

use super::super::{Guide, GuideEdit, Point, RasterHost, RasterViewAids, Scene, SnapBox, Snapper};

impl RasterHost {
    /// 🎛️ Takes the window's view switches; `true` when something changed.
    pub fn set_view_aids(&mut self, settings: RasterViewAids) -> bool {
        self.view_aids.set_settings(settings)
    }

    pub fn view_aids(&self) -> RasterViewAids {
        self.view_aids.settings()
    }

    pub(crate) fn document_canvas(&self) -> Option<SnapBox> {
        self.view_aids.canvas()
    }

    pub(crate) fn append_canvas_frame(&self, scene: &mut Scene) {
        self.view_aids.append_canvas_frame(&self.camera, &self.viewport, scene);
    }

    /// 📐️ The document's guides as the host shows them.
    pub fn guides(&self) -> &[Guide] {
        self.view_aids.guides()
    }

    /// 🧲️ The snapper of this view for a gesture: `let snapper = host.snapper(&moving_ids); |p| snapper.snap(p)`.
    /// Points are document coordinates; `exclude` names the layers being dragged, whose own edges must not catch them.
    /// While Ctrl or Cmd is held nothing snaps.
    pub fn snapper(&self, exclude: &[String]) -> Snapper {
        self.view_aids.snapper(self.camera.zoom, &self.document.layers, exclude, self.transform.modifiers().ctrl)
    }

    fn guide_world(&self, sx: f64, sy: f64) -> Point {
        let (fx, fy) = self.frame_point(sx, sy);
        self.screen_to_world(fx, fy)
    }

    /// 🖱️ A primary press: pulls a guide out of a ruler, or, with the layer tool, takes hold of one. `true` claims the press.
    pub fn guide_pointer_down(&mut self, sx: f64, sy: f64) -> bool {
        let world = self.guide_world(sx, sy);
        let swapped = [self.ruler_swapped(false), self.ruler_swapped(true)];
        self.view_aids.pointer_down([sx, sy], world, self.camera.zoom, &self.active_utility, |top| swapped[usize::from(top)])
    }

    /// 🏃️ Follows a guide drag; `true` while one is in flight.
    pub fn guide_pointer_move(&mut self, sx: f64, sy: f64) -> bool {
        if !self.view_aids.dragging() {
            return false;
        }
        let world = self.guide_world(sx, sy);
        let ctrl = self.transform.modifiers().ctrl;
        self.view_aids.pointer_move(world, self.camera.zoom, &self.document.layers, ctrl)
    }

    /// 🏁️ Releases a guide drag, queueing its [`GuideEdit`]; `true` when a drag was in flight.
    pub fn guide_pointer_up(&mut self, sx: f64, sy: f64) -> bool {
        if !self.guide_pointer_move(sx, sy) {
            return false;
        }
        self.view_aids.release([sx, sy]);
        true
    }

    pub fn guide_pointer_cancel(&mut self) {
        self.view_aids.pointer_cancel();
    }

    /// 📤️ The queued guide change, once.
    pub fn take_guide_edit(&mut self) -> Option<GuideEdit> {
        self.view_aids.take_edit()
    }

    pub(crate) fn turned_rulers_shown(&self) -> bool {
        self.view_aids.settings().rulers
    }

    pub(crate) fn append_view_aids(&self, scene: &mut Scene) {
        self.view_aids.append(&self.camera, &self.viewport, self.view_turn.degrees == 0.0, scene);
    }
}
''')
# endregion
