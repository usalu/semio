//! 🎨️ Colour index table, lineweights and linetype patterns.
//! [AutoCAD colour index](https://ezdxf.readthedocs.io/en/stable/concepts/aci.html) · [lineweights](https://ezdxf.readthedocs.io/en/stable/concepts/lineweights.html)

/// 🌈️ sRGB of colour index 1..=255; index 7 is the foreground (returned as black).
pub fn aci(index: u16) -> [u8; 3] {
    const FIRST: [[u8; 3]; 9] = [[255, 0, 0], [255, 255, 0], [0, 255, 0], [0, 255, 255], [0, 0, 255], [255, 0, 255], [0, 0, 0], [65, 65, 65], [128, 128, 128]];
    const GREYS: [u8; 6] = [51, 80, 105, 130, 190, 255];
    match index {
        1..=9 => FIRST[index as usize - 1],
        10..=249 => {
            let hue = f64::from(index / 10 - 1) * 15.0;
            let step = index % 10;
            let value = [255.0, 204.0, 153.0, 127.0, 76.0][usize::from(step / 2)];
            let low = if step % 2 == 1 { f64::from((value as u16) / 2) } else { 0.0 };
            std::array::from_fn(|channel| {
                let k = (hue / 60.0 + [0.0, 4.0, 2.0][channel]) % 6.0;
                let weight = (((k - 3.0).abs()) - 1.0).clamp(0.0, 1.0);
                (low + (value - low) * weight) as u8
            })
        }
        250..=255 => [GREYS[usize::from(index - 250)]; 3],
        _ => [0, 0, 0],
    }
}

/// 🎨️ A resolved paint: opaque RGB, opacity, and whether it follows the background (colour index 7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub color: [f64; 4],
    pub foreground: bool,
}

impl Default for Paint {
    fn default() -> Self {
        Self { color: [0.0, 0.0, 0.0, 1.0], foreground: true }
    }
}

impl Paint {
    pub fn rgb(rgb: [u8; 3]) -> Self {
        Self { color: [f64::from(rgb[0]) / 255.0, f64::from(rgb[1]) / 255.0, f64::from(rgb[2]) / 255.0, 1.0], foreground: false }
    }
    pub fn index(index: u16) -> Self {
        if index == 7 || index == 0 || index > 255 { Self::default() } else { Self::rgb(aci(index)) }
    }
    pub fn packed(rgb: u32) -> Self {
        Self::rgb([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
    }
}

/// 🖊️ Millimetres of a stored lineweight code; `None` for ByLayer (29), ByBlock (30) and unknown codes.
pub fn lineweight(code: u8) -> Option<f64> {
    const HUNDREDTHS: [u16; 24] = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211];
    match code {
        31 => Some(DEFAULT_LINEWEIGHT),
        _ => HUNDREDTHS.get(usize::from(code)).map(|value| f64::from(*value) / 100.0),
    }
}

pub const DEFAULT_LINEWEIGHT: f64 = 0.25;

/// 〰️ `[on, off, …]` lengths of a linetype's signed dash list, scaled; dots are zero-length marks.
pub fn dash_pattern(dashes: impl IntoIterator<Item = f64>, scale: f64) -> Vec<f64> {
    let mut runs: Vec<(bool, f64)> = Vec::new();
    for dash in dashes {
        let (on, length) = (dash >= 0.0, (dash * scale).abs());
        match runs.last_mut() {
            Some(last) if last.0 == on => last.1 += length,
            _ => runs.push((on, length)),
        }
    }
    if runs.len() < 2 || !runs.iter().all(|run| run.1.is_finite()) || runs.iter().map(|run| run.1).sum::<f64>() <= 0.0 {
        return Vec::new();
    }
    if runs.len() % 2 == 1 {
        let last = runs.pop().map_or(0.0, |run| run.1);
        runs[0].1 += last;
    }
    if !runs[0].0 {
        runs.rotate_left(1);
    }
    runs.into_iter().map(|run| run.1).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
