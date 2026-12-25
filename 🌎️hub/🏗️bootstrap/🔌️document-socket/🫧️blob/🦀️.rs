//! 🫧️ The blob frames of one document socket and the admission of envelopes that name images: a socket reads and writes
//! the blobs of its document's space only, and a batch that names an image the space does not hold whole is refused
//! before any of it reaches the engine.

use directory::os_directory::{ArtifactHash, DocumentScope};
use protocol::{BlobAddress, BlobEncoding, BlobReply, BlobRequest, MutationEnvelope, BLOB_GET_MAXIMUM};
use semio_framework_pixels_tiles::{blob_links, image_link, unwrap_blob, wrap_blob, TileBlobKind, TileEncoding, TileLink, TiledImageRef};
use semio_hub_artifact_authority::chunk_cas::{ArtifactBlobFault, ArtifactBlobGrant, ArtifactBlobService, ArtifactChunkCasStores, ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES, ARTIFACT_CAS_BLOB_QUERY_MAX};
use semio_hub_artifact_authority::{AuthorityLimits, AuthorityOperationControl, AuthorityProgress, OperationContext};
use semio_hub_runtime::support::now_ms;
use semio_hub_state::HubState;
use crate::referenced_payload::{admit_referenced_payloads, ReferencedPayloadFault, REFERENCED_PAYLOAD_INVALID_MESSAGE, REFERENCED_PAYLOAD_MISSING_MESSAGE};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

/// ⏱️ Longest one blob operation may go without progress.
const BLOB_STALL_BOUND_MS: u64 = 10_000;
/// 🧠️ Roots and nodes one socket remembers as whole.
const VALIDATED_LINKS_MAXIMUM: usize = 4_096;

struct SocketControl;

impl AuthorityOperationControl for SocketControl {
    fn now_ms(&self) -> u64 {
        now_ms().max(0) as u64
    }
    fn is_cancelled(&self) -> bool {
        false
    }
    fn report(&self, _progress: AuthorityProgress) {}
}

/// 🚫️ Why a batch that names images is not admitted.
#[derive(Debug)]
pub(crate) enum ReferenceRefusal {
    /// 📭️ A blob is not held yet: the sender uploads and sends the batch again.
    Missing(String),
    /// 🧨️ A named blob is not what an image tree holds there: sending it again cannot help.
    Invalid(String),
    /// 🗄️ The store did not answer.
    Store(String),
}

/// 🎫️ One socket's access to the blobs of its document's space.
pub(crate) struct SocketBlobs {
    space_id: String,
    may_read: bool,
    may_write: bool,
    validated: Mutex<HashSet<(BlobAddress, u64)>>,
}

fn kind_key(kind: TileBlobKind) -> u64 {
    match kind {
        TileBlobKind::Root { width, height } => u64::from(width) << 32 | u64::from(height),
        TileBlobKind::Node { width, height, block } => (u64::from(width) << 40 | u64::from(height) << 20 | u64::from(block)) ^ 1 << 63,
        TileBlobKind::Tile { bytes } => u64::from(bytes) | 1 << 62,
    }
}

impl SocketBlobs {
    pub(crate) fn new(scope: &DocumentScope, may_read: bool, may_write: bool) -> Self {
        Self { space_id: scope.space_id.clone(), may_read, may_write, validated: Mutex::new(HashSet::new()) }
    }

    fn grant(&self) -> ArtifactBlobGrant<'_> {
        ArtifactBlobGrant { space_id: &self.space_id, may_read: self.may_read, may_write: self.may_write }
    }

    fn service(state: &HubState) -> ArtifactBlobService<Arc<ArtifactChunkCasStores>> {
        ArtifactBlobService::new(state.artifact_cas.clone(), ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES)
    }

    /// 📨️ The replies to one blob request, one blob per reply.
    pub(crate) async fn answer(&self, state: &HubState, request: BlobRequest) -> Vec<BlobReply> {
        let control = SocketControl;
        let Ok(context) = OperationContext::stall_bounded(BLOB_STALL_BOUND_MS, AuthorityLimits::maximum(), &control) else { return Vec::new() };
        let service = Self::service(state);
        match request {
            BlobRequest::Query { request, hashes } => {
                let addresses: Vec<ArtifactHash> = hashes.iter().map(|hash| ArtifactHash(*hash)).collect();
                let missing = service.missing(self.grant(), &addresses, &context).await.map(|missing| missing.into_iter().map(|address| address.0).collect()).unwrap_or(hashes);
                vec![BlobReply::Missing { request, hashes: missing }]
            }
            BlobRequest::Put { hash, encoding, bytes } => {
                let encoding = match encoding {
                    BlobEncoding::Raw => TileEncoding::Raw,
                    BlobEncoding::Deflate => TileEncoding::Deflate,
                };
                let Ok(raw) = unwrap_blob(encoding, &bytes, &hash) else { return vec![BlobReply::Refused { hash, code: ArtifactBlobFault::AddressMismatch.code().into() }] };
                match service.put(self.grant(), ArtifactHash(hash), &raw, &context).await {
                    Ok(_) => vec![BlobReply::Ack { hash }],
                    Err(fault) => vec![BlobReply::Refused { hash, code: fault.code().into() }],
                }
            }
            BlobRequest::Get { hashes } => {
                let mut replies = Vec::with_capacity(hashes.len().min(BLOB_GET_MAXIMUM));
                for hash in hashes.into_iter().take(BLOB_GET_MAXIMUM) {
                    replies.push(match service.get(self.grant(), ArtifactHash(hash), &context).await {
                        Ok(Some(raw)) => {
                            let (encoding, bytes) = wrap_blob(&raw);
                            let encoding = match encoding {
                                TileEncoding::Raw => BlobEncoding::Raw,
                                TileEncoding::Deflate => BlobEncoding::Deflate,
                            };
                            BlobReply::Data { hash, encoding, bytes }
                        }
                        Ok(None) => BlobReply::Absent { hash },
                        Err(fault) => BlobReply::Refused { hash, code: fault.code().into() },
                    });
                }
                replies
            }
        }
    }

    /// 🔎️ Whether the space holds every image `envelopes` name: each root and node is read and checked, each tile is
    /// present. A batch that names none reads nothing.
    pub(crate) async fn admit_references(&self, state: &HubState, envelopes: &[MutationEnvelope]) -> Result<(), ReferenceRefusal> {
        admit_referenced_payloads(state, &self.space_id, envelopes).await.map_err(|fault| match fault {
            ReferencedPayloadFault::Missing => ReferenceRefusal::Missing(REFERENCED_PAYLOAD_MISSING_MESSAGE.into()),
            ReferencedPayloadFault::Invalid => ReferenceRefusal::Invalid(REFERENCED_PAYLOAD_INVALID_MESSAGE.into()),
            ReferencedPayloadFault::Store(error) => ReferenceRefusal::Store(error),
        })?;
        let mut pending = Vec::new();
        for envelope in envelopes {
            let references = envelope.image_references().ok_or_else(|| ReferenceRefusal::Invalid("image references are not canonical".into()))?;
            pending.extend(references.into_iter().map(|reference| image_link(&TiledImageRef { width: reference.width, height: reference.height, root: reference.root })));
        }
        if pending.is_empty() {
            return Ok(());
        }
        let control = SocketControl;
        let context = OperationContext::stall_bounded(BLOB_STALL_BOUND_MS, AuthorityLimits::maximum(), &control).map_err(|error| ReferenceRefusal::Store(error.to_string()))?;
        let service = Self::service(state);
        let reader = ArtifactBlobGrant { space_id: &self.space_id, may_read: true, may_write: false };
        let mut seen = self.validated.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let mut walked: Vec<(BlobAddress, u64)> = Vec::new();
        let mut tiles = Vec::new();
        while let Some(link) = pending.pop() {
            let TileLink { hash, kind } = link;
            if !seen.insert((hash, kind_key(kind))) {
                continue;
            }
            if let TileBlobKind::Tile { .. } = kind {
                tiles.push(ArtifactHash(hash));
                continue;
            }
            let bytes = service.get(reader, ArtifactHash(hash), &context).await.map_err(|fault| ReferenceRefusal::Store(fault.code().into()))?;
            let bytes = bytes.ok_or_else(|| ReferenceRefusal::Missing("an image node is not uploaded".into()))?;
            pending.extend(blob_links(&link, &bytes).map_err(|error| ReferenceRefusal::Invalid(format!("an image tree is malformed: {error:?}")))?);
            walked.push((hash, kind_key(kind)));
        }
        for chunk in tiles.chunks(ARTIFACT_CAS_BLOB_QUERY_MAX) {
            if !service.missing(reader, chunk, &context).await.map_err(|fault| ReferenceRefusal::Store(fault.code().into()))?.is_empty() {
                return Err(ReferenceRefusal::Missing("image tiles are not uploaded".into()));
            }
        }
        let mut validated = self.validated.lock().unwrap_or_else(PoisonError::into_inner);
        if validated.len() + walked.len() > VALIDATED_LINKS_MAXIMUM {
            validated.clear();
        }
        validated.extend(walked.into_iter().take(VALIDATED_LINKS_MAXIMUM));
        Ok(())
    }
}
