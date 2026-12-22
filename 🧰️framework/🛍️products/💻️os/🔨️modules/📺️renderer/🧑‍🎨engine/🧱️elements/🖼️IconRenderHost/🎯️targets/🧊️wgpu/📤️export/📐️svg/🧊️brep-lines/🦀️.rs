//! 🧊️ Feeds retained BRep trims into the same bounded visibility classifier as mesh edges.

use std::collections::VecDeque;
use semio_renderer_projected_linework::brep::{decode_payload, Edge, SampleStep, Sampler};
use super::{transform_clip_coordinates, ClipMatrix};

pub(super) enum BrepStep {
    Pending,
    Segment([[f64; 4]; 2]),
    FinishedEdge,
    Complete,
}

pub(super) struct BrepLinework {
    edges: VecDeque<Edge>,
    active: Option<(String, Sampler)>,
}

impl BrepLinework {
    pub(super) fn new(bytes: &[u8]) -> Result<Self, String> {
        Ok(Self { edges: decode_payload(bytes)?.edges.into(), active: None })
    }

    pub(super) fn len(&self) -> usize {
        self.edges.len()
    }

    pub(super) fn step(&mut self, model: ClipMatrix, view_projection: ClipMatrix, dimensions: (u32, u32)) -> Result<BrepStep, String> {
        if self.active.is_none() {
            let Some(edge) = self.edges.pop_front() else { return Ok(BrepStep::Complete) };
            self.active = Some((edge.id, Sampler::new(edge.curve, 0.125, 16_384)));
        }
        let (id, sampler) = self.active.as_mut().expect("BRep edge admitted above");
        let clip = |[x, y, z, w]: [f64; 4]| transform_clip_coordinates(view_projection, transform_clip_coordinates(model, [x, -z, y, w]));
        match sampler.step(clip, [f64::from(dimensions.0), f64::from(dimensions.1)]) {
            SampleStep::Pending => Ok(BrepStep::Pending),
            SampleStep::Segment(points) => Ok(BrepStep::Segment(points.map(|[x, y, z]| clip([x, y, z, 1.0])))),
            SampleStep::Done => {
                self.active = None;
                Ok(BrepStep::FinishedEdge)
            }
            SampleStep::Fault(fault) => Err(format!("icon SVG BRep edge {id}: {fault}")),
        }
    }

    pub(super) fn close_step(&mut self) -> bool {
        if let Some((_, sampler)) = self.active.as_mut() {
            if sampler.close_step() {
                self.active = None;
            }
            return false;
        }
        self.edges.pop_front().is_none()
    }
}
