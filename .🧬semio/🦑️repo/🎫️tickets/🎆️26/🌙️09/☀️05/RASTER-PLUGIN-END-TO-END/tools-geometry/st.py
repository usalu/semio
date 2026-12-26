"""✂️ Splits the move, free transform and crop tools of surface paint into their own crate behind the `TransformHost` trait."""
import os

ROOT = '/private/tmp/l2s'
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


def between(s, start, end):
    a = s.index(start)
    return s[a:s.index(end, a)]


def method(source, start, end='\n    }\n'):
    a = source.index(start)
    b = source.index(end, a) + len(end)
    return '\n'.join(line[4:] for line in source[a:b].rstrip('\n').split('\n'))


def change(text, *pairs):
    for old, new, *count in pairs:
        text = sub(text, old, new, count[0] if count else 1)
    return text


file = f'{PAINT}/🕹️transform-tool/🦀️.rs'
source = read(file)
head = between(source, "const MOVE: &str", 'impl RasterHost {')
head = change(head,
    ('impl TransformTool {\n    pub(super) fn modifiers(&self) -> Modifiers {\n        self.modifiers\n    }\n}\n\n', ''),
    ('#[derive(Default)]\npub(super) struct TransformTool {', '/// 🕹️ The state of the three tools: the published pixel selection, the gesture in flight and the edit waiting to be taken.\n#[derive(Default)]\npub struct TransformTool {'),
    ('    pub(super) quick_mask: bool,', '    pub quick_mask: bool,'),
    ('fn pictures_of(host: &RasterHost,', 'fn pictures_of(host: &impl TransformHost,'),
    ('host.buffers.paint.get(&key)', 'host.image(&key)'))

f = {}
f['quick'] = change(method(source, '    /// 🌗️ Draws the overlay'),
    ('pub(super) fn draw_quick_mask(&mut self, scene: &mut Scene, camera: Affine) {', 'pub fn draw_quick_mask(host: &mut impl TransformHost, scene: &mut Scene, camera: Affine) {'),
    ('if !self.transform.quick_mask { return; }', 'if !host.tool().quick_mask { return; }'),
    ('let Some(id) = self.selected_ids.first() else { return };', 'let Some(id) = host.selected_ids().first().cloned() else { return };'),
    ('super::gesture::target(self, &self.document.layers, id, Affine::IDENTITY, true)', 'host.placement(&id, true)'),
    ('let key = (id.clone(), extent, self.transform.selection_json.clone());', 'let tool = host.tool_mut();\n    let key = (id, extent, tool.selection_json.clone());'),
    ('self.transform.quick_mask_shown', 'tool.quick_mask_shown', 3))

f['reset'] = change(method(source, '    pub(super) fn transform_reset'),
    ('pub(super) fn transform_reset(&mut self) {', '/// 🔄️ Drops the gesture in flight and puts every previewed layer back.\npub fn reset(host: &mut impl TransformHost) {\n    let tool = host.tool_mut();'),
    ('self.transform.session', 'tool.session'), ('self.transform.crop', 'tool.crop'), ('self.transform.focus', 'tool.focus'),
    ('self.transform_hide(Vec::new());', 'hide(host, Vec::new());'), ('self.transform_punch(None);', 'punch(host, None);'))

f['show'] = '''/// 👁️ Puts every previewed layer back before the picture is read.
pub fn show(host: &mut impl TransformHost) {
    hide(host, Vec::new());
    punch(host, None);
}'''

f['punch'] = change(method(source, '    /// 🕳️ Composites `wanted`'),
    ('fn transform_punch(&mut self, wanted: Option<&str>) {', 'fn punch(host: &mut impl TransformHost, wanted: Option<&str>) {'),
    ('self.transform.punched.as_ref().map(|(id, _)| (id.as_str(), stack_key(&self.document.stack, id)', 'host.tool().punched.as_ref().map(|(id, _)| (id.as_str(), stack_key(host.stack(), id)'),
    ('self.transform.punched.take()', 'host.tool_mut().punched.take()'),
    ('if stack_key(&self.document.stack, &id)', 'if stack_key(host.stack(), &id)'),
    ('set_stack_key(Arc::make_mut(&mut self.document.stack).as_mut_slice(), &id, original);', 'set_stack_key(host.stack_mut(), &id, original);'),
    ('self.buffers.paint.remove(REMAINDER);', 'host.remove_image(REMAINDER);'),
    ('stack_key(&self.document.stack, id)?.clone()', 'stack_key(host.stack(), id)?.clone()'),
    ('self.remainder(id, original.as_deref())', 'remainder(host, id, original.as_deref())'),
    ('self.buffers.paint.insert(REMAINDER.to_owned(), Arc::new(remainder));', 'host.insert_image(REMAINDER.to_owned(), Arc::new(remainder));'),
    ('set_stack_key(Arc::make_mut(&mut self.document.stack).as_mut_slice(), id, Some(REMAINDER.to_owned()));', 'set_stack_key(host.stack_mut(), id, Some(REMAINDER.to_owned()));'),
    ('self.transform.punched = Some', 'host.tool_mut().punched = Some'),
    ('self.invalidate_composite();', 'host.invalidate_composite();'))

f['remainder'] = change(method(source, '    fn remainder('),
    ('fn remainder(&self, id: &str,', 'fn remainder(host: &impl TransformHost, id: &str,'),
    ('self.transform.selection.as_ref()?', 'host.tool().selection.as_ref()?'),
    ('self.buffers.paint.get(', 'host.image('),
    ('semio_framework_pixels::RasterImage::clone(image)', 'semio_framework_pixels::RasterImage::clone(image.as_ref())'))

f['hide'] = '''fn hide(host: &mut impl TransformHost, ids: Vec<String>) {
    if host.tool().hidden.is_empty() && ids.is_empty() {
        return;
    }
    let previous = std::mem::take(&mut host.tool_mut().hidden);
    let stack = host.stack_mut();
    let mut changed = false;
    for id in previous.iter().filter(|id| !ids.contains(id)) {
        changed |= set_visible(stack, id, true);
    }
    for id in &ids {
        changed |= set_visible(stack, id, false);
    }
    host.tool_mut().hidden = ids;
    if changed {
        host.invalidate_composite();
    }
}'''

f['subjects'] = change(method(source, '    fn subjects(&self)'),
    ('fn subjects(&self) -> Vec<Subject> {', 'fn subjects(host: &impl TransformHost) -> Vec<Subject> {'),
    ('let tool = self.active_utility.as_str();', 'let tool = host.utility();'),
    ('self.selected_ids.first()', 'host.selected_ids().first()'),
    ('if self.paint_target == PaintTarget::Pixels { TransformTarget::Pixels } else { TransformTarget::Mask }', 'if host.mask_target() { TransformTarget::Mask } else { TransformTarget::Pixels }'),
    ('self.transform.selection.as_ref()', 'host.tool().selection.as_ref()'),
    ('gesture::target(self, &self.document.layers, first, Affine::IDENTITY, false)', 'host.placement(first, false)'),
    ('self.selected_ids.len()', 'host.selected_ids().len()'),
    ('    self.selected_ids\n        .iter()', '    host.selected_ids()\n        .iter()'),
    ('find(&self.document.layers, id,', 'find(host.layers(), id,'),
    ('pictures_of(self, node,', 'pictures_of(host, node,'))

f['session'] = change(method(source, '    fn transform_session'),
    ('fn transform_session(&mut self) -> bool {', 'fn open_session(host: &mut impl TransformHost) -> bool {'),
    ('let subjects = self.subjects();', 'let subjects = subjects(host);\n    let tool = host.tool_mut();'),
    ('self.transform.session.as_ref()', 'tool.session.as_ref()'),
    ('self.transform.session = None;', 'tool.session = None;'),
    ('self.transform.focus', 'tool.focus'),
    ('if self.transform.session.is_none()', 'if tool.session.is_none()'),
    ('self.transform.session = Some', 'tool.session = Some'),
    ('self.transform.session.is_some()', 'tool.session.is_some()'))

f['crop'] = change(method(source, '    fn transform_crop'),
    ('fn transform_crop(&mut self) -> Option<CropRect> {', 'fn open_crop(host: &mut impl TransformHost) -> Option<CropRect> {'),
    ('let canvas = self.document_canvas()?;', 'let canvas = host.document_canvas()?;'),
    ('if self.transform.crop.as_ref()', 'let tool = host.tool_mut();\n    if tool.crop.as_ref()'),
    ('self.transform.crop = Some', 'tool.crop = Some'),
    ('self.transform.crop.as_ref().map', 'tool.crop.as_ref().map'))

f['matrix'] = '''fn camera_matrix(host: &impl TransformHost) -> [f64; 6] {
    camera::camera_content_affine(host.camera(), host.viewport()).as_coeffs()
}

fn world_point(host: &impl TransformHost, sx: f64, sy: f64) -> [f64; 2] {
    let world = camera::screen_to_world(host.camera(), host.viewport(), Point::new(sx, sy));
    [world.x, world.y]
}'''

f['down'] = change(method(source, '    pub(super) fn transform_pointer_down'),
    ('pub(super) fn transform_pointer_down(&mut self, sx: f64, sy: f64) {', '/// 🖱️ Takes hold of a handle of the active tool at frame position `(sx, sy)`.\npub fn pointer_down(host: &mut impl TransformHost, sx: f64, sy: f64) {'),
    ('let world = self.screen_to_world(sx, sy);\n    let world = [world.x, world.y];', 'let world = world_point(host, sx, sy);'),
    ('let view = self.camera_matrix();', 'let view = camera_matrix(host);'),
    ('self.transform.tab_released = false;', 'host.tool_mut().tab_released = false;'),
    ('if self.active_utility == CROP {', 'if host.utility() == CROP {'),
    ('self.transform_crop()', 'open_crop(host)'),
    ('self.transform.crop.as_mut()', 'host.tool_mut().crop.as_mut()'),
    ('if self.transform.session.as_ref()', 'if host.tool().session.as_ref()'),
    ('self.transform.session = None;', 'host.tool_mut().session = None;'),
    ('!self.transform_session()', '!open_session(host)'),
    ('(self.active_utility == MOVE, self.transform.modifiers.ctrl)', '(host.utility() == MOVE, host.tool().modifiers.ctrl)'),
    ('let Some(session) = self.transform.session.as_mut()', 'let modifiers_ctrl = ctrl;\n    let Some(session) = host.tool_mut().session.as_mut()'),
    )
f['down'] = sub(f['down'], 'let modifiers_ctrl = ctrl;\n    ', '')

f['move'] = change(method(source, '    pub(super) fn transform_pointer_move'),
    ('pub(super) fn transform_pointer_move(&mut self, sx: f64, sy: f64) {', '/// 🏃️ Follows the drag in flight.\npub fn pointer_move(host: &mut impl TransformHost, sx: f64, sy: f64) {'),
    ('let cropping = matches!(self.transform.crop,', 'let cropping = matches!(host.tool().crop,'),
    ('!self.transform.session.as_ref()', '!host.tool().session.as_ref()'),
    ('let world = self.screen_to_world(sx, sy);\n    let world = [world.x, world.y];', 'let world = world_point(host, sx, sy);'),
    ('let modifiers = self.transform.modifiers;', 'let modifiers = host.tool().modifiers;'),
    ('self.transform.session.as_ref().map(|session| session.subjects', 'host.tool().session.as_ref().map(|session| session.subjects'),
    ('let snapper = self.snapper(&moving);', 'let snapper = host.snapper(&moving);\n    let tool_is_move = host.utility() == MOVE;\n    let tool = host.tool_mut();'),
    ('self.transform.crop.as_mut()', 'tool.crop.as_mut()'),
    ('    let tool_is_move = self.active_utility == MOVE;\n    let Some(session) = self.transform.session.as_mut()', '    let Some(session) = tool.session.as_mut()'))

f['up'] = change(method(source, '    pub(super) fn transform_pointer_up'),
    ('pub(super) fn transform_pointer_up(&mut self, sx: f64, sy: f64) {', '/// 🏁️ Releases the drag; a finished move queues its edit.\npub fn pointer_up(host: &mut impl TransformHost, sx: f64, sy: f64) {'),
    ('self.transform_pointer_move(sx, sy);', 'pointer_move(host, sx, sy);\n    let tool_is_move = host.utility() == MOVE;\n    let tool = host.tool_mut();'),
    ('self.transform.crop.as_mut()', 'tool.crop.as_mut()'),
    ('    let tool_is_move = self.active_utility == MOVE;\n    let Some(session) = self.transform.session.as_mut()', '    let Some(session) = tool.session.as_mut()'),
    ('self.transform.session = None;', 'tool.session = None;'),
    ('self.transform.edit = Some', 'tool.edit = Some'))

f['cancel'] = change(method(source, '    pub(super) fn transform_pointer_cancel'),
    ('pub(super) fn transform_pointer_cancel(&mut self) {', '/// ✋️ Puts the drag in flight back to where it started.\npub fn pointer_cancel(host: &mut impl TransformHost) {\n    let tool = host.tool_mut();'),
    ('self.transform.crop.as_mut()', 'tool.crop.as_mut()'),
    ('self.transform.session.as_mut()', 'tool.session.as_mut()'))

f['key'] = change(method(source, '    /// ⌨️ The design\'s keyboard table'),
    ('pub(super) fn transform_key(&mut self, input: &PixelKeyInput<\'_>, locale: &str) -> Option<PixelKeyOutcome> {', 'pub fn key(host: &mut impl TransformHost, input: &PixelKeyInput<\'_>, locale: &str) -> Option<PixelKeyOutcome> {'),
    ('let tool = self.active_utility.clone();', 'let tool = host.utility().to_owned();'),
    ('self.sync_keyboard();', 'host.sync_announcements();'),
    ('let rect = self.transform_crop()?;\n        let original = self.transform.crop.as_ref()?.0;', 'let rect = open_crop(host)?;\n        let original = host.tool().crop.as_ref()?.0;'),
    ('self.transform.crop = None;\n            self.keyboard.announcement = if german { "Zuschneiden abgebrochen" } else { "Crop cancelled" }.into();',
     'host.tool_mut().crop = None;\n            host.say(if german { "Zuschneiden abgebrochen" } else { "Crop cancelled" }.into());'),
    ('self.transform.edit = Some(TransformEdit::Crop', 'host.tool_mut().edit = Some(TransformEdit::Crop'),
    ('self.transform.crop.as_mut()?.1 = next;\n        self.keyboard.announcement = if german { format!("Zuschnitt {}, {}, Breite {}, Höhe {}", next.x, next.y, next.width, next.height) } else { format!("Crop {}, {}, width {}, height {}", next.x, next.y, next.width, next.height) };',
     'host.tool_mut().crop.as_mut()?.1 = next;\n        host.say(if german { format!("Zuschnitt {}, {}, Breite {}, Höhe {}", next.x, next.y, next.width, next.height) } else { format!("Crop {}, {}, width {}, height {}", next.x, next.y, next.width, next.height) });'),
    ('!self.transform_session()', '!open_session(host)'),
    ('let subject = &self.transform.session.as_ref()?.subjects[0];\n        self.transform.edit = Some(match subject.selection {',
     'let subject = &host.tool().session.as_ref()?.subjects[0];\n        let edit = match subject.selection {'),
    ('            None => TransformEdit::Nudge { dx, dy },\n        });\n        self.transform.session = None;\n        self.keyboard.announcement = if german { format!("Verschoben um {dx}, {dy}") } else { format!("Moved by {dx}, {dy}") };',
     '            None => TransformEdit::Nudge { dx, dy },\n        };\n        let state = host.tool_mut();\n        state.edit = Some(edit);\n        state.session = None;\n        host.say(if german { format!("Verschoben um {dx}, {dy}") } else { format!("Moved by {dx}, {dy}") });'),
    ('let focus = self.transform.focus;', 'let focus = host.tool().focus;'),
    ('''            if self.transform.tab_released {
                return None;
            }
            self.transform.focus = cycle_focus(focus, input.shift);
            self.keyboard.announcement = focus_name(locale, self.transform.focus).into();''', '''            let state = host.tool_mut();
            if state.tab_released {
                return None;
            }
            state.focus = cycle_focus(focus, input.shift);
            let spoken = focus_name(locale, state.focus).into();
            host.say(spoken);'''),
    ('''            let session = self.transform.session.as_ref()?;
            let idle = is_identity(&session.state) && session.drag.is_none() && focus == 0;
            self.transform.tab_released = true;''', '''            let state = host.tool_mut();
            let session = state.session.as_ref()?;
            let idle = is_identity(&session.state) && session.drag.is_none() && focus == 0;
            state.tab_released = true;'''),
    ('self.transform_reset();\n            self.keyboard.announcement = if german { "Transformation abgebrochen" } else { "Transform cancelled" }.into();',
     'reset(host);\n            host.say(if german { "Transformation abgebrochen" } else { "Transform cancelled" }.into());'),
    ('''        "Enter" => {
            let session = self.transform.session.as_mut()?;''', '''        "Enter" => {
            let state = host.tool_mut();
            let session = state.session.as_mut()?;'''),
    ('''            self.transform.edit = Some(match subject.selection {
                Some(target) => TransformEdit::Selection { layer_id: subject.layer_id.clone(), target, controls, filter: "bicubic" },''', '''            state.edit = Some(match subject.selection {
                Some(target) => TransformEdit::Selection { layer_id: subject.layer_id.clone(), target, controls, filter: "bicubic" },'''),
    ('self.keyboard.announcement = if german { "Transformation angewendet" } else { "Transform applied" }.into();', 'host.say(if german { "Transformation angewendet" } else { "Transform applied" }.into());'),
    ('''        key => {
            let session = self.transform.session.as_mut()?;''', '''        key => {
            let state = host.tool_mut();
            let session = state.session.as_mut()?;'''),
    ('''            self.transform.tab_released = false;
            self.keyboard.announcement = describe(locale, &session.subjects[0].frame, &next);''', '''            state.tab_released = false;
            let spoken = describe(locale, &session.subjects[0].frame, &next);
            host.say(spoken);'''))

f['lifted'] = change(method(source, '    fn lifted('),
    ('fn lifted(&self, subject: &Subject)', 'fn lifted(host: &impl TransformHost, subject: &Subject)'),
    ('self.transform.selection.as_ref()', 'host.tool().selection.as_ref()'),
    ('find(&self.document.layers,', 'find(host.layers(),'),
    ('self.buffers.paint.get(', 'host.image('))

f['picture'] = change(method(source, '    fn picture('),
    ('fn picture(&self, subject: &Subject, key: &str)', 'fn picture(host: &impl TransformHost, subject: &Subject, key: &str)'),
    ('return self.lifted(subject);', 'return lifted(host, subject);'),
    ('self.buffers.paint.get(key)?', 'host.image(key)?'))

f['preview'] = change(method(source, '    /// 🖼️ Draws the moved pictures'),
    ('pub(super) fn transform_preview(&mut self, scene: &mut Scene) {', 'pub fn preview(host: &mut impl TransformHost, scene: &mut Scene) {'),
    ('(self.active_utility == MOVE || self.active_utility == FREE) && self.transform_session();', '(host.utility() == MOVE || host.utility() == FREE) && open_session(host);'),
    ('self.transform.session.take()', 'host.tool_mut().session.take()'),
    ('self.transform_hide(Vec::new());\n        self.transform_punch(None);', 'hide(host, Vec::new());\n        punch(host, None);'),
    ('let view = self.camera_matrix();', 'let view = camera_matrix(host);'),
    ('self.transform_hide(if moved', 'hide(host, if moved'),
    ('self.transform_punch(session', 'punch(host, session'),
    ('self.picture(subject, key)', 'picture(host, subject, key)'),
    ('self.transform.session = Some(session);', 'host.tool_mut().session = Some(session);'))

f['overlay'] = change(method(source, "    /// 🖼️ Draws the tool's outlines"),
    ('pub(super) fn transform_overlay(&mut self, scene: &mut Scene) {', 'pub fn overlay(host: &mut impl TransformHost, scene: &mut Scene) {'),
    ('let view = self.camera_matrix();\n    if self.active_utility == CROP {', 'let view = camera_matrix(host);\n    if host.utility() == CROP {'),
    ('self.transform_crop()', 'open_crop(host)'),
    ('self.crop_overlay(scene, view, rect);', 'crop_overlay(host.viewport(), scene, view, rect);'),
    ('let tool_is_free = self.active_utility == FREE;\n    let Some(session) = self.transform.session.as_ref()', 'let tool_is_free = host.utility() == FREE;\n    let tool = host.tool();\n    let Some(session) = tool.session.as_ref()'),
    ('self.transform.focus', 'tool.focus', 2))

f['crop_overlay'] = change(method(source, '    fn crop_overlay('),
    ('fn crop_overlay(&self, scene: &mut Scene,', 'fn crop_overlay(viewport: &Viewport, scene: &mut Scene,'),
    ('(f64::from(self.viewport.width), f64::from(self.viewport.height))', '(f64::from(viewport.width), f64::from(viewport.height))'))

order = ['quick', 'show', 'reset', 'punch', 'remainder', 'hide', 'subjects', 'session', 'crop', 'matrix', 'down', 'move', 'up', 'cancel', 'key', 'lifted', 'picture', 'preview', 'overlay', 'crop_overlay']
crate = '''//! 🕹️ The move (`transformMove`), free transform (`transformFree`) and crop (`transformCrop`) tools of surface paint: what
//! they act on, the ephemeral preview, pointer and keyboard handling and the one edit a commit publishes. The host they work
//! on is a [`TransformHost`].

use canvas::camera::{self, Camera, Viewport};
use canvas::{raster, Affine, BezPath, Circle, Color, FillRule, Point, Rect, Scene, Stroke};
use semio_framework_pixels::compositing::layers::{RasterStackContent, RasterStackLayer};
use semio_framework_pixels_resample::TransformControls;
use semio_framework_surface_paint_compositing::layer_pixel_buffer_key;
use semio_framework_surface_paint_document::LayerNode;
use semio_framework_surface_paint_pixel_keys::{PixelKeyInput, PixelKeyOutcome};
use semio_framework_surface_paint_snapping::{SnapBox, Snapper};
use semio_framework_surface_paint_transform_gesture::*;
use std::sync::Arc;

/// 🔌️ What the transform tools read and change of the raster host they work on.
pub trait TransformHost {
    fn tool(&self) -> &TransformTool;
    fn tool_mut(&mut self) -> &mut TransformTool;
    fn utility(&self) -> &str;
    fn selected_ids(&self) -> &[String];
    fn mask_target(&self) -> bool;
    fn layers(&self) -> &[LayerNode];
    fn stack(&self) -> &[RasterStackLayer];
    fn stack_mut(&mut self) -> &mut [RasterStackLayer];
    fn image(&self, key: &str) -> Option<&Arc<semio_framework_pixels::RasterImage>>;
    fn insert_image(&mut self, key: String, image: Arc<semio_framework_pixels::RasterImage>);
    fn remove_image(&mut self, key: &str);
    fn placement(&self, id: &str, selecting: bool) -> Option<(Affine, (u32, u32))>;
    fn camera(&self) -> &Camera;
    fn viewport(&self) -> &Viewport;
    fn invalidate_composite(&mut self);
    fn document_canvas(&self) -> Option<SnapBox>;
    fn snapper(&self, exclude: &[String]) -> Snapper;
    fn sync_announcements(&mut self);
    fn say(&mut self, text: String);
}

''' + head + '''impl TransformTool {
    /// ⌨️ The modifier keys held during the current pointer gesture.
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub fn set_modifiers(&mut self, shift: bool, ctrl: bool, alt: bool) {
        self.modifiers = Modifiers { shift, ctrl, alt };
    }

    /// ✂️ Takes the published pixel selection; `true` when it changed.
    pub fn set_selection(&mut self, json: Option<&str>) -> bool {
        if self.selection_json.as_deref() == json {
            return false;
        }
        self.selection_json = json.map(str::to_owned);
        self.selection = json.and_then(parse_selection);
        true
    }

    /// ✂️ Whether `primary`, the primary selected layer, holds the pixel selection the move tool would drag.
    pub fn selects_pixels(&self, primary: Option<&String>) -> bool {
        self.selection.as_ref().is_some_and(|selection| primary == Some(&selection.layer_id))
    }

''' + '\n'.join('    ' + line if line else '' for line in change(method(source, '    /// 🎯️ The coverage a stroke'),
    ('pub(super) fn selection_coverage', 'pub fn selection_coverage'),
    ('self.transform.selection.as_ref()', 'self.selection.as_ref()')).split('\n')) + '''

    pub fn edit(&self) -> Option<&TransformEdit> {
        self.edit.as_ref()
    }

    pub fn take_edit(&mut self) -> Option<TransformEdit> {
        self.edit.take()
    }

    /// 🎛️ The controls the active tool `utility` offers now.
    pub fn chip_state(&self, utility: &str) -> TransformChipState {
        match utility {
            FREE => self.session.as_ref().map_or_else(TransformChipState::default, |session| TransformChipState { flip: true, confirm: !session.committed && !is_identity(&session.state), tab_passes: self.tab_released }),
            CROP => TransformChipState { flip: false, confirm: self.crop.is_some(), tab_passes: true },
            _ => TransformChipState::default(),
        }
    }
}

''' + '\n\n'.join(f[name] for name in order) + '\n'
for leftover in ['self.transform', 'self.document', 'self.buffers', 'self.keyboard', 'self.active_utility', 'self.selected_ids', 'RasterHost', ' gesture::', 'super::', 'pub(super)']:
    assert leftover not in crate, leftover
write(file, crate)

write(f'{PAINT}/🕹️transform-tool/📦️packages/🦀️rust/Cargo.toml', '''[package]
workspace = "../../../../../.."
name = "semio-framework-surface-paint-transform"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Surface paint: the move, free transform and crop tools over a transform host"

[package.metadata.semio]
role = "framework"
id = "surface-paint-transform"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
canvas = { path = "../../../../../🖼️canvas/📦️packages/🦀️rust", package = "semio-framework-canvas" }
semio-framework-pixels = { path = "../../../../../🔲️pixels/📦️packages/🦀️rust" }
semio-framework-pixels-quick-mask = { path = "../../../../../🔲️pixels/🎭️quick-mask/📦️packages/🦀️rust" }
semio-framework-pixels-resample = { path = "../../../../../🔲️pixels/🔁️resample/📦️packages/🦀️rust" }
semio-framework-surface-paint-compositing = { path = "../../../🧩️compositing/📦️packages/🦀️rust" }
semio-framework-surface-paint-document = { path = "../../../📄️document-json/📦️packages/🦀️rust" }
semio-framework-surface-paint-pixel-keys = { path = "../../../🎹️pixel-keys/📦️packages/🦀️rust" }
semio-framework-surface-paint-snapping = { path = "../../../🧲️snapping/📦️packages/🦀️rust" }
semio-framework-surface-paint-transform-gesture = { path = "../../../🔄️transform-gesture/📦️packages/🦀️rust" }
serde = { version = "1.0.219", features = ["derive"] }
serde_json = "1.0.140"
''')

write(f'{PAINT}/🖥️raster-host/🕹️transform-tool/🦀️.rs', '''//! 🕹️ The move, free transform and crop tools on the raster host: what the transform crate reads of the host, and the
//! public switches and pointer, key and scene routes.

use super::super::{gesture, Affine, Arc, Camera, LayerNode, PaintTarget, PixelKeyInput, PixelKeyOutcome, RasterHost, Scene, SnapBox, Snapper, TransformChipState, TransformEdit, Viewport};
use semio_framework_pixels::compositing::layers::RasterStackLayer;
use semio_framework_surface_paint_transform as tools;

impl tools::TransformHost for RasterHost {
    fn tool(&self) -> &tools::TransformTool {
        &self.transform
    }

    fn tool_mut(&mut self) -> &mut tools::TransformTool {
        &mut self.transform
    }

    fn utility(&self) -> &str {
        &self.active_utility
    }

    fn selected_ids(&self) -> &[String] {
        &self.selected_ids
    }

    fn mask_target(&self) -> bool {
        self.paint_target != PaintTarget::Pixels
    }

    fn layers(&self) -> &[LayerNode] {
        &self.document.layers
    }

    fn stack(&self) -> &[RasterStackLayer] {
        &self.document.stack
    }

    fn stack_mut(&mut self) -> &mut [RasterStackLayer] {
        Arc::make_mut(&mut self.document.stack).as_mut_slice()
    }

    fn image(&self, key: &str) -> Option<&Arc<semio_framework_pixels::RasterImage>> {
        self.buffers.paint.get(key)
    }

    fn insert_image(&mut self, key: String, image: Arc<semio_framework_pixels::RasterImage>) {
        self.buffers.paint.insert(key, image);
    }

    fn remove_image(&mut self, key: &str) {
        self.buffers.paint.remove(key);
    }

    fn placement(&self, id: &str, selecting: bool) -> Option<(Affine, (u32, u32))> {
        gesture::target(self, &self.document.layers, id, Affine::IDENTITY, selecting)
    }

    fn camera(&self) -> &Camera {
        &self.camera
    }

    fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    fn invalidate_composite(&mut self) {
        self.invalidate_composite();
    }

    fn document_canvas(&self) -> Option<SnapBox> {
        self.document_canvas()
    }

    fn snapper(&self, exclude: &[String]) -> Snapper {
        self.snapper(exclude)
    }

    fn sync_announcements(&mut self) {
        self.sync_keyboard();
    }

    fn say(&mut self, text: String) {
        self.keyboard.announcement = text;
    }
}

impl RasterHost {
    /// 🎭️ While the quick mask is on, strokes paint the selection and it shows as a red overlay; `true` when it changed.
    pub fn set_quick_mask(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.transform.quick_mask, on) != on
    }

    pub(crate) fn draw_quick_mask(&mut self, scene: &mut Scene, camera: Affine) {
        tools::draw_quick_mask(self, scene, camera);
    }

    pub(crate) fn selection_coverage(&self, id: &str, target: &str, width: u32, height: u32) -> Option<Vec<u8>> {
        self.transform.selection_coverage(id, target, width, height)
    }

    /// ✂️ The published pixel selection the transform tools move; `true` when it changed.
    pub fn set_pixel_selection(&mut self, json: Option<&str>) -> bool {
        let changed = self.transform.set_selection(json);
        if changed {
            self.transform_reset();
        }
        changed
    }

    /// ⌨️ The modifier keys held during the current pointer gesture.
    pub fn set_pointer_modifiers(&mut self, shift: bool, ctrl: bool, alt: bool) {
        self.transform.set_modifiers(shift, ctrl, alt);
    }

    /// ⌥️ Whether Alt is held in the pointer gesture in flight.
    pub(crate) fn pointer_alt(&self) -> bool {
        self.transform.modifiers().alt
    }

    pub(crate) fn pointer_shift(&self) -> bool {
        self.transform.modifiers().shift
    }

    pub(crate) fn transform_selects_pixels(&self) -> bool {
        self.transform.selects_pixels(self.selected_ids.first())
    }

    pub(crate) fn transform_show(&mut self) {
        tools::show(self);
    }

    pub fn transform_edit(&self) -> Option<&TransformEdit> {
        self.transform.edit()
    }

    pub fn take_transform_edit(&mut self) -> Option<TransformEdit> {
        self.transform.take_edit()
    }

    pub fn transform_chip_state(&self) -> TransformChipState {
        self.transform.chip_state(&self.active_utility)
    }

    /// 📣️ Puts `text` into the surface's polite live region.
    pub fn announce(&mut self, text: &str) {
        self.sync_keyboard();
        self.keyboard.announcement = text.into();
    }

    pub(crate) fn transform_reset(&mut self) {
        tools::reset(self);
    }

    pub(crate) fn transform_pointer_down(&mut self, sx: f64, sy: f64) {
        tools::pointer_down(self, sx, sy);
    }

    pub(crate) fn transform_pointer_move(&mut self, sx: f64, sy: f64) {
        tools::pointer_move(self, sx, sy);
    }

    pub(crate) fn transform_pointer_up(&mut self, sx: f64, sy: f64) {
        tools::pointer_up(self, sx, sy);
    }

    pub(crate) fn transform_pointer_cancel(&mut self) {
        tools::pointer_cancel(self);
    }

    pub(crate) fn transform_key(&mut self, input: &PixelKeyInput<'_>, locale: &str) -> Option<PixelKeyOutcome> {
        tools::key(self, input, locale)
    }

    pub(crate) fn transform_preview(&mut self, scene: &mut Scene) {
        tools::preview(self, scene);
    }

    pub(crate) fn transform_overlay(&mut self, scene: &mut Scene) {
        tools::overlay(self, scene);
    }
}
''')

# region paint root and manifest
root = f'{PAINT}/🦀️.rs'
s = read(root)
s = change(s,
    ('#[path = "🕹️transform-tool/🦀️.rs"]\nmod transform_tool;\n', 'use semio_framework_surface_paint_transform::TransformTool;\n'),
    ('pub use transform_tool::{TransformChipState, TransformEdit, TransformTarget};', 'pub use semio_framework_surface_paint_transform::{TransformChipState, TransformEdit, TransformTarget};'),
    ('#[path = "🧭️view-turn/🦀️.rs"]\nmod view_turn;', 'use semio_framework_surface_paint_view_turn::ViewTurn;'),
    ('#[path = "🎯️picking/🦀️.rs"]\nmod picking;\n#[cfg(test)]\nuse picking::*;', '#[cfg(test)]\nuse semio_framework_surface_paint_picking::{CameraJsonIn, PickTargetJson};'),
    ('#[path = "🧭️view-aids/🦀️.rs"]\nmod view_aids;\npub use view_aids::{RasterViewAids, RASTER_GRID_SPACING};\nuse view_aids::ViewAidState;',
     'pub use semio_framework_surface_paint_view_aids::{RasterViewAids, RASTER_GRID_SPACING};\nuse semio_framework_surface_paint_view_aids::ViewAidState;'),
    ('#[path = "🖥️raster-host/🦀️.rs"]\nmod raster_host;\npub use raster_host::*;\n', '''#[path = "🖥️raster-host/🦀️.rs"]
mod raster_host;
pub use raster_host::*;

#[path = "🖥️raster-host/🎯️picking/🦀️.rs"]
mod host_picking;
#[path = "🖥️raster-host/🕹️transform-tool/🦀️.rs"]
mod host_transform;
#[path = "🖥️raster-host/🧭️view-aids/🦀️.rs"]
mod host_view_aids;
#[path = "🖥️raster-host/🧭️view-turn/🦀️.rs"]
mod host_view_turn;
'''))
write(root, s)
host = f'{PAINT}/🖥️raster-host/🦀️.rs'
write(host, change(read(host), ('pub(super) transform: transform_tool::TransformTool,', 'pub(super) transform: TransformTool,'), ('pub(super) view_turn: view_turn::ViewTurn,', 'pub(super) view_turn: ViewTurn,')))

own = f'{PAINT}/📦️packages/🦀️rust/Cargo.toml'
new = {'semio-framework-surface-paint-picking': '🎯️picking', 'semio-framework-surface-paint-transform': '🕹️transform-tool', 'semio-framework-surface-paint-view-aids': '🧭️view-aids', 'semio-framework-surface-paint-view-turn': '🧭️view-turn'}
anchor = 'semio-framework-view-rotation = { path'
s = read(own)
assert s.count(anchor) == 1
write(own, s.replace(anchor, ''.join(f'{name} = {{ path = "../../{folder}/📦️packages/🦀️rust" }}\n' for name, folder in new.items()) + anchor))

workspace = '🧰️framework/Cargo.toml'
anchor = '    "🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust",\n'
s = read(workspace)
assert s.count(anchor) == 1
write(workspace, s.replace(anchor, anchor + ''.join(f'    "🔨️modules/🗺️surface/🎨️paint/{folder}/📦️packages/🦀️rust",\n' for folder in new.values())))
# endregion
