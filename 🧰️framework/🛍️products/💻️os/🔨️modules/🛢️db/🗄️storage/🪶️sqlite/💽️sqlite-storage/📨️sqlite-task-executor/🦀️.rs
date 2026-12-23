//! 📨️ Log task executor: the typed task executor implementation of the log executor. See [`super`].

use super::*;

//#region 🔖️Executor
impl DbIoTaskExecutor for LogDbIoExecutor {
    fn supports_writer_authority(&self) -> bool {
        true
    }

    fn bind_writer_control(&mut self, control: DbIoBackendControl) -> Result<(), DbError> {
        let mut owner = self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        owner.as_deref_mut().ok_or(DbError::Closed)?.bind(control)
    }

    fn writer_release_step(&self, _context: &mut std::task::Context<'_>) -> Result<DbIoWriterReleaseStep, DbError> {
        if self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner).reclaim_step() {
            return Ok(DbIoWriterReleaseStep::More);
        }
        self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_deref_mut().map_or(Ok(DbIoWriterReleaseStep::Idle), WalWriterTable::release_requested_step)
    }

    fn pin_writer_operation(&self, operation: u64, task: &DbIoTask) -> Result<(), DbError> {
        let Some((key, backend, document)) = task.writer_stamp() else { return Ok(()) };
        self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_deref_mut().ok_or(DbError::Closed)?.pin_operation(key, backend, document, operation).map(|_| ())
    }

    fn finish_writer_operation(&self, operation: u64, task: &DbIoTask) -> Result<(), DbError> {
        let Some((key, backend, document)) = task.writer_stamp() else { return Ok(()) };
        if let Some(table) = self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_deref_mut() {
            table.finish_operation_if_pinned(key, backend, document, operation)?;
        }
        Ok(())
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn owner_backing_bytes(&self) -> u64 {
        (size_of::<Self>() + size_of::<WalWriterTable<LogWalWriterGuard>>()) as u64
    }

    fn drive_async(self: Box<Self>, _operation: u64, task: DbIoTask) -> DbIoAsyncDriverFuture {
        Box::pin(async move {
            let executor: Box<dyn DbIoTaskExecutor> = self;
            (executor, task, Err(DbError::Internal("Log backend has no async-native driver".to_string())))
        })
    }

    fn execute_step(&self, operation: u64, task: &mut DbIoTask) -> Result<(DbIoExecutionStep, Option<DbIoResult>), DbError> {
        if let DbIoTask::BackendOpen { path, .. } = task {
            if path.as_str() != self.path.as_str() {
                return Err(DbError::InvalidArgument("log path authority mismatch".to_string()));
            }
            self.open_store()?;
            return Ok((DbIoExecutionStep::Complete, Some(DbIoResult::Unit)));
        }
        if matches!(task, DbIoTask::BackendClose { .. }) {
            return Ok((DbIoExecutionStep::Complete, Some(DbIoResult::Unit)));
        }
        let store = self.store()?;
        if let Some(step) = self.query_step(&store, task)? {
            return Ok(step);
        }
        let none = &Control::NONE;
        let done = |result: DbIoResult| Ok((DbIoExecutionStep::Complete, Some(result)));
        match task {
            DbIoTask::WalWriterAcquire { document, .. } => {
                let mut writers = self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let table = writers.as_deref_mut().ok_or(DbError::Closed)?;
                let permit = table.acquire_with(document, || match self.in_memory {
                    true => Ok(LogWalWriterGuard::Local),
                    false => {
                        let path = self.physical_writer_sidecar(document)?;
                        std::fs::create_dir_all(path.parent().expect("log writer sidecar has a parent")).map_err(|error| DbError::Io(error.to_string()))?;
                        WalFileWriterGuard::try_acquire(&path).map(LogWalWriterGuard::Physical)
                    }
                })?;
                done(DbIoResult::WalWriter(permit))
            }
            DbIoTask::WalCreate { document, index, .. } => {
                let key = counted_key(document.as_str(), *index);
                Self::commit::<()>(&store, |view| match view.entry(WAL_TABLE, &key) {
                        Some(_) => Err(DbError::AlreadyExists(format!("WAL segment {index} for {} already exists", document.as_str()))),
                        None => Ok((vec![Event::set(WAL_TABLE, &key, &[])], ())),
                    })?;
                done(DbIoResult::Unit)
            }
            DbIoTask::WalAppend { document, index, input, .. } => {
                if !self.write_stage_step(operation, input)? {
                    return Ok((DbIoExecutionStep::Yield, None));
                }
                let bytes = self.take_stage(operation);
                let key = counted_key(document.as_str(), *index);
                let length = Self::commit::<u64>(&store, |view| {
                    let entry = view.entry(WAL_TABLE, &key).ok_or_else(|| DbError::NotFound(format!("WAL segment {index} not found")))?;
                    match decode_wal_segment_state(entry.flags)? {
                        WalSegmentState::Sealed => Err(DbError::InvalidArgument("cannot append to sealed WAL segment".to_string())),
                        WalSegmentState::Active => Ok((vec![Event::add(WAL_TABLE, &key, &bytes)], entry.len + bytes.len() as u64)),
                    }
                })?;
                done(DbIoResult::Length(length))
            }
            DbIoTask::WalSync { .. } => done(DbIoResult::Unit),
            DbIoTask::WalSeal { document, index, .. } => {
                let key = counted_key(document.as_str(), *index);
                Self::commit::<()>(&store, |view| {
                    view.entry(WAL_TABLE, &key).ok_or_else(|| DbError::NotFound(format!("WAL segment {index} not found")))?;
                    Ok((vec![Event::mark(WAL_TABLE, &key, SEALED, 0)], ()))
                })?;
                done(DbIoResult::Unit)
            }
            DbIoTask::WalRead { document, index, range, output, .. } => {
                let key = counted_key(document.as_str(), *index);
                self.stage_read(operation, || {
                    let end = range.offset.checked_add(range.len).ok_or(DbError::LimitExceeded("log WAL range"))?;
                    store
                        .view(none, |view| {
                            let Some(entry) = view.entry(WAL_TABLE, &key) else { return Ok(Err(DbError::NotFound(format!("WAL segment {index} not found")))) };
                            if end > entry.len {
                                return Ok(Err(DbError::InvalidArgument("WAL read range exceeds segment length".to_string())));
                            }
                            view.read(WAL_TABLE, &key, range.offset, range.len).map(|bytes| Ok((bytes, 0)))
                        })
                        .map_err(log_err)?
                })?;
                self.read_stage_step(operation, output)
            }
            DbIoTask::WalTruncate { document, index, new_len, .. } => {
                let key = counted_key(document.as_str(), *index);
                Self::commit::<()>(&store, |view| {
                    let entry = view.entry(WAL_TABLE, &key).ok_or_else(|| DbError::NotFound(format!("WAL segment {index} not found")))?;
                    if decode_wal_segment_state(entry.flags)? == WalSegmentState::Sealed || *new_len > entry.len {
                        return Err(DbError::InvalidArgument("invalid sealed or growing WAL truncation".to_string()));
                    }
                    Ok((vec![Event::cut(WAL_TABLE, &key, *new_len)], ()))
                })?;
                done(DbIoResult::Unit)
            }
            DbIoTask::WalDelete { document, index, .. } => {
                let key = counted_key(document.as_str(), *index);
                Self::commit::<()>(&store, |view| Ok((view.entry(WAL_TABLE, &key).map(|_| Event::remove(WAL_TABLE, &key)).into_iter().collect(), ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::SnapshotWrite { document, generation, input, .. } => {
                if !self.write_stage_step(operation, input)? {
                    return Ok((DbIoExecutionStep::Yield, None));
                }
                let bytes = self.take_stage(operation);
                Self::commit::<()>(&store, |_| Ok((vec![Event::set(SNAPSHOT_TABLE, &counted_key(document.as_str(), *generation), &bytes)], ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::SnapshotRead { document, generation, output, .. } => {
                let key = counted_key(document.as_str(), *generation);
                self.stage_read(operation, || Self::load(&store, SNAPSHOT_TABLE, &key, || DbError::NotFound(format!("snapshot generation {generation} not found"))))?;
                self.read_stage_step(operation, output)
            }
            DbIoTask::SnapshotDelete { document, generation, .. } => {
                Self::commit::<()>(&store, |_| Ok((vec![Event::remove(SNAPSHOT_TABLE, &counted_key(document.as_str(), *generation))], ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::PayloadPut { input, .. } => {
                let Some(hash) = self.payload_stage_step(operation, input)? else {
                    return Ok((DbIoExecutionStep::Yield, None));
                };
                let bytes = self.take_stage(operation);
                Self::commit::<()>(&store, |view| Ok((if view.entry(PAYLOAD_TABLE, &hash.0).is_some() { Vec::new() } else { vec![Event::set(PAYLOAD_TABLE, &hash.0, &bytes)] }, ())))?;
                done(DbIoResult::Hash(hash))
            }
            DbIoTask::PayloadGet { hash, output, .. } => {
                self.stage_read(operation, || Self::load(&store, PAYLOAD_TABLE, &hash.0, || DbError::NotFound(format!("payload {hash} not found"))))?;
                self.read_stage_step(operation, output)
            }
            DbIoTask::PayloadDelete { hash, .. } => {
                let mut sources = self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                sources.reclaim();
                if sources.pins(|pinned| pinned == hash) {
                    return Err(DbError::Unavailable("log payload is pinned by an open source".to_string()));
                }
                Self::commit::<()>(&store, |_| Ok((vec![Event::remove(PAYLOAD_TABLE, &hash.0)], ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::PayloadSourceOpen { backend, hash } => {
                let mut sources = self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let entry = store.view(none, |view| Ok(view.entry(PAYLOAD_TABLE, &hash.0))).map_err(log_err)?.ok_or_else(|| DbError::NotFound(format!("payload {hash} not found")))?;
                done(DbIoResult::PayloadSource(sources.open(*backend, entry.len, *hash)?))
            }
            DbIoTask::PayloadSourceRead { source, offset, length, output, .. } => {
                let (total, hash) = self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(*source).map(|(total, hash)| (total, *hash))?;
                db_io_core::db_io_payload_source_read_step(output, total, *offset, *length, |position, fragment| {
                    let bytes = store.view(none, |view| view.read(PAYLOAD_TABLE, &hash.0, position, fragment.len() as u64)).map_err(log_err)?;
                    if bytes.len() != fragment.len() {
                        return Err(DbError::Corrupt("log payload is shorter than its admitted source".to_string()));
                    }
                    fragment.copy_from_slice(&bytes);
                    Ok(())
                })
            }
            DbIoTask::PayloadSourceClose { source, .. } => {
                self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner).close(*source)?;
                done(DbIoResult::Unit)
            }
            DbIoTask::CatalogRead { output, .. } => {
                self.stage_read(operation, || Self::load(&store, CATALOG_TABLE, CATALOG_KEY, || DbError::NotFound(String::new())))
                    .or_else(|error| if matches!(error, DbError::NotFound(_)) { Ok(()) } else { Err(error) })?;
                if !self.stages().contains_key(&operation) {
                    return done(DbIoResult::OptionalCatalog(None));
                }
                let fence = self.stage_number(operation);
                let (step, result) = self.read_stage_step(operation, output)?;
                Ok((
                    step,
                    result.map(|result| match result {
                        DbIoResult::Pages(pages) => DbIoResult::OptionalCatalog(Some((pages, EpochFence { epoch: fence }))),
                        _ => unreachable!("log catalog stage returns pages"),
                    }),
                ))
            }
            DbIoTask::CatalogCas { expected, input, .. } => {
                if !self.write_stage_step(operation, input)? {
                    return Ok((DbIoExecutionStep::Yield, None));
                }
                let bytes = self.take_stage(operation);
                let next = Self::commit::<EpochFence>(&store, |view| {
                    expected.check(view.entry(CATALOG_TABLE, CATALOG_KEY).map_or(EpochFence::INITIAL, |entry| EpochFence { epoch: entry.aux }))?;
                    let next = expected.next();
                    Ok((vec![Event::set(CATALOG_TABLE, CATALOG_KEY, &bytes).with(0, next.epoch)], next))
                })?;
                done(DbIoResult::Fence(next))
            }
            DbIoTask::IndexWrite { document, run_id, input, .. } => {
                if !self.write_stage_step(operation, input)? {
                    return Ok((DbIoExecutionStep::Yield, None));
                }
                let bytes = self.take_stage(operation);
                Self::commit::<()>(&store, |_| Ok((vec![Event::set(INDEX_TABLE, &counted_key(document.as_str(), *run_id), &bytes)], ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::IndexRead { document, run_id, output, .. } => {
                let key = counted_key(document.as_str(), *run_id);
                self.stage_read(operation, || Self::load(&store, INDEX_TABLE, &key, || DbError::NotFound(format!("index run {run_id} not found"))))?;
                self.read_stage_step(operation, output)
            }
            DbIoTask::IndexDelete { document, run_id, .. } => {
                Self::commit::<()>(&store, |_| Ok((vec![Event::remove(INDEX_TABLE, &counted_key(document.as_str(), *run_id))], ())))?;
                done(DbIoResult::Unit)
            }
            DbIoTask::LeaseAcquire { document, holder, now_ms, ttl_ms, .. } => {
                let fence = Self::commit::<EpochFence>(&store, |view| {
                    let existing = view.read_all(LEASE_TABLE, document.as_str().as_bytes()).map_err(log_err)?.map(|value| lease_parts(&value)).transpose()?;
                    let epoch = view.entry(LEASE_TABLE, document.as_str().as_bytes()).map_or(0, |entry| entry.aux);
                    let fence = match existing {
                        Some((expires, existing_holder)) if *now_ms < expires => {
                            if existing_holder != holder.as_str() {
                                return Err(DbError::Conflict("resource is leased by another holder".to_string()));
                            }
                            EpochFence { epoch }
                        }
                        Some(_) => EpochFence { epoch }.next(),
                        None => EpochFence::INITIAL,
                    };
                    let expires = (*now_ms).checked_add(*ttl_ms).ok_or(DbError::LimitExceeded("log lease expiry"))?;
                    Ok((vec![Event::set(LEASE_TABLE, document.as_str().as_bytes(), &lease_value(expires, holder.as_str())).with(0, fence.epoch)], fence))
                })?;
                done(DbIoResult::Fence(fence))
            }
            DbIoTask::LeaseRenew { document, holder, fence, now_ms, ttl_ms, .. } => {
                Self::commit::<()>(&store, |view| {
                    let value = view.read_all(LEASE_TABLE, document.as_str().as_bytes()).map_err(log_err)?.ok_or_else(|| DbError::NotFound("lease not found".to_string()))?;
                    let (expires, existing_holder) = lease_parts(&value)?;
                    let epoch = view.entry(LEASE_TABLE, document.as_str().as_bytes()).map_or(0, |entry| entry.aux);
                    if *now_ms >= expires {
                        return Err(DbError::Unavailable("lease expired".to_string()));
                    }
                    if existing_holder != holder.as_str() {
                        return Err(DbError::Unauthorized("lease holder mismatch".to_string()));
                    }
                    fence.check(EpochFence { epoch })?;
                    let expires = (*now_ms).checked_add(*ttl_ms).ok_or(DbError::LimitExceeded("log lease expiry"))?;
                    Ok((vec![Event::set(LEASE_TABLE, document.as_str().as_bytes(), &lease_value(expires, &existing_holder)).with(0, epoch)], ()))
                })?;
                done(DbIoResult::Unit)
            }
            DbIoTask::LeaseRelease { document, holder, fence, .. } => {
                Self::commit::<()>(&store, |view| {
                    let value = view.read_all(LEASE_TABLE, document.as_str().as_bytes()).map_err(log_err)?.ok_or_else(|| DbError::NotFound("lease not found".to_string()))?;
                    let (_, existing_holder) = lease_parts(&value)?;
                    if existing_holder != holder.as_str() {
                        return Err(DbError::Unauthorized("lease holder mismatch".to_string()));
                    }
                    fence.check(EpochFence { epoch: view.entry(LEASE_TABLE, document.as_str().as_bytes()).map_or(0, |entry| entry.aux) })?;
                    Ok((vec![Event::remove(LEASE_TABLE, document.as_str().as_bytes())], ()))
                })?;
                done(DbIoResult::Unit)
            }
            DbIoTask::LeaseGet { document, now_ms, .. } => {
                let found = store
                    .view(none, |view| Ok((view.read_all(LEASE_TABLE, document.as_str().as_bytes())?, view.entry(LEASE_TABLE, document.as_str().as_bytes()).map_or(0, |entry| entry.aux))))
                    .map_err(log_err)?;
                let lease = match found {
                    (Some(value), epoch) => match lease_parts(&value)? {
                        (expires, holder) if *now_ms < expires => Some(DbIoLeaseResult::new(document.clone(), DbIoText::try_from_str(&holder)?, EpochFence { epoch }, expires)),
                        _ => None,
                    },
                    _ => None,
                };
                done(DbIoResult::OptionalLease(lease))
            }
            DbIoTask::WalLength { .. }
            | DbIoTask::WalState { .. }
            | DbIoTask::WalList { .. }
            | DbIoTask::SnapshotLatest { .. }
            | DbIoTask::SnapshotList { .. }
            | DbIoTask::PayloadExists { .. }
            | DbIoTask::PayloadLength { .. }
            | DbIoTask::IndexList { .. }
            | DbIoTask::BackendOpen { .. }
            | DbIoTask::BackendClose { .. } => unreachable!("log query and control tasks are answered before the writer match"),
        }
    }

    fn close_operation_step(&self, operation: u64, _task: &DbIoTask) -> Result<bool, DbError> {
        if self.stages().remove(&operation).is_some() {
            return Ok(false);
        }
        let owner_slot = db_io_core::db_io_operation_owner_slot(operation).ok();
        for hash in owner_slot.map_or(&self.payload_hashes[..], |slot| std::slice::from_ref(&self.payload_hashes[slot])) {
            let mut hash = hash.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if hash.as_ref().is_some_and(|(owner, _)| *owner == operation) {
                hash.take();
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn close_backend_step(&mut self, _context: &mut std::task::Context<'_>) -> Result<bool, DbError> {
        {
            let mut owner = self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(table) = owner.as_deref_mut() {
                if table.close_step()? {
                    return Ok(false);
                }
                if !table.terminal_is_empty() {
                    return Err(DbError::Internal("log WAL writer table returned a false terminal witness".to_string()));
                }
                owner.take();
                return Ok(false);
            }
        }
        self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
        let cursor = self.backend_close_cursor.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        if cursor < self.payload_hashes.len() {
            self.payload_hashes[cursor].lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
            return Ok(false);
        }
        if cursor == self.payload_hashes.len() {
            self.stages().clear();
            self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
            return Ok(false);
        }
        if cursor == self.payload_hashes.len() + 1 {
            self.canonical_database.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
            return Ok(false);
        }
        self.backend_terminal.store(true, std::sync::atomic::Ordering::Release);
        Ok(true)
    }

    fn backend_terminal_is_empty(&self) -> bool {
        self.backend_terminal.load(std::sync::atomic::Ordering::Acquire)
            && self.payload_sources.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_empty()
            && self.writers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none()
            && self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none()
            && self.stages().is_empty()
            && self.canonical_database.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none()
            && self.payload_hashes.iter().all(|owner| owner.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none())
    }
}
//#endregion 🔖️Executor
