//! 🖼️ Per-pixel ray casting of a scene through a lens, and what a real photo adds: exposure, white balance, vignetting,
//! motion blur, rolling shutter and sensor noise. See [`super`].

use super::camera_path::Camera;
use super::scene::{add, hash, normalize, scale, Scene, V};
use super::{number, remodeling_camera, remodeling_image, TAU};

/// 🧵️ Most render threads.
const RENDER_THREADS: usize = 12;

/// 🧵️ Runs `work` over every row of a raster on at most [`RENDER_THREADS`] threads.
pub(super) fn in_rows(data: &mut [u8], stride: usize, work: impl Fn(usize, &mut [u8]) + Sync) {
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get).min(RENDER_THREADS);
    let rows = std::sync::Mutex::new(data.chunks_mut(stride).enumerate());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let next = rows.lock().expect("row queue").next();
                let Some((y, row)) = next else { break };
                work(y, row);
            });
        }
    });
}

/// 🔭️ The lens of a capture: pixel coordinates to camera rays, sampled on the pixel corners once per capture.
pub(super) struct Lens {
    pub(super) intrinsics: remodeling_camera::Intrinsics,
    width: usize,
    height: usize,
    corners: Vec<[f64; 2]>,
}

impl Lens {
    pub(super) fn new(intrinsics: remodeling_camera::Intrinsics, width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        let corners = if matches!(intrinsics.distortion, remodeling_camera::Distortion::None) {
            Vec::new()
        } else {
            (0..(width + 1) * (height + 1))
                .map(|index| {
                    let ray = intrinsics.unproject_ray([(index % (width + 1)) as f64, (index / (width + 1)) as f64]);
                    [ray[0], ray[1]]
                })
                .collect()
        };
        Self { intrinsics, width, height, corners }
    }

    /// 🎯️ The camera-space ray through the continuous pixel coordinate `(u, v)`, counted from the image corner.
    pub(super) fn ray(&self, u: f64, v: f64) -> V {
        if self.corners.is_empty() {
            return [(u - self.intrinsics.cx) / self.intrinsics.fx, (v - self.intrinsics.cy) / self.intrinsics.fy, 1.0];
        }
        let (x, y) = ((u.floor() as usize).min(self.width - 1), (v.floor() as usize).min(self.height - 1));
        let (fx, fy) = (u - x as f64, v - y as f64);
        let at = |dx: usize, dy: usize| self.corners[(y + dy) * (self.width + 1) + x + dx];
        let mixed: [f64; 2] = std::array::from_fn(|k| (at(0, 0)[k] * (1.0 - fx) + at(1, 0)[k] * fx) * (1.0 - fy) + (at(0, 1)[k] * (1.0 - fx) + at(1, 1)[k] * fx) * fy);
        [mixed[0], mixed[1], 1.0]
    }
}

/// 📸️ Renders `scene` with `samples` rays per pixel; `camera` gives the pose of each row, so a rolling shutter shears.
pub(super) fn render(scene: &Scene, lens: &Lens, camera: impl Fn(usize) -> Camera + Sync, samples: usize) -> remodeling_image::ImageRgba8 {
    let mut image = remodeling_image::ImageRgba8::new(lens.width as u32, lens.height as u32);
    let offsets: &[[f64; 2]] = match samples {
        1 => &[[0.5, 0.5]],
        2 => &[[0.28, 0.28], [0.72, 0.72]],
        _ => &[[0.375, 0.125], [0.875, 0.375], [0.125, 0.625], [0.625, 0.875]],
    };
    in_rows(&mut image.data, lens.width * 4, |y, row| {
        let pose = camera(y);
        for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
            let mut sum = [0.0; 3];
            for offset in offsets {
                let ray = lens.ray(x as f64 + offset[0], y as f64 + offset[1]);
                sum = add(sum, scene.radiance(pose.centre, normalize(pose.to_world_direction(ray))));
            }
            let colour = scale(sum, 1.0 / offsets.len() as f64);
            for c in 0..3 {
                pixel[c] = colour[c].round().clamp(0.0, 255.0) as u8;
            }
            pixel[3] = 255;
        }
    });
    image
}

/// ✨️ What happens between the lens and the stored file.
#[derive(Clone, Copy, Debug)]
pub(super) struct Effects {
    pub(super) exposure_stops: f64,
    pub(super) white_balance: f64,
    pub(super) vignetting: f64,
    pub(super) noise: f64,
    pub(super) blur_share: f64,
    pub(super) blur_pixels: f64,
    pub(super) jpeg_quality: u8,
}

impl Effects {
    pub(super) fn parse(value: &serde_json::Value) -> Self {
        Self {
            exposure_stops: number(value, "exposureStops", 0.0),
            white_balance: number(value, "whiteBalance", 0.0),
            vignetting: number(value, "vignetting", 0.0),
            noise: number(value, "noise", 1.0),
            blur_share: number(value, "motionBlurShare", 0.0),
            blur_pixels: number(value, "motionBlurPixels", 0.0),
            jpeg_quality: number(value, "jpegQuality", 92.0) as u8,
        }
    }

    /// 〰️ The blur of photo `index` as a pixel displacement; every `1 / blur_share`th photo is shaken.
    pub(super) fn shake(&self, seed: u64, index: usize, pixel_scale: f64) -> [f64; 2] {
        let every = if self.blur_share > 0.0 { (1.0 / self.blur_share).round().max(1.0) as usize } else { 0 };
        if every == 0 || index % every != every - 1 {
            return [0.0; 2];
        }
        let angle = TAU * hash(seed, index as i64, 21, 0);
        let reach = self.blur_pixels * pixel_scale * (0.6 + 0.4 * hash(seed, index as i64, 22, 0));
        [reach * angle.cos(), reach * angle.sin()]
    }
}

/// 🌬️ Averages every pixel along `motion`, as a camera moving during the exposure does.
pub(super) fn blur(image: &remodeling_image::ImageRgba8, motion: [f64; 2]) -> remodeling_image::ImageRgba8 {
    let taps = motion[0].hypot(motion[1]).ceil() as usize + 1;
    if taps < 2 {
        return image.clone();
    }
    let (width, height) = (image.width as usize, image.height as usize);
    let mut out = remodeling_image::ImageRgba8::new(image.width, image.height);
    in_rows(&mut out.data, width * 4, |y, row| {
        for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
            let mut sum = [0u32; 3];
            for tap in 0..taps {
                let t = tap as f64 / (taps - 1) as f64 - 0.5;
                let sx = (x as f64 + t * motion[0]).round().clamp(0.0, (width - 1) as f64) as usize;
                let sy = (y as f64 + t * motion[1]).round().clamp(0.0, (height - 1) as f64) as usize;
                for c in 0..3 {
                    sum[c] += u32::from(image.data[(sy * width + sx) * 4 + c]);
                }
            }
            for c in 0..3 {
                pixel[c] = ((sum[c] + taps as u32 / 2) / taps as u32) as u8;
            }
            pixel[3] = 255;
        }
    });
    out
}

/// 🌾️ Exposure, white balance, vignetting and sensor noise of photo `index`, in place.
pub(super) fn develop(image: &mut remodeling_image::ImageRgba8, effects: &Effects, seed: u64, index: usize) {
    let phase = index as f64;
    let gain = 2f64.powf(effects.exposure_stops * (phase * 1.7 + 0.4).sin());
    let drift = effects.white_balance * (phase * 0.9 + 1.1).sin();
    let gains = [gain * (1.0 + drift), gain, gain * (1.0 - drift)];
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    let corner = (width * width + height * height) / 4.0;
    let stride = image.width as usize * 4;
    in_rows(&mut image.data, stride, |y, row| {
        for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
            let radius = ((x as f64 + 0.5 - width / 2.0).powi(2) + (y as f64 + 0.5 - height / 2.0).powi(2)) / corner;
            let falloff = 1.0 - effects.vignetting * radius;
            let (a, b) = (hash(seed, x as i64, y as i64, index as i64), hash(seed ^ 0xA5A5, x as i64, y as i64, index as i64));
            let grain = effects.noise * (a + b - 1.0) * 6f64.sqrt();
            for c in 0..3 {
                pixel[c] = (f64::from(pixel[c]) * gains[c] * falloff + grain).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
}
