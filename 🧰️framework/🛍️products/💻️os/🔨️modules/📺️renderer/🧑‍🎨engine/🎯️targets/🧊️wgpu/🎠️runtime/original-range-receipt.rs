//! 🧾️ Refuses unmounted original range receipts without completing the scheduler turn.

use super::{ActorId, FrameIngress, Instant, Lane, ParallelRuntime, RetainedCloneGrant, RetainedCloneProgress, RetainedTurnInput, ShardFrame, ShardOutcome};
use semio_framework_actor::pack::PackError;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
struct RangeReceiving {
    input: RetainedTurnInput,
    remaining: RetainedCloneGrant,
    fuel: u64,
    deadline_us: u64,
    sequence: u64,
    spent: RetainedCloneProgress,
    spent_work: u64,
}

fn within(narrow: RetainedCloneGrant, wide: RetainedCloneGrant) -> bool {
    narrow.maximum_items <= wide.maximum_items
        && narrow.maximum_copy_bytes <= wide.maximum_copy_bytes
        && narrow.maximum_capacity_bytes <= wide.maximum_capacity_bytes
        && narrow.maximum_release_bytes <= wide.maximum_release_bytes
        && narrow.maximum_depth <= wide.maximum_depth
}

fn checkout_within(input: RetainedTurnInput, issued: RetainedTurnInput) -> bool {
    (input.operation, input.generation, input.epoch) == (issued.operation, issued.generation, issued.epoch)
        && input.work.clock_binding == issued.work.clock_binding
        && input.work.absolute_deadline_us == issued.work.absolute_deadline_us
        && input.work.fuel <= issued.work.fuel
        && within(input.grant, issued.grant)
}

impl RangeReceiving {
    fn validate(&self, issued: RetainedTurnInput) -> Result<(), PackError> {
        const REFUSED: PackError = PackError::InvalidRetainedTurn("range receiving checkout differs from the original actor grant");
        let input = self.input;
        if !checkout_within(input, issued)
            || self.sequence == 0
            || self.deadline_us == 0
            || self.deadline_us > input.work.absolute_deadline_us
        {
            return Err(REFUSED);
        }
        let receipt = input.return_original(self.spent, self.spent_work).map_err(|_| REFUSED)?;
        if self.fuel > receipt.remaining_fuel || !within(self.remaining, receipt.remaining) {
            return Err(REFUSED);
        }
        Ok(())
    }
}

/// 📦️ A bounded original packet whose actor checkout has been validated against the issued grant.
pub struct OriginalRangeOffer { outcome: ShardOutcome }

impl OriginalRangeOffer {
    fn checked(issued: RetainedTurnInput, outcome: ShardOutcome) -> Result<Self, ShardOutcome> {
        let ShardOutcome::OriginalRange { input, retained_policy, work_fuel, deadline_us, receiving_sequence, source_spent, source_work_units_spent, bytes, .. } = &outcome else { return Err(outcome) };
        let receiving = RangeReceiving { input: *input, remaining: *retained_policy, fuel: *work_fuel, deadline_us: *deadline_us, sequence: *receiving_sequence, spent: *source_spent, spent_work: *source_work_units_spent };
        let read64 = |start: usize| u64::from_le_bytes(bytes[start..start + 8].try_into().expect("fixed range field"));
        let request = read64(0);
        let operation = read64(8);
        let offset = read64(56);
        let length = u32::from_le_bytes(bytes[64..68].try_into().expect("fixed range length"));
        let url_len = bytes[68] as usize;
        let valid_url = url_len <= 87 && std::str::from_utf8(&bytes[69..69 + url_len]).is_ok_and(|url| url.starts_with("semio-blob:"))
            && bytes[69 + url_len..].iter().all(|byte| *byte == 0);
        if receiving.validate(issued).is_err() || request == 0 || operation == 0 || length == 0 || length > 65_536 || offset.checked_add(u64::from(length)).is_none() || !valid_url { return Err(outcome); }
        Ok(Self { outcome })
    }

    /// ↩️ Returns the unchanged source outcome for an explicit refusal path.
    pub fn into_outcome(self) -> ShardOutcome { self.outcome }

    fn bytes(&self) -> &[u8; 156] { let ShardOutcome::OriginalRange { bytes, .. } = &self.outcome else { unreachable!() }; bytes }
    fn number(&self, start: usize) -> u64 { u64::from_le_bytes(self.bytes()[start..start + 8].try_into().expect("validated range field")) }
    /// 🧷️ The issued actor Source identity carried by the exact checkout.
    pub fn source_identity(&self) -> (u64, u64, u64, u64) {
        let ShardOutcome::OriginalRange { input, receiving_sequence, .. } = &self.outcome else { unreachable!() };
        (input.operation, input.generation, input.epoch, *receiving_sequence)
    }
    pub fn actor(&self) -> u64 { let ShardOutcome::OriginalRange { actor, .. } = &self.outcome else { unreachable!() }; *actor }
    pub fn request_id(&self) -> u64 { self.number(0) }
    pub fn operation(&self) -> u64 { self.number(8) }
    pub fn generation(&self) -> u64 { self.number(16) }
    pub fn revision(&self) -> [u8; 32] { self.bytes()[24..56].try_into().expect("validated revision") }
    pub fn offset(&self) -> u64 { self.number(56) }
    pub fn length(&self) -> u32 { u32::from_le_bytes(self.bytes()[64..68].try_into().expect("validated length")) }
    pub fn url(&self) -> &str { std::str::from_utf8(&self.bytes()[69..69 + self.bytes()[68] as usize]).expect("validated range URL") }
}

impl ParallelRuntime {
    /// 📥️ Validates an original actor checkout without settling or discarding its parked source.
    pub async fn validate_range_offer(&self, outcome: ShardOutcome) -> Result<OriginalRangeOffer, ShardOutcome> {
        let actor = match &outcome { ShardOutcome::OriginalRange { actor, .. } => ActorId(*actor), _ => return Err(outcome) };
        let Some(issued) = self.kernel.issued_original_input(actor) else { return Err(outcome) };
        if self.kernel.actor_record(actor).await.is_none() { return Err(outcome); }
        OriginalRangeOffer::checked(issued, outcome)
    }

    /// ⏳️ Counts only actual turn outcomes and returns range control to its pinned shard.
    pub async fn wait_for_turn_outcomes(&self, expected: usize, timeout: Duration) -> Vec<ShardOutcome> {
        let start = Instant::now();
        let mut outcomes = Vec::new();
        while outcomes.len() < expected {
            let time_left = timeout.saturating_sub(start.elapsed());
            let batch = self.wait_for_outcomes(1, time_left);
            if batch.is_empty() { break; }
            for outcome in batch {
                match outcome {
                    ShardOutcome::OriginalRange {
                        actor, input, retained_policy, work_fuel, deadline_us, receiving_sequence,
                        source_spent, source_work_units_spent, ..
                    } => {
                        let receiving = RangeReceiving {
                            input, remaining: retained_policy, fuel: work_fuel, deadline_us,
                            sequence: receiving_sequence, spent: source_spent, spent_work: source_work_units_spent,
                        };
                        if let Err(error) = self.refuse_unmounted_range(ActorId(actor), receiving).await {
                            outcomes.push(ShardOutcome::Fault { actor, message: error.to_string() });
                        }
                    }
                    ordinary => outcomes.push(ordinary),
                }
            }
            if time_left.is_zero() { break; }
        }
        outcomes
    }

    /// ↩️ Returns a staged original offer to its exact actor without accepting the request.
    pub async fn refuse_range_offer(&self, offer: &OriginalRangeOffer) -> Result<(), PackError> {
        let ShardOutcome::OriginalRange { actor, input, retained_policy, work_fuel, deadline_us, receiving_sequence, source_spent, source_work_units_spent, .. } = &offer.outcome else { return Err(PackError::InvalidLifecycle("range offer lost its original packet")); };
        let receiving = RangeReceiving { input: *input, remaining: *retained_policy, fuel: *work_fuel, deadline_us: *deadline_us, sequence: *receiving_sequence, spent: *source_spent, spent_work: *source_work_units_spent };
        self.refuse_unmounted_range(ActorId(*actor), receiving).await
    }

    async fn refuse_unmounted_range(&self, actor: ActorId, receiving: RangeReceiving) -> Result<(), PackError> {
        let issued = self.kernel.issued_original_input(actor).ok_or(PackError::InvalidLifecycle("range actor no longer holds an original turn"))?;
        receiving.validate(issued)?;
        let record = self.kernel.actor_record(actor).await.ok_or(PackError::InvalidLifecycle("range actor is absent"))?;
        let shard = self.shards.get(record.shard.0 as usize).ok_or(PackError::InvalidLifecycle("range actor's shard is absent"))?;
        let mut frame = Vec::new();
        ShardFrame::RangeReceived {
            actor, input: receiving.input, receiving_sequence: receiving.sequence,
            spent: Default::default(), work_units_spent: 0, accepted: false,
        }.pack_encode(&mut frame).await?;
        match shard.send_frame(frame, Lane::Interactive).await {
            FrameIngress::Admitted => Ok(()),
            FrameIngress::Rejected(owner) => {
                owner.close();
                Err(PackError::InvalidLifecycle("range refusal was not admitted by the originating shard"))
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "original-range-intake.rs"]
mod intake;
#[cfg(not(target_arch = "wasm32"))]
pub use intake::{NativeRangeAcknowledgement, PendingNativeRangeReceive, RetainedNativeRangeReceive, SettledNativeRangeAcknowledgement};

#[cfg(test)]
#[path = "original-range-receipt-tests.rs"]
mod tests;
