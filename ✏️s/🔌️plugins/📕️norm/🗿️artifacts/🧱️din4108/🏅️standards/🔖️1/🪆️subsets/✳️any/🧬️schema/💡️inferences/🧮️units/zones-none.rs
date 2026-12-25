//! 🏠️ Ordered, gap-free admission of the DIN empty-zone verdict.

use super::Din4108Snapshot;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_native_input::JsonNativeInputCursor;
use semio_framework_value::{NativeDecodeControl, OriginalRetirementControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedCloneSource, RetainedCloneClose, NativeAllocationIdentity};
use semio_framework_value_native_owned::{OriginalSourceTurnIdentity, native_decoding::{NativeReceivingFailure}};
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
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

/// 🛟️ Exact pending decoder custody during cancellation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecoderRecovery { None, Local((usize, u64, semio_framework_value::RetainedCloneGrant)), ReceiverOwn((usize, u64, semio_framework_value::RetainedCloneGrant)), Nested, Release }

/// 🧾️ The caller-owned local recovery Post stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneLocalPostStage { Transfer, Take }

/// 🪢️ The accepted reset action and the exact take Post it consumed.
pub type ZoneResetLink = semio_framework_value_native_owned::owned::NativeReceivingResetAck;

/// 🧳️ Complete proof-bound outcome of one original local decoder action.
pub type ZoneLocalHandoff = semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>;

/// 📬️ Complete original local semantic outcome, including every independent refusal.
pub type ZoneLocalOutcome = semio_framework_value::native_decoding::NativeReceivingEffectOutcome<ValueError>;

/// 🧵️ Original decoder bound to its retained document, generation and dispatch.
pub struct ZoneVerdict {
    cursor: Cursor,
    staged: ManuallyDrop<Option<Vec<CheckResult>>>,
    retirement: RetainedCloneClose,
    closing: bool,
    advance_request: Option<(usize, u64, semio_framework_value::RetainedCloneGrant)>,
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
        let limits = JsonReadLimits { maximum_bytes: SOURCE.len() as u64, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 4096 };
        let Some((cursor, _)) = Cursor::admit(SOURCE, limits, control, grant)? else { return Err(invalid()); };
        Admission::Decode(ZoneVerdict { cursor, staged: ManuallyDrop::new(None), retirement: Default::default(), closing: false, advance_request: None, ledger: control.ledger_identity(), recipient: control.retirement_recipient_identity(), source: source.reference_identity(), generation, revision, turn })
    };
    Ok(Some((decision, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
}

impl ZoneVerdict {
    fn same(&self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], control: &NativeDecodeControl<'_>) -> Result<(), ValueError> {
        if self.closing || self.source != source.reference_identity() || self.generation != generation || self.revision != revision || self.ledger != control.ledger_identity() || self.recipient != control.retirement_recipient_identity() || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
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
        if self.advance_request != Some((body, work, grant)) { return RetainedWorkPoll::Pending { work: 0 }; }
        self.cursor.advance(control, witness, body, work, grant)
    }
    /// 🎟️ Reports an admitted decoder slice whose local frontier needs its original Post.
    pub fn needs_local_request(&self) -> bool { !self.closing && self.advance_request.is_some() && self.cursor.needs_local_request() }
    /// 📐️ Quotes admission of the next JSON local action.
    pub fn local_request_demand() -> RetirementDemand { Cursor::local_request_demand() }
    /// 🎟️ Arms a local action only against the original retained snapshot and Work.
    pub fn arm_local_request<'reply>(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>,
        reply: semio_framework_value::native_decoding::OriginalEffectReply<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        if !authority_matches(source, generation, revision) { return Ok(reply.complete(Err(invalid().into()))); }
        let borrowed = match source.try_borrow() { Ok(borrowed) => borrowed, Err(error) => return Ok(reply.complete(Err(error.into()))) };
        if let Err(error) = self.same(borrowed, generation, revision, control) { return Ok(reply.complete(Err(error.into()))); }
        if self.advance_request != Some((body, work, grant)) { return Ok(reply.complete(Err(invalid().into()))); }
        let witness = control.source_witness()?;
        self.cursor.arm_local_request(control, witness, body, work, grant, effect, reply)
    }
    /// ⏯️ Advances only the local action whose original admission Post is accepted.
    pub fn advance_armed(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32],
        proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>, control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant,
    ) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if !authority_matches(source, generation, revision) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        let source = match source.try_borrow() { Ok(source) => source, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        if let Err(error) = self.same(source, generation, revision, control) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }); }
        if self.advance_request != Some((body, work, grant)) { return RetainedWorkPoll::Pending { work: 0 }; }
        let witness = match control.source_witness() { Ok(witness) => witness, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        self.cursor.advance_armed(proof, control, witness, body, work, grant)
    }
    /// 🧾️ Returns the actual admitted local poll and its invocation identity intact.
    pub fn advance_armed_observed(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32],
        permit: semio_framework_value_native_owned::owned::NativeReceivingInvocation,
        proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>, control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll, ValueError> {
        if !authority_matches(source, generation, revision) { return Err(invalid()); }
        self.same(source.try_borrow()?, generation, revision, control)?;
        if self.advance_request != Some((body, work, grant)) { return Err(invalid()); }
        self.cursor.advance_armed_observed(permit, proof, control, body, work, grant)
    }
    /// 📐️ Quotes the frozen original decoder request header.
    pub fn advance_request_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<(usize, u64, semio_framework_value::RetainedCloneGrant)>>(), depth: 1, ..Default::default() } }
    /// 🎟️ Freezes a bounded decoder request under the original source effect before any poll.
    pub fn arm_advance(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::advance_request_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if !authority_matches(source, generation, revision) { return Err(invalid()); }
        self.arm_advance_selected(source.try_borrow()?, generation, revision, body, work, grant, effect)
    }
    fn arm_advance_selected(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::advance_request_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if body == 0 || work == 0 || grant.maximum_items == 0 || self.closing || self.cursor.ready() || self.advance_request.is_some() || self.generation != generation || self.revision != revision || effect.work_source_turn() != Some(self.turn) || source.reference_identity() != self.source { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.advance_request = Some((body, work, grant));
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    #[cfg(test)]
    pub(crate) fn arm_advance_test_source(&mut self, source: RetainedCloneRef<'_, Din4108Snapshot>, generation: u64, revision: [u8; 32], body: usize, work: u64, grant: semio_framework_value::RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.arm_advance_selected(source, generation, revision, body, work, grant, effect)
    }
    /// 🚦️ Whether the original decoder request is retained.
    pub fn advance_pending(&self) -> bool { self.advance_request.is_some() }
    /// 📏️ The exact original body, work ceiling and grant retained for decoder polling.
    pub fn advance_recovery_request(&self) -> Option<(usize, u64, semio_framework_value::RetainedCloneGrant)> { self.advance_request }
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
        if effect.work_source_turn() != Some(self.turn) || self.advance_request.is_some() || output.is_some() { return RetainedWorkOutcome { result: Err(invalid()), work: 0 }; }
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
    pub fn begin_close(&mut self) -> Result<(), ValueError> { self.closing = true; self.cursor.begin_close(); Ok(()) }
    /// 🔎️ Classifies retained decoder actions without consuming their authority.
    pub fn decoder_recovery(&self) -> DecoderRecovery {
        if self.advance_request.is_none() { return DecoderRecovery::None; }
        if self.cursor.pending_local_action() { return self.cursor.pending_local_request().map_or(DecoderRecovery::Nested, DecoderRecovery::Local); }
        if self.cursor.pending_receiver_own_action() { return self.cursor.pending_receiver_own_request().map_or(DecoderRecovery::Nested, DecoderRecovery::ReceiverOwn); }
        if self.cursor.pending_nested_recovery() || !(self.cursor.output_completed() || self.cursor.cancellation_frontier_idle()) { return DecoderRecovery::Nested; }
        DecoderRecovery::Release
    }
    /// 🛟️ Recovers only a pending local or receiver-owner action, never a deeper record action.
    pub fn recover_decoder(&mut self, control: &mut NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness().is_ok_and(|witness| witness.matches(self.turn)) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        match self.decoder_recovery() {
            DecoderRecovery::Local(_) => self.cursor.recover_local(control),
            DecoderRecovery::ReceiverOwn(_) => self.cursor.recover_receiver_own(control),
            DecoderRecovery::Nested => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "din4108 nested decoder recovery is unavailable").into()), work: 0 }),
            DecoderRecovery::None | DecoderRecovery::Release => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }),
        }
    }
    /// 🔎️ Observes the JSON local handback without moving its Post or outcome.
    pub fn local_recovery_state(&self) -> semio_framework_pack_json_native_input::JsonLocalRecoveryState { self.cursor.local_recovery_state() }
    /// 📐️ Quotes admission of the completed original local decoder action.
    pub fn local_recovery_admission_demand() -> RetirementDemand { Cursor::local_recovery_admission_demand() }
    /// 🧾️ Admits the exact local action through a caller-owned original frame whose Post stays resident.
    pub fn drive_local_recovery_admission(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_pack_json_native_input::JsonLocalRecoveryState;
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        if self.cursor.local_recovery_state() != JsonLocalRecoveryState::Admit && !frame.has_pending_recovery() { return Err(invalid()); }
        let cursor = &mut self.cursor;
        control.receive_original_effect_preserving_receipt_with(Self::local_recovery_admission_demand(), 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.admit_local_recovery_retirement(control, effect, reply)), effect, action)
        })
    }
    /// 🧾️ Verifies the accepted original admission Post.
    pub fn local_admission_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.cursor.local_admission_accepted(proof) }
    /// 🧾️ Verifies the accepted original local take Post.
    pub fn local_take_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.cursor.local_take_accepted(proof) }
    /// 🧾️ Verifies the accepted original transfer Post without moving its owner.
    pub fn local_transfer_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.cursor.local_transfer_accepted(proof) }
    /// 📐️ Quotes the original local outcome transfer.
    pub fn local_recovery_transfer_demand(&self) -> Result<RetirementDemand, ValueError> { self.cursor.local_transfer_demand() }
    /// 📐️ Quotes the original local outcome handback.
    pub fn local_recovery_take_demand() -> Result<RetirementDemand, ValueError> { Cursor::local_take_demand() }
    /// 📐️ Quotes the original local handback reset.
    pub fn local_recovery_reset_demand() -> RetirementDemand { Cursor::local_reset_demand() }
    /// 🧾️ Advances one original local handback while retaining its new Post.
    pub fn drive_local_recovery_post(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>, stage: ZoneLocalPostStage,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_pack_json_native_input::JsonLocalRecoveryState as State;
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let state = self.cursor.local_recovery_state();
        let expected = match stage { ZoneLocalPostStage::Transfer => State::Transfer, ZoneLocalPostStage::Take => State::Take };
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else {
            if state != expected { return Err(invalid()); }
            match stage { ZoneLocalPostStage::Transfer => self.cursor.local_transfer_demand()?, ZoneLocalPostStage::Take => Cursor::local_take_demand()? }
        };
        let binding = preceding.settled_receipt_binding().ok_or_else(invalid)?;
        let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(preceding, binding, demand, 1, frame, authority, |control, effect, authority, action, proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| match stage {
                ZoneLocalPostStage::Transfer => cursor.transfer_local_recovery_retirement(control, proof, effect, reply),
                ZoneLocalPostStage::Take => cursor.take_local_recovery_retirement(control, proof, effect, reply),
            }), effect, action)
        })
    }
    /// 📐️ Quotes reset together with its original take/Post link.
    pub fn local_reset_link_demand() -> Result<RetirementDemand, ValueError> {
        let mut demand = Cursor::local_reset_demand();
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ZoneResetLink>>()).ok_or_else(invalid)?;
        Ok(demand)
    }
    /// 🧾️ Resets only under the exact take Post and records the new Post link under the same effect.
    pub fn drive_local_reset(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        link: &mut Option<ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_pack_json_native_input::JsonLocalRecoveryState as State;
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else {
            if self.cursor.local_recovery_state() != State::Reset || link.is_some() { return Err(invalid()); }
            Self::local_reset_link_demand()?
        };
        let binding = preceding.settled_receipt_binding().ok_or_else(invalid)?;
        let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(preceding, binding, demand, 1, frame, authority, |control, effect, authority, action, proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.reset_local_recovery_linked_retirement(control, proof, binding, link, effect, reply)), effect, action)
        })
    }
    /// 🎟️ Admits a completed live local action under its original decoder.
    pub fn drive_local_admission_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::local_recovery_admission_demand() };let cursor = &mut self.cursor;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.admit_local_recovery(control, effect, reply)), effect, action)
        })
    }
    /// 📥️ Transfers a completed live local outcome under its accepted admission Post.
    pub fn drive_local_transfer_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { self.local_recovery_transfer_demand()? };
        let binding = preceding.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(preceding, binding, demand, 1, frame, authority, |control, effect, authority, action, proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.transfer_local_recovery(control, proof, effect, reply)), effect, action)
        })
    }
    /// 🧾️ Reads the started local child witness only under the original Store and decoder.
    pub fn local_started_witness(&self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>) -> Result<Option<semio_framework_value::native_decoding::NativeReceivingPendingWitness>, ValueError> {
        if !authority_matches(source, generation, revision) { return Err(invalid()); }
        self.same(source.try_borrow()?, generation, revision, control)?;
        self.cursor.local_started_witness(control)
    }
    /// 📐️ Quotes the proof-bound local outcome owner.
    pub fn local_owned_take_demand() -> Result<RetirementDemand, ValueError> { Cursor::local_owned_take_demand() }
    /// 📦️ Drives the live take under its actual transfer Post and original decoder.
    pub fn drive_local_owned_take_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        output: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }
        self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::local_owned_take_demand()? };
        let binding = preceding.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(preceding, binding, demand, 1, frame, authority, |control, effect, authority, action, proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.take_local_recovery_owned(control, proof, output, effect, reply)), effect, action)
        })
    }
    /// 📦️ Drives cancellation take under the captured original retirement decoder.
    pub fn drive_local_owned_take_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        output: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::local_owned_take_demand()? };
        let binding = preceding.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        let proof = control.with_original_work_and_construction(|work, recipient| preceding.settled_receipt_proof(recipient, work, binding))?.ok_or_else(invalid)?;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.take_local_recovery_owned_retirement(control, &proof, output, effect, reply)), effect, action)
        })
    }
    /// 📐️ Quotes owned reset and its linked Post identities.
    pub fn local_owned_reset_demand() -> Result<RetirementDemand, ValueError> { Cursor::local_owned_reset_demand() }
    /// 🪢️ Resets a live owned handback only after its consumer Post was accepted.
    pub fn drive_local_owned_reset_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Cursor::local_owned_reset_demand()? };
        let take_binding = take.settled_receipt_binding().ok_or_else(invalid)?;let take_proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, take_binding))?.ok_or_else(invalid)?;
        let consumer_binding = consumer.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(consumer, consumer_binding, demand, 1, frame, authority, |control, effect, authority, action, consumer_proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.reset_local_recovery_owned(control, &take_proof, take_binding, owner, consumer_ack, consumer_proof, reset_ack, effect, reply)), effect, action)
        })
    }
    /// 🪢️ Resets a cancelled owned handback only after its consumer Post was accepted.
    pub fn drive_local_owned_reset_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Cursor::local_owned_reset_demand()? };
        let take_binding = take.settled_receipt_binding().ok_or_else(invalid)?;let take_proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, take_binding))?.ok_or_else(invalid)?;
        let consumer_binding = consumer.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        let consumer_proof = control.with_original_work_and_construction(|work, recipient| consumer.settled_receipt_proof(recipient, work, consumer_binding))?.ok_or_else(invalid)?;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.reset_local_recovery_owned_retirement(control, &take_proof, take_binding, owner, consumer_ack, &consumer_proof, reset_ack, effect, reply)), effect, action)
        })
    }
    /// 🎯️ Reports a cancelled original arm whose local child never started.
    pub fn needs_cancel_fresh_request(&self) -> bool { self.closing && self.cursor.needs_cancel_fresh_request() }
    /// 📐️ Quotes cancellation of that exact fresh request and its linked Post.
    pub fn cancel_fresh_request_demand() -> Result<RetirementDemand, ValueError> { Cursor::cancel_fresh_request_linked_demand() }
    /// 🛑️ Cancels only the unstarted request under its accepted original arm Post.
    pub fn drive_cancel_fresh_request(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::cancel_fresh_request_demand()? };
        let binding = arm.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        let proof = control.with_original_work_and_construction(|work, recipient| arm.settled_receipt_proof(recipient, work, binding))?.ok_or_else(invalid)?;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.cancel_local_request_linked(control, &proof, binding, ack, effect, reply)), effect, action)
        })
    }
    /// 📐️ Quotes owned reset and its take, consumer and arm links.
    pub fn local_owned_reset_armed_demand() -> Result<RetirementDemand, ValueError> { Cursor::local_owned_reset_armed_demand() }
    /// 🪢️ Resets a live owned handback with its exact arm and consumer Posts.
    pub fn drive_local_owned_reset_armed_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
        arm_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Cursor::local_owned_reset_armed_demand()? };
        let take_binding = take.settled_receipt_binding().ok_or_else(invalid)?;let take_proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, take_binding))?.ok_or_else(invalid)?;
        let arm_binding = arm.settled_receipt_binding().ok_or_else(invalid)?;let arm_proof = control.with_original_work_and_construction(|work, recipient| arm.settled_receipt_proof(recipient, work, arm_binding))?.ok_or_else(invalid)?;
        let consumer_binding = consumer.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        control.receive_settled_receipt_effect_preserving(consumer, consumer_binding, demand, 1, frame, authority, |control, effect, authority, action, consumer_proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.reset_local_recovery_owned_armed(control, &take_proof, take_binding, owner, consumer_ack, consumer_proof, &arm_proof, arm_binding, arm_ack, reset_ack, effect, reply)), effect, action)
        })
    }
    /// 🪢️ Resets a cancelled owned handback with its exact arm and consumer Posts.
    pub fn drive_local_owned_reset_armed_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
        arm_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Cursor::local_owned_reset_armed_demand()? };
        let take_binding = take.settled_receipt_binding().ok_or_else(invalid)?;let take_proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, take_binding))?.ok_or_else(invalid)?;
        let arm_binding = arm.settled_receipt_binding().ok_or_else(invalid)?;let arm_proof = control.with_original_work_and_construction(|work, recipient| arm.settled_receipt_proof(recipient, work, arm_binding))?.ok_or_else(invalid)?;
        let consumer_binding = consumer.settled_receipt_binding().ok_or_else(invalid)?;let cursor = &mut self.cursor;
        let consumer_proof = control.with_original_work_and_construction(|work, recipient| consumer.settled_receipt_proof(recipient, work, consumer_binding))?.ok_or_else(invalid)?;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |control, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| cursor.reset_local_recovery_owned_armed_retirement(control, &take_proof, take_binding, owner, consumer_ack, &consumer_proof, &arm_proof, arm_binding, arm_ack, reset_ack, effect, reply)), effect, action)
        })
    }
    /// 📐️ Quotes transfer of the exact owned local result and its successor link.
    pub fn local_owned_consumer_demand() -> Result<RetirementDemand, ValueError> { ZoneLocalHandoff::transfer_demand() }
    /// 📤️ Transfers a live owned result under its accepted original take Post.
    pub fn drive_local_owned_consumer_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut ZoneLocalHandoff, output: &mut Option<ZoneLocalOutcome>, ack: &mut Option<ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !authority_matches(source, generation, revision) { return Err(invalid()); }self.same(source.try_borrow()?, generation, revision, control)?;
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::local_owned_consumer_demand()? };
        let binding = take.settled_receipt_binding().ok_or_else(invalid)?;
        control.receive_settled_receipt_effect_preserving(take, binding, demand, 1, frame, authority, |_, effect, authority, action, proof, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| owner.transfer(proof, binding, output, ack, effect, reply)), effect, action)
        })
    }
    /// 📤️ Transfers an owned result during original decoder retirement.
    pub fn drive_local_owned_consumer_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut ZoneLocalHandoff, output: &mut Option<ZoneLocalOutcome>, ack: &mut Option<ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        use semio_framework_value_native_owned::owned::NativeLocalOperation;
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) { return Err(invalid()); }
        let demand = if frame.has_pending_recovery() { frame.pending_request().ok_or_else(invalid)?.0 } else { Self::local_owned_consumer_demand()? };
        let binding = take.settled_receipt_binding().ok_or_else(invalid)?;
        let proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, binding))?.ok_or_else(invalid)?;
        control.receive_original_effect_preserving_receipt_with(demand, 1, frame, authority, |_, effect, authority, action, _| {
            authority.drive(&mut NativeLocalOperation::Reply(&mut |effect, reply| owner.transfer(&proof, binding, output, ack, effect, reply)), effect, action)
        })
    }
    /// 📐️ Quotes the private local outcome retirement frontier.
    pub fn local_outcome_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.cursor.local_outcome_close_demand(body) }
    /// ⛽️ Quotes the private local outcome retirement Work.
    pub fn local_outcome_close_work(&self, body: usize) -> Result<u64, ValueError> { self.cursor.local_outcome_close_work(body) }
    /// 👶️ Reports whether the private outcome needs its original Birth loan.
    pub fn local_outcome_requires_original_birth(&self) -> bool { self.cursor.local_outcome_requires_original_birth() }
    /// 👶️ Settles the private outcome Birth under the same accepted take Post.
    pub fn local_outcome_original_birth(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<OriginalRetirementPoll, ValueError> {
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) || !self.cursor.local_outcome_requires_original_birth() { return Err(invalid()); }
        let binding = take.settled_receipt_binding().ok_or_else(invalid)?;
        let proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, binding))?.ok_or_else(invalid)?;
        control.with_original_close(|loan| Ok(self.cursor.local_outcome_original_birth(&proof, loan, grant)))
    }
    /// ♻️ Retires the private local outcome under its exact accepted take Post.
    pub fn retire_local_recovery_outcome(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>, body: usize,
    ) -> Result<Option<(OriginalRetirementPoll, u128)>, ValueError> {
        if !self.closing || self.advance_request.is_none() || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || !control.source_witness()?.matches(self.turn) || self.cursor.local_outcome_requires_original_birth() { return Err(invalid()); }
        let binding = take.settled_receipt_binding().ok_or_else(invalid)?;
        let proof = control.with_original_work_and_construction(|work, recipient| take.settled_receipt_proof(recipient, work, binding))?.ok_or_else(invalid)?;
        let demand = self.cursor.local_outcome_close_demand(body)?;
        let work = self.cursor.local_outcome_close_work(body)?;
        control.with_original_effect_retirement_reported(demand, work, |control, effect| self.cursor.retire_local_outcome(&proof, control, body, effect))
    }
    /// 📐️ Quotes release of the original decoder request metadata after recovery.
    pub fn decoder_recovery_release_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<(usize, u64, semio_framework_value::RetainedCloneGrant)>>(), depth: 1, ..Default::default() } }
    /// 🧾️ Releases only fully settled decoder request metadata under its original effect.
    pub fn finish_decoder_recovery(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::decoder_recovery_release_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if effect.work_source_turn() != Some(self.turn) || self.advance_request.is_none() || !(if self.closing { self.decoder_recovery() == DecoderRecovery::Release } else { self.cursor.ready() }) { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.advance_request = None; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes the next controlled close frontier.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing || self.advance_request.is_some() { return Err(invalid()); }
        if !self.retirement.is_empty() || self.staged.is_some() { self.retirement.next_owner_demands::<Vec<CheckResult>>(self.staged.is_some(), &None, body) } else { self.cursor.close_demands(body) }
    }
    /// 🧮️ Quotes close work.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing || self.advance_request.is_some() { return Err(invalid()); }
        if !self.retirement.is_empty() || self.staged.is_some() { self.retirement.next_owner_work::<Vec<CheckResult>>(self.staged.is_some(), &None, body) } else { self.cursor.close_work_demand(body) }
    }
    /// ♻️ Retires one admitted decoder frontier.
    pub fn close_step(&mut self, control: &mut dyn OriginalRetirementControl, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        use semio_framework_value::RetirementPollExit as Exit;
        if !self.closing || control.ledger_identity() != self.ledger || control.retirement_recipient_identity() != self.recipient || effect.work_source_turn() != Some(self.turn) { return Exit::settle(effect, Err(invalid().into())); }
        if !self.retirement.is_empty() {
            let body = effect.grant().maximum_copy_bytes;
            let result = Exit::resume(self.retirement.step_controlled(body, effect, control));
            return Exit::settle(effect, result);
        }
        if self.staged.is_some() {
            let turn = self.retirement.begin_granted(&mut self.staged, effect);
            return Exit::settle(effect, turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into));
        }
        self.cursor.close_step(control, effect)
    }
    /// 🏁️ Whether controlled closure released every decoder owner.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.advance_request.is_none() && self.cursor.terminal_is_empty() && self.staged.is_none() && self.retirement.is_empty() }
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
