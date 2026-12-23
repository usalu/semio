//! ✋️ Collapsing by hand: pin, restrict, release and keep over addressed output pixels, each as at most one packed pin edit and one
//! packed restriction edit.

use crate::editor::bitmap::commands::pin_solution::excluded_pins;
use crate::mutations::restore_pins::RestorePins;
use crate::mutations::restrict_pixels::RestrictPixels;
use crate::mutations::{restore_pins, restrict_pixels};
use crate::schema::snapshot::{restricted_colors, BitmapPixel, BitmapSnapshot};
use crate::BitmapMutation;
use std::collections::{BTreeMap, BTreeSet};

/// 📌️ The pins as `(y, x) → colour`, row-major.
fn pin_map(snapshot: &BitmapSnapshot) -> BTreeMap<(u32, u32), u32> {
    snapshot.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect()
}

/// 🧷️ The one packed edit of exactly the pixels whose pin differs between the document and `pins`, none when no pin does. Its
/// inverse names the same pixels, so that undoing it never touches a pin another user set elsewhere.
fn pins_change(snapshot: &BitmapSnapshot, pins: BTreeMap<(u32, u32), u32>) -> Vec<BitmapMutation> {
    let held = pin_map(snapshot);
    let unpinned = held.keys().filter(|key| !pins.contains_key(key)).map(|(y, x)| (*x, *y, None));
    let pinned = pins.iter().filter(|(key, color)| held.get(key) != Some(color)).map(|((y, x), color)| (*x, *y, Some(*color)));
    RestorePins::of(&unpinned.chain(pinned).collect::<Vec<_>>()).map(restore_pins).into_iter().collect()
}

/// 🚧️ The packed restriction that gives exactly `colors` to the addressed pixels that do not already hold them.
fn restriction_change(snapshot: &BitmapSnapshot, cells: &[BitmapPixel], colors: &[u32]) -> Option<BitmapMutation> {
    let changed: Vec<BitmapPixel> = cells.iter().copied().filter(|cell| restricted_colors(&snapshot.restricted, cell.x, cell.y).ne(colors.iter().copied())).collect();
    RestrictPixels::of(changed.iter().map(|cell| (cell.x, cell.y, colors))).map(restrict_pixels)
}

fn without(snapshot: &BitmapSnapshot, cells: &[BitmapPixel]) -> BTreeMap<(u32, u32), u32> {
    let addressed: BTreeSet<(u32, u32)> = cells.iter().map(|cell| (cell.y, cell.x)).collect();
    pin_map(snapshot).into_iter().filter(|(key, _)| !addressed.contains(key)).collect()
}

/// 📌️ Pins every addressed pixel to `color`; restrictions stay. Refused with the number of pixels that exclude the colour.
pub fn pin(snapshot: &BitmapSnapshot, cells: &[BitmapPixel], color: u32) -> Result<Vec<BitmapMutation>, usize> {
    let count = excluded_pins(snapshot, cells.iter().map(|cell| (cell.x, cell.y, color)));
    if count > 0 {
        return Err(count);
    }
    let mut pins = pin_map(snapshot);
    pins.extend(cells.iter().map(|cell| ((cell.y, cell.x), color)));
    Ok(pins_change(snapshot, pins))
}

/// 🚧️ Narrows every addressed pixel to `colors` (ascending, each once); the restriction itself releases a pin it excludes.
pub fn restrict(snapshot: &BitmapSnapshot, cells: &[BitmapPixel], colors: &[u32]) -> Vec<BitmapMutation> {
    let colors: Vec<u32> = colors.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    restriction_change(snapshot, cells, &colors).into_iter().collect()
}

/// 🔓️ Drops the pins and restrictions of the addressed pixels.
pub fn release(snapshot: &BitmapSnapshot, cells: &[BitmapPixel]) -> Vec<BitmapMutation> {
    pins_change(snapshot, without(snapshot, cells)).into_iter().chain(restriction_change(snapshot, cells, &[])).collect()
}

/// 🧷️ Turns a shown assignment (row-major, `None` while open) into pins, over `cells` or the whole output; restrictions stay.
pub fn keep(snapshot: &BitmapSnapshot, cells: Option<&[BitmapPixel]>, shown: &[Option<u32>]) -> Result<Vec<BitmapMutation>, usize> {
    let (width, height) = (snapshot.output.width, snapshot.output.height);
    let everything: Vec<BitmapPixel> = (0..height).flat_map(|y| (0..width).map(move |x| BitmapPixel { x, y })).collect();
    let assigned: Vec<(BitmapPixel, u32)> = cells.unwrap_or(&everything).iter().filter_map(|cell| shown.get((cell.y * width + cell.x) as usize).copied().flatten().map(|color| (*cell, color))).collect();
    let count = excluded_pins(snapshot, assigned.iter().map(|(cell, color)| (cell.x, cell.y, *color)));
    if count > 0 {
        return Err(count);
    }
    let mut pins = pin_map(snapshot);
    pins.extend(assigned.iter().map(|(cell, color)| ((cell.y, cell.x), *color)));
    Ok(pins_change(snapshot, pins))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
