//! 🗄️ Opens closed artifacts from the native folder event log without writing to it.

use super::{Dialect, HeadReader, HeadSource, Page, PersistedHead, Pin, Refusal, Target};
use crate::FolderEventLogStorage;
use semio_os_store_space_member::lifted_store::BlobStore;

/// 🧊️ Turns a persisted `(pack, spr)` pair into the snapshot pack of the pinned revision; only the target's dialect codec
/// can replay its history.
pub trait HeadMaterializer {
    fn dialect(&mut self, target: &Target, pack: &[u8]) -> Result<Dialect, Refusal>;
    fn materialize(&mut self, target: &Target, pack: &[u8], spr: &[u8], cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Refusal>;
}

/// 📖️ The materialized bytes of one revision; later writes to the log do not reach them.
pub struct FolderHeadReader {
    bytes: Vec<u8>,
}

impl HeadReader for FolderHeadReader {
    fn length(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read(&mut self, offset: u64, page: &mut [u8]) -> Result<Page, Refusal> {
        let rest = usize::try_from(offset).ok().and_then(|offset| self.bytes.get(offset..)).ok_or(Refusal::TargetUnavailable)?;
        let count = rest.len().min(page.len());
        page[..count].copy_from_slice(&rest[..count]);
        Ok(Page::Ready(count))
    }
}

/// 📸️ The persisted bytes a head was seen with, so the open reads that revision and no later one.
pub enum FolderOpening {
    Pair { pack: Vec<u8>, spr: Vec<u8> },
    Blob(Vec<u8>),
}

/// 🗂️ Head and checkpoint pins replay the stored pair; snapshot pins read the content-addressed blob. The log records no
/// document deletion, so only a missing pinned blob is reported as deleted.
pub struct FolderHeadSource<M> {
    storage: FolderEventLogStorage,
    materializer: M,
}

impl<M: HeadMaterializer> FolderHeadSource<M> {
    pub fn new(storage: FolderEventLogStorage, materializer: M) -> Self {
        Self { storage, materializer }
    }
}

impl<M: HeadMaterializer> HeadSource for FolderHeadSource<M> {
    type Opening = FolderOpening;
    type Reader = FolderHeadReader;

    fn head(&mut self, target: &Target) -> Result<PersistedHead<FolderOpening>, Refusal> {
        if let Pin::Snapshot(hash) = &target.pin {
            let blob = semio_framework_async::block_on(self.storage.get(hash)).map_err(|_| Refusal::TargetUnavailable)?;
            return Ok(PersistedHead { dialect: target.dialect.clone(), revision: hash.clone(), opening: FolderOpening::Blob(blob.ok_or(Refusal::TargetDeleted)?) });
        }
        let pair = semio_framework_async::block_on(self.storage.read(&target.artifact_id)).map_err(|_| Refusal::TargetUnavailable)?;
        let (pack, spr) = pair.ok_or(Refusal::TargetUnavailable)?;
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(&(pack.len() as u64).to_le_bytes());
        hash.update(&pack);
        hash.update(&spr);
        let revision = semio_framework_hash::hex_lower(&hash.finalize());
        Ok(PersistedHead { dialect: self.materializer.dialect(target, &pack)?, revision, opening: FolderOpening::Pair { pack, spr } })
    }

    fn open(&mut self, target: &Target, opening: FolderOpening, cancelled: &dyn Fn() -> bool) -> Result<FolderHeadReader, Refusal> {
        if cancelled() {
            return Err(Refusal::Cancelled);
        }
        let bytes = match opening {
            FolderOpening::Blob(bytes) => bytes,
            FolderOpening::Pair { pack, spr } => self.materializer.materialize(target, &pack, &spr, cancelled)?,
        };
        Ok(FolderHeadReader { bytes })
    }
}
