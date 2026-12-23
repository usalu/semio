//! 📦️ Affine custody for an admitted canonical payload source.

use super::{db_io_backend_parts, DbError, DbIoBackendControl, DbIoExecutionStep, DbIoPageWriter, DbIoResult, DB_IO_BACKEND_CONTROLS, DB_IO_PAGE_BYTES};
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

struct DbIoPayloadSourceSlot<T> {
    key: DbIoPayloadSourceKey,
    release: DbIoPayloadSourceRelease,
    length: u64,
    pinned: T,
}

/// 🗃️ One backend's fixed table of admitted sources and the state each one pins.
pub struct DbIoPayloadSourceTable<T> {
    generation: u64,
    slots: [Option<DbIoPayloadSourceSlot<T>>; DB_IO_PAYLOAD_SOURCES],
}

impl<T> Default for DbIoPayloadSourceTable<T> {
    fn default() -> Self {
        Self { generation: 0, slots: std::array::from_fn(|_| None) }
    }
}

impl<T> DbIoPayloadSourceTable<T> {
    pub fn open(&mut self, backend: DbIoBackendControl, length: u64, pinned: T) -> Result<DbIoPayloadSource, DbError> {
        self.reclaim();
        let slot = self.slots.iter().position(Option::is_none).ok_or_else(|| DbError::Unavailable("payload source capacity exhausted".to_string()))?;
        self.generation = self.generation.checked_add(1).ok_or_else(|| DbError::Unavailable("payload source generation exhausted".to_string()))?;
        let key = DbIoPayloadSourceKey { backend, slot: slot as u16, generation: self.generation };
        let (owner, release) = DbIoPayloadSource::new(key, length);
        self.slots[slot] = Some(DbIoPayloadSourceSlot { key, release, length, pinned });
        Ok(owner)
    }

    /// 🔎️ The pinned length and state of exactly this source, refusing stale or released keys.
    pub fn get(&mut self, key: DbIoPayloadSourceKey) -> Result<(u64, &mut T), DbError> {
        self.slots
            .get_mut(usize::from(key.slot))
            .and_then(Option::as_mut)
            .filter(|slot| slot.key == key)
            .map(|slot| (slot.length, &mut slot.pinned))
            .ok_or_else(|| DbError::InvalidArgument("stale payload source".to_string()))
    }

    pub fn close(&mut self, key: DbIoPayloadSourceKey) -> Result<(), DbError> {
        self.get(key)?;
        self.slots[usize::from(key.slot)] = None;
        Ok(())
    }

    pub fn pins(&self, matches: impl Fn(&T) -> bool) -> bool {
        self.slots.iter().flatten().any(|slot| matches(&slot.pinned))
    }

    /// ♻️ Retires at most one abandoned source.
    pub fn reclaim_step(&mut self) -> bool {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.as_ref().is_some_and(|slot| slot.release.requested())) else { return false };
        *slot = None;
        true
    }

    pub fn reclaim(&mut self) {
        while self.reclaim_step() {}
    }

    pub fn clear(&mut self) {
        self.slots.iter_mut().for_each(|slot| *slot = None);
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

/// 📄 One executor step of a source read: copies at most one page, then seals the output.
pub fn db_io_payload_source_read_step(
    output: &mut DbIoPageWriter,
    total: u64,
    offset: u64,
    length: u32,
    read: impl FnOnce(u64, &mut [u8]) -> Result<(), DbError>,
) -> Result<(DbIoExecutionStep, Option<DbIoResult>), DbError> {
    let length = db_io_payload_page_length(total, offset, length)?;
    if output.len() < length {
        let mut fragment = [0u8; DB_IO_PAGE_BYTES];
        let fragment = &mut fragment[..(length - output.len()).min(DB_IO_PAGE_BYTES)];
        read(offset + output.len() as u64, fragment)?;
        if output.write_fragment(fragment)? == 0 {
            return Err(DbError::Internal("payload source output accepted no bytes".to_string()));
        }
        return Ok((DbIoExecutionStep::Yield, None));
    }
    match output.seal_retained_step()? {
        Some(pages) => Ok((DbIoExecutionStep::Complete, Some(DbIoResult::Pages(pages)))),
        None => Ok((DbIoExecutionStep::Yield, None)),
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
