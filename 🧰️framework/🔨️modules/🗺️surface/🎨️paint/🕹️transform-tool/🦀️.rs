//! 🕹️ The host side of the move (`transformMove`), free transform (`transformFree`) and crop (`transformCrop`) tools: what
//! they act on, the ephemeral preview, pointer and keyboard handling and the one edit a commit publishes.

use super::*;
use super::transform_gesture::*;
use semio_framework_pixels_resample::TransformControls;

const MOVE: &str = "transformMove";
const FREE: &str = "transformFree";
const CROP: &str = "transformCrop";
/// 🕳️ The image key of a previewed layer's pixels without the lifted selection.
const REMAINDER: &str = "transform:remainder";

fn chrome(focused: bool) -> Color {
    if focused { Color::from_rgba8(255, 204, 0, 255) } else { Color::from_rgba8(80, 160, 255, 255) }
}

/// 🎯️ Which pixels of the selected layer a selection transform rewrites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformTarget {
    Pixels,
    Mask,
}

impl TransformTarget {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pixels => "pixels",
            Self::Mask => "mask",
        }
    }
}

/// 📤️ One committed gesture, dispatched as [`TransformEdit::action`] and one history step.
#[derive(Clone, Debug, PartialEq)]
pub enum TransformEdit {
    Layer { layer_id: String, controls: TransformControls },
    Selection { layer_id: String, target: TransformTarget, controls: TransformControls, filter: &'static str },
    Nudge { layer_id: String, dx: f64, dy: f64 },
    Crop { x: f64, y: f64, width: f64, height: f64 },
}

impl TransformEdit {
    pub fn action(&self) -> &'static str {
        match self {
            Self::Layer { .. } => "transformLayer",
            Self::Selection { .. } => "transformSelection",
            Self::Nudge { .. } => "nudgeLayer",
            Self::Crop { .. } => "cropCanvas",
        }
    }
}

struct PixelSelection {
    layer_id: String,
    target: String,
    width: u32,
    height: u32,
    spans: Vec<(usize, usize, u8)>,
    bounds: [u32; 4],
}

#[derive(serde::Deserialize)]
struct SelectionJson {
    #[serde(rename = "layerId")]
    layer_id: String,
    target: String,
    width: u32,
    height: u32,
    spans: Vec<SpanJson>,
}

#[derive(serde::Deserialize)]
struct SpanJson {
    start: usize,
    length: usize,
    coverage: u8,
}

fn parse_selection(json: &str) -> Option<PixelSelection> {
    let value: SelectionJson = serde_json::from_str(json).ok()?;
    let (width, height) = (value.width as usize, value.height as usize);
    let count = width.checked_mul(height)?;
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    let spans: Vec<(usize, usize, u8)> = value.spans.iter().filter(|span| span.coverage > 0 && span.length > 0 && span.start.checked_add(span.length).is_some_and(|end| end <= count)).map(|span| (span.start, span.length, span.coverage)).collect();
    for (start, length, _) in &spans {
        let (first, last) = (start / width, (start + length - 1) / width);
        let (from, to) = if first == last { (start % width, (start + length - 1) % width + 1) } else { (0, width) };
        (left, top, right, bottom) = (left.min(from), top.min(first), right.max(to), bottom.max(last + 1));
    }
    (right > left && bottom > top).then(|| PixelSelection { layer_id: value.layer_id, target: value.target, width: value.width, height: value.height, spans, bounds: [left as u32, top as u32, (right - left) as u32, (bottom - top) as u32] })
}

#[derive(Clone, PartialEq)]
struct Subject {
    layer_id: String,
    selection: Option<TransformTarget>,
    frame: Frame,
    world: [f64; 6],
    images: Vec<(String, [f64; 6])>,
}

struct Session {
    subjects: Vec<Subject>,
    state: FreeState,
    drag: Option<(Handle, Point2, FreeState)>,
    committed: bool,
    pictures: Vec<(String, Arc<canvas::RasterImage>)>,
}

/// 🎛️ Which controls free transform and crop offer now, and whether Tab passes the tool on to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransformChipState {
    pub flip: bool,
    pub confirm: bool,
    pub tab_passes: bool,
}

#[derive(Default)]
pub(super) struct TransformTool {
    selection: Option<PixelSelection>,
    selection_json: Option<String>,
    session: Option<Session>,
    crop: Option<(CropRect, CropRect, Option<(CropHandle, Point2, CropRect)>)>,
    pub(crate) modifiers: Modifiers,
    focus: usize,
    tab_released: bool,
    hidden: Vec<String>,
    punched: Option<(String, Option<String>)>,
    edit: Option<TransformEdit>,
}

fn find<'a>(layers: &'a [LayerNode], id: &str, parent: Affine) -> Option<(Affine, &'a LayerNode)> {
    for layer in layers {
        match layer {
            LayerNode::Pixel { id: own, visible: true, locked: false, .. } if own == id => return Some((parent, layer)),
            LayerNode::Group { id: own, visible: true, locked: false, .. } if own == id => return Some((parent, layer)),
            LayerNode::Group { visible: true, locked: false, transform, children, .. } => {
                if let Some(found) = find(children, id, parent * *transform) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn pictures_of(host: &RasterHost, node: &LayerNode, into: Affine, images: &mut Vec<(String, [f64; 6])>, bounds: &mut [f64; 4]) {
    match node {
        LayerNode::Pixel { id, visible: true, width, height, image_key, .. } => {
            let key = image_key.clone().unwrap_or_else(|| layer_pixel_buffer_key(id));
            let (w, h) = (f64::from(*width), f64::from(*height));
            let extent = host.buffers.paint.get(&key).map_or((*width, *height), |image| (image.width, image.height));
            let placement = into * Affine::new([w / f64::from(extent.0.max(1)), 0.0, 0.0, h / f64::from(extent.1.max(1)), -w / 2.0, -h / 2.0]);
            for (x, y) in [(0.0, 0.0), (f64::from(extent.0), 0.0), (f64::from(extent.0), f64::from(extent.1)), (0.0, f64::from(extent.1))] {
                let point = placement * Point::new(x, y);
                *bounds = [bounds[0].min(point.x), bounds[1].min(point.y), bounds[2].max(point.x), bounds[3].max(point.y)];
            }
            images.push((key, placement.as_coeffs()));
        }
        LayerNode::Group { visible: true, children, .. } => {
            for child in children {
                let transform = match child {
                    LayerNode::Pixel { transform, .. } | LayerNode::Group { transform, .. } => *transform,
                    LayerNode::Adjustment => continue,
                };
                pictures_of(host, child, into * transform, images, bounds);
            }
        }
        _ => {}
    }
}

fn set_visible(layers: &mut [RasterStackLayer], id: &str, visible: bool) -> bool {
    for layer in layers {
        if layer.id == id {
            let changed = layer.visible != visible;
            layer.visible = visible;
            return changed;
        }
        if let RasterStackContent::Group(children) = &mut layer.content {
            if set_visible(children, id, visible) {
                return true;
            }
        }
    }
    false
}

fn stack_key<'a>(layers: &'a [RasterStackLayer], id: &str) -> Option<&'a Option<String>> {
    layers.iter().find_map(|layer| match &layer.content {
        RasterStackContent::Pixel { image_key, .. } if layer.id == id => Some(image_key),
        RasterStackContent::Group(children) => stack_key(children, id),
        _ => None,
    })
}

fn set_stack_key(layers: &mut [RasterStackLayer], id: &str, key: Option<String>) {
    for layer in layers {
        match &mut layer.content {
            RasterStackContent::Pixel { image_key, .. } if layer.id == id => *image_key = key.clone(),
            RasterStackContent::Group(children) => set_stack_key(children, id, key.clone()),
            _ => {}
        }
    }
}

fn inverted(matrix: [f64; 6], point: Point2) -> Option<Point2> {
    semio_framework_pixels_resample::invert(matrix).ok().map(|inverse| apply(inverse, point))
}

/// 🧲️ The view's snapper, which works in document coordinates, as the gesture math's hook in the `world` matrix's space.
fn snap_in(world: [f64; 6], snapper: Snapper) -> impl Fn(Point2) -> Point2 {
    move |point| inverted(world, snapper.snap(apply(world, point))).unwrap_or(point)
}

impl RasterHost {
    /// ✂️ The published pixel selection the transform tools move; `true` when it changed.
    /// 🎯️ The coverage a stroke on `target` of layer `id`, `width` by `height` pixels, is clipped to; `None` without a
    /// pixel selection on exactly that image.
    pub(super) fn selection_coverage(&self, id: &str, target: &str, width: u32, height: u32) -> Option<Vec<u8>> {
        let selection = self.transform.selection.as_ref().filter(|selection| selection.layer_id == id && selection.target == target && selection.width == width && selection.height == height)?;
        let mut coverage = vec![0; width as usize * height as usize];
        for &(start, length, value) in &selection.spans {
            coverage[start..start + length].fill(value);
        }
        Some(coverage)
    }

    pub fn set_pixel_selection(&mut self, json: Option<&str>) -> bool {
        if self.transform.selection_json.as_deref() == json {
            return false;
        }
        self.transform.selection_json = json.map(str::to_owned);
        self.transform.selection = json.and_then(parse_selection);
        self.transform_reset();
        true
    }

    /// ⌨️ The modifier keys held during the current pointer gesture.
    pub fn set_pointer_modifiers(&mut self, shift: bool, ctrl: bool, alt: bool) {
        self.transform.modifiers = Modifiers { shift, ctrl, alt };
    }

    /// ⌥️ Whether Alt is held in the pointer gesture in flight.
    pub(super) fn pointer_alt(&self) -> bool {
        self.transform.modifiers.alt
    }

    /// ⇧️ Whether Shift is held in the pointer gesture in flight.
    pub(super) fn pointer_shift(&self) -> bool {
        self.transform.modifiers.shift
    }

    /// 🎯️ Whether a pixel selection belongs to the primary selected layer.
    pub(super) fn transform_selects_pixels(&self) -> bool {
        self.transform.selection.as_ref().is_some_and(|selection| self.selected_ids.first() == Some(&selection.layer_id))
    }

    /// 👁️ Puts every layer a transform preview hid or punched back.
    pub(super) fn transform_show(&mut self) {
        self.transform_hide(Vec::new());
        self.transform_punch(None);
    }

    pub fn transform_edit(&self) -> Option<&TransformEdit> {
        self.transform.edit.as_ref()
    }

    pub fn take_transform_edit(&mut self) -> Option<TransformEdit> {
        self.transform.edit.take()
    }

    pub fn transform_chip_state(&self) -> TransformChipState {
        match self.active_utility.as_str() {
            FREE => self.transform.session.as_ref().map_or_else(TransformChipState::default, |session| TransformChipState { flip: true, confirm: !session.committed && !is_identity(&session.state), tab_passes: self.transform.tab_released }),
            CROP => TransformChipState { flip: false, confirm: self.transform.crop.is_some(), tab_passes: true },
            _ => TransformChipState::default(),
        }
    }

    /// 📣️ Puts `text` into the surface's polite live region.
    pub fn announce(&mut self, text: &str) {
        self.sync_keyboard();
        self.keyboard.announcement = text.into();
    }

    pub(super) fn transform_reset(&mut self) {
        self.transform.session = None;
        self.transform.crop = None;
        self.transform.focus = 0;
        self.transform_hide(Vec::new());
        self.transform_punch(None);
    }

    /// 🕳️ Composites `wanted` without its selected pixels while their preview moves, and restores any other layer.
    fn transform_punch(&mut self, wanted: Option<&str>) {
        let held = self.transform.punched.as_ref().map(|(id, _)| (id.as_str(), stack_key(&self.document.stack, id).is_some_and(|key| key.as_deref() == Some(REMAINDER))));
        if held.map(|(id, applied)| (Some(id), applied)) == wanted.map(|id| (Some(id), true)) {
            return;
        }
        let mut changed = false;
        if let Some((id, original)) = self.transform.punched.take() {
            if stack_key(&self.document.stack, &id).is_some_and(|key| key.as_deref() == Some(REMAINDER)) {
                set_stack_key(Arc::make_mut(&mut self.document.stack).as_mut_slice(), &id, original);
            }
            self.buffers.paint.remove(REMAINDER);
            changed = true;
        }
        if let Some((id, original)) = wanted.and_then(|id| Some((id, stack_key(&self.document.stack, id)?.clone()))) {
            if let Some(remainder) = self.remainder(id, original.as_deref()) {
                self.buffers.paint.insert(REMAINDER.to_owned(), Arc::new(remainder));
                set_stack_key(Arc::make_mut(&mut self.document.stack).as_mut_slice(), id, Some(REMAINDER.to_owned()));
                self.transform.punched = Some((id.to_owned(), original));
                changed = true;
            }
        }
        if changed {
            self.invalidate_composite();
        }
    }

    fn remainder(&self, id: &str, image_key: Option<&str>) -> Option<semio_framework_pixels::RasterImage> {
        let selection = self.transform.selection.as_ref()?;
        let fallback = layer_pixel_buffer_key(id);
        let image = self.buffers.paint.get(image_key.unwrap_or(&fallback))?;
        if (image.width, image.height) != (selection.width, selection.height) {
            return None;
        }
        let mut remainder = semio_framework_pixels::RasterImage::clone(image);
        for (start, length, coverage) in &selection.spans {
            for alpha in remainder.pixels.iter_mut().skip(start * 4 + 3).step_by(4).take(*length) {
                *alpha = ((u32::from(*alpha) * u32::from(255 - *coverage) + 127) / 255) as u8;
            }
        }
        Some(remainder)
    }

    fn transform_hide(&mut self, ids: Vec<String>) {
        if self.transform.hidden.is_empty() && ids.is_empty() {
            return;
        }
        let stack = Arc::make_mut(&mut self.document.stack);
        let mut changed = false;
        for id in self.transform.hidden.iter().filter(|id| !ids.contains(id)) {
            changed |= set_visible(stack, id, true);
        }
        for id in &ids {
            changed |= set_visible(stack, id, false);
        }
        self.transform.hidden = ids;
        if changed {
            self.invalidate_composite();
        }
    }

    fn subjects(&self) -> Vec<Subject> {
        let tool = self.active_utility.as_str();
        let Some(first) = self.selected_ids.first() else { return Vec::new() };
        let target = if self.paint_target == PaintTarget::Pixels { TransformTarget::Pixels } else { TransformTarget::Mask };
        if let Some(selection) = self.transform.selection.as_ref().filter(|selection| &selection.layer_id == first && (selection.target == "mask") == (target == TransformTarget::Mask)) {
            if let Some((world, extent)) = gesture::target(self, &self.document.layers, first, Affine::IDENTITY, false) {
                if extent == (selection.width, selection.height) {
                    let [x, y, width, height] = selection.bounds.map(f64::from);
                    return vec![Subject { layer_id: first.clone(), selection: Some(target), frame: Frame { x, y, width, height, placement: IDENTITY }, world: world.as_coeffs(), images: Vec::new() }];
                }
            }
        }
        let count = if tool == MOVE { self.selected_ids.len() } else { 1 };
        self.selected_ids
            .iter()
            .take(count)
            .filter_map(|id| {
                let (parent, node) = find(&self.document.layers, id, Affine::IDENTITY)?;
                let transform = match node {
                    LayerNode::Pixel { transform, .. } | LayerNode::Group { transform, .. } => *transform,
                    LayerNode::Adjustment => return None,
                };
                let (mut images, mut bounds) = (Vec::new(), [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
                pictures_of(self, node, Affine::IDENTITY, &mut images, &mut bounds);
                (bounds[2] > bounds[0] && bounds[3] > bounds[1]).then(|| Subject { layer_id: id.clone(), selection: None, frame: Frame { x: bounds[0], y: bounds[1], width: bounds[2] - bounds[0], height: bounds[3] - bounds[1], placement: transform.as_coeffs() }, world: parent.as_coeffs(), images })
            })
            .collect()
    }

    fn transform_session(&mut self) -> bool {
        let subjects = self.subjects();
        if self.transform.session.as_ref().is_some_and(|session| session.subjects != subjects) {
            self.transform.session = None;
            self.transform.focus = 0;
        }
        if self.transform.session.is_none() && !subjects.is_empty() {
            let state = initial_state(&subjects[0].frame);
            self.transform.session = Some(Session { subjects, state, drag: None, committed: false, pictures: Vec::new() });
        }
        self.transform.session.is_some()
    }

    fn transform_crop(&mut self) -> Option<CropRect> {
        let canvas = self.document_canvas()?;
        let bounds = CropRect { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height };
        if self.transform.crop.as_ref().is_none_or(|(original, _, _)| *original != bounds) {
            self.transform.crop = Some((bounds, bounds, None));
        }
        self.transform.crop.as_ref().map(|crop| crop.1)
    }

    fn camera_matrix(&self) -> [f64; 6] {
        camera::camera_content_affine(&self.camera, &self.viewport).as_coeffs()
    }

    pub(super) fn transform_pointer_down(&mut self, sx: f64, sy: f64) {
        let world = self.screen_to_world(sx, sy);
        let world = [world.x, world.y];
        let view = self.camera_matrix();
        self.transform.tab_released = false;
        if self.active_utility == CROP {
            let Some(rect) = self.transform_crop() else { return };
            let Some(handle) = crop_hit(rect, view, [sx, sy]) else { return };
            if let Some(crop) = self.transform.crop.as_mut() {
                crop.2 = Some((handle, world, rect));
            }
            return;
        }
        if self.transform.session.as_ref().is_some_and(|session| session.committed) {
            self.transform.session = None;
        }
        if !self.transform_session() {
            return;
        }
        let (tool_is_move, ctrl) = (self.active_utility == MOVE, self.transform.modifiers.ctrl);
        let Some(session) = self.transform.session.as_mut() else { return };
        let subject = &session.subjects[0];
        let Some(from) = inverted(subject.world, world) else { return };
        let handle = if tool_is_move { Some(Handle::Move) } else { hit_test(&subject.frame, &session.state, multiply(view, subject.world), [sx, sy], ctrl) };
        session.drag = handle.map(|handle| (handle, from, session.state));
    }

    pub(super) fn transform_pointer_move(&mut self, sx: f64, sy: f64) {
        let cropping = matches!(self.transform.crop, Some((_, _, Some(_))));
        if !cropping && !self.transform.session.as_ref().is_some_and(|session| session.drag.is_some()) {
            return;
        }
        let world = self.screen_to_world(sx, sy);
        let world = [world.x, world.y];
        let modifiers = self.transform.modifiers;
        let moving: Vec<String> = self.transform.session.as_ref().map(|session| session.subjects.iter().map(|subject| subject.layer_id.clone()).collect()).unwrap_or_default();
        let snapper = self.snapper(&moving);
        if let Some((_, rect, Some((handle, from, start)))) = self.transform.crop.as_mut() {
            *rect = crop_drag(*start, *handle, *from, world, modifiers.shift, &snap_in(IDENTITY, snapper));
            return;
        }
        let tool_is_move = self.active_utility == MOVE;
        let Some(session) = self.transform.session.as_mut() else { return };
        let Some((handle, from, start)) = session.drag else { return };
        let subject = &session.subjects[0];
        let Some(to) = inverted(subject.world, world) else { return };
        let snap = snap_in(subject.world, snapper);
        if tool_is_move {
            let box_corner = corners(&subject.frame, subject.frame.placement)[0];
            let [dx, dy] = move_delta(from, to, modifiers.shift, box_corner, &snap);
            session.state.delta = [1.0, 0.0, 0.0, 1.0, dx, dy];
        } else if let Some(next) = drag(&subject.frame, &start, handle, from, to, modifiers, &snap) {
            session.state = next;
        }
    }

    pub(super) fn transform_pointer_up(&mut self, sx: f64, sy: f64) {
        self.transform_pointer_move(sx, sy);
        if let Some((_, _, drag)) = self.transform.crop.as_mut() {
            *drag = None;
        }
        let tool_is_move = self.active_utility == MOVE;
        let Some(session) = self.transform.session.as_mut() else { return };
        if session.drag.take().is_none() || !tool_is_move {
            return;
        }
        let [_, _, _, _, dx, dy] = session.state.delta;
        if dx == 0.0 && dy == 0.0 {
            self.transform.session = None;
            return;
        }
        session.committed = true;
        let subject = &session.subjects[0];
        self.transform.edit = Some(match subject.selection {
            Some(target) => TransformEdit::Selection { layer_id: subject.layer_id.clone(), target, controls: translation(dx, dy, [subject.frame.x, subject.frame.y]), filter: "nearest" },
            None => TransformEdit::Nudge { layer_id: subject.layer_id.clone(), dx, dy },
        });
    }

    pub(super) fn transform_pointer_cancel(&mut self) {
        if let Some((_, rect, drag)) = self.transform.crop.as_mut() {
            if let Some((_, _, start)) = drag.take() {
                *rect = start;
            }
        }
        if let Some(session) = self.transform.session.as_mut() {
            if let Some((_, _, start)) = session.drag.take() {
                session.state = start;
            }
        }
    }

    /// ⌨️ The design's keyboard table for the three tools; `None` leaves the key to the pixel keyboard and camera.
    pub(super) fn transform_key(&mut self, input: &PixelKeyInput<'_>, locale: &str) -> Option<PixelKeyOutcome> {
        let tool = self.active_utility.clone();
        if ![MOVE, FREE, CROP].contains(&tool.as_str()) || input.ctrl || input.meta {
            return None;
        }
        let modifiers = Modifiers { shift: input.shift, ctrl: false, alt: input.alt };
        let german = locale == "de";
        self.sync_keyboard();
        if tool == CROP {
            let rect = self.transform_crop()?;
            let original = self.transform.crop.as_ref()?.0;
            if input.key == "Escape" {
                if rect == original {
                    return None;
                }
                self.transform.crop = None;
                self.keyboard.announcement = if german { "Zuschneiden abgebrochen" } else { "Crop cancelled" }.into();
                return Some(PixelKeyOutcome::Consumed);
            }
            if input.key == "Enter" {
                self.transform.edit = Some(TransformEdit::Crop { x: rect.x, y: rect.y, width: rect.width, height: rect.height });
                return Some(PixelKeyOutcome::Edit);
            }
            let next = crop_key_step(rect, input.key, modifiers)?;
            self.transform.crop.as_mut()?.1 = next;
            self.keyboard.announcement = if german { format!("Zuschnitt {}, {}, Breite {}, Höhe {}", next.x, next.y, next.width, next.height) } else { format!("Crop {}, {}, width {}, height {}", next.x, next.y, next.width, next.height) };
            return Some(PixelKeyOutcome::Consumed);
        }
        if !self.transform_session() {
            return None;
        }
        if tool == MOVE {
            let step = match input.key { "ArrowLeft" => [-1.0, 0.0], "ArrowRight" => [1.0, 0.0], "ArrowUp" => [0.0, -1.0], "ArrowDown" => [0.0, 1.0], _ => return None };
            let amount = if input.shift { 10.0 } else { 1.0 };
            let [dx, dy] = [step[0] * amount, step[1] * amount];
            let subject = &self.transform.session.as_ref()?.subjects[0];
            self.transform.edit = Some(match subject.selection {
                Some(target) => TransformEdit::Selection { layer_id: subject.layer_id.clone(), target, controls: translation(dx, dy, [subject.frame.x, subject.frame.y]), filter: "nearest" },
                None => TransformEdit::Nudge { layer_id: subject.layer_id.clone(), dx, dy },
            });
            self.transform.session = None;
            self.keyboard.announcement = if german { format!("Verschoben um {dx}, {dy}") } else { format!("Moved by {dx}, {dy}") };
            return Some(PixelKeyOutcome::Edit);
        }
        let focus = self.transform.focus;
        match input.key {
            "Tab" => {
                if self.transform.tab_released {
                    return None;
                }
                self.transform.focus = cycle_focus(focus, input.shift);
                self.keyboard.announcement = focus_name(locale, self.transform.focus).into();
                Some(PixelKeyOutcome::Consumed)
            }
            "Escape" => {
                let session = self.transform.session.as_ref()?;
                let idle = is_identity(&session.state) && session.drag.is_none() && focus == 0;
                self.transform.tab_released = true;
                if idle {
                    return None;
                }
                self.transform_reset();
                self.keyboard.announcement = if german { "Transformation abgebrochen" } else { "Transform cancelled" }.into();
                Some(PixelKeyOutcome::Consumed)
            }
            "Enter" => {
                let session = self.transform.session.as_mut()?;
                if session.committed || is_identity(&session.state) {
                    return Some(PixelKeyOutcome::Consumed);
                }
                let subject = &session.subjects[0];
                let controls = controls(&subject.frame, &session.state)?;
                session.committed = true;
                self.transform.edit = Some(match subject.selection {
                    Some(target) => TransformEdit::Selection { layer_id: subject.layer_id.clone(), target, controls, filter: "bicubic" },
                    None => TransformEdit::Layer { layer_id: subject.layer_id.clone(), controls },
                });
                self.keyboard.announcement = if german { "Transformation angewendet" } else { "Transform applied" }.into();
                Some(PixelKeyOutcome::Edit)
            }
            key => {
                let session = self.transform.session.as_mut()?;
                let next = key_step(&session.subjects[0].frame, &session.state, focus, key, modifiers)?;
                session.state = next;
                session.committed = false;
                self.transform.tab_released = false;
                self.keyboard.announcement = describe(locale, &session.subjects[0].frame, &next);
                Some(PixelKeyOutcome::Consumed)
            }
        }
    }

    fn lifted(&self, subject: &Subject) -> Option<canvas::RasterImage> {
        let selection = self.transform.selection.as_ref().filter(|_| subject.selection == Some(TransformTarget::Pixels))?;
        let fallback = layer_pixel_buffer_key(&subject.layer_id);
        let (_, node) = find(&self.document.layers, &subject.layer_id, Affine::IDENTITY)?;
        let LayerNode::Pixel { image_key, .. } = node else { return None };
        let image = self.buffers.paint.get(image_key.as_deref().unwrap_or(&fallback))?;
        if (image.width, image.height) != (selection.width, selection.height) {
            return None;
        }
        let [left, top, width, height] = selection.bounds.map(|value| value as usize);
        let stride = selection.width as usize;
        let mut pixels = vec![0u8; width * height * 4];
        for (start, length, coverage) in &selection.spans {
            for index in *start..start + length {
                let (x, y) = (index % stride, index / stride);
                if x < left || y < top || x >= left + width || y >= top + height {
                    continue;
                }
                let (from, to) = (index * 4, ((y - top) * width + x - left) * 4);
                pixels[to..to + 3].copy_from_slice(&image.pixels[from..from + 3]);
                pixels[to + 3] = ((u32::from(image.pixels[from + 3]) * u32::from(*coverage) + 127) / 255) as u8;
            }
        }
        Some(canvas::RasterImage::rgba8(width as u32, height as u32, Arc::new(pixels)))
    }

    fn picture(&self, subject: &Subject, key: &str) -> Option<canvas::RasterImage> {
        if subject.selection.is_some() {
            return self.lifted(subject);
        }
        let image = self.buffers.paint.get(key)?;
        Some(canvas::RasterImage::rgba8(image.width, image.height, Arc::new(image.pixels.clone())))
    }

    /// 🖼️ Draws the moved pictures over the composite and takes their sources out of it.
    pub(super) fn transform_preview(&mut self, scene: &mut Scene) {
        let active = (self.active_utility == MOVE || self.active_utility == FREE) && self.transform_session();
        let Some(mut session) = self.transform.session.take().filter(|_| active) else {
            self.transform_hide(Vec::new());
            self.transform_punch(None);
            return;
        };
        let view = self.camera_matrix();
        let moved = !is_identity(&session.state);
        self.transform_hide(if moved { session.subjects.iter().filter(|subject| subject.selection.is_none()).map(|subject| subject.layer_id.clone()).collect() } else { Vec::new() });
        self.transform_punch(session.subjects.iter().find(|subject| moved && subject.selection == Some(TransformTarget::Pixels)).map(|subject| subject.layer_id.as_str()));
        for subject in session.subjects.iter().filter(|_| moved) {
            let box_to_screen = multiply(view, multiply(subject.world, multiply(session.state.delta, subject.frame.placement)));
            let lifted = subject.selection.map(|_| vec![(format!("selection:{}", subject.layer_id), [1.0, 0.0, 0.0, 1.0, subject.frame.x, subject.frame.y])]);
            for (key, placement) in lifted.as_ref().unwrap_or(&subject.images) {
                if !session.pictures.iter().any(|(name, _)| name == key) {
                    if let Some(picture) = self.picture(subject, key) {
                        session.pictures.push((key.clone(), Arc::new(picture)));
                    }
                }
                if let Some((_, picture)) = session.pictures.iter().find(|(name, _)| name == key) {
                    raster::draw_image_arc(scene, picture, Affine::new(multiply(box_to_screen, *placement)));
                }
            }
        }
        self.transform.session = Some(session);
    }

    /// 🖼️ Draws the tool's outlines and handles, in screen pixels.
    pub(super) fn transform_overlay(&mut self, scene: &mut Scene) {
        let view = self.camera_matrix();
        if self.active_utility == CROP {
            if let Some(rect) = self.transform_crop() {
                self.crop_overlay(scene, view, rect);
            }
            return;
        }
        let tool_is_free = self.active_utility == FREE;
        let Some(session) = self.transform.session.as_ref() else { return };
        for subject in &session.subjects {
            let box_to_screen = multiply(view, multiply(subject.world, multiply(session.state.delta, subject.frame.placement)));
            let points = corners(&subject.frame, box_to_screen);
            let mut outline = BezPath::new();
            outline.move_to((points[0][0], points[0][1]));
            for point in &points[1..] {
                outline.line_to((point[0], point[1]));
            }
            outline.close_path();
            scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, chrome(false), None, &outline);
            if tool_is_free {
                for index in 0..8 {
                    let [x, y] = apply(box_to_screen, handle_local(&subject.frame, index));
                    let color = chrome(self.transform.focus == index + 1);
                    scene.fill(FillRule::NonZero, Affine::IDENTITY, color, None, &Rect::new(x - 4.0, y - 4.0, x + 4.0, y + 4.0));
                }
                let [x, y] = apply(box_to_screen, session.state.pivot);
                let color = chrome(self.transform.focus == PIVOT_FOCUS);
                scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, color, None, &Circle::new(Point::new(x, y), 5.0));
            }
        }
    }

    fn crop_overlay(&self, scene: &mut Scene, view: [f64; 6], rect: CropRect) {
        let [left, top] = apply(view, [rect.x, rect.y]);
        let [right, bottom] = apply(view, [rect.x + rect.width, rect.y + rect.height]);
        let (width, height) = (f64::from(self.viewport.width), f64::from(self.viewport.height));
        for [x0, y0, x1, y1] in surround([left, top, right, bottom], [width, height]) {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &Rect::new(x0, y0, x1, y1));
        }
        scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, chrome(false), None, &Rect::new(left, top, right, bottom));
        let frame = Frame { x: rect.x, y: rect.y, width: rect.width, height: rect.height, placement: IDENTITY };
        for index in 0..8 {
            let [x, y] = apply(view, handle_local(&frame, index));
            scene.fill(FillRule::NonZero, Affine::IDENTITY, chrome(false), None, &Rect::new(x - 4.0, y - 4.0, x + 4.0, y + 4.0));
        }
    }
}
