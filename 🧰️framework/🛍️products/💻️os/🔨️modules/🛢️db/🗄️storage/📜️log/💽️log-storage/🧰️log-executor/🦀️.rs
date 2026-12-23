//! 🧰️ Log executor: the staged transfers and the direct storage queries of the log executor. See [`super`].

use super::*;

//#region 🔖️Authority
impl LogDbIoExecutor {
    pub(super) fn new(path: DbIoText, in_memory: bool, open: OpenHandle) -> Self {
        Self {
            open,
            store: Mutex::new(None),
            stages: Mutex::new(HashMap::new()),
            path,
            in_memory,
            canonical_database: Mutex::new(None),
            writers: Mutex::new(Some(Box::new(WalWriterTable::unbound()))),
            payload_hashes: [const { Mutex::new(None) }; LOG_OPERATION_OWNERS],
            payload_sources: Mutex::default(),
            backend_close_cursor: std::sync::atomic::AtomicUsize::new(0),
            backend_terminal: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub(super) fn open_store(&self) -> Result<(), DbError> {
        let mut owner = self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if owner.is_some() {
            return Ok(());
        }
        let cancelled = || self.open.cancelled();
        let progress = |progress: Progress| self.open.report(progress);
        let control = Control { cancelled: &cancelled, progress: &progress };
        let store = if self.in_memory {
            LogStore::open_memory()
        } else {
            let path = std::path::Path::new(self.path.as_str());
            let store = LogStore::open(path, Options::default(), &control).map_err(log_err)?;
            let canonical = std::fs::canonicalize(path).map_err(|error| DbError::Io(error.to_string()))?;
            let canonical = canonical.to_str().ok_or_else(|| DbError::InvalidArgument("canonical log path is not UTF-8".to_string()))?;
            *self.canonical_database.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(DbIoText::try_from_str(canonical)?);
            store
        };
        if store.needs_compaction() {
            store.compact(&control).map_err(log_err)?;
        }
        *owner = Some(Arc::new(store));
        Ok(())
    }

    pub(super) fn store(&self) -> Result<Arc<LogStore>, DbError> {
        self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone().ok_or(DbError::Closed)
    }

    pub(super) fn physical_writer_sidecar(&self, document: &DbIoText) -> Result<std::path::PathBuf, DbError> {
        let canonical = self.canonical_database.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let canonical = canonical.as_ref().ok_or_else(|| DbError::Closed)?;
        let path = std::path::Path::new(canonical.as_str());
        let parent = path.parent().ok_or_else(|| DbError::InvalidArgument("canonical log database has no parent".to_string()))?;
        let directory = parent.join(".semio-wal-writer");
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(canonical.as_str().as_bytes());
        hash.update(&[0]);
        hash.update(document.as_str().as_bytes());
        Ok(directory.join(format!("{}.lock", semio_framework_hash::hex_lower(&hash.finalize()))))
    }

    pub(super) fn stages(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Stage>> {
        self.stages.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn write_stage_step(&self, operation: u64, input: &mut DbIoPages) -> Result<bool, DbError> {
        let Some(fragment) = input.page(0) else { return Ok(true) };
        let fragment_len = fragment.len();
        let mut stages = self.stages();
        let stage = stages.entry(operation).or_insert_with(|| Stage { bytes: Vec::new(), number: 0 });
        check_len((stage.bytes.len() + fragment_len) as u64, MAX_BLOB_BYTES, "log retained stage write")?;
        stage.bytes.extend_from_slice(fragment);
        drop(stages);
        input.advance(fragment_len)?;
        Ok(false)
    }

    pub(super) fn take_stage(&self, operation: u64) -> Vec<u8> {
        self.stages().remove(&operation).map_or_else(Vec::new, |stage| stage.bytes)
    }

    pub(super) fn read_stage_step(&self, operation: u64, output: &mut DbIoPageWriter) -> Result<(DbIoExecutionStep, Option<DbIoResult>), DbError> {
        let mut stages = self.stages();
        let stage = stages.get(&operation).ok_or_else(|| DbError::NotFound("log DB I/O stage not found".to_string()))?;
        let total = stage.bytes.len();
        check_len(total as u64, MAX_BLOB_BYTES, "log retained stage read")?;
        if output.len() == total {
            return match output.seal_retained_step()? {
                Some(pages) => Ok((DbIoExecutionStep::Complete, Some(DbIoResult::Pages(pages)))),
                None => Ok((DbIoExecutionStep::Yield, None)),
            };
        }
        let end = (output.len() + DB_IO_PAGE_BYTES).min(total);
        output.write_fragment(&stage.bytes[output.len()..end])?;
        drop(stages);
        Ok((DbIoExecutionStep::Yield, None))
    }

    pub(super) fn stage_read(&self, operation: u64, load: impl FnOnce() -> Result<(Vec<u8>, u64), DbError>) -> Result<(), DbError> {
        if self.stages().contains_key(&operation) {
            return Ok(());
        }
        let (bytes, number) = load()?;
        self.stages().insert(operation, Stage { bytes, number });
        Ok(())
    }

    pub(super) fn stage_number(&self, operation: u64) -> u64 {
        self.stages().get(&operation).map_or(0, |stage| stage.number)
    }

    pub(super) fn payload_stage_step(&self, operation: u64, input: &mut DbIoPages) -> Result<Option<ContentHash>, DbError> {
        let slot = db_io_core::db_io_operation_owner_slot(operation)?;
        let mut state = self.payload_hashes[slot].lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.as_ref().is_some_and(|(owner, _)| *owner != operation) {
            return Err(DbError::Unavailable("log payload hash cursor capacity exhausted".to_string()));
        }
        let (_, hasher) = state.get_or_insert_with(|| (operation, semio_framework_hash::Hasher::new()));
        if let Some(fragment) = input.page(0) {
            let fragment_len = fragment.len();
            let mut stages = self.stages();
            let stage = stages.entry(operation).or_insert_with(|| Stage { bytes: Vec::new(), number: 0 });
            check_len((stage.bytes.len() + fragment_len) as u64, MAX_BLOB_BYTES, "log retained stage write")?;
            stage.bytes.extend_from_slice(fragment);
            drop(stages);
            hasher.update(fragment);
            input.advance(fragment_len)?;
            return Ok(None);
        }
        let (_, hasher) = state.take().expect("log payload hash cursor retained");
        Ok(Some(ContentHash(*hasher.finalize().as_bytes())))
    }

    /// 🔎️ The reads that never stage — one query, or one listed row per step — answered from the folded index; `None` for every other task.
    pub(super) fn query_step(&self, store: &LogStore, task: &mut DbIoTask) -> Result<Option<(DbIoExecutionStep, Option<DbIoResult>)>, DbError> {
        let step = match task {
            DbIoTask::WalLength { document, index, .. } => {
                let key = counted_key(document.as_str(), *index);
                let entry = store.view(&Control::NONE, |view| Ok(view.entry(WAL_TABLE, &key))).map_err(log_err)?;
                (DbIoExecutionStep::Complete, Some(DbIoResult::Length(entry.ok_or_else(|| DbError::NotFound(format!("WAL segment {index} not found")))?.len)))
            }
            DbIoTask::WalState { document, index, .. } => {
                let key = counted_key(document.as_str(), *index);
                let entry = store.view(&Control::NONE, |view| Ok(view.entry(WAL_TABLE, &key))).map_err(log_err)?;
                let state = decode_wal_segment_state(entry.ok_or_else(|| DbError::NotFound(format!("WAL segment {index} not found")))?.flags)?;
                (DbIoExecutionStep::Complete, Some(DbIoResult::WalSegmentState(state)))
            }
            DbIoTask::WalList { document, output, .. } => Self::list_step(store, WAL_TABLE, document, output)?,
            DbIoTask::SnapshotLatest { document, .. } => {
                let prefix = document_prefix(document.as_str());
                let latest = store.view(&Control::NONE, |view| Ok(view.latest(SNAPSHOT_TABLE, &prefix))).map_err(log_err)?;
                (DbIoExecutionStep::Complete, Some(DbIoResult::OptionalLength(latest.map(|(key, _)| number_of(&key)).transpose()?)))
            }
            DbIoTask::SnapshotList { document, output, .. } => Self::list_step(store, SNAPSHOT_TABLE, document, output)?,
            DbIoTask::PayloadExists { hash, .. } => {
                let exists = store.view(&Control::NONE, |view| Ok(view.entry(PAYLOAD_TABLE, &hash.0).is_some())).map_err(log_err)?;
                (DbIoExecutionStep::Complete, Some(DbIoResult::Exists(exists)))
            }
            DbIoTask::PayloadLength { hash, .. } => {
                let entry = store.view(&Control::NONE, |view| Ok(view.entry(PAYLOAD_TABLE, &hash.0))).map_err(log_err)?;
                (DbIoExecutionStep::Complete, Some(DbIoResult::Length(entry.ok_or_else(|| DbError::NotFound(format!("payload {hash} not found")))?.len)))
            }
            DbIoTask::IndexList { document, output, .. } => Self::list_step(store, INDEX_TABLE, document, output)?,
            _ => return Ok(None),
        };
        Ok(Some(step))
    }

    pub(super) fn commit<T>(store: &LogStore, decide: impl FnOnce(&View<'_>) -> Result<(Vec<Event>, T), DbError>) -> Result<T, DbError> {
        store.commit(&Control::NONE, decide).map_err(|error| match error {
            Commit::Rejected(error) => error,
            Commit::Log(error) => log_err(error),
        })
    }

    pub(super) fn load(store: &LogStore, table: u8, key: &[u8], missing: impl FnOnce() -> DbError) -> Result<(Vec<u8>, u64), DbError> {
        store
            .view(&Control::NONE, |view| view.entry(table, key).map(|entry| view.read(table, key, 0, entry.len).map(|bytes| (bytes, entry.aux))).transpose())
            .map_err(log_err)?
            .ok_or_else(missing)
    }

    fn list_step(store: &LogStore, table: u8, document: &DbIoText, output: &mut DbIoU64List) -> Result<(DbIoExecutionStep, Option<DbIoResult>), DbError> {
        let prefix = document_prefix(document.as_str());
        let after = output.as_slice().last().map(|last| {
            let mut key = prefix.clone();
            key.extend_from_slice(&last.to_be_bytes());
            key
        });
        let next = store.view(&Control::NONE, |view| Ok(view.after(table, &prefix, after.as_deref()))).map_err(log_err)?;
        if let Some((key, _)) = next {
            output.push(number_of(&key)?)?;
            Ok((DbIoExecutionStep::Yield, None))
        } else {
            Ok((DbIoExecutionStep::Complete, Some(DbIoResult::List(std::mem::take(output)))))
        }
    }
}
//#endregion 🔖️Authority
