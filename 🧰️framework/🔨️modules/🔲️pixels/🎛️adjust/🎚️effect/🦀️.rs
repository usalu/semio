//! 🎚️ The checked, table-driven form of an [`Effect`] and its per-pixel law.
use crate::cube::{lookup, MAXIMUM_CUBE_SIZE};
use crate::fixed::{floor_div, luma, noise_bits, pow_q, round_div, ONE};
use crate::gradient::Gradient;
use crate::schema::{AdjustError, Channel, Distribution, Effect};

type Table = [u8; 256];

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
enum Law {
    Tables(Box<[Table; 3]>),
    HueSaturation { hue: i64, saturation: i64, lightness: i64 },
    Balance(Box<[Table; 3]>),
    Threshold(i64),
    Noise { seed: u32, amount: i64, distribution: Distribution, monochrome: bool },
    Gradient(Gradient),
    Vibrance { vibrance: i64, saturation: i64 },
    Lut { size: u32, table: Vec<[u8; 3]>, amount: i64 },
}

/// 🌰️ An effect ready to run: validated, with its tables built once.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Kernel(Law);

fn table(value: impl Fn(i64) -> i64) -> Table {
    std::array::from_fn(|x| value(x as i64).clamp(0, 255) as u8)
}

/// 📈️ The table of a curve through `points`: monotone cubic Hermite with harmonic-mean slopes, flat outside.
pub fn curve_table(points: &[[u8; 2]]) -> Result<[u8; 256], AdjustError> {
    if !(2..=16).contains(&points.len()) || points.windows(2).any(|pair| pair[1][0] <= pair[0][0]) {
        return Err(AdjustError::Parameter("A curve takes 2 to 16 points with increasing inputs"));
    }
    let at = |index: usize| (i64::from(points[index][0]), i64::from(points[index][1]));
    let secants: Vec<i64> = (1..points.len()).map(|i| (at(i).1 - at(i - 1).1) * 65_536 / (at(i).0 - at(i - 1).0)).collect();
    let slopes: Vec<i64> = (0..points.len())
        .map(|i| {
            if i == 0 {
                return secants[0];
            }
            if i == points.len() - 1 {
                return secants[i - 1];
            }
            let (before, after) = (secants[i - 1], secants[i]);
            if (before > 0 && after > 0) || (before < 0 && after < 0) {
                2 * before * after / (before + after)
            } else {
                0
            }
        })
        .collect();
    let last = points.len() - 1;
    let mut segment = 0;
    let mut result = [0; 256];
    for (x, slot) in result.iter_mut().enumerate() {
        let x = x as i64;
        if x <= at(0).0 {
            *slot = points[0][1];
            continue;
        }
        if x >= at(last).0 {
            *slot = points[last][1];
            continue;
        }
        while x > at(segment + 1).0 {
            segment += 1;
        }
        let ((x0, y0), (x1, y1)) = (at(segment), at(segment + 1));
        let (h, s) = (x1 - x0, x - x0);
        let (s2, s3, h2, h3) = (s * s, s * s * s, h * h, h * h * h);
        let value = 65_536 * (y0 * (2 * s3 - 3 * s2 * h + h3) + y1 * (3 * s2 * h - 2 * s3)) + h * (slopes[segment] * (s3 - 2 * s2 * h + s * h2) + slopes[segment + 1] * (s3 - s2 * h));
        *slot = round_div(value, h3 * 65_536).clamp(0, 255) as u8;
    }
    Ok(result)
}

fn channels(channel: Channel, changed: Table) -> Box<[Table; 3]> {
    let identity = table(|x| x);
    Box::new(std::array::from_fn(|c| match channel {
        Channel::Rgb => changed,
        Channel::Red if c == 0 => changed,
        Channel::Green if c == 1 => changed,
        Channel::Blue if c == 2 => changed,
        _ => identity,
    }))
}

fn store(pixel: &mut [u8], color: [u8; 3], coverage: u8) {
    if coverage == 255 {
        pixel[..3].copy_from_slice(&color);
        return;
    }
    let keep = 255 - i64::from(coverage);
    for c in 0..3 {
        pixel[c] = round_div(i64::from(pixel[c]) * keep + i64::from(color[c]) * i64::from(coverage), 255) as u8;
    }
}

fn hue_saturation(pixel: [u8; 3], hue: i64, saturation: i64, lightness: i64) -> [u8; 3] {
    let light = |v: i64| (if lightness >= 0 { v + round_div((255 - v) * lightness, 100) } else { round_div(v * (100 + lightness), 100) }) as u8;
    let [r, g, b] = pixel.map(i64::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let c = max - min;
    if c == 0 {
        return [light(r); 3];
    }
    let sum = max + min;
    let chroma = round_div(c * (100 + saturation), 100).min(255 - (sum - 255).abs());
    let unit = 60 * c;
    let position = if max == r { 60 * (g - b) } else if max == g { 120 * c + 60 * (b - r) } else { 240 * c + 60 * (r - g) };
    let position = (position + hue * c).rem_euclid(6 * unit);
    let sector = floor_div(position, unit);
    let rest = position % unit;
    let ramp = if sector % 2 == 0 { rest } else { unit - rest };
    let (low, high) = (sum - chroma, sum + chroma);
    let hi = light(round_div(high, 2));
    let lo = light(round_div(low, 2));
    let mid = light(round_div(low * unit + 2 * chroma * ramp, 2 * unit));
    match sector {
        0 => [hi, mid, lo],
        1 => [mid, hi, lo],
        2 => [lo, hi, mid],
        3 => [lo, mid, hi],
        4 => [mid, lo, hi],
        _ => [hi, lo, mid],
    }
}

/// ☀️ Linear light is `value^2.2`; the power of two of a fraction of a stop comes from [`pow_q`], whole stops from shifts.
fn exposure_table(exposure: i64, offset: i64, gamma: i64) -> Table {
    let stops = floor_div(exposure, 100);
    let gain = 2 * pow_q(1, 2, 100 - (exposure - stops * 100), 100);
    table(|x| {
        let scaled = pow_q(x, 255, 22, 10) * gain / ONE;
        let lit = if stops >= 0 { scaled << stops } else { scaled >> -stops };
        let lit = (lit + round_div(offset * ONE, 1000)).clamp(0, ONE);
        round_div(pow_q(lit, ONE, 1000, 22 * gamma) * 255, ONE)
    })
}

/// 🎨️ Moves every channel away from the Rec. 709 luma by `1 + vibrance·(1 - chroma)`, then by the saturation factor.
fn vibrant(color: [u8; 3], vibrance: i64, saturation: i64) -> [u8; 3] {
    let chroma = i64::from(color.iter().copied().max().unwrap_or(0) - color.iter().copied().min().unwrap_or(0));
    let factor = (25_500 + vibrance * (255 - chroma)).max(0) * (100 + saturation);
    let grey = luma(color[0], color[1], color[2]);
    color.map(|channel| round_div(grey * 2_550_000 + (i64::from(channel) * 10_000 - grey) * factor, 25_500_000_000).clamp(0, 255) as u8)
}

impl Kernel {
    /// 🚦️ Checks every value of `effect` and builds its tables.
    pub fn new(effect: &Effect) -> Result<Self, AdjustError> {
        let percent = |values: &[i32]| values.iter().all(|v| (-100..=100).contains(v));
        Ok(Self(match *effect {
            Effect::Levels { channel, input_black, input_white, gamma, output_black, output_white } => {
                if input_white <= input_black || !(10..=999).contains(&gamma) {
                    return Err(AdjustError::Parameter("Levels out of range"));
                }
                let (black, span) = (i64::from(input_black), i64::from(input_white) - i64::from(input_black));
                let (low, range) = (i64::from(output_black), i64::from(output_white) - i64::from(output_black));
                Law::Tables(channels(
                    channel,
                    table(|x| {
                        let t = (x - black).clamp(0, span);
                        if gamma == 100 {
                            low + round_div(range * t, span)
                        } else {
                            low + round_div(range * pow_q(t, span, 100, i64::from(gamma)), ONE)
                        }
                    }),
                ))
            }
            Effect::Curves { channel, ref points } => Law::Tables(channels(channel, curve_table(points)?)),
            Effect::HueSaturation { hue, saturation, lightness } => {
                if !(-180..=180).contains(&hue) || !percent(&[saturation, lightness]) {
                    return Err(AdjustError::Parameter("Hue, saturation or lightness out of range"));
                }
                Law::HueSaturation { hue: hue.into(), saturation: saturation.into(), lightness: lightness.into() }
            }
            Effect::ColorBalance { shadows, midtones, highlights, preserve_luminosity } => {
                if !percent(&shadows) || !percent(&midtones) || !percent(&highlights) {
                    return Err(AdjustError::Parameter("Balance amount out of range"));
                }
                let tables = Box::new(std::array::from_fn(|c| {
                    table(|x| {
                        let (dark, bright) = ((255 - 2 * x).max(0), (2 * x - 255).max(0));
                        x + round_div(i64::from(shadows[c]) * dark + i64::from(midtones[c]) * (255 - dark - bright) + i64::from(highlights[c]) * bright, 255)
                    })
                }));
                if preserve_luminosity {
                    Law::Balance(tables)
                } else {
                    Law::Tables(tables)
                }
            }
            Effect::Threshold { level } => Law::Threshold(i64::from(level) * 10_000),
            Effect::Posterize { levels } => {
                if !(2..=256).contains(&levels) {
                    return Err(AdjustError::Parameter("Posterize levels out of range"));
                }
                let steps = i64::from(levels) - 1;
                Law::Tables(Box::new([table(|x| round_div(round_div(x * steps, 255) * 255, steps)); 3]))
            }
            Effect::Noise { seed, amount, distribution, monochrome } => Law::Noise { seed, amount: amount.into(), distribution, monochrome },
            Effect::Gradient { shape, start, end, ref stops, dither, opacity } => Law::Gradient(Gradient::new(shape, start, end, stops, dither, opacity)?),
            Effect::Exposure { exposure, offset, gamma } => {
                if !(-500..=500).contains(&exposure) || !(-500..=500).contains(&offset) || !(10..=999).contains(&gamma) {
                    return Err(AdjustError::Parameter("Exposure, offset or gamma out of range"));
                }
                Law::Tables(Box::new([exposure_table(exposure.into(), offset.into(), gamma.into()); 3]))
            }
            Effect::Vibrance { vibrance, saturation } => {
                if !percent(&[vibrance, saturation]) {
                    return Err(AdjustError::Parameter("Vibrance or saturation out of range"));
                }
                Law::Vibrance { vibrance: vibrance.into(), saturation: saturation.into() }
            }
            Effect::Lut { size, ref table, amount } => {
                if !(2..=MAXIMUM_CUBE_SIZE as u32).contains(&size) || table.len() != (size as usize).pow(3) || amount > 100 {
                    return Err(AdjustError::Parameter("Lookup table out of range"));
                }
                Law::Lut { size, table: table.clone(), amount: amount.into() }
            }
        }))
    }

    /// 📍️ Whether the change depends on where the pixel lies, not only on its colour.
    pub fn positional(&self) -> bool {
        matches!(self.0, Law::Noise { .. } | Law::Gradient(_))
    }

    /// 🖌️ Changes the RGBA8 `pixel` at image position `x`, `y` with a selection `coverage`.
    pub fn apply(&self, pixel: &mut [u8], x: u32, y: u32, coverage: u8) {
        if coverage == 0 {
            return;
        }
        let color = [pixel[0], pixel[1], pixel[2]];
        let looked_up = |tables: &[Table; 3]| [tables[0][usize::from(color[0])], tables[1][usize::from(color[1])], tables[2][usize::from(color[2])]];
        match &self.0 {
            Law::Tables(tables) => store(pixel, looked_up(tables), coverage),
            Law::HueSaturation { hue, saturation, lightness } => store(pixel, hue_saturation(color, *hue, *saturation, *lightness), coverage),
            Law::Balance(tables) => {
                let next = looked_up(tables);
                let shift = round_div(luma(color[0], color[1], color[2]) - luma(next[0], next[1], next[2]), 10_000);
                store(pixel, next.map(|v| (i64::from(v) + shift).clamp(0, 255) as u8), coverage);
            }
            Law::Threshold(level) => store(pixel, [if luma(color[0], color[1], color[2]) >= *level { 255 } else { 0 }; 3], coverage),
            Law::Noise { seed, amount, distribution, monochrome } => {
                let amount = *amount;
                let delta = |channel: u32| {
                    let bits = noise_bits(*seed, x, y, channel);
                    match distribution {
                        Distribution::Uniform => i64::from(bits) % (2 * amount + 1) - amount,
                        Distribution::Gaussian => round_div((bits.to_le_bytes().iter().map(|&b| i64::from(b)).sum::<i64>() - 510) * amount, 148),
                    }
                };
                let first = delta(0);
                let deltas = if *monochrome { [first; 3] } else { [first, delta(1), delta(2)] };
                store(pixel, std::array::from_fn(|c| (i64::from(color[c]) + deltas[c]).clamp(0, 255) as u8), coverage);
            }
            Law::Gradient(gradient) => gradient.apply(pixel, x, y, coverage),
            Law::Vibrance { vibrance, saturation } => store(pixel, vibrant(color, *vibrance, *saturation), coverage),
            Law::Lut { size, table, amount } => {
                let looked = lookup(*size, table, color);
                store(pixel, std::array::from_fn(|c| round_div(i64::from(color[c]) * (100 - amount) + i64::from(looked[c]) * amount, 100) as u8), coverage);
            }
        }
    }
}
