//! 📦️ Drives an admitted payload source through the canonical task scheduler.

use super::{submit_db_io_task_admitted, DbError, DbIoBackendControl, DbIoResult, DbIoTask};
use db_io_core::{db_io_payload_page_length, DbIoPageWriter, DbIoPageWriterRejected, DbIoPages, DbIoPayloadSource, DB_IO_PAGE_BYTES};
use semio_os_kernel::ContentHash;

/// 🔓 Opens the actual source on the backend chosen by the storage facade.
pub async fn open_db_io_payload_source(backend: DbIoBackendControl, hash: &ContentHash) -> Result<DbIoPayloadSource, DbError> {
    let task = DbIoTask::PayloadSourceOpen { backend, hash: *hash };
    match submit_db_io_task_admitted(task).await?.finish().await? {
        DbIoResult::PayloadSource(source) if source.key().backend == backend => Ok(source),
        _ => Err(DbError::Internal("DB I/O payload source admission returned the wrong owner".to_string())),
    }
}

/// 📄 Reads exactly one bounded range and returns the admitted output pages.
pub async fn read_db_io_payload_source(source: &mut DbIoPayloadSource, offset: u64, length: u32) -> Result<DbIoPages, DbError> {
    let bytes = db_io_payload_page_length(source.length(), offset, length)?;
    let output = DbIoPageWriter::try_reserve(bytes.div_ceil(DB_IO_PAGE_BYTES)).map_err(DbIoPageWriterRejected::into_error)?;
    let task = DbIoTask::PayloadSourceRead { backend: source.key().backend, source: source.key(), offset, length, output };
    match submit_db_io_task_admitted(task).await?.finish().await? {
        DbIoResult::Pages(pages) if pages.len() == bytes => Ok(pages),
        _ => Err(DbError::Internal("DB I/O payload source returned the wrong extent".to_string())),
    }
}

/// 🔒 Retires the exact backend source. An abandoned close still signals release through the owner.
pub async fn close_db_io_payload_source(source: DbIoPayloadSource) -> Result<(), DbError> {
    let task = DbIoTask::PayloadSourceClose { backend: source.key().backend, source: source.key() };
    match submit_db_io_task_admitted(task).await?.finish().await? {
        DbIoResult::Unit => Ok(()),
        _ => Err(DbError::Internal("DB I/O payload source close did not settle".to_string())),
    }
}
