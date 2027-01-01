//! 💾 Owns one detached native Save, its progress and local cancellation.
use super::*;
use semio_renderer_wgpu_program_bridge::{NativeDownloadSink, NativeMediaDeclaration, NativeSaveOutcome, ProgramMediaPlaybackResource};
use semio_renderer_wgpu_shell_prefs::ActiveSession;
use std::{future::Future, path::PathBuf, sync::{Arc, atomic::{AtomicU64, Ordering}}};

pub struct NativeMediaSaveTask {
    pub id: u64,
    pub file: String,
    pub plugin_id: String,
    app: String,
    instance: u32,
    package: Option<String>,
    component: Option<String>,
    natural_save: bool,
    pub cancel: CancelToken,
    progress: Arc<AtomicU64>,
    observed: u64,
    answer: ShellDetached<Result<NativeSaveOutcome, String>>,
}

impl Drop for NativeMediaSaveTask {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

impl NativeMediaSaveTask {
    pub fn completed(&self) -> u64 { self.progress.load(Ordering::Acquire) }
}

async fn ensure_save_history_inactive(program: &ProgramBridgeEntry, instance: u32, natural_save: bool) -> Result<(), String> {
    if natural_save && program.read_history(instance).await.map_err(|error| error.to_string())?.time_travel.is_some() {
        return Err("timeTravel.frozen".into());
    }
    Ok(())
}

impl OpeningState {
    pub fn start_media_save(
        &mut self, program: ProgramBridgeEntry, app: String, instance: u32, declaration: NativeMediaDeclaration, natural_save: bool,
        selection: Option<ProgramMediaPlaybackResource>,
    ) -> bool {
        let filename = declaration.filename().to_owned();
        let extension = declaration.extension().unwrap_or("dat").to_owned();
        self.start_native_save(program, app, instance, (filename, extension), natural_save, move |program, owner, path, cancel, progress| async move {
            let cancelled = || cancel.is_cancelled_now();
            let progress = |done| progress.store(done, Ordering::Release);
            if let Some(selection) = selection {
                program.save_selected_native_media(&owner, &declaration, &selection, &path, cancelled, progress).await
            } else {
                program.save_native_media(&owner, &declaration, &path, cancelled, progress).await
            }
        })
    }

    /// 📦️ Saves the exact document and its retained byte files under the same cancellable shell transfer.
    pub fn start_archive_save(&mut self, program: ProgramBridgeEntry, app: String, instance: u32) -> bool {
        let owner_app = app.clone();
        self.start_native_save(program, app, instance, ("document.semio-archive".into(), "semio-archive".into()), false,
            move |program, owner, path, cancel, progress| save_portable_document(program, owner_app, owner, path, cancel, progress))
    }

    fn start_native_save<F, Work>(
        &mut self, program: ProgramBridgeEntry, app: String, instance: u32, (file, extension): (String, String), natural_save: bool, save: F,
    ) -> bool
    where
        F: FnOnce(ProgramBridgeEntry, protocol::AppDocumentIdentity, PathBuf, CancelToken, Arc<AtomicU64>) -> Work + Send + 'static,
        Work: Future<Output = Result<NativeSaveOutcome, String>> + Send + 'static,
    {
        if self.native_media_save.is_some() { return false; }
        let id = self.import_transfer_next;
        self.import_transfer_next = id.wrapping_add(1).max(1);
        let (plugin_id, package, component) = (program.plugin_id.clone(), program.package_id.clone(), program.component_sha256.clone());
        let cancel = CancelToken::root_now();
        let progress = Arc::new(AtomicU64::new(0));
        let worker_cancel = cancel.clone();
        let worker_progress = Arc::clone(&progress);
        let filename = file.clone();
        let answer = ShellDetached::spawn_io_waking(async move {
            if worker_cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            ensure_save_history_inactive(&program, instance, natural_save).await?;
            let owner = program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
            if owner.parent_document_id.is_none() { return Err("save.requires-attached-document".into()); }
            if worker_cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            let request = ui_host::NativeFileDialogRequest::save(&filename, [extension]);
            let Some(path) = ui_host::select_native_paths(request).await.into_iter().next() else {
                return Ok(NativeSaveOutcome::Cancelled);
            };
            if worker_cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            ensure_save_history_inactive(&program, instance, natural_save).await?;
            save(program, owner, path, worker_cancel, worker_progress).await
        });
        self.native_media_save = Some(NativeMediaSaveTask { id, file, plugin_id, app, instance, package, component, natural_save,
            cancel, progress, observed: 0, answer });
        true
    }

    /// ⏱️ Keeps progress and cancellation with the original mounted session until settlement.
    pub fn poll_media_save(
        &mut self, docs: &DocumentState, plugins: &PluginState, primary_history_active: bool,
    ) -> (bool, Option<(String, Result<NativeSaveOutcome, String>)>) {
        let Some(task) = self.native_media_save.as_mut() else { return (false, None); };
        let owns = |session: &ActiveSession| session.plugin_id == task.plugin_id && session.app.id == task.app && session.instance_id == task.instance;
        let mounted = docs.session.iter().chain(docs.spawned_session.iter()).any(owns);
        let unchanged = plugins.plugins.iter().any(|plugin| plugin.plugin_id == task.plugin_id &&
            plugin.package_id == task.package && plugin.component_sha256 == task.component);
        let history_active = task.natural_save && primary_history_active && docs.session.as_ref().is_some_and(owns);
        if !mounted || !unchanged || history_active { task.cancel.cancel_now(); }
        if let Some(answer) = task.answer.take() {
            let task = self.native_media_save.take().expect("settled native Save");
            return (true, Some((task.file.clone(), answer)));
        }
        let now = task.completed();
        let changed = task.observed != now;
        task.observed = now;
        (changed, None)
    }

    pub fn cancel_media_save(&self, id: u64) -> bool {
        let Some(task) = self.native_media_save.as_ref().filter(|owner| owner.id == id) else { return false; };
        task.cancel.cancel_now();
        true
    }
}


async fn save_portable_document(
    program: ProgramBridgeEntry, app: String, owner: protocol::AppDocumentIdentity, destination: PathBuf,
    cancel: CancelToken, progress: Arc<AtomicU64>,
) -> Result<NativeSaveOutcome, String> {
    let instance = owner.app_instance_id;
    let archive = program.read_app_document_archive(instance).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    let archive = archive.map_err(|error| error.to_string())?;
    let references = crate::native_archive_roots::read_archive_roots(&program, &app, &owner, &archive, &cancel).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    let references = references?;
    let canonical = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
    let size = canonical.len() as u64;
    let mut sink = if references.is_empty() {
        NativeDownloadSink::create(&destination, size)
    } else {
        let maximum = size + 16 + 4 * references.len() as u64 + 2 * crate::native_archive_roots::MAX_ARCHIVE_CONTENT_BYTES;
        NativeDownloadSink::create_bounded(&destination, maximum)
    }.map_err(|error| error.to_string())?;
    if references.is_empty() {
        for page in canonical.chunks(65_536) {
            if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            sink.write_page(page).map_err(|error| error.to_string())?;
            progress.fetch_add(page.len() as u64, Ordering::Release);
        }
    } else {
        let result = protocol::os_spr::portable::write_portable_archive(
            &mut sink, &canonical, &references,
            &mut |hash| semio_framework_blob_folder::guest_read_bounded(&hash).map(Some).map_err(|error| std::io::Error::other(error.to_string())),
            &|| cancel.is_cancelled_now(), &mut |_, bytes| progress.store(size + bytes, Ordering::Release),
        );
        if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
        result.map_err(|error| error.to_string())?;
    }
    let prepared = sink.prepare().map_err(|error| error.to_string())?;
    let current = program.read_app_document_identity(instance).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    if current.map_err(|error| error.to_string())? != owner { return Err("archive-file.owner-changed".into()); }
    prepared.commit().map_err(|error| error.to_string())?;
    Ok(NativeSaveOutcome::Delivered)
}
