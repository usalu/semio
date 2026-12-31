//! 🧷️ Capture priors of single frames: known camera poses, measured depth and masks, in the terms of the host, their
//! checks and the alignment of a solved model to known poses. See [`super`].

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_dense::editor::remodeling::engine::dense as remodeling_dense;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{umeyama, Quatd, Se3, Sim3, So3};

/// 🎯️ A known camera pose of one frame: the centre in the world and the camera-to-world rotation, camera axes x right,
/// y down, z forward.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct PosePrior {
    pub centre: [f64; 3],
    pub rotation_wxyz: Option<[f64; 4]>,
    pub centre_fixed: bool,
    pub rotation_fixed: bool,
    pub centre_sigma: Option<f64>,
    pub rotation_sigma_deg: Option<f64>,
}

/// 📏️ Measured depth of one frame: z-depth along the optical axis in world units, row-major, `0` for unknown, over the
/// field of view of the picture at any resolution.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct DepthPrior {
    pub width: u32,
    pub height: u32,
    pub depth: Vec<f32>,
    pub confidence: Option<Vec<u8>>,
}

/// 🎭️ Which pixels of one frame take part: `0` ignores, over the field of view of the picture at any resolution.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct FrameMask {
    pub width: u32,
    pub height: u32,
    pub keep: Vec<u8>,
}

/// 🧷️ Everything known about one frame beside its picture.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct FramePriors {
    pub pose: Option<PosePrior>,
    pub depth: Option<DepthPrior>,
    pub mask: Option<FrameMask>,
}

/// ⚠️ Why priors of a frame were refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorError {
    UnknownFrame,
    Size,
    NotFinite,
    Started,
}

/// 📐️ The pixel of a `width`×`height` grid that covers the point `at`, given in pixels of a picture of `picture` size.
fn covering(at: [f64; 2], picture: (u32, u32), width: u32, height: u32) -> Option<usize> {
    let column = ((at[0] + 0.5) * f64::from(width) / f64::from(picture.0)).floor();
    let row = ((at[1] + 0.5) * f64::from(height) / f64::from(picture.1)).floor();
    (column >= 0.0 && row >= 0.0 && column < f64::from(width) && row < f64::from(height)).then(|| row as usize * width as usize + column as usize)
}

impl FramePriors {
    /// ✅️ Refuses sizes that do not match their buffers and values no stage could use.
    pub fn validate(&self) -> Result<(), PriorError> {
        let pixels = |width: u32, height: u32| (width as usize).checked_mul(height as usize).filter(|&count| count > 0).ok_or(PriorError::Size);
        if let Some(pose) = &self.pose {
            if pose.centre.iter().chain(pose.rotation_wxyz.iter().flatten()).any(|value| !value.is_finite()) {
                return Err(PriorError::NotFinite);
            }
            if pose.rotation_wxyz.is_some_and(|q| q.iter().map(|value| value * value).sum::<f64>() < 1e-12) {
                return Err(PriorError::NotFinite);
            }
        }
        if let Some(depth) = &self.depth {
            let count = pixels(depth.width, depth.height)?;
            if depth.depth.len() != count || depth.confidence.as_ref().is_some_and(|confidence| confidence.len() != count) {
                return Err(PriorError::Size);
            }
        }
        if let Some(mask) = &self.mask {
            if mask.keep.len() != pixels(mask.width, mask.height)? {
                return Err(PriorError::Size);
            }
        }
        Ok(())
    }
}

impl FrameMask {
    /// 🎭️ Whether the point `at` of a picture of `picture` size takes part.
    pub fn keeps(&self, at: [f64; 2], picture: (u32, u32)) -> bool {
        covering(at, picture, self.width, self.height).is_some_and(|index| self.keep[index] != 0)
    }
}

impl PosePrior {
    /// 🎥️ The world-to-camera pose, when the rotation is known.
    pub fn camera_pose(&self) -> Option<remodeling_camera::CameraPose> {
        let [w, x, y, z] = self.rotation_wxyz?;
        let rotation = So3::from_quat(Quatd { w, x, y, z }).inverse();
        let translation = rotation.act(self.centre).map(|value| -value);
        Some(remodeling_camera::CameraPose(Se3 { r: rotation, t: translation }))
    }
}

impl DepthPrior {
    /// 📏️ The measured depth at the point `at` of a picture of `picture` size.
    pub fn at(&self, at: [f64; 2], picture: (u32, u32)) -> Option<f64> {
        let index = covering(at, picture, self.width, self.height)?;
        let depth = self.depth[index];
        (depth.is_finite() && depth > 0.0 && self.confidence.as_ref().is_none_or(|confidence| confidence[index] > 0)).then(|| f64::from(depth))
    }

    /// 🌫️ One row of the depth map that stands in for stereo: the measured depth times `scale` (world to reconstruction
    /// units) at every pixel of `map`, with the surface normal of its neighbours, facing the camera.
    pub fn fill_row(&self, map: &mut remodeling_dense::DepthMap, intrinsics: &remodeling_camera::Intrinsics, scale: f64, mask: Option<&FrameMask>, row: u32) {
        let picture = (map.width, map.height);
        let point = |x: u32, y: u32| {
            let at = [f64::from(x), f64::from(y)];
            let depth = self.at(at, picture)? * scale;
            Some(intrinsics.unproject_ray(at).map(|value| value * depth))
        };
        for x in 0..map.width {
            let at = [f64::from(x), f64::from(row)];
            if mask.is_some_and(|mask| !mask.keeps(at, picture)) {
                continue;
            }
            let Some(centre) = point(x, row) else { continue };
            let along = |before: Option<[f64; 3]>, after: Option<[f64; 3]>| {
                let near = |other: Option<[f64; 3]>| other.filter(|other| (other[2] - centre[2]).abs() < 0.05 * centre[2]);
                let (before, after) = (near(before), near(after));
                (before.is_some() || after.is_some()).then(|| {
                    let (from, to) = (before.unwrap_or(centre), after.unwrap_or(centre));
                    [to[0] - from[0], to[1] - from[1], to[2] - from[2]]
                })
            };
            let right = along(x.checked_sub(1).and_then(|x| point(x, row)), point(x + 1, row));
            let down = along(row.checked_sub(1).and_then(|y| point(x, y)), point(x, row + 1));
            let towards = centre.map(|value| -value);
            let normal = match (right, down) {
                (Some(a), Some(b)) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
                _ => towards,
            };
            let length = normal.iter().map(|value| value * value).sum::<f64>().sqrt();
            let sign = if (0..3).map(|k| normal[k] * towards[k]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
            if length <= 0.0 {
                continue;
            }
            let index = (row * map.width + x) as usize;
            let confidence = covering(at, picture, self.width, self.height).and_then(|source| self.confidence.as_ref().map(|confidence| confidence[source]));
            map.depth[index] = centre[2] as f32;
            map.normal[index] = remodeling_dense::pack_normal(normal.map(|value| (sign * value / length) as f32));
            map.confidence[index] = confidence.unwrap_or(u8::MAX);
        }
    }
}

/// 🎯️ Fewest posed frames that define the world by their camera centres.
const ALIGNMENT_MINIMUM_CAMERAS: usize = 3;

/// 📏️ Tolerance of a camera centre without a given uncertainty, as a share of the spread of the known centres.
const CENTRE_TOLERANCE_SHARE: f64 = 0.02;

/// 🎯️ Fewest posed cameras aligned by consensus; fewer are fitted all together.
const ALIGNMENT_ROBUST_CAMERAS: usize = 6;

/// 🎯️ The similarity that maps the solved cameras into the world of their pose priors: by their centres where those span a
/// plane, else by the given rotations and the spread of the centres; `None` where the priors do not determine it.
/// <https://web.stanford.edu/class/cs273/refs/umeyama.pdf>
pub fn prior_alignment(posed: &[(remodeling_camera::CameraPose, PosePrior)]) -> Option<Sim3> {
    if posed.len() < 2 {
        return None;
    }
    let source: Vec<[f64; 3]> = posed.iter().map(|(pose, _)| pose.0.inverse().act([0.0; 3])).collect();
    let target: Vec<[f64; 3]> = posed.iter().map(|(_, prior)| prior.centre).collect();
    let mean = |points: &[[f64; 3]]| -> [f64; 3] { std::array::from_fn(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / points.len() as f64) };
    let (source_mean, target_mean) = (mean(&source), mean(&target));
    let offsets = |points: &[[f64; 3]], centre: [f64; 3]| -> Vec<[f64; 3]> { points.iter().map(|point| std::array::from_fn(|axis| point[axis] - centre[axis])).collect() };
    let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let square = |offsets: &[[f64; 3]]| offsets.iter().map(|offset| dot(offset, offset)).sum::<f64>();
    let (from, to) = (offsets(&source, source_mean), offsets(&target, target_mean));
    let (from_square, to_square) = (square(&from), square(&to));
    if !(from_square > 0.0 && to_square > 0.0) {
        return None;
    }
    let spread = (to_square / posed.len() as f64).sqrt();
    let farthest = *to.iter().max_by(|a, b| dot(a, a).total_cmp(&dot(b, b)))?;
    let across = to.iter().map(|offset| (dot(offset, offset) - dot(offset, &farthest).powi(2) / dot(&farthest, &farthest)).max(0.0).sqrt()).fold(0.0, f64::max);
    let spanning = posed.len() >= ALIGNMENT_MINIMUM_CAMERAS && across > CENTRE_TOLERANCE_SHARE * spread;
    let by_centres = if !spanning {
        None
    } else if posed.len() >= ALIGNMENT_ROBUST_CAMERAS {
        let tolerances = posed.iter().map(|(_, prior)| prior.centre_sigma.map_or(CENTRE_TOLERANCE_SHARE * spread, |sigma| 3.0 * sigma)).collect();
        let mut search = semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::SimilaritySearch::new(source.clone(), target.clone(), tolerances);
        while !search.advance() {}
        search.finish().map(|(similarity, _)| similarity)
    } else {
        umeyama(&source, &target, true)
    };
    by_centres.or_else(|| {
        let turns: Vec<So3> = posed.iter().filter_map(|(pose, prior)| Some(prior.camera_pose()?.0.r.inverse().semio_compose_rs(&pose.0.r))).collect();
        let mut sum = *turns.first()?;
        for turn in &turns[1..] {
            for column in 0..3 {
                for row in 0..3 {
                    sum.0.cols[column][row] += turn.0.cols[column][row];
                }
            }
        }
        let rotation = So3::project_to_so3(&sum.0);
        let scale = (to_square / from_square).sqrt();
        let turned = rotation.act(source_mean);
        Some(Sim3 { s: scale, r: rotation, t: std::array::from_fn(|axis| target_mean[axis] - scale * turned[axis]) })
    })
}

