//! 📥️ Keeps one native file and a fresh program until the portable archive is verified.
use super::{native_file_open::{NativeOpenedFile, open_selected_file}, *};
use std::path::PathBuf;
use std::sync::{Arc, atomic::{AtomicU8, Ordering}};

impl OpeningState {
    pub fn start_native_archive_import(
        &mut self, program: ProgramBridgeEntry, app: String, source_instance: u32, folder: PathBuf, label: String,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() {
            return false;
        }
        let cancel = CancelToken::root_now();
        let progress = Arc::new(AtomicU8::new(1));
        let worker_cancel = cancel.clone();
        let worker_progress = progress.clone();
        let plugin_id = program.plugin_id.clone();
        let app_id = app.clone();
        let pending = ShellDetached::spawn(async move {
            let result = open_native_archive(program, app, source_instance, folder, &worker_cancel, worker_progress).await;
            if worker_cancel.is_cancelled_now() { return Ok(ShellDocumentOpenAnswer::NativeFile(None)); }
            result.map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating,
            plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

fn report(progress: &AtomicU8, from: u8, span: u8, done: u64, total: u64) {
    let fraction = u128::from(done.min(total)) * u128::from(span) / u128::from(total.max(1));
    progress.fetch_max(from + fraction as u8, Ordering::Release);
}

async fn open_native_archive(
    program: ProgramBridgeEntry, app: String, source_instance: u32, folder: PathBuf,
    cancel: &CancelToken, progress: Arc<AtomicU8>,
) -> Result<Option<NativeOpenedFile>, String> {
    let picked = ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(["semio-archive"], false)).await;
    let Some(path) = picked.into_iter().next() else { return Ok(None) };
    if cancel.is_cancelled_now() { return Ok(None); }
    let (source, _) = open_selected_file(&path, u64::MAX)?;
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
    let instance = program.create_app(&app).await.map_err(|error| error.to_string())?;
    let mut opened = NativeOpenedFile::kept(program, name, source_instance, instance, String::new(), folder);
    let storage = Arc::new(store_sync::sync::FolderEventLogStorage::new(opened.folder.clone()));
    let canonical = progress.clone();
    let closure = progress.clone();
    opened.program.load_native_archive_file(instance, source, storage.clone(), cancel,
        move |done, total| report(&canonical, 1, 21, done, total),
        Arc::new(move |step| match step {
            store_sync::sync::BlobClosureImportProgress::Verifying { done, total } => report(&closure, 22, 27, done, total),
            store_sync::sync::BlobClosureImportProgress::Persisting { done, total } => report(&closure, 49, 27, done, total),
        }),
        |status| report(&progress, 76, 20, status.completed, status.total),
    ).await.map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() { return Ok(None); }
    let owner = opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    let document = owner.parent_document_id.as_deref().ok_or("archive-file.no-document-identity")?;
    let schema = opened.program.manifest.apps.iter().find(|candidate| candidate.id == app)
        .map(|candidate| candidate.io.artifact_schema.as_str()).ok_or("archive-file.document-schema-unavailable")?;
    let archive = opened.program.read_app_document_archive(instance).await.map_err(|error| error.to_string())?;
    let bytes = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner {
        return Ok(None);
    }
    storage.create_archive_if_absent(document, schema, &bytes).await.map_err(|error| error.to_string())?;
    if !storage.archive_matches(document, &bytes, || cancel.is_cancelled_now()).map_err(|error| error.to_string())? {
        return Err("archive-file.readback-mismatch".into());
    }
    if cancel.is_cancelled_now() { return Ok(None); }
    opened.document_id = document.to_owned();
    progress.store(101, Ordering::Release);
    Ok(Some(opened))
}
