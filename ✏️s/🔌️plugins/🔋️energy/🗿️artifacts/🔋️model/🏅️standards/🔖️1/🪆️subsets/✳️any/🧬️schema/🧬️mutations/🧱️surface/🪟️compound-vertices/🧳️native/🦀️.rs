//! 🪟️ Prepares a validated compound host, ordered aperture rows and one exact inverse.
use semio_s_artifact_energy_model_native_mutations_lifecycle::plane::{CompoundGeometryValidation, OriginalFenestrationPlane};
use super::{CompoundApertureVertices, ReplaceSurfaceWithApertures, inverse_owner::CompoundApertureInverse};
use crate::{diff::original::EnergyModelDiff, snapshot::{original::EnergyModelSnapshot, state::StateFenestration}};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, retained_clone::{RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}, shared_issuance::SealedShared};
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_energy_model_native_mutations::{custody::{self, Bound, Cursor, Held, Sourced}, leaf::{RowFieldPreparation, RowLeafPreparation, RowLeafSpec}, retained::{Done, Flight, Reply}, row::{GeometryRootPreparation, GeometryVertexRowPreparation, RowOutcome}, scalar::{Quote, add, bind, birth, child, invalid, nested, receipt, scalar}, target::ArtifactOperationTargets};
use std::mem::size_of;

#[path = "🏠️host/🦀️.rs"]
mod host;
use host::CompoundHostPreparation;
type Vertices = Vec<[f64; 3]>;
type Rows = PagedList<CompoundApertureVertices, {usize::MAX}>;

/// 📐️ Uses the same host-plane arithmetic as the reference model.
pub struct CompoundPlane;
impl OriginalFenestrationPlane for CompoundPlane {
    const TOLERANCE: f64 = crate::model::FENESTRATION_PLANE_TOLERANCE_M;
    fn accumulate(sum: &mut [f64; 3], a: [f64; 3], b: [f64; 3]) { crate::geometry::accumulate_polygon_normal(sum, a, b); }
    fn normal(sum: [f64; 3]) -> [f64; 3] { crate::geometry::normalize_polygon_normal(sum) }
}
type Validation = CompoundGeometryValidation<ReplaceSurfaceWithApertures, CompoundPlane>;

/// 🧳️ Keeps every unpublished row, inverse and original authority in one retained operation.
pub struct CompoundGeometryPreparation {
    input: Bound,
    original: Bound,
    validation: Option<Box<Validation>>,
    host: Option<Box<CompoundHostPreparation>>,
    inverse: Option<Box<CompoundApertureInverse>>,
    root: Option<Box<GeometryRootPreparation>>,
    aperture: Option<Box<GeometryVertexRowPreparation<StateFenestration>>>,
    aperture_source: Sourced<SealedShared<StateFenestration>>,
    diff: Held<EnergyModelDiff>,
    old_host: Held<Vertices>,
    old_apertures: Held<Rows>,
    host_rank: usize,
    row: usize,
    scan: usize,
    selected: usize,
    started: bool,
    outcome: Option<RowOutcome>,
    phase: u8,
    closing: bool,
    flight: Flight,
}
impl CompoundGeometryPreparation {
    fn host(&self) -> Result<&CompoundHostPreparation, ValueError> { self.host.as_deref().ok_or_else(invalid) }
    fn root(&self) -> Result<&GeometryRootPreparation, ValueError> { self.root.as_deref().ok_or_else(invalid) }
    fn row<'a>(&self, original: RetainedCloneRef<'a, EnergyModelSnapshot>) -> RetainedCloneRef<'a, StateFenestration> {
        let rank = self.row;
        original.project(2, |value| value.model.geometry.get()).project(1, |value| &value.fenestrations).project(rank, |rows| rows.get(rank).expect("validated original aperture rank"))
    }
    fn vertices<'a>(&self, input: RetainedCloneRef<'a, ReplaceSurfaceWithApertures>) -> RetainedCloneRef<'a, Vertices> {
        let index = self.selected;
        input.project(index + 1, |value| &value.apertures[index].new_vertices_m)
    }
    fn selection(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, include_input: bool) -> Result<u64, ValueError> {
        let rows = &original.get().model.geometry.get().fenestrations;
        let row = if self.row < rows.len() { rows.rank_observation_work_demand(self.row)? } else { 1 };
        let index = if include_input && self.scan < input.get().apertures.len() { input.get().apertures.get_source_work_demand(self.scan).map_err(|_| invalid())? } else { 0 };
        row.checked_add(index).and_then(|work| work.checked_mul(4)).and_then(|work| work.checked_add(16)).ok_or_else(invalid)
    }
    fn selected_work(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, with_input: bool) -> Result<u64, ValueError> {
        let row = original.get().model.geometry.get().fenestrations.rank_observation_work_demand(self.row)?;
        let index = if with_input { input.get().apertures.get_source_work_demand(self.selected).map_err(|_| invalid())? } else { 0 };
        row.checked_add(index).and_then(|work| work.checked_mul(4)).and_then(|work| work.checked_add(16)).ok_or_else(invalid)
    }
    fn aperture_source(&self) -> Result<RetainedCloneRef<'_, SealedShared<StateFenestration>>, ValueError> { Ok(self.aperture_source.get().ok_or_else(invalid)?.borrow()) }
    fn close_aperture_quote(&self, body: usize) -> Result<Quote, ValueError> { let items: [&dyn Cursor; 2] = [&self.aperture_source, &self.aperture]; Ok((custody::chain_demand(&items, body)?, custody::chain_work(&items, body)?)) }
    fn checked(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> Result<(), ValueError> { input.check_binding(&self.input.0)?; original.check_binding(&self.original.0)?; Ok(()) }
    fn child_quote(demand: RetirementDemand, work: u64, overhead: u64) -> Result<Quote, ValueError> { Ok((nested(demand, 1)?, overhead.checked_add(work).ok_or_else(invalid)?)) }
    fn quote_inner(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64) -> Result<Quote, ValueError> {
        if self.closing || self.phase >= 99 || !self.flight.idle() { return Err(invalid()); }
        self.checked(input, original)?;
        let nested_body = body.saturating_sub(1);
        match self.phase {
            0 => Ok((nested(scalar(input.binding_copy_bytes()), 1)?, input.binding_work_demand(&self.input.0)?)),
            1 => Ok((nested(scalar(original.binding_copy_bytes()), 1)?, original.binding_work_demand(&self.original.0)?)),
            2 => Ok((birth::<Validation>(), 1)),
            3 => { let (d, w) = self.validation.as_ref().ok_or_else(invalid)?.quote(input, original, nested_body)?; Self::child_quote(d, w, 1) },
            4 => Ok((birth::<CompoundHostPreparation>(), 1)),
            5 => { let (d, w) = self.host()?.quote(input, original, nested_body, max.saturating_sub(1))?; Self::child_quote(d, w, 1) },
            6 => Ok((birth::<CompoundApertureInverse>(), 1)),
            7 => Ok((birth::<GeometryRootPreparation>(), 1)),
            8 | 20 => { let (d, w) = self.root()?.quote(original, self.host()?.surface()?, self.host_rank, None, nested_body, max.saturating_sub(1))?; Self::child_quote(d, w, 1) },
            13 => Ok((scalar(4 * size_of::<usize>() + 2), self.selection(input, original, true)?)),
            14 => { let overhead = self.selected_work(input, original, false)?; let (d, w) = self.inverse.as_ref().ok_or_else(invalid)?.quote(self.row(original), nested_body, max.saturating_sub(overhead))?; Self::child_quote(d, w, overhead) },
            15 => Ok((birth::<GeometryVertexRowPreparation<StateFenestration>>(), 1)),
            16 => { let overhead = self.selected_work(input, original, true)?; let (d, w) = self.aperture.as_ref().ok_or_else(invalid)?.quote(self.vertices(input), self.row(original), nested_body, max.saturating_sub(overhead))?; Self::child_quote(d, w, overhead) },
            17 => { let (d, w) = self.aperture.as_ref().ok_or_else(invalid)?.take_quote()?; Ok((nested(d, 2 * size_of::<Sourced<SealedShared<StateFenestration>>>() + 1)?, w)) },
            18 => { let (d, w) = self.root()?.quote(original, self.host()?.surface()?, self.host_rank, Some((self.aperture_source()?, self.row)), nested_body, max.saturating_sub(1))?; Self::child_quote(d, w, 1) },
            19 => self.close_aperture_quote(body),
            21 => { let (d, w) = self.root()?.take_quote()?; Ok((nested(d, 2 * size_of::<Option<EnergyModelDiff>>() + 1)?, w)) },
            22 => { let (d, w) = self.inverse.as_ref().ok_or_else(invalid)?.take_quote()?; Ok((nested(d, 2 * size_of::<Option<Rows>>() + 1)?, w)) },
            23 => { let (d, w) = self.host()?.inverse_quote()?; Ok((nested(d, 2 * size_of::<Option<Vertices>>() + 1)?, w)) },
            _ => Err(invalid()),
        }
    }
    fn advance_inner<'r>(&mut self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        if recover { self.checked(input, original)?; }
        let quote = if recover { None } else { Some(self.quote_inner(input, original, body, max)) };
        let grant = effect.grant();
        let nested_body = body.saturating_sub(1);
        custody::gated(effect, reply, quote, max, |effect, work| {
            let progress = match self.phase {
                0 => { let progress = bind(input, &mut self.input, &mut effect.nested(child(grant, 1)), work)?; self.phase = 1; add(progress, 1)? },
                1 => { let progress = bind(original, &mut self.original, &mut effect.nested(child(grant, 1)), work)?; self.phase = 2; add(progress, 1)? },
                2 => { self.validation = Some(Box::new(Validation::new())); self.phase = 3; receipt(birth::<Validation>()) },
                3 => {
                    let stage = self.validation.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| stage.advance_reply(input, original, nested_body, max, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(input, original, nested_body, max, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?;
                    if let Some(result) = stage.result() { if let Some(reason) = result { self.outcome = Some(reason); self.phase = 99; } else if !stage.changed().ok_or_else(invalid)? { self.outcome = Some(RowOutcome::Unchanged); self.phase = 99; } else { self.host_rank = stage.validated_host_rank().ok_or_else(invalid)?; self.phase = 4; } }
                    progress
                },
                4 => { self.host = Some(Box::new(CompoundHostPreparation::new(self.host_rank))); self.phase = 5; receipt(birth::<CompoundHostPreparation>()) },
                5 => {
                    let stage = self.host.as_mut().ok_or_else(invalid)?; let budget = max.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 2, body, budget, None, *work,
                        |reply| stage.advance_reply(input, original, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(input, original, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?; if stage.ready() { self.phase = 6; } progress
                },
                6 => { self.inverse = Some(Box::new(CompoundApertureInverse::new(input.get().apertures.len()))); self.phase = 7; receipt(birth::<CompoundApertureInverse>()) },
                7 => { self.root = Some(Box::new(GeometryRootPreparation::new())); self.phase = 8; receipt(birth::<GeometryRootPreparation>()) },
                8 | 20 => {
                    let surface = self.host.as_ref().ok_or_else(invalid)?.surface()?; let stage = self.root.as_mut().ok_or_else(invalid)?; let budget = max.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 3, body, budget, None, *work,
                        |reply| stage.advance_reply(original, surface, self.host_rank, None, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(original, surface, self.host_rank, None, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?;
                    if self.phase == 8 && stage.accepts_aperture() { self.phase = 13; } else if self.phase == 20 && stage.ready() { self.phase = 21; }
                    progress
                },
                13 => {
                    let rows = &original.get().model.geometry.get().fenestrations;
                    if self.row == rows.len() { self.phase = 20; }
                    else if self.scan == input.get().apertures.len() { self.row += 1; self.scan = 0; }
                    else if rows.get(self.row).ok_or_else(invalid)?.id == input.get().apertures[self.scan].id { self.selected = self.scan; self.started = false; self.phase = 14; }
                    else { self.scan += 1; }
                    receipt(scalar(4 * size_of::<usize>() + 2))
                },
                14 => {
                    let overhead = self.selected_work(input, original, false)?; let budget = max.saturating_sub(overhead); let row = self.row(original); let stage = self.inverse.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 4, body, budget, None, *work,
                        |reply| stage.advance_reply(row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?; if !stage.accepts_row() { self.started = true; } if self.started && (stage.accepts_row() || stage.ready()) { self.started = false; self.phase = 15; } progress
                },
                15 => { self.aperture = Some(Box::new(GeometryVertexRowPreparation::new())); self.phase = 16; receipt(birth::<GeometryVertexRowPreparation<StateFenestration>>()) },
                16 => {
                    let overhead = self.selected_work(input, original, true)?; let budget = max.saturating_sub(overhead); let row = self.row(original); let vertices = self.vertices(input); let stage = self.aperture.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 5, body, budget, None, *work,
                        |reply| stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?; if stage.ready() { self.phase = 17; } progress
                },
                17 => { let extra = 2 * size_of::<Sourced<SealedShared<StateFenestration>>>() + 1; let (value, progress) = self.aperture.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; self.aperture_source = value; self.started = false; self.phase = 18; add(progress, extra)? },
                18 => {
                    let surface = self.host.as_ref().ok_or_else(invalid)?.surface()?; let aperture = self.aperture_source.get().ok_or_else(invalid)?.borrow(); let stage = self.root.as_mut().ok_or_else(invalid)?; let budget = max.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 6, body, budget, None, *work,
                        |reply| stage.advance_reply(original, surface, self.host_rank, Some((aperture, self.row)), nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(original, surface, self.host_rank, Some((aperture, self.row)), nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let step = step?; let progress = add(step.progress(), 1)?; if step.progress() != RetainedCloneProgress::default() || !stage.accepts_aperture() { self.started = true; }
                    if self.started && stage.accepts_aperture() { self.aperture.as_mut().ok_or_else(invalid)?.begin_close(); self.started = false; self.phase = 19; }
                    progress
                },
                19 => {
                    let step = custody::chain_step(&mut self.flight, &mut [&mut self.aperture_source as &mut dyn Cursor, &mut self.aperture as &mut dyn Cursor], None, body, effect, work, recover)?;
                    if self.aperture_source.finished() && self.aperture.is_none() { self.row += 1; self.scan = 0; self.phase = 13; }
                    step.progress()
                },
                21 => { let extra = 2 * size_of::<Option<EnergyModelDiff>>() + 1; let (value, progress) = self.root.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; self.diff.set(value); self.phase = 22; add(progress, extra)? },
                22 => { let extra = 2 * size_of::<Option<Rows>>() + 1; let (value, progress) = self.inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; self.old_apertures.set(value); self.phase = 23; add(progress, extra)? },
                23 => { let extra = 2 * size_of::<Option<Vertices>>() + 1; let (value, progress) = self.host.as_mut().ok_or_else(invalid)?.take_inverse(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; self.old_host.set(value); self.outcome = Some(RowOutcome::Changed); self.phase = 99; add(progress, extra)? },
                _ => return Err(invalid().into()),
            };
            Ok(if self.phase == 99 { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }
    fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    semio_s_artifact_energy_model_native_mutations::custody_impl!(aperture_source, aperture, root, inverse, host, validation, diff, old_host, old_apertures, input, original);
}

impl Cursor for CompoundGeometryPreparation {
    fn mark(&mut self) { self.begin_close(); }
    fn finished(&self) -> bool { self.terminal_is_empty() }
    fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.close_demand(body) }
    fn work(&self, body: usize) -> Result<u64, ValueError> { self.close_work_demand(body) }
    fn birth(&self) -> bool { self.requires_original_birth() }
    fn control(&self) -> bool { self.requires_original_control() }
    fn birth_step(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_framework_value::OriginalRetirementPoll { self.close_original_birth_step(original, grant) }
    fn close<'r>(&mut self, original: Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (original, recover) { (None, false) => self.close_into(body, effect, reply), (None, true) => self.recover_close_into(body, effect, reply), (Some(original), false) => self.close_original_into(original, body, effect, reply), (Some(original), true) => self.recover_close_original_into(original, body, effect, reply) } }
}

impl RowFieldPreparation for CompoundGeometryPreparation {
    type Input = ReplaceSurfaceWithApertures;
    type Inverse = (Vertices, Rows);
    fn new() -> Self { Self { input: Default::default(), original: Default::default(), validation: None, host: None, inverse: None, root: None, aperture: None, aperture_source: Default::default(), diff: Default::default(), old_host: Default::default(), old_apertures: Default::default(), host_rank: 0, row: 0, scan: 0, selected: 0, started: false, outcome: None, phase: 0, closing: false, flight: Default::default() } }
    fn check(&self, input: RetainedCloneRef<'_, Self::Input>, key: Option<RetainedCloneRef<'_, u32>>, original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> Result<(), ValueError> { if key.is_some() { return Err(invalid()); } self.checked(input, original) }
    fn quote(&self, input: RetainedCloneRef<'_, Self::Input>, _: Option<RetainedCloneRef<'_, u32>>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64) -> Result<Quote, ValueError> { self.quote_inner(input, original, body, max) }
    fn advance_reply<'r>(&mut self, input: RetainedCloneRef<'_, Self::Input>, _: Option<RetainedCloneRef<'_, u32>>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { self.advance_inner(input, original, body, max, effect, reply, recover) }
    fn ready(&self) -> bool { !self.closing && self.phase == 99 }
    fn outcome(&self) -> Option<RowOutcome> { self.outcome }
    fn take_quote(&self) -> Result<Quote, ValueError> { if !self.ready() || self.diff.is_none() || !self.flight.idle() { return Err(invalid()); } Ok((scalar(2 * size_of::<Option<EnergyModelDiff>>() + 1), 1)) }
    fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(EnergyModelDiff, RetainedCloneProgress)>, ValueError> { let (demand, work) = self.take_quote()?; if effect.remaining_work_units()? < work || !protocol::retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); } if !effect.performed(work)? { return Err(invalid()); } self.phase = 100; Ok(Some((self.diff.take().ok_or_else(invalid)?, receipt(demand)))) }
    fn inverse_quote(&self, _: usize, _: u64) -> Result<Quote, ValueError> { if !self.inverse_ready() { return Err(invalid()); } Ok((scalar(1), 1)) }
    fn inverse_ready(&self) -> bool { !self.closing && self.old_host.is_some() && self.old_apertures.is_some() }
    fn take_inverse_quote(&self) -> Result<Quote, ValueError> { if !self.inverse_ready() || !self.flight.idle() { return Err(invalid()); } Ok((scalar(2 * size_of::<Option<Vertices>>() + 2 * size_of::<Option<Rows>>() + size_of::<(Vertices, Rows)>() + 1), 1)) }
    fn take_inverse(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self::Inverse, RetainedCloneProgress)>, ValueError> { let (demand, work) = self.take_inverse_quote()?; if effect.remaining_work_units()? < work || !protocol::retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); } if !effect.performed(work)? { return Err(invalid()); } Ok(Some(((self.old_host.take().ok_or_else(invalid)?, self.old_apertures.take().ok_or_else(invalid)?), receipt(demand)))) }
}

/// 🪟️ Connects the atomic native core to the ordinary retained mutation contract.
pub struct CompoundGeometryPlan;
impl<M: From<ReplaceSurfaceWithApertures>> RowLeafSpec<ReplaceSurfaceWithApertures, M> for CompoundGeometryPlan {
    type Input = ReplaceSurfaceWithApertures;
    type Inverse = (Vertices, Rows);
    type Core = CompoundGeometryPreparation;
    const INVALID: protocol::RetainedDiagnosticSpec = protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Fatal, "mutation.invariant", "The original and replacement polygons must be valid and planar.");
    const INVALID_CONTEXT: protocol::RetainedDiagnosticSpec = protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Error, "mutation.target-mismatch", "An aperture must belong to and remain in its host plane.");
    const DUPLICATE: protocol::RetainedDiagnosticSpec = protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Error, "mutation.target-mismatch", "A host or aperture identity is not unique.");
    const UNCHANGED: protocol::RetainedDiagnosticSpec = protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Warning, "mutation.no-op", "The host and aperture polygons are already unchanged.");
    const MISSING: protocol::RetainedDiagnosticSpec = protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Error, "mutation.target-missing", "The host or an aperture does not exist.");
    fn input(payload: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>) -> RetainedCloneRef<'_, Self::Input> { payload }
    fn key(_: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>) -> Option<RetainedCloneRef<'_, u32>> { None }
    fn inverse(payload: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, (new_vertices_m, apertures): Self::Inverse) -> M { ReplaceSurfaceWithApertures { id: payload.get().id, new_vertices_m, apertures }.into() }
    fn diagnostic_targets(payload: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, _: RowOutcome) -> Result<[protocol::RetainedDiagnosticTarget<'_>; 1], ValueError> { Ok([protocol::RetainedDiagnosticTarget::Unsigned(payload.project(usize::MAX, |value| &value.id.0))]) }
}
impl<M> protocol::RetainedMutationLeaf<EnergyModelSnapshot, M> for ReplaceSurfaceWithApertures
where M: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<ReplaceSurfaceWithApertures> + Send + 'static {
    type Preparation = RowLeafPreparation<Self, M, CompoundGeometryPlan>;
}
impl<M> protocol::MutationKind<EnergyModelSnapshot, M> for ReplaceSurfaceWithApertures
where M: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<ReplaceSurfaceWithApertures> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "surface", kind: "replace-surface-with-apertures", record: "ReplacedSurfaceWithApertures" };
    fn label(&self) -> protocol::LocalizedLabel { protocol::LocalizedLabel::native("Replace surface and aperture polygons", "Oberflächen- und Öffnungspolygone ersetzen") }
    fn target(&self) -> Vec<String> { vec![self.id.0.to_string()] }
}
impl ArtifactOperationTargets for ReplaceSurfaceWithApertures {
    fn len(&self) -> usize { 1 }
    fn segment_len(&self, index: usize) -> Result<usize, ValueError> { semio_s_artifact_energy_model_native_mutations::target::unsigned_len(self.id.0, index) }
    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> { semio_s_artifact_energy_model_native_mutations::target::read_unsigned(self.id.0, index, offset, output) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
