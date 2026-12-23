//! 🪟️ Photometric alignment of one reference patch in another view: affine Lucas-Kanade with gain and bias, which moves an
//! observation to the position where the reference observation of its track reappears. See
//! <https://www.ri.cmu.edu/publications/lucas-kanade-20-years-on-a-unifying-framework/>.

use super::ImageGray;

// #region 🔖️PatchAlignment
/// 📐️ Half side of the alignment window in pixels: a `23x23` window.
pub const ALIGNMENT_RADIUS: i32 = 11;
const ALIGNMENT_ITERATIONS: usize = 30;
const ALIGNMENT_STEP_TOLERANCE: f64 = 0.01;
const ALIGNMENT_MINIMUM_CORRELATION: f64 = 0.8;
const PARAMETERS: usize = 8;

/// 🧩️ The window of the reference observation, sampled once and compared against every other view.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct AlignmentPatch {
    values: Vec<f32>,
}

impl AlignmentPatch {
    /// 🎯️ Samples the window around the pixel position `at` of `image`; beyond the border the edge pixels repeat.
    pub fn sample(image: &ImageGray, at: [f32; 2]) -> Self {
        let mut values = Vec::with_capacity(((2 * ALIGNMENT_RADIUS + 1) * (2 * ALIGNMENT_RADIUS + 1)) as usize);
        for dy in -ALIGNMENT_RADIUS..=ALIGNMENT_RADIUS {
            for dx in -ALIGNMENT_RADIUS..=ALIGNMENT_RADIUS {
                values.push(bilinear(image, f64::from(at[0]) + f64::from(dx), f64::from(at[1]) + f64::from(dy)) as f32);
            }
        }
        Self { values }
    }

    /// 🧲️ The position in `image` where this patch reappears, searched from `start`. `None` when the window holds no
    /// gradient, the solution moves farther than `reach` pixels, shears beyond an area ratio of `0.3..3`, or correlates
    /// below `0.8` with the patch; the caller then keeps `start`.
    pub fn align(&self, image: &ImageGray, start: [f32; 2], reach: f32) -> Option<[f32; 2]> {
        let origin = [f64::from(start[0]), f64::from(start[1])];
        let mut parameters = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0];
        for _ in 0..ALIGNMENT_ITERATIONS {
            let mut hessian = [[0.0f64; PARAMETERS]; PARAMETERS];
            let mut gradient = [0.0f64; PARAMETERS];
            for (index, reference) in self.values.iter().enumerate() {
                let [dx, dy] = offset(index);
                let [x, y] = warp(&parameters, origin, dx, dy);
                let gx = bilinear(image, x + 0.5, y) - bilinear(image, x - 0.5, y);
                let gy = bilinear(image, x, y + 0.5) - bilinear(image, x, y - 0.5);
                let reference = f64::from(*reference);
                let jacobian = [gx * dx, gx * dy, gy * dx, gy * dy, gx, gy, -reference, -1.0];
                let residual = bilinear(image, x, y) - parameters[6] * reference - parameters[7];
                for row in 0..PARAMETERS {
                    gradient[row] -= jacobian[row] * residual;
                    for column in row..PARAMETERS {
                        hessian[row][column] += jacobian[row] * jacobian[column];
                    }
                }
            }
            for (index, row) in hessian.iter_mut().enumerate() {
                row[index] += 1e-3 * row[index] + 1e-6;
            }
            let step = solve_upper(hessian, gradient)?;
            for (parameter, change) in parameters.iter_mut().zip(step) {
                *parameter += change;
            }
            if !(parameters[4].hypot(parameters[5]) <= f64::from(reach)) {
                return None;
            }
            if step[4].hypot(step[5]) < ALIGNMENT_STEP_TOLERANCE {
                break;
            }
        }
        let area = parameters[0] * parameters[3] - parameters[1] * parameters[2];
        (area > 0.3 && area < 3.0 && self.correlation(image, &parameters, origin) >= ALIGNMENT_MINIMUM_CORRELATION).then(|| [(origin[0] + parameters[4]) as f32, (origin[1] + parameters[5]) as f32])
    }

    fn correlation(&self, image: &ImageGray, parameters: &[f64; PARAMETERS], origin: [f64; 2]) -> f64 {
        let count = self.values.len() as f64;
        let (mut a, mut b, mut aa, mut bb, mut ab) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (index, reference) in self.values.iter().enumerate() {
            let [dx, dy] = offset(index);
            let [x, y] = warp(parameters, origin, dx, dy);
            let (reference, value) = (f64::from(*reference), bilinear(image, x, y));
            a += reference;
            b += value;
            aa += reference * reference;
            bb += value * value;
            ab += reference * value;
        }
        (ab - a * b / count) / ((aa - a * a / count) * (bb - b * b / count)).sqrt()
    }
}

fn offset(index: usize) -> [f64; 2] {
    let side = (2 * ALIGNMENT_RADIUS + 1) as usize;
    [(index % side) as f64 - f64::from(ALIGNMENT_RADIUS), (index / side) as f64 - f64::from(ALIGNMENT_RADIUS)]
}

fn warp(parameters: &[f64; PARAMETERS], origin: [f64; 2], dx: f64, dy: f64) -> [f64; 2] {
    [origin[0] + parameters[0] * dx + parameters[1] * dy + parameters[4], origin[1] + parameters[2] * dx + parameters[3] * dy + parameters[5]]
}

fn bilinear(image: &ImageGray, x: f64, y: f64) -> f64 {
    let (width, height) = (image.width as usize, image.height as usize);
    let (x, y) = (x.clamp(0.0, (width - 1) as f64), y.clamp(0.0, (height - 1) as f64));
    let (x0, y0) = ((x as usize).min(width.saturating_sub(2)), (y as usize).min(height.saturating_sub(2)));
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (ax, ay) = (x - x0 as f64, y - y0 as f64);
    let at = |column: usize, row: usize| f64::from(image.data[row * width + column]);
    (at(x0, y0) * (1.0 - ax) + at(x1, y0) * ax) * (1.0 - ay) + (at(x0, y1) * (1.0 - ax) + at(x1, y1) * ax) * ay
}

fn solve_upper(mut matrix: [[f64; PARAMETERS]; PARAMETERS], mut right: [f64; PARAMETERS]) -> Option<[f64; PARAMETERS]> {
    for pivot in 0..PARAMETERS {
        if !(matrix[pivot][pivot] > 1e-9) {
            return None;
        }
        for row in pivot + 1..PARAMETERS {
            let factor = matrix[pivot][row] / matrix[pivot][pivot];
            for column in row..PARAMETERS {
                matrix[row][column] -= factor * matrix[pivot][column];
            }
            right[row] -= factor * right[pivot];
        }
    }
    let mut solution = [0.0; PARAMETERS];
    for row in (0..PARAMETERS).rev() {
        let known: f64 = (row + 1..PARAMETERS).map(|column| matrix[row][column] * solution[column]).sum();
        solution[row] = (right[row] - known) / matrix[row][row];
    }
    Some(solution)
}
// #endregion 🔖️PatchAlignment
