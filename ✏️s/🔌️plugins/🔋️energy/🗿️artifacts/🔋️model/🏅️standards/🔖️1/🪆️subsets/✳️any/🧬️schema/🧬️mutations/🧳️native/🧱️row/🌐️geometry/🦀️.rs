//! 🌐️ Builds one unpublished geometry branch from prepared surface and aperture rows.
use super::*;
use crate::snapshot::state::{ModelGeometryState, StateFenestration, StateSurface, fields::RetainedSealedField};

type SurfaceRow<'a> = RetainedCloneRef<'a, SealedShared<StateSurface>>;
type ApertureRow<'a> = RetainedCloneRef<'a, SealedShared<StateFenestration>>;
type Aperture<'a> = Option<(ApertureRow<'a>, usize)>;
type RowIdentity = (u64, usize, usize, usize);

/// 🧱️ A geometry row exposes the one immutable vertex owner replaced by a compound edit.
pub trait GeometryVertexRow: SnapshotProjection<Output=Box<Self>> + RetireOwned + Send + Sync + Sized + 'static {
    fn vertices(row: &mut Self) -> &mut SealedShared<Vec<[f64; 3]>>;
}
impl GeometryVertexRow for StateSurface { fn vertices(row: &mut Self) -> &mut SealedShared<Vec<[f64; 3]>> { &mut row.vertices_m } }
impl GeometryVertexRow for StateFenestration { fn vertices(row: &mut Self) -> &mut SealedShared<Vec<[f64; 3]>> { &mut row.vertices_m } }

/// 🧳️ Prepares one same-id row and lends its sealed result as a retained source.
pub struct GeometryVertexRowPreparation<R: GeometryVertexRow> {
    vertices: RetainedSealedField<Vec<[f64; 3]>>,
    row: RowSourcePreparation<R>,
    value: Held<SealedShared<Vec<[f64; 3]>>>,
    displaced: Held<SealedShared<Vec<[f64; 3]>>>,
    phase: u8,
    closing: bool,
    flight: Flight,
}
impl<R: GeometryVertexRow> GeometryVertexRowPreparation<R> {
    /// 🌱️ Starts an empty row preparation.
    pub fn new() -> Self { Self { vertices: Default::default(), row: Default::default(), value: Default::default(), displaced: Default::default(), phase: 0, closing: false, flight: Default::default() } }
    /// ✅️ The replacement is ready for its caller's retained row source.
    pub fn ready(&self) -> bool { !self.closing && self.phase == 3 && self.row.ready() }
    /// 📏️ Quotes the next bounded vertex clone or row exchange.
    pub fn quote(&self, vertices: RetainedCloneRef<'_, Vec<[f64; 3]>>, row: RetainedCloneRef<'_, R>, body: usize, max: u64) -> Result<Quote, ValueError> {
        if self.closing || self.phase >= 3 || !self.flight.idle() { return Err(invalid()); }
        let nb = body.saturating_sub(1);
        match self.phase {
            0 => Ok((nested(self.vertices.demand(vertices, nb, max)?, 1)?, self.vertices.advance_work_demand(vertices, nb, max)?)),
            1 => Ok((nested(self.vertices.take_demand()?, 2 * size_of::<Option<SealedShared<Vec<[f64; 3]>>>>() + 1)?, 1)),
            2 => self.row.quote::<SealedShared<Vec<[f64; 3]>>>(row, body, max),
            _ => Err(invalid()),
        }
    }
    /// 🪡️ Advances one original field or row without publishing an intermediate branch.
    pub fn advance_reply<'r>(&mut self, vertices: RetainedCloneRef<'_, Vec<[f64; 3]>>, row: RetainedCloneRef<'_, R>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let quote = if recover { None } else { Some(self.quote(vertices, row, body, max)) };
        let grant = effect.grant();
        custody::gated(effect, reply, quote, max, |effect, work| {
            let progress = match self.phase {
                0 => {
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| self.vertices.advance_reply(vertices, body.saturating_sub(1), max, &mut effect.nested(child(grant, 1)), reply, false),
                        self.vertices.advance_reply(vertices, body.saturating_sub(1), max, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?;
                    if self.vertices.ready() { self.phase = 1; }
                    progress
                }
                1 => {
                    let extra = 2 * size_of::<Option<SealedShared<Vec<[f64; 3]>>>>() + 1;
                    let (value, progress) = self.vertices.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?;
                    self.value.set(value); self.phase = 2; add(progress, extra)?
                }
                2 => {
                    let Self { row: preparation, value, displaced, .. } = self;
                    let mut exchange = |stage: &mut RetainedBranchProjection<R>, effect: &mut RetainedAllocationEffect<'_>| stage.exchange(R::vertices, value.slot(), displaced.slot(), effect);
                    let mut units = 0;
                    let step = preparation.advance::<SealedShared<Vec<[f64; 3]>>>(row, body, max, effect, work, recover, &mut exchange, &mut units)?;
                    if preparation.ready() { self.phase = 3; }
                    step.progress()
                }
                _ => return Err(invalid().into()),
            };
            Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }
    /// 📤️ Quotes transfer of the privately admitted row source.
    pub fn take_quote(&self) -> Result<Quote, ValueError> { if !self.ready() { return Err(invalid()); } self.row.take_quote() }
    /// 🎁️ Transfers the one sealed replacement row to the compound geometry owner.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Sourced<SealedShared<R>>, RetainedCloneProgress)>, ValueError> {
        self.take_quote()?; let result = self.row.take(effect)?; if result.is_some() { self.phase = 4; } Ok(result)
    }
    /// 🧹️ Retires partial vertex and row owners under the original source.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    custody_impl!(vertices, row, value, displaced);
}
crate::custody::std_cursor!([R: GeometryVertexRow] GeometryVertexRowPreparation<R>, [], |owner| owner.begin_close());

/// 🧳️ The caller retains each already validated replacement until the next aperture boundary.
pub struct GeometryRootPreparation {
    original: Bound,
    surface: Bound,
    body: Option<usize>,
    surface_rank: Option<usize>,
    surface_started: bool,
    surface_finishing: bool,
    aperture: Option<Option<(RowIdentity, usize)>>,
    surfaces: Option<Box<RowCarry<StateSurface>>>,
    apertures: Option<Box<RowCarry<StateFenestration>>>,
    branch: Option<Box<RetainedBranchProjection<ModelGeometryState>>>,
    next_surfaces: Held<PersistentList<StateSurface>>,
    next_apertures: Held<PersistentList<StateFenestration>>,
    old_surfaces: Held<PersistentList<StateSurface>>,
    old_apertures: Held<PersistentList<StateFenestration>>,
    decision: Held<EnergyModelDiff>,
    phase: u8,
    closing: bool,
    flight: Flight,
}

impl GeometryRootPreparation {
    /// 🌱️ Starts an empty, unpublished branch preparation.
    pub fn new() -> Self {
        Self { original: Default::default(), surface: Default::default(), body: None, surface_rank: None, surface_started: false, surface_finishing: false, aperture: None, surfaces: None, apertures: None, branch: None, next_surfaces: Default::default(), next_apertures: Default::default(), old_surfaces: Default::default(), old_apertures: Default::default(), decision: Default::default(), phase: 0, closing: false, flight: Default::default() }
    }

    fn geometry(original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> RetainedCloneRef<'_, ModelGeometryState> {
        original.project(2, |value| value.model.geometry.get())
    }

    fn check(&self, original: RetainedCloneRef<'_, EnergyModelSnapshot>, surface: SurfaceRow<'_>, rank: usize, aperture: Aperture<'_>, body: usize) -> Result<(), ValueError> {
        if self.closing || self.phase >= 99 || !self.flight.idle() || self.body.is_some_and(|value| value != body) || self.surface_rank.is_some_and(|value| value != rank) { return Err(invalid()); }
        original.check_binding(&self.original.0)?;
        surface.check_binding(&self.surface.0)?;
        if self.phase == 7 && !self.apertures.as_ref().ok_or_else(invalid)?.accepts_row() { self.check_aperture(aperture)?; }
        Ok(())
    }

    fn check_aperture(&self, aperture: Aperture<'_>) -> Result<(), ValueError> {
        match self.aperture {
            Some(Some((identity, expected_rank))) => {
                let (row, rank) = aperture.ok_or_else(invalid)?;
                if row.reference_identity() != identity || rank != expected_rank { return Err(invalid()); }
            }
            Some(None) if aperture.is_some() => return Err(invalid()),
            _ => {}
        }
        Ok(())
    }

    /// 🚦️ At this boundary a caller may supply the next aperture or finish with no row.
    pub fn accepts_aperture(&self) -> bool {
        !self.closing && self.phase == 7 && self.apertures.as_ref().is_some_and(|value| value.accepts_row()) && self.flight.idle()
    }

    /// ✅️ The finished diff is still private until its owner takes it.
    pub fn ready(&self) -> bool { !self.closing && self.phase == 99 }

    /// 📏️ Quotes the next row carry, paired exchange or branch sealing action.
    pub fn quote(&self, original: RetainedCloneRef<'_, EnergyModelSnapshot>, surface: SurfaceRow<'_>, rank: usize, aperture: Aperture<'_>, body: usize, max: u64) -> Result<Quote, ValueError> {
        self.check(original, surface, rank, aperture, body)?;
        let geometry = Self::geometry(original);
        let nested_body = body.saturating_sub(1);
        match self.phase {
            0 => Ok((nested(scalar(original.binding_copy_bytes() + 2 * size_of::<usize>()), 1)?, original.binding_work_demand(&self.original.0)?)),
            1 => Ok((nested(scalar(surface.binding_copy_bytes()), 1)?, surface.binding_work_demand(&self.surface.0)?)),
            2 => Ok((birth::<RowCarry<StateSurface>>(), 1)),
            3 => {
                let carry = self.surfaces.as_ref().ok_or_else(invalid)?;
                let finishing = if carry.accepts_row() { self.surface_started } else { self.surface_finishing };
                let row = if finishing { None } else { Some(surface) };
                let position = row.map(|_| rank);
                let (demand, work) = carry.quote(geometry.project(0, |value| &value.surfaces), row, position, nested_body, max)?;
                Ok((nested(demand, 1 + 2 * size_of::<bool>())?, work))
            }
            4 => { let (demand, work) = self.surfaces.as_ref().ok_or_else(invalid)?.take_quote(nested_body)?; Ok((nested(demand, 2 * size_of::<Option<PersistentList<StateSurface>>>() + 1)?, work)) }
            5 => Ok((Cursor::demand(&self.surfaces, body)?, Cursor::work(&self.surfaces, body)?)),
            6 => Ok((birth::<RowCarry<StateFenestration>>(), 1)),
            7 => {
                let carry = self.apertures.as_ref().ok_or_else(invalid)?;
                let (row, position) = aperture.map_or((None, None), |(row, rank)| (Some(row), Some(rank)));
                let (demand, work) = carry.quote(geometry.project(1, |value| &value.fenestrations), row, position, nested_body, max)?;
                Ok((nested(demand, 2 * size_of::<Option<Option<(RowIdentity, usize)>>>() + 1)?, work))
            }
            8 => { let (demand, work) = self.apertures.as_ref().ok_or_else(invalid)?.take_quote(nested_body)?; Ok((nested(demand, 2 * size_of::<Option<PersistentList<StateFenestration>>>() + 1)?, work)) }
            9 => Ok((Cursor::demand(&self.apertures, body)?, Cursor::work(&self.apertures, body)?)),
            10 => Ok((birth::<RetainedBranchProjection<ModelGeometryState>>(), 1)),
            11 | 15 => { let stage = self.branch.as_ref().ok_or_else(invalid)?; Ok((nested(stage.demand(geometry, nested_body, max)?, 1)?, stage.advance_work_demand(geometry, nested_body, max)?)) }
            12 => Ok((nested(RetainedBranchProjection::<ModelGeometryState>::exchange_demand::<PersistentList<StateSurface>>(), 1)?, 1)),
            13 => Ok((nested(RetainedBranchProjection::<ModelGeometryState>::exchange_demand::<PersistentList<StateFenestration>>(), 1)?, 1)),
            14 => Ok((scalar(1), 1)),
            16 => Ok((nested(self.branch.as_ref().ok_or_else(invalid)?.take_demand()?, 2 * size_of::<EnergyModelDiff>() + 2 * size_of::<Option<EnergyModelDiff>>() + 1)?, 1)),
            17 => Ok((Cursor::demand(&self.branch, body)?, Cursor::work(&self.branch, body)?)),
            _ => Err(invalid()),
        }
    }

    /// 🪡️ Advances one paid preparation action while preserving every unpublished root.
    pub fn advance_reply<'r>(&mut self, original: RetainedCloneRef<'_, EnergyModelSnapshot>, surface: SurfaceRow<'_>, rank: usize, aperture: Aperture<'_>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        if recover {
            if self.body != Some(body) || self.surface_rank != Some(rank) { return Err(invalid()); }
            original.check_binding(&self.original.0)?;
            surface.check_binding(&self.surface.0)?;
            if self.phase == 7 { self.check_aperture(aperture)?; }
        }
        let quote = if recover { None } else { Some(self.quote(original, surface, rank, aperture, body, max)) };
        let grant = effect.grant();
        let nested_body = body.saturating_sub(1);
        custody::gated(effect, reply, quote, max, |effect, work| {
            let mut progress = receipt(scalar(1));
            let geometry = Self::geometry(original);
            match self.phase {
                0 => { let extra = 1 + 2 * size_of::<usize>(); progress = add(bind(original, &mut self.original, &mut effect.nested(child(grant, extra)), work)?, extra)?; self.body = Some(body); self.surface_rank = Some(rank); self.phase = 1; }
                1 => { progress = add(bind(surface, &mut self.surface, &mut effect.nested(child(grant, 1)), work)?, 1)?; self.phase = 2; }
                2 => { self.surfaces = Some(Box::default()); self.phase = 3; progress = receipt(birth::<RowCarry<StateSurface>>()); }
                3 => {
                    let carry = self.surfaces.as_mut().ok_or_else(invalid)?;
                    let at_boundary = carry.accepts_row();
                    if at_boundary && !recover {
                        self.surface_finishing = self.surface_started;
                        self.surface_started = true;
                    }
                    let row = if self.surface_finishing { None } else { Some(surface) };
                    let position = row.map(|_| rank);
                    let rows = geometry.project(0, |value| &value.surfaces);
                    let extra = 1 + 2 * size_of::<bool>();
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| carry.advance_reply(rows, row, position, nested_body, max, &mut effect.nested(child(grant, extra)), reply, false),
                        carry.advance_reply(rows, row, position, nested_body, max, &mut effect.nested(child(grant, extra)), reply, true));
                    progress = add(step?.progress(), extra)?;
                    if carry.ready() { self.phase = 4; }
                }
                4 => { let extra = 2 * size_of::<Option<PersistentList<StateSurface>>>() + 1; let carry = self.surfaces.as_mut().ok_or_else(invalid)?; let (value, paid) = carry.take(nested_body, &mut effect.nested(child(grant, extra)), work)?; progress = add(paid, extra)?; if let Some(value) = value { self.next_surfaces.set(value); carry.begin_close(); self.phase = 5; } }
                5 => { progress = custody::finish(&mut self.flight, &mut self.surfaces, body, effect, work, recover)?.progress(); if self.surfaces.is_none() { self.phase = 6; } }
                6 => { self.apertures = Some(Box::default()); self.phase = 7; progress = receipt(birth::<RowCarry<StateFenestration>>()); }
                7 => {
                    let carry = self.apertures.as_mut().ok_or_else(invalid)?;
                    let at_boundary = carry.accepts_row();
                    if at_boundary && !recover { self.aperture = Some(aperture.map(|(row, rank)| (row.reference_identity(), rank))); }
                    let (row, position) = aperture.map_or((None, None), |(row, rank)| (Some(row), Some(rank)));
                    let rows = geometry.project(1, |value| &value.fenestrations);
                    let extra = 2 * size_of::<Option<Option<(RowIdentity, usize)>>>() + 1;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| carry.advance_reply(rows, row, position, nested_body, max, &mut effect.nested(child(grant, extra)), reply, false),
                        carry.advance_reply(rows, row, position, nested_body, max, &mut effect.nested(child(grant, extra)), reply, true));
                    progress = add(step?.progress(), extra)?;
                    if carry.ready() { self.aperture = None; self.phase = 8; }
                }
                8 => { let extra = 2 * size_of::<Option<PersistentList<StateFenestration>>>() + 1; let carry = self.apertures.as_mut().ok_or_else(invalid)?; let (value, paid) = carry.take(nested_body, &mut effect.nested(child(grant, extra)), work)?; progress = add(paid, extra)?; if let Some(value) = value { self.next_apertures.set(value); carry.begin_close(); self.phase = 9; } }
                9 => { progress = custody::finish(&mut self.flight, &mut self.apertures, body, effect, work, recover)?.progress(); if self.apertures.is_none() { self.phase = 10; } }
                10 => { self.branch = Some(Box::new(RetainedBranchProjection::new())); self.phase = 11; progress = receipt(birth::<RetainedBranchProjection<ModelGeometryState>>()); }
                11 | 15 => {
                    let stage = self.branch.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| stage.advance_reply(geometry, nested_body, max, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(geometry, nested_body, max, &mut effect.nested(child(grant, 1)), reply, true));
                    progress = add(step?.progress(), 1)?;
                    if self.phase == 11 && stage.raw_ready() { self.phase = 12; } else if self.phase == 15 && stage.ready() { self.phase = 16; }
                }
                12 => { let Self { branch, next_surfaces, old_surfaces, .. } = self; progress = add(branch.as_mut().ok_or_else(invalid)?.exchange(|value| &mut value.surfaces, next_surfaces.slot(), old_surfaces.slot(), &mut effect.nested(child(grant, 1)))?.1, 1)?; self.phase = 13; }
                13 => { let Self { branch, next_apertures, old_apertures, .. } = self; progress = add(branch.as_mut().ok_or_else(invalid)?.exchange(|value| &mut value.fenestrations, next_apertures.slot(), old_apertures.slot(), &mut effect.nested(child(grant, 1)))?.1, 1)?; self.phase = 14; }
                14 => { self.branch.as_mut().ok_or_else(invalid)?.begin_seal()?; self.phase = 15; }
                16 => { let extra = 2 * size_of::<EnergyModelDiff>() + 2 * size_of::<Option<EnergyModelDiff>>() + 1; let stage = self.branch.as_mut().ok_or_else(invalid)?; let (value, paid) = stage.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; let mut diff = EnergyModelDiff::default(); diff.model.geometry = Some(value); self.decision.set(diff); stage.begin_close(); self.phase = 17; progress = add(paid, extra)?; }
                17 => { progress = custody::finish(&mut self.flight, &mut self.branch, body, effect, work, recover)?.progress(); if self.branch.is_none() { self.phase = 99; } }
                _ => return Err(invalid().into()),
            }
            Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }

    /// 📤️ Quotes transfer of the finished private diff.
    pub fn take_quote(&self) -> Result<Quote, ValueError> {
        if !self.ready() || self.decision.is_none() || !self.flight.idle() { return Err(invalid()); }
        Ok((scalar(2 * size_of::<Option<EnergyModelDiff>>() + 1), 1))
    }

    /// 📦️ Transfers the one complete geometry diff to its caller.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(EnergyModelDiff, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = self.take_quote()?;
        if effect.remaining_work_units()? < work || !retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); }
        if !effect.performed(work)? { return Err(invalid()); }
        self.phase = 100;
        Ok(Some((self.decision.take().ok_or_else(invalid)?, receipt(demand))))
    }

    /// 🧹️ Retires every staged, displaced and bound owner on cancellation.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    custody_impl!(branch, surfaces, apertures, next_surfaces, next_apertures, old_surfaces, old_apertures, decision, surface, original);
}

impl Cursor for GeometryRootPreparation {
    fn mark(&mut self) { self.begin_close(); }
    fn finished(&self) -> bool { self.terminal_is_empty() }
    fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.close_demand(body) }
    fn work(&self, body: usize) -> Result<u64, ValueError> { self.close_work_demand(body) }
    fn birth(&self) -> bool { self.requires_original_birth() }
    fn control(&self) -> bool { self.requires_original_control() }
    fn birth_step(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_framework_value::OriginalRetirementPoll { self.close_original_birth_step(original, grant) }
    fn close<'r>(&mut self, original: Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        match (original, recover) {
            (None, false) => self.close_into(body, effect, reply),
            (None, true) => self.recover_close_into(body, effect, reply),
            (Some(original), false) => self.close_original_into(original, body, effect, reply),
            (Some(original), true) => self.recover_close_original_into(original, body, effect, reply),
        }
    }
}
