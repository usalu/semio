//! 🖌️ Stamped brush strokes: shaped tips, spacing, flow, pen pressure and tilt, a stabiliser and replicated copies. Coverage
//! builds up by `flow` from stamp to stamp and is capped by the caller's opacity once for the whole stroke. Only
//! `+ - * /` and `sqrt`, so every platform and the TypeScript twin `🟦️.ts` agree. A tile reads no other tile.
//!
//! Cost per pixel and covering stamp: 6 multiplications, 5 additions, at most 1 square root and 1 division. A pixel on the
//! stroke is covered by about `1 / spacing` stamps of each copy.

/// 📚️ The most stamps of one stroke, its copies included.
pub const MAXIMUM_STAMPS: usize = 1 << 17;
/// 📐️ The steps per pixel of the grid a stabilised point lies on.
const STEPS: f64 = 64.0;
/// 📏️ The length the tip axis is scaled to while it is replicated as a point pair.
const ARM: f64 = 1024.0;

/// 🔷️ The outline of a tip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TipShape {
    #[default]
    Round,
    Square,
    Diamond,
}

/// ✒️ The brush a stroke is stamped with: diameter in pixels, hard fraction of the radius, short axis over long axis, angle
/// in degrees clockwise on screen, distance between stamps as a fraction of the diameter and the coverage of one stamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tip {
    pub shape: TipShape,
    pub size: f64,
    pub hardness: f64,
    pub roundness: f64,
    pub angle: f64,
    pub spacing: f64,
    pub flow: f64,
    pub pressure_size: bool,
    pub pressure_flow: bool,
    /// 🖊️ Whether a tilted pen flattens the tip across its lean.
    pub tilt: bool,
}

/// 📍️ One sample of the pointer: position, pressure (255 without a pen) and tilt from upright in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub pressure: u8,
    pub tilt: [i8; 2],
}

/// 🔘️ One stamp: centre, long radius, short over long, the unit vector of the long axis and its coverage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp {
    pub center: [f64; 2],
    pub radius: f64,
    pub roundness: f64,
    pub axis: [f64; 2],
    pub flow: f64,
}

/// 🚫️ Why a stroke cannot be stamped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushTipError {
    Tip,
    Points,
    Stamps,
    Samples,
}

/// 🧭️ The unit vector at `degrees`, from additions and multiplications only.
pub fn heading(degrees: f64) -> [f64; 2] {
    let turns = degrees / 90.0;
    let quarter = (turns + 0.5).floor();
    let angle = (turns - quarter) * std::f64::consts::FRAC_PI_2;
    let square = angle * angle;
    let cosine = (1..=9_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term - 1) * (2 * term)));
    let sine = angle * (1..=9_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term) * (2 * term + 1)));
    match (quarter as i64).rem_euclid(4) {
        0 => [cosine, sine],
        1 => [-sine, cosine],
        2 => [-cosine, -sine],
        _ => [sine, -cosine],
    }
}

/// 🪢️ Pulls every point after the first only `1 - strength` of the way to the pointer, on the 1/64 pixel grid; the last
/// pointer position is appended so the stroke ends where the pen lifted. `strength` lies in `0..=0.95`.
pub fn stabilise(points: &[Pose], strength: f64) -> Vec<Pose> {
    let pull = 1.0 - strength.clamp(0.0, 0.95);
    let snap = |value: f64| (value * STEPS + 0.5).floor() / STEPS;
    let mut result: Vec<Pose> = Vec::with_capacity(points.len() + 1);
    for point in points {
        let next = result.last().map_or(*point, |last| Pose { x: snap(last.x + (point.x - last.x) * pull), y: snap(last.y + (point.y - last.y) * pull), ..*point });
        result.push(next);
    }
    if let (Some(last), Some(end)) = (result.last().copied(), points.last()) {
        if last.x != end.x || last.y != end.y {
            result.push(*end);
        }
    }
    result
}

fn stamp(tip: &Tip, x: f64, y: f64, pressure: f64, tilt: [f64; 2]) -> Stamp {
    let force = pressure / 255.0;
    let radius = tip.size / 2.0 * if tip.pressure_size { force } else { 1.0 };
    let flow = tip.flow * if tip.pressure_flow { force } else { 1.0 };
    let lean = (tilt[0] * tilt[0] + tilt[1] * tilt[1]).sqrt();
    let (roundness, axis) = if tip.tilt && lean > 0.0 { (tip.roundness * (1.0 - 0.75 * (lean / 90.0).min(1.0)), [tilt[0] / lean, tilt[1] / lean]) } else { (tip.roundness, heading(tip.angle)) };
    Stamp { center: [x, y], radius, roundness, axis, flow }
}

/// 🐾️ The stamps of a stroke: one at the first point, then one every `spacing × size` along the path, with pressure and tilt
/// interpolated.
pub fn stamps(tip: &Tip, points: &[Pose]) -> Result<Vec<Stamp>, BrushTipError> {
    let fits = (0.1..=4096.0).contains(&tip.size) && (0.0..=1.0).contains(&tip.hardness) && (0.05..=1.0).contains(&tip.roundness) && tip.angle.abs() <= 360.0 && (0.01..=5.0).contains(&tip.spacing) && (0.0..=1.0).contains(&tip.flow);
    if !fits {
        return Err(BrushTipError::Tip);
    }
    let Some(first) = points.first() else { return Err(BrushTipError::Points) };
    if !points.iter().all(|point| point.x.is_finite() && point.y.is_finite()) {
        return Err(BrushTipError::Points);
    }
    let tilt = |point: &Pose| [f64::from(point.tilt[0]), f64::from(point.tilt[1])];
    let step = (tip.spacing * tip.size).max(0.5);
    let mut result = vec![stamp(tip, first.x, first.y, f64::from(first.pressure), tilt(first))];
    let mut travelled = 0.0;
    for pair in points.windows(2) {
        let (from, to) = (&pair[0], &pair[1]);
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let length = (dx * dx + dy * dy).sqrt();
        let mut at = step - travelled;
        while at <= length {
            if result.len() == MAXIMUM_STAMPS {
                return Err(BrushTipError::Stamps);
            }
            let t = at / length;
            let (start, end) = (tilt(from), tilt(to));
            let pressure = f64::from(from.pressure) + (f64::from(to.pressure) - f64::from(from.pressure)) * t;
            result.push(stamp(tip, from.x + dx * t, from.y + dy * t, pressure, [start[0] + (end[0] - start[0]) * t, start[1] + (end[1] - start[1]) * t]));
            at += step;
        }
        travelled = length - (at - step);
    }
    Ok(result)
}

/// 🪞️ The stamps with all their copies. `copy` answers the drawn points and every copy of them, as the symmetry module's
/// `copies` does; centre and axis end of each stamp go through it as a pair, so mirrored tips mirror too.
pub fn replicate(stamps: &[Stamp], copy: impl Fn(&[[f64; 2]]) -> Vec<Vec<[f64; 2]>>) -> Result<Vec<Stamp>, BrushTipError> {
    let points: Vec<[f64; 2]> = stamps.iter().flat_map(|stamp| [stamp.center, [stamp.center[0] + stamp.axis[0] * ARM, stamp.center[1] + stamp.axis[1] * ARM]]).collect();
    let mut result = Vec::new();
    for moved in copy(&points) {
        if moved.len() != points.len() || result.len() + stamps.len() > MAXIMUM_STAMPS {
            return Err(BrushTipError::Stamps);
        }
        result.extend(stamps.iter().zip(moved.chunks_exact(2)).map(|(stamp, pair)| {
            let (x, y) = (pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
            let length = (x * x + y * y).sqrt();
            Stamp { center: pair[0], axis: [x / length, y / length], ..*stamp }
        }));
    }
    Ok(result)
}

/// 🎯️ The share of the pixel centred at `px`, `py` that one stamp covers, before its flow.
pub fn coverage(stamp: &Stamp, shape: TipShape, hardness: f64, px: f64, py: f64) -> f64 {
    let (x, y) = (px - stamp.center[0], py - stamp.center[1]);
    let along = x * stamp.axis[0] + y * stamp.axis[1];
    let across = (y * stamp.axis[0] - x * stamp.axis[1]) / stamp.roundness;
    let distance = match shape {
        TipShape::Round => (along * along + across * across).sqrt(),
        TipShape::Square => along.abs().max(across.abs()),
        TipShape::Diamond => along.abs() + across.abs(),
    };
    let soft = (stamp.radius * (1.0 - hardness)).max(1.0);
    ((stamp.radius + 0.5 - distance) / soft).clamp(0.0, 1.0)
}

/// 🧱️ Builds up the coverage of the `width × height` window at `(left, top)`: each stamp adds its flow of what is still
/// uncovered. `accumulated` starts at zero and keeps the order of the stamps across calls, so a stroke can be fed in parts.
pub fn accumulate(stamps: &[Stamp], shape: TipShape, hardness: f64, left: u32, top: u32, width: u32, accumulated: &mut [f64]) -> Result<(), BrushTipError> {
    if width == 0 || accumulated.len() % width as usize != 0 {
        return Err(BrushTipError::Samples);
    }
    let height = accumulated.len() / width as usize;
    for stamp in stamps.iter().filter(|stamp| stamp.radius > 0.0 && stamp.flow > 0.0) {
        let reach = stamp.radius * 1.5 + 1.0;
        let span = |center: f64, origin: u32, count: usize| {
            let low = (center - reach - f64::from(origin)).floor().max(0.0) as usize;
            let high = (center + reach - f64::from(origin)).ceil().max(0.0) as usize;
            low.min(count)..high.min(count)
        };
        for row in span(stamp.center[1], top, height) {
            for column in span(stamp.center[0], left, width as usize) {
                let share = coverage(stamp, shape, hardness, f64::from(left) + column as f64 + 0.5, f64::from(top) + row as f64 + 0.5) * stamp.flow;
                let value = &mut accumulated[row * width as usize + column];
                *value += share * (1.0 - *value);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
