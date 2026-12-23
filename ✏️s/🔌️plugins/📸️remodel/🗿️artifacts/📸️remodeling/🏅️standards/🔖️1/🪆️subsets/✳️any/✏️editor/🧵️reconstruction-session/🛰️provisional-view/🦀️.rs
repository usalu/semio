//! 🛰️ The sparse cloud, camera path and dense sample a running reconstruction publishes into the document. See [`super`].

use super::*;

/// 🔢️ Points and cameras one publication carries at most; larger sets are sampled evenly.
pub(super) const PROVISIONAL_POINTS_MAX: usize = 4_096;
pub(super) const PROVISIONAL_CAMERAS_MAX: usize = 256;

/// 🔢️ Dense publications one run makes at most; a longer dense stage publishes every few depth maps.
pub(super) const PROVISIONAL_DENSE_PUBLICATIONS_MAX: usize = 48;

/// 🛰️ What the run has triangulated and registered so far. A publication is due when the camera count has
/// doubled since the last one, and once more when the dense stage starts, so a run emits only a few.
#[derive(Default)]
pub(super) struct ProvisionalView {
    pub(super) cameras: BTreeMap<usize, CameraPosePreview>,
    pub(super) points: BTreeMap<usize, [f64; 3]>,
    due_at: usize,
    settled: bool,
}

impl ProvisionalView {
    pub(super) fn due(&mut self, dense: bool) -> bool {
        if self.cameras.len() < 2 || self.settled {
            return false;
        }
        if dense {
            self.settled = true;
            return true;
        }
        let due = self.cameras.len() >= self.due_at;
        if due {
            self.due_at = self.cameras.len() * 2;
        }
        due
    }

    /// 🌫️ Whether the depth map that makes `maps` of `views` finished ones is one to publish.
    pub(super) fn dense_due(maps: usize, views: usize) -> bool {
        maps == views || maps % views.div_ceil(PROVISIONAL_DENSE_PUBLICATIONS_MAX).max(1) == 0
    }

    pub(super) fn dense_mutation(points: &[[f64; 3]]) -> RemodelingMutation {
        let positions: Vec<f32> = points.iter().flat_map(|point| point.map(|coordinate| coordinate as f32)).collect();
        replace_dense(Some(DenseCloud { positions: Float32Buffer::from_f32_slice(&positions), colors: None, confidence: None, classification: None }))
    }

    pub(super) fn mutations(&self) -> [RemodelingMutation; 2] {
        let points: Vec<f32> = self.points.values().step_by(self.points.len().div_ceil(PROVISIONAL_POINTS_MAX).max(1)).flat_map(|point| point.map(|coordinate| coordinate as f32)).collect();
        let poses = self.cameras.values().step_by(self.cameras.len().div_ceil(PROVISIONAL_CAMERAS_MAX).max(1)).cloned().collect();
        [replace_sparse(Some(SparseCloud { points: Float32Buffer::from_f32_slice(&points), colors: None })), replace_trajectory(Some(CameraTrajectory { poses }))]
    }
}
