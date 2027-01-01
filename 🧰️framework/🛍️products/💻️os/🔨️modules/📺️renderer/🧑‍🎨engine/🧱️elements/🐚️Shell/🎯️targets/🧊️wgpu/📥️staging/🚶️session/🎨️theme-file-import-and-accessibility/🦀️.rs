//! 🚶️ `shell-session` staging of `theme-file-import-and-accessibility`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

#[path="🧵️segmented-download/🦀️.rs"]
pub(super) mod segmented_download;

/// ⬇️ Browser half of the wgpu shell's export door. `encoding` used to be ignored here, so a binary
/// export reached the user as its own base64 TEXT under a binary file name — the same defect React's
/// shell carried. The bytes come from `kernel::media_export_bytes`, the ONE contract both renderers
/// answer to (`🎠️kernel/🧫️fixtures/⬇️media-export-encoding/🔣️.json`).
///
/// ⬇️ The bytes are decided HERE, by the kernel contract both renderers answer to; only the
/// presentation crosses to the page.
#[cfg(target_arch = "wasm32")]
pub fn download_media_export(filename: &str, mime_type: &str, data: &str, encoding: Option<&str>) {
    let bytes = match semio_framework::kernel::media_export_bytes(data, encoding) {
        Ok(bytes) => bytes,
        Err(error) => {
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!("[TRACE] wgpu-shell download {filename} refused: {error}")));
            return;
        }
    };
    let (filename, mime_type) = (filename.to_string(), mime_type.to_string());
    semio_renderer_wgpu_host_base::spawn_app_task(async move {
        let length = bytes.len();
        match present_media_export_bytes(filename.clone(), mime_type, bytes).await {
            Ok(true) => debug_log(&format!("[TRACE] wgpu-shell download presented name={filename} bytes={length}")),
            Ok(false) => {}
            Err(error) => debug_log(&format!("[TRACE] wgpu-shell download {filename} not presented: {error}")),
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
pub fn download_media_export(filename: &str, mime_type: &str, data: &str, encoding: Option<&str>) {
    let (filename, mime_type, data, encoding) = (filename.to_string(), mime_type.to_string(), data.to_string(), encoding.map(str::to_string));
    ShellPoolFuture::spawn(semio_renderer_wgpu_host_base::renderer_worker_pool(), Lane::Io, async move {
        download_media_export_worker(&filename, &mime_type, &data, encoding.as_deref()).await;
    });
}

#[cfg(not(target_arch = "wasm32"))]
async fn download_media_export_worker(filename: &str, mime_type: &str, data: &str, encoding: Option<&str>) {
    let bytes = match semio_framework::kernel::media_export_bytes(data, encoding) {
        Ok(bytes) => bytes,
        Err(error) => {
            debug_log(&format!("[TRACE] wgpu-shell download {filename} refused: {error}"));
            return;
        }
    };
    if let Err(error) = present_media_export_bytes(filename.to_string(), mime_type.to_string(), bytes).await {
        debug_log(&format!("[TRACE] wgpu-shell download {filename} not presented: {error}"));
    }
}

/// 📦️ Presents accepted bytes without a base64 roundtrip; false means the user cancelled.
#[cfg(target_arch = "wasm32")]
pub async fn present_media_export_bytes(filename: String, mime_type: String, bytes: Vec<u8>) -> Result<bool, String> {
    present_media_export_bytes_cancellable(filename, mime_type, bytes, CancelToken::root_now()).await
}

/// 💾️ Writes accepted bytes only after the native save dialog returns a destination.
#[cfg(not(target_arch = "wasm32"))]
pub async fn present_media_export_bytes(filename: String, mime_type: String, bytes: Vec<u8>) -> Result<bool, String> {
    present_media_export_bytes_cancellable(filename, mime_type, bytes, CancelToken::root_now()).await
}

//#region 📤️FileOpenImport
/// 📥️ The verb an app declares to free an import a host stopped part-way (remodel's `importAbort {reason?}`) — React's
/// `IMPORT_ABORT_ACTION_ID`: sent without a reason, a person's cancel, once a cancelled import handed the guest a chunk.
pub const IMPORT_ABORT_ACTION_ID: &str = "importAbort";

/// 🛑️ The captured owner of a cancelled import's outstanding staging cleanup.
pub struct ImportTransferCancellation {
    pub file: String,
    pub staging: Option<(ActionDescriptor, (String, u32))>,
}

impl<'ctx> SessionCtx<'ctx> {
    /// 🛑️ Arms the app's own abort only for a transfer that reached that guest.
    pub fn abort_import_guest(&mut self, transfer: &semio_renderer_wgpu_shell_doc_open::ImportTransfer) {
        if let Some(sequence) = &transfer.pick_sequence {
            if !self.opening.pick_schedule.retire(&transfer.owner, sequence) { return; }
        } else if transfer.guest_delivered == 0 { return; }
        let args = transfer.pick_sequence.as_deref().map(|sequence| semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)).or_else(|| semio_renderer_wgpu_host_base::action_args_json!({}));
        let abort = ActionDescriptor { controller_id: transfer.controller_id.clone(), action: IMPORT_ABORT_ACTION_ID.into(), args };
        let declares_abort = self.docs.action_session_for_owner(&abort, self.plugins, Some((&transfer.owner.0, transfer.owner.1)))
            .is_some_and(|session| session.app.actions.iter().any(|action| action.id == IMPORT_ABORT_ACTION_ID));
        if declares_abort { self.settle.deferred_actions.push_owned(abort, transfer.owner.clone()); }
    }

    /// 🏁️ Settles a whole-file receipt and leaves failed transfers for a scoped abort.
    pub fn settle_pick_file(&mut self, owner: &(String, u32), sequence: &str, success: bool) {
        let Some(transfer) = self.opening.import_transfers.iter_mut().find(|transfer| &transfer.owner == owner && transfer.pick_sequence.as_deref() == Some(sequence)) else { return };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(catalog) = &mut transfer.native_catalog { catalog.note_terminal(success); }
        if success {
            transfer.guest_delivered += 1;
            transfer.staging = None;
        } else {
            transfer.cancel_requested = true;
            transfer.chunks.clear();
        }
    }

    /// 🧹️ Drops quarantined transfers and queues best-effort staging cleanup.
    pub fn discard_pick_transfers(&mut self, owner: &(String, u32)) {
        let mut index = 0;
        while index < self.opening.import_transfers.len() {
            if &self.opening.import_transfers[index].owner != owner { index += 1; continue; }
            if let Some(transfer) = self.opening.import_transfers.remove(index) {
                if let Some((action, owner)) = transfer.staging_control(false) { self.settle.deferred_actions.push_owned(action, owner); }
            }
        }
    }

    /// 🛑️ A person's Cancel of one import: its chunks are dropped, an import that already handed the guest a chunk arms the
    /// app's `importAbort` when the app declares it, and the person is told — React's `importOpenedFilesV1` cancel.
    pub fn cancel_import_transfer(&mut self, id: u64) -> Option<ImportTransferCancellation> {
        let index = self.opening.import_transfers.iter().position(|transfer| transfer.id == id)?;
        if self.opening.import_transfers[index].pick_sequence.is_some() {
            let transfer = self.opening.import_transfers.get_mut(index)?;
            if transfer.cancel_requested { return None; }
            transfer.cancel_requested = true;
            transfer.chunks.clear();
            let owner = transfer.owner.clone();
            let file = transfer.first_file.clone();
            let controller_id = transfer.controller_id.clone();
            if let Some((operation, generation, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File)) = transfer.pick_sequence.as_deref().and_then(|sequence| self.opening.pick_schedule.pending(&owner, sequence)) {
                let args = semio_framework::DslValue::Object(vec![("operationId".into(), semio_framework::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework::DslValue::String(format!("{generation:016x}")))]);
                let action = ActionDescriptor { controller_id, action: "cancelTypedOperation".into(), args: Some(args) };
                self.settle.deferred_actions.push_owned(action, owner);
            }
            return Some(ImportTransferCancellation { file, staging: None });
        }
        let transfer = self.opening.import_transfers.remove(index)?;
        let staging = transfer.staging_control(false);
        self.abort_import_guest(&transfer);
        if staging.is_none() {
            let text = import_transfer_notice("import-cancelled", &transfer.first_file, None, self.prefs.active_locale());
            self.chrome.show_transient_notice(text, semio_framework::Severity::Info, Some("shell.documentTransfer.import-cancelled"));
        }
        Some(ImportTransferCancellation { file: transfer.first_file, staging })
    }
}

//#endregion 📤️FileOpenImport

