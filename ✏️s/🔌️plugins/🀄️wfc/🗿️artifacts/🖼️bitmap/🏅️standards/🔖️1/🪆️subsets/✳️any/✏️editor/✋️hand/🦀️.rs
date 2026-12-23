//! ✋️ Collapsing by hand: pin, restrict, release and keep over addressed output pixels, each as one batch of mutations.

use crate::editor::bitmap::commands::pin_solution::excluded_pins;
use crate::mutations::{pin_solution, restore_pins, restrict_pixels};
use crate::schema::snapshot::{restricted_colors, BitmapPinnedPixel, BitmapPixel, BitmapRestrictedPixel, BitmapSnapshot};
use crate::BitmapMutation;
use std::collections::{BTreeMap, BTreeSet};

/// 📌️ The pins as `(y, x) → colour`, row-major.
fn pin_map(snapshot: &BitmapSnapshot) -> BTreeMap<(u32, u32), u32> {
    snapshot.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect()
}

fn rows_of(pins: &BTreeMap<(u32, u32), u32>) -> Vec<BitmapPinnedPixel> {
    pins.iter().map(|((y, x), color)| BitmapPinnedPixel { x: *x, y: *y, color: *color }).collect()
}

/// 🧷️ The `restore-pins` that turns the document's pins into `pins`, or nothing when they already are.
fn pins_change(snapshot: &BitmapSnapshot, pins: BTreeMap<(u32, u32), u32>) -> Option<BitmapMutation> {
    (pins != pin_map(snapshot)).then(|| restore_pins(rows_of(&pins)))
}

/// 🚧️ The `restrict-pixels` that gives the addressed `cells` exactly `colors`, or nothing when they already hold them.
fn restriction_change(snapshot: &BitmapSnapshot, cells: &[BitmapPixel], colors: &[u32]) -> Option<BitmapMutation> {
    let changed = cells.iter().any(|cell| restricted_colors(&snapshot.restricted, cell.x, cell.y).ne(colors.iter().copied()));
    changed.then(|| restrict_pixels(cells.to_vec(), cells.iter().flat_map(|cell| colors.iter().map(|color| BitmapRestrictedPixel { x: cell.x, y: cell.y, color: *color })).collect()))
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
    Ok(pins_change(snapshot, pins).into_iter().collect())
}

/// 🚧️ Narrows every addressed pixel to `colors` (ascending, each once) and drops only a pin the new restriction excludes.
pub fn restrict(snapshot: &BitmapSnapshot, cells: &[BitmapPixel], colors: &[u32]) -> Vec<BitmapMutation> {
    let colors: Vec<u32> = colors.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let mut pins = without(snapshot, cells);
    pins.extend(pin_map(snapshot).into_iter().filter(|(_, color)| colors.contains(color)));
    pins_change(snapshot, pins).into_iter().chain(restriction_change(snapshot, cells, &colors)).collect()
}

/// 🔓️ Drops the pins and restrictions of the addressed pixels.
pub fn release(snapshot: &BitmapSnapshot, cells: &[BitmapPixel]) -> Vec<BitmapMutation> {
    pins_change(snapshot, without(snapshot, cells)).into_iter().chain(restriction_change(snapshot, cells, &[])).collect()
}

/// 🧷️ Turns a shown assignment (row-major, `None` while open) into pins, over `cells` or the whole output; restrictions stay. A complete whole-output keep is one `pin-solution`.
pub fn keep(snapshot: &BitmapSnapshot, cells: Option<&[BitmapPixel]>, shown: &[Option<u32>]) -> Result<Vec<BitmapMutation>, usize> {
    let (width, height) = (snapshot.output.width, snapshot.output.height);
    let everything: Vec<BitmapPixel> = (0..height).flat_map(|y| (0..width).map(move |x| BitmapPixel { x, y })).collect();
    let assigned: Vec<(BitmapPixel, u32)> = cells.unwrap_or(&everything).iter().filter_map(|cell| shown.get((cell.y * width + cell.x) as usize).copied().flatten().map(|color| (*cell, color))).collect();
    let count = excluded_pins(snapshot, assigned.iter().map(|(cell, color)| (cell.x, cell.y, *color)));
    if count > 0 {
        return Err(count);
    }
    if cells.is_none() && assigned.len() == everything.len() {
        let pins: Vec<BitmapPinnedPixel> = assigned.iter().map(|(cell, color)| BitmapPinnedPixel { x: cell.x, y: cell.y, color: *color }).collect();
        return Ok(if pins == snapshot.pinned { Vec::new() } else { vec![pin_solution(pins)] });
    }
    let mut pins = pin_map(snapshot);
    pins.extend(assigned.iter().map(|(cell, color)| ((cell.y, cell.x), *color)));
    Ok(pins_change(snapshot, pins).into_iter().collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
