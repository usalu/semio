//! 📐️ Operations on the authored elevation samples of a GIS Terrain artifact.

use crate::schema::snapshot::{ELEVATION_MAX_SAMPLES, ELEVATION_MAX_SIDE, ElevationSource};
use semio_framework_surface::terrain::missing_samples::{is_missing, MissingSamples};
use semio_framework_value::{ValueError, ValueRefusalKind};

/// 📏️ Converts an authored metre value when its binary representation identifies an exact millimetre.
pub fn metres_to_millimetres(metres: f64) -> Option<i32> {
    let scaled = (metres * 1000.0).round();
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&scaled) {
        return None;
    }
    let millimetres = scaled as i32;
    (f64::from(millimetres) / 1000.0 == metres).then_some(millimetres)
}

pub const LAST_SAMPLE: u32 = ELEVATION_MAX_SIDE as u32 - 1;
pub const MAX_STROKE_SAMPLES: usize = 64;
/// 🖌️ Widest stamp a stroke of full length stays within one step for: the configured brush radius cap of 32.
const BUDGETED_STAMP_SAMPLES: u64 = (2 * 32 + 1) * (2 * 32 + 1);
const SMOOTH_WORK: u64 = 10;
pub const MAX_STROKE_WORK: u64 = ELEVATION_MAX_SAMPLES as u64 + MAX_STROKE_SAMPLES as u64 * BUDGETED_STAMP_SAMPLES * SMOOTH_WORK + 1;
pub const MIN_ELEVATION: i32 = i32::MIN;
pub const MAX_ELEVATION: i32 = i32::MAX;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElevationEditMode {
    SetSample,
    RaiseLower,
    Flatten,
    Smooth,
    Offset,
    FillMissing,
    Level,
    /// 📐️ A straight slope from the height under the first sample of a stroke to the height under its last.
    Ramp,
    /// 🌾️ Reproducible roughness of `value` millimetres; without a seed the first sample chooses one.
    Noise { seed: Option<u32> },
}

#[derive(Clone, Copy)]
pub struct ElevationEdit {
    pub mode: ElevationEditMode,
    pub column: u32,
    pub row: u32,
    pub radius: u32,
    pub value: i32,
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl ElevationEdit {
    /// 🎟️ Checks the command's sample coordinates, radius, and value before editing.
    pub fn validate(self) -> Result<Self, ValueError> {
        if [self.row, self.column, self.radius].into_iter().any(|index| index > LAST_SAMPLE) {
            return Err(invalid("gis-terrain-elevation-edit-out-of-range"));
        }
        if self.mode == ElevationEditMode::Smooth && !(0..=100).contains(&self.value) {
            return Err(invalid("gis-terrain-smoothing-strength-out-of-range"));
        }
        Ok(self)
    }

    /// 🛰️ Applies one edit in signed millimetres with quadratic falloff for circular brushes.
    pub fn apply(self, source: &ElevationSource) -> Result<ElevationSource, ValueError> {
        source.validate()?;
        let edit = self.validate()?.anchored(source)?;
        if matches!(edit.mode, ElevationEditMode::Ramp | ElevationEditMode::Noise { .. }) {
            return self.apply_stroke(source, &[[self.column, self.row]]);
        }
        let (width, height) = source.dimensions().ok_or_else(|| invalid("gis-terrain-elevation-edit-out-of-range"))?;
        if edit.mode != ElevationEditMode::Offset && (edit.column as usize >= width || edit.row as usize >= height) {
            return Err(invalid("gis-terrain-elevation-edit-out-of-range"));
        }
        if edit.mode == ElevationEditMode::SetSample
            && is_missing(source.missing_samples.as_deref(), edit.row as usize * width + edit.column as usize)
        {
            return Err(invalid("gis-terrain-elevation-sample-is-missing"));
        }
        let mut next = source.clone();
        if edit.mode == ElevationEditMode::FillMissing {
            edit.fill_missing(&mut next)?;
        } else {
            edit.write(&mut next, &mut Vec::new())?;
        }
        Ok(next)
    }

    /// 🖌️ Applies ordered brush stamps in place to one private grid.
    pub fn apply_stroke(self, source: &ElevationSource, samples: &[[u32; 2]]) -> Result<ElevationSource, ValueError> {
        self.apply_stroke_with(source, samples, || true)
    }

    /// ⏱️ Allows one mounted command to cancel its still-private samples between stamps.
    pub fn apply_stroke_with(self, source: &ElevationSource, samples: &[[u32; 2]], mut active: impl FnMut() -> bool) -> Result<ElevationSource, ValueError> {
        source.validate()?;
        self.validate_stroke_source(source, samples)?;
        let stamps = self.stroke_stamps(samples)?;
        let mut next = source.clone();
        let edit = self.anchored(source)?;
        match edit.mode {
            ElevationEditMode::Ramp => {
                if !active() {
                    return Err(invalid("gis-terrain-elevation-stroke-cancelled"));
                }
                edit.ramp(&mut next, samples[samples.len() - 1])?;
                return Ok(next);
            }
            ElevationEditMode::Noise { seed } => {
                edit.roughen(&mut next, &stamps, seed.unwrap_or(self.row * ELEVATION_MAX_SIDE as u32 + self.column), &mut active)?;
                return Ok(next);
            }
            _ => {}
        }
        let mut window = Vec::new();
        for [column, row] in stamps {
            if !active() {
                return Err(invalid("gis-terrain-elevation-stroke-cancelled"));
            }
            Self { column, row, ..edit }.write(&mut next, &mut window)?;
        }
        Ok(next)
    }

    /// 📏️ Expands contiguous picked sample anchors at no more than half-radius spacing.
    pub fn stroke_stamps(self, samples: &[[u32; 2]]) -> Result<Vec<[u32; 2]>, ValueError> {
        let count = self.validate_stroke(samples)?;
        if self.mode == ElevationEditMode::Ramp {
            return Ok(vec![[self.column, self.row]]);
        }
        let spacing = self.stroke_spacing();
        let mut stamps = Vec::with_capacity(count);
        stamps.push([self.column, self.row]);
        for pair in samples.windows(2) {
            let [from, to] = [pair[0], pair[1]];
            let steps = Self::stroke_distance(from, to).div_ceil(spacing);
            for step in 1..=steps {
                let sample = |axis: usize| (from[axis] * (steps - step) + to[axis] * step + steps / 2) / steps;
                stamps.push([sample(0), sample(1)]);
            }
        }
        Ok(stamps)
    }

    /// 🎟️ Admits the bounded number of brush stamps without allocating a working grid.
    pub fn validate_stroke(self, samples: &[[u32; 2]]) -> Result<usize, ValueError> {
        self.validate()?;
        if !matches!(self.mode, ElevationEditMode::RaiseLower | ElevationEditMode::Smooth | ElevationEditMode::Level | ElevationEditMode::Ramp | ElevationEditMode::Noise { .. })
            || samples.first() != Some(&[self.column, self.row])
            || samples.len() > MAX_STROKE_SAMPLES
            || samples.iter().flatten().any(|coordinate| *coordinate > LAST_SAMPLE)
        {
            return Err(invalid("gis-terrain-elevation-stroke-invalid"));
        }
        if self.mode == ElevationEditMode::Ramp {
            return Ok(1);
        }
        let spacing = self.stroke_spacing();
        let count = 1 + samples.windows(2).map(|pair| Self::stroke_distance(pair[0], pair[1]).div_ceil(spacing) as usize).sum::<usize>();
        if count > MAX_STROKE_SAMPLES {
            return Err(invalid("gis-terrain-elevation-stroke-limit"));
        }
        Ok(count)
    }

    /// ⚓️ Gives a level edit the stored height under its first sample as the value every stamp writes.
    fn anchored(self, source: &ElevationSource) -> Result<Self, ValueError> {
        if self.mode != ElevationEditMode::Level {
            return Ok(self);
        }
        let (column, row) = (self.column as usize, self.row as usize);
        let value = source.rows_millimetres.get(row).and_then(|heights| heights.get(column)).copied()
            .ok_or_else(|| invalid("gis-terrain-elevation-edit-out-of-range"))?;
        if is_missing(source.missing_samples.as_deref(), row * source.rows_millimetres[0].len() + column) {
            return Err(invalid("gis-terrain-elevation-sample-is-missing"));
        }
        Ok(Self { value, ..self })
    }

    fn validate_stroke_source(self, source: &ElevationSource, samples: &[[u32; 2]]) -> Result<(usize, usize), ValueError> {
        let (width, height) = source.dimensions().ok_or_else(|| invalid("gis-terrain-elevation-stroke-invalid"))?;
        if samples.iter().any(|[column, row]| *column as usize >= width || *row as usize >= height) {
            return Err(invalid("gis-terrain-elevation-stroke-invalid"));
        }
        Ok((width, height))
    }

    /// 🧮️ Quotes the one private grid copy plus each stamp's footprint, ten visits per smoothed sample.
    pub fn stroke_work(self, source: &ElevationSource, samples: &[[u32; 2]]) -> Result<u64, ValueError> {
        let count = self.validate_stroke(samples)? as u64;
        let (width, height) = self.validate_stroke_source(source, samples)?;
        let span = u64::from(self.radius) * 2 + 1;
        let footprint = span.min(width as u64) * span.min(height as u64);
        let visits = if self.mode == ElevationEditMode::Smooth { SMOOTH_WORK } else { 1 };
        let footprint = if self.mode == ElevationEditMode::Ramp { (width * height) as u64 } else { footprint };
        Ok((width * height) as u64 + count * footprint * visits)
    }

    /// 📐️ Slopes the capsule around the segment from the first to the last sample, fading out towards its sides.
    fn ramp(self, grid: &mut ElevationSource, last: [u32; 2]) -> Result<(), ValueError> {
        let width = grid.rows_millimetres[0].len();
        let [from, to] = [[self.column, self.row], last].map(|[column, row]| [column as usize, row as usize]);
        if from == to {
            return Ok(());
        }
        let mask = grid.missing_samples.as_deref();
        if [from, to].into_iter().any(|[column, row]| is_missing(mask, row * width + column)) {
            return Err(invalid("gis-terrain-elevation-sample-is-missing"));
        }
        let [start, end] = [from, to].map(|[column, row]| f64::from(grid.rows_millimetres[row][column]));
        let [dx, dy] = [to[0] as f64 - from[0] as f64, to[1] as f64 - from[1] as f64];
        let length = dx * dx + dy * dy;
        let limit = self.footprint_limit() as f64;
        for (y, row) in grid.rows_millimetres.iter_mut().enumerate() {
            for (x, height) in row.iter_mut().enumerate() {
                if is_missing(mask, y * width + x) {
                    continue;
                }
                let [px, py] = [x as f64 - from[0] as f64, y as f64 - from[1] as f64];
                let along = ((px * dx + py * dy) / length).clamp(0.0, 1.0);
                let [ox, oy] = [px - along * dx, py - along * dy];
                let weight = 1.0 - (ox * ox + oy * oy) / limit;
                if weight > 0.0 {
                    let current = f64::from(*height);
                    let change = (start + (end - start) * along - current) * weight;
                    *height = (current + change.signum() * (change.abs() + 0.5).floor()) as i32;
                }
            }
        }
        Ok(())
    }

    /// 🌾️ Adds value noise once to every sample of the stroke, weighted by the nearest stamp.
    fn roughen(self, grid: &mut ElevationSource, stamps: &[[u32; 2]], seed: u32, active: &mut impl FnMut() -> bool) -> Result<(), ValueError> {
        let width = grid.rows_millimetres[0].len();
        let height = grid.rows_millimetres.len();
        let limit = self.footprint_limit();
        let mut weights = vec![0; width * height];
        for &[column, row] in stamps {
            if !active() {
                return Err(invalid("gis-terrain-elevation-stroke-cancelled"));
            }
            let stamp = Self { column, row, ..self };
            let [columns, rows] = stamp.footprint(width, height);
            for y in rows {
                for x in columns.clone() {
                    let weight = &mut weights[y * width + x];
                    *weight = (limit - stamp.squared_distance(x, y)).max(*weight);
                }
            }
        }
        let mask = grid.missing_samples.as_deref();
        for (y, row) in grid.rows_millimetres.iter_mut().enumerate() {
            for (x, sample) in row.iter_mut().enumerate() {
                let weight = weights[y * width + x];
                if weight > 0 && !is_missing(mask, y * width + x) {
                    let change = rounded_ratio(i64::from(self.value) * noise(x as u32, y as u32, seed) * weight, limit * 1024);
                    *sample = i32::try_from(i64::from(*sample) + change).map_err(|_| invalid("gis-terrain-elevation-sample-overflow"))?;
                }
            }
        }
        Ok(())
    }

    /// 🔲️ Columns and rows a single edit can change, clipped to the grid.
    fn footprint(self, width: usize, height: usize) -> [std::ops::Range<usize>; 2] {
        let radius = match self.mode {
            ElevationEditMode::Offset => return [0..width, 0..height],
            ElevationEditMode::SetSample => 0,
            _ => self.radius as usize,
        };
        [(self.column, width), (self.row, height)].map(|(center, extent)| {
            (center as usize).saturating_sub(radius).min(extent)..(center as usize + radius + 1).min(extent)
        })
    }

    fn stroke_spacing(self) -> u32 {
        ((self.radius + 1) / 2).max(1)
    }

    fn stroke_distance(from: [u32; 2], to: [u32; 2]) -> u32 {
        from[0].abs_diff(to[0]).max(from[1].abs_diff(to[1]))
    }

    fn squared_distance(self, column: usize, row: usize) -> i64 {
        let dx = column as i64 - i64::from(self.column);
        let dy = row as i64 - i64::from(self.row);
        dx * dx + dy * dy
    }

    fn footprint_limit(self) -> i64 {
        i64::from((self.radius + 1) * (self.radius + 1))
    }

    fn fill_missing(self, next: &mut ElevationSource) -> Result<(), ValueError> {
        let Some(mask) = next.missing_samples.as_deref() else { return Ok(()); };
        let width = next.rows_millimetres[0].len();
        let mut missing = MissingSamples::new(width * next.rows_millimetres.len())
            .ok_or_else(|| invalid("gis-terrain-elevation-edit-out-of-range"))?;
        let limit = self.footprint_limit();
        for (y, row) in next.rows_millimetres.iter_mut().enumerate() {
            for (x, height) in row.iter_mut().enumerate() {
                let ordinal = y * width + x;
                if is_missing(Some(mask), ordinal) {
                    if self.squared_distance(x, y) < limit {
                        *height = self.value;
                    } else {
                        missing.mark_missing(ordinal);
                    }
                }
            }
        }
        next.missing_samples = missing.encode();
        Ok(())
    }

    /// ✍️ Edits the footprint in place; smoothing reads the pre-stamp heights kept in `window`.
    fn write(self, grid: &mut ElevationSource, window: &mut Vec<i32>) -> Result<(), ValueError> {
        let limit = self.footprint_limit();
        let value = i64::from(self.value);
        let width = grid.rows_millimetres[0].len();
        let height = grid.rows_millimetres.len();
        let [columns, rows] = self.footprint(width, height);
        let around = [&columns, &rows].map(|range| range.start.saturating_sub(1)..range.end + 1);
        let around = [around[0].start..around[0].end.min(width), around[1].start..around[1].end.min(height)];
        if self.mode == ElevationEditMode::Smooth {
            window.clear();
            for row in &grid.rows_millimetres[around[1].clone()] {
                window.extend_from_slice(&row[around[0].clone()]);
            }
        }
        let mask = grid.missing_samples.as_deref();
        for y in rows {
            for x in columns.clone() {
                if is_missing(mask, y * width + x) {
                    continue;
                }
                let distance = self.squared_distance(x, y);
                let weight = limit - distance;
                let current = i64::from(grid.rows_millimetres[y][x]);
                let updated = match self.mode {
                    ElevationEditMode::SetSample if distance == 0 => value,
                    ElevationEditMode::Offset => current + value,
                    ElevationEditMode::Level if weight > 0 => value,
                    ElevationEditMode::RaiseLower if weight > 0 => current + rounded_ratio(value * weight, limit),
                    ElevationEditMode::Flatten if weight > 0 => current + rounded_ratio((value - current) * weight, limit),
                    ElevationEditMode::Smooth if weight > 0 => {
                        let neighbors = smooth_neighbors(window, &around, mask, width, x, y);
                        current + smooth_delta(neighbors, current, value * weight, limit)
                    }
                    _ => current,
                };
                grid.rows_millimetres[y][x] = i32::try_from(updated).map_err(|_| invalid("gis-terrain-elevation-sample-overflow"))?;
            }
        }
        Ok(())
    }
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

fn rounded_ratio(numerator: i64, denominator: i64) -> i64 {
    (numerator.abs() + denominator / 2) / denominator * numerator.signum()
}

/// 🫧️ Sums the present pre-stamp heights of the closed 3×3 neighborhood and counts them.
fn smooth_neighbors(window: &[i32], [columns, rows]: &[std::ops::Range<usize>; 2], mask: Option<&str>, width: usize, x: usize, y: usize) -> (i64, i64) {
    let mut sum = 0;
    let mut count = 0;
    for neighbor_y in y.saturating_sub(1).max(rows.start)..(y + 2).min(rows.end) {
        for neighbor_x in x.saturating_sub(1).max(columns.start)..(x + 2).min(columns.end) {
            if !is_missing(mask, neighbor_y * width + neighbor_x) {
                sum += i64::from(window[(neighbor_y - rows.start) * columns.len() + neighbor_x - columns.start]);
                count += 1;
            }
        }
    }
    (sum, count)
}

fn smooth_delta((sum, count): (i64, i64), current: i64, weight: i64, limit: i64) -> i64 {
    rounded_ratio((sum - count * current) * weight, count * limit * 100)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
