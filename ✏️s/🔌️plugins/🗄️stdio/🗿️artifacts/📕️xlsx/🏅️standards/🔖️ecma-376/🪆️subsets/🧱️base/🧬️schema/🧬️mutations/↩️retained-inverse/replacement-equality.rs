//! 🟰️ Paid equality for the exact original and authored replacement XML nodes.
use semio_framework_replication_retained::{retained::{conclude, Done, Flight, Reply}, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, admit_retained_clone_progress, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlNode, retained_equality::RetainedEqualityOwner};
use std::mem::size_of;

type Source = (u64, usize, usize, usize);

/// 🧷 Retains both original Source bindings and the paid comparison result until explicit closure.
pub struct StoreReplacementEquality {
    owner: RetainedEqualityOwner<XmlNode>,
    sources: [Source; 2],
    issuer: OriginalSourceTurnIssuerIdentity,
    result: Option<bool>,
    flight: Flight,
}

impl StoreReplacementEquality {
    /// 📏 Quotes fixed owner custody and native equality cursor birth.
    pub fn receive_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let work = RetainedEqualityOwner::<XmlNode>::birth_work()?.checked_add(2).ok_or_else(fault)?;
        Ok((fixed(2 * size_of::<Option<Self>>()), work))
    }

    /// 📥 Binds the exact original and authored nodes without traversing either value.
    pub fn receive(left: RetainedCloneRef<'_, XmlNode>, right: RetainedCloneRef<'_, XmlNode>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(fault()); }
            let (demand, work) = Self::receive_quote()?;
            if !funded(effect, demand, work)? { return Ok(None); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            if !effect.performed(work)? { return Err(fault()); }
            *output = Some(Self { owner: RetainedEqualityOwner::new(), sources: [left.reference_identity(), right.reference_identity()], issuer, result: None, flight: Default::default() });
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn check(&self, left: RetainedCloneRef<'_, XmlNode>, right: RetainedCloneRef<'_, XmlNode>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.sources != [left.reference_identity(), right.reference_identity()] || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        Ok(())
    }

    /// 📐 Quotes the selected equality turn and its separate parent result slot.
    pub fn advance_quote(&self, left: RetainedCloneRef<'_, XmlNode>, right: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.flight.idle() || self.owner.close_started() || self.result.is_some() || self.sources != [left.reference_identity(), right.reference_identity()] { return Err(fault()); }
        if maximum < 2 { return Ok((RetirementDemand::default(), 0)); }
        let child_maximum = maximum - 1;
        let work = self.owner.work_demand(left, right, body, child_maximum)?;
        if work == 0 { return Ok((RetirementDemand::default(), 0)); }
        let mut demand = self.owner.demand(left, right, body, child_maximum)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<bool>>()).ok_or_else(fault)?;
        demand.depth = demand.depth.checked_add(1).ok_or_else(fault)?;
        Ok((demand, work.checked_add(1).ok_or_else(fault)?))
    }

    /// 📦 Quotes the selected equality child and its parent result receipt.
    pub fn advance_item_demand(&self, left: RetainedCloneRef<'_, XmlNode>, right: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64) -> Result<usize, ValueError> {
        if self.advance_quote(left, right, body, maximum)?.1 == 0 { return Ok(0); }
        Ok(self.owner.item_demand(left, right, body, maximum - 1)?.max(1))
    }

    /// ⏭ Runs or exactly recovers the selected comparison before recording its result.
    pub fn advance_into<'reply>(&mut self, left: RetainedCloneRef<'_, XmlNode>, right: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool) -> Result<Done<'reply>, ValueError> {
        self.check(left, right, effect)?;
        if self.owner.close_started() || self.result.is_some() { return Err(fault()); }
        if !recover {
            let (demand, work) = self.advance_quote(left, right, body, maximum)?;
            if work == 0 || !funded(effect, demand, work)? { return Ok(reply.complete(Ok(pending()))); }
        }
        let grant = effect.grant();
        if maximum < 2 || grant.maximum_copy_bytes < size_of::<Option<bool>>() || grant.maximum_depth == 0 { return Err(fault()); }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<Option<bool>>(), maximum_depth: grant.maximum_depth - 1, ..grant };
        let before = effect.performed_work();
        let mut recorded = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            let step = retained_routed!(self.flight, effect, recover, 1, body, maximum, None, recorded, |child_reply| self.owner.advance_into(left, right, body, maximum - 1, &mut effect.nested(child), child_reply), self.owner.recover_advance_into(left, right, body, maximum - 1, &mut effect.nested(child), child_reply))?;
            if !effect.performed(1)? { return Err(fault().into()); }
            recorded += 1;
            self.result = step.equal;
            let mut receipt = step.progress;
            receipt.copied_bytes = receipt.copied_bytes.checked_add(size_of::<Option<bool>>()).ok_or_else(fault)?;
            receipt.copied_items = receipt.copied_items.max(1);
            let receipt = admit_retained_clone_progress(grant, receipt, "replacement equality")?;
            Ok(if self.result.is_some() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        conclude(effect, before, result, recorded, |step| step.progress(), reply)
    }

    /// 👁 Reports that a comparison result has been recorded without reading its value.
    pub fn ready(&self) -> bool { self.result.is_some() && self.flight.idle() && !self.owner.close_started() }
    /// 📏 Quotes one paid result observation.
    pub fn result_quote() -> RetirementDemand { fixed(size_of::<bool>()) }
    /// ✅ Reads the recorded equality decision under its original Source and Work.
    pub fn result(&self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            if !self.ready() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            let demand = Self::result_quote();
            if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            Ok(Some((self.result.ok_or_else(fault)?, progress(demand))))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the paid equality close-start without borrowing original values.
    pub fn begin_close_quote(&self) -> RetirementDemand { self.owner.begin_close_demand() }
    /// ⏳ Reports whether equality retirement has begun.
    pub fn close_started(&self) -> bool { self.owner.close_started() }
    /// ⛽ Quotes native equality close-start Work.
    pub fn begin_close_work_demand(&self) -> u64 { u64::from(!self.owner.close_started()) }
    /// 🛑 Begins native equality closure after every selected comparison has settled.
    pub fn begin_close_into<'reply>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>) -> Result<Done<'reply>, ValueError> {
        if !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        self.owner.begin_close_into(effect, reply)
    }
    /// 📏 Quotes the stored result retirement or the next native equality child.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.owner.close_started() || !self.flight.idle() { return Err(fault()); }
        if self.result.is_some() { return Ok((fixed(size_of::<Option<bool>>()), 1)); }
        Ok((self.owner.close_demand(body)?, self.owner.close_work_demand(body)?))
    }
    /// 👶 Reports whether the original child requires its native birth loan.
    pub fn requires_original_birth(&self) -> bool { self.result.is_none() && self.owner.requires_original_birth() }
    /// 🪢 Reports whether the selected native close needs its original loan.
    pub fn requires_original_control(&self) -> bool { self.result.is_none() && self.owner.requires_original_control() }
    /// 👶 Advances the selected native birth on its original close loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        self.owner.close_original_birth_step(original, grant)
    }
    /// ♻ Closes or recovers one selected child without lending either source again.
    pub fn close_into<'reply>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool) -> Result<Done<'reply>, ValueError> {
        if !self.owner.close_started() || !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if self.result.is_some() {
            if original.is_some() || recover { return Err(fault()); }
            let demand = fixed(size_of::<Option<bool>>());
            if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(reply.complete(Ok(pending()))); }
            self.result = None;
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand)))));
        }
        match (original, recover) {
            (Some(loan), false) => self.owner.close_original_into(loan, body, effect, reply),
            (Some(loan), true) => self.owner.recover_close_original_into(loan, body, effect, reply),
            (None, false) => self.owner.close_into(body, effect, reply),
            (None, true) => self.owner.recover_close_into(body, effect, reply),
        }
    }
    /// 🏁 Reports that every equality child, binding and result is retired.
    pub fn terminal_is_empty(&self) -> bool { self.flight.idle() && self.result.is_none() && self.owner.terminal_is_empty() }
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fault() -> ValueError { ValueError::invariant("replacement equality changed its original source, action, or paid custody") }
