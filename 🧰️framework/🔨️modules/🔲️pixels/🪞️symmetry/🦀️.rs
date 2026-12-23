//! 🪞️ Symmetry painting: a stroke and its mirrored or radial copies painted as one. A pixel's coverage is the strongest any
//! segment of any copy lays on it, so copies that overlap never blend twice. A pixel reads only itself: the neighbourhood
//! is zero and the tiles the copies reach are independent. Copies are computed without the platform's trigonometry and lie
//! on the 1/64 pixel stroke grid, so every platform and the TypeScript twin paint the same bytes.

use semio_framework_pixels::editing::{source_over, stroke_bounds, stroke_segment_coverage, PixelBrush};
use semio_framework_pixels_tiles::Rect;

/// 🔢️ The most sectors of a radial symmetry.
pub const MAXIMUM_SECTORS: u32 = 32;
/// 📚️ The most points of one stroke.
pub const MAXIMUM_POINTS: usize = 131_072;
/// 📐️ The steps per pixel of the grid a copied point is rounded to.
pub const POINT_STEPS: f64 = 64.0;

/// ↔️ The mirror lines through the centre: the vertical line swaps left and right, the horizontal one top and bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Vertical,
    Horizontal,
    Both,
}

/// 🪞️ How a stroke is repeated around `center`, in image pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Symmetry {
    None,
    Mirror { axis: Axis, center: [f64; 2] },
    /// ❄️ `count` equal turns clockwise on screen; `mirrored` adds the reflection of each sector.
    Radial { count: u32, mirrored: bool, center: [f64; 2] },
}

/// ⛔️ Why a symmetric stroke cannot be painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymmetryError {
    /// 🖌️ The stroke has no point, too many, a point that is no number, or a brush setting outside its range.
    Stroke,
    /// 🪞️ A radial count outside 2 to 32, or a centre that is no number.
    Symmetry,
    /// 🧮️ A window or its selection does not match its rectangle.
    Samples,
}

/// 🧭️ Cosine and sine of `numerator / denominator` of a full turn, from additions, multiplications and divisions only.
pub fn turn(numerator: u32, denominator: u32) -> (f64, f64) {
    let scaled = u64::from(numerator % denominator) * 4;
    let (quadrant, rest) = (scaled / u64::from(denominator), scaled % u64::from(denominator));
    let angle = rest as f64 / f64::from(denominator) * std::f64::consts::FRAC_PI_2;
    let square = angle * angle;
    let cosine = (1..=10_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term - 1) * (2 * term)));
    let sine = angle * (1..=10_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term) * (2 * term + 1)));
    match quadrant {
        0 => (cosine, sine),
        1 => (-sine, cosine),
        2 => (-cosine, -sine),
        _ => (sine, -cosine),
    }
}

fn snap(value: f64) -> f64 {
    (value * POINT_STEPS + 0.5).floor() / POINT_STEPS
}

/// 👯️ The strokes `symmetry` paints for `points`, the drawn one first and unchanged.
pub fn copies(symmetry: Symmetry, points: &[[f64; 2]]) -> Result<Vec<Vec<[f64; 2]>>, SymmetryError> {
    let (center, maps): ([f64; 2], Vec<[f64; 4]>) = match symmetry {
        Symmetry::None => ([0.0, 0.0], Vec::new()),
        Symmetry::Mirror { axis, center } => (center, match axis {
            Axis::Vertical => vec![[-1.0, 0.0, 0.0, 1.0]],
            Axis::Horizontal => vec![[1.0, 0.0, 0.0, -1.0]],
            Axis::Both => vec![[-1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, -1.0], [-1.0, 0.0, 0.0, -1.0]],
        }),
        Symmetry::Radial { count, mirrored, center } => {
            if !(2..=MAXIMUM_SECTORS).contains(&count) {
                return Err(SymmetryError::Symmetry);
            }
            let sector = |index: u32, flip: f64| {
                let (cosine, sine) = turn(index, count);
                [cosine, -sine * flip, sine, cosine * flip]
            };
            let turned = (1..count).map(|index| sector(index, 1.0));
            let flipped = (0..if mirrored { count } else { 0 }).map(|index| sector(index, -1.0));
            (center, turned.chain(flipped).collect())
        }
    };
    if !center.iter().all(|value| value.is_finite()) {
        return Err(SymmetryError::Symmetry);
    }
    let copy = |[a, b, c, d]: [f64; 4]| -> Vec<[f64; 2]> {
        points.iter().map(|point| {
            let (x, y) = (point[0] - center[0], point[1] - center[1]);
            [snap(center[0] + a * x + b * y), snap(center[1] + c * x + d * y)]
        }).collect()
    };
    Ok(std::iter::once(points.to_vec()).chain(maps.into_iter().map(copy)).collect())
}

fn segment(points: &[[f64; 2]], index: usize, size: f64, width: u32, height: u32) -> Option<Rect> {
    stroke_bounds(&points[index.saturating_sub(1)..=index], size, width, height).map(|bounds| Rect { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height })
}

fn meets(left: Rect, right: Rect) -> bool {
    left.x < right.x + right.width && right.x < left.x + left.width && left.y < right.y + right.height && right.y < left.y + left.height
}

/// 🖌️ A stroke with its copies over a `width × height` image, ready to paint tile by tile.
pub struct SymmetricStroke {
    brush: PixelBrush,
    copies: Vec<Vec<[f64; 2]>>,
    width: u32,
    height: u32,
}

impl SymmetricStroke {
    pub fn new(mut brush: PixelBrush, symmetry: Symmetry, width: u32, height: u32) -> Result<Self, SymmetryError> {
        let fits = (0.1..=4096.0).contains(&brush.size) && (0.0..=1.0).contains(&brush.opacity) && (0.0..=1.0).contains(&brush.hardness);
        let points = !brush.points.is_empty() && brush.points.len() <= MAXIMUM_POINTS && brush.points.iter().flatten().all(|value| value.is_finite());
        if !fits || !points {
            return Err(SymmetryError::Stroke);
        }
        let copies = copies(symmetry, &std::mem::take(&mut brush.points))?;
        Ok(Self { brush, copies, width, height })
    }

    /// 🧭️ The tiles the stroke and its copies can change, row major.
    pub fn touched_tiles(&self) -> Vec<Rect> {
        let boxes = self.copies.iter().flat_map(|points| (0..points.len()).filter_map(|index| segment(points, index, self.brush.size, self.width, self.height)));
        semio_framework_pixels_tile_cover::tiles(boxes, self.width, self.height)
    }

    /// 🎨️ Paints into `window`, the RGBA8 pixels of `rect` as they were before the stroke, limited by the selection coverage
    /// of the same rectangle; answers whether a byte changed.
    pub fn paint(&self, window: &mut [u8], rect: Rect, selection: Option<&[u8]>) -> Result<bool, SymmetryError> {
        let pixels = rect.width as usize * rect.height as usize;
        if window.len() != pixels * 4 || selection.is_some_and(|selection| selection.len() != pixels) {
            return Err(SymmetryError::Samples);
        }
        let near: Vec<(&[[f64; 2]], usize)> = self.copies.iter().flat_map(|points| {
            (0..points.len()).filter(move |index| segment(points, *index, self.brush.size, self.width, self.height).is_some_and(|bounds| meets(bounds, rect))).map(move |index| (points.as_slice(), index))
        }).collect();
        let mut changed = false;
        for (at, pixel) in window.chunks_exact_mut(4).enumerate() {
            let (x, y) = (rect.x + at as u32 % rect.width, rect.y + at as u32 / rect.width);
            let coverage = near.iter().map(|(points, index)| stroke_segment_coverage(points, self.brush.size, self.brush.hardness, x, y, *index)).fold(0.0, f64::max);
            let amount = coverage * self.brush.opacity * (f64::from(selection.map_or(255, |selection| selection[at])) / 255.0);
            if amount <= 0.0 {
                continue;
            }
            let before = [pixel[0], pixel[1], pixel[2], pixel[3]];
            let after = if self.brush.erase {
                let alpha = (f64::from(before[3]) * (1.0 - amount)).clamp(0.0, 255.0).round() as u8;
                if alpha > 0 { [before[0], before[1], before[2], alpha] } else { [0; 4] }
            } else {
                source_over(before, self.brush.color, amount)
            };
            changed |= after != before;
            pixel.copy_from_slice(&after);
        }
        Ok(changed)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
