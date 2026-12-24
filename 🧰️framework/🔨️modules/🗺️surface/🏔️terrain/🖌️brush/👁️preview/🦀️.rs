//! 👁️ The heights a raise-lower, smooth or level stroke will produce, computed without editing the document.
//!
//! The React twin is `🖌️brush/👁️preview/🟦️.ts`; the real edit is the GIS terrain `📐️elevation-edit` inference.

use super::missing_samples::is_missing;
use super::TerrainElevationGrid;
use std::collections::BTreeSet;

/// 🫧️ The three stroke operations that can be previewed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    RaiseLower,
    Smooth,
    Level,
}

/// 🗺️ Previewed south-first row-major millimetres and the ordinals that differ from the source grid.
pub struct TerrainStrokePreview {
    pub width: usize,
    pub heights: Vec<i32>,
    pub changed: BTreeSet<usize>,
}

fn ratio(numerator: i64, denominator: i64) -> i64 {
    (numerator.abs() + denominator / 2) / denominator * numerator.signum()
}

/// 🖌️ Applies the stroke to a private copy; `value` is the authored action value: metres, or percent for smoothing.
pub fn terrain_stroke_preview(grid: &TerrainElevationGrid, operation: &str, radius: u32, value: f64, samples: &[[u32; 2]]) -> Option<TerrainStrokePreview> {
    let operation = match operation {
        "raise-lower" => Operation::RaiseLower,
        "smooth" => Operation::Smooth,
        "level" => Operation::Level,
        _ => return None,
    };
    let [width, height] = grid.dimensions()?.map(|side| side as usize);
    let missing = grid.missing_samples.as_deref();
    let &[column, row] = samples.first()?;
    if samples.iter().any(|&[column, row]| column as usize >= width || row as usize >= height) {
        return None;
    }
    let anchor = row as usize * width + column as usize;
    let heights: Vec<i32> = grid.rows_millimetres.iter().flatten().copied().collect();
    let amount = match operation {
        Operation::Level if is_missing(missing, anchor) => return None,
        Operation::Level => i64::from(heights[anchor]),
        Operation::Smooth => value as i64,
        Operation::RaiseLower => (value * 1000.0).round() as i64,
    };
    let mut preview = TerrainStrokePreview { width, heights, changed: BTreeSet::new() };
    let spacing = radius.div_ceil(2).max(1);
    let mut window = Vec::new();
    let mut stamp = |preview: &mut TerrainStrokePreview, at: [u32; 2]| preview.stamp(operation, radius as usize, amount, missing, at, &mut window);
    stamp(&mut preview, samples[0]);
    for pair in samples.windows(2) {
        let [from, to] = [pair[0], pair[1]];
        let steps = from[0].abs_diff(to[0]).max(from[1].abs_diff(to[1])).div_ceil(spacing);
        for step in 1..=steps {
            let at = |axis: usize| (from[axis] * (steps - step) + to[axis] * step + steps / 2) / steps;
            stamp(&mut preview, [at(0), at(1)]);
        }
    }
    Some(preview)
}

impl TerrainStrokePreview {
    fn stamp(&mut self, operation: Operation, radius: usize, amount: i64, missing: Option<&str>, [column, row]: [u32; 2], window: &mut Vec<i32>) {
        let width = self.width;
        let height = self.heights.len() / width;
        let [column, row] = [column as usize, row as usize];
        let limit = ((radius + 1) * (radius + 1)) as i64;
        let columns = column.saturating_sub(radius)..(column + radius + 1).min(width);
        let rows = row.saturating_sub(radius)..(row + radius + 1).min(height);
        let around_columns = columns.start.saturating_sub(1)..(columns.end + 1).min(width);
        let around_rows = rows.start.saturating_sub(1)..(rows.end + 1).min(height);
        window.clear();
        if operation == Operation::Smooth {
            for y in around_rows.clone() {
                window.extend_from_slice(&self.heights[y * width + around_columns.start..y * width + around_columns.end]);
            }
        }
        for y in rows {
            for x in columns.clone() {
                let ordinal = y * width + x;
                let [dx, dy] = [x.abs_diff(column) as i64, y.abs_diff(row) as i64];
                let weight = limit - dx * dx - dy * dy;
                if weight <= 0 || is_missing(missing, ordinal) {
                    continue;
                }
                let current = i64::from(self.heights[ordinal]);
                let next = match operation {
                    Operation::Level => amount,
                    Operation::RaiseLower => current + ratio(amount * weight, limit),
                    Operation::Smooth => {
                        let (mut sum, mut count) = (0_i64, 0_i64);
                        for ny in y.saturating_sub(1).max(around_rows.start)..(y + 2).min(around_rows.end) {
                            for nx in x.saturating_sub(1).max(around_columns.start)..(x + 2).min(around_columns.end) {
                                if !is_missing(missing, ny * width + nx) {
                                    sum += i64::from(window[(ny - around_rows.start) * around_columns.len() + nx - around_columns.start]);
                                    count += 1;
                                }
                            }
                        }
                        current + ratio((sum - count * current) * amount * weight, count * limit * 100)
                    }
                };
                let next = next.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
                if i64::from(next) != current {
                    self.heights[ordinal] = next;
                    self.changed.insert(ordinal);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
