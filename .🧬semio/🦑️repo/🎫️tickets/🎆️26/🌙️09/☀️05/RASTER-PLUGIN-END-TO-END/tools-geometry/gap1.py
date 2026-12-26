import sys, os; sys.path.insert(0, sys.argv[1]); from edit import sub
os.chdir('/Users/ueli/Documents/semio/🧰️framework')
T='🔨️modules/🗺️surface/🎨️paint/🕹️transform-tool/🦀️.rs'
sub(T, '''#[derive(Default)]
pub(super) struct TransformTool {''', '''/// 🎛️ Which controls free transform and crop offer now, and whether Tab passes the tool on to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransformChipState {
    pub flip: bool,
    pub confirm: bool,
    pub tab_passes: bool,
}

#[derive(Default)]
pub(super) struct TransformTool {''')
sub(T, '''    pub fn take_transform_edit(&mut self) -> Option<TransformEdit> {
        self.transform.edit.take()
    }
''', '''    pub fn take_transform_edit(&mut self) -> Option<TransformEdit> {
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
''')
sub(T, '''                session.state = next;
                self.transform.tab_released = false;''', '''                session.state = next;
                session.committed = false;
                self.transform.tab_released = false;''')
sub('🔨️modules/🗺️surface/🎨️paint/🦀️.rs', 'pub use transform_tool::{TransformEdit, TransformTarget};', 'pub use transform_tool::{TransformChipState, TransformEdit, TransformTarget};')

E='🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧭️event-model-and-focus/🦀️.rs'
sub(E, '''    (is_interactive_kind(node) && !matches!(node, UiNode::Ring(_)) || is_media_transport_slot(node)) && node.presence().state != UiState::Disabled''', '''    (is_interactive_kind(node) && !matches!(node, UiNode::Ring(_)) || is_media_transport_slot(node) || is_keyboard_surface(node)) && node.presence().state != UiState::Disabled''')
sub(E, '''/// 🎞️ The reserved media transport slot''', '''/// ⌨️ A paint-2d surface owns a keyboard of its own (tools, handles, Tab, Escape), so a press or Tab focuses it.
fn is_keyboard_surface(node: &UiNode) -> bool {
    matches!(node, UiNode::ComponentScene(scene) if scene.paint_2d.is_some())
}

/// 🎞️ The reserved media transport slot''')

R='🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/'
K=R+'🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs'
sub(K, '''                        semio_ui_wgpu_input::KeyAction::Escape => ("Escape", false),
                        _ => ("", false),''', '''                        semio_ui_wgpu_input::KeyAction::Escape => ("Escape", false),
                        semio_ui_wgpu_input::KeyAction::Tab => ("Tab", false),
                        _ => ("", false),''')

P=R+'🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/'
M=P+'🦀️.rs'
sub(M, '//#region Paint2d\n', '#[path = "🎛️chips/🦀️.rs"]\npub mod chips;\n\n//#region Paint2d\n')
sub(M, '''    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    let space_pan''', '''    if button == 0 {
        if let Some(handled) = chips::chip_pointer(scene, x, y, down, input)? {
            return Ok(handled);
        }
    }
    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    let space_pan''')
s=open(M,encoding='utf-8').read()
start=s.index('pub fn paint2d_key_into(')
nav=s.index('    if paint.view_mode == "navigator" || paint.view_mode == "viewer" {', start)
end=s.index('\n    }\n', nav)+len('\n    }\n')
s=s[:end]+'''    if let Some(handled) = chips::chip_key(scene, &key, locale, input)? {
        return Ok(handled);
    }
'''+s[end:]
open(M,'w',encoding='utf-8').write(s)

os.makedirs(P+'🎛️chips/🧪️tests', exist_ok=True)
open(P+'🎛️chips/🦀️.rs','w',encoding='utf-8').write('''//! 🎛️ The visible controls of free transform and crop on a paint-2d surface, by pointer and keyboard: the wgpu twin of
//! the chip row of `🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`.

use super::*;
use semio_framework_surface::paint::{PixelKeyOutcome, TransformChipState};

/// 🔘️ One control of the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformChip {
    FlipHorizontal,
    FlipVertical,
    Apply,
    Cancel,
}

impl TransformChip {
    /// ⌨️ The key of the tool's keyboard table the control stands for.
    pub fn key(self) -> &'static str {
        match self {
            Self::FlipHorizontal => "h",
            Self::FlipVertical => "v",
            Self::Apply => "Enter",
            Self::Cancel => "Escape",
        }
    }

    pub fn label(self, german: bool) -> &'static str {
        match (self, german) {
            (Self::FlipHorizontal, false) => "Flip Horizontal",
            (Self::FlipHorizontal, true) => "Horizontal spiegeln",
            (Self::FlipVertical, false) => "Flip Vertical",
            (Self::FlipVertical, true) => "Vertikal spiegeln",
            (Self::Apply, false) => "Apply",
            (Self::Apply, true) => "Anwenden",
            (Self::Cancel, false) => "Cancel",
            (Self::Cancel, true) => "Abbrechen",
        }
    }
}

/// 🧮️ The controls `state` offers, in reading order.
pub fn transform_chips(state: TransformChipState) -> Vec<TransformChip> {
    let flips = [TransformChip::FlipHorizontal, TransformChip::FlipVertical].into_iter().filter(|_| state.flip);
    flips.chain([TransformChip::Apply, TransformChip::Cancel].into_iter().filter(|_| state.confirm)).collect()
}

/// 📐️ A row of `widths` right-aligned at the bottom of `bounds`, `gap` apart and from its edges.
pub fn transform_chip_layout(widths: &[f32], bounds: Rect, height: f32, gap: f32) -> Vec<Rect> {
    let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let mut x = (bounds.x + bounds.w - gap - total).max(bounds.x + gap);
    let y = bounds.y + bounds.h - gap - height;
    widths
        .iter()
        .map(|w| {
            let rect = Rect { x, y, w: *w, h: height };
            x += w + gap;
            rect
        })
        .collect()
}

/// ⏭️ The control Tab moves to from `current`; `None` leaves the row.
pub fn transform_chip_step(current: Option<usize>, count: usize, backwards: bool) -> Option<usize> {
    match (current, backwards) {
        (None, false) => (count > 0).then_some(0),
        (None, true) => count.checked_sub(1),
        (Some(at), false) => (at + 1 < count).then_some(at + 1),
        (Some(at), true) => at.checked_sub(1),
    }
}

#[derive(Default)]
struct ChipRow {
    placed: Vec<(TransformChip, Rect)>,
    focus: Option<TransformChip>,
    pressed: Option<TransformChip>,
    german: bool,
}

static PAINT2D_CHIPS: WorkerCell<HashMap<String, ChipRow>> = WorkerCell::new(Default::default);

fn chip_state(surface_id: &str) -> TransformChipState {
    ENGINE_SURFACES.with(|cell| cell.borrow().get(surface_id).and_then(|entry| entry.raster_host.as_ref()).map(|host| host.transform_chip_state()).unwrap_or_default())
}

/// 🎛️ The controls `scene` shows now.
pub fn paint2d_transform_chips(scene: &UiComponentSceneNode) -> Vec<TransformChip> {
    match scene.paint_2d.as_ref() {
        Some(paint) if paint.view_mode != "navigator" && paint.view_mode != "viewer" => transform_chips(chip_state(&scene.host_id)),
        _ => Vec::new(),
    }
}

/// 🔦️ The control the keyboard is on.
pub fn paint2d_transform_chip_focus(surface_id: &str) -> Option<TransformChip> {
    PAINT2D_CHIPS.with(|cell| cell.borrow().get(surface_id).and_then(|row| row.focus))
}

/// 🖌️ Records where the latest paint drew the controls and in which language.
pub fn stage_paint2d_transform_chips(surface_id: &str, german: bool, placed: Vec<(TransformChip, Rect)>) {
    PAINT2D_CHIPS.with(|cell| {
        let mut rows = cell.borrow_mut();
        let row = rows.entry(surface_id.to_string()).or_default();
        row.placed = placed;
        row.german = german;
    });
}

fn activate(scene: &UiComponentSceneNode, chip: TransformChip, locale: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let key = PixelKeyInput { key: chip.key(), space: false, shift: false, alt: false, ctrl: false, meta: false, repeat: false };
    match with_raster_host_mut(&scene.host_id, |host| host.pixel_key_down(&key, locale, true)) {
        Some(PixelKeyOutcome::Edit) => flush_paint2d_edit(scene, input).map(|_| true),
        Some(PixelKeyOutcome::Ignored) | None => Ok(false),
        Some(_) => Ok(true),
    }
}

/// ⌨️ Tab walks the row once the tool lets it through, Enter and Space press the focused control; `None` leaves the key to the tool.
pub(super) fn chip_key(scene: &UiComponentSceneNode, key: &PixelKeyInput<'_>, locale: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<Option<bool>, semio_ui_action::BoundedActionFault> {
    let chips = paint2d_transform_chips(scene);
    let current = paint2d_transform_chip_focus(&scene.host_id).and_then(|chip| chips.iter().position(|entry| *entry == chip));
    let focus = |chip: Option<TransformChip>| PAINT2D_CHIPS.with(|cell| cell.borrow_mut().entry(scene.host_id.to_string()).or_default().focus = chip);
    if chips.is_empty() || key.ctrl || key.meta || key.alt {
        focus(None);
        return Ok(None);
    }
    match key.key {
        "Tab" => {
            if current.is_none() && !chip_state(&scene.host_id).tab_passes {
                return Ok(None);
            }
            let next = transform_chip_step(current, chips.len(), key.shift).map(|at| chips[at]);
            focus(next);
            if let Some(chip) = next {
                with_raster_host_mut(&scene.host_id, |host| host.announce(chip.label(locale == "de")));
            }
            Ok(Some(next.is_some()))
        }
        "Enter" | " " => match current {
            Some(at) if !key.repeat => activate(scene, chips[at], locale, input).map(Some),
            Some(_) => Ok(Some(true)),
            None => Ok(None),
        },
        _ => {
            focus(None);
            Ok(None)
        }
    }
}

/// 🖱️ A primary press and release on one control activates it; `None` when the pointer is not on the row.
pub(super) fn chip_pointer(scene: &UiComponentSceneNode, x: f32, y: f32, down: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<Option<bool>, semio_ui_action::BoundedActionFault> {
    let chips = paint2d_transform_chips(scene);
    let (hit, pressed, german) = PAINT2D_CHIPS.with(|cell| {
        let mut rows = cell.borrow_mut();
        let Some(row) = rows.get_mut(scene.host_id.as_str()) else { return (None, None, false) };
        let hit = row.placed.iter().find(|(chip, rect)| chips.contains(chip) && rect.contains(x, y)).map(|(chip, _)| *chip);
        let pressed = if down { std::mem::replace(&mut row.pressed, hit) } else { row.pressed.take() };
        (hit, pressed, row.german)
    });
    if down {
        return Ok(hit.map(|_| true));
    }
    let Some(chip) = pressed else { return Ok(None) };
    if hit == Some(chip) {
        activate(scene, chip, if german { "de" } else { "en" }, input)?;
    }
    Ok(Some(true))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''')
open(P+'🎛️chips/🧪️tests/🦀️.rs','w',encoding='utf-8').write('''//! 🧪️ Which controls each tool state offers, where they sit and how Tab walks them.

use super::*;

#[test]
fn the_state_decides_the_offered_controls() {
    use TransformChip::{Apply, Cancel, FlipHorizontal, FlipVertical};
    let chips = |flip, confirm| transform_chips(TransformChipState { flip, confirm, tab_passes: false });
    assert_eq!(chips(true, false), [FlipHorizontal, FlipVertical]);
    assert_eq!(chips(true, true), [FlipHorizontal, FlipVertical, Apply, Cancel]);
    assert_eq!(chips(false, true), [Apply, Cancel]);
    assert!(chips(false, false).is_empty());
}

#[test]
fn the_row_ends_one_gap_inside_the_bottom_right_corner() {
    let rects = transform_chip_layout(&[40.0, 60.0], Rect { x: 10.0, y: 20.0, w: 300.0, h: 200.0 }, 24.0, 8.0);
    assert_eq!((rects[0].x, rects[0].y, rects[1].x, rects[1].x + rects[1].w, rects[1].y + rects[1].h), (194.0, 188.0, 242.0, 302.0, 212.0));
}

#[test]
fn tab_walks_the_row_and_leaves_at_either_end() {
    assert_eq!(transform_chip_step(None, 2, false), Some(0));
    assert_eq!(transform_chip_step(None, 2, true), Some(1));
    assert_eq!(transform_chip_step(Some(1), 2, false), None);
    assert_eq!(transform_chip_step(Some(0), 2, true), None);
    assert_eq!(transform_chip_step(None, 0, false), None);
}
''')

V=R+'🎯️targets/🧊️wgpu/🪞️scene-render/🦀️.rs'
sub(V, '''#[path = "../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🧵️text-draft/🦀️.rs"]''', '''#[path = "../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🎛️transform-chips/🦀️.rs"]
mod transform_chips;
pub use transform_chips::paint_paint2d_transform_chips;

#[path = "../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🧵️text-draft/🦀️.rs"]''')
S=R+'🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/'
sub(S+'🎨️scene-render-entry/🦀️.rs', '&& paint_paint2d_overlays(ctx, scene, bounds);', '&& paint_paint2d_overlays(ctx, scene, bounds) && paint_paint2d_transform_chips(scene, bounds, ctx, hosts.chrome_labels.german);')
os.makedirs(S+'🎛️transform-chips', exist_ok=True)
open(S+'🎛️transform-chips/🦀️.rs','w',encoding='utf-8').write('''//! 🎛️ Paints the free transform and crop controls of a paint-2d surface and records their rects for the pointer.

use super::*;
use semio_renderer_wgpu_engine_board::paint2d::chips::{paint2d_transform_chip_focus, paint2d_transform_chips, stage_paint2d_transform_chips, transform_chip_layout};
use semio_ui_wgpu_widget_kit::draw_text;

/// 🖌️ Draws the row over the surface, the keyboard's control ringed; `false` when the frame has no room for it.
pub fn paint_paint2d_transform_chips(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, german: bool) -> bool {
    let chips = paint2d_transform_chips(scene);
    if chips.is_empty() {
        stage_paint2d_transform_chips(&scene.host_id, german, Vec::new());
        return true;
    }
    if ctx.draw.try_reserve_retained_items(128).is_err() {
        return false;
    }
    let theme = *ctx.theme;
    let sizes: Vec<(f32, f32)> = chips.iter().map(|chip| ctx.atlas.measure_text(chip.label(german), theme.font_size_small)).collect();
    let widths: Vec<f32> = sizes.iter().map(|size| size.0 + 2.0 * theme.padding_standard).collect();
    let rects = transform_chip_layout(&widths, bounds, theme.control_height, theme.gap_standard);
    let focus = paint2d_transform_chip_focus(&scene.host_id);
    for ((chip, rect), size) in chips.iter().zip(&rects).zip(&sizes) {
        ctx.draw.push_rounded([rect.x, rect.y, rect.w, rect.h], theme.button, theme.border_radius);
        if focus == Some(*chip) {
            let (left, top, right, bottom) = (rect.x, rect.y, rect.x + rect.w, rect.y + rect.h);
            for [x0, y0, x1, y1] in [[left, top, right, top], [left, bottom, right, bottom], [left, top, left, bottom], [right, top, right, bottom]] {
                ctx.draw.push_line(x0, y0, x1, y1, theme.accent, 2.0);
            }
        }
        draw_text(ctx, chip.label(german), rect.x + theme.padding_standard, rect.y + (rect.h + size.1) * 0.5, theme.font_size_small, theme.text);
    }
    stage_paint2d_transform_chips(&scene.host_id, german, chips.into_iter().zip(rects).collect());
    true
}
''')
