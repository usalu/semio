//! 🌗️ Paid original and candidate geometry banks for one mixed host.
use super::*;
use super::planar::{self, Rings, SpatialRing};
use super::rings::MixedRings;
use super::walk::{HostedWalk, OpeningIndex};

struct Host<'a>(&'a [[f64; 3]]);
impl SpatialRing for Host<'_> {
    type Error = ValueError;
    fn len(&self) -> Result<usize, ValueError> { Ok(self.0.len()) }
    fn point(&self, index: usize) -> Result<[f64; 3], ValueError> { self.0.get(index).copied().ok_or_else(invalid) }
}

/// 🌗️ An inline proof holds only scalar cursors; the parent owns both retained bindings.
pub(super) struct MixedProof {
    phase: u8,
    candidate: bool,
    count: usize,
    pair_surface: usize,
    pair_scan: usize,
    pair_door: bool,
    pair_target: Option<u32>,
    window_area: f64,
    door_area: f64,
    walk: HostedWalk,
    frame_scan: planar::FrameScan,
    original_frame: Option<planar::Frame>,
    candidate_frame: Option<planar::Frame>,
    outer: Option<OpeningIndex>,
    inner: Option<OpeningIndex>,
    point: usize,
    simple: Option<planar::Simple>,
    contains: Option<planar::Contains>,
    overlap: Option<planar::Overlap>,
    result: Option<Option<RowOutcome>>,
}
impl MixedProof {
    /// 🌱️ Starts the hosted opening census before either geometry bank.
    pub fn new() -> Self {
        Self { phase: 0, candidate: false, count: 0, pair_surface: 0, pair_scan: 0, pair_door: false, pair_target: None, window_area: 0.0, door_area: 0.0, walk: HostedWalk::new(false), frame_scan: planar::FrameScan::new(), original_frame: None, candidate_frame: None, outer: None, inner: None, point: 0, simple: None, contains: None, overlap: None, result: None }
    }
    /// ✅️ Returns a result only when the complete proof has finished or refused.
    pub fn result(&self) -> Option<Option<RowOutcome>> { self.result }
    fn refuse(&mut self) { self.result = Some(Some(if self.candidate { RowOutcome::InvalidContext } else { RowOutcome::Invalid })); }
    fn frame(&self) -> Result<planar::Frame, ValueError> { (if self.candidate { self.candidate_frame } else { self.original_frame }).ok_or_else(invalid) }
    fn host<'a, I: CompoundGeometryInput>(&self, input: &'a I, original: &'a EnergyModelSnapshot, rank: usize) -> Result<Host<'a>, ValueError> {
        Ok(Host(if self.candidate { input.host_vertices().as_slice() } else { original.model.geometry.get().surfaces.get(rank).ok_or_else(invalid)?.vertices_m.get().as_slice() }))
    }
    fn rings<'a, I: CompoundGeometryInput>(&self, input: &'a I, original: &'a EnergyModelSnapshot, rank: usize, first: Option<OpeningIndex>, second: Option<OpeningIndex>) -> Result<MixedRings<'a>, ValueError> {
        MixedRings::new(original, input, rank, self.frame()?, self.count, self.candidate, first, second)
    }
    fn pair(&self) -> (Option<OpeningIndex>, Option<OpeningIndex>) {
        match self.phase { 2 => (None, None), 4 | 5 | 6 | 11 | 14 => (self.outer, None), 8 => (self.outer, self.inner), _ => (None, None) }
    }
    /// 📏️ Bounds a source observation and inline state movement before each proof turn.
    pub fn quote<I: CompoundGeometryInput>(&self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, host_rank: usize) -> Result<Quote, ValueError> {
        if self.result.is_some() { return Err(invalid()); }
        let bytes = 2 * size_of::<Self>() + 2 * size_of::<Option<OpeningIndex>>() + 2 * size_of::<MixedRings<'static>>() + 1;
        let work = match self.phase {
            0 | 3 | 7 | 10 => {
                if self.walk.ready() { self.walk.take_quote()?.1 }
                else if self.walk.done() { 1 }
                else { self.walk.quote(input, original)?.1 }
            }
            12 => { let rows = &original.get().model.geometry.get().surfaces; let work = if self.pair_surface < rows.len() { rows.rank_observation_work_demand(self.pair_surface)? } else { 1 }; work.checked_add(8).ok_or_else(invalid)? }
            13 => row_work(original.get(), self.pair_door, self.pair_scan)?.checked_add(8).ok_or_else(invalid)?,
            1 => {
                let selection = if self.candidate { 1 } else { original.get().model.geometry.get().surfaces.rank_observation_work_demand(host_rank)? };
                selection.checked_add(8).ok_or_else(invalid)?
            }
            2 | 4 | 5 | 6 | 8 | 11 | 14 => {
                let (first, second) = self.pair();
                MixedRings::source_work(original.get(), input.get(), host_rank, self.candidate, first, second)?
            }
            _ => return Err(invalid()),
        };
        Ok((scalar(bytes), work))
    }
    /// 🪡️ Advances one funded frame, row, point, segment or staged transfer.
    pub fn step<I: CompoundGeometryInput, S: OriginalFenestrationPlane + CompoundProofGeometry>(&mut self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, host_rank: usize, original_plane: ([f64; 3], [f64; 3]), candidate_plane: ([f64; 3], [f64; 3]), effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.result.is_some() { return Err(invalid()); }
        let progress = receipt(scalar(2 * size_of::<Self>() + 2 * size_of::<Option<OpeningIndex>>() + 2 * size_of::<MixedRings<'static>>() + 1));
        match self.phase {
            0 => {
                if self.walk.ready() { let (row, _) = self.walk.take(effect)?.ok_or_else(invalid)?; self.count = row.bay.checked_add(1).ok_or_else(invalid)?; }
                else if self.walk.done() { self.phase = 12; }
                else { self.walk.step(input.get(), original.get())?; }
            }
            12 => {
                let rows = &original.get().model.geometry.get().surfaces;
                if self.pair_surface == rows.len() { self.phase = 1; }
                else {
                    let surface = rows.get(self.pair_surface).ok_or_else(invalid)?;
                    let id = surface.id.0;
                    let partner = S::interzone_partner(surface);
                    let other = partner.filter(|partner| id < *partner).and_then(|partner| if id == input.get().host_id() { Some(partner) } else if partner == input.get().host_id() { Some(id) } else { None });
                    if let Some(other) = other { self.pair_target = Some(other); self.pair_scan = 0; self.pair_door = false; self.phase = 13; }
                    else { self.pair_surface = self.pair_surface.checked_add(1).ok_or_else(invalid)?; }
                }
            }
            13 => {
                if self.pair_scan == rows_len(original.get(), self.pair_door) {
                    if self.pair_door { self.pair_target = None; self.pair_surface = self.pair_surface.checked_add(1).ok_or_else(invalid)?; self.phase = 12; }
                    else { self.pair_door = true; self.pair_scan = 0; }
                } else if row(original.get(), self.pair_door, self.pair_scan)?.host == self.pair_target.ok_or_else(invalid)? { self.result = Some(Some(RowOutcome::Invalid)); }
                else { self.pair_scan = self.pair_scan.checked_add(1).ok_or_else(invalid)?; }
            }
            1 => {
                let host = self.host(input.get(), original.get(), host_rank)?;
                if let Some(valid) = self.frame_scan.advance::<Host<'_>, S>(&host)? {
                    if !valid { self.refuse(); }
                    else {
                        if self.candidate { self.candidate_frame = self.frame_scan.frame(); self.walk = HostedWalk::new(true); self.phase = 10; }
                        else { self.original_frame = self.frame_scan.frame(); self.simple = Some(planar::Simple::new(0)); self.phase = 2; }
                    }
                }
            }
            10 => {
                if self.walk.ready() { let (row, _) = self.walk.take(effect)?.ok_or_else(invalid)?; self.outer = Some(row); self.phase = 11; }
                else if self.walk.done() { self.simple = Some(planar::Simple::new(0)); self.phase = 2; }
                else { self.walk.step(input.get(), original.get())?; }
            }
            11 => {
                let rings = self.rings(input.get(), original.get(), host_rank, self.outer, None)?;
                if !rings.valid_properties(1)? { self.result = Some(Some(RowOutcome::Invalid)); }
                else { self.outer = None; self.phase = 10; }
            }
            2 => {
                let rings = self.rings(input.get(), original.get(), host_rank, None, None)?;
                if let Some(valid) = self.simple.as_mut().ok_or_else(invalid)?.advance::<_, S>(&rings)? {
                    self.simple = None;
                    if !valid { self.refuse(); } else { self.walk = HostedWalk::new(self.candidate); self.phase = 3; }
                }
            }
            3 => {
                if self.walk.ready() { let (row, _) = self.walk.take(effect)?.ok_or_else(invalid)?; self.outer = Some(row); self.phase = 14; }
                else if self.walk.done() {
                    if !(self.door_area + self.window_area <= self.frame()?.host_area() + S::OPENING_AREA_TOLERANCE) { self.refuse(); }
                    else if self.candidate { self.result = Some(None); }
                    else { self.candidate = true; self.window_area = 0.0; self.door_area = 0.0; self.frame_scan = planar::FrameScan::new(); self.phase = 1; }
                } else { self.walk.step(input.get(), original.get())?; }
            }
            14 => {
                let index = self.outer.ok_or_else(invalid)?;
                let rings = self.rings(input.get(), original.get(), host_rank, Some(index), None)?;
                if index.door { self.door_area += rings.area(1)?; } else { self.window_area += rings.area(1)?; }
                self.point = 0; self.phase = 4;
            }
            4 => {
                let rings = self.rings(input.get(), original.get(), host_rank, self.outer, None)?;
                if self.point == 0 && !rings.valid_properties(1)? { self.result = Some(Some(RowOutcome::Invalid)); }
                else if self.point == rings.len(1)? { self.point = 0; self.simple = Some(planar::Simple::new(1)); self.phase = 5; }
                else {
                    let point = rings.world(1, self.point)?; let (anchor, normal) = if self.candidate { candidate_plane } else { original_plane };
                    if !point.iter().all(|coordinate| coordinate.is_finite()) || !point_on_plane(point, anchor, normal, S::TOLERANCE) { self.refuse(); }
                    else { self.point = self.point.checked_add(1).ok_or_else(invalid)?; }
                }
            }
            5 => {
                let rings = self.rings(input.get(), original.get(), host_rank, self.outer, None)?;
                if let Some(valid) = self.simple.as_mut().ok_or_else(invalid)?.advance::<_, S>(&rings)? {
                    self.simple = None;
                    if !valid { self.refuse(); } else { self.contains = Some(planar::Contains::new(0, 1)); self.phase = 6; }
                }
            }
            6 => {
                let rings = self.rings(input.get(), original.get(), host_rank, self.outer, None)?;
                if let Some(valid) = self.contains.as_mut().ok_or_else(invalid)?.advance::<_, S>(&rings)? {
                    self.contains = None;
                    if !valid { self.refuse(); }
                    else { self.walk = HostedWalk::after(self.outer.ok_or_else(invalid)?, self.candidate)?; self.phase = 7; }
                }
            }
            7 => {
                if self.walk.ready() { let (row, _) = self.walk.take(effect)?.ok_or_else(invalid)?; self.inner = Some(row); self.overlap = Some(planar::Overlap::new(1, 2)); self.phase = 8; }
                else if self.walk.done() { let previous = self.outer.take().ok_or_else(invalid)?; self.walk = HostedWalk::after(previous, self.candidate)?; self.phase = 3; }
                else { self.walk.step(input.get(), original.get())?; }
            }
            8 => {
                let rings = self.rings(input.get(), original.get(), host_rank, self.outer, self.inner)?;
                if let Some(overlap) = self.overlap.as_mut().ok_or_else(invalid)?.advance::<_, S>(&rings)? {
                    self.overlap = None; self.inner = None;
                    if overlap { self.refuse(); } else { self.phase = 7; }
                }
            }
            _ => return Err(invalid()),
        }
        Ok(progress)
    }
}
