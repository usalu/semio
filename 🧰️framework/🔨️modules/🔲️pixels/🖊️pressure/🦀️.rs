//! 🖊️ The pen-pressure law of a brush stroke: one pressure byte per point, interpolated along each segment, scaling the
//! brush radius, the coverage or both. Only `+ - * /` and `sqrt`, so a replay is identical on every platform; the
//! TypeScript twin is `🟦️.ts` and both read `🧪️tests/🧫️fixtures/🔣️.json`.

/// 💪️ The pressure of a mouse, a keyboard and every device that reports none.
pub const FULL_PRESSURE: u8 = 255;

/// ✒️ The pressures of a stroke's points and what they scale.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct StrokePen {
    pub pressures: Vec<u8>,
    pub size: bool,
    pub opacity: bool,
}

impl StrokePen {
    /// ✒️ The pen of a stroke, `None` when it changes nothing, so such a stroke paints exactly as one without pressure.
    pub fn new(pressures: impl IntoIterator<Item = u8>, size: bool, opacity: bool) -> Option<Self> {
        if !size && !opacity { return None; }
        let pressures: Vec<u8> = pressures.into_iter().collect();
        pressures.iter().any(|pressure| *pressure != FULL_PRESSURE).then_some(Self { pressures, size, opacity })
    }

    /// ✂️ The pen of the points `range`, the companion of slicing a stroke into chunks.
    pub fn slice(&self, range: std::ops::Range<usize>) -> Self {
        Self { pressures: self.pressures.get(range).map(<[u8]>::to_vec).unwrap_or_default(), size: self.size, opacity: self.opacity }
    }

    fn at(&self, index: usize) -> u8 { self.pressures.get(index).copied().unwrap_or(FULL_PRESSURE) }
}

/// 🔢️ A device pressure in `0..=1` as the byte a stroke stores; a value that is no number is full pressure.
pub fn quantize_pressure(value: f64) -> u8 {
    if value.is_finite() { (value.clamp(0.0, 1.0) * 255.0).round() as u8 } else { FULL_PRESSURE }
}

/// 🖌️ The coverage byte of the pixel centred at `px`, `py` under the segment that ends at point `index`.
pub fn segment_coverage(points: &[[f64; 2]], pen: Option<&StrokePen>, size: f64, hardness: f64, px: f64, py: f64, index: usize) -> u8 {
    let start = index.saturating_sub(1);
    let (from, to) = (points[start], points[index]);
    let reach = size / 2.0;
    if px < from[0].min(to[0]) - reach || px > from[0].max(to[0]) + reach || py < from[1].min(to[1]) - reach || py > from[1].max(to[1]) + reach { return 0; }
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 { 0.0 } else { ((px - from[0]) * dx + (py - from[1]) * dy) / length }.clamp(0.0, 1.0);
    let (across, along) = (px - from[0] - t * dx, py - from[1] - t * dy);
    let distance = (across * across + along * along).sqrt();
    let pressure = pen.map(|pen| f64::from(pen.at(start)) + (f64::from(pen.at(index)) - f64::from(pen.at(start))) * t);
    let radius = match (pen, pressure) { (Some(pen), Some(pressure)) if pen.size => reach * pressure / 255.0, _ => reach };
    if radius <= 0.0 || distance > radius { return 0; }
    let core = radius * hardness;
    let amount = if distance <= core { 255.0 } else { (255.0 * (radius - distance) / (radius - core)).clamp(0.0, 255.0).round() };
    match (pen, pressure) { (Some(pen), Some(pressure)) if pen.opacity => (amount * pressure / 255.0).clamp(0.0, 255.0).round() as u8, _ => amount as u8 }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
