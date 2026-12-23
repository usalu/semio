use super::*;

const CHUNK: usize = super::super::DB_IO_PAGE_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StageCommit { Pending, Complete }

struct Existing { file: std::fs::File, hash: semio_framework_hash::Hasher, read: u64 }

pub(super) struct PayloadStage {
    temporary: PathBuf,
    destination: PathBuf,
    file: Option<std::fs::File>,
    expected: ContentHash,
    length: u64,
    written: u64,
    hash: semio_framework_hash::Hasher,
    existing: Option<Existing>,
    complete: bool,
}

impl PayloadStage {
    pub(super) fn begin(root: &Path, expected: ContentHash, length: u64) -> Result<Self, DbError> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let directory = root.join("payload");
        std::fs::create_dir_all(&directory).map_err(io_err)?;
        for _ in 0..32 {
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let temporary = directory.join(format!(".stage-{}-{id}", std::process::id()));
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary) {
                Ok(file) => return Ok(Self { temporary, destination: payload_path(root, &expected), file: Some(file), expected, length, written: 0, hash: semio_framework_hash::Hasher::new(), existing: None, complete: false }),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(io_err(error)),
            }
        }
        Err(DbError::Unavailable("payload stage name capacity exhausted".to_string()))
    }

    pub(super) fn append(&mut self, offset: u64, bytes: &[u8]) -> Result<(), DbError> {
        if self.complete || self.existing.is_some() || offset != self.written || bytes.is_empty() || bytes.len() > CHUNK || offset.checked_add(bytes.len() as u64).is_none_or(|end| end > self.length) {
            return Err(DbError::InvalidArgument("invalid staged payload range".to_string()));
        }
        let file = self.file.as_mut().ok_or(DbError::Closed)?;
        file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
        file.write_all(bytes).map_err(io_err)?;
        self.hash.update(bytes);
        self.written += bytes.len() as u64;
        Ok(())
    }

    pub(super) fn commit_step(&mut self) -> Result<StageCommit, DbError> {
        if self.complete { return Ok(StageCommit::Complete); }
        if self.written != self.length || self.hash.finalize().as_bytes() != &self.expected.0 {
            return Err(DbError::InvalidArgument("staged payload extent or hash mismatch".to_string()));
        }
        if let Some(existing) = self.existing.as_mut() {
            let mut chunk = [0; CHUNK];
            let count = existing.file.read(&mut chunk).map_err(io_err)?;
            existing.hash.update(&chunk[..count]);
            existing.read += count as u64;
            if count != 0 { return Ok(StageCommit::Pending); }
            if existing.read != self.length || existing.hash.finalize().as_bytes() != &self.expected.0 {
                return Err(DbError::Corrupt("existing payload does not match its address".to_string()));
            }
            self.existing = None;
        } else {
            if let Some(file) = self.file.as_ref() { file.sync_all().map_err(io_err)?; }
            self.file.take();
            std::fs::create_dir_all(self.destination.parent().ok_or_else(|| DbError::Internal("payload destination has no parent".to_string()))?).map_err(io_err)?;
            match std::fs::hard_link(&self.temporary, &self.destination) {
                Ok(()) => {},
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    let file = std::fs::File::open(&self.destination).map_err(io_err)?;
                    if file.metadata().map_err(io_err)?.len() != self.length { return Err(DbError::Corrupt("existing payload extent differs".to_string())); }
                    self.existing = Some(Existing { file, hash: semio_framework_hash::Hasher::new(), read: 0 });
                    return Ok(StageCommit::Pending);
                }
                Err(error) => return Err(io_err(error)),
            }
        }
        std::fs::remove_file(&self.temporary).map_err(io_err)?;
        self.complete = true;
        Ok(StageCommit::Complete)
    }

    pub(super) fn abort(&mut self) -> Result<(), DbError> {
        self.file.take();
        self.existing.take();
        if !self.complete { std::fs::remove_file(&self.temporary).map_err(io_err)?; self.complete = true; }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PayloadSessionKey { backend: DbIoBackendControl, slot: usize, generation: u64 }

#[derive(Clone, Copy)]
struct Signal { active: Option<PayloadSessionKey>, requested: bool }

static SIGNALS: [[Mutex<Signal>; super::super::DB_IO_LEDGER_ITEMS]; db_io_core::DB_IO_BACKEND_CONTROLS] =
    [const { [const { Mutex::new(Signal { active: None, requested: false }) }; super::super::DB_IO_LEDGER_ITEMS] }; db_io_core::DB_IO_BACKEND_CONTROLS];

fn signal(key: PayloadSessionKey) -> Option<&'static Mutex<Signal>> {
    let (backend, _) = db_io_core::db_io_backend_parts(key.backend);
    SIGNALS.get(usize::from(backend))?.get(key.slot)
}

/// 🎟️ Non-cloneable custody of one backend-issued staged payload.
pub(super) struct PayloadPermit { key: PayloadSessionKey, armed: bool }

impl Drop for PayloadPermit {
    fn drop(&mut self) {
        if !self.armed { return; }
        if let Some(cell) = signal(self.key) {
            let mut cell = cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if cell.active == Some(self.key) { cell.requested = true; drop(cell); db_io_core::request_controller(self.key.backend); }
        }
    }
}

struct SessionSlot { generation: u64, stage: Option<PayloadStage> }

pub(super) struct PayloadSessions { backend: Option<DbIoBackendControl>, slots: [Mutex<SessionSlot>; super::super::DB_IO_LEDGER_ITEMS] }

impl PayloadSessions {
    pub(super) fn new() -> Self {
        Self { backend: None, slots: std::array::from_fn(|_| Mutex::new(SessionSlot { generation: 0, stage: None })) }
    }

    pub(super) fn bind(&mut self, backend: DbIoBackendControl) { self.backend = Some(backend); }

    pub(super) fn begin(&self, root: &Path, hash: ContentHash, length: u64) -> Result<PayloadPermit, DbError> {
        let backend = self.backend.ok_or(DbError::Closed)?;
        for (index, slot) in self.slots.iter().enumerate() {
            let mut slot = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if slot.stage.is_none() {
                let generation = slot.generation.checked_add(1).ok_or_else(|| DbError::Unavailable("payload session generation exhausted".to_string()))?;
                let key = PayloadSessionKey { backend, slot: index, generation };
                let mut cell = signal(key).ok_or_else(|| DbError::InvalidArgument("invalid payload backend".to_string()))?.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if cell.active.is_some() { continue; }
                let stage = PayloadStage::begin(root, hash, length)?;
                slot.generation = generation;
                slot.stage = Some(stage);
                cell.active = Some(key);
                cell.requested = false;
                return Ok(PayloadPermit { key, armed: true });
            }
        }
        Err(DbError::Unavailable("payload session capacity exhausted".to_string()))
    }

    fn with<T>(&self, permit: &PayloadPermit, action: impl FnOnce(&mut PayloadStage) -> Result<T, DbError>) -> Result<T, DbError> {
        let key = permit.key;
        let mut slot = self.slots.get(key.slot).ok_or_else(|| DbError::InvalidArgument("invalid payload session slot".to_string()))?.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !permit.armed || self.backend != Some(key.backend) || slot.generation != key.generation {
            return Err(DbError::InvalidArgument("stale payload session authority".to_string()));
        }
        action(slot.stage.as_mut().ok_or_else(|| DbError::InvalidArgument("payload session is closed".to_string()))?)
    }

    pub(super) fn append(&self, permit: &PayloadPermit, offset: u64, bytes: &[u8]) -> Result<(), DbError> {
        self.with(permit, |stage| stage.append(offset, bytes))
    }

    pub(super) fn commit_step(&self, permit: &PayloadPermit) -> Result<StageCommit, DbError> {
        self.with(permit, PayloadStage::commit_step)
    }

    pub(super) fn abort(&self, permit: &mut PayloadPermit) -> Result<(), DbError> {
        self.with(permit, PayloadStage::abort)?;
        self.release(permit)
    }

    pub(super) fn release(&self, permit: &mut PayloadPermit) -> Result<(), DbError> {
        let key = permit.key;
        let mut slot = self.slots.get(key.slot).ok_or_else(|| DbError::InvalidArgument("invalid payload session slot".to_string()))?.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !permit.armed || self.backend != Some(key.backend) || slot.generation != key.generation || !slot.stage.as_ref().is_some_and(|stage| stage.complete) {
            return Err(DbError::InvalidArgument("payload session has not terminated".to_string()));
        }
        slot.stage.take();
        if let Some(cell) = signal(key) { let mut cell = cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner); if cell.active == Some(key) { cell.active = None; cell.requested = false; } }
        permit.armed = false;
        Ok(())
    }

    pub(super) fn close_slot(&self, index: usize) -> Result<(), DbError> {
        let mut slot = self.slots[index].lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(stage) = slot.stage.as_mut() { stage.abort()?; }
        slot.stage.take();
        if let Some(backend) = self.backend { let key = PayloadSessionKey { backend, slot: index, generation: slot.generation }; if let Some(cell) = signal(key) { let mut cell = cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner); if cell.active == Some(key) { cell.active = None; cell.requested = false; } } }
        Ok(())
    }

    pub(super) fn release_requested_step(&self) -> Result<bool, DbError> {
        let Some(backend) = self.backend else { return Ok(false) };
        for index in 0..self.slots.len() {
            let generation = self.slots[index].lock().unwrap_or_else(std::sync::PoisonError::into_inner).generation;
            let key = PayloadSessionKey { backend, slot: index, generation };
            let requested = signal(key).is_some_and(|cell| { let cell = cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner); cell.active == Some(key) && cell.requested });
            if requested { self.close_slot(index)?; return Ok(true); }
        }
        Ok(false)
    }

    pub(super) fn len(&self) -> usize { self.slots.len() }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.slots.iter().all(|slot| slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).stage.is_none())
    }
}

impl Drop for PayloadStage {
    fn drop(&mut self) {
        self.file.take();
        self.existing.take();
        if !self.complete { let _ = std::fs::remove_file(&self.temporary); }
    }
}

pub(super) struct PayloadRangeRead { file: std::fs::File, length: u64 }

impl PayloadRangeRead {
    pub(super) fn open(root: &Path, address: ContentHash) -> Result<Self, DbError> {
        let file = std::fs::File::open(payload_path(root, &address)).map_err(|error| open_err(error, || format!("payload {address} not found")))?;
        let length = file.metadata().map_err(io_err)?.len();
        Ok(Self { file, length })
    }

    pub(super) fn length(&self) -> u64 { self.length }

    pub(super) fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<usize, DbError> {
        if output.len() > CHUNK || offset.checked_add(output.len() as u64).is_none_or(|end| end > self.length) {
            return Err(DbError::InvalidArgument("invalid payload read range".to_string()));
        }
        self.file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
        self.file.read_exact(output).map_err(io_err)?;
        Ok(output.len())
    }
}

#[cfg(test)]
#[path = "📦️payload-stage-test.rs"]
mod tests;
