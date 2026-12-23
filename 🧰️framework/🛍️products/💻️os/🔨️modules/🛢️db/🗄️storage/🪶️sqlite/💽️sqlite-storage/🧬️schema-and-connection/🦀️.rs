//! 🧬️ Log schema and store: the record tables and their keys, the limits, the error and integer conversions, the wal writer guard and the executor type. See [`super`].

use super::*;

//#region 🔖️Schema
pub(super) const WAL_TABLE: u8 = 1;
pub(super) const SNAPSHOT_TABLE: u8 = 2;
pub(super) const PAYLOAD_TABLE: u8 = 3;
pub(super) const CATALOG_TABLE: u8 = 4;
pub(super) const INDEX_TABLE: u8 = 5;
pub(super) const LEASE_TABLE: u8 = 6;
pub(super) const CATALOG_KEY: &[u8] = b"root";
pub(super) const SEALED: u8 = 1;
//#endregion 🔖️Schema

//#region 🔖️Authority
pub(super) const MAX_BLOB_BYTES: u64 = 496 * 1024;

pub(super) const LOG_OPERATION_OWNERS: usize = db_io_core::DB_IO_LEDGER_ITEMS;

pub(super) fn log_err(error: LogError) -> DbError {
    match error {
        LogError::Corrupt(detail) => DbError::Corrupt(detail),
        LogError::Cancelled => DbError::Unavailable("event log operation cancelled".to_string()),
        other => DbError::Io(other.to_string()),
    }
}

pub(super) fn decode_wal_segment_state(flags: u8) -> Result<WalSegmentState, DbError> {
    match flags {
        0 => Ok(WalSegmentState::Active),
        SEALED => Ok(WalSegmentState::Sealed),
        value => Err(DbError::Corrupt(format!("log WAL sealed flag is {value}"))),
    }
}

pub(super) fn counted_key(document: &str, number: u64) -> Vec<u8> {
    let mut key = document_prefix(document);
    key.extend_from_slice(&number.to_be_bytes());
    key
}

pub(super) fn document_prefix(document: &str) -> Vec<u8> {
    let mut key = Vec::with_capacity(4 + document.len() + 8);
    key.extend_from_slice(&(document.len() as u32).to_be_bytes());
    key.extend_from_slice(document.as_bytes());
    key
}

pub(super) fn number_of(key: &[u8]) -> Result<u64, DbError> {
    key.last_chunk::<8>().map(|bytes| u64::from_be_bytes(*bytes)).ok_or_else(|| DbError::Corrupt("log record key has no number".to_string()))
}

pub(super) fn lease_value(expires_at_ms: u64, holder: &str) -> Vec<u8> {
    let mut value = expires_at_ms.to_be_bytes().to_vec();
    value.extend_from_slice(holder.as_bytes());
    value
}

pub(super) fn lease_parts(value: &[u8]) -> Result<(u64, String), DbError> {
    let (expires, holder) = value.split_first_chunk::<8>().ok_or_else(|| DbError::Corrupt("log lease record is short".to_string()))?;
    Ok((u64::from_be_bytes(*expires), String::from_utf8(holder.to_vec()).map_err(|_| DbError::Corrupt("log lease holder is not UTF-8".to_string()))?))
}

pub(super) enum LogWalWriterGuard {
    Local,
    Physical(WalFileWriterGuard),
}

impl WalWriterGuard for LogWalWriterGuard {
    fn close_step(&mut self) -> Result<bool, DbError> {
        match self {
            Self::Local => Ok(false),
            Self::Physical(guard) => guard.close_step(),
        }
    }

    fn terminal_is_empty(&self) -> bool {
        match self {
            Self::Local => true,
            Self::Physical(guard) => guard.terminal_is_empty(),
        }
    }
}

pub(super) struct Stage {
    pub(super) bytes: Vec<u8>,
    pub(super) number: u64,
}

pub(super) struct LogDbIoExecutor {
    pub(super) store: Mutex<Option<Arc<LogStore>>>,
    pub(super) stages: Mutex<HashMap<u64, Stage>>,
    pub(super) path: DbIoText,
    pub(super) in_memory: bool,
    pub(super) canonical_database: Mutex<Option<DbIoText>>,
    pub(super) writers: Mutex<Option<Box<WalWriterTable<LogWalWriterGuard>>>>,
    pub(super) payload_hashes: [Mutex<Option<(u64, semio_framework_hash::Hasher)>>; LOG_OPERATION_OWNERS],
    pub(super) payload_sources: Mutex<db_io_core::DbIoPayloadSourceTable<ContentHash>>,
    pub(super) backend_close_cursor: std::sync::atomic::AtomicUsize,
    pub(super) backend_terminal: std::sync::atomic::AtomicBool,
}
//#endregion 🔖️Authority
