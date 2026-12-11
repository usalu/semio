//! 🔐️ A bounded Package read owner, admitted only by a document/link authority.
use super::{BlobVerification, HubBlobRead, HubBlobStore};
use protocol::codec::ids::ContentHash;
use server::storage::StorageError;

/// 🧭️ All identities checked by the document authority for one retained operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PackageReadBinding {
    pub actor: String,
    pub document: String,
    pub link: String,
    pub revision: String,
    pub operation: String,
    pub generation: u64,
    pub hash: ContentHash,
}

/// 🛡️ The guard holds the admission and document/link revision fence until dropped.
/// Implementations check actor permission and the exact live document, link, address,
/// revision, operation and generation under that fence on every call.
pub(super) trait PackageReadAuthority {
    type Guard<'a> where Self: 'a;
    async fn admit<'a>(&'a self, binding: &PackageReadBinding) -> Result<Self::Guard<'a>, StorageError>;
}

/// 🧷️ Owns one opened source across verification and all subsequent reads.
/// A lease is an in-process capability, never a caller-selected hash or serializable token.
pub(super) struct PackageReadLease<'a, A: PackageReadAuthority> {
    authority: &'a A,
    binding: PackageReadBinding,
    source: Option<HubBlobRead>,
}

impl<'a, A: PackageReadAuthority> PackageReadLease<'a, A> {
    /// 📂️ Opens only while the authority holds the matching admission fence.
    pub(super) async fn open(store: &HubBlobStore, authority: &'a A, binding: PackageReadBinding) -> Result<Self, StorageError> {
        let _guard = authority.admit(&binding).await?;
        let source = store.open_bounded(&binding.hash).await?.ok_or_else(|| StorageError::Conflict("package original is absent".into()))?;
        Ok(Self { authority, binding, source: Some(source) })
    }

    async fn checked<'b>(&'b mut self, binding: &PackageReadBinding) -> Result<(A::Guard<'b>, &'b mut HubBlobRead), StorageError> {
        if self.binding != *binding { return Err(StorageError::Conflict("package lease binding changed".into())); }
        let guard = match self.authority.admit(binding).await {
            Ok(guard) => guard,
            Err(error) => { self.source.take(); return Err(error); }
        };
        let source = self.source.as_mut().ok_or_else(|| StorageError::Conflict("package lease is closed".into()))?;
        Ok((guard, source))
    }

    /// 🔍️ Pays for one bounded verification turn while admission remains held.
    pub(super) async fn verify(&mut self, binding: &PackageReadBinding, scratch: &mut [u8]) -> Result<BlobVerification, StorageError> {
        let (_guard, source) = self.checked(binding).await?;
        source.verify_next(scratch).await
    }

    /// 📖️ Reads one bounded page only from the verified original source.
    /// The caller discards output on error or cancellation.
    pub(super) async fn read(&mut self, binding: &PackageReadBinding, offset: u64, output: &mut [u8]) -> Result<usize, StorageError> {
        let (_guard, source) = self.checked(binding).await?;
        source.read_range(offset, output).await
    }

    /// 🛑️ Retires the capability and releases its source; dropping it also closes the source.
    pub(super) fn close(mut self) { self.source.take(); }
}
