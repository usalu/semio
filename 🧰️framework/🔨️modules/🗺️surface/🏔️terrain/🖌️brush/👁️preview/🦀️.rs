//! 👁️ The heights a raise-lower, smooth, level, ramp or noise stroke will produce, computed without editing the document.
//!
//! The React twin is `🖌️brush/👁️preview/🟦️.ts`; the real edit is the GIS terrain `📐️elevation-edit` inference.

use super::missing_samples::is_missing;
use super::TerrainElevationGrid;
use std::collections::BTreeSet;

/// 🫧️ The stroke operations that can be previewed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    RaiseLower,
    Smooth,
    Level,
    Ramp,
    Noise,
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
        "ramp" => Operation::Ramp,
        "noise" => Operation::Noise,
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
        Operation::RaiseLower | Operation::Noise => (value * 1000.0).round() as i64,
        Operation::Ramp => 0,
    };
    let mut preview = TerrainStrokePreview { width, heights, changed: BTreeSet::new() };
    let spacing = radius.div_ceil(2).max(1);
    if operation == Operation::Ramp {
        let &last = samples.last()?;
        return preview.ramp(radius as usize, missing, [column, row], last).then_some(preview);
    }
    if operation == Operation::Noise {
        let mut stamps = vec![samples[0]];
        for pair in samples.windows(2) {
            stamps.extend(between(pair[0], pair[1], spacing));
        }
        preview.roughen(radius as usize, amount, missing, row * 129 + column, &stamps);
        return Some(preview);
    }
    let mut window = Vec::new();
    let mut stamp = |preview: &mut TerrainStrokePreview, at: [u32; 2]| preview.stamp(operation, radius as usize, amount, missing, at, &mut window);
    stamp(&mut preview, samples[0]);
    for pair in samples.windows(2) {
        for at in between(pair[0], pair[1], spacing) {
            stamp(&mut preview, at);
        }
    }
    Some(preview)
}

/// 🧵️ The stamps after `from` up to `to`, at most `spacing` samples apart.
fn between(from: [u32; 2], to: [u32; 2], spacing: u32) -> impl Iterator<Item = [u32; 2]> {
    let steps = from[0].abs_diff(to[0]).max(from[1].abs_diff(to[1])).div_ceil(spacing);
    (1..=steps).map(move |step| std::array::from_fn(|axis| (from[axis] * (steps - step) + to[axis] * step + steps / 2) / steps))
}

fn lattice(x: u32, y: u32, seed: u32) -> i64 {
    let mut hash = seed ^ 0x9e37_79b9;
    for value in [x, y] {
        hash = (hash ^ value).wrapping_mul(0x85eb_ca6b);
        hash ^= hash >> 13;
    }
    hash = hash.wrapping_mul(0xc2b2_ae35);
    i64::from((hash ^ hash >> 16) % 2049) - 1024
}

/// 🌾️ Integer value noise from -1024 to 1024: two thirds of a four-sample lattice and one third per sample.
fn noise(x: u32, y: u32, seed: u32) -> i64 {
    let [cell_x, cell_y, east, north] = [x / 4, y / 4, x % 4, y % 4];
    let [east_share, north_share] = [i64::from(east), i64::from(north)];
    let coarse = ((4 - east_share) * (4 - north_share) * lattice(cell_x, cell_y, seed)
        + east_share * (4 - north_share) * lattice(cell_x + 1, cell_y, seed)
        + (4 - east_share) * north_share * lattice(cell_x, cell_y + 1, seed)
        + east_share * north_share * lattice(cell_x + 1, cell_y + 1, seed))
        / 16;
    (2 * coarse + lattice(x, y, seed ^ 0x5851_f42d)) / 3
}

impl TerrainStrokePreview {
    fn put(&mut self, ordinal: usize, next: i64) {
        let next = next.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        if next != self.heights[ordinal] {
            self.heights[ordinal] = next;
            self.changed.insert(ordinal);
        }
    }

    /// 📐️ The slope from the first to the last sample; `false` where one of them has no height.
    fn ramp(&mut self, radius: usize, missing: Option<&str>, from: [u32; 2], to: [u32; 2]) -> bool {
        let width = self.width;
        if from == to {
            return true;
        }
        let [from, to] = [from, to].map(|[column, row]| [column as usize, row as usize]);
        if [from, to].into_iter().any(|[column, row]| is_missing(missing, row * width + column)) {
            return false;
        }
        let [start, end] = [from, to].map(|[column, row]| f64::from(self.heights[row * width + column]));
        let [dx, dy] = [to[0] as f64 - from[0] as f64, to[1] as f64 - from[1] as f64];
        let length = dx * dx + dy * dy;
        let limit = ((radius + 1) * (radius + 1)) as f64;
        for ordinal in 0..self.heights.len() {
            if is_missing(missing, ordinal) {
                continue;
            }
            let [px, py] = [(ordinal % width) as f64 - from[0] as f64, (ordinal / width) as f64 - from[1] as f64];
            let along = ((px * dx + py * dy) / length).clamp(0.0, 1.0);
            let [ox, oy] = [px - along * dx, py - along * dy];
            let weight = 1.0 - (ox * ox + oy * oy) / limit;
            if weight > 0.0 {
                let current = f64::from(self.heights[ordinal]);
                let change = (start + (end - start) * along - current) * weight;
                self.put(ordinal, (current + change.signum() * (change.abs() + 0.5).floor()) as i64);
            }
        }
        true
    }

    fn roughen(&mut self, radius: usize, amplitude: i64, missing: Option<&str>, seed: u32, stamps: &[[u32; 2]]) {
        let width = self.width;
        let limit = ((radius + 1) * (radius + 1)) as i64;
        for ordinal in 0..self.heights.len() {
            let [x, y] = [ordinal % width, ordinal / width];
            let weight = stamps.iter().filter(|stamp| x.abs_diff(stamp[0] as usize) <= radius && y.abs_diff(stamp[1] as usize) <= radius).map(|stamp| {
                let [dx, dy] = [x.abs_diff(stamp[0] as usize) as i64, y.abs_diff(stamp[1] as usize) as i64];
                limit - dx * dx - dy * dy
            }).max().unwrap_or(0);
            if weight > 0 && !is_missing(missing, ordinal) {
                let change = ratio(amplitude * noise(x as u32, y as u32, seed) * weight, limit * 1024);
                self.put(ordinal, i64::from(self.heights[ordinal]) + change);
            }
        }
    }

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
                    Operation::Level | Operation::Ramp | Operation::Noise => amount,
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
