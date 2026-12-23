//! 🧊️ Samples retained BRep trims for the same bounded visibility classifier as mesh edges.

use semio_renderer_projected_linework::brep::{Edge, SampleStep, Sampler};

use super::view::{transform_clip_coordinates, DrawingView};

/// 🧵️ One trimmed curve being sampled under one camera.
pub(super) struct CurveSampling {
    id: String,
    sampler: Sampler,
}

impl CurveSampling {
    pub(super) fn new(edge: &Edge) -> Self {
        Self { id: edge.id.clone(), sampler: Sampler::new(edge.curve.clone(), 0.125, 16_384) }
    }

    /// 🪜️ The next chord as homogeneous world points; the payload is in the glTF scene frame, the mesh in the z-up scene frame.
    pub(super) fn step(&mut self, view: &DrawingView) -> Result<(Option<[[f64; 4]; 2]>, bool), String> {
        let world = |[x, y, z, w]: [f64; 4]| transform_clip_coordinates(view.model, [x, -z, y, w]);
        let clip = |point| transform_clip_coordinates(view.view_proj, world(point));
        match self.sampler.step(clip, [f64::from(view.dimensions.0), f64::from(view.dimensions.1)]) {
            SampleStep::Pending => Ok((None, false)),
            SampleStep::Segment(points) => Ok((Some(points.map(|[x, y, z]| world([x, y, z, 1.0]))), false)),
            SampleStep::Done => Ok((None, true)),
            SampleStep::Fault(fault) => Err(format!("icon SVG BRep edge {}: {fault}", self.id)),
        }
    }

    pub(super) fn close_step(&mut self) -> bool {
        self.sampler.close_step()
    }
}
