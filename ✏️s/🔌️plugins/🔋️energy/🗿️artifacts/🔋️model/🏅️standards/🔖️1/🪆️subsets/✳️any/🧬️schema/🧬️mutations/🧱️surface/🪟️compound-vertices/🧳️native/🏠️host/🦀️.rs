//! 🏠️ Prepares the original host preimage and its unpublished replacement row together.
use super::super::ReplaceSurfaceWithApertures;
use crate::snapshot::{original::EnergyModelSnapshot, state::StateSurface};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, retained_clone::{RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}, shared_issuance::SealedShared};
use semio_s_artifact_energy_model_native_mutations::{custody::{self, Cursor, Held, Sourced}, retained::{Done, Flight, Reply, native_child}, row::GeometryVertexRowPreparation, scalar::{Quote, add, birth, child, invalid, nested, receipt, scalar}};
use std::mem::size_of;

type Vertices = Vec<[f64; 3]>;

/// 🧱️ Retains both the exact original ring and the admitted new host row.
pub struct CompoundHostPreparation {
    prior: Option<Box<protocol::RetainedFieldPreparation<Vertices>>>,
    original_vertices: Held<Vertices>,
    replacement: Option<Box<GeometryVertexRowPreparation<StateSurface>>>,
    surface: Sourced<SealedShared<StateSurface>>,
    rank: usize,
    phase: u8,
    closing: bool,
    flight: Flight,
}
impl CompoundHostPreparation {
    /// 🌱️ Selects the already validated unique original host rank.
    pub fn new(rank: usize) -> Self { Self { prior: None, original_vertices: Default::default(), replacement: None, surface: Default::default(), rank, phase: 0, closing: false, flight: Default::default() } }
    fn row<'a>(&self, original: RetainedCloneRef<'a, EnergyModelSnapshot>) -> RetainedCloneRef<'a, StateSurface> {
        let rank = self.rank;
        original.project(2, |value| value.model.geometry.get()).project(0, |value| &value.surfaces).project(rank, |rows| rows.get(rank).expect("validated original host rank"))
    }
    fn selection(&self, original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> Result<u64, ValueError> {
        original.get().model.geometry.get().surfaces.rank_observation_work_demand(self.rank)?.checked_mul(4).and_then(|work| work.checked_add(8)).ok_or_else(invalid)
    }
    /// ✅️ The admitted replacement and original inverse remain under separate custody.
    pub fn ready(&self) -> bool { !self.closing && self.phase == 6 && self.surface.get().is_some() && self.original_vertices.is_some() }
    /// 📏️ Quotes the next retained host clone, seal, row admission or transfer.
    pub fn quote(&self, payload: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64) -> Result<Quote, ValueError> {
        if self.closing || self.phase >= 6 || !self.flight.idle() { return Err(invalid()); }
        let nested_body = body.saturating_sub(1);
        match self.phase {
            0 => Ok((birth::<protocol::RetainedFieldPreparation<Vertices>>(), 1)),
            1 => { let overhead = self.selection(original)?; let source = self.row(original).project(0, |row| row.vertices_m.get()); let stage = self.prior.as_ref().ok_or_else(invalid)?; let budget = max.saturating_sub(overhead); Ok((nested(stage.demand(source, nested_body, budget)?, 1)?, overhead.checked_add(stage.advance_work_demand(source, nested_body, budget)?).ok_or_else(invalid)?)) },
            2 => Ok((nested(self.prior.as_ref().ok_or_else(invalid)?.exchange_demand()?, 2 * size_of::<Option<Vertices>>() + 1)?, 1)),
            3 => Ok((birth::<GeometryVertexRowPreparation<StateSurface>>(), 1)),
            4 => { let overhead = self.selection(original)?; let budget = max.saturating_sub(overhead); let (demand, work) = self.replacement.as_ref().ok_or_else(invalid)?.quote(payload.project(0, |value| &value.new_vertices_m), self.row(original), nested_body, budget)?; Ok((nested(demand, 1)?, overhead.checked_add(work).ok_or_else(invalid)?)) },
            5 => { let (demand, work) = self.replacement.as_ref().ok_or_else(invalid)?.take_quote()?; Ok((nested(demand, 2 * size_of::<Sourced<SealedShared<StateSurface>>>() + 1)?, work)) },
            _ => Err(invalid()),
        }
    }
    /// 🪡️ Preserves the prior ring while preparing the complete unpublished host row.
    pub fn advance_reply<'r>(&mut self, payload: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let quote = if recover { None } else { Some(self.quote(payload, original, body, max)) };
        let grant = effect.grant();
        let nested_body = body.saturating_sub(1);
        custody::gated(effect, reply, quote, max, |effect, work| {
            let progress = match self.phase {
                0 => { self.prior = Some(Box::default()); self.phase = 1; receipt(birth::<protocol::RetainedFieldPreparation<Vertices>>()) },
                1 => { let overhead = self.selection(original)?; let budget = max.saturating_sub(overhead); let source = self.row(original).project(0, |row| row.vertices_m.get()); let stage = self.prior.as_mut().ok_or_else(invalid)?; let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, budget, None, *work, |reply| stage.advance_into(source, nested_body, budget, &mut effect.nested(child(grant, 1)), reply), stage.recover_advance_into(source, nested_body, budget, &mut effect.nested(child(grant, 1)), reply)); let progress = add(step?.progress(), 1)?; if stage.value().is_some() { self.phase = 2; } progress },
                2 => { let extra = 2 * size_of::<Option<Vertices>>() + 1; let Self { prior, original_vertices, .. } = self; let stage = prior.as_deref_mut().ok_or_else(invalid)?; let step = native_child(effect, work, |effect, reply| stage.take_into(original_vertices.slot(), &mut effect.nested(child(grant, extra)), reply))??; self.phase = 3; add(step.progress(), extra)? },
                3 => { self.replacement = Some(Box::new(GeometryVertexRowPreparation::new())); self.phase = 4; receipt(birth::<GeometryVertexRowPreparation<StateSurface>>()) },
                4 => { let overhead = self.selection(original)?; let budget = max.saturating_sub(overhead); let row = self.row(original); let stage = self.replacement.as_mut().ok_or_else(invalid)?; let vertices = payload.project(0, |value| &value.new_vertices_m); let step = protocol::retained_routed!(self.flight, effect, recover, 2, body, budget, None, *work, |reply| stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false), stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true)); let progress = add(step?.progress(), 1)?; if stage.ready() { self.phase = 5; } progress },
                5 => { let extra = 2 * size_of::<Sourced<SealedShared<StateSurface>>>() + 1; let (value, progress) = self.replacement.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?; self.surface = value; self.phase = 6; add(progress, extra)? },
                _ => return Err(invalid().into()),
            };
            Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }
    /// 👁️ Lends the admitted new row while the compound root is being composed.
    pub fn surface(&self) -> Result<RetainedCloneRef<'_, SealedShared<StateSurface>>, ValueError> { if !self.ready() { return Err(invalid()); } Ok(self.surface.get().ok_or_else(invalid)?.borrow()) }
    /// 📤️ Quotes transfer of the exact old host polygon after publication.
    pub fn inverse_quote(&self) -> Result<Quote, ValueError> { if !self.ready() || !self.flight.idle() { return Err(invalid()); } Ok((scalar(2 * size_of::<Option<Vertices>>() + 1), 1)) }
    /// 🎁️ Transfers the historical polygon without a second copy.
    pub fn take_inverse(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Vertices, RetainedCloneProgress)>, ValueError> { let (demand, work) = self.inverse_quote()?; if effect.remaining_work_units()? < work || !protocol::retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); } if !effect.performed(work)? { return Err(invalid()); } Ok(Some((self.original_vertices.take().ok_or_else(invalid)?, receipt(demand)))) }
    /// 🧹️ Retires partial prior, staged row and admitted source.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    semio_s_artifact_energy_model_native_mutations::custody_impl!(surface, replacement, original_vertices, prior);
}

impl Cursor for CompoundHostPreparation {
    fn mark(&mut self) { self.begin_close(); }
    fn finished(&self) -> bool { self.terminal_is_empty() }
    fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.close_demand(body) }
    fn work(&self, body: usize) -> Result<u64, ValueError> { self.close_work_demand(body) }
    fn birth(&self) -> bool { self.requires_original_birth() }
    fn control(&self) -> bool { self.requires_original_control() }
    fn birth_step(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_framework_value::OriginalRetirementPoll { self.close_original_birth_step(original, grant) }
    fn close<'r>(&mut self, original: Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (original, recover) { (None, false) => self.close_into(body, effect, reply), (None, true) => self.recover_close_into(body, effect, reply), (Some(original), false) => self.close_original_into(original, body, effect, reply), (Some(original), true) => self.recover_close_original_into(original, body, effect, reply) } }
}
