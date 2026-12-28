//! 🫥️ Transport form of a large operation payload: the envelope carries its address, the bytes travel as one
//! content-addressed blob. Twin of `🟦️.ts`; shared rows in `🧫️fixtures/🔣️.json`.

use super::{DOCUMENT_BACKBONE_CUT_BYTES, encode_envelope};
use crate::{CausalPayload, MutationEnvelope};
use semio_framework_replication_ids::SchemaId;

/// 📏️ The longest payload a stored reference may stand for, as its schema and TS twin declare it.
const REFERENCED_PAYLOAD_MAXIMUM_BYTES: usize = 262_144;

/// 🏷️ Marks a payload schema whose payload is a [`PayloadReference`].
pub const REFERENCED_PAYLOAD_SCHEMA_PREFIX: &str = "blob-ref/v1:";
/// 📏️ BLAKE3 hash, then the little-endian `u64` length.
pub const REFERENCED_PAYLOAD_BYTES: usize = 40;
/// 📐️ Smallest payload a sender references.
pub const REFERENCED_PAYLOAD_MINIMUM_BYTES: usize = 1_024;
/// 🚫️ Payload schemas the authority itself reads, which therefore always travel inline.
const INLINE_SCHEMAS: [&str; 2] = ["semio.history.transition", "db.pathmap.v1"];

/// 🎚️ One of the two payloads of an envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadSlot {
    Diff,
    Inverse,
}

/// 🎚️ Both payloads, in wire order.
pub const PAYLOAD_SLOTS: [PayloadSlot; 2] = [PayloadSlot::Diff, PayloadSlot::Inverse];

/// 🔏️ The address of one referenced payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayloadReference {
    pub hash: [u8; 32],
    pub length: u64,
}

impl PayloadReference {
    /// 🔤️ The blob address: the hash in lower hex.
    pub fn address(&self) -> String {
        semio_framework_hash::hex_lower(&self.hash)
    }

    fn of(bytes: &[u8]) -> Self {
        Self { hash: *semio_framework_hash::hash(bytes).as_bytes(), length: bytes.len() as u64 }
    }
}

/// ⛔️ Why a reference or its bytes were refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadReferenceRefusal {
    Malformed,
    Length,
    Hash,
}

fn parts(envelope: &MutationEnvelope, slot: PayloadSlot) -> (&SchemaId, &CausalPayload) {
    match slot {
        PayloadSlot::Diff => (&envelope.diff.schema, &envelope.diff.payload),
        PayloadSlot::Inverse => (&envelope.inverse.schema, &envelope.inverse.payload),
    }
}

fn replace(envelope: &mut MutationEnvelope, slot: PayloadSlot, schema: String, bytes: &[u8]) -> Result<(), PayloadReferenceRefusal> {
    let payload = CausalPayload::try_from_slice(bytes).map_err(|_| PayloadReferenceRefusal::Length)?;
    match slot {
        PayloadSlot::Diff => (envelope.diff.schema, envelope.diff.payload) = (SchemaId(schema), payload),
        PayloadSlot::Inverse => (envelope.inverse.schema, envelope.inverse.payload) = (SchemaId(schema), payload),
    }
    Ok(())
}

/// 🔎️ The reference one payload carries; `None` for an inline payload.
pub fn payload_reference(envelope: &MutationEnvelope, slot: PayloadSlot) -> Result<Option<PayloadReference>, PayloadReferenceRefusal> {
    let (schema, payload) = parts(envelope, slot);
    if !schema.0.starts_with(REFERENCED_PAYLOAD_SCHEMA_PREFIX) {
        return Ok(None);
    }
    let bytes: [u8; REFERENCED_PAYLOAD_BYTES] = payload.to_vec_owner().try_into().map_err(|_| PayloadReferenceRefusal::Malformed)?;
    let reference = PayloadReference { hash: bytes[..32].try_into().unwrap(), length: u64::from_le_bytes(bytes[32..].try_into().unwrap()) };
    if reference.length == 0 || reference.length > REFERENCED_PAYLOAD_MAXIMUM_BYTES as u64 {
        return Err(PayloadReferenceRefusal::Length);
    }
    Ok(Some(reference))
}

/// 🧷️ Puts the fetched bytes back once their length and hash agree; an inline payload stays as it is.
pub fn restore_payload(envelope: &mut MutationEnvelope, slot: PayloadSlot, bytes: &[u8]) -> Result<(), PayloadReferenceRefusal> {
    let Some(reference) = payload_reference(envelope, slot)? else { return Ok(()) };
    if bytes.len() as u64 != reference.length {
        return Err(PayloadReferenceRefusal::Length);
    }
    if PayloadReference::of(bytes).hash != reference.hash {
        return Err(PayloadReferenceRefusal::Hash);
    }
    let schema = parts(envelope, slot).0.0[REFERENCED_PAYLOAD_SCHEMA_PREFIX.len()..].to_string();
    replace(envelope, slot, schema, bytes)
}

/// ✂️ The sender's rule: a batch over [`DOCUMENT_BACKBONE_CUT_BYTES`] carries every payload of at least
/// [`REFERENCED_PAYLOAD_MINIMUM_BYTES`] by reference. Answers the blobs to store before the batch is submitted.
pub fn reference_payloads(envelopes: &mut [MutationEnvelope]) -> Vec<(PayloadReference, Vec<u8>)> {
    let mut encoded = Vec::new();
    for envelope in envelopes.iter() {
        encode_envelope(envelope, &mut encoded);
        if encoded.len() > DOCUMENT_BACKBONE_CUT_BYTES {
            break;
        }
    }
    let mut blobs = Vec::new();
    if encoded.len() <= DOCUMENT_BACKBONE_CUT_BYTES {
        return blobs;
    }
    for envelope in envelopes {
        for slot in PAYLOAD_SLOTS {
            let (schema, payload) = parts(envelope, slot);
            if payload.len() < REFERENCED_PAYLOAD_MINIMUM_BYTES || schema.0.starts_with(REFERENCED_PAYLOAD_SCHEMA_PREFIX) || INLINE_SCHEMAS.contains(&schema.0.as_str()) {
                continue;
            }
            let schema = format!("{REFERENCED_PAYLOAD_SCHEMA_PREFIX}{}", schema.0);
            let bytes = payload.to_vec_owner();
            let reference = PayloadReference::of(&bytes);
            let mut wire = reference.hash.to_vec();
            wire.extend_from_slice(&reference.length.to_le_bytes());
            if replace(envelope, slot, schema, &wire).is_ok() {
                blobs.push((reference, bytes));
            }
        }
    }
    blobs
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
