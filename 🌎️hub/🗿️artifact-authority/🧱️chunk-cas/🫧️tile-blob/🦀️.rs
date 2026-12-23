//! 🫧️ Content-addressed tile blobs of one space: limits, the quota-bound storage port, the typed faults and
//! the bounded, cancellable service a transport calls with the caller's grant.

use super::*;

/// 🧱️ Largest blob: one raw 128×128 RGBA8 tile.
pub const ARTIFACT_CAS_BLOB_MAX_BYTES: usize = 64 * 1024;
/// 🧯️ Most addresses one presence query may name.
pub const ARTIFACT_CAS_BLOB_QUERY_MAX: usize = 1024;
/// 🪣️ Blob bytes one space may hold unless its host chooses otherwise.
pub const ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// ✅️ What one quota-bound blob insertion did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactCasBlobPutOutcome {
    Inserted,
    AlreadyPresent,
    OverQuota,
}

/// 🗄️ Blob half of the artifact CAS port. The key kind is always [`ArtifactCasObjectKind::Blob`], its digest the
/// BLAKE3 of the bytes; `get` of [`ArtifactChunkCasStorage`] reads one, and nothing deletes one.
pub trait ArtifactBlobCasStorage: ArtifactChunkCasStorage {
    /// ➕️ Inserts and charges a new blob atomically; a stored blob is confirmed and never charged again.
    async fn put_blob_within_quota(&self, key: &ArtifactCasObjectKey, bytes: &[u8], quota_bytes: u64, context: &OperationContext<'_>) -> Result<ArtifactCasBlobPutOutcome, AuthorityError>;

    /// 🔎️ Whether this space holds the blob, without reading its bytes.
    async fn blob_present(&self, key: &ArtifactCasObjectKey, context: &OperationContext<'_>) -> Result<bool, AuthorityError>;

    /// 🪣️ Blob bytes charged to one space.
    async fn blob_usage_bytes(&self, space_id: &str, context: &OperationContext<'_>) -> Result<u64, AuthorityError>;
}

impl<T: ArtifactBlobCasStorage> ArtifactBlobCasStorage for Arc<T> {
    async fn put_blob_within_quota(&self, key: &ArtifactCasObjectKey, bytes: &[u8], quota_bytes: u64, context: &OperationContext<'_>) -> Result<ArtifactCasBlobPutOutcome, AuthorityError> {
        self.as_ref().put_blob_within_quota(key, bytes, quota_bytes, context).await
    }

    async fn blob_present(&self, key: &ArtifactCasObjectKey, context: &OperationContext<'_>) -> Result<bool, AuthorityError> {
        self.as_ref().blob_present(key, context).await
    }

    async fn blob_usage_bytes(&self, space_id: &str, context: &OperationContext<'_>) -> Result<u64, AuthorityError> {
        self.as_ref().blob_usage_bytes(space_id, context).await
    }
}

pub(super) fn require_blob_key(key: &ArtifactCasObjectKey) -> Result<(), AuthorityError> {
    if key.kind != ArtifactCasObjectKind::Blob {
        return Err(AuthorityError::BlobIntegrity("artifact CAS blob kind"));
    }
    Ok(())
}

pub(super) fn refuse_unmetered_blob(key: &ArtifactCasObjectKey) -> Result<(), AuthorityError> {
    if key.kind == ArtifactCasObjectKind::Blob {
        return Err(AuthorityError::Store("artifact CAS blobs are stored under a quota".into()));
    }
    Ok(())
}

/// 🗣️ One blob fault notice, English and German.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactBlobNotice {
    pub en: &'static str,
    pub de: &'static str,
}

/// 🚨️ Why a blob request was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactBlobFault {
    Forbidden,
    Size,
    AddressMismatch,
    BatchTooLarge,
    QuotaExceeded { quota_bytes: u64 },
    Authority(AuthorityError),
}

impl ArtifactBlobFault {
    /// 🏷️ The stable code a transport sends.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Forbidden => "sync.blob-forbidden",
            Self::Size => "sync.blob-size",
            Self::AddressMismatch => "sync.blob-mismatch",
            Self::BatchTooLarge => "sync.blob-batch",
            Self::QuotaExceeded { .. } => "sync.storage-full",
            Self::Authority(_) => "sync.blob-store",
        }
    }

    /// 🗣️ The sentence a person reads.
    pub const fn notice(&self) -> ArtifactBlobNotice {
        match self {
            Self::Forbidden => ArtifactBlobNotice { en: "You are not allowed to add data to this space.", de: "Sie dürfen diesem Bereich keine Daten hinzufügen." },
            Self::Size => ArtifactBlobNotice { en: "This data block is empty or larger than 64 KiB.", de: "Dieser Datenblock ist leer oder grösser als 64 KiB." },
            Self::AddressMismatch => ArtifactBlobNotice { en: "The data does not match its address and was not stored.", de: "Die Daten passen nicht zu ihrer Adresse und wurden nicht gespeichert." },
            Self::BatchTooLarge => ArtifactBlobNotice { en: "Too many data blocks were requested at once.", de: "Es wurden zu viele Datenblöcke auf einmal angefragt." },
            Self::QuotaExceeded { .. } => ArtifactBlobNotice { en: "Not enough storage for this change. Free space and try again.", de: "Nicht genug Speicherplatz für diese Änderung. Speicherplatz freigeben und erneut versuchen." },
            Self::Authority(_) => ArtifactBlobNotice { en: "The storage could not complete the request. Try again.", de: "Der Speicher konnte die Anfrage nicht abschliessen. Bitte erneut versuchen." },
        }
    }
}

impl std::fmt::Display for ArtifactBlobFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ArtifactBlobFault {}

impl From<AuthorityError> for ArtifactBlobFault {
    fn from(error: AuthorityError) -> Self {
        Self::Authority(error)
    }
}

/// 🎫️ What the host has authorized one caller to do in one space. Every request is answered inside this space only,
/// so a blob of another space is indistinguishable from one that does not exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactBlobGrant<'a> {
    pub space_id: &'a str,
    pub may_read: bool,
    pub may_write: bool,
}

impl ArtifactBlobGrant<'_> {
    fn key(&self, address: ArtifactHash) -> ArtifactCasObjectKey {
        ArtifactCasObjectKey { space_id: self.space_id.to_string(), kind: ArtifactCasObjectKind::Blob, digest: address }
    }
}

/// 🫙️ The blob service over one CAS backend and one per-space quota.
pub struct ArtifactBlobService<S> {
    pub storage: S,
    pub quota_bytes: u64,
}

impl<S: ArtifactBlobCasStorage> ArtifactBlobService<S> {
    /// 🧩️ Binds a backend to the quota every space of this service gets.
    pub const fn new(storage: S, quota_bytes: u64) -> Self {
        Self { storage, quota_bytes }
    }

    /// 📥️ Verifies size and BLAKE3 address, then stores and charges the blob once. `true` means newly stored.
    pub async fn put(&self, grant: ArtifactBlobGrant<'_>, address: ArtifactHash, bytes: &[u8], context: &OperationContext<'_>) -> Result<bool, ArtifactBlobFault> {
        context.checkpoint()?;
        if !grant.may_write {
            return Err(ArtifactBlobFault::Forbidden);
        }
        if bytes.is_empty() || bytes.len() > ARTIFACT_CAS_BLOB_MAX_BYTES {
            return Err(ArtifactBlobFault::Size);
        }
        if semio_framework_hash::hash(bytes).as_bytes() != &address.0 {
            return Err(ArtifactBlobFault::AddressMismatch);
        }
        match self.storage.put_blob_within_quota(&grant.key(address), bytes, self.quota_bytes, context).await? {
            ArtifactCasBlobPutOutcome::Inserted => Ok(true),
            ArtifactCasBlobPutOutcome::AlreadyPresent => Ok(false),
            ArtifactCasBlobPutOutcome::OverQuota => Err(ArtifactBlobFault::QuotaExceeded { quota_bytes: self.quota_bytes }),
        }
    }

    /// 📖️ The verified bytes, or `None` for a blob this grant cannot see.
    pub async fn get(&self, grant: ArtifactBlobGrant<'_>, address: ArtifactHash, context: &OperationContext<'_>) -> Result<Option<Vec<u8>>, ArtifactBlobFault> {
        context.checkpoint()?;
        let key = grant.key(address);
        if !grant.may_read || !self.storage.blob_present(&key, context).await? {
            return Ok(None);
        }
        Ok(Some(self.storage.get(&key, context).await?))
    }

    /// ❓️ The addresses, in request order, that an upload still has to send; progress after each one.
    pub async fn missing(&self, grant: ArtifactBlobGrant<'_>, addresses: &[ArtifactHash], context: &OperationContext<'_>) -> Result<Vec<ArtifactHash>, ArtifactBlobFault> {
        context.checkpoint()?;
        if addresses.len() > ARTIFACT_CAS_BLOB_QUERY_MAX {
            return Err(ArtifactBlobFault::BatchTooLarge);
        }
        if !grant.may_read {
            return Ok(addresses.to_vec());
        }
        let mut missing = Vec::new();
        for (index, address) in addresses.iter().enumerate() {
            if !self.storage.blob_present(&grant.key(*address), context).await? {
                missing.push(*address);
            }
            context.report(AuthorityProgress { stage: AuthorityProgressStage::CasBlobExamined, completed_units: index as u64 + 1, total_units: addresses.len() as u64 })?;
            semio_framework_async::yield_once().await;
        }
        Ok(missing)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
