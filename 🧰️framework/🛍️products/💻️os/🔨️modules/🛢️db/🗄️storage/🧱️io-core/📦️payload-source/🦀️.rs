//! 📦️ Affine custody for an admitted canonical payload source.

use super::{db_io_backend_parts, DbError, DbIoBackendControl, DB_IO_BACKEND_CONTROLS, DB_IO_PAGE_BYTES};
use super::ContentHash;
use std::sync::{Mutex, atomic::{AtomicU32, Ordering}};

pub const DB_IO_PAYLOAD_SOURCES: usize = 32;

/// 🧷 An executor-issued address for one exact source on one backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DbIoPayloadSourceKey {
    pub backend: DbIoBackendControl,
    pub slot: u16,
    pub generation: u64,
}

/// 📄 The caller's owned authorization to read a fixed payload extent.
pub struct DbIoPayloadSource {
    key: DbIoPayloadSourceKey,
    length: u64,
    verified_hash: Option<ContentHash>,
}

/// 🛎 The slot's record that the caller released or abandoned this exact source.
pub struct DbIoPayloadSourceRelease(DbIoPayloadSourceKey);

struct ReleaseSignal {
    key: Option<DbIoPayloadSourceKey>,
    requested: bool,
}

static RELEASE_SIGNALS: [[Mutex<ReleaseSignal>; DB_IO_PAYLOAD_SOURCES]; DB_IO_BACKEND_CONTROLS] =
    [const { [const { Mutex::new(ReleaseSignal { key: None, requested: false }) }; DB_IO_PAYLOAD_SOURCES] }; DB_IO_BACKEND_CONTROLS];

static PENDING_RELEASES: [AtomicU32; DB_IO_BACKEND_CONTROLS] = [const { AtomicU32::new(0) }; DB_IO_BACKEND_CONTROLS];

pub const DB_IO_PAYLOAD_SOURCE_STATIC_BACKING_BYTES: u64 = (std::mem::size_of_val(&RELEASE_SIGNALS) + std::mem::size_of_val(&PENDING_RELEASES)) as u64;

pub fn db_io_payload_source_release_pending(backend: DbIoBackendControl) -> bool {
    PENDING_RELEASES[db_io_backend_parts(backend).0 as usize].load(Ordering::Acquire) != 0
}

fn pending_bit(key: DbIoPayloadSourceKey) -> (&'static AtomicU32, u32) {
    (&PENDING_RELEASES[db_io_backend_parts(key.backend).0 as usize], 1 << key.slot)
}

fn release_signal(key: DbIoPayloadSourceKey) -> std::sync::MutexGuard<'static, ReleaseSignal> {
    let (backend, _) = db_io_backend_parts(key.backend);
    RELEASE_SIGNALS[backend as usize][key.slot as usize].lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl DbIoPayloadSource {
    pub fn new(key: DbIoPayloadSourceKey, length: u64) -> (Self, DbIoPayloadSourceRelease) {
        let mut signal = release_signal(key);
        let (pending, bit) = pending_bit(key);
        pending.fetch_and(!bit, Ordering::Release);
        *signal = ReleaseSignal { key: Some(key), requested: false };
        (Self { key, length, verified_hash: None }, DbIoPayloadSourceRelease(key))
    }

    /// 🔐 Binds the exact physical bytes already hashed under this source lease.
    pub fn new_verified(key: DbIoPayloadSourceKey, length: u64, hash: ContentHash) -> (Self, DbIoPayloadSourceRelease) {
        let (mut owner, release) = Self::new(key, length);
        owner.verified_hash = Some(hash);
        (owner, release)
    }

    pub fn verified_hash(&self) -> Option<&ContentHash> {
        self.verified_hash.as_ref()
    }

    pub fn key(&self) -> DbIoPayloadSourceKey {
        self.key
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    fn request_release(&self) {
        {
            let mut signal = release_signal(self.key);
            if signal.key != Some(self.key) || signal.requested {
                return;
            }
            signal.requested = true;
            let (pending, bit) = pending_bit(self.key);
            pending.fetch_or(bit, Ordering::Release);
        }
        super::request_controller(self.key.backend);
    }

}

impl Drop for DbIoPayloadSource {
    fn drop(&mut self) {
        self.request_release();
    }
}

impl Drop for DbIoPayloadSourceRelease {
    fn drop(&mut self) {
        let mut signal = release_signal(self.0);
        if signal.key == Some(self.0) {
            *signal = ReleaseSignal { key: None, requested: false };
            let (pending, bit) = pending_bit(self.0);
            pending.fetch_and(!bit, Ordering::Release);
        }
    }
}

impl DbIoPayloadSourceRelease {
    pub fn requested(&self) -> bool {
        let signal = release_signal(self.0);
        signal.key != Some(self.0) || signal.requested
    }
}

/// 📏 Checks exact range and page credit before an executor touches the source.
pub fn db_io_payload_page_length(total: u64, offset: u64, length: u32) -> Result<usize, DbError> {
    let length = length as usize;
    if length > DB_IO_PAGE_BYTES {
        return Err(DbError::LimitExceeded("DB I/O payload source page"));
    }
    if offset > total || length as u64 > total - offset {
        return Err(DbError::InvalidArgument("payload source range exceeds the record".to_string()));
    }
    Ok(length)
}
