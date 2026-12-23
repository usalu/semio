//! 🫥️ Referenced operation payloads ([`protocol::payload_reference`]): the hub admits a batch only while its blob store
//! holds every named payload, logs and forwards the references unchanged, and puts the bytes back for one Check In
//! replay batch at a time.

use db::storage::PayloadStorage as _;
use semio_hub_directory::SpaceDirectory as _;
use directory::os_spr::atomic_hub::AtomicWalEdit;
use protocol::payload_reference::{payload_reference, restore_payload, PayloadReference, PayloadSlot, PAYLOAD_SLOTS};
use protocol::MutationEnvelope;
use crate::check_in::ordinary;
use semio_hub_artifact_authority::{AuthorityError, OperationContext};
use semio_hub_artifact_checkin::CheckInReplaySource;
use semio_hub_state::HubState;
use std::collections::{HashSet, VecDeque};

/// 📭️ What a sender of a batch whose payload the hub does not hold is told.
pub(crate) const REFERENCED_PAYLOAD_MISSING_MESSAGE: &str = "The content of this edit is not uploaded yet. / Der Inhalt dieser Änderung ist noch nicht hochgeladen.";
/// 🧨️ What a sender of a reference no stored payload can satisfy is told.
pub(crate) const REFERENCED_PAYLOAD_INVALID_MESSAGE: &str = "The content of this edit does not match its reference. / Der Inhalt dieser Änderung passt nicht zu seiner Referenz.";
/// 📏️ Restored payload bytes one Check In replay batch holds; a single larger committed edit is replayed alone.
pub(crate) const CHECK_IN_REPLAY_BATCH_BYTES: u64 = 16 * 1024 * 1024;

/// ⛔️ Why a referenced payload is not available as named.
#[derive(Debug)]
pub(crate) enum ReferencedPayloadFault {
    Missing,
    Invalid,
    Store(String),
}

/// 📥️ The stored bytes of one reference, verified against its length and address.
async fn read(state: &HubState, reference: &PayloadReference) -> Result<Vec<u8>, ReferencedPayloadFault> {
    let mut pages = match state.db.storage().await.payload().await.get(&db::ContentHash(reference.hash)).await {
        Ok(pages) => pages,
        Err(db::DbError::NotFound(_)) => return Err(ReferencedPayloadFault::Missing),
        Err(error) => return Err(ReferencedPayloadFault::Store(error.to_string())),
    };
    let bytes = (pages.len() as u64 == reference.length).then(|| {
        let mut bytes = Vec::with_capacity(pages.len());
        for page in (0..pages.page_count()).filter_map(|index| pages.page(index)) {
            bytes.extend_from_slice(page);
        }
        bytes
    });
    while !pages.terminal_is_empty() {
        pages.close_step().map_err(|error| ReferencedPayloadFault::Store(error.to_string()))?;
        semio_framework_async::yield_once().await;
    }
    bytes.filter(|bytes| semio_framework_hash::hash(bytes).as_bytes() == &reference.hash).ok_or(ReferencedPayloadFault::Invalid)
}

fn reference(envelope: &MutationEnvelope, slot: PayloadSlot) -> Result<Option<PayloadReference>, ReferencedPayloadFault> {
    payload_reference(envelope, slot).map_err(|_| ReferencedPayloadFault::Invalid)
}

/// 🔎️ Whether `space_id` holds every payload `envelopes` name, verified one at a time; inline batches read nothing.
pub(crate) async fn admit_referenced_payloads(state: &HubState, space_id: &str, envelopes: &[MutationEnvelope]) -> Result<(), ReferencedPayloadFault> {
    let mut seen = HashSet::new();
    for envelope in envelopes {
        for slot in PAYLOAD_SLOTS {
            if let Some(named) = reference(envelope, slot)? {
                if seen.insert((named.hash, named.length)) {
                    if !state.directory.space_holds_payload(space_id, &named.address()).await.map_err(|error| ReferencedPayloadFault::Store(error.to_string()))? {
                        return Err(ReferencedPayloadFault::Missing);
                    }
                    read(state, &named).await?;
                }
            }
        }
    }
    Ok(())
}

/// ⚖️ The payload bytes `envelope` stands for once its references are restored.
pub(crate) fn restored_payload_bytes(envelope: &MutationEnvelope) -> u64 {
    PAYLOAD_SLOTS
        .into_iter()
        .map(|slot| match payload_reference(envelope, slot) {
            Ok(Some(named)) => named.length,
            _ => match slot {
                PayloadSlot::Diff => envelope.diff.payload.len() as u64,
                PayloadSlot::Inverse => envelope.inverse.payload.len() as u64,
            },
        })
        .sum()
}

/// 📚️ The committed edits of one Check In, restored and encoded one replay batch at a time: an original edit alone in
/// its grouped form, consecutive ordinary commits together up to [`CHECK_IN_REPLAY_BATCH_BYTES`].
pub(crate) struct CommittedReplay {
    state: HubState,
    commits: VecDeque<(Option<AtomicWalEdit>, Vec<MutationEnvelope>)>,
}

impl CommittedReplay {
    pub(crate) fn new(state: HubState, commits: VecDeque<(Option<AtomicWalEdit>, Vec<MutationEnvelope>)>) -> Self {
        Self { state, commits }
    }

    async fn restore(&self, rows: &mut [MutationEnvelope], context: &OperationContext<'_>) -> Result<(), AuthorityError> {
        for row in rows {
            for slot in PAYLOAD_SLOTS {
                context.checkpoint()?;
                let restored = match reference(row, slot) {
                    Ok(None) => continue,
                    Ok(Some(named)) => match read(&self.state, &named).await {
                        Ok(bytes) => restore_payload(row, slot, &bytes).map_err(|_| ReferencedPayloadFault::Invalid),
                        Err(fault) => Err(fault),
                    },
                    Err(fault) => Err(fault),
                };
                restored.map_err(|fault| match fault {
                    ReferencedPayloadFault::Missing => AuthorityError::BlobIntegrity("referenced payload is missing"),
                    ReferencedPayloadFault::Invalid => AuthorityError::BlobIntegrity("referenced payload does not match its reference"),
                    ReferencedPayloadFault::Store(error) => AuthorityError::Store(error),
                })?;
            }
        }
        Ok(())
    }
}

impl CheckInReplaySource for CommittedReplay {
    async fn next_batch(&mut self, context: &OperationContext<'_>) -> Result<Option<Vec<u8>>, AuthorityError> {
        let Some((original, mut rows)) = self.commits.pop_front() else { return Ok(None) };
        let mut bytes: u64 = rows.iter().map(restored_payload_bytes).sum();
        if bytes > context.limits().max_operation_bytes {
            return Err(AuthorityError::ResourceLimit("operation byte"));
        }
        if let Some(original) = original {
            self.restore(&mut rows, context).await?;
            return directory::os_spr::atomic_hub::encode_checkpoint_replay([(Some(&original), rows.as_slice())])
                .map(Some)
                .map_err(|error| AuthorityError::Codec { stage: semio_hub_artifact_authority::ArtifactValidationStage::Input, message: error.into() });
        }
        while let Some((None, next)) = self.commits.front() {
            let added: u64 = next.iter().map(restored_payload_bytes).sum();
            if bytes.saturating_add(added) > CHECK_IN_REPLAY_BATCH_BYTES {
                break;
            }
            bytes += added;
            rows.extend(self.commits.pop_front().into_iter().flat_map(|(_, next)| next));
        }
        self.restore(&mut rows, context).await?;
        let count = rows.len();
        ordinary::encode_flattened(
            [rows],
            count,
            |output, count| directory::os_spr::write_varint_u64(output, count as u64),
            directory::os_spr::encode_envelope,
            || context.checkpoint(),
            semio_framework_async::yield_once,
        )
        .await
        .map(Some)
    }
}
