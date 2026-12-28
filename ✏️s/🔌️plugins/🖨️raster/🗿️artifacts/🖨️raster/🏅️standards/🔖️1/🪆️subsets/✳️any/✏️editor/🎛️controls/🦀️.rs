//! 🎛️ What the raster inspector offers per parameter: its range, editing one entry of a list parameter, curve points and
//! the bounded [histogram](https://en.wikipedia.org/wiki/Image_histogram) of a layer's pixels. No UI and no document
//! access, so panels and commands share one law.

use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_raster_raster_model::adjustment_parameter_default;

/// 🎚️ How one adjustment parameter is edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParameterControl {
    Integer { minimum: i64, maximum: i64 },
    Percent,
    Choice(&'static [&'static str]),
    Flag,
    Balance,
    Points,
    /// 📂️ A value only a picked file sets.
    File,
}

/// 🗂️ The control of one parameter of one adjustment kind, `None` for an unknown pair.
pub fn parameter_control(kind: &str, name: &str) -> Option<ParameterControl> {
    use ParameterControl::{Balance, Choice, File, Flag, Integer, Percent, Points};
    const fn integer(minimum: i64, maximum: i64) -> ParameterControl {
        Integer { minimum, maximum }
    }
    Some(match (kind, name) {
        ("brightnessContrast", "brightness" | "contrast") => Percent,
        ("levels" | "curves", "channel") => Choice(&["rgb", "red", "green", "blue"]),
        ("levels", "inputBlack") => integer(0, 254),
        ("levels", "inputWhite") => integer(1, 255),
        ("levels", "gamma") => integer(10, 999),
        ("levels", "outputBlack" | "outputWhite") | ("threshold", "level") | ("noise", "amount") => integer(0, 255),
        ("curves", "points") => Points,
        ("hueSaturation", "hue") => integer(-180, 180),
        ("hueSaturation", "saturation" | "lightness") => integer(-100, 100),
        ("colorBalance", "shadows" | "midtones" | "highlights") => Balance,
        ("colorBalance", "preserveLuminosity") | ("noise", "monochrome") => Flag,
        ("posterize", "levels") => integer(2, 256),
        ("noise", "seed") => integer(0, 4_294_967_295),
        ("noise", "distribution") => Choice(&["uniform", "gaussian"]),
        ("exposure", "exposure" | "offset") => integer(-500, 500),
        ("exposure", "gamma") => integer(10, 999),
        ("vibrance", "vibrance" | "saturation") => integer(-100, 100),
        ("lut", "amount") => integer(0, 100),
        ("lut", "cube") => File,
        _ => return None,
    })
}

/// 🧭️ The parameter a path such as `midtones.1` or `points.2.0` edits.
pub fn parameter_of(path: &str) -> &str {
    path.split_once('.').map_or(path, |(name, _)| name)
}

/// 📏️ Whether the inspector shows this normalized parameter as a signed percentage.
pub fn parameter_uses_percent(kind: &str, name: &str) -> bool {
    matches!((kind, name), ("brightness" | "contrast" | "saturation", "amount") | ("brightnessContrast", "brightness" | "contrast"))
}

fn replace_at(current: &DslValue, indices: &[usize], value: DslValue) -> Option<DslValue> {
    let Some((index, rest)) = indices.split_first() else { return Some(value) };
    let mut items = current.as_array()?.to_vec();
    let next = replace_at(items.get(*index)?, rest, value)?;
    items[*index] = next;
    Some(DslValue::Array(items))
}

/// ✏️ Resolves a bare parameter, a displayed percentage, or one entry of the stated or default list.
pub fn parameter_value(kind: &str, stated: Option<&DslValue>, path: &str, value: DslValue) -> Option<DslValue> {
    let Some((name, rest)) = path.split_once('.') else { return Some(value) };
    if rest == "percent" && parameter_uses_percent(kind, name) {
        return value.as_f64().filter(|value| (-100.0..=100.0).contains(value)).map(|value| (value / 100.0).to_value());
    }
    let indices = rest.split('.').map(|part| part.parse().ok()).collect::<Option<Vec<usize>>>()?;
    let current = match stated {
        Some(stated) => stated.clone(),
        None => adjustment_parameter_default(kind, name)?,
    };
    replace_at(&current, &indices, value)
}

/// 📈️ The stated curve points, the identity curve when none are readable.
pub fn curve_points(stated: Option<&DslValue>) -> Vec<[u8; 2]> {
    let read = stated.and_then(DslValue::as_array).and_then(|rows| {
        rows.iter()
            .map(|row| {
                let [input, output] = row.as_array()? else { return None };
                Some([input.as_f64()? as u8, output.as_f64()? as u8])
            })
            .collect::<Option<Vec<_>>>()
    });
    read.filter(|points| points.len() >= 2).unwrap_or_else(|| vec![[0, 0], [255, 255]])
}

/// ➕️ A point halfway into the widest input gap (the first of equals), on the straight line between its neighbours.
/// `None` when the curve is full or no gap holds another input.
pub fn with_added_point(points: &[[u8; 2]]) -> Option<Vec<[u8; 2]>> {
    if points.len() >= 16 {
        return None;
    }
    let mut widest: Option<(usize, u8)> = None;
    for (index, pair) in points.windows(2).enumerate() {
        let gap = pair[1][0].saturating_sub(pair[0][0]);
        if gap >= 2 && widest.is_none_or(|(_, width)| gap > width) {
            widest = Some((index, gap));
        }
    }
    let (index, _) = widest?;
    let [left, right] = [points[index], points[index + 1]];
    let middle = [((u16::from(left[0]) + u16::from(right[0])) / 2) as u8, ((u16::from(left[1]) + u16::from(right[1])) / 2) as u8];
    let mut next = points.to_vec();
    next.insert(index + 1, middle);
    Some(next)
}

/// ➖️ The curve without one point; a curve keeps at least two.
pub fn without_point(points: &[[u8; 2]], index: usize) -> Option<Vec<[u8; 2]>> {
    if points.len() <= 2 || index >= points.len() {
        return None;
    }
    let mut next = points.to_vec();
    next.remove(index);
    Some(next)
}

/// 🫧️ The most pixels a filter draft preview runs the filter on: the preview is computed within one render.
pub const PREVIEW_PIXELS_MAXIMUM: u64 = 1 << 19;

/// 🔍️ The smallest whole reduction at which a `width` × `height` image holds at most [`PREVIEW_PIXELS_MAXIMUM`] pixels.
pub fn preview_factor(width: u32, height: u32) -> u32 {
    let mut factor = (u64::from(width) * u64::from(height) / PREVIEW_PIXELS_MAXIMUM).isqrt().max(1) as u32;
    while u64::from(width.div_ceil(factor)) * u64::from(height.div_ceil(factor)) > PREVIEW_PIXELS_MAXIMUM {
        factor += 1;
    }
    factor
}

/// 🪞️ The [nearest-neighbour](https://en.wikipedia.org/wiki/Nearest-neighbor_interpolation) proxy of an RGBA image: one
/// sample from the middle of every `factor` × `factor` block, so it reads no more pixels than it holds. Returns the
/// samples with their width and height.
pub fn preview_proxy(rgba: &[u8], width: u32, height: u32, factor: u32) -> (Vec<u8>, u32, u32) {
    let (columns, rows) = (width.div_ceil(factor), height.div_ceil(factor));
    let mut samples = Vec::with_capacity(columns as usize * rows as usize * 4);
    for row in 0..rows {
        let y = (row * factor + factor / 2).min(height - 1) as usize;
        for column in 0..columns {
            let at = (y * width as usize + (column * factor + factor / 2).min(width - 1) as usize) * 4;
            samples.extend_from_slice(&rgba[at..at + 4]);
        }
    }
    (samples, columns, rows)
}

/// 🖼️ The full-size preview: every pixel shows its block's `filtered` proxy sample, clipped to the selection `coverage`
/// (one byte per pixel of the original; none means everything).
pub fn preview_compose(rgba: &[u8], width: u32, filtered: &[u8], factor: u32, coverage: Option<&[u8]>) -> Vec<u8> {
    let columns = width.div_ceil(factor) as usize;
    let mut composed = rgba.to_vec();
    for (index, pixel) in composed.chunks_exact_mut(4).enumerate() {
        let amount = u32::from(coverage.map_or(255, |coverage| coverage[index]));
        if amount == 0 {
            continue;
        }
        let (x, y) = (index % width as usize, index / width as usize);
        let at = (y / factor as usize * columns + x / factor as usize) * 4;
        for (channel, sample) in pixel.iter_mut().zip(&filtered[at..at + 4]) {
            *channel = ((u32::from(*sample) * amount + u32::from(*channel) * (255 - amount) + 127) / 255) as u8;
        }
    }
    composed
}

/// 🧮️ The most pixels one histogram reads; larger images are sampled on a regular stride.
pub const HISTOGRAM_SAMPLE_MAXIMUM: usize = 1 << 18;

/// 📊️ A resumable histogram over straight RGBA bytes: `channel` `red`, `green` or `blue` counts one channel, anything
/// else all three; fully transparent pixels count nowhere. Dropping it cancels it.
#[derive(Clone, Debug, PartialEq)]
pub struct HistogramScan {
    channels: std::ops::Range<usize>,
    stride: usize,
    next: usize,
    pub bins: [u64; 256],
}

impl HistogramScan {
    pub fn new(channel: &str, pixels: usize) -> Self {
        let channels = match channel {
            "red" => 0..1,
            "green" => 1..2,
            "blue" => 2..3,
            _ => 0..3,
        };
        Self { channels, stride: pixels.div_ceil(HISTOGRAM_SAMPLE_MAXIMUM).max(1), next: 0, bins: [0; 256] }
    }

    /// ⏭️ Reads at most `budget` sampled pixels; `true` once the image is done.
    pub fn step(&mut self, rgba: &[u8], budget: usize) -> bool {
        let pixels = rgba.len() / 4;
        for _ in 0..budget {
            if self.next >= pixels {
                break;
            }
            let pixel = &rgba[self.next * 4..self.next * 4 + 4];
            if pixel[3] != 0 {
                for channel in self.channels.clone() {
                    self.bins[usize::from(pixel[channel])] += 1;
                }
            }
            self.next += self.stride;
        }
        self.next >= pixels
    }

    /// ⚖️ The mean counted value, `None` for an empty histogram.
    pub fn mean(&self) -> Option<f64> {
        let count: u64 = self.bins.iter().sum();
        (count > 0).then(|| self.bins.iter().enumerate().map(|(value, bin)| value as u64 * bin).sum::<u64>() as f64 / count as f64)
    }

    /// ▁ The histogram as `columns` block characters scaled to the fullest column; an empty column is a space.
    pub fn sparkline(&self, columns: usize) -> String {
        const BLOCKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let columns = columns.clamp(1, 256);
        let sums: Vec<u64> = (0..columns).map(|column| self.bins[column * 256 / columns..(column + 1) * 256 / columns].iter().sum()).collect();
        let peak = sums.iter().copied().max().unwrap_or(0).max(1);
        sums.iter().map(|sum| if *sum == 0 { ' ' } else { BLOCKS[((sum * 8).div_ceil(peak) - 1) as usize] }).collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🧭️placement/🦀️.rs"]
pub mod placement;
