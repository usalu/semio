//! 📂️ `shell-doc-open` component structs: `OpeningState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

/// 📂️ `OpeningState`: URI history, pending opens, import transfers, document services and the document opening pipeline.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `opening`.
pub struct OpeningState {
    pub uri_history: Vec<String>,
    pub uri_index: usize,
    pub open_space_id: Option<String>,
    pub pending_shell_uri_apply: bool,
    /// 📤️ File-open requests the guest asked for, parked on the SAME flush for the same reason.
    #[cfg(target_arch = "wasm32")]
    pub pending_file_opens: Vec<PendingFileOpen>,
    #[cfg(target_arch = "wasm32")]
    pub pending_pick_begins: Vec<((String, u32), String, String)>,
    #[cfg(target_arch = "wasm32")]
    pub pending_pick_selections: Vec<semio_renderer_wgpu_shell_surfaces::HeldPickSelection>,
    /// 📥️ Picked-file imports moving into the session's program chunk by chunk, oldest first ([`ImportTransfer`]).
    pub import_transfers: VecDeque<ImportTransfer>,
    pub import_transfer_next: u64,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_catalog_reads: Vec<crate::NativeCatalogReadTask>,
    #[cfg(not(target_arch = "wasm32"))]
    pub pending_guarded_file_opens: Vec<(PendingFileOpen, String)>,
    #[cfg(not(target_arch = "wasm32"))]
    pub pending_guarded_drops: Vec<(std::path::PathBuf, (String, u32), String, semio_framework::FileDropPort, String)>,
    pub pick_schedule: PickSchedule,
    /// 🛬️ OS files dropped onto the window, oldest first, with their owning editor and controller.
    #[cfg(not(target_arch = "wasm32"))]
    pub dropped_sources: VecDeque<(std::path::PathBuf, (String, u32), String)>,
    /// 🛬️ OS files the browser page took from a drop, oldest first: each answers one deferred Open File action once no open runs, instead of a picker.
    #[cfg(target_arch = "wasm32")]
    pub dropped_files: VecDeque<BrowserPickedFile>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_media_save: Option<NativeMediaSaveTask>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_original_media: Vec<NativeOriginalMediaTask>,
    pub natural_actions: Vec<crate::natural_action::NaturalActionTask>,
    pub pending_natural_actions: VecDeque<crate::natural_action::NaturalActionRequest>,
    pub blocked_natural_actions: Vec<crate::natural_action::NaturalActionRetirement>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_drop_arm: Option<((String, u32), String, std::path::PathBuf)>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_drop_loans: Vec<((String, u32), u64, u64, Option<std::path::PathBuf>)>,
    pub last_envelope_dsl: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub document_services: Vec<InstalledServiceContributionV1>,
    /// 🚪️ The ONE document open in flight or settled, advanced by the frame pump
    /// ([`Self::advance_document_opening`]) and painted as its own band with a cancel control.
    pub document_opening: Option<ShellDocumentOpening>,
    pub icon_export: Option<Box<IconExportBatch>>,
    /// 🎥️ The video exports of `Effect::VideoRenderExport`: their event-sourced ledger, renders and save dialogs.
    pub video_render: VideoRenderJobs,
    /// 📈️ The latest runtime actor snapshot; `None` while no actor runtime is attached.
    pub runtime_actors: Option<Vec<RuntimeActorSample>>,
    /// 🏃️ Runtime-owned running tasks beside the shell's own transfers.
    pub runtime_tasks: Vec<TaskManagerTask>,
    /// ⏯️ The live tool runs of the focused program, read from its rendered ToolRun panel, and the owner they are listed under.
    pub tool_runs: Vec<TaskManagerToolRun>,
    pub tool_run_owner: String,
    /// 🎛️ Task Manager control presses awaiting the runtime bridge.
    pub runtime_requests: Vec<TaskManagerRequest>,
    /// 🧭️ The path the shell renders as not found, if the current route is none of its own.
    pub route_not_found: Option<String>,
    /// 🩺️ The plugin the shell shows the recovery panel for and whether it was quarantined rather than crashed — React's `pluginSupervisorById` entry in `crashed` or `quarantined`.
    pub plugin_recovery: Option<(String, bool)>,
    /// 🪪️ The verified execution-target lease fields for the open document. Native document opening
    /// retains only a canonical surface-id preference today — `document_socket_surface_from_descriptor`
    /// was deliberately downgraded from a forgeable partial authority by the execution-target-lease
    /// lane — so nothing native fills this in yet and every port refuses with a localized terminal. Both builds retain
    /// the lease a hub document's open admitted and drop it on detach; only the native inference port reads it.
    pub document_execution_target_lease: Option<semio_os_kernel::os_directory::DocumentExecutionTargetLeaseFieldsV1>,
}

#[cfg(not(target_arch = "wasm32"))]
impl OpeningState {
    pub fn take_native_drop(&mut self, busy: bool) -> Option<(std::path::PathBuf, (String, u32), String)> {
        if busy { None } else { self.dropped_sources.pop_front() }
    }

    pub fn rebind_native_drops(&mut self, old: (&str, u32), new: (&str, u32)) {
        for (_, owner, _) in &mut self.dropped_sources {
            if owner.0 == old.0 && owner.1 == old.1 { *owner = (new.0.to_owned(), new.1); }
        }
    }
}
