//! 🌿️ Source-bound old cell and typed value for an authored replacement inverse.
use super::{OriginalDirectCellValue, ReplacementInverseParts, ReplacementSelectionSources, StoreReplacementSelection};
use semio_framework_replication_retained::{retained::{conclude, native_child, Done, Flight, Reply, RetainedFieldPreparation}, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose, RetainedCloneRef, admit_retained_clone_progress, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{ManuallyDrop, size_of};

type Source = (u64, usize, usize, usize);
#[derive(Clone, Copy)] enum Stage { Value, Clone, Take, Ready, Transferred }

/// 🔒 Keeps the certified numeric value and the original source-bound XML clone together.
pub struct StoreOriginalCellCapture {
    snapshot: Source, original: Source, issuer: OriginalSourceTurnIssuerIdentity,
    field: RetainedFieldPreparation<XmlNode>, node: ManuallyDrop<Option<XmlNode>>,
    value: ManuallyDrop<Option<XlsxCellValue>>, retirement: RetainedCloneClose,
    flight: Flight, closing: bool, transferred: bool,
}

impl StoreOriginalCellCapture {
    /// 📐 Quotes the original cell projection and fixed field-owner birth.
    pub fn receive_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (child, projected_work) = StoreReplacementSelection::original_node_quote()?;
        let copy_bytes = child.copy_bytes.checked_add(size_of::<Option<Self>>()).ok_or_else(fault)?;
        let work = projected_work.checked_add(RetainedFieldPreparation::<XmlNode>::embedded_birth_work()?).and_then(|n| n.checked_add(5)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, depth: child.depth.checked_add(1).ok_or_else(fault)?, ..child }, work))
    }

    /// 📥 Authenticates the issued original cell before creating its resident field owner.
    pub fn receive(
        selection: &StoreReplacementSelection, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementSelectionSources<'_>,
        original: RetainedCloneRef<'_, XmlNode>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(fault()); }
            let (demand, work) = Self::receive_quote()?;
            if !funded(effect, demand, work)? { return Ok(None); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            let (_, projected_work) = StoreReplacementSelection::original_node_quote()?;
            let grant = effect.grant();
            if grant.maximum_copy_bytes < size_of::<Option<Self>>() || grant.maximum_depth == 0 { return Err(fault()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<Option<Self>>(), maximum_depth: grant.maximum_depth - 1, ..grant };
            if !effect.performed(work - projected_work)? { return Err(fault()); }
            let projected = selection.original_node(snapshot, sources, &mut effect.nested(child));
            if projected.work != u128::from(projected_work) { return Err(projected.result.err().unwrap_or_else(fault)); }
            let (projected, projected_mark) = projected.result?.ok_or_else(fault)?;
            if projected.reference_identity() != original.reference_identity() { return Err(fault().with_retained_progress(projected_mark)); }
            let receipt = progress(demand);
            *output = Some(Self { snapshot: snapshot.reference_identity(), original: original.reference_identity(), issuer,
                field: Default::default(), node: ManuallyDrop::new(None), value: ManuallyDrop::new(None), retirement: RetainedCloneClose::vacant(),
                flight: Default::default(), closing: false, transferred: false });
            Ok(Some(receipt))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn check(&self, selection: &StoreReplacementSelection, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementSelectionSources<'_>, original: RetainedCloneRef<'_, XmlNode>) -> Result<(), ValueError> {
        if self.snapshot != snapshot.reference_identity() || self.original != original.reference_identity() { return Err(fault()); }
        selection.accepted(snapshot, sources)?;
        Ok(())
    }
    fn stage(&self) -> Stage {
        if self.transferred { Stage::Transferred }
        else if self.value.is_none() { Stage::Value }
        else if self.node.is_some() { Stage::Ready }
        else if self.field.value().is_some() { Stage::Take }
        else { Stage::Clone }
    }

    /// 📏 Quotes the selected original value, XML clone or owned transfer.
    pub fn advance_quote(&self, selection: &StoreReplacementSelection, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementSelectionSources<'_>, original: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(selection, snapshot, sources, original)?;
        if self.closing || !self.flight.idle() { return Err(fault()); }
        Ok(match self.stage() {
            Stage::Value => { let mut demand = OriginalDirectCellValue::value_demand(); demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<XlsxCellValue>>()).ok_or_else(fault)?; demand.depth = demand.depth.checked_add(1).ok_or_else(fault)?; (demand, 5) },
            Stage::Clone => (self.field.demand(original, body, maximum)?, self.field.advance_work_demand(original, body, maximum)?),
            Stage::Take => (self.field.exchange_demand()?, 1),
            Stage::Ready | Stage::Transferred => (RetirementDemand::default(), 0),
        })
    }

    /// ⏭ Advances the same issued node clone or stores the selected original value.
    pub fn advance_into<'reply>(
        &mut self, selection: &StoreReplacementSelection, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementSelectionSources<'_>, original: RetainedCloneRef<'_, XmlNode>,
        body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool,
    ) -> Result<Done<'reply>, ValueError> {
        self.check(selection, snapshot, sources, original)?;
        if self.closing || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        let stage = self.stage();
        if !recover {
            let (demand, work) = self.advance_quote(selection, snapshot, sources, original, body, maximum)?;
            if work == 0 || work > maximum || !funded(effect, demand, work)? { return Ok(reply.complete(Ok(pending()))); }
        }
        let before = effect.performed_work();
        let mut recorded = 0;
        if matches!(stage, Stage::Clone) {
            let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
                let step = retained_routed!(self.flight, effect, recover, 1, body, maximum, None, recorded, |child| self.field.advance_into(original, body, maximum, effect, child), self.field.recover_advance_into(original, body, maximum, effect, child))?;
                Ok(RetainedCloneStep::Progress(step.progress()))
            })();
            return conclude(effect, before, result, recorded, |step| step.progress(), reply);
        }
        if recover || !self.flight.idle() { return Err(fault()); }
        let result = match stage {
            Stage::Value => (|| -> Result<RetainedCloneStep, ValueError> {
                let grant = effect.grant();
                if grant.maximum_copy_bytes < size_of::<Option<XlsxCellValue>>() || grant.maximum_depth == 0 { return Err(fault()); }
                let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<Option<XlsxCellValue>>(), maximum_depth: grant.maximum_depth - 1, ..grant };
                let (value, mut mark) = selection.original_value(snapshot, sources, &mut effect.nested(child))?.ok_or_else(fault)?;
                if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
                *self.value = Some(value);
                mark.copied_bytes = mark.copied_bytes.checked_add(size_of::<Option<XlsxCellValue>>()).ok_or_else(fault)?;
                Ok(RetainedCloneStep::Progress(admit_retained_clone_progress(grant, mark, "original cell value")?))
            })(),
            Stage::Take => native_child(effect, &mut recorded, |effect, child| self.field.take_into(&mut self.node, effect, child))?,
            _ => return Err(fault()),
        };
        Ok(reply.complete(result.map(|step| if self.ready() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) }).map_err(Into::into)))
    }

    /// ✅ Reports that both original fields are privately owned and ready for paid handoff.
    pub fn ready(&self) -> bool { !self.closing && !self.transferred && self.node.is_some() && self.value.is_some() && self.flight.idle() }
    /// 📏 Quotes the move into the original inverse frame's existing slots.
    pub fn transfer_quote() -> RetirementDemand { fixed(2 * size_of::<Option<XmlNode>>() + 2 * size_of::<Option<XlsxCellValue>>() + size_of::<bool>()) }
    /// 📦 Moves both authenticated original fields without cloning either value.
    pub fn transfer<M>(&mut self, output: &mut ReplacementInverseParts<M, XlsxCellValue>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.ready() || output.original.is_some() || output.value.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        let demand = Self::transfer_quote();
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        output.original = self.node.take(); output.value = self.value.take(); self.transferred = true;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 🛑 Begins source-free paid retirement after an outstanding clone has settled.
    pub fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        if !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return RetainedWorkOutcome { result: Err(fault()), work: 0 }; }
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing, effect)
    }
    /// 📏 Quotes the retained value, node, or native field's next close.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing || !self.flight.idle() { return Err(fault()); }
        if !self.retirement.is_empty() || self.node.is_some() { return owner_quote(&self.retirement, &self.node, body); }
        if self.value.is_some() { return owner_quote(&self.retirement, &self.value, body); }
        if !self.field.terminal_is_empty() { return Ok(if self.field.close_started() { (self.field.close_demand(body)?, self.field.close_work_demand(body)?) } else { (self.field.begin_close_demand(), self.field.begin_close_work_demand()) }); }
        Ok((RetirementDemand::default(), 0))
    }
    /// 👶 Reports whether the selected child needs original native birth.
    pub fn requires_original_birth(&self) -> bool {
        if !self.retirement.is_empty() { self.retirement.requires_original_birth() }
        else { self.node.is_none() && self.value.is_none() && self.field.close_started() && self.field.requires_original_birth() }
    }
    /// 🪢 Reports whether the selected child needs its original close loan.
    pub fn requires_original_control(&self) -> bool {
        if !self.retirement.is_empty() { self.retirement.requires_original_control() }
        else { self.node.is_none() && self.value.is_none() && self.field.close_started() && self.field.requires_original_control() }
    }
    /// 👶 Continues the selected native birth under the same original loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        if !self.retirement.is_empty() { self.retirement.step_original_birth(original, grant) } else { self.field.close_original_birth_step(original, grant) }
    }
    /// ♻ Closes and recovers one selected child without reborrowing original sources.
    pub fn close_into<'reply>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool) -> Result<Done<'reply>, ValueError> {
        if !self.closing || !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if !self.retirement.is_empty() { return match (original, recover) {
            (Some(loan), false) => self.retirement.step_original_into(loan, body, effect, reply.progress()),
            (Some(loan), true) => self.retirement.recover_step_original_into(loan, body, effect, reply.progress()),
            (None, false) => self.retirement.step_into(body, effect, reply.progress()),
            (None, true) => self.retirement.recover_step_into(body, effect, reply.progress()),
        }; }
        if self.node.is_some() || self.value.is_some() {
            if original.is_some() || recover { return Err(fault()); }
            let result = if self.node.is_some() { self.retirement.begin_granted(&mut self.node, effect) } else { self.retirement.begin_granted(&mut self.value, effect) };
            return Ok(reply.progress().complete(result.result.map(|step| step.unwrap_or_else(pending)).map_err(Into::into)));
        }
        if self.field.terminal_is_empty() { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
        if !self.field.close_started() {
            if original.is_some() || recover { return Err(fault()); }
            return Ok(reply.progress().complete(self.field.begin_close_paid(effect).result.map(RetainedCloneStep::Progress).map_err(Into::into)));
        }
        match (original, recover) {
            (Some(loan), false) => self.field.close_original_into(loan, body, effect, reply),
            (Some(loan), true) => self.field.recover_close_original_into(loan, body, effect, reply),
            (None, false) => self.field.close_into(body, effect, reply),
            (None, true) => self.field.recover_close_into(body, effect, reply),
        }
    }
    /// 🏁 Reports that every private field, native cursor and retirement owner is empty.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.flight.idle() && self.node.is_none() && self.value.is_none() && self.retirement.is_empty() && self.field.terminal_is_empty() }
    /// 📏 Quotes return of the terminal capture owner.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }
    /// 📤 Returns only the fully retired capture under its original Source.
    pub fn retire(slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = slot.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault()); }
        let demand = Self::custody_demand();
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *slot = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }
}
impl Drop for StoreOriginalCellCapture {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "original cell capture requires paid retirement");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.node); ManuallyDrop::drop(&mut self.value); } }
    }
}
fn owner_quote<T: semio_framework_value::retirement::RetireOwned>(owner: &RetainedCloneClose, value: &Option<T>, body: usize) -> Result<(RetirementDemand, u64), ValueError> { Ok((owner.next_owner_demands::<T>(value.is_some(), &None, body)?, owner.next_owner_work::<T>(value.is_some(), &None, body)?)) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fault() -> ValueError { ValueError::invariant("original cell capture changed its issued sources, action, or paid custody") }
