//! 🎛️ The visible controls of free transform and crop on a paint-2d surface, by pointer and keyboard: the wgpu twin of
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
    let key = PixelKeyInput { key: chip.key(), space: false, shift: false, alt: false, ctrl: false, meta: false, repeat: false, line: false };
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
