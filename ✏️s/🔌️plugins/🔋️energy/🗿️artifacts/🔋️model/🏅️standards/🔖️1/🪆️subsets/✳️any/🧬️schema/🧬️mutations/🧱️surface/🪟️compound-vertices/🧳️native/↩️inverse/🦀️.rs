//! ↩️ Accumulates already prepared historical aperture owners in individually funded pages.
use super::CompoundApertureVertices;
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}};
use semio_framework_value_persistent::list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};
use semio_s_artifact_energy_model_native_mutations::{custody::{self, Bound, Cursor, Held}, retained::{Done, Flight, Reply, native_child}, scalar::{Quote, add, bind, birth, child, invalid, nested, receipt, scalar}};
use std::mem::size_of;

type Rows = PagedList<CompoundApertureVertices, {usize::MAX}>;
type Vertices = Vec<[f64; 3]>;

/// 🪟️ Prepares one original aperture ring under its exact retained row authority.
pub struct HistoricalAperture {
    original: Bound,
    vertices: Option<Box<protocol::RetainedFieldPreparation<Vertices>>>,
    raw: Held<Vertices>,
    item: Held<CompoundApertureVertices>,
    phase: u8,
    closing: bool,
    flight: Flight,
}
impl HistoricalAperture {
    /// 🌱️ Starts an empty historical row preparation.
    pub fn new() -> Self { Self { original: Default::default(), vertices: None, raw: Default::default(), item: Default::default(), phase: 0, closing: false, flight: Default::default() } }
    fn source<'a>(row: RetainedCloneRef<'a, crate::snapshot::state::StateFenestration>) -> RetainedCloneRef<'a, Vertices> { row.project(0, |value| value.vertices_m.get()) }
    /// ✅️ The complete prior ring is held privately for the paged inverse.
    pub fn ready(&self) -> bool { !self.closing && self.phase == 5 && self.item.is_some() }
    /// 📏️ Quotes the next bound field clone or item construction.
    pub fn quote(&self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body: usize, max: u64) -> Result<Quote, ValueError> {
        if self.closing || self.phase >= 5 || !self.flight.idle() { return Err(invalid()); }
        row.check_binding(&self.original.0)?;
        let nested_body = body.saturating_sub(1);
        match self.phase {
            0 => Ok((nested(scalar(row.binding_copy_bytes()), 1)?, row.binding_work_demand(&self.original.0)?)),
            1 => Ok((birth::<protocol::RetainedFieldPreparation<Vertices>>(), 1)),
            2 => { let stage = self.vertices.as_ref().ok_or_else(invalid)?; let source = Self::source(row); Ok((nested(stage.demand(source, nested_body, max)?, 1)?, stage.advance_work_demand(source, nested_body, max)?)) },
            3 => Ok((nested(self.vertices.as_ref().ok_or_else(invalid)?.exchange_demand()?, 2 * size_of::<Option<Vertices>>() + 1)?, 1)),
            4 => Ok((scalar(2 * size_of::<Option<CompoundApertureVertices>>() + 2 * size_of::<Option<Vertices>>() + 1), 1)),
            _ => Err(invalid()),
        }
    }
    /// 🪡️ Copies one bounded portion of the original ring before constructing its exact inverse row.
    pub fn advance_reply<'r>(&mut self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        if recover { row.check_binding(&self.original.0)?; }
        let quote = if recover { None } else { Some(self.quote(row, body, max)) };
        let grant = effect.grant();
        let nested_body = body.saturating_sub(1);
        custody::gated(effect, reply, quote, max, |effect, work| {
            let progress = match self.phase {
                0 => { let progress = bind(row, &mut self.original, &mut effect.nested(child(grant, 1)), work)?; self.phase = 1; add(progress, 1)? },
                1 => { self.vertices = Some(Box::default()); self.phase = 2; receipt(birth::<protocol::RetainedFieldPreparation<Vertices>>()) },
                2 => {
                    let stage = self.vertices.as_mut().ok_or_else(invalid)?;
                    let source = Self::source(row);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| stage.advance_into(source, nested_body, max, &mut effect.nested(child(grant, 1)), reply),
                        stage.recover_advance_into(source, nested_body, max, &mut effect.nested(child(grant, 1)), reply));
                    let progress = add(step?.progress(), 1)?;
                    if stage.value().is_some() { self.phase = 3; }
                    progress
                },
                3 => {
                    let extra = 2 * size_of::<Option<Vertices>>() + 1;
                    let Self { vertices, raw, .. } = self;
                    let stage = vertices.as_deref_mut().ok_or_else(invalid)?;
                    let step = native_child(effect, work, |effect, reply| stage.take_into(raw.slot(), &mut effect.nested(child(grant, extra)), reply))??;
                    self.phase = 4;
                    add(step.progress(), extra)?
                },
                4 => {
                    let vertices = self.raw.take().ok_or_else(invalid)?;
                    self.item.set(CompoundApertureVertices { id: row.get().id, new_vertices_m: vertices });
                    self.phase = 5;
                    receipt(scalar(2 * size_of::<Option<CompoundApertureVertices>>() + 2 * size_of::<Option<Vertices>>() + 1))
                },
                _ => return Err(invalid().into()),
            };
            Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }
    /// 📤️ Quotes transfer of one prepared original row.
    pub fn take_quote(&self) -> Result<Quote, ValueError> { if !self.ready() || !self.flight.idle() { return Err(invalid()); } Ok((scalar(2 * size_of::<Option<CompoundApertureVertices>>() + 1), 1)) }
    /// 🎁️ Transfers the historical row without re-copying its original vertices.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(CompoundApertureVertices, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = self.take_quote()?;
        if effect.remaining_work_units()? < work || !protocol::retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); }
        if !effect.performed(work)? { return Err(invalid()); }
        self.phase = 6;
        Ok(Some((self.item.take().ok_or_else(invalid)?, receipt(demand))))
    }
    /// 🧹️ Retires every partial original ring under its retained row binding.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    semio_s_artifact_energy_model_native_mutations::custody_impl!(item, raw, vertices, original);
}

impl Cursor for HistoricalAperture {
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

/// 🧳️ Owns the unfinished exact inverse until each historical row has entered its paid page.
pub struct CompoundInverseRows { rows: Held<Rows>, expected: usize, closing: bool, flight: Flight }
impl CompoundInverseRows {
    /// 🌱️ Starts an empty inverse with a fixed number of original rows.
    pub fn new(expected: usize) -> Self { let mut rows = Held::default(); rows.set(Rows::new()); Self { rows, expected, closing: false, flight: Default::default() } }
    /// ✅️ Every expected donor has entered the private inverse.
    pub fn ready(&self) -> bool { !self.closing && self.rows.get().is_some_and(|rows| rows.len() == self.expected) }
    /// 📏️ Quotes the next exact page allocation or donor handoff.
    pub fn quote(&self, donor: &Option<CompoundApertureVertices>) -> Result<Quote, ValueError> {
        if self.closing || self.ready() || donor.is_none() || !self.flight.idle() { return Err(invalid()); }
        let rows = self.rows.get().ok_or_else(invalid)?;
        if rows.len() >= self.expected { return Err(invalid()); }
        if rows.has_reserved_slot() { return Ok((rows.push_reserved_source_demand().map_err(|_| invalid())?, rows.push_reserved_source_work_demand().map_err(|_| invalid())?)); }
        Ok((RetirementDemand { copy_bytes: rows.next_capacity_copy_byte_demand(self.expected).map_err(|_| invalid())?, capacity_bytes: rows.next_exact_capacity_allocation_bytes(self.expected).map_err(|_| invalid())?.ok_or_else(invalid)?, depth: rows.next_capacity_depth_demand(self.expected).map_err(|_| invalid())?, ..Default::default() }, rows.reserve_capacity_one_work_demand(self.expected).map_err(|_| invalid())?))
    }
    /// 🪡️ Preserves the donor on denial and preserves any partial allocation receipt on failure.
    pub fn advance_reply<'r>(&mut self, donor: &mut Option<CompoundApertureVertices>, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let quote = if recover { None } else { Some(self.quote(donor)) };
        custody::gated(effect, reply, quote, max, |effect, _| {
            let rows = self.rows.get_mut().ok_or_else(invalid)?;
            if rows.has_reserved_slot() {
                let turn = rows.push_reserved_effect(donor, effect);
                let progress = turn.result?.progress();
                return Ok(if rows.len() == self.expected { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) });
            }
            let turn = rows.reserve_exact_capacity_one(self.expected, effect);
            let progress = match turn.result {
                Ok(PagedListReservationOutcome::Denied) => return Ok(RetainedCloneStep::Progress(Default::default())),
                Ok(PagedListReservationOutcome::Ready(value)) => RetainedCloneProgress { copied_items: usize::from(value.progressed), copied_bytes: value.placed_bytes, retained_capacity_bytes: value.allocated_bytes, released_bytes: value.released_allocation_bytes },
                Err(PagedListReservationFailure::Work(error)) => return Err(error.into()),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                    let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                    return Err(RetirementPollExit::Failed(OriginalRetirementFailure::from(ValueError::from(error.refusal())).with_retained_progress(progress)));
                }
            };
            Ok(RetainedCloneStep::Progress(progress))
        })
    }
    /// 📤️ Quotes transfer of the complete original inverse sequence.
    pub fn take_quote(&self) -> Result<Quote, ValueError> { if !self.ready() || !self.flight.idle() { return Err(invalid()); } Ok((scalar(2 * size_of::<Option<Rows>>() + 1), 1)) }
    /// 🎁️ Transfers the one complete sequence without flattening its pages.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Rows, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = self.take_quote()?;
        if effect.remaining_work_units()? < work || !protocol::retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); }
        if !effect.performed(work)? { return Err(invalid()); }
        Ok(Some((self.rows.take().ok_or_else(invalid)?, receipt(demand))))
    }
    /// 🧹️ Retires partial pages after denial or cancellation.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    semio_s_artifact_energy_model_native_mutations::custody_impl!(rows);
}

impl Cursor for CompoundInverseRows {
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

/// ↩️ Connects retained historical aperture copies to their private paged inverse.
pub struct CompoundApertureInverse {
    history: Option<Box<HistoricalAperture>>,
    donor: Held<CompoundApertureVertices>,
    rows: CompoundInverseRows,
    phase: u8,
    closing: bool,
    flight: Flight,
}
impl CompoundApertureInverse {
    /// 🌱️ Starts an inverse for exactly the selected original aperture rows.
    pub fn new(expected: usize) -> Self { Self { history: None, donor: Default::default(), rows: CompoundInverseRows::new(expected), phase: if expected == 0 { 99 } else { 0 }, closing: false, flight: Default::default() } }
    /// ✅️ Every selected original row is preserved in order.
    pub fn ready(&self) -> bool { !self.closing && self.phase == 99 && self.rows.ready() }
    /// 📍️ The caller may select the next retained original row at this boundary.
    pub fn accepts_row(&self) -> bool { !self.closing && self.phase == 0 && self.flight.idle() }
    /// 📏️ Quotes the next retained source, inverse page or prior-owner close action.
    pub fn quote(&self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body: usize, max: u64) -> Result<Quote, ValueError> {
        if self.closing || self.phase >= 99 || !self.flight.idle() { return Err(invalid()); }
        if self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; } }
        match self.phase {
            0 => Ok((birth::<HistoricalAperture>(), 1)),
            1 => { let (demand, work) = self.history.as_ref().ok_or_else(invalid)?.quote(row, body.saturating_sub(1), max)?; Ok((nested(demand, 1)?, work)) },
            2 => { let (demand, work) = self.history.as_ref().ok_or_else(invalid)?.take_quote()?; Ok((nested(demand, 2 * size_of::<Option<CompoundApertureVertices>>() + 1)?, work)) },
            3 => { let (demand, work) = self.rows.quote(self.donor.get_opt())?; Ok((nested(demand, 1)?, work)) },
            4 => Ok((Cursor::demand(&self.history, body)?, Cursor::work(&self.history, body)?)),
            _ => Err(invalid()),
        }
    }
    /// 🪡️ Preserves the same original row and donated inverse through every suspended step.
    pub fn advance_reply<'r>(&mut self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        if recover && self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; } }
        let quote = if recover { None } else { Some(self.quote(row, body, max)) };
        let grant = effect.grant();
        custody::gated(effect, reply, quote, max, |effect, work| {
            let progress = match self.phase {
                0 => { self.history = Some(Box::new(HistoricalAperture::new())); self.phase = 1; receipt(birth::<HistoricalAperture>()) },
                1 => {
                    let history = self.history.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, max, None, *work,
                        |reply| history.advance_reply(row, body.saturating_sub(1), max, &mut effect.nested(child(grant, 1)), reply, false),
                        history.advance_reply(row, body.saturating_sub(1), max, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?;
                    if history.ready() { self.phase = 2; }
                    progress
                },
                2 => {
                    let extra = 2 * size_of::<Option<CompoundApertureVertices>>() + 1;
                    let (value, progress) = self.history.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant, extra)))?.ok_or_else(invalid)?;
                    self.donor.set(value); self.phase = 3; add(progress, extra)?
                },
                3 => {
                    let step = protocol::retained_routed!(self.flight, effect, recover, 2, body, max, None, *work,
                        |reply| self.rows.advance_reply(self.donor.slot(), max, &mut effect.nested(child(grant, 1)), reply, false),
                        self.rows.advance_reply(self.donor.slot(), max, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?;
                    if self.donor.is_none() { self.history.as_mut().ok_or_else(invalid)?.begin_close(); self.phase = 4; }
                    progress
                },
                4 => { let progress = custody::finish(&mut self.flight, &mut self.history, body, effect, work, recover)?.progress(); if self.history.is_none() { self.phase = if self.rows.ready() { 99 } else { 0 }; } progress },
                _ => return Err(invalid().into()),
            };
            Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }
    /// 📤️ Quotes transfer of the finished paged inverse.
    pub fn take_quote(&self) -> Result<Quote, ValueError> { if !self.ready() { return Err(invalid()); } self.rows.take_quote() }
    /// 🎁️ Transfers every prior row without flattening.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Rows, RetainedCloneProgress)>, ValueError> { self.take_quote()?; let result = self.rows.take(effect)?; if result.is_some() { self.phase = 100; } Ok(result) }
    /// 🧹️ Retires partial pages and any original row still held under custody.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    semio_s_artifact_energy_model_native_mutations::custody_impl!(history, donor, rows);
}

impl Cursor for CompoundApertureInverse {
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

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{RetainedWorkOutcome, RetainedWorkPoll, retained_clone::RetainedCloneGrant};
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    #[test]
    fn denied_page_reservation_preserves_the_original_donor() {
        let mut owner = CompoundInverseRows::new(1);
        let mut donor = Some(CompoundApertureVertices { id: crate::model::EntityId(7), new_vertices_m: vec![[0.0, 0.0, 0.0]] });
        let expected = donor.clone();
        let (demand, work) = owner.quote(&donor).unwrap();
        assert!(demand.capacity_bytes > 0);
        let full = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let mut bank = EffectBank::new(Wallet::new(full, 100000));
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes - 1, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let (poll, actual) = bank.run(denied, work, |effect| {
            let mut answer = None;
            let done = crate::retained::slot(&mut answer).and_then(|reply| owner.advance_reply(&mut donor, work, effect, reply, false)).unwrap();
            drop(done);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: answer.take().unwrap(), work: effect.performed_work().into() })
        });
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("denied reservation must settle") };
        assert_eq!(turn.result.unwrap().progress(), RetainedCloneProgress::default());
        assert_eq!(actual, None);
        assert_eq!(donor, expected);
        assert_eq!(owner.quote(&donor).unwrap(), (demand, work));
        let _ = bank.take_admitted();
        owner.begin_close();
    }

    #[test]
    fn funded_inverse_keeps_multiple_pages_in_original_order() {
        let mut owner = CompoundInverseRows::new(300);
        let full = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
        let mut bank = EffectBank::new(Wallet::new(full, 1000000));
        for id in 0..300 {
            let mut donor = Some(CompoundApertureVertices { id: crate::model::EntityId(id), new_vertices_m: vec![[id as f64, 0.0, 0.0]] });
            for _ in 0..64 {
                if donor.is_none() { break; }
                let (demand, work) = owner.quote(&donor).unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let (poll, actual) = bank.run(grant, work, |effect| {
                    let mut answer = None;
                    let done = crate::retained::slot(&mut answer).and_then(|reply| owner.advance_reply(&mut donor, work, effect, reply, false)).unwrap();
                    drop(done);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result: answer.take().unwrap(), work: effect.performed_work().into() })
                });
                let RetainedWorkPoll::Complete(turn) = poll else { panic!("funded inverse step must settle") };
                let progress = turn.result.unwrap().progress();
                assert!(progress.fits(grant));
                assert_eq!(actual.unwrap_or(0), progress.retained_capacity_bytes);
                let _ = bank.take_admitted();
            }
            assert!(donor.is_none(), "funded inverse donor did not advance");
        }
        assert!(owner.ready());
        let (demand, work) = owner.take_quote().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let (poll, _) = bank.run(grant, work, |effect| {
            let result = owner.take(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work().into() })
        });
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("inverse transfer must settle") };
        let (rows, _) = turn.result.unwrap().unwrap();
        assert_eq!(rows.len(), 300);
        for (index, row) in rows.iter().enumerate() { assert_eq!(row.id.0 as usize, index); }
        owner.begin_close();
    }
}
