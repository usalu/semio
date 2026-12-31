//! 🛰️ The sparse cloud, camera path and dense sample a running reconstruction publishes into the document. See [`super`].

use super::*;

#[path = "📷️publication.rs"]
mod publication;
pub(super) use publication::PreviewPublication;
#[cfg(test)]
#[path = "🧪️publication.rs"]
mod publication_tests;

/// 🔢️ Points and cameras one publication carries at most; larger sets are sampled evenly.
pub(super) const PROVISIONAL_POINTS_MAX: usize = 4_096;
pub(super) const PROVISIONAL_CAMERAS_MAX: usize = 256;

/// 🔢️ Dense publications one run makes at most; a longer dense stage publishes every few depth maps.
pub(super) const PROVISIONAL_DENSE_PUBLICATIONS_MAX: usize = 48;

/// 📏️ Selects ordered samples across the complete source extent without an index allocation.
fn uniformly_sample<I: ExactSizeIterator>(values: I, limit: usize) -> impl Iterator<Item = I::Item> {
    let count = values.len();
    let take = count.min(limit);
    let intervals = take.saturating_sub(1);
    let (step, remainder) = if intervals == 0 { (0, 0) } else { ((count - 1) / intervals, (count - 1) % intervals) };
    let (mut emitted, mut next, mut fraction) = (0usize, 0usize, 0usize);
    values.enumerate().filter_map(move |(index, value)| {
        if emitted == take || index != next { return None; }
        emitted += 1;
        if emitted < take {
            next += step;
            if fraction >= intervals - remainder {
                fraction -= intervals - remainder;
                next += 1;
            } else {
                fraction += remainder;
            }
        }
        Some(value)
    })
}

/// 📷️ Numeric solver output held privately until its captured source is funded.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub(super) struct ProvisionalCamera { pub(super) entity: u64, pub(super) source_row: usize, pub(super) rotation_wxyz: [f32; 4], pub(super) translation: [f32; 3] }

/// 🧮️ One funded scan result; selected numeric poses have no owned source strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CameraSampleStep { Progress, Selected, Complete }

fn camera_source_identity(view: &ProvisionalView) -> usize { view.cameras.first_key_value().map_or(0, |(_, camera)| camera as *const ProvisionalCamera as usize) }

/// 🧭️ Walks the frozen provisional map one entry at a time and selects the same uniform sample.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct CameraSampleCursor {
    source: usize, count: usize, visited: usize, last: Option<usize>,
    take: usize, emitted: usize, target: usize, stride: usize, remainder: usize, fraction: usize,
}
impl CameraSampleCursor {
    pub(super) fn birth_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    pub(super) fn new(view: &ProvisionalView) -> Self {
        let count = view.cameras.len(); let take = count.min(PROVISIONAL_CAMERAS_MAX); let intervals = take.saturating_sub(1);
        let (stride, remainder) = if intervals == 0 { (0, 0) } else { ((count - 1) / intervals, (count - 1) % intervals) };
        Self { source: camera_source_identity(view), count, visited: 0, last: None, take, emitted: 0, target: 0, stride, remainder, fraction: 0 }
    }
    pub(super) fn demand(&self) -> semio_framework_value::RetirementDemand {
        if self.emitted == self.take { return Default::default(); }
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<ProvisionalCamera>>(), depth: 1, ..Default::default() }
    }
    pub(super) fn advance(&mut self, view: &ProvisionalView, output: &mut Option<ProvisionalCamera>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<(CameraSampleStep, RetainedCloneProgress)> {
        use std::ops::Bound::{Excluded, Unbounded};
        let before = effect.performed_boundary();
        let result = (|| {
            if self.source != camera_source_identity(view) || self.count != view.cameras.len() || output.is_some() { return Err(ValueError::invariant("provisional camera source changed")); }
            if self.emitted == self.take { return Ok((CameraSampleStep::Complete, RetainedCloneProgress::default())); }
            let entry = match self.last { Some(key) => view.cameras.range((Excluded(key), Unbounded)).next(), None => view.cameras.iter().next() }.ok_or_else(|| ValueError::invariant("provisional camera source ended early"))?;
            let d = self.demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok((CameraSampleStep::Progress, RetainedCloneProgress::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("provisional camera scan lost original work")); }
            self.last = Some(*entry.0); let selected = self.visited == self.target; self.visited += 1;
            if selected {
                *output = Some(*entry.1); self.emitted += 1;
                if self.emitted < self.take {
                    let intervals = self.take - 1; self.target += self.stride;
                    if self.fraction >= intervals - self.remainder { self.fraction -= intervals - self.remainder; self.target += 1; } else { self.fraction += self.remainder; }
                }
            }
            Ok((if selected { CameraSampleStep::Selected } else { CameraSampleStep::Progress }, RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("provisional camera scan work") }
    }
}

/// 🛰️ What the run has triangulated and registered so far. A publication is due when the camera count has
/// doubled since the last one, and once more when the dense stage starts, so a run emits only a few.
#[derive(Default)]
pub(super) struct ProvisionalView {
    pub(super) cameras: BTreeMap<usize, ProvisionalCamera>,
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

    pub(super) fn points_mutation(&self) -> RemodelingMutation {
        let points: Vec<f32> = uniformly_sample(self.points.values(), PROVISIONAL_POINTS_MAX).flat_map(|point| point.map(|coordinate| coordinate as f32)).collect();
        replace_sparse(Some(SparseCloud { points: Float32Buffer::from_f32_slice(&points), colors: None }))
    }

    pub(super) fn camera_samples(&self) -> impl Iterator<Item = &ProvisionalCamera> {
        uniformly_sample(self.cameras.values(), PROVISIONAL_CAMERAS_MAX)
    }
}
