//! 🏠️ Ordered, gap-free admission of the DIN empty-zone verdict.

use super::Din4108Snapshot;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_native_input::JsonNativeInputCursor;
use semio_framework_value::{NativeDecodeControl, OriginalRetirementControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedCloneSource, RetainedCloneClose, NativeAllocationIdentity};
use semio_framework_value_native_owned::{OriginalSourceTurnIdentity, native_decoding::NativeReceivingFailure};
use semio_s_plugin_norm_compliance::{CheckResult, has_pending_ndp_gaps};
use semio_framework_value_snapshot_read::SnapshotRead;
use std::mem::{ManuallyDrop, size_of};

type Cursor = JsonNativeInputCursor<'static, Vec<CheckResult>>;
type SourceId = (u64, usize, usize, usize);
/// 🪪️ A retained source carrying its original snapshot-read authority.
pub type SnapshotSource = RetainedCloneSource<Din4108Snapshot, SnapshotRead<Din4108Snapshot>>;
const SOURCE: &str = include_str!("zones-none.json");

/// 🧭️ The ordered rule decision; a gap refusal leaves the thread-local ledger untouched.
pub enum Admission {
    NoRows(PaidZoneResult),
    PendingNdpGaps,
    Decode(ZoneVerdict),
}

/// 🧵️ Original decoder bound to its retained document, generation and dispatch.
pub struct ZoneVerdict {
    cursor: Cursor,
    staged: ManuallyDrop<Option<Vec<CheckResult>>>,
    retirement: RetainedCloneClose,
    closing: bool,
    advance_pending: bool,
    ledger: NativeAllocationIdentity,
    recipient: Option<u64>,
    source: SourceId,
    generation: u64,
    revision: [u8; 32],
    turn: OriginalSourceTurnIdentity,
}

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "din4108.zones-none source or generation changed")
}

/// 📐️ Quotes the original rule decision and possible native cursor shell.
pub fn admission_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<Admission>>() + Cursor::constructor_demand().copy_bytes, depth: 1, ..Default::default() }
}

/// 🎟️ Selects the rule against the current issuer-owned snapshot read.
pub fn admit(source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Admission, RetainedCloneProgress)>, ValueError> {
    if !retained_clone_grant_admits(effect.grant(), admission_demand()) || effect.maximum_work_units() == 0 { return Ok(None); }
    let borrowed = source.try_borrow()?;
    admit_selected(borrowed, generation, revision, || authority_matches(source, generation, revision), control, effect)
}

fn authority_matches(source: &SnapshotSource, generation: u64, revision: [u8; 32]) -> bool {
    source.original_authority().is_some_and(|read| read.commit_authority_matches(generation, revision))
}

#[cfg(test)]
pub(crate) fn admit_test_source(source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Admission, RetainedCloneProgress)>, ValueError> {
    admit_selected(source, generation, revision, || true, control, effect)
}

fn admit_selected(source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], valid: impl FnOnce() -> bool, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Admission, RetainedCloneProgress)>, ValueError> {
    let demand = admission_demand();
    let grant = effect.grant();
    if !retained_clone_grant_admits(grant, demand) || effect.maximum_work_units() == 0 { return Ok(None); }
    let turn = control.source_witness()?.identity();
    if effect.work_source_turn() != Some(turn) { return Err(invalid()); }
    control.checkpoint()?;
    if !effect.performed(1)? { return Ok(None); }
    if !valid() { return Err(invalid()); }
    let decision = if !source.get().zones.is_empty() {
        Admission::NoRows(PaidZoneResult { rows: Vec::new() })
    } else if has_pending_ndp_gaps() {
        Admission::PendingNdpGaps
    } else {
        let limits = JsonReadLimits { maximum_bytes: SOURCE.len(), maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 4096 };
        let Some((cursor, _)) = Cursor::admit(SOURCE, limits, control, grant)? else { return Err(invalid()); };
        Admission::Decode(ZoneVerdict { cursor, staged: ManuallyDrop::new(None), retirement: Default::default(), closing: false, advance_pending: false, ledger: control.ledger_identity(), recipient: control.retirement_recipient_identity(), source: source.reference_identity(), generation, revision, turn })
    };
    Ok(Some((decision, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
}

impl ZoneVerdict {
    fn same(&self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &NativeDecodeControl<'_>) -> Result<(), ValueError> {
        if self.closing || self.source != source.reference_identity() || self.generation != generation || self.revision != revision || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        Ok(())
    }
    /// 📐️ Quotes the next native receiving frontier.
    pub fn demands(&self, body: usize, work: u64) -> Result<RetirementDemand, ValueError> { if self.staged.is_some() { Ok(result_transfer_demand()) } else { self.cursor.demands(body, work) } }
    /// ✅️ Whether the original decoder has a result ready for transfer.
    pub fn ready(&self) -> bool { !self.closing && (self.staged.is_some() || self.cursor.ready()) }
    /// ⏯️ Advances only the selected source and current issuer authority.
    pub fn advance(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        let result = if authority_matches(source, generation, revision) { source.try_borrow() } else { Err(invalid()) };
        match result { Ok(source) => self.advance_selected(source, generation, revision, control, body, work, grant), Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) }
    }
    fn advance_selected(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if let Err(error) = self.same(source, generation, revision, control) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }); }
        let witness = match control.source_witness() { Ok(witness) => witness, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        let poll = self.cursor.advance(control, witness, body, work, grant);
        self.advance_pending = matches!(&poll, RetainedWorkPoll::Pending { .. });
        poll
    }
    /// 🛟️ Settles only an already-started original decoder turn, even after its revision goes stale.
    pub fn recover_advance(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if !self.advance_pending { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        match source.try_borrow() { Ok(source) => self.advance_selected(source, generation, revision, control, body, work, grant), Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) }
    }
    /// 🚦️ Whether the original decoder has an in-flight turn to settle before close.
    pub fn advance_pending(&self) -> bool { self.advance_pending }
    #[cfg(test)]
    pub(crate) fn advance_test_source(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        self.advance_selected(source, generation, revision, control, body, work, grant)
    }
    /// 🧮️ Quotes the transfer work for the native result.
    pub fn take_work_demand(&self) -> Result<u64, ValueError> { if self.staged.is_some() { Ok(1) } else { self.cursor.take_work_demand() } }
    /// 🫴️ Transfers only while the original snapshot issuer still accepts the revision.
    pub(crate) fn take(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, output: &mut Option<ZoneResult>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if !authority_matches(source, generation, revision) { return RetainedWorkOutcome { result: Err(invalid()), work: 0 }; }
        match source.try_borrow() { Ok(source) => self.take_selected(source, generation, revision, control, output, effect), Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
    fn take_selected(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, output: &mut Option<ZoneResult>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if let Err(error) = self.same(source, generation, revision, control) { return RetainedWorkOutcome { result: Err(error), work: 0 }; }
        if effect.work_source_turn() != Some(self.turn) || output.is_some() { return RetainedWorkOutcome { result: Err(invalid()), work: 0 }; }
        if self.staged.is_none() {
            let turn = self.cursor.take(control, &mut self.staged, effect);
            return RetainedWorkOutcome { result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())), work: turn.work };
        }
        let demand = result_transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }; }
        match effect.performed(1) {
            Ok(true) => {
                *output = Some(ZoneResult { rows: self.staged.take(), source: self.source, generation: self.generation, revision: self.revision });
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            },
            Ok(false) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }
    #[cfg(test)]
    pub(crate) fn take_test_source(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, output: &mut Option<ZoneResult>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        self.take_selected(source, generation, revision, control, output, effect)
    }
    /// ♻️ Starts controlled closure of all retained decoder owners.
    pub fn begin_close(&mut self) -> Result<(), ValueError> { if self.advance_pending { return Err(invalid()); } self.closing = true; self.cursor.begin_close(); Ok(()) }
    /// 📐️ Quotes the next controlled close frontier.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.retirement.is_empty() || self.staged.is_some() { self.retirement.next_owner_demands::<Vec<CheckResult>>(self.staged.is_some(), &None, body) } else { self.cursor.close_demands(body) }
    }
    /// 🧮️ Quotes close work.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.retirement.is_empty() || self.staged.is_some() { self.retirement.next_owner_work::<Vec<CheckResult>>(self.staged.is_some(), &None, body) } else { self.cursor.close_work_demand(body) }
    }
    /// ♻️ Retires one admitted decoder frontier.
    pub fn close_step(&mut self, control: &mut dyn OriginalRetirementControl, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        use semio_framework_value::RetirementPollExit as Exit;
        if !self.closing || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || effect.work_source_turn() != Some(self.turn) { return Exit::settle(effect, Err(invalid().into())); }
        if !self.retirement.is_empty() {
            let body = effect.grant().maximum_copy_bytes;
            let result = Exit::resume(self.retirement.step_granted(body, effect));
            return Exit::settle(effect, result);
        }
        if self.staged.is_some() {
            let turn = self.retirement.begin_granted(&mut self.staged, effect);
            return Exit::settle(effect, turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into));
        }
        self.cursor.close_step(control, effect)
    }
    /// 🏁️ Whether controlled closure released every decoder owner.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.cursor.terminal_is_empty() && self.staged.is_none() && self.retirement.is_empty() }
}

impl Drop for ZoneVerdict {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || (self.staged.is_none() && self.retirement.is_empty()), "DIN verdict needs controlled closure");
        unsafe { ManuallyDrop::drop(&mut self.staged) };
    }
}

fn result_transfer_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<ZoneResult>>() + size_of::<Option<Vec<CheckResult>>>(), depth: 1, ..Default::default() }
}

/// 🧾️ Exact native result owner minted only by an accepted DIN verdict.
#[derive(semio_framework_value::RetireOwned)]
pub struct ZoneResult {
    rows: Option<Vec<CheckResult>>,
    source: SourceId,
    generation: u64,
    revision: [u8; 32],
}

impl ZoneResult {
    /// 👁️ Borrows the native rows before their controlled handoff.
    pub fn rows(&self) -> Option<&[CheckResult]> { self.rows.as_deref() }
    /// 📐️ Quotes the paid, source-checked memo handoff preparation.
    pub fn handoff_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<PaidZoneResult>>() + size_of::<Option<Vec<CheckResult>>>(), depth: 1, ..Default::default() } }
    /// 🎟️ Prepares the exact original rows for a later nonallocating memo handoff.
    pub(crate) fn prepare_handoff(&mut self, source: &SnapshotSource, output: &mut Option<PaidZoneResult>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::handoff_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if output.is_some() || self.rows.is_none() || !authority_matches(source, self.generation, self.revision) || source.try_borrow()?.reference_identity() != self.source { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        *output = Some(PaidZoneResult { rows: self.rows.take().expect("validated result owner") });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

}

/// 🪙️ A paid original row owner ready for a trusted O(1) memo handoff.
#[derive(semio_framework_value::RetireOwned)]
pub struct PaidZoneResult { rows: Vec<CheckResult> }

impl PaidZoneResult {
    /// 🫴️ Moves the exact prepared row vector without allocation.
    pub fn into_rows(self) -> Vec<CheckResult> { self.rows }
}
