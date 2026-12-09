//! 💽️ Log storage module: the schema and store, the executor, the task executor and the storage backend of the log storage, with the shared imports of the former inline module. See [`super`].

use db_durability::{DurabilityClass, EpochFence};
use db_ids::{ArtifactId, DbError, check_len};
use db_io_driver::{WalFileWriterGuard, WalWriterGuard, WalWriterTable};
use db_io_core::{CatalogStorage, DB_IO_PAGE_BYTES, DbIoAsyncDriverFuture, DbIoBackendControl, DbIoExecutionStep, DbIoLeaseResult, DbIoPageWriter, DbIoPageWriterRejected, DbIoPages, DbIoResult, DbIoTask, DbIoTaskExecutor, DbIoText, DbIoU64List, DbIoWriterReleaseStep, IndexStorage, LeaseInfo, LeaseStorage, PayloadStorage, SnapshotStorage, StorageCapabilities, WalSegmentState, WalStorage, WalWriterPermit};
use db_io_driver::{DbStorageOpenRejected, close_db_io_backend, register_db_io_backend_prepared_with_use, retire_db_io_backend, submit_db_io_task_admitted};
use db_io_registry::{DbIoBackendKind, DbIoBackendRollbackReservation};
use pack::{ByteRange, ContentHash};
use semio_framework_event_log::{Commit, Control, Event, LogError, LogStore, Options, Phase, Progress, View};
use semio_framework_async::WorkerPool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[path = "🧬️schema-and-connection/🦀️.rs"]
mod schema_and_connection;
use schema_and_connection::{
    counted_key, decode_wal_segment_state, document_prefix, lease_parts, lease_value, log_err, number_of, CancelOnDrop, LogDbIoExecutor, LogWalWriterGuard, Stage, CATALOG_KEY, CATALOG_TABLE, INDEX_TABLE, LEASE_TABLE, LOG_OPERATION_OWNERS, MAX_BLOB_BYTES, PAYLOAD_TABLE, SEALED,
    SNAPSHOT_TABLE, WAL_TABLE,
};

#[path = "🧰️log-executor/🦀️.rs"]
mod log_executor;

#[path = "📨️log-task-executor/🦀️.rs"]
mod log_task_executor;

#[path = "📜️log-storage-backend/🦀️.rs"]
mod log_storage_backend;
pub use log_storage_backend::LogStorage;
pub use schema_and_connection::{OpenHandle, OpenPhase, OpenProgress};

//#region 🧪️Tests
#[cfg(test)]
include!("../🧪️tests/🔬️log-storage-unit/🦀️.rs");
//#endregion 🧪️Tests
