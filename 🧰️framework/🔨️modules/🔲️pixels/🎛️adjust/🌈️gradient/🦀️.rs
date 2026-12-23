//! 🌈️ Linear and radial gradient fills: premultiplied interpolation between stops, optional ordered dithering, painted
//! source-over with the formula of the pixel editor's `source_over`.
use crate::fixed::{floor_div, root, FULL};
use crate::schema::{AdjustError, GradientStop, Shape};

const BAYER: [i64; 64] = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21];

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub(crate) struct Gradient {
    shape: Shape,
    start: [i64; 2],
    delta: [i64; 2],
    length: i64,
    radius: i64,
    stops: Vec<GradientStop>,
    dither: bool,
    opacity: i64,
}

fn byte(value: f64) -> u8 {
    value.clamp(0.0, 255.0).round() as u8
}

fn source_over(destination: [u8; 4], source: [u8; 4], opacity: f64) -> [u8; 4] {
    let sa = f64::from(source[3]) / 255.0 * opacity;
    let da = f64::from(destination[3]) / 255.0;
    let alpha = sa + da * (1.0 - sa);
    if alpha == 0.0 {
        return [0; 4];
    }
    let mut result = [0; 4];
    for c in 0..3 {
        result[c] = byte((f64::from(source[c]) * sa + f64::from(destination[c]) * da * (1.0 - sa)) / alpha);
    }
    result[3] = byte(alpha * 255.0);
    result
}

impl Gradient {
    pub(crate) fn new(shape: Shape, start: [i32; 2], end: [i32; 2], stops: &[GradientStop], dither: bool, opacity: u8) -> Result<Self, AdjustError> {
        if !start.iter().chain(&end).all(|v| (-16_384..=32_768).contains(v)) {
            return Err(AdjustError::Parameter("Gradient point out of range"));
        }
        if start == end {
            return Err(AdjustError::Parameter("Gradient points must differ"));
        }
        if !(2..=16).contains(&stops.len()) || stops.iter().any(|stop| stop.at > 65_536) || stops.windows(2).any(|pair| pair[1].at < pair[0].at) {
            return Err(AdjustError::Parameter("A gradient takes 2 to 16 stops that do not decrease"));
        }
        let start = start.map(i64::from);
        let end = end.map(i64::from);
        let delta = [2 * (end[0] - start[0]), 2 * (end[1] - start[1])];
        let length = delta[0] * delta[0] + delta[1] * delta[1];
        Ok(Self { shape, start, delta, length, radius: root(length * 65_536), stops: stops.to_vec(), dither, opacity: i64::from(opacity) })
    }

    pub(crate) fn apply(&self, pixel: &mut [u8], x: u32, y: u32, coverage: u8) {
        let px = 2 * i64::from(x) + 1 - 2 * self.start[0];
        let py = 2 * i64::from(y) + 1 - 2 * self.start[1];
        let t = match self.shape {
            Shape::Linear => floor_div((px * self.delta[0] + py * self.delta[1]) * 65_536, self.length),
            Shape::Radial => floor_div(root((px * px + py * py) * 65_536) * 65_536, self.radius),
        }
        .clamp(0, 65_536);
        let after = self.stops.iter().take_while(|stop| i64::from(stop.at) <= t).count();
        let from = self.stops[after.saturating_sub(1)];
        let to = self.stops[after.min(self.stops.len() - 1)];
        let outside = after == 0 || after == self.stops.len();
        let width = if outside { 1 } else { i64::from(to.at) - i64::from(from.at) };
        let f = if outside { 0 } else { t - i64::from(from.at) };
        let near = i64::from(from.color[3]) * (width - f);
        let far = i64::from(to.color[3]) * f;
        let weight = near + far;
        let threshold = if self.dither { 2 * BAYER[((y % 8) * 8 + x % 8) as usize] + 1 } else { 64 };
        let quantize = |num: i64, den: i64| floor_div(128 * num + threshold * den, 128 * den) as u8;
        let mut color = [0, 0, 0, quantize(weight, width)];
        if weight != 0 {
            for c in 0..3 {
                color[c] = quantize(i64::from(from.color[c]) * near + i64::from(to.color[c]) * far, weight);
            }
        }
        let share = self.opacity * i64::from(coverage);
        if share != 0 {
            let before = [pixel[0], pixel[1], pixel[2], pixel[3]];
            pixel.copy_from_slice(&source_over(before, color, share as f64 / FULL as f64));
        }
    }
}
