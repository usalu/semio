//! 📦 A Source-funded fixed native range wire owner, not yet admitted to transport.
use super::*;
use crate::range_wire::{encode_range_fields, encode_range_wire_projected, RangeWireFields, RangeWireProjection, NATIVE_RANGE_WIRE_BYTES};

/// 🧳 Retains one fixed wire and the exact issued Source that paid for its construction.
#[must_use]
pub(crate) struct OriginRangeWire {
    root: RetainedTurnInput,
    actor: u64,
    deadline_us: u64,
    input: RetainedTurnInput,
    sequence: u64,
    stamp: RangeStamp,
    prior_spent: RetainedCloneProgress,
    prior_work: u64,
    prior_policy: RetainedCloneGrant,
    prior_fuel: u64,
    projection: RangeWireProjection,
    bytes: [u8; NATIVE_RANGE_WIRE_BYTES],
    valid: bool,
    committed: bool,
}

/// 📥 One pre-admitted inline slot that keeps its owner in place.
#[derive(Default)]
pub(crate) struct FixedNativeRangeSlot { owner: Option<OriginRangeWire>, closing: Option<FixedWireCloseCursor>, #[cfg(test)] pub(super) inject_bad_guest_return: bool }

#[derive(Clone, Copy, PartialEq, Eq)]
enum FixedWireClosePhase { Held, Debited, Returned, Retiring, RetireDebited, Retired, Failed }

struct FixedWireCloseCursor {
    wire: Option<OriginRangeWire>,
    root: RetainedTurnInput,
    actor: u64,
    input: RetainedTurnInput,
    sequence: u64,
    stamp: RangeStamp,
    fresh: RetainedTurnInput,
    progress: RetainedCloneProgress,
    work: u64,
    accepted: bool,
    phase: FixedWireClosePhase,
}

impl FixedNativeRangeSlot {
    pub(crate) fn occupied(&self) -> bool { self.owner.is_some() || self.closing.as_ref().is_some_and(|cursor| cursor.phase != FixedWireClosePhase::Retired || cursor.wire.is_some()) }
    pub(crate) fn output_mut(&mut self) -> Option<&mut Option<OriginRangeWire>> { if self.occupied() { None } else { Some(&mut self.owner) } }
    pub(crate) fn close_failed(&self) -> bool {
        self.closing.as_ref().is_some_and(|cursor| !matches!(cursor.phase, FixedWireClosePhase::Returned | FixedWireClosePhase::Retired))
    }
    pub(crate) fn close_route(&self) -> Option<(u64, RetainedTurnInput, bool)> {
        if let Some(owner) = self.owner.as_ref() {
            return owner.bytes().map(|_| (owner.actor, owner.root, false));
        }
        let cursor = self.closing.as_ref()?;
        (cursor.phase == FixedWireClosePhase::Returned).then_some((cursor.actor, cursor.root, true))
    }
    pub(crate) fn close_status(&self) -> Option<(bool, bool)> { self.closing.as_ref().map(|cursor| (cursor.accepted, matches!(cursor.phase, FixedWireClosePhase::Returned | FixedWireClosePhase::Retired))) }
    pub(crate) fn owner(&self) -> Option<&OriginRangeWire> { self.owner.as_ref() }
    pub(crate) fn owner_mut(&mut self) -> Option<&mut OriginRangeWire> { self.owner.as_mut() }
    pub(crate) fn inspect(&self) -> Option<(u64, RetainedTurnInput, u64, &[u8; NATIVE_RANGE_WIRE_BYTES])> {
        let owner = self.owner.as_ref()?;
        Some((owner.actor, owner.input, owner.sequence, owner.bytes()?))
    }
}

pub(super) fn fixed_wire_close_birth_demand() -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 2, copied_bytes: std::mem::size_of::<Option<OriginRangeWire>>() + std::mem::size_of::<Option<FixedWireCloseCursor>>(), ..Default::default() }
}

pub(super) fn fixed_wire_reserve_demand() -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 3, copied_bytes: std::mem::size_of::<Option<OriginRangeWire>>() * 2 + std::mem::size_of::<Option<FixedWireCloseCursor>>(), ..Default::default() }
}

impl OriginRangeWire {
    pub(super) fn bytes(&self) -> Option<&[u8; NATIVE_RANGE_WIRE_BYTES]> { (self.valid && self.committed).then_some(&self.bytes) }
}

impl OriginRangeRecipient<'_> {
    /// 📦 Builds one bounded caller-owned wire under the actual issued recipient.
    pub(crate) fn prepare_wire(&mut self, packet: &super::super::super::ShardOutcome, output: &mut Option<OriginRangeWire>) -> Result<bool, ValueError> {
        let super::super::super::ShardOutcome::OriginalRange { actor, input, receiving_sequence, retained_policy, work_fuel, deadline_us, source_spent, source_work_units_spent, bytes } = packet else { return Err(mesh_refusal("originating range wire packet differs")); };
        if *input != self.input || *receiving_sequence != self.sequence || *source_spent != self.prior_spent || *source_work_units_spent != self.prior_work || *retained_policy != self.policy || *work_fuel != self.fuel || *deadline_us != self.deadline_us || bytes != self.expected { return Err(mesh_refusal("originating range wire packet changed")); }
        self.prepare_wire_inner(*actor, output, |projection, bytes| { assert!(encode_range_wire_projected(packet, bytes, Some(projection))); })
    }

    /// 📏 Writes the fixed owner directly from the actual captured Effect without a packet or Vec.
    pub(crate) fn prepare_wire_direct(&mut self, actor: u64, output: &mut Option<OriginRangeWire>) -> Result<bool, ValueError> {
        let input = self.input;
        let sequence = self.sequence;
        let deadline_us = self.deadline_us;
        let source = self.expected;
        self.prepare_wire_inner(actor, output, |projection, bytes| {
            encode_range_fields(RangeWireFields { actor, input: &input, deadline_us, sequence, bytes: source }, bytes, projection);
        })
    }

    fn prepare_wire_inner(&mut self, actor: u64, output: &mut Option<OriginRangeWire>, encode: impl FnOnce(RangeWireProjection, &mut [u8; NATIVE_RANGE_WIRE_BYTES])) -> Result<bool, ValueError> {
        if output.is_some() || self.wire_recorded || self.wire_reserved.get() { return Err(mesh_refusal("originating range wire slot is occupied")); }
        let copied = std::mem::size_of::<Option<OriginRangeWire>>().checked_add(NATIVE_RANGE_WIRE_BYTES).ok_or_else(|| mesh_refusal("originating range wire quote overflow"))?;
        let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: copied, ..Default::default() };
        let work = NATIVE_RANGE_WIRE_BYTES as u64 + 1;
        let reserve = fixed_wire_reserve_demand();
        let reserved = progress.checked_add(reserve)?;
        let reserved_work = work.checked_add(3).ok_or_else(|| mesh_refusal("originating range wire close work overflow"))?;
        if !reserved.fits(self.remaining_grant()?) || self.remaining_fuel()? < reserved_work { return Ok(false); }
        let projection = RangeWireProjection {
            retained_policy: mesh_remaining(self.policy, reserved)?,
            work_fuel: self.fuel.checked_sub(reserved_work).ok_or_else(|| mesh_refusal("originating range wire fuel is absent"))?,
            source_spent: self.prior_spent.checked_add(progress)?,
            source_work: self.prior_work.checked_add(work).ok_or_else(|| mesh_refusal("originating range wire work overflow"))?,
        };
        self.wire_reserved.set(true);
        let mut wire = OriginRangeWire { root: *self.original_input(), actor, deadline_us: self.deadline_us, input: self.input, sequence: self.sequence, stamp: self.stamp, prior_spent: self.prior_spent, prior_work: self.prior_work, prior_policy: self.policy, prior_fuel: self.fuel, projection, bytes: [0; NATIVE_RANGE_WIRE_BYTES], valid: false, committed: false };
        encode(projection, &mut wire.bytes);
        *output = Some(wire);
        if let Err(error) = self.recipient.record_receipt(progress, work) { return Err(error); }
        output.as_mut().expect("constructed wire remains owned").valid = true;
        Ok(true)
    }
}

/// 📌 Borrows the exact issued recipient and committed wire while one owner move is quoted.
pub(crate) struct OriginRangeWireMoveReservation<'borrow, 'source> {
    _recipient: &'borrow mut OriginRangeRecipient<'source>,
    owner: std::pin::Pin<&'borrow OriginRangeWire>,
    demand: RetainedCloneProgress,
    work: u64,
}

impl OriginRangeWireMoveReservation<'_, '_> {
    pub(crate) fn demand(&self) -> (RetainedCloneProgress, u64) { (self.demand, self.work) }
    pub(crate) fn owner_address(&self) -> usize { self.owner.as_ref().get_ref() as *const OriginRangeWire as usize }
    pub(crate) fn bytes(&self) -> &[u8; NATIVE_RANGE_WIRE_BYTES] { self.owner.as_ref().get_ref().bytes().expect("reserved wire remains committed") }
}

impl<'source> OriginRangeRecipient<'source> {
    /// 📌 Quotes one fixed owner move without moving, spending or publishing the Source.
    pub(crate) fn reserve_wire_move<'borrow>(&'borrow mut self, owner: std::pin::Pin<&'borrow OriginRangeWire>) -> Result<Option<OriginRangeWireMoveReservation<'borrow, 'source>>, ValueError> {
        let wire = owner.as_ref().get_ref();
        if !wire.valid || !wire.committed || !self.wire_recorded || self.wire_reserved.get() || wire.root != *self.original_input() || wire.input != self.input || wire.sequence != self.sequence || wire.stamp != self.stamp || wire.projection.source_spent != self.prior_spent || wire.projection.source_work != self.prior_work || wire.projection.retained_policy != self.policy || wire.projection.work_fuel != self.fuel || &wire.bytes[NATIVE_RANGE_WIRE_BYTES - RANGE_SOURCE_BYTES..] != self.expected.as_slice() { return Err(mesh_refusal("originating range move belongs to a different Source")); }
        let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<OriginRangeWire>(), ..Default::default() };
        let work = 1;
        if !demand.fits(self.remaining_grant()?) || self.remaining_fuel()? < work { return Ok(None); }
        Ok(Some(OriginRangeWireMoveReservation { _recipient: self, owner, demand, work }))
    }
}

impl OriginalShardEvent {
    /// 📥 Moves the fixed owner into a retained close cursor under the actual fresh actor checkout.
    pub(crate) fn begin_fixed_wire_close(&mut self, turn: &mut super::super::IssuedShardTurn, actor: u64, slot: &mut FixedNativeRangeSlot, policy: RetainedCloneGrant, observed_now: Option<u64>) -> Result<bool, ValueError> {
        if slot.closing.as_ref().is_some_and(|cursor| cursor.phase != FixedWireClosePhase::Retired) { return Err(mesh_refusal("fixed range wire close cursor is occupied")); }
        let capture = self.range.as_ref().ok_or_else(|| mesh_refusal("fixed range close has no capture"))?;
        let accepted = match capture.phase { RangePhase::Accepted => true, RangePhase::Returned => false, _ => return Err(mesh_refusal("fixed range close has no receipt")) };
        let wire = slot.owner.as_ref().ok_or_else(|| mesh_refusal("fixed range close has no owner"))?;
        if !wire.valid || !wire.committed || wire.actor != actor || wire.input != capture.input || wire.sequence != capture.sequence || wire.stamp != capture.stamp || !capture.wire_recorded || self.input.issued_input() != Some(&wire.root) || turn.original_input() != &wire.root { return Err(mesh_refusal("fixed range close belongs to a different Source")); }
        let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("fixed range close Effect is absent"))?;
        if RangeSource::from_effect(effect)?.stamp() != wire.stamp { return Err(mesh_refusal("fixed range close Effect changed")); }
        if observed_now.is_none_or(|now| now >= wire.root.work.absolute_deadline_us) { return Ok(false); }
        if turn.issued_envelope(0) != Some(wire.root) { return Err(mesh_refusal("fixed range close issued recipient differs")); }
        let mut recipient = turn.resume_envelope_recipient(0)?;
        let progress = fixed_wire_close_birth_demand();
        let work = 2;
        let reserve = fixed_wire_reserve_demand();
        if !reserve.fits(recipient.remaining_grant()?) || recipient.remaining_work()?.fuel < 3 { return Ok(false); }
        let Some(fresh) = self.input.checkout_guest(policy)? else { return Ok(false) };
        let guest_grant = match self.input.guest_policy(fresh) {
            Ok(grant) => grant,
            Err(error) => { let _ = self.input.receive_guest_spent(fresh, Default::default(), 0, ActorGuestPhase::Dispatched); return Err(error); }
        };
        if !reserve.fits(guest_grant) || fresh.work.fuel < 3 {
            self.input.receive_guest_spent(fresh, Default::default(), 0, ActorGuestPhase::Dispatched)?;
            return Ok(false);
        }
        let wire = slot.owner.take().expect("validated fixed wire remains resident");
        let (root, prior_input, sequence, stamp) = (wire.root, wire.input, wire.sequence, wire.stamp);
        slot.closing = Some(FixedWireCloseCursor { wire: Some(wire), root, actor, input: prior_input, sequence, stamp, fresh, progress, work, accepted, phase: FixedWireClosePhase::Held });
        if let Err(error) = recipient.record_receipt(progress, work) {
            slot.closing.as_mut().expect("close owner remains resident").phase = FixedWireClosePhase::Failed;
            return Err(error);
        }
        slot.closing.as_mut().expect("close owner remains resident").phase = FixedWireClosePhase::Debited;
        #[cfg(test)]
        let returned_input = if slot.inject_bad_guest_return { RetainedTurnInput { epoch: fresh.epoch ^ 1, ..fresh } } else { fresh };
        #[cfg(not(test))]
        let returned_input = fresh;
        if let Err(error) = self.input.receive_guest_spent(returned_input, progress, work, ActorGuestPhase::Dispatched) { return Err(error); }
        slot.closing.as_mut().expect("close owner remains resident").phase = FixedWireClosePhase::Returned;
        Ok(true)
    }

    /// ♻️ Physically removes the fixed owner only after a second exact fresh Source checkout.
    pub(crate) fn finish_fixed_wire_close(&mut self, turn: &mut super::super::IssuedShardTurn, actor: u64, slot: &mut FixedNativeRangeSlot, policy: RetainedCloneGrant, observed_now: Option<u64>) -> Result<bool, ValueError> {
        let cursor = slot.closing.as_ref().ok_or_else(|| mesh_refusal("fixed range close cursor is absent"))?;
        if cursor.phase != FixedWireClosePhase::Returned || cursor.wire.is_none() || cursor.actor != actor || self.input.issued_input() != Some(&cursor.root) || turn.original_input() != &cursor.root { return Err(mesh_refusal("fixed range close cursor is not returnable")); }
        let capture = self.range.as_ref().ok_or_else(|| mesh_refusal("fixed range close capture is absent"))?;
        let disposition = if cursor.accepted { RangePhase::Accepted } else { RangePhase::Returned };
        if capture.phase != disposition || capture.input != cursor.input || capture.sequence != cursor.sequence || capture.stamp != cursor.stamp || !capture.wire_recorded { return Err(mesh_refusal("fixed range close capture differs")); }
        let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("fixed range close Effect is absent"))?;
        if RangeSource::from_effect(effect)?.stamp() != cursor.stamp { return Err(mesh_refusal("fixed range close Effect changed")); }
        if observed_now.is_none_or(|now| now >= cursor.root.work.absolute_deadline_us) { return Ok(false); }
        if turn.issued_envelope(0) != Some(cursor.root) { return Err(mesh_refusal("fixed range close issued recipient differs")); }
        let next = if cursor.accepted { None } else { Some(cursor.sequence.checked_add(1).ok_or_else(|| mesh_refusal("fixed range close sequence exhausted"))?) };
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<OriginRangeWire>>(), ..Default::default() };
        let mut work = 1;
        if next.is_some() {
            progress = progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<RangeCapture>>(), ..Default::default() })?;
            work += 1;
        }
        let mut recipient = turn.resume_envelope_recipient(0)?;
        if !progress.fits(recipient.remaining_grant()?) || recipient.remaining_work()?.fuel < work { return Ok(false); }
        let Some(fresh) = self.input.checkout_guest(policy)? else { return Ok(false) };
        let guest_grant = match self.input.guest_policy(fresh) {
            Ok(grant) => grant,
            Err(error) => { let _ = self.input.receive_guest_spent(fresh, Default::default(), 0, ActorGuestPhase::Dispatched); return Err(error); }
        };
        if !progress.fits(guest_grant) || fresh.work.fuel < work {
            self.input.receive_guest_spent(fresh, Default::default(), 0, ActorGuestPhase::Dispatched)?;
            return Ok(false);
        }
        let cursor = slot.closing.as_mut().expect("validated close cursor remains resident");
        cursor.fresh = fresh;
        cursor.progress = progress;
        cursor.work = work;
        cursor.phase = FixedWireClosePhase::Retiring;
        drop(cursor.wire.take());
        if let Some(next) = next { self.range = None; self.range_sequence = next; self.range_refused = true; }
        if let Err(error) = recipient.record_receipt(progress, work) {
            cursor.phase = FixedWireClosePhase::Failed;
            return Err(error);
        }
        cursor.phase = FixedWireClosePhase::RetireDebited;
        if let Err(error) = self.input.receive_guest_spent(fresh, progress, work, ActorGuestPhase::Dispatched) { return Err(error); }
        if next.is_none() { self.range.as_mut().expect("accepted capture remains resident").wire_recorded = false; }
        cursor.phase = FixedWireClosePhase::Retired;
        Ok(true)
    }

    /// 🧾 Commits a directly encoded wire against its exact captured Source once.
    pub(crate) fn record_origin_wire_direct(&mut self, actor: u64, wire: &mut OriginRangeWire) -> Result<(), ValueError> {
        let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("originating fixed range capture is absent"))?;
        if !wire.valid || wire.committed || !capture.wire_reserved.get() || capture.wire_recorded || self.input.issued_input() != Some(&wire.root) || capture.phase != RangePhase::Sent || wire.actor != actor || capture.input != wire.input || capture.sequence != wire.sequence || capture.deadline_us != wire.deadline_us || capture.stamp != wire.stamp || capture.spent != wire.prior_spent || capture.work != wire.prior_work || &wire.bytes[NATIVE_RANGE_WIRE_BYTES - RANGE_SOURCE_BYTES..] != capture.bytes.as_slice() { return Err(mesh_refusal("originating fixed range wire belongs to a different Source")); }
        let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("originating fixed range Effect is absent"))?;
        if RangeSource::from_effect(effect)?.stamp() != wire.stamp { return Err(mesh_refusal("originating fixed range Effect changed")); }
        let mut policy = mesh_remaining(capture.policy, capture.spent)?;
        policy.maximum_items = policy.maximum_items.checked_sub(1).ok_or_else(|| mesh_refusal("originating fixed range item reserve is absent"))?;
        policy.maximum_copy_bytes = policy.maximum_copy_bytes.checked_sub(std::mem::size_of::<Option<RangeCapture>>()).ok_or_else(|| mesh_refusal("originating fixed range copy reserve is absent"))?;
        let fuel = capture.fuel.checked_sub(capture.work).and_then(|remaining| remaining.checked_sub(1)).ok_or_else(|| mesh_refusal("originating fixed range work reserve is absent"))?;
        if policy != wire.prior_policy || fuel != wire.prior_fuel { return Err(mesh_refusal("originating fixed range budget changed")); }
        capture.spent = wire.projection.source_spent;
        capture.work = wire.projection.source_work;
        capture.wire_recorded = true;
        capture.wire_reserved.set(false);
        wire.committed = true;
        Ok(())
    }

    /// 🧾 Folds a wire's actual issued-recipient progress into its exact source packet once.
    pub(crate) fn record_origin_wire(&mut self, wire: &mut OriginRangeWire, packet: &mut super::super::super::ShardOutcome) -> Result<(), ValueError> {
        let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("originating range capture is absent"))?;
        if !wire.valid || wire.committed || !capture.wire_reserved.get() || capture.wire_recorded || self.input.issued_input() != Some(&wire.root) || capture.phase != RangePhase::Sent || capture.input != wire.input || capture.sequence != wire.sequence || capture.stamp != wire.stamp || capture.spent != wire.prior_spent || capture.work != wire.prior_work { return Err(mesh_refusal("originating range wire belongs to a different Source")); }
        let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("originating range Effect is absent"))?;
        if RangeSource::from_effect(effect)?.stamp() != wire.stamp { return Err(mesh_refusal("originating range Effect changed")); }
        let super::super::super::ShardOutcome::OriginalRange { actor, input, receiving_sequence, retained_policy, work_fuel, deadline_us, source_spent, source_work_units_spent, bytes } = packet else { return Err(mesh_refusal("originating range wire packet differs")); };
        if *actor != wire.actor || *deadline_us != wire.deadline_us || *input != wire.input || *receiving_sequence != wire.sequence || *source_spent != wire.prior_spent || *source_work_units_spent != wire.prior_work || *retained_policy != wire.prior_policy || *work_fuel != wire.prior_fuel || *bytes != capture.bytes { return Err(mesh_refusal("originating range wire packet changed")); }
        capture.spent = wire.projection.source_spent;
        capture.work = wire.projection.source_work;
        capture.wire_recorded = true;
        capture.wire_reserved.set(false);
        wire.committed = true;
        *source_spent = wire.projection.source_spent;
        *source_work_units_spent = wire.projection.source_work;
        *retained_policy = wire.projection.retained_policy;
        *work_fuel = wire.projection.work_fuel;
        Ok(())
    }
}
