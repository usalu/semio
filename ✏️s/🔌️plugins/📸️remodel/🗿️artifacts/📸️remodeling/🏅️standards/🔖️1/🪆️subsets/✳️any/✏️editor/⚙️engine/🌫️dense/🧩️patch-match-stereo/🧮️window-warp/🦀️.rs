//! 🧮️ The innermost loop of dense matching: the source samples of one window under one plane hypothesis, four at a time on
//! `simd128` targets and one at a time elsewhere, with identical results. Free of dependencies so it compiles on its own.
//! <https://doc.rust-lang.org/core/arch/wasm32/index.html>

/// 🖼️ A row-major single-channel source image.
#[derive(Clone, Copy)]
pub struct Raster<'a> {
    pub data: &'a [f32],
    pub width: u32,
    pub height: u32,
}

/// 🔎️ A Brown-Conrady lens with its pinhole calibration.
#[derive(Clone, Copy)]
pub struct BrownLens {
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
    pub skew: f32,
    pub k1: f32,
    pub k2: f32,
    pub k3: f32,
    pub p1: f32,
    pub p2: f32,
}

impl BrownLens {
    /// 🎯️ The pixel of the normalised point `(x, y)`.
    #[inline(always)]
    pub fn project(&self, x: f32, y: f32) -> [f32; 2] {
        let r2 = x * x + y * y;
        let radial = 1.0 + self.k1 * r2 + self.k2 * r2 * r2 + self.k3 * r2 * r2 * r2;
        let dx = 2.0 * self.p1 * x * y + self.p2 * (r2 + 2.0 * x * x);
        let dy = self.p1 * (r2 + 2.0 * y * y) + 2.0 * self.p2 * x * y;
        let (xd, yd) = (x * radial + dx, y * radial + dy);
        [self.fx * xd + self.skew * yd + self.cx, self.fy * yd + self.cy]
    }
}

/// 🪟️ The reference side of one window: the ray table, the window's steps through it, its centre, and the hypothesis as
/// the plane `normal · X = offset` with the matrix carrying a reference ray into the source. Single precision throughout,
/// so four lanes hold four samples.
pub struct Cast<'a> {
    pub rays: &'a [[f32; 2]],
    pub steps: &'a [isize],
    pub center: isize,
    pub normal: [f32; 3],
    pub offset: f32,
    pub rows: [[f32; 3]; 3],
}

impl Cast<'_> {
    /// 📍️ Where the ray at `step` lands before any lens; `None` when it misses the plane in front of the reference camera
    /// (`offset / (normal · ray) > 1e-6`) or lies behind the source camera.
    #[inline(always)]
    fn carry(&self, step: isize) -> Option<[f32; 2]> {
        let [x, y] = self.rays[(self.center + step) as usize];
        let denom = self.normal[0] * x + self.normal[1] * y + self.normal[2];
        if !(denom.abs() >= 1e-9 && self.offset * denom > 1e-6 * denom * denom) {
            return None;
        }
        let rows = &self.rows;
        let depth = rows[2][0] * x + rows[2][1] * y + rows[2][2];
        if depth <= 0.0 {
            return None;
        }
        let inverse = 1.0 / depth;
        Some([(rows[0][0] * x + rows[0][1] * y + rows[0][2]) * inverse, (rows[1][0] * x + rows[1][1] * y + rows[1][2]) * inverse])
    }
}

/// 📐️ Bilinear sample with coordinates clamped to the border; the law of `ImageGray::sample`.
#[inline(always)]
pub fn bilinear(image: Raster<'_>, x: f32, y: f32) -> f32 {
    if image.width == 0 || image.height == 0 {
        return 0.0;
    }
    let xf = x.clamp(0.0, (image.width - 1) as f32);
    let yf = y.clamp(0.0, (image.height - 1) as f32);
    let (x0, y0) = (xf as u32, yf as u32);
    let (fx, fy) = (xf - x0 as f32, yf - y0 as f32);
    let [v00, v10, v01, v11] = quad(image, x0, y0);
    let top = v00 * (1.0 - fx) + v10 * fx;
    let bottom = v01 * (1.0 - fx) + v11 * fx;
    top * (1.0 - fy) + bottom * fy
}

/// 🔲️ The four pixels around a sample whose upper left is `(x0, y0)`, the border repeating itself.
#[inline(always)]
fn quad(image: Raster<'_>, x0: u32, y0: u32) -> [f32; 4] {
    let width = image.width as usize;
    let at = y0 as usize * width + x0 as usize;
    let right = usize::from(x0 + 1 < image.width);
    let below = if y0 + 1 < image.height { width } else { 0 };
    let cell = &image.data[at..=at + below + right];
    [cell[0], cell[right], cell[below], cell[below + right]]
}

/// 🐌️ One sample at a time; `None` as soon as one ray fails.
#[inline(always)]
pub fn sample_scalar(cast: &Cast<'_>, image: Raster<'_>, values: &mut [f32], lens: impl Fn(f32, f32) -> Option<[f32; 2]>) -> Option<()> {
    for (value, &step) in values.iter_mut().zip(cast.steps) {
        let [x, y] = cast.carry(step)?;
        let [u, v] = lens(x, y)?;
        *value = bilinear(image, u, v);
    }
    Some(())
}

/// 🚀️ [`sample_scalar`] with a pinhole or a Brown-Conrady lens, four samples at a time.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub fn sample_lanes(cast: &Cast<'_>, image: Raster<'_>, values: &mut [f32], lens: Option<&BrownLens>) -> Option<()> {
    use core::arch::wasm32::*;
    let tail = |from: usize, values: &mut [f32]| {
        let rest = Cast { steps: &cast.steps[from..], ..*cast };
        sample_scalar(&rest, image, &mut values[from..], |x, y| Some(lens.map_or([x, y], |lens| lens.project(x, y))))
    };
    let count = cast.steps.len().min(values.len());
    if image.width == 0 || image.height == 0 {
        return tail(0, values);
    }
    let splat = |value: f32| f32x4_splat(value);
    let [normal_x, normal_y, normal_z] = cast.normal.map(splat);
    let rows = cast.rows.map(|row| row.map(splat));
    let row = |index: usize, x: v128, y: v128| f32x4_add(f32x4_add(f32x4_mul(rows[index][0], x), f32x4_mul(rows[index][1], y)), rows[index][2]);
    let carry = |steps: &[isize]| -> Option<[v128; 2]> {
        let at = |lane: usize| cast.rays[(cast.center + steps[lane]) as usize];
        let (a, b, c, d) = (at(0), at(1), at(2), at(3));
        let (x, y) = (f32x4(a[0], b[0], c[0], d[0]), f32x4(a[1], b[1], c[1], d[1]));
        let denom = f32x4_add(f32x4_add(f32x4_mul(normal_x, x), f32x4_mul(normal_y, y)), normal_z);
        let meets = v128_and(f32x4_ge(f32x4_abs(denom), splat(1e-9)), f32x4_gt(f32x4_mul(splat(cast.offset), denom), f32x4_mul(f32x4_mul(splat(1e-6), denom), denom)));
        let depth = row(2, x, y);
        if !i32x4_all_true(v128_andnot(meets, f32x4_le(depth, splat(0.0)))) {
            return None;
        }
        let inverse = f32x4_div(splat(1.0), depth);
        let (x, y) = (f32x4_mul(row(0, x, y), inverse), f32x4_mul(row(1, x, y), inverse));
        let Some(lens) = lens else { return Some([x, y]) };
        let two = splat(2.0);
        let r2 = f32x4_add(f32x4_mul(x, x), f32x4_mul(y, y));
        let mut radial = f32x4_add(splat(1.0), f32x4_mul(splat(lens.k1), r2));
        radial = f32x4_add(radial, f32x4_mul(f32x4_mul(splat(lens.k2), r2), r2));
        radial = f32x4_add(radial, f32x4_mul(f32x4_mul(f32x4_mul(splat(lens.k3), r2), r2), r2));
        let dx = f32x4_add(f32x4_mul(f32x4_mul(splat(2.0 * lens.p1), x), y), f32x4_mul(splat(lens.p2), f32x4_add(r2, f32x4_mul(f32x4_mul(two, x), x))));
        let dy = f32x4_add(f32x4_mul(splat(lens.p1), f32x4_add(r2, f32x4_mul(f32x4_mul(two, y), y))), f32x4_mul(f32x4_mul(splat(2.0 * lens.p2), x), y));
        let (xd, yd) = (f32x4_add(f32x4_mul(x, radial), dx), f32x4_add(f32x4_mul(y, radial), dy));
        Some([f32x4_add(f32x4_add(f32x4_mul(splat(lens.fx), xd), f32x4_mul(splat(lens.skew), yd)), splat(lens.cx)), f32x4_add(f32x4_mul(splat(lens.fy), yd), splat(lens.cy))])
    };
    let (limit_x, limit_y) = (f32x4_splat((image.width - 1) as f32), f32x4_splat((image.height - 1) as f32));
    let (zero, one) = (f32x4_splat(0.0), f32x4_splat(1.0));
    let whole = count - count % 4;
    for from in (0..whole).step_by(4) {
        let steps = &cast.steps[from..from + 4];
        let [u, v] = carry(steps)?;
        let xf = f32x4_min(f32x4_max(u, zero), limit_x);
        let yf = f32x4_min(f32x4_max(v, zero), limit_y);
        let (x0, y0) = (u32x4_trunc_sat_f32x4(xf), u32x4_trunc_sat_f32x4(yf));
        let (fx, fy) = (f32x4_sub(xf, f32x4_convert_u32x4(x0)), f32x4_sub(yf, f32x4_convert_u32x4(y0)));
        let a = quad(image, u32x4_extract_lane::<0>(x0), u32x4_extract_lane::<0>(y0));
        let b = quad(image, u32x4_extract_lane::<1>(x0), u32x4_extract_lane::<1>(y0));
        let c = quad(image, u32x4_extract_lane::<2>(x0), u32x4_extract_lane::<2>(y0));
        let d = quad(image, u32x4_extract_lane::<3>(x0), u32x4_extract_lane::<3>(y0));
        let corner = |index: usize| f32x4(a[index], b[index], c[index], d[index]);
        let keep = f32x4_sub(one, fx);
        let top = f32x4_add(f32x4_mul(corner(0), keep), f32x4_mul(corner(1), fx));
        let bottom = f32x4_add(f32x4_mul(corner(2), keep), f32x4_mul(corner(3), fx));
        let blended = f32x4_add(f32x4_mul(top, f32x4_sub(one, fy)), f32x4_mul(bottom, fy));
        let into = &mut values[from..from + 4];
        into[0] = f32x4_extract_lane::<0>(blended);
        into[1] = f32x4_extract_lane::<1>(blended);
        into[2] = f32x4_extract_lane::<2>(blended);
        into[3] = f32x4_extract_lane::<3>(blended);
    }
    tail(whole, values)
}

/// 🔀️ The window's samples under a pinhole or Brown-Conrady lens, by the fastest path of the target.
#[inline(always)]
pub fn sample_window(cast: &Cast<'_>, image: Raster<'_>, values: &mut [f32], lens: Option<&BrownLens>) -> Option<()> {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return sample_lanes(cast, image, values, lens);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    match lens {
        Some(lens) => sample_scalar(cast, image, values, |x, y| Some(lens.project(x, y))),
        None => sample_scalar(cast, image, values, |x, y| Some([x, y])),
    }
}
