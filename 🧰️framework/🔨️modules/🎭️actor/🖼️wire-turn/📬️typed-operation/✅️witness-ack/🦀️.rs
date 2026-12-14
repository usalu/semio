//! ✅️ Closed fixed framing for exact witness-page acknowledgement exchanges.
use super::TypedOperationResultToken;

pub const WITNESS_ACK_MAGIC: &[u8] = b"semio.witness-page-ack.v1\0";
pub const WITNESS_ACK_BODY_BYTES: usize = 43;
pub const WITNESS_ACK_BYTES: usize = WITNESS_ACK_MAGIC.len() + WITNESS_ACK_BODY_BYTES;

/// 🪜️ One phase of a bounded acknowledgement exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessAckPhase { Request, Result, Accepted, Settled, Release }

/// 🧾️ The originating owner's exact reported outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessAckOutcome { Pending, Refused, Applied }

/// 🪪️ A frame identifies the complete result token, immutable birth and request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessAckFrame {
    pub phase: WitnessAckPhase,
    pub outcome: Option<WitnessAckOutcome>,
    pub token: TypedOperationResultToken,
    pub admission_generation: u64,
    pub request_id: u64,
}

impl WitnessAckFrame {
    /// 📤️ Encodes only a closed valid frame; encoding grants no acknowledgement authority.
    pub fn encode(self) -> Option<[u8; WITNESS_ACK_BYTES]> {
        if self.request_id == 0 || (self.phase == WitnessAckPhase::Request) != self.outcome.is_none() { return None }
        let mut frame = [0; WITNESS_ACK_BYTES];
        frame[..WITNESS_ACK_MAGIC.len()].copy_from_slice(WITNESS_ACK_MAGIC);
        let b = &mut frame[WITNESS_ACK_MAGIC.len()..];
        b[0] = match self.phase { WitnessAckPhase::Request => 0, WitnessAckPhase::Result => 1, WitnessAckPhase::Accepted => 2, WitnessAckPhase::Settled => 3, WitnessAckPhase::Release => 4 };
        b[1] = match self.outcome { None => 0, Some(WitnessAckOutcome::Pending) => 1, Some(WitnessAckOutcome::Refused) => 2, Some(WitnessAckOutcome::Applied) => 3 };
        b[2..6].copy_from_slice(&self.token.receiver.to_le_bytes());
        b[6..14].copy_from_slice(&self.token.operation.to_le_bytes());
        b[14..22].copy_from_slice(&self.token.generation.to_le_bytes());
        b[22..26].copy_from_slice(&self.token.sequence.to_le_bytes());
        b[26] = self.token.attempt;
        b[27..35].copy_from_slice(&self.admission_generation.to_le_bytes());
        b[35..43].copy_from_slice(&self.request_id.to_le_bytes());
        Some(frame)
    }
}

/// 📥️ Decodes exact framing without allocating or inferring owner acceptance.
pub fn decode(frame: &[u8]) -> Option<WitnessAckFrame> {
    let b = frame.strip_prefix(WITNESS_ACK_MAGIC)?;
    if b.len() != WITNESS_ACK_BODY_BYTES { return None }
    let phase = match b[0] { 0 => WitnessAckPhase::Request, 1 => WitnessAckPhase::Result, 2 => WitnessAckPhase::Accepted, 3 => WitnessAckPhase::Settled, 4 => WitnessAckPhase::Release, _ => return None };
    let outcome = match b[1] { 0 => None, 1 => Some(WitnessAckOutcome::Pending), 2 => Some(WitnessAckOutcome::Refused), 3 => Some(WitnessAckOutcome::Applied), _ => return None };
    let request_id = u64::from_le_bytes(b[35..43].try_into().ok()?);
    if request_id == 0 || (phase == WitnessAckPhase::Request) != outcome.is_none() { return None }
    Some(WitnessAckFrame {
        phase, outcome,
        token: TypedOperationResultToken {
            receiver: u32::from_le_bytes(b[2..6].try_into().ok()?),
            operation: u64::from_le_bytes(b[6..14].try_into().ok()?),
            generation: u64::from_le_bytes(b[14..22].try_into().ok()?),
            sequence: u32::from_le_bytes(b[22..26].try_into().ok()?),
            attempt: b[26],
        },
        admission_generation: u64::from_le_bytes(b[27..35].try_into().ok()?), request_id,
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
