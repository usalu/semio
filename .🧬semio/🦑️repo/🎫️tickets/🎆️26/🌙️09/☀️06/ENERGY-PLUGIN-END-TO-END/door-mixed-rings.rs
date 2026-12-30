//! 🪟️ Borrowed original/candidate rings for one paid mixed-opening proof turn.
use super::{planar, row, row_work, CompoundGeometryInput, EnergyModelSnapshot, ValueError, invalid};
use super::walk::OpeningIndex;

struct Opening<'a> {
    points: &'a [[f64; 3]],
    area: f64,
    height: f64,
    sill: f64,
    bay: usize,
}

/// 🌗️ A transient view never owns or caches a full projected polygon.
pub(super) struct MixedRings<'a> {
    host: &'a [[f64; 3]],
    frame: planar::Frame,
    count: usize,
    first: Option<Opening<'a>>,
    second: Option<Opening<'a>>,
}
impl<'a> MixedRings<'a> {
    /// 📏️ Bounds source observations needed to construct a transient view for one planar turn.
    pub fn source_work<I: CompoundGeometryInput>(original: &EnergyModelSnapshot, input: &I, host_rank: usize, candidate: bool, first: Option<OpeningIndex>, second: Option<OpeningIndex>) -> Result<u64, ValueError> {
        let mut work = if candidate { 1 } else { original.model.geometry.get().surfaces.rank_observation_work_demand(host_rank)? };
        for index in [first, second].into_iter().flatten() {
            work = work.checked_add(row_work(original, index.door, index.rank)?).ok_or_else(invalid)?;
            if candidate { if let Some(selected) = index.selected { work = work.checked_add(input.aperture_work(selected)?.checked_mul(2).ok_or_else(invalid)?).ok_or_else(invalid)?; } }
        }
        work.checked_add(32).ok_or_else(invalid)
    }
    /// 🌱️ Resolves only the two already selected original rows and their optional payload rows.
    pub fn new<I: CompoundGeometryInput>(original: &'a EnergyModelSnapshot, input: &'a I, host_rank: usize, frame: planar::Frame, count: usize, candidate: bool, first: Option<OpeningIndex>, second: Option<OpeningIndex>) -> Result<Self, ValueError> {
        let host = if candidate { input.host_vertices().as_slice() } else { original.model.geometry.get().surfaces.get(host_rank).ok_or_else(invalid)?.vertices_m.get().as_slice() };
        let open = |index: OpeningIndex| -> Result<Opening<'a>, ValueError> {
            let old = row(original, index.door, index.rank)?;
            let (points, scalars) = if candidate {
                match index.selected { Some(selected) => (input.aperture_vertices(selected).as_slice(), input.aperture_scalars(selected)), None => (old.vertices.as_slice(), [None; 3]) }
            } else { (old.vertices.as_slice(), [None; 3]) };
            Ok(Opening { points, area: scalars[0].unwrap_or(old.area), height: scalars[1].unwrap_or(old.height), sill: scalars[2].unwrap_or(old.sill), bay: index.bay })
        };
        Ok(Self { host, frame, count, first: first.map(|index| open(index)).transpose()?, second: second.map(|index| open(index)).transpose()? })
    }
    fn opening(&self, ring: usize) -> Result<&Opening<'_>, ValueError> {
        match ring { 1 => self.first.as_ref().ok_or_else(invalid), 2 => self.second.as_ref().ok_or_else(invalid), _ => Err(invalid()) }
    }
    /// 📏️ Checks the source scalars needed by an authored or derived opening.
    pub fn valid_properties(&self, ring: usize) -> Result<bool, ValueError> {
        let opening = self.opening(ring)?;
        Ok([opening.area, opening.height, opening.sill].iter().all(|value| value.is_finite()) && opening.area > 0.0 && opening.height > 0.0 && opening.sill >= 0.0)
    }
    /// 📏️ Reads the exact scalar opening area for the current bank.
    pub fn area(&self, ring: usize) -> Result<f64, ValueError> { Ok(self.opening(ring)?.area) }
    /// 🌍️ Reads an authored world point or computes one derived bay vertex without allocation.
    pub fn world(&self, ring: usize, index: usize) -> Result<[f64; 3], ValueError> {
        if ring == 0 { return self.host.get(index).copied().ok_or_else(invalid); }
        let opening = self.opening(ring)?;
        if opening.points.is_empty() {
            if index >= 4 { return Err(invalid()); }
            Ok(self.frame.derived(opening.bay, self.count, opening.area, opening.height, opening.sill, index))
        } else { opening.points.get(index).copied().ok_or_else(invalid) }
    }
}
impl planar::Rings for MixedRings<'_> {
    type Error = ValueError;
    fn len(&self, ring: usize) -> Result<usize, ValueError> {
        if ring == 0 { return Ok(self.host.len()); }
        let opening = self.opening(ring)?;
        Ok(if opening.points.is_empty() { 4 } else { opening.points.len() })
    }
    fn point(&self, ring: usize, index: usize) -> Result<planar::Point, ValueError> { Ok(self.frame.flat(self.world(ring, index)?)) }
}
