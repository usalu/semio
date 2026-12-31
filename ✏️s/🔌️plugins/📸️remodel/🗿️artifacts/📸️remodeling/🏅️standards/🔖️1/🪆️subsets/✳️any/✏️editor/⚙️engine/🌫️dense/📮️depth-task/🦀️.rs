//! 📮️ One view's depth map as a self-contained task: its bytes go to a helper, which answers with the map's bytes. Built
//! as a core module of its own with `--cfg semio_offload_helper`, this crate is such a helper of the host's `offload` imports.
//! <https://html.spec.whatwg.org/multipage/workers.html#dedicated-workers-and-the-worker-interface>

use super::*;
use semio_s_artifact_remodel_remodeling_algebra::standards::v1::subsets::any::schema::algebra_internals::Mat3d;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, So3};

/// 🏷️ The task name a host routes to [`run_depth_task`].
pub const DEPTH_TASK: &str = "depth-map";

/// 📷️ A view dense stereo matches against: its luma, pose and calibration.
pub type DepthView = (remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics);

fn put_image(into: &mut Vec<u8>, image: &remodeling_image::ImageGray) {
    into.extend(image.width.to_le_bytes());
    into.extend(image.height.to_le_bytes());
    into.extend(image.data.iter().flat_map(|value| value.to_le_bytes()));
}

fn put_camera(into: &mut Vec<u8>, pose: &remodeling_camera::CameraPose, intrinsics: &remodeling_camera::Intrinsics) {
    let (kind, lens) = match intrinsics.distortion {
        remodeling_camera::Distortion::None => (0u8, [0.0; 5]),
        remodeling_camera::Distortion::BrownConrady { k1, k2, k3, p1, p2 } => (1, [k1, k2, k3, p1, p2]),
        remodeling_camera::Distortion::FisheyeEquidistant { k1, k2, k3, k4 } => (2, [k1, k2, k3, k4, 0.0]),
    };
    let pinhole = [intrinsics.fx, intrinsics.fy, intrinsics.cx, intrinsics.cy, intrinsics.skew];
    let values = pose.0.r.0.cols.iter().flatten().chain(&pose.0.t).chain(&pinhole).chain(&lens);
    into.extend(values.flat_map(|value| value.to_le_bytes()));
    into.push(kind);
}

/// 📤️ The task of the view `reference` seen by `camera` against `sources` under `config`.
pub fn encode_depth_task(reference: &remodeling_image::ImageGray, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), sources: &[DepthView], config: &PatchMatchConfig) -> Vec<u8> {
    let pixels = sources.iter().map(|source| source.0.data.len()).sum::<usize>() + reference.data.len();
    let mut into = Vec::with_capacity(pixels * 4 + (sources.len() + 1) * 200 + 64);
    put_image(&mut into, reference);
    put_camera(&mut into, &camera.0, &camera.1);
    into.extend((sources.len() as u32).to_le_bytes());
    for (image, pose, intrinsics) in sources {
        put_image(&mut into, image);
        put_camera(&mut into, pose, intrinsics);
    }
    into.extend(config.window_radius.to_le_bytes());
    into.extend(config.iterations.to_le_bytes());
    into.extend(config.depth_min.to_le_bytes());
    into.extend(config.depth_max.to_le_bytes());
    into.extend(config.seed.to_le_bytes());
    into.extend((config.best_k as u64).to_le_bytes());
    into.push(u8::from(config.confidence_floor.is_some()));
    into.extend(config.confidence_floor.unwrap_or(0.0).to_le_bytes());
    into
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.try_into().ok()
    }

    fn word(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn long(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn single(&mut self) -> Option<f32> {
        self.array().map(f32::from_le_bytes)
    }

    fn double(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }

    fn singles(&mut self, count: usize) -> Option<Vec<f32>> {
        Some(self.bytes(count.checked_mul(4)?)?.chunks_exact(4).map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])).collect())
    }

    fn image(&mut self) -> Option<remodeling_image::ImageGray> {
        let (width, height) = (self.word()?, self.word()?);
        let data = self.singles((width as usize).checked_mul(height as usize)?)?;
        Some(remodeling_image::ImageGray { width, height, data })
    }

    fn camera(&mut self) -> Option<(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)> {
        let mut values = [0.0f64; 22];
        for value in &mut values {
            *value = self.double()?;
        }
        let [a, b, c, d, e, f, g, h, i, x, y, z, fx, fy, cx, cy, skew, k1, k2, k3, k4, k5] = values;
        let distortion = match self.array::<1>()?[0] {
            0 => remodeling_camera::Distortion::None,
            1 => remodeling_camera::Distortion::BrownConrady { k1, k2, k3, p1: k4, p2: k5 },
            _ => remodeling_camera::Distortion::FisheyeEquidistant { k1, k2, k3, k4 },
        };
        let pose = remodeling_camera::CameraPose(Se3 { r: So3(Mat3d { cols: [[a, b, c], [d, e, f], [g, h, i]] }), t: [x, y, z] });
        Some((pose, remodeling_camera::Intrinsics { fx, fy, cx, cy, skew, distortion }))
    }
}

fn answer(task: &[u8]) -> Option<DepthMap> {
    let mut reader = Reader(task);
    let reference = reader.image()?;
    let camera = reader.camera()?;
    let mut sources = Vec::new();
    for _ in 0..reader.word()?.min(64) {
        let image = reader.image()?;
        let (pose, intrinsics) = reader.camera()?;
        sources.push((image, pose, intrinsics));
    }
    let config = PatchMatchConfig {
        window_radius: reader.word()? as i32,
        iterations: reader.word()?,
        depth_min: reader.single()?,
        depth_max: reader.single()?,
        seed: reader.long()?,
        best_k: usize::try_from(reader.long()?).unwrap_or(usize::MAX),
        confidence_floor: {
            let stated = reader.array::<1>()?[0] != 0;
            let floor = reader.single()?;
            stated.then_some(floor)
        },
    };
    let mut preparation = PatchMatchPreparation::new(reference.width, reference.height);
    while !preparation.advance(&reference, &camera, &sources, &config, 4_096) {}
    preparation.finish()
}

/// ⚙️ Computes the depth map of an [`encode_depth_task`] task; empty for bytes that are no task.
pub fn run_depth_task(task: &[u8]) -> Vec<u8> {
    let Some(map) = answer(task) else { return Vec::new() };
    let mut into = Vec::with_capacity(map.depth.len() * 8 + 8);
    into.extend(map.width.to_le_bytes());
    into.extend(map.height.to_le_bytes());
    into.extend(map.depth.iter().flat_map(|value| value.to_le_bytes()));
    into.extend(map.normal.iter().flatten().map(|value| *value as u8));
    into.extend(&map.confidence);
    into
}

/// 📥️ The depth map a [`run_depth_task`] answer holds; `None` for a failed or foreign answer.
pub fn decode_depth_map(answer: &[u8]) -> Option<DepthMap> {
    let mut reader = Reader(answer);
    let (width, height) = (reader.word()?, reader.word()?);
    let pixels = (width as usize).checked_mul(height as usize)?;
    let depth = reader.singles(pixels)?;
    let normal = reader.bytes(pixels.checked_mul(3)?)?.chunks_exact(3).map(|bytes| [bytes[0] as i8, bytes[1] as i8, bytes[2] as i8]).collect();
    let confidence = reader.bytes(pixels)?.to_vec();
    reader.0.is_empty().then_some(DepthMap { width, height, depth, normal, confidence })
}

/// 🧵️ The exports of a helper module: the host reserves a buffer, writes the task name followed by the task into it, runs
/// it and reads the answer at the returned `pointer << 32 | length`.
#[cfg(semio_offload_helper)]
mod helper {
    use std::cell::RefCell;

    thread_local! {
        static TASK: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static ANSWER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn offload_reserve(len: u32) -> u32 {
        TASK.with_borrow_mut(|task| {
            *task = vec![0; len as usize];
            task.as_mut_ptr() as u32
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn offload_run(name: u32) -> u64 {
        let task = TASK.take();
        let answer = match task.split_at_checked(name as usize) {
            Some((name, task)) if name == super::DEPTH_TASK.as_bytes() => super::run_depth_task(task),
            _ => Vec::new(),
        };
        ANSWER.with_borrow_mut(|held| {
            *held = answer;
            ((held.as_ptr() as u64) << 32) | held.len() as u64
        })
    }
}
