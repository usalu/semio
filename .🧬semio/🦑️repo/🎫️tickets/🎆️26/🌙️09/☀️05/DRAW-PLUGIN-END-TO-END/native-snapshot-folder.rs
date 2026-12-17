//! 🗂️ Lends the scoped native page worker the exact verified original folder prefix.
use super::native_snapshot_scope::{NativeSnapshotScope, PageRead, PageReceipt, Refusal, Root};
use semio_os_store_sync_native::{BlobClosureProgress, FolderEventLogStorage, lifted_sync::NativeFolderBlobReader};
use std::io::{self, ErrorKind};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

#[derive(Default)]
pub struct NativeSnapshotFolder {
    scope: NativeSnapshotScope,
    cancel: Option<Arc<AtomicBool>>,
    reader: Option<NativeFolderBlobReader>,
}

impl NativeSnapshotFolder {
    pub fn pending(&self, request: PageRead) -> bool { self.scope.pending(request) }

    pub fn active(&self) -> bool { self.scope.operation().is_some() }

    pub fn remember(&mut self, roots: &[Root]) -> Result<(), Refusal> {
        self.scope.remember(roots)
    }

    pub fn accept(&mut self, raw: &str) -> Result<(), Refusal> {
        let original = self.scope.operation();
        let reply = self.scope.accept(raw);
        let operation = self.scope.operation();
        if operation != original {
            self.retire();
            self.cancel = operation.map(|_| Arc::new(AtomicBool::new(false)));
        }
        reply
    }

    fn retire(&mut self) {
        if let Some(cancel) = self.cancel.take() { cancel.store(true, Ordering::Release); }
        self.reader = None;
    }

    pub fn begin(&mut self, digest: [u8; 32]) -> Result<FolderRead, Refusal> {
        let cancel = self.cancel.as_ref().ok_or(Refusal::Unready)?.clone();
        let request = self.scope.begin(digest)?;
        Ok(FolderRead { request, cancel, reader: self.reader.take() })
    }

    pub fn abandon(&mut self, request: PageRead) { let _ = self.scope.fail(request); }

    pub fn finish(&mut self, reply: FolderReply) -> io::Result<Vec<u8>> {
        let FolderReply { request, reader, result } = reply;
        match result {
            Ok((bytes, receipt)) => {
                self.scope.complete(receipt).map_err(scope_error)?;
                self.reader = reader;
                Ok(bytes)
            }
            Err(error) => {
                self.scope.fail(request).map_err(scope_error)?;
                self.reader = reader;
                Err(error)
            }
        }
    }
}

impl Drop for NativeSnapshotFolder {
    fn drop(&mut self) { self.retire(); }
}

pub struct FolderRead {
    request: PageRead,
    cancel: Arc<AtomicBool>,
    reader: Option<NativeFolderBlobReader>,
}

pub struct FolderReply {
    request: PageRead,
    reader: Option<NativeFolderBlobReader>,
    result: io::Result<(Vec<u8>, PageReceipt)>,
}

fn scope_error(refusal: Refusal) -> io::Error {
    let kind = if refusal == Refusal::Stale { ErrorKind::Interrupted } else { ErrorKind::InvalidData };
    io::Error::new(kind, format!("snapshot raster page refused: {refusal:?}"))
}

impl FolderRead {
    pub fn key(&self) -> PageRead { self.request }

    /// 📥️ Runs on the folder IO worker and returns only the original request's authenticated result.
    pub fn read(mut self, store: &FolderEventLogStorage, current: &impl Fn() -> bool,
        progress: &mut impl FnMut(BlobClosureProgress)) -> FolderReply {
        let cancelled = || self.cancel.load(Ordering::Acquire) || !current();
        let result = (|| {
            if cancelled() { return Err(io::Error::from(ErrorKind::Interrupted)); }
            if self.reader.is_none() {
                self.reader = Some(store.open_blob_reader(&cancelled, progress)?);
            }
            let reader = self.reader.as_mut().unwrap();
            let hash = semio_framework_hash::hex_lower(&self.request.digest());
            let mut bytes = vec![0; self.request.extent()];
            let length = reader.read_page(&hash, &mut bytes, &cancelled)?
                .ok_or_else(|| io::Error::from(ErrorKind::NotFound))?;
            bytes.truncate(length);
            let receipt = self.request.verify(&bytes).map_err(scope_error)?;
            if cancelled() { return Err(io::Error::from(ErrorKind::Interrupted)); }
            Ok((bytes, receipt))
        })();
        FolderReply { request: self.request, reader: self.reader, result }
    }

    /// ↩️ Returns a submission refusal without stranding either the preceding index or the request.
    pub fn refused(self, error: io::Error) -> FolderReply {
        FolderReply { request: self.request, reader: self.reader, result: Err(error) }
    }
}
