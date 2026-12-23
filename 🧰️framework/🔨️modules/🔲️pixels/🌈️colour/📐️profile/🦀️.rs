//! 📐️ The matrix/TRC and grey parts of an ICC profile as one transform to sRGB.

use crate::ColourRefusal;

/// 🧮️ Linear profile connection space (D50) to linear sRGB, Bradford adapted.
const TO_SRGB: [[f64; 3]; 3] = [[3.1338561, -1.6168667, -0.4906146], [-0.9787684, 1.9161415, 0.0334540], [0.0719453, -0.2289914, 1.4052427]];

/// 🎨️ Tables and matrix of one conversion of RGBA8 pixels to sRGB; alpha is kept.
#[derive(Debug)]
pub struct ColourTransform {
    linear: [[f64; 256]; 3],
    matrix: [[f64; 3]; 3],
    thresholds: [f64; 255],
    grey: bool,
}

/// 📈️ One tone reproduction curve.
enum Curve<'a> {
    Gamma(f64),
    Table(&'a [u8]),
    Parametric { kind: u16, p: [f64; 7] },
}

impl Curve<'_> {
    fn at(&self, x: f64) -> f64 {
        let y = match *self {
            Self::Gamma(g) => x.powf(g),
            Self::Table(table) => {
                let entries = table.len() / 2;
                let entry = |i: usize| f64::from(u16::from_be_bytes([table[i * 2], table[i * 2 + 1]])) / 65535.0;
                let position = x * (entries - 1) as f64;
                let low = (position.floor() as usize).min(entries - 1);
                let high = (low + 1).min(entries - 1);
                entry(low) + (entry(high) - entry(low)) * (position - low as f64)
            }
            Self::Parametric { kind, p: [g, a, b, c, d, e, f] } => {
                let power = |x: f64| (a * x + b).max(0.0).powf(g);
                match kind {
                    0 => x.powf(g),
                    1 => if a * x + b >= 0.0 { power(x) } else { 0.0 },
                    2 => if a * x + b >= 0.0 { power(x) + c } else { c },
                    3 => if x >= d { power(x) } else { c * x },
                    _ => if x >= d { power(x) + e } else { c * x + f },
                }
            }
        };
        if y.is_finite() {
            y.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

fn long(data: &[u8], at: usize) -> Result<u32, ColourRefusal> {
    data.get(at..at.saturating_add(4)).and_then(|b| b.try_into().ok()).map(u32::from_be_bytes).ok_or(ColourRefusal::Damaged)
}

fn fixed(data: &[u8], at: usize) -> Result<f64, ColourRefusal> {
    Ok(f64::from(long(data, at)? as i32) / 65536.0)
}

fn tag<'a>(data: &'a [u8], name: &[u8; 4]) -> Result<Option<&'a [u8]>, ColourRefusal> {
    let count = long(data, 128)? as usize;
    if count > 1024 {
        return Err(ColourRefusal::Damaged);
    }
    for index in 0..count {
        let at = 132 + index * 12;
        if data.get(at..at + 4) == Some(name) {
            let (start, size) = (long(data, at + 4)? as usize, long(data, at + 8)? as usize);
            return start.checked_add(size).and_then(|end| data.get(start..end)).map(Some).ok_or(ColourRefusal::Damaged);
        }
    }
    Ok(None)
}

fn curve(element: &[u8]) -> Result<Curve<'_>, ColourRefusal> {
    match element.get(..4) {
        Some(b"curv") => {
            let count = long(element, 8)? as usize;
            let values = count.checked_mul(2).and_then(|bytes| element.get(12..12 + bytes.min(element.len())).filter(|_| bytes <= element.len().saturating_sub(12))).ok_or(ColourRefusal::Damaged)?;
            Ok(match count {
                0 => Curve::Gamma(1.0),
                1 => Curve::Gamma(f64::from(u16::from_be_bytes([values[0], values[1]])) / 256.0),
                _ => Curve::Table(&values[..count * 2]),
            })
        }
        Some(b"para") => {
            let kind = (long(element, 8)? >> 16) as u16;
            let count = *[1, 3, 4, 5, 7].get(usize::from(kind)).ok_or(ColourRefusal::Unsupported)?;
            let mut p = [0.0; 7];
            for (index, value) in p.iter_mut().enumerate().take(count) {
                *value = fixed(element, 12 + index * 4)?;
            }
            Ok(Curve::Parametric { kind, p })
        }
        _ => Err(ColourRefusal::Unsupported),
    }
}

fn colorant(element: &[u8]) -> Result<[f64; 3], ColourRefusal> {
    if element.get(..4) != Some(b"XYZ ") {
        return Err(ColourRefusal::Damaged);
    }
    Ok([fixed(element, 8)?, fixed(element, 12)?, fixed(element, 16)?])
}

fn decode_srgb(s: f64) -> f64 {
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

impl ColourTransform {
    /// 🏗️ Reads `profile` for pixels whose source was grey or colour; `None` when the conversion would change no byte by more than one.
    pub fn new(profile: &[u8], grey_source: bool) -> Result<Option<Box<Self>>, ColourRefusal> {
        if profile.get(36..40) != Some(b"acsp") {
            return Err(ColourRefusal::Damaged);
        }
        if matches!(profile.get(12..16), Some(b"link" | b"abst" | b"nmcl")) {
            return Err(ColourRefusal::Unsupported);
        }
        let grey = match profile.get(16..20) {
            Some(b"GRAY") if grey_source => true,
            Some(b"RGB ") if !grey_source => false,
            _ => return Err(ColourRefusal::Unsupported),
        };
        let mut transform = Box::new(Self { linear: [[0.0; 256]; 3], matrix: [[0.0; 3]; 3], thresholds: std::array::from_fn(|k| decode_srgb((k as f64 + 0.5) / 255.0)), grey });
        let names: [&[u8; 4]; 3] = if grey { [b"kTRC"; 3] } else { [b"rTRC", b"gTRC", b"bTRC"] };
        for (table, name) in transform.linear.iter_mut().zip(names) {
            let curve = curve(tag(profile, name)?.ok_or(ColourRefusal::Unsupported)?)?;
            for (value, linear) in table.iter_mut().enumerate() {
                *linear = curve.at(value as f64 / 255.0);
            }
        }
        if !grey {
            if profile.get(20..24) != Some(b"XYZ ") {
                return Err(ColourRefusal::Unsupported);
            }
            let mut columns = [[0.0; 3]; 3];
            for (column, name) in columns.iter_mut().zip([b"rXYZ", b"gXYZ", b"bXYZ"]) {
                *column = colorant(tag(profile, name)?.ok_or(ColourRefusal::Unsupported)?)?;
            }
            for (row, to) in transform.matrix.iter_mut().zip(TO_SRGB) {
                for (value, column) in row.iter_mut().zip(columns) {
                    *value = to[0] * column[0] + to[1] * column[1] + to[2] * column[2];
                }
            }
        }
        Ok((!transform.is_identity()).then_some(transform))
    }

    fn is_identity(&self) -> bool {
        let near = |pixel: [u8; 3]| self.convert(pixel).iter().zip(pixel).all(|(after, before)| after.abs_diff(before) <= 1);
        let greys = (0..=255u8).all(|v| near([v; 3]));
        greys && (self.grey || [64u8, 128, 192, 255].iter().all(|&v| [[v, 0, 0], [0, v, 0], [0, 0, v], [v, v, 0], [0, v, v], [v, 0, v]].into_iter().all(near)))
    }

    fn encode(&self, linear: f64) -> u8 {
        self.thresholds.partition_point(|&threshold| threshold <= linear) as u8
    }

    fn convert(&self, [r, g, b]: [u8; 3]) -> [u8; 3] {
        if self.grey {
            return [self.encode(self.linear[0][usize::from(r)]); 3];
        }
        let source = [self.linear[0][usize::from(r)], self.linear[1][usize::from(g)], self.linear[2][usize::from(b)]];
        self.matrix.map(|row| self.encode(row[0] * source[0] + row[1] * source[1] + row[2] * source[2]))
    }

    /// 🖌️ Converts packed RGBA8 pixels in place; call it with chunks to stay responsive and cancellable.
    pub fn apply(&self, pixels: &mut [u8]) {
        for pixel in pixels.chunks_exact_mut(4) {
            let converted = self.convert([pixel[0], pixel[1], pixel[2]]);
            pixel[..3].copy_from_slice(&converted);
        }
    }
}
