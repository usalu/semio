//! 🧊️ Samples retained BRep trims for the same bounded visibility classifier as mesh edges.

use semio_renderer_projected_linework::brep::{Edge, SampleStep, Sampler};

use super::view::{transform_clip_coordinates, DrawingView};

fn section_distance(model: [[f64; 4]; 4], plane: &semio_renderer_projected_linework::section::Frame, [x, y, z, w]: [f64; 4]) -> f64 {
    let world = transform_clip_coordinates(model, [x, -z, y, w]);
    (0..3).map(|axis| plane.normal[axis] * (world[axis] - (model[3][axis] + plane.origin[axis]) * world[3])).sum()
}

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
    pub(super) fn step(&mut self, view: &DrawingView, cut: Option<&super::model::FrameCut>) -> Result<(Option<[[f64; 4]; 2]>, bool), String> {
        let world = |[x, y, z, w]: [f64; 4]| transform_clip_coordinates(view.model, [x, -z, y, w]);
        let clip = |point| transform_clip_coordinates(view.view_proj, world(point));
        let distance = |point: [f64; 4]| {
            section_distance(view.model, &cut.expect("section half-space").plane, point)
        };
        let half_space = cut.map(|cut| (&distance as &dyn Fn([f64; 4]) -> f64, cut.tolerance));
        match self.sampler.step_with_half_space(clip, [f64::from(view.dimensions.0), f64::from(view.dimensions.1)], half_space) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use semio_renderer_projected_linework::section::{Frame, Plane};

    #[test]
    fn section_distance_uses_homogeneous_pose_and_removes_world_translation() {
        let model = [[-2.0,0.0,0.0,0.0], [0.0,3.0,0.0,0.0], [0.0,0.0,4.0,0.0], [5.0,6.0,7.0,1.0]];
        let plane = Frame::new(Plane { origin: [1.0,-2.0,3.0], normal: [1.0,0.0,0.0] }).unwrap();
        assert_eq!(section_distance(model, &plane, [2.0,0.0,0.0,2.0]), -6.0);
        let plane = Frame::new(Plane { origin: [1.0,-2.0,3.0], normal: [0.0,1.0,0.0] }).unwrap();
        assert_eq!(section_distance(model, &plane, [0.0,0.0,2.0,2.0]), -2.0);
    }
}
