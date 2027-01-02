//! 📂️ `shell-doc-open` staging of `theme-file-import-and-accessibility`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📦️native-catalog.rs"]
mod native_catalog;
#[cfg(not(target_arch = "wasm32"))]
pub use native_catalog::NativeCatalogTransfer;
#[cfg(not(target_arch = "wasm32"))]
#[path = "💾️save.rs"]
mod native_media_save;
#[cfg(not(target_arch = "wasm32"))]
pub use native_media_save::NativeMediaSaveTask;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🎞️original-picker.rs"]
mod native_original_media;
#[cfg(not(target_arch = "wasm32"))]
pub use native_original_media::{NativeOriginalMediaPoll, NativeOriginalMediaTask};
#[cfg(not(target_arch = "wasm32"))]
#[path = "📂️open.rs"]
mod native_file_open;
#[cfg(not(target_arch = "wasm32"))]
pub use native_file_open::{native_local_documents, native_natural_open_extension_accepted, NativeMediaArtifactTarget, NativeOpenedFile};
#[path = "🗂️kept-open.rs"]
mod kept_file_open;
pub use kept_file_open::KeptFileRequest;
#[cfg(not(target_arch = "wasm32"))]
pub use kept_file_open::{KeptFileContinuation, NativeKeptArchive, kept_file_continuation_is_current};
pub use semio_renderer_wgpu_picked_file_routing::{browser_natural_format, route_browser_file, BrowserCatalog, BrowserOpenRouting, BrowserPickedFile, RangeCache};
#[cfg(target_arch = "wasm32")]
#[path = "🌐️open.rs"]
mod browser_file_open;
#[cfg(target_arch = "wasm32")]
pub(crate) use browser_file_open::read_picked_range;
#[cfg(target_arch = "wasm32")]
pub use browser_file_open::{admit_local_catalog_document, retire_local_catalog_document, browser_catalog, local_document_folder_uri, release_browser_picked_file, BrowserOpenedFile};

pub use semio_renderer_wgpu_shell_surfaces::{
    byte_limit_text, file_open_import_actions, icon_import_value, import_transfer_notice,
    parse_file_open_answer, picked_file_refusal_code, picked_file_refusal_text,
    post_agent_credential_install, present_media_export_bytes_cancellable, request_file_open,
    request_file_open_answer, save_text_file, write_clipboard_text,
};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_shell_surfaces::{read_file_open_answer, read_file_open_answer_guarded, read_picked_file, read_picked_file_guarded};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use semio_renderer_wgpu_shell_surfaces::native_pick_paths;
#[cfg(target_arch = "wasm32")]
pub use semio_renderer_wgpu_shell_surfaces::{open_external_link_in_page, read_dropped_file_answer, request_file_open_answer_with_vector, select_held_files};

//#region 📤️FileOpenImport
/// 🛑️ The shell verb a Task Manager row's Cancel sends (`{transfer}` on the `framework` controller).
pub const IMPORT_TRANSFER_CANCEL_ACTION: &str = "cancelImportTransfer";

fn next_import_staging_issuer() -> Option<u64> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |current| current.checked_add(1)).ok()
}

/// 🎞️ What one transfer moves into the guest: a picked document's chunks, or the frames one decoded video yields
/// (`RequestMediaFrames`: one `frameAction` per sampled frame, then its `doneAction` — or its one `fallbackAction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferLane {
    DocumentImport,
    VideoFrames,
}

impl TransferLane {
    /// 🏷️ The lane a Task Manager row names.
    pub fn label(self, de: bool) -> &'static str {
        match self {
            Self::DocumentImport => shell_chrome_string("taskManager.documentImport", de),
            Self::VideoFrames => shell_chrome_string("taskManager.videoFrames", de),
        }
    }
}

/// 📥️ One transfer moving into the session's program, dispatch by dispatch — React's `importOpenedFilesV1` task: the
/// Task Manager lists it with its progress and a Cancel, and a cancelled transfer that already handed the guest a chunk or a
/// frame is freed by the app's `importAbort`, so its open import transaction leaves zero trace.
#[derive(Clone, Debug)]
pub struct ImportTransfer {
    pub id: u64,
    pub file: String,
    pub first_file: String,
    pub owner: (String, u32),
    pub controller_id: String,
    pub lane: TransferLane,
    pub chunks: VecDeque<ActionDescriptor>,
    pub delivered: usize,
    pub total: usize,
    pub guest_delivered: usize,
    pub staging: Option<(String, String)>,
    pub pick_sequence: Option<String>,
    pub cancel_requested: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_catalog: Option<NativeCatalogTransfer>,
}

impl ImportTransfer {
    /// 🛑️ Addresses this transfer's exact current staging reservation.
    pub fn staging_control(&self, begin: bool) -> Option<(ActionDescriptor, (String, u32))> {
        let (run, action) = self.staging.as_ref()?;
        Some((ActionDescriptor { controller_id: self.controller_id.clone(), action: if begin { semio_framework::kernel::BEGIN_FILE_IMPORT_STAGING_ACTION_ID } else { semio_framework::kernel::CANCEL_FILE_IMPORT_STAGING_ACTION_ID }.into(), args: Some(semio_framework::DslValue::Object(vec![("importRun".into(), semio_framework::DslValue::String(run.clone())), ("importAction".into(), semio_framework::DslValue::String(action.clone()))])) }, self.owner.clone()))
    }
}

impl OpeningState {
    /// 📥️ Starts a picked-file import as an [`ImportTransfer`] the drain steps; an empty pick starts nothing. `true` when one
    /// started or a refusal was told to the person.
    pub fn begin_import_transfer(&mut self, picked: PickedImport, reserved_task: Option<u64>, chrome: &mut ChromeState, locale: Locale) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        let native_catalog = picked.native_catalog;
        let PickedImport { owner, controller_id, import_action, opened, args, multiple, refusal, .. } = picked;
        if let Some(FileOpenRefusal { notice, file, maximum_bytes }) = refusal {
            debug_log(&format!("[TRACE] wgpu-shell file open refused: {notice} file={file}"));
            chrome.show_transient_notice(import_transfer_notice(notice, &file, maximum_bytes, locale), semio_framework::Severity::Error, Some(&format!("shell.documentTransfer.{notice}")));
            return true;
        }
        let Some(first_file) = opened.first().map(|file| file.name.clone()) else { return false };
        let file = opened.iter().map(|file| file.name.as_str()).collect::<Vec<_>>().join(", ");
        let chunks: VecDeque<ActionDescriptor> = file_open_import_actions(&controller_id, &import_action, opened, multiple, args.as_ref()).into();
        debug_log(&format!("[TRACE] wgpu-shell import {import_action} file={file} chunks={}", chunks.len()));
        let queued = self.queue_transfer(TransferLane::DocumentImport, file, first_file, controller_id, chunks, owner, reserved_task);
        #[cfg(not(target_arch = "wasm32"))]
        if queued {
            if let Some(transfer) = self.import_transfers.back_mut() { transfer.native_catalog = native_catalog.map(NativeCatalogTransfer::new); }
        }
        queued
    }

    /// 🎞️ Starts the frame dispatches of one decoded video as an [`ImportTransfer`] on the [`TransferLane::VideoFrames`]
    /// lane — the host cancel `RequestMediaFrames` lacked: listed with its progress and a Cancel, stepped within the same
    /// turn budget as an import, and a cancelled stream that already handed the guest a frame is freed by the app's
    /// `importAbort`, so its open import transaction (design §15) leaves zero trace. An empty answer starts nothing.
    pub fn begin_media_frames_transfer(&mut self, controller_id: String, frames: Vec<ActionDescriptor>, owner: (String, u32)) -> bool {
        let Some(file) = frames.first().map(|frame| frame.args.as_ref().and_then(|args| args.get("name")).and_then(semio_framework::DslValue::as_str).unwrap_or("video").to_string()) else { return false };
        self.queue_transfer(TransferLane::VideoFrames, file.clone(), file, controller_id, frames.into(), owner, None)
    }

    fn queue_transfer(&mut self, lane: TransferLane, file: String, first_file: String, controller_id: String, mut chunks: VecDeque<ActionDescriptor>, owner: (String, u32), reserved_task: Option<u64>) -> bool {
        let pick_sequence = self.pick_schedule.has_owner(&owner).then(|| chunks.front().and_then(|action| action.args.as_ref()).and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE)).and_then(semio_framework::DslValue::as_str).map(str::to_string)).flatten();
        let id = if let Some(id) = reserved_task {
            if id == 0 || id >= self.import_transfer_next || self.import_transfers.iter().any(|transfer| transfer.id == id) { return false; }
            id
        } else {
            let id = self.import_transfer_next;
            let Some(next) = id.checked_add(1) else { return false };
            self.import_transfer_next = next;
            id
        };
        if lane == TransferLane::DocumentImport {
            let Some(issuer) = next_import_staging_issuer() else { return false };
            let mut ordinal = 0usize;
            let mut run = None;
            for action in &mut chunks {
                let Some(semio_framework::DslValue::Object(fields)) = action.args.as_mut() else { continue };
                let chunk = fields.iter().find(|(key, _)| key == semio_framework::kernel::IMPORT_ARGUMENT_CHUNK).and_then(|(_, value)| value.as_u64());
                let count = fields.iter().find(|(key, _)| key == semio_framework::kernel::IMPORT_ARGUMENT_CHUNK_COUNT).and_then(|(_, value)| value.as_u64());
                if chunk == Some(0) { run = count.filter(|count| *count > 1).map(|_| format!("wgpu:{issuer}:{ordinal}")); ordinal += 1; }
                fields.retain(|(key, _)| key != semio_framework::kernel::IMPORT_ARGUMENT_RUN);
                if let Some(run) = &run { fields.push((semio_framework::kernel::IMPORT_ARGUMENT_RUN.into(), semio_framework::DslValue::String(run.clone()))); }
            }
        }
        self.import_transfers.push_back(ImportTransfer { id, file, first_file, owner, controller_id, lane, total: chunks.len(), chunks, delivered: 0, guest_delivered: 0, staging: None, pick_sequence, cancel_requested: false, #[cfg(not(target_arch = "wasm32"))] native_catalog: None });
        true
    }

    /// 🧵️ The Task Manager's running-tasks section — React's `TaskManagerTasksPanel` over `documentTransferTasksV1`: per import
    /// its title, lane, owner and state, a progress bar of the chunks delivered, and "Cancel <file>"; "No task is running."
    /// while none runs.
    pub fn import_task_nodes(&self, prefs: &PrefsState) -> UiNode {
        let is_de = prefs.locale_id == "de";
        let pick = |en: &str, de: &str| if is_de { de.to_string() } else { en.to_string() };
        let mut children = vec![settings_text_row(shell_chrome_string("taskManager.runningTasks", is_de))];
        let idle = self.import_transfers.is_empty() && self.natural_actions.is_empty() && self.pending_natural_actions.is_empty();
        #[cfg(not(target_arch = "wasm32"))]
        let idle = idle && self.native_media_save.is_none() && self.active_original_media().is_none() && self.native_catalog_reads.is_empty();
        if idle && self.runtime_tasks.is_empty() {
            children.push(settings_text_row(shell_chrome_string("taskManager.tasks.empty", is_de)));
        }
        let now_ms = chrome_now_ms() as u64;
        for task in &self.runtime_tasks {
            children.extend(self.runtime_task_nodes(task, now_ms, is_de));
        }
        #[cfg(not(target_arch = "wasm32"))]
        for task in &self.native_catalog_reads {
            let kind = TransferLane::DocumentImport.label(is_de);
            let name = format!("documentTransfer:{}", task.id);
            let (completed, total) = task.progress();
            let state = if task.is_cancelled() { pick("Cancelling", "Wird abgebrochen") } else { pick("Reading catalog", "Katalog wird gelesen") };
            children.push(settings_text_row(&format!("{kind} · {} · {state}", task.owner.0)));
            children.push(UiNode::Progress(semio_ui_declaration::ui::UiProgressNode {
                id: format!("os.task-manager.progress.{name}"),
                completed: f64::from(completed),
                total: total.map(f64::from),
                value_text: Label::data(total.map_or_else(|| kind.to_owned(), |total|
                    format!("{kind} {}%", u64::from(completed) * 100 / u64::from(total)))),
                presence: UiPresence::default(),
                menu: None,
            }));
            if !task.is_cancelled() {
                children.push(UiNode::Button(UiButtonNode {
                    id: Some(format!("os.task-manager.cancel.{name}")), icon_id: IconName::Square,
                    label: Label::data(shell_chrome_string("taskManager.transfer.cancelImport", is_de)),
                    action: ActionDescriptor { controller_id: "framework".into(), action: IMPORT_TRANSFER_CANCEL_ACTION.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "transfer": task.id }) },
                    style: None, presence: UiPresence::default(), menu: None,
                }));
            }
        }
        for transfer in &self.import_transfers {
            let task = format!("documentTransfer:{}", transfer.id);
            let progress = format!("{}/{}", transfer.delivered, transfer.total);
            children.push(settings_text_row(&format!("{} · {} · {} · {}", transfer.file, transfer.lane.label(is_de), transfer.owner.0, pick("Running", "Läuft"))));
            children.push(UiNode::Progress(semio_ui_declaration::ui::UiProgressNode {
                id: format!("os.task-manager.progress.{task}"),
                completed: transfer.delivered as f64,
                total: Some(transfer.total as f64),
                value_text: Label::data(if is_de { format!("Fortschritt von {}: {progress}", transfer.file) } else { format!("Progress of {}: {progress}", transfer.file) }),
                presence: UiPresence::default(),
                menu: None,
            }));
            children.push(UiNode::Button(UiButtonNode {
                id: Some(format!("os.task-manager.cancel.{task}")),
                icon_id: IconName::Square,
                label: Label::data(semio_renderer_wgpu_shell_vocab::shell_chrome_format("taskManager.tasks.cancelTask", is_de, &[("task", &transfer.file)])),
                action: ActionDescriptor { controller_id: "framework".into(), action: IMPORT_TRANSFER_CANCEL_ACTION.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "transfer": transfer.id }) },
                style: None,
                presence: UiPresence::default(),
                menu: None,
            }));
        }
        for request in &self.pending_natural_actions {
            children.push(settings_text_row(&format!("{} · {}", request.action, pick("Queued", "Wartet"))));
            children.push(UiNode::Button(UiButtonNode {
                id: Some(format!("os.task-manager.cancel.documentTransfer:{}", request.id)), icon_id: IconName::Square,
                label: Label::data(shell_chrome_string("taskManager.transfer.cancelImport", is_de)),
                action: ActionDescriptor { controller_id: "framework".into(), action: IMPORT_TRANSFER_CANCEL_ACTION.into(),
                    args: semio_renderer_wgpu_host_base::action_args_json!({ "transfer": request.id }) },
                style: None, presence: UiPresence::default(), menu: None,
            }));
        }
        for task in &self.natural_actions {
            use std::sync::atomic::Ordering;
            let completed = task.progress.0.load(Ordering::Acquire);
            let total = task.progress.1.load(Ordering::Acquire);
            let key = format!("documentTransfer:{}", task.id);
            children.push(settings_text_row(&task.name));
            children.push(UiNode::Progress(semio_ui_declaration::ui::UiProgressNode {
                id: format!("os.task-manager.progress.{key}"), completed: completed as f64, total: (total != 0).then_some(total as f64),
                value_text: Label::data(format!("{completed}/{total}")), presence: UiPresence::default(), menu: None,
            }));
            children.push(UiNode::Button(UiButtonNode {
                id: Some(format!("os.task-manager.cancel.{key}")), icon_id: IconName::Square,
                label: Label::data(shell_chrome_string("taskManager.transfer.cancelImport", is_de)),
                action: ActionDescriptor { controller_id: "framework".into(), action: IMPORT_TRANSFER_CANCEL_ACTION.into(),
                    args: semio_renderer_wgpu_host_base::action_args_json!({ "transfer": task.id }) },
                style: None, presence: UiPresence::default(), menu: None,
            }));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((id, task)) = self.active_original_media() {
            children.extend(native_original_media::task_nodes(id, task, is_de));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(task) = &self.native_media_save {
            children.push(settings_text_row(&format!("{} · {} · {}", task.file, shell_chrome_string("taskManager.transfer.exportLabel", is_de), task.plugin_id)));
            children.push(UiNode::Progress(semio_ui_declaration::ui::UiProgressNode {
                id: format!("os.task-manager.progress.documentTransfer:{}", task.id),
                completed: task.completed() as f64, total: None,
                value_text: Label::data(shell_chrome_string("taskManager.transfer.exportProgress", is_de)),
                presence: UiPresence::default(), menu: None,
            }));
            children.push(UiNode::Button(UiButtonNode {
                id: Some(format!("os.task-manager.cancel.documentTransfer:{}", task.id)),
                icon_id: IconName::Square,
                label: Label::data(semio_renderer_wgpu_shell_vocab::shell_chrome_format("taskManager.tasks.cancelTask", is_de, &[("task", &task.file)])),
                action: ActionDescriptor { controller_id: "framework".into(), action: IMPORT_TRANSFER_CANCEL_ACTION.into(),
                    args: semio_renderer_wgpu_host_base::action_args_json!({ "transfer": task.id }) },
                style: None, presence: UiPresence::default(), menu: None,
            }));
        }
        UiNode::Stack(UiStackNode { direction: "column".into(), gap: None, padding: None, id: Some("os.task-manager.tasks".into()), children, presence: UiPresence::default(), activate: None, drop_action: None, drop_overlay: None, menu: None })
    }
}

//#endregion 📤️FileOpenImport
