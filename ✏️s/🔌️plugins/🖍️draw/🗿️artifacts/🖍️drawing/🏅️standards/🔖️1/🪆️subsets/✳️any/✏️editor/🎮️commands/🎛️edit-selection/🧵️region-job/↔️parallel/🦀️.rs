//! ↔️ The one-sided offset of open paths as a step of the region job: bounded turns, then fitted back to curves.
use super::*;
use semio_s_artifact_draw_drawing_geometry::fitting::simplify_path;
use semio_s_artifact_draw_drawing_geometry::parallel::ParallelJob;

const EDGES_PER_TURN: usize = 32;

/// 🧵️ One path being offset, in drawing coordinates.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Parallel {
    job: Option<ParallelJob>,
    tolerance: f64,
    pub(super) segments: Vec<PathSegment>,
}

impl Parallel {
    pub(super) fn new(segments: &[PathSegment], distance: f64, join: StrokeJoin, tolerance: f64) -> Result<Self, Fault> {
        let job = ParallelJob::new(segments, distance, join, tolerance).map_err(Fault::from)?;
        Ok(Self { job: Some(job), tolerance, segments: Vec::new() })
    }

    /// ▶️ Trims some raw edges, and fits the result once they are done.
    pub(super) fn advance(&mut self) -> bool {
        if self.job.as_mut().is_some_and(|job| job.advance(EDGES_PER_TURN)) {
            if let Some(job) = self.job.take() { self.segments = simplify_path(&job.finish(), self.tolerance); }
        }
        self.job.is_none()
    }

    pub(super) fn progress(&self) -> (usize, usize) { self.job.as_ref().map_or((1, 1), ParallelJob::progress) }
}

/// 🎯️ The job for one layer, or `None` when its region offset applies: a closed path or the capsule outline.
pub(super) fn gather(document: &DrawingSnapshot, payload: &OffsetPath, id: &str) -> Result<Option<Parallel>, Fault> {
    if payload.side != "oneSide" { return Ok(None); }
    if !payload.distance.is_finite() || payload.distance == 0.0 || payload.distance.abs() > 1e6 { return Err(Fault::from("drawing.input.distance")); }
    let source = placed(document, id)?;
    let segments = transform_path_by_matrix(&path_segments(source.layer)?, source.world);
    if contours::closedness(&segments).map_err(Fault::from)? != Some(false) { return Ok(None); }
    let join = StrokeJoin::parse(&payload.join).map_err(Fault::from)?;
    Parallel::new(&segments, payload.distance, join, FIT_TOLERANCE).map(Some)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
