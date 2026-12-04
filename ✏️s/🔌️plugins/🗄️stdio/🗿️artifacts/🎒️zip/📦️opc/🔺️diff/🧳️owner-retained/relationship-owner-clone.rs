//! 🧬 Drives the native retained clone of one original authored relationship owner.

use super::relationship_owner_authored::AuthoredRelationshipOwner;
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIssuerIdentity, RetainedClone, RetainedCloneCursor, RetainedCloneGrant, RetainedCloneSelection, RetainedCloneStep, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::diff::OpcOwnerRow;
use std::mem::{ManuallyDrop, size_of};

type Cursor = <OpcOwnerRow as RetainedClone>::Cursor;
type Identity = (u64, usize, usize, usize);

/// 🧺 Owns a native original-bound row cursor until its paid terminal close.
pub struct OpcAuthoredOwnerClone {
    rank: usize,
    source: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    cursor: ManuallyDrop<Cursor>,
}

impl OpcAuthoredOwnerClone {
    /// 📦 Quotes placement of the fixed native cursor and its original binding.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits the exact original authored row under its Source issuer.
    pub fn begin(source: &AuthoredRelationshipOwner<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand())
                || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
            Ok(Some(Self {
                rank: source.rank(), source: source.row().reference_identity(),
                issuer: effect.work_source_turn().ok_or_else(changed)?.issuer(),
                cursor: ManuallyDrop::new(OpcOwnerRow::retained_clone_cursor()),
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📍 Returns the authenticated owner insertion rank.
    pub fn rank(&self) -> usize { self.rank }

    /// ✅ Reports native row output readiness.
    pub fn output_ready(&self) -> bool { self.cursor.output_ready() }

    /// 📏 Quotes the actual native cursor frontier under the current original source.
    pub fn advance_selection(&self, source: &AuthoredRelationshipOwner<'_>, body: usize, maximum: u64) -> Result<RetainedCloneSelection, ValueError> {
        self.check_source(source)?;
        self.cursor.advance_selection(source.row(), body, maximum)
    }

    /// ⏭ Lends the actual reply directly to the native cursor producer.
    pub fn advance_into<'r>(&mut self, source: &AuthoredRelationshipOwner<'_>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check(source, effect)?;
        self.cursor.advance_into(source.row(), body, maximum, effect, reply)
    }

    /// 🔁 Recovers the exact already-entered native advance invocation.
    pub fn recover_advance_into<'r>(&mut self, source: &AuthoredRelationshipOwner<'_>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check(source, effect)?;
        self.cursor.recover_advance_into(source.row(), body, maximum, effect, reply)
    }

    /// 📤 Quotes transfer of the finished native row to caller-owned storage.
    pub fn take_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        Ok((self.cursor.take_demand()?, self.cursor.take_work_demand()?))
    }

    /// 📬 Transfers the native row into the caller's paid output slot.
    pub fn take<'r>(&mut self, output: &mut Option<OpcOwnerRow>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.take(output, effect, reply)
    }

    /// 🔁 Recovers the already-entered native row transfer.
    pub fn recover_take<'r>(&mut self, output: &mut Option<OpcOwnerRow>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.recover_take(output, effect, reply)
    }

    /// 🚦 Reports whether native cursor closure was started.
    pub fn close_started(&self) -> bool { self.cursor.close_started() }

    /// 🏁 Reports complete retirement of native cursor-owned allocations.
    pub fn terminal_is_empty(&self) -> bool { self.cursor.terminal_is_empty() }

    /// 🎮 Reports whether the actual cursor needs its original close loan.
    pub fn requires_original_control(&self) -> bool { self.cursor.requires_original_control() }

    /// 🌱 Reports whether the next close step needs original-controlled birth.
    pub fn requires_original_birth(&self) -> bool { self.cursor.requires_original_birth() }

    /// 📏 Quotes the native close-start action.
    pub fn begin_close_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        Ok((self.cursor.begin_close_demand()?, self.cursor.begin_close_work_demand()?))
    }

    /// 🚦 Lends the actual close-start reply to the native cursor.
    pub fn begin_close_into<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.begin_close_into(effect, reply)
    }

    /// 🔁 Recovers the native close-start invocation.
    pub fn recover_begin_close_into<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.recover_begin_close_into(effect, reply)
    }

    /// 📏 Quotes the actual native cursor close action.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        Ok((self.cursor.close_demands(body)?, self.cursor.close_work_demand(body)?))
    }

    /// 📬 Lends the reply to a close that does not require original control.
    pub fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.close_into(body, effect, reply)
    }

    /// 🔁 Recovers the existing native close invocation.
    pub fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.cursor.recover_close_into(body, effect, reply)
    }

    /// 🎮 Lends the original retirement loan to a native controlled close.
    pub fn close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.check_loan(original)?;
        self.cursor.close_original_into(original, body, effect, reply)
    }

    /// 🔁 Recovers the original-controlled close under its existing invocation.
    pub fn recover_close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check_issuer(effect)?;
        self.check_loan(original)?;
        self.cursor.recover_close_original_into(original, body, effect, reply)
    }

    /// 🌱 Drives the native selected close birth through its original loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if let Err(error) = self.check_loan(original) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }); }
        self.cursor.close_original_birth_step(original, grant)
    }

    /// 📏 Quotes final release of an already emptied cursor header.
    pub fn retire_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// ♻ Pays to release the terminal cursor header under its original issuer.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            let held = owner.as_ref().ok_or_else(changed)?;
            held.check_issuer(effect)?;
            if !held.terminal_is_empty() { return Err(changed()); }
            let demand = Self::retire_demand();
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            drop(owner.take());
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    fn check_source(&self, source: &AuthoredRelationshipOwner<'_>) -> Result<(), ValueError> {
        if self.rank != source.rank() || self.source != source.row().reference_identity() { return Err(changed()); }
        Ok(())
    }

    fn check_loan(&self, original: &mut OriginalRetirementCloseLoan<'_>) -> Result<(), ValueError> {
        let issuer = original.original_work().binding_identity()?.source_turn().map(|turn| turn.issuer());
        if issuer != Some(self.issuer) { return Err(changed()); }
        Ok(())
    }

    fn check_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        Ok(())
    }

    fn check(&self, source: &AuthoredRelationshipOwner<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.check_source(source)?;
        self.check_issuer(effect)
    }
}

impl Drop for OpcAuthoredOwnerClone {
    fn drop(&mut self) {
        let empty = self.cursor.terminal_is_empty();
        assert!(std::thread::panicking() || empty, "authored owner clone requires paid cursor close");
        if empty { unsafe { ManuallyDrop::drop(&mut self.cursor) } }
    }
}

fn changed() -> ValueError { ValueError::invariant("authored owner clone changed its original source or issuer") }
