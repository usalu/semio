//! 📏️ Bounded fixed wire over one still-resident original range effect.
use super::*;

pub(super) const RANGE_SOURCE_URL_BYTES: usize = 87;
pub(super) const RANGE_SOURCE_BYTES: usize = super::super::ORIGINAL_RANGE_SOURCE_BYTES;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RangeStamp {
    effect: usize,
    url: (usize, usize, usize),
    request: u64,
    operation: u64,
    generation: u64,
    revision: [u8; 32],
    offset: u64,
    length: u32,
}

pub(super) struct RangeSource<'a> { stamp: RangeStamp, url: &'a [u8] }
impl<'a> RangeSource<'a> {
    pub(super) fn from_effect(effect: &'a Effect) -> Result<Self, ValueError> {
        let Effect::CurrentByteRange { req, operation, generation, revision, url, offset, length } = effect else { return Err(mesh_refusal("original range Effect source differs")); };
        if *operation == 0 || *length == 0 || *length > 65_536 || offset.checked_add(u64::from(*length)).is_none() || url.len() > RANGE_SOURCE_URL_BYTES || !url.starts_with("semio-blob:") { return Err(mesh_refusal("original range source bounds differ")); }
        Ok(Self { stamp: RangeStamp { effect: effect as *const Effect as usize, url: (url.as_ptr() as usize, url.len(), url.capacity()), request: req.0, operation: *operation, generation: *generation, revision: *revision, offset: *offset, length: *length }, url: url.as_bytes() })
    }
    pub(super) fn stamp(&self) -> RangeStamp { self.stamp }
    pub(super) fn byte(&self, index: usize) -> u8 {
        match index {
            0..=7 => self.stamp.request.to_le_bytes()[index],
            8..=15 => self.stamp.operation.to_le_bytes()[index - 8],
            16..=23 => self.stamp.generation.to_le_bytes()[index - 16],
            24..=55 => self.stamp.revision[index - 24],
            56..=63 => self.stamp.offset.to_le_bytes()[index - 56],
            64..=67 => self.stamp.length.to_le_bytes()[index - 64],
            68 => self.url.len() as u8,
            69..RANGE_SOURCE_BYTES => self.url.get(index - 69).copied().unwrap_or(0),
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RangePhase { Ready, Sent, Accepted, Returned }
impl RangePhase {
    pub(super) fn send(self) -> Result<Self, Self> { if self == Self::Ready { Ok(Self::Sent) } else { Err(self) } }
    pub(super) fn receive(self, expected: u64, sequence: u64, accepted: bool) -> Result<Self, Self> {
        if self != Self::Sent || expected != sequence { return Err(self); }
        Ok(if accepted { Self::Accepted } else { Self::Returned })
    }
    pub(super) fn retire(self) -> Result<Self, Self> { if self == Self::Accepted { Ok(Self::Returned) } else { Err(self) } }
}

pub(super) struct RangeCapture {
    pub(super) input: RetainedTurnInput,
    pub(super) policy: RetainedCloneGrant,
    pub(super) index: usize,
    pub(super) stamp: RangeStamp,
    pub(super) bytes: [u8; RANGE_SOURCE_BYTES],
    pub(super) offset: usize,
    pub(super) spent: RetainedCloneProgress,
    pub(super) work: u64,
    pub(super) fuel: u64,
    pub(super) deadline_us: u64,
    pub(super) sequence: u64,
    pub(super) phase: RangePhase,
    pub(super) fixed_preparation: bool,
    pub(super) local_copy_recorded: bool,
    pub(super) wire_recorded: bool,
    pub(super) wire_reserved: std::cell::Cell<bool>,
    pub(super) close: ManuallyDrop<Option<ControlledRetirement<Effect>>>,
}

/// 🫴️ Borrows the actual issued shard recipient and its still-owned original Effect together.
#[allow(dead_code)]
pub(crate) struct OriginRangeRecipient<'a> {
    recipient: super::super::IssuedShardRetainedRecipient<'a>,
    effect: &'a Effect,
    expected: &'a [u8; RANGE_SOURCE_BYTES],
    input: RetainedTurnInput,
    sequence: u64,
    stamp: RangeStamp,
    policy: RetainedCloneGrant,
    fuel: u64,
    prior_spent: RetainedCloneProgress,
    prior_work: u64,
    deadline_us: u64,
    wire_recorded: bool,
    wire_reserved: &'a std::cell::Cell<bool>,
}

#[allow(dead_code)]
impl<'a> OriginRangeRecipient<'a> {
    pub(crate) fn begin(turn: &'a mut super::super::IssuedShardTurn, event: &'a OriginalShardEvent, input: RetainedTurnInput, sequence: u64) -> Result<Self, ValueError> {
        let capture = event.range.as_ref().ok_or_else(|| mesh_refusal("originating range source is absent"))?;
        if capture.phase != RangePhase::Sent || capture.input != input || capture.sequence != sequence { return Err(mesh_refusal("originating range checkout or sequence differs")); }
        if event.input.issued_input() != Some(turn.original_input()) { return Err(mesh_refusal("originating actor Source differs from issued batch")); }
        event.input.guest_policy(input)?;
        let effect = event.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("originating range Effect is absent"))?;
        if RangeSource::from_effect(effect)?.stamp() != capture.stamp { return Err(mesh_refusal("originating range Effect changed")); }
        let mut policy = mesh_remaining(capture.policy, capture.spent)?;
        policy.maximum_items = policy.maximum_items.checked_sub(1).ok_or_else(|| mesh_refusal("originating range item reserve is absent"))?;
        policy.maximum_copy_bytes = policy.maximum_copy_bytes.checked_sub(std::mem::size_of::<Option<RangeCapture>>()).ok_or_else(|| mesh_refusal("originating range copy reserve is absent"))?;
        let mut fuel = capture.fuel.checked_sub(capture.work).and_then(|remaining| remaining.checked_sub(1)).ok_or_else(|| mesh_refusal("originating range work reserve is absent"))?;
        if capture.wire_recorded {
            policy = mesh_remaining(policy, recipient_wire::fixed_wire_reserve_demand())?;
            fuel = fuel.checked_sub(3).ok_or_else(|| mesh_refusal("originating fixed wire close work is absent"))?;
        }
        let root = *turn.original_input();
        let recipient = if let Some(issued) = turn.issued_envelope(0) {
            if issued != root { return Err(mesh_refusal("originating batch checkout differs")); }
            turn.resume_envelope_recipient(0)?
        } else {
            turn.envelope_recipient(0)?
        };
        Ok(Self { recipient, effect, expected: &capture.bytes, input, sequence, stamp: capture.stamp, policy, fuel, prior_spent: capture.spent, prior_work: capture.work, deadline_us: capture.deadline_us, wire_recorded: capture.wire_recorded, wire_reserved: &capture.wire_reserved })
    }
    pub(super) fn original_input(&self) -> &RetainedTurnInput { self.recipient.original_input() }
    pub(super) fn source_effect(&self) -> &Effect { self.effect }
    pub(super) fn remaining_grant(&self) -> Result<RetainedCloneGrant, ValueError> {
        let original = self.recipient.remaining_grant()?;
        let (active, _) = self.recipient.active_receipt();
        let policy = mesh_remaining(self.policy, active)?;
        Ok(RetainedCloneGrant { maximum_items: original.maximum_items.min(policy.maximum_items), maximum_copy_bytes: original.maximum_copy_bytes.min(policy.maximum_copy_bytes), maximum_capacity_bytes: original.maximum_capacity_bytes.min(policy.maximum_capacity_bytes), maximum_release_bytes: original.maximum_release_bytes.min(policy.maximum_release_bytes), maximum_depth: original.maximum_depth.min(policy.maximum_depth) })
    }
    pub(super) fn remaining_fuel(&self) -> Result<u64, ValueError> {
        let (_, active_work) = self.recipient.active_receipt();
        let fuel = self.fuel.checked_sub(active_work).ok_or_else(|| mesh_refusal("originating range work exceeds its offered loan"))?;
        Ok(self.recipient.remaining_work()?.fuel.min(fuel))
    }
}

#[allow(dead_code)]
#[path = "range-recipient-wire.rs"]
mod recipient_wire;
pub(crate) use recipient_wire::FixedNativeRangeSlot;
pub(super) use recipient_wire::fixed_wire_reserve_demand;

#[allow(dead_code)]
#[path = "range-recipient-copy.rs"]
mod recipient_copy;
#[cfg(any(test, feature = "testkit"))]
pub(super) use recipient_copy::{OriginRangeCopy, OriginRangeCopyReceipt};

#[cfg(test)]
#[path = "range-source-tests.rs"]
mod tests;
