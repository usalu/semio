//! 📋️ Resumable validation of typed geometry using an exact-size identity index.

use super::{FemAxis, GeometryImport, ValueError, ValueRefusalKind};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value_control_contract::{OriginalSourceTurnIdentity, allocation::backing::{allocate_exact_vector, exact_vector_bytes}};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::footprint_identity::identity_word;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Extrusion {
    pub base: f64,
    pub height: f64,
    pub layers: usize,
    pub axis: FemAxis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Count { ring: usize, total: usize },
    Read { ring: usize, point: usize },
    Heap { root: usize },
    Sort { end: usize },
    Check { next: usize },
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Advance {
    Progress,
    Reserve(usize),
    Done(Extrusion),
}

pub(super) struct GeometryValidation {
    authority: [(usize, usize); 3],
    phase: Phase,
    extrusion: Extrusion,
    source: Option<OriginalSourceTurnIdentity>,
}

fn extent<T>(values: &[T]) -> (usize, usize) {
    (values.as_ptr() as usize, values.len())
}

fn identity_error() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "footprintVertexIds must identify each vertex in outline and hole order exactly once")
}

fn geometry_error() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "geometry requires finite coordinates, a positive height and layer count, and a canonical extrusion axis")
}

impl GeometryValidation {
    /// 🌱️ Checks fixed-size extrusion fields and binds the remaining checks to the original geometry.
    pub(super) fn new(geometry: &GeometryImport) -> Result<Self, ValueError> {
        let extrusion = Extrusion {
            base: geometry.base_z.unwrap_or_default(),
            height: geometry.height.unwrap_or(1.0),
            layers: geometry.layers.unwrap_or(1) as usize,
            axis: FemAxis::from_key(geometry.axis.as_deref().unwrap_or("z")).ok_or_else(geometry_error)?,
        };
        if extrusion.layers == 0 || !extrusion.height.is_finite() || extrusion.height <= 0.0 || !extrusion.base.is_finite() {
            return Err(geometry_error());
        }
        if geometry.holes().len().checked_add(1) != Some(geometry.footprint_vertex_ids.len()) {
            return Err(identity_error());
        }
        Ok(Self {
            authority: Self::authority(geometry),
            phase: Phase::Count { ring: 0, total: 0 },
            extrusion,
            source: None,
        })
    }

    fn authority(geometry: &GeometryImport) -> [(usize, usize); 3] {
        [extent(&geometry.outline), extent(geometry.holes()), extent(&geometry.footprint_vertex_ids)]
    }

    /// 🧾️ Quotes one ring, one vertex, or one heap sift's comparison work.
    fn maximum_work(&self, len: usize) -> u64 {
        match self.phase {
            Phase::Heap { .. } | Phase::Sort { .. } => 2 * u64::from(usize::BITS - len.leading_zeros()) + 1,
            _ => 1,
        }
    }

    /// 📚️ Makes the final extrusion available after every vertex identity is verified.
    pub(super) fn extrusion(&self) -> Option<Extrusion> {
        (self.phase == Phase::Done).then_some(self.extrusion)
    }

    /// 🎟️ Charges validation and the exact scratch allocation to the original caller.
    pub(super) fn advance_original(&mut self, geometry: &GeometryImport, index: &mut Vec<u64>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let before = effect.performed_work();
        let mut run = || {
            let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("geometry validation has no original Source"))?;
            if self.source.is_some_and(|bound| bound.issuer() != source.issuer()) || Self::authority(geometry) != self.authority {
                return Err(ValueError::invariant("geometry validation changed its original Source or footprint"));
            }
            if self.extrusion().is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let reserve = match self.phase {
                Phase::Count { ring, total } if ring == geometry.footprint_vertex_ids.len() && index.capacity() < total => total,
                _ => 0,
            };
            let work = self.maximum_work(index.len());
            let demand = RetirementDemand {
                copy_bytes: size_of::<Phase>() + size_of::<Option<OriginalSourceTurnIdentity>>() + size_of::<Vec<u64>>() + ((work as usize).max(2) * size_of::<u64>()),
                capacity_bytes: exact_vector_bytes::<u64>(reserve)?,
                depth: 1,
                ..Default::default()
            };
            if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(work)? { return Err(ValueError::invariant("geometry validation work quote changed")); }
            if reserve != 0 {
                if index.capacity() != 0 || effect.actual().is_some() {
                    return Err(ValueError::invariant("geometry identity scratch must be allocated once"));
                }
                *effect.actual() = Some(0);
                *index = allocate_exact_vector(reserve)?;
                *effect.actual() = Some(demand.capacity_bytes);
            }
            let advanced = self.advance(geometry, index)?;
            self.source = Some(source);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() };
            match advanced {
                Advance::Progress => Ok(RetainedCloneStep::Progress(progress)),
                Advance::Done(_) => Ok(RetainedCloneStep::Complete(progress)),
                Advance::Reserve(_) => Err(ValueError::invariant("geometry identity scratch quote was insufficient")),
            }
        };
        let result = run();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📍️ Advances one bounded validation unit using the caller's original scratch index.
    pub(super) fn advance(&mut self, geometry: &GeometryImport, index: &mut Vec<u64>) -> Result<Advance, ValueError> {
        if Self::authority(geometry) != self.authority {
            return Err(ValueError::invariant("geometry validation lost its original footprint"));
        }
        match self.phase {
            Phase::Count { ring, total } => {
                if let Some(points) = geometry.ring(ring) {
                    if points.len() < 3 || geometry.footprint_vertex_ids[ring].len() != points.len() {
                        return Err(identity_error());
                    }
                    let total = total.checked_add(points.len()).ok_or_else(identity_error)?;
                    self.phase = Phase::Count { ring: ring + 1, total };
                } else {
                    if index.capacity() < total { return Ok(Advance::Reserve(total)); }
                    if !index.is_empty() { return Err(ValueError::invariant("geometry identity scratch must start empty")); }
                    self.phase = Phase::Read { ring: 0, point: 0 };
                }
            }
            Phase::Read { ring, point } => {
                if let Some(points) = geometry.ring(ring) {
                    if let Some(coordinates) = points.get(point) {
                        if !coordinates.iter().all(|coordinate| coordinate.is_finite()) { return Err(geometry_error()); }
                        let identity = identity_word(&geometry.footprint_vertex_ids[ring][point]).ok_or_else(identity_error)?;
                        if index.len() == index.capacity() { return Err(ValueError::invariant("geometry identity scratch exhausted")); }
                        index.push(identity);
                        self.phase = Phase::Read { ring, point: point + 1 };
                    } else {
                        self.phase = Phase::Read { ring: ring + 1, point: 0 };
                    }
                } else {
                    self.phase = Phase::Heap { root: index.len() / 2 };
                }
            }
            Phase::Heap { root } => {
                if root != 0 {
                    sift(index, root - 1);
                    self.phase = Phase::Heap { root: root - 1 };
                } else {
                    self.phase = Phase::Sort { end: index.len() };
                }
            }
            Phase::Sort { end } => {
                if end > 1 {
                    index.swap(0, end - 1);
                    sift(&mut index[..end - 1], 0);
                    self.phase = Phase::Sort { end: end - 1 };
                } else {
                    self.phase = Phase::Check { next: 1 };
                }
            }
            Phase::Check { next } => {
                if next == index.len() {
                    self.phase = Phase::Done;
                    return Ok(Advance::Done(self.extrusion));
                }
                if index[next - 1] == index[next] { return Err(identity_error()); }
                self.phase = Phase::Check { next: next + 1 };
            }
            Phase::Done => return Ok(Advance::Done(self.extrusion)),
        }
        Ok(Advance::Progress)
    }
}

fn sift(heap: &mut [u64], mut root: usize) {
    while root < heap.len() / 2 {
        let left = root * 2 + 1;
        let right = left + 1;
        let largest = if right < heap.len() && heap[left] < heap[right] { right } else { left };
        if heap[root] >= heap[largest] { break; }
        heap.swap(root, largest);
        root = largest;
    }
}
