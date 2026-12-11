//! 📤️ Page-funded canonical payload capture for Hub uploads.

use axum::body::Body;
use db::storage::{DB_IO_PAGE_BYTES, DbIoPageWriter, DbIoPageWriterRejected, DbIoPages};
use db::{ContentHash, DbError};
use futures::StreamExt;

use super::HUB_BLOB_MAX_BYTES;

/// 📦️ Stages exact bytes in the same DB page owner consumed by canonical payload storage.
pub struct BlobUpload {
    writer: DbIoPageWriter,
    digest: semio_framework_hash::Hasher,
    length: Option<usize>,
    written: usize,
}

impl BlobUpload {
    pub fn new(length: Option<u64>) -> Result<Self, DbError> {
        let length = length.map(|length| {
            usize::try_from(length).ok().filter(|length| *length <= HUB_BLOB_MAX_BYTES)
                .ok_or(DbError::LimitExceeded("hub blob request bytes"))
        }).transpose()?;
        let capacity = length.unwrap_or(HUB_BLOB_MAX_BYTES).div_ceil(DB_IO_PAGE_BYTES);
        let writer = DbIoPageWriter::try_reserve(capacity).map_err(DbIoPageWriterRejected::into_error)?;
        Ok(Self { writer, digest: semio_framework_hash::Hasher::new(), length, written: 0 })
    }

    pub fn written(&self) -> usize { self.written }

    /// 🧱️ Accepts one contiguous bounded fragment into the live capture.
    pub fn append_page(&mut self, offset: u64, bytes: &[u8]) -> Result<(), DbError> {
        if offset != self.written as u64 || bytes.is_empty() || bytes.len() > DB_IO_PAGE_BYTES {
            return Err(DbError::InvalidArgument("hub blob upload page extent is invalid".into()));
        }
        let end = self.written.checked_add(bytes.len()).filter(|length| *length <= HUB_BLOB_MAX_BYTES)
            .ok_or(DbError::LimitExceeded("hub blob request bytes"))?;
        if self.length.is_some_and(|length| end > length) {
            return Err(DbError::InvalidArgument("hub blob upload exceeds its declared length".into()));
        }
        let mut rest = bytes;
        while !rest.is_empty() {
            let count = self.writer.write_fragment(rest)?;
            if count == 0 { return Err(DbError::Internal("hub blob writer did not advance".into())); }
            rest = &rest[count..];
        }
        self.digest.update(bytes);
        self.written = end;
        Ok(())
    }

    /// 🔏️ Seals a complete capture and proves the content address from the supplied bytes.
    pub async fn seal(self, expected: Option<&ContentHash>) -> Result<(ContentHash, DbIoPages), DbError> {
        if self.length.is_some_and(|length| self.written != length) {
            return Err(DbError::InvalidArgument("hub blob upload stopped before its declared length".into()));
        }
        let computed = ContentHash(*self.digest.finalize().as_bytes());
        if expected.is_some_and(|address| address != &computed) {
            return Err(DbError::InvalidArgument("hub blob upload does not match the requested address".into()));
        }
        let pages = self.writer.seal_retained().await.map_err(DbIoPageWriterRejected::into_error)?;
        if pages.len() != self.written {
            return Err(DbError::Internal("hub blob upload changed extent during sealing".into()));
        }
        Ok((computed, pages))
    }
}

/// 🚰️ Streams an admitted HTTP body through the same page capture as a document original.
pub async fn receive_http_blob_upload(address: &ContentHash, length: Option<u64>, body: Body) -> Result<DbIoPages, DbError> {
    let mut capture = BlobUpload::new(length)?;
    let mut stream = body.into_data_stream();
    while let Some(frame) = stream.next().await {
        let frame = frame.map_err(|_| DbError::InvalidArgument("hub blob upload body was interrupted".into()))?;
        for fragment in frame.chunks(DB_IO_PAGE_BYTES) {
            capture.append_page(capture.written() as u64, fragment)?;
            semio_framework_async::yield_once().await;
        }
    }
    capture.seal(Some(address)).await.map(|(_, pages)| pages)
}
