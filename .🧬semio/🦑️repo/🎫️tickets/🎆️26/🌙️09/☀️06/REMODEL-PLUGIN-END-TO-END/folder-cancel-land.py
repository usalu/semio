from pathlib import Path
root=Path.cwd()
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
def change(path, old, new):
    p=base/path;s=p.read_text()
    if s.count(old)!=1: raise RuntimeError(f'{path}: expected one occurrence, got {s.count(old)}')
    p.write_text(s.replace(old,new,1))
doc=Path('🗃️document/🗄️document-archive-load/🦀️.rs')
change(doc,'''pub enum ActiveDocumentArchiveLoadState {
    Pending,
    Running,
    Ready,
    Cancelled,
    Fault,
}''','''pub enum ActiveDocumentArchiveLoadState {
    Pending,
    Running,
    Ready,
    Cancelled,
    Fault,
}

/// 🛑️ The exact action permitted to a folder-owned archive cancellation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderArchiveCancelDecision { Closed, Refused, Request, Retire }

/// 🧭️ Distinguishes absent, foreign, committed and cancellable original folder operations.
pub fn folder_archive_cancel_decision(folder_origin: bool, state: Option<ActiveDocumentArchiveLoadState>, target: Option<ActiveDocumentArchiveLoadState>, committed: bool) -> FolderArchiveCancelDecision {
    use ActiveDocumentArchiveLoadState as State;
    use FolderArchiveCancelDecision as Decision;
    let Some(state) = state else { return Decision::Closed };
    if !folder_origin || committed || matches!(state, State::Ready | State::Fault) { return Decision::Refused; }
    match (state, target) {
        (State::Cancelled, _) | (_, Some(State::Cancelled)) => Decision::Retire,
        (_, Some(_)) => Decision::Refused,
        (State::Pending | State::Running, None) => Decision::Request,
        _ => Decision::Refused,
    }
}''')
change(doc,'    pub intent: ArchiveLoadIntent,\n    pub copy_root:', '    pub intent: ArchiveLoadIntent,\n    pub folder_origin: bool,\n    pub copy_root:')
change(doc,'            intent: ArchiveLoadIntent::Restore,\n            copy_root:', '            intent: ArchiveLoadIntent::Restore,\n            folder_origin: false,\n            copy_root:')
change(doc,'        load.paged_parent = Some(super::paged_parent::PagedArchiveParent::new(pages, identity));','        load.paged_parent = Some(super::paged_parent::PagedArchiveParent::new(pages, identity));\n        load.folder_origin = true;')
change(Path('🗃️document/🦀️.rs'),'pub use document_archive_load::{ArchiveCopyRoot,','pub use document_archive_load::{folder_archive_cancel_decision, FolderArchiveCancelDecision, ArchiveCopyRoot,')
app=Path('⚛️reactor/🔌️app/🦀️.rs')
change(app,'''    /// 📄️ Transfers the decoded command's original parent pages with its recursive member roster.''','''    /// 🛑️ Cancels and retires only an original folder-owned archive operation.
    fn cancel_paged_folder_archive_load(&mut self, _operation: u64, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, semio_framework_job::OriginalTurnFailure> {
        Ok(protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply::Refused)
    }

    /// 📄️ Transfers the decoded command's original parent pages with its recursive member roster.''')
impl=Path('🧵️instance/🔌️plugin-app-impl/🦀️.rs')
change(impl,'''    fn begin_command_document_archive_load(&mut self,operation:u64,''','''    fn cancel_paged_folder_archive_load(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, OriginalTurnFailure> {
        use protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply as Reply;
        use semio_plugin_document_media::{folder_archive_cancel_decision, FolderArchiveCancelDecision as Decision};
        let active = self.ingest.document_archive_loads.get(operation);
        let committed = active.and_then(|load| load.replacement).and_then(|handle| self.ingest.store_replacement_jobs.get(handle.operation.0).filter(|job| job.operation == handle.operation && job.generation == handle.generation)).is_some_and(|job| job.committed);
        match folder_archive_cancel_decision(active.is_some_and(|load| load.folder_origin), active.map(|load| load.state), active.and_then(|load| load.terminal_target), committed) {
            Decision::Closed => Ok(Reply::Closed),
            Decision::Refused => Ok(Reply::Refused),
            Decision::Request => {
                let copied_bytes = std::mem::size_of::<Option<semio_plugin_document_media::ActiveDocumentArchiveLoadState>>();
                let demand = RetirementDemand { copy_bytes: copied_bytes, depth: 1, ..Default::default() };
                original_lifecycle_step(cx, cx.retained_grant(), demand, |_, _| {
                    let requested = self.ingest.request_document_archive_cancel(operation);
                    let progress = if requested { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } } else { RetainedCloneProgress::default() };
                    Ok((PluginLifecycleStep::Progress(progress), false))
                })?;
                Ok(Reply::Pending)
            }
            Decision::Retire => Ok(if self.retire_abandoned_document_archive_load(operation, cx)? { Reply::Closed } else { Reply::Pending }),
        }
    }

    fn begin_command_document_archive_load(&mut self,operation:u64,''')
original=Path('🧵️instance/🧱️construction/📦️original/🦀️.rs')
change(original,' fn retire_abandoned_document_archive_load(&mut self,operation:u64,cx:&mut StepContext', ' fn cancel_paged_folder_archive_load(&mut self,operation:u64,cx:&mut StepContext<\'_>)->Result<semio_os_kernel::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply,semio_framework_job::OriginalTurnFailure>{self.original.as_deref_mut().map_or(Ok(semio_os_kernel::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply::Refused),|app|PluginApp::cancel_paged_folder_archive_load(app,operation,cx))}\n fn retire_abandoned_document_archive_load(&mut self,operation:u64,cx:&mut StepContext')
life=Path('⚛️reactor/🚪️lifetime/📥️folder-load.rs')
change(life,'''        submit: impl FnOnce(u64, &mut Option<VerifiedDocumentArchiveParent>, &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>,''','''        mut recipient: impl FnMut(u64, &mut Option<VerifiedDocumentArchiveParent>, bool, &mut StepContext<'_>) -> Result<Reply, OriginalTurnFailure>,''')
change(life,'''        let Some(intake) = self.intake.as_mut() else {
            return Ok(if matches!(request.action, Action::Cancel) { Reply::Closed } else { Reply::Refused });
        };''','''        let Some(intake) = self.intake.as_mut() else {
            if matches!(request.action, Action::Cancel) {
                let operation = request.key.operation().ok_or_else(|| ValueError::invariant("folder archive lost its admitted operation"))?;
                return recipient(operation, &mut None, true, cx);
            }
            return Ok(Reply::Refused);
        };''')
change(life,'''                    if !submit(operation, &mut intake.verified, cx)? { return Ok(Reply::Pending); }''','''                    if recipient(operation, &mut intake.verified, false, cx)? != Reply::Submitted { return Ok(Reply::Pending); }''')
change(life,'''            Action::Cancel => if self.cancel(cx)? { Ok(Reply::Closed) } else { Ok(Reply::Pending) },''','''            Action::Cancel => {
                if intake.submitted {
                    let operation = intake.key.operation().ok_or_else(|| ValueError::invariant("folder archive lost its admitted operation"))?;
                    match recipient(operation, &mut intake.verified, true, cx)? {
                        Reply::Closed => {}
                        reply => return Ok(reply),
                    }
                }
                if self.cancel(cx)? { Ok(Reply::Closed) } else { Ok(Reply::Pending) }
            },''')
ops=Path('⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️folder-load.rs')
change(ops,'''            slot.folder_archive.turn(slot.cell.lifetime(), request, target, witness, |operation, verified, cx| {
                app.begin_paged_document_archive_load(operation, verified, cx)
            }, cx)''','''            slot.folder_archive.turn(slot.cell.lifetime(), request, target, witness, |operation, verified, cancel, cx| {
                if cancel { app.cancel_paged_folder_archive_load(operation, cx) }
                else { Ok(if app.begin_paged_document_archive_load(operation, verified, cx)? { FolderArchiveLoadReply::Submitted } else { FolderArchiveLoadReply::Pending }) }
            }, cx)''')
print('folder cancellation source changes applied')
