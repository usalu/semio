//! 📦 Stages a picked document archive in a fresh program instance.
use super::*;
use semio_renderer_wgpu_program_bridge::ProgramFault;
use std::sync::{Arc, atomic::{AtomicU8, Ordering}};

/// 📦 A loaded archive instance destroyed unless publication takes ownership.
pub struct ArchiveOpened {
    pub program: ProgramBridgeEntry,
    pub app: AppDefinition,
    pub source_instance: u32,
    pub instance: u32,
    published: bool,
}

impl ArchiveOpened {
    pub fn publish(mut self) { self.published = true; }
}

impl Drop for ArchiveOpened {
    fn drop(&mut self) { if !self.published { self.program.destroy_app(self.instance); } }
}

impl OpeningState {
    /// 📥 Starts one cancellable bounded archive read and fresh-instance load.
    pub fn start_archive_import(&mut self, program: ProgramBridgeEntry, app: AppDefinition, source_instance: u32, label: String) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) { return false; }
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let (plugin_id, app_id) = (program.plugin_id.clone(), app.id.clone());
        let pending = ShellDetached::spawn(async move {
            open_archive(program, app, source_instance, worker_cancel, worker_progress).await.map(ShellDocumentOpenAnswer::ArchiveFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

#[cfg(target_arch = "wasm32")]
async fn picked_archive(cancel: &CancelToken, progress: &AtomicU8) -> Result<Option<Vec<u8>>, String> {
    let answer = host_io_call(&serde_json::json!({"op":"request-picked-file", "accept":".semio-archive,application/vnd.semio.document-archive"}).to_string(), None).await?;
    let Some(file) = serde_json::from_str::<Option<BrowserPickedFile>>(&answer).map_err(|error| error.to_string())? else { return Ok(None); };
    let result = async {
        if file.size == 0 || file.size > protocol::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64 { return Err("archive-file.inadmissible-extent".into()); }
        let mut bytes = Vec::with_capacity(file.size as usize);
        while (bytes.len() as u64) < file.size {
            if cancel.is_cancelled_now() { return Ok(None); }
            let start = bytes.len() as u64;
            let end = (start + 256 * 1024).min(file.size);
            bytes.extend_from_slice(&browser_file_open::read_picked_range(file.token, start, end).await?);
            progress.store((bytes.len() as u64 * 100 / file.size) as u8 + 1, Ordering::Release);
            semio_framework_async::yield_once().await;
        }
        Ok(Some(bytes))
    }.await;
    browser_file_open::release_browser_picked_file(file.token).await;
    result
}

#[cfg(not(target_arch = "wasm32"))]
async fn picked_archive(cancel: &CancelToken, progress: &AtomicU8) -> Result<Option<Vec<u8>>, String> {
    let Some(path) = ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(["semio-archive"], false)).await.into_iter().next() else { return Ok(None); };
    let bytes = native_file_open::read_selected_file(&path, protocol::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES, || cancel.is_cancelled_now()).await?;
    if bytes.is_some() { progress.store(101, Ordering::Release); }
    Ok(bytes)
}

async fn open_archive(program: ProgramBridgeEntry, app: AppDefinition, source_instance: u32, cancel: CancelToken, progress: Arc<AtomicU8>) -> Result<Option<ArchiveOpened>, String> {
    let Some(bytes) = picked_archive(&cancel, &progress).await? else { return Ok(None); };
    if cancel.is_cancelled_now() { return Ok(None); }
    let archive = protocol::os_spr::decode_document_archive_bytes(&bytes).await.map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() { return Ok(None); }
    let instance = program.create_app(&app.id).await.map_err(|error| error.to_string())?;
    let opened = ArchiveOpened { program, app, source_instance, instance, published: false };
    if cancel.is_cancelled_now() { return Ok(None); }
    opened.program.load_app_document_archive(instance, &archive).await.map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() { return Ok(None); }
    Ok(Some(opened))
}
