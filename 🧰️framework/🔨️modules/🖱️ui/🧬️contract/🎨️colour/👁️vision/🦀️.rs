//! 👁️ Colour vision deficiency simulation; twin of `🟦️.ts`.
//! Machado, Oliveira and Fernandes 2009, severity 1.0: <https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html>.

use super::spaces::{encoded_channel, linear_channel};

/// 📏️ The most pixels one job takes.
pub const VISION_PIXEL_LIMIT: usize = 1 << 24;

/// 👁️ Red, green or blue cone deficiency (Machado), or no colour vision (relative luminance).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deficiency {
    Protan,
    Deutan,
    Tritan,
    Achroma,
}

impl Deficiency {
    /// 🏷️ The deficiency a view option names, `None` for normal vision or an unknown word.
    pub fn of(id: &str) -> Option<Self> {
        match id {
            "protan" => Some(Self::Protan),
            "deutan" => Some(Self::Deutan),
            "tritan" => Some(Self::Tritan),
            "achroma" => Some(Self::Achroma),
            _ => None,
        }
    }
}

/// 🧮️ A row-major matrix over linear RGB.
pub type VisionMatrix = [[f64; 3]; 3];

const IDENTITY: VisionMatrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn full_matrix(deficiency: Deficiency) -> VisionMatrix {
    match deficiency {
        Deficiency::Protan => [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        Deficiency::Deutan => [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        Deficiency::Tritan => [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
        Deficiency::Achroma => [[0.2126, 0.7152, 0.0722]; 3],
    }
}

/// 🧮️ The matrix at `severity` 0 (identity) to 1: a linear blend with the severity 1.0 matrix, not the paper's intermediate tables.
pub fn vision_matrix(deficiency: Deficiency, severity: f64) -> VisionMatrix {
    let t = if severity.is_finite() { severity.clamp(0.0, 1.0) } else { 0.0 };
    let full = full_matrix(deficiency);
    std::array::from_fn(|row| std::array::from_fn(|column| IDENTITY[row][column] * (1.0 - t) + full[row][column] * t))
}

/// 🪄️ The 20 `values` of an SVG `feColorMatrix`, to be used with `color-interpolation-filters="linearRGB"`.
pub fn fe_color_matrix(matrix: &VisionMatrix) -> [f64; 20] {
    let mut values = [0.0; 20];
    for (row, line) in matrix.iter().enumerate() {
        values[row * 5..row * 5 + 3].copy_from_slice(line);
    }
    values[18] = 1.0;
    values
}

fn apply(matrix: &VisionMatrix, linear: [f64; 3]) -> [f64; 3] {
    matrix.map(|row| encoded_channel((row[0] * linear[0] + row[1] * linear[1] + row[2] * linear[2]).clamp(0.0, 1.0)))
}

/// 👁️ One sRGB colour as seen.
pub fn simulate_colour(deficiency: Deficiency, severity: f64, rgb: [f64; 3]) -> [f64; 3] {
    apply(&vision_matrix(deficiency, severity), rgb.map(|value| linear_channel(value.clamp(0.0, 1.0))))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisionRefusal {
    Shape,
    TooLarge,
    Cancelled,
    Incomplete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisionProgress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
}

/// 🧵️ A resumable simulation of straight-alpha RGBA8 pixels in place; alpha stays.
pub struct VisionJob {
    pixels: Vec<u8>,
    matrix: VisionMatrix,
    linear: [f64; 256],
    completed: usize,
    cancelled: bool,
}

impl VisionJob {
    pub fn new(pixels: Vec<u8>, deficiency: Deficiency, severity: f64) -> Result<Self, VisionRefusal> {
        if pixels.len() % 4 != 0 {
            return Err(VisionRefusal::Shape);
        }
        if pixels.len() / 4 > VISION_PIXEL_LIMIT {
            return Err(VisionRefusal::TooLarge);
        }
        let linear = std::array::from_fn(|byte| linear_channel(byte as f64 / 255.0));
        Ok(Self { pixels, matrix: vision_matrix(deficiency, severity), linear, completed: 0, cancelled: false })
    }

    /// ⏱️ Simulates at most `maximum` further pixels.
    pub fn advance(&mut self, maximum: usize) -> Result<VisionProgress, VisionRefusal> {
        if self.cancelled {
            return Err(VisionRefusal::Cancelled);
        }
        let total = self.pixels.len() / 4;
        let end = total.min(self.completed.saturating_add(maximum));
        for pixel in self.pixels[self.completed * 4..end * 4].chunks_exact_mut(4) {
            let seen = apply(&self.matrix, [0, 1, 2].map(|index: usize| self.linear[usize::from(pixel[index])]));
            for (byte, value) in pixel.iter_mut().zip(seen) {
                *byte = (value * 255.0).round() as u8;
            }
        }
        self.completed = end;
        Ok(VisionProgress { completed: end, total, done: end == total })
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.pixels = Vec::new();
        self.completed = 0;
    }

    /// 📤️ The simulated pixels of a completed job.
    pub fn finish(self) -> Result<Vec<u8>, VisionRefusal> {
        if self.cancelled {
            Err(VisionRefusal::Cancelled)
        } else if self.completed * 4 < self.pixels.len() {
            Err(VisionRefusal::Incomplete)
        } else {
            Ok(self.pixels)
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
