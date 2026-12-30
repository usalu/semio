//! 🪟️ Validates the complete candidate host and all authored aperture rings under retained custody.
use super::*;

/// 📋️ The compound payload supplies one host polygon and an ordered set of aperture replacements.
pub trait CompoundGeometryInput: Send + Sync + 'static {
    fn host_id(&self) -> u32;
    fn host_vertices(&self) -> &Vec<[f64; 3]>;
    fn aperture_count(&self) -> usize;
    fn aperture_work(&self, index: usize) -> Result<u64, ValueError>;
    fn aperture_id(&self, index: usize) -> u32;
    fn aperture_vertices(&self, index: usize) -> &Vec<[f64; 3]>;
}

/// 🛂️ One step checks one host, aperture, replacement identity or point.
pub struct CompoundGeometryValidation<I: CompoundGeometryInput, S: OriginalFenestrationPlane> {
    input: Bound,
    original: Bound,
    plane: Option<Box<CandidateHostPlane<S>>>,
    body: Option<usize>,
    anchor: [f64; 3],
    normal: [f64; 3],
    original_anchor: [f64; 3],
    original_normal: [f64; 3],
    host_rank: Option<usize>,
    row: usize,
    replacement: usize,
    scan: usize,
    point: usize,
    selected: Option<usize>,
    changed: bool,
    outcome: Option<Option<RowOutcome>>,
    phase: u8,
    closing: bool,
    flight: Flight,
    marker: std::marker::PhantomData<I>,
}

impl<I: CompoundGeometryInput, S: OriginalFenestrationPlane> CompoundGeometryValidation<I, S> {
    /// 🌱️ Starts an unbound compound geometry check.
    pub fn new() -> Self {
        Self { input: Default::default(), original: Default::default(), plane: None, body: None, anchor: [0.0; 3], normal: [0.0; 3], original_anchor: [0.0; 3], original_normal: [0.0; 3], host_rank: None, row: 0, replacement: 0, scan: 0, point: 0, selected: None, changed: false, outcome: None, phase: 0, closing: false, flight: Default::default(), marker: Default::default() }
    }

    fn check(&self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> Result<(), ValueError> {
        input.check_binding(&self.input.0)?;
        original.check_binding(&self.original.0)?;
        Ok(())
    }

    fn refuse(&mut self, reason: RowOutcome) { self.outcome = Some(Some(reason)); }

    fn original_host<'a>(&self, original: RetainedCloneRef<'a, EnergyModelSnapshot>) -> Result<RetainedCloneRef<'a, Vec<[f64; 3]>>, ValueError> {
        let rank = self.host_rank.ok_or_else(invalid)?;
        Ok(original.project(2 + rank, |value| value.model.geometry.get().surfaces.get(rank).expect("validated original surface rank").vertices_m.get()))
    }

    fn scan_work(&self, original: RetainedCloneRef<'_, EnergyModelSnapshot>, surface: bool, repeat: u64) -> Result<u64, ValueError> {
        let geometry = original.get().model.geometry.get();
        let work = if surface {
            if self.row < geometry.surfaces.len() { geometry.surfaces.rank_observation_work_demand(self.row)? } else { 1 }
        } else if self.row < geometry.fenestrations.len() {
            geometry.fenestrations.rank_observation_work_demand(self.row)?
        } else { 1 };
        work.checked_mul(repeat).and_then(|value| value.checked_add(8)).ok_or_else(invalid)
    }

    /// 📏️ Quotes the next bounded action.
    pub fn quote(&self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize) -> Result<Quote, ValueError> {
        if self.closing || self.outcome.is_some() || self.body.is_some_and(|value| value != body) || !self.flight.idle() { return Err(invalid()); }
        self.check(input, original)?;
        match self.phase {
            0 => Ok((nested(scalar(original.binding_copy_bytes() + size_of::<usize>()), 1)?, original.binding_work_demand(&self.original.0)?)),
            1 => Ok((nested(scalar(input.binding_copy_bytes()), 1)?, input.binding_work_demand(&self.input.0)?)),
            2 => Ok((birth::<CandidateHostPlane<S>>(), 1)),
            3 => { let (demand, work) = self.plane.as_ref().ok_or_else(invalid)?.quote(input.project(0, |value| value.host_vertices()), body.saturating_sub(1))?; Ok((nested(demand, 1)?, work)) }
            4 => Ok((Cursor::demand(&self.plane, body)?, Cursor::work(&self.plane, body)?)),
            5 => Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), self.scan_work(original, true, 1)?)),
            6 => { let value = input.get(); let work = if self.replacement < value.aperture_count() && self.scan < self.replacement { value.aperture_work(self.scan)?.checked_add(value.aperture_work(self.replacement)?).ok_or_else(invalid)? } else { 0 }; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), work.checked_add(4).ok_or_else(invalid)?)) },
            7 => { let geometry = original.get().model.geometry.get(); let work = if self.scan < geometry.fenestrations.len() { geometry.fenestrations.rank_observation_work_demand(self.scan)? } else { 1 }; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), work.checked_add(input.get().aperture_work(self.replacement)?).and_then(|value| value.checked_add(8)).ok_or_else(invalid)?)) },
            9 => { let extra = if self.scan < input.get().aperture_count() { input.get().aperture_work(self.scan)? } else { 0 }; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), self.scan_work(original, false, 2)?.checked_add(extra).ok_or_else(invalid)?)) },
            10 => { let extra = if let Some(index) = self.selected { input.get().aperture_work(index)? } else { 0 }; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), self.scan_work(original, false, 1)?.checked_add(extra).ok_or_else(invalid)?)) },
            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),
            12 => { let rank = self.host_rank.ok_or_else(invalid)?; let selection = original.get().model.geometry.get().surfaces.rank_observation_work_demand(rank)?; let (demand, work) = self.plane.as_ref().ok_or_else(invalid)?.quote(self.original_host(original)?, body.saturating_sub(1))?; Ok((nested(demand, 1)?, selection.checked_mul(4).and_then(|value| value.checked_add(work)).and_then(|value| value.checked_add(8)).ok_or_else(invalid)?)) }
            13 => Ok((Cursor::demand(&self.plane, body)?, Cursor::work(&self.plane, body)?)),
            14 | 15 => { let rank = self.host_rank.ok_or_else(invalid)?; let selection = original.get().model.geometry.get().surfaces.rank_observation_work_demand(rank)?; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), selection.checked_mul(4).and_then(|value| value.checked_add(8)).ok_or_else(invalid)?)) },
            17 => Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), self.scan_work(original, false, 1)?)),
            18 => { let geometry = original.get().model.geometry.get(); let row = geometry.fenestrations.rank_observation_work_demand(self.row)?; let scan = if self.scan < geometry.fenestrations.len() { geometry.fenestrations.rank_observation_work_demand(self.scan)? } else { 1 }; Ok((scalar(8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4), row.checked_add(scan).and_then(|value| value.checked_add(8)).ok_or_else(invalid)?)) },
            _ => Err(invalid()),
        }
    }

    /// 🪡️ Advances only after the quoted allocation and work are funded.
    pub fn advance_reply<'r>(&mut self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let quote = if recover { None } else { Some(self.quote(input, original, body)) };
        let grant = effect.grant();
        custody::gated(effect, reply, quote, max, |effect, work| {
            let mut progress = receipt(scalar(1));
            self.body = Some(body);
            match self.phase {
                0 => { progress = add(bind(original, &mut self.original, &mut effect.nested(child(grant, 1 + size_of::<usize>())), work)?, 1 + size_of::<usize>())?; self.phase = 1; }
                1 => { progress = add(bind(input, &mut self.input, &mut effect.nested(child(grant, 1)), work)?, 1)?; self.phase = 2; }
                2 => { self.plane = Some(Box::new(CandidateHostPlane::new())); progress = receipt(birth::<CandidateHostPlane<S>>()); self.phase = 3; }
                3 => {
                    let plane = self.plane.as_mut().ok_or_else(invalid)?;
                    let host = input.project(0, |value| value.host_vertices());
                    let nested_body = body.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| plane.advance_reply(host, nested_body, max, &mut effect.nested(child(grant, 1)), reply, false),
                        plane.advance_reply(host, nested_body, max, &mut effect.nested(child(grant, 1)), reply, true));
                    progress = add(step?.progress(), 1)?;
                    if let Some(result) = plane.result() {
                        match result { Ok((anchor, normal)) => { self.anchor = anchor; self.normal = normal; self.phase = 4; }, Err(reason) => self.refuse(reason) }
                    }
                }
                4 => { progress = custody::finish(&mut self.flight, &mut self.plane, body, effect, work, recover)?.progress(); if self.plane.is_none() { self.phase = 5; } }
                5 => {
                    let value = input.get();
                    let geometry = original.get().model.geometry.get();
                    if self.row == geometry.surfaces.len() { if self.host_rank.is_none() { self.refuse(RowOutcome::Missing); } else { self.row = 0; self.phase = 11; } }
                    else if geometry.surfaces.get(self.row).ok_or_else(invalid)?.id.0 == value.host_id() { if self.host_rank.is_some() { self.refuse(RowOutcome::Duplicate); } else { self.host_rank = Some(self.row); self.row += 1; } }
                    else { self.row += 1; }
                }
                11 => { self.plane = Some(Box::new(CandidateHostPlane::new())); progress = receipt(birth::<CandidateHostPlane<S>>()); self.phase = 12; }
                12 => {
                    let host = self.original_host(original)?;
                    let plane = self.plane.as_mut().ok_or_else(invalid)?;
                    let nested_body = body.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 2, body, max, None, *work,
                        |reply| plane.advance_reply(host, nested_body, max, &mut effect.nested(child(grant, 1)), reply, false),
                        plane.advance_reply(host, nested_body, max, &mut effect.nested(child(grant, 1)), reply, true));
                    progress = add(step?.progress(), 1)?;
                    if let Some(result) = plane.result() {
                        match result { Ok((anchor, normal)) => { self.original_anchor = anchor; self.original_normal = normal; self.phase = 13; }, Err(reason) => self.refuse(reason) }
                    }
                }
                13 => { progress = custody::finish(&mut self.flight, &mut self.plane, body, effect, work, recover)?.progress(); if self.plane.is_none() { self.phase = 14; } }
                14 => { let old = self.original_host(original)?; let next = input.get().host_vertices(); if old.get().len() != next.len() { self.changed = true; self.phase = 6; } else { self.point = 0; self.phase = 15; } }
                15 => { let old = self.original_host(original)?; let next = input.get().host_vertices(); if self.point == next.len() { self.point = 0; self.phase = 6; } else if old.get()[self.point] != next[self.point] { self.changed = true; self.point = 0; self.phase = 6; } else { self.point += 1; } }
                6 => {
                    let value = input.get();
                    if self.replacement == value.aperture_count() { self.row = 0; self.phase = 9; }
                    else if self.scan == self.replacement { self.scan = 0; self.phase = 7; }
                    else if value.aperture_id(self.scan) == value.aperture_id(self.replacement) { self.refuse(RowOutcome::Duplicate); }
                    else { self.scan += 1; }
                }
                7 => {
                    let value = input.get();
                    let geometry = original.get().model.geometry.get();
                    if self.scan == geometry.fenestrations.len() { self.refuse(RowOutcome::Missing); }
                    else {
                        let row = geometry.fenestrations.get(self.scan).ok_or_else(invalid)?;
                        if row.id.0 != value.aperture_id(self.replacement) { self.scan += 1; }
                        else if row.surface_id.0 != value.host_id() { self.refuse(RowOutcome::InvalidContext); }
                        else { self.scan = 0; self.replacement += 1; self.phase = 6; }
                    }
                }
                9 => {
                    let value = input.get();
                    let geometry = original.get().model.geometry.get();
                    if self.row == geometry.fenestrations.len() { self.outcome = Some(None); }
                    else if geometry.fenestrations.get(self.row).ok_or_else(invalid)?.surface_id.0 != value.host_id() { self.row += 1; }
                    else if self.scan == value.aperture_count() { self.selected = None; self.scan = 0; self.point = 0; self.phase = 18; }
                    else if geometry.fenestrations.get(self.row).ok_or_else(invalid)?.id.0 == value.aperture_id(self.scan) { self.selected = Some(self.scan); self.scan = 0; self.point = 0; self.phase = 18; }
                    else { self.scan += 1; }
                }
                18 => {
                    let geometry = original.get().model.geometry.get();
                    if self.scan == geometry.fenestrations.len() { self.scan = 0; self.phase = 10; }
                    else if self.scan != self.row && geometry.fenestrations.get(self.scan).ok_or_else(invalid)?.id == geometry.fenestrations.get(self.row).ok_or_else(invalid)?.id { self.refuse(RowOutcome::Duplicate); }
                    else { self.scan += 1; }
                }
                10 => {
                    let value = input.get();
                    let geometry = original.get().model.geometry.get();
                    let row = geometry.fenestrations.get(self.row).ok_or_else(invalid)?;
                    let points = self.selected.map_or_else(|| row.vertices_m.get().as_slice(), |index| value.aperture_vertices(index).as_slice());
                    if self.selected.is_some() && self.point == 0 { self.changed |= points.len() != row.vertices_m.get().len(); }
                    if !points.is_empty() && points.len() < 3 { self.refuse(RowOutcome::Invalid); }
                    else if self.point == points.len() { self.point = 0; self.phase = 17; }
                    else if !point_on_plane(points[self.point], self.anchor, self.normal, S::TOLERANCE) { self.refuse(RowOutcome::InvalidContext); }
                    else { if self.selected.is_some() && self.point < row.vertices_m.get().len() { self.changed |= points[self.point] != row.vertices_m.get()[self.point]; } self.point += 1; }
                }
                17 => {
                    let geometry = original.get().model.geometry.get();
                    let row = geometry.fenestrations.get(self.row).ok_or_else(invalid)?;
                    let points = row.vertices_m.get();
                    if !points.is_empty() && points.len() < 3 { self.refuse(RowOutcome::Invalid); }
                    else if self.point == points.len() { self.row += 1; self.point = 0; self.phase = 9; }
                    else if !point_on_plane(points[self.point], self.original_anchor, self.original_normal, S::TOLERANCE) { self.refuse(RowOutcome::InvalidContext); }
                    else { self.point += 1; }
                }
                _ => return Err(invalid().into()),
            }
            Ok(if self.outcome.is_some() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }

    /// 🚦️ Reports a valid candidate or the refusal after inspection completes.
    pub fn result(&self) -> Option<Option<RowOutcome>> { self.outcome }

    /// 🔎️ Reports whether a validated group differs from its original geometry.
    pub fn changed(&self) -> Option<bool> { (self.outcome == Some(None)).then_some(self.changed) }

    /// 📍️ Exposes the unique host rank only after the entire group is valid.
    pub fn validated_host_rank(&self) -> Option<usize> {
        if self.outcome == Some(None) { self.host_rank } else { None }
    }

    /// 🧹️ Starts bounded retirement of the plane and retained bindings.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    custody_impl!(plane, input, original);
}

semio_s_artifact_energy_model_native_mutations::std_cursor!([I: CompoundGeometryInput, S: OriginalFenestrationPlane] CompoundGeometryValidation<I, S>, [], |owner| owner.begin_close());
