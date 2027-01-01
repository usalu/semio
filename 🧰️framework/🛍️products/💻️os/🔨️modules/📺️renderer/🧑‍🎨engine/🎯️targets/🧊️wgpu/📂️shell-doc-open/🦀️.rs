//! 📂️ OpeningState component of the shell: document opening, import transfers and icon export.
//!
//! 🧭️ Native and wasm32: the staging modules of the Shell element tree (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open`) are mounted here exactly as the `shell` parent mounted them; the `shell` module re-exports this crate.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store_sync;
use semio_renderer_wgpu_shell_async::{chrome_now_ms, debug_log, directory_now_ms};
use semio_renderer_wgpu_shell_chrome_state::ChromeState;
use semio_renderer_wgpu_shell_directory::DirectoryState;
use semio_renderer_wgpu_shell_docs::DocumentState;
use semio_renderer_wgpu_shell_plugins::PluginState;
use semio_renderer_wgpu_shell_prefs::{PrefsState, dsl_value_as_json, settings_text_row};
use semio_renderer_wgpu_shell_surfaces::{FileOpenAnswer, FileOpenRefusal, OpenedFile, PickedImport, ShellDetached};
#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_shell_surfaces::{SettleState, ShellIoCompletion};
use semio_renderer_wgpu_shell_sync::{Phase, ShellHubDocumentSeed, ShellPreparedDocumentOpen, SyncState};
#[cfg(not(target_arch = "wasm32"))]
use protocol::os_directory::client::InstalledServiceContributionV1;
use semio_framework::{AppDefinition, IconName};
use semio_framework_async::CancelToken;
use semio_os_kernel::os_directory::client::DirectoryClientError;
use semio_os_kernel::os_directory::identity::Identity;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_kernel::os_directory::schema::{DocumentExecutionTargetLeaseFieldsV1, DocumentScope};
#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_host_base::host_io_call;
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
use semio_renderer_wgpu_shell_vocab::shell_chrome_string;
use semio_ui_locale::{Label, Locale};
use semio_framework_value::DslValue;
use serde::Deserialize;
use std::collections::VecDeque;
use store_sync::sync::{ArtifactDocumentKey, PersistenceBinding};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_declaration::ui::{UiButtonNode, UiNode, UiPresence, UiStackNode};

#[path = "../../../🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🦀️.rs"]
pub mod natural_file_plan;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/📎️natural-action/🦀️.rs"]
pub mod natural_action;

#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🧬️component/🦀️.rs"]
mod staged_doc_open__component;
pub use staged_doc_open__component::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/⌨️keyboard-and-palette/🦀️.rs"]
mod staged_doc_open__keyboard_and_palette;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/⚙️settings-and-dock-persistence/🦀️.rs"]
mod staged_doc_open__settings_and_dock_persistence;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs"]
mod staged_doc_open__theme_file_import_and_accessibility;
pub use staged_doc_open__theme_file_import_and_accessibility::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🧵️task-manager-runtime/🦀️.rs"]
mod staged_doc_open__task_manager_runtime;
pub use semio_renderer_wgpu_shell_task_manager::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🧭️route-not-found/🦀️.rs"]
mod staged_doc_open__route_not_found;
pub use staged_doc_open__route_not_found::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎬️shell-actions/🦀️.rs"]
mod staged_doc_open__shell_actions;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🏛️space-admin-and-settle/🦀️.rs"]
mod staged_doc_open__space_admin_and_settle;
pub use staged_doc_open__space_admin_and_settle::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/📤️icon-export/🦀️.rs"]
mod staged_doc_open__icon_export;
pub use staged_doc_open__icon_export::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎥️video-export/🦀️.rs"]
mod staged_doc_open__video_export;
pub use staged_doc_open__video_export::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/📨️command-dispatch/🦀️.rs"]
mod staged_doc_open__command_dispatch;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🔑️storage-prefs-and-i18n/🦀️.rs"]
mod staged_doc_open__storage_prefs_and_i18n;
pub use staged_doc_open__storage_prefs_and_i18n::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🔖️identity-and-types/🦀️.rs"]
mod staged_doc_open__identity_and_types;
pub use staged_doc_open__identity_and_types::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🖼️chrome-frame-and-main-window/🦀️.rs"]
mod staged_doc_open__chrome_frame_and_main_window;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🗨️chrome-overlays-and-tour/🦀️.rs"]
mod staged_doc_open__chrome_overlays_and_tour;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🧱️chrome-paint-and-navbar/🦀️.rs"]
mod staged_doc_open__chrome_paint_and_navbar;
pub use staged_doc_open__chrome_paint_and_navbar::*;

/// 🏷️ Adds the pick sequence to the file-open arguments while preserving their other fields.
pub fn pick_sequence_args(args: Option<DslValue>, sequence: &str) -> DslValue {
    let mut members = match args { Some(DslValue::Object(members)) => members, _ => Vec::new() };
    members.retain(|(key, _)| key != semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE);
    members.push((semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE.to_string(), DslValue::String(sequence.to_string())));
    DslValue::Object(members)
}

/// 🚦️ Owner-scoped pick scheduling; a pick admits file callbacks only after its begin action settles.
#[derive(Default)]
pub struct PickSchedule {
    owners: std::collections::BTreeMap<(String, u32), PickScheduleEntry>,
    operations: std::collections::BTreeMap<(String, u32), PendingPickOperation>,
}

#[derive(Default)]
struct PickScheduleEntry {
    latest: u64,
    admitted: bool,
    unconfirmed: bool,
    lifecycle: semio_framework::kernel::PickLifecycle,
    #[cfg(not(target_arch = "wasm32"))]
    native_witness: Option<std::sync::Arc<()>>,
}

/// 🪪️ A revocable view of one admitted native pick sequence.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct NativePickWitness(std::sync::Weak<()>);

#[cfg(not(target_arch = "wasm32"))]
impl NativePickWitness {
    /// 🔎️ Rechecks that the schedule still owns this exact admitted pick.
    pub fn is_live(&self) -> bool { self.0.strong_count() != 0 }
}

/// ⛳️ The ordered guest action whose terminal receipt a pick is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickOperationStage { Begin, File, Finish, Abort }

struct PendingPickOperation {
    key: (u64, u64),
    sequence: String,
    stage: PickOperationStage,
}

/// 📨️ A receipt releases the owner's lane even when a newer pick superseded the operation.
#[derive(Debug, PartialEq, Eq)]
pub struct PickCompletion {
    pub sequence: String,
    pub stage: PickOperationStage,
    pub active: bool,
}

impl PickSchedule {
    /// 🪪️ Allocates before picker or drop work, invalidating every older callback for this owner.
    pub fn allocate(&mut self, owner: &(String, u32), enabled: bool) -> Option<String> {
        if !enabled { return None; }
        let entry = self.owners.entry(owner.clone()).or_default();
        if entry.unconfirmed { return None; }
        let next = entry.latest.checked_add(1).filter(|value| *value <= 9_999_999_999_999_999_999)?;
        let sequence = next.to_string();
        if !entry.lifecycle.apply("begin", &sequence) { return None; }
        entry.latest = next;
        entry.admitted = false;
        #[cfg(not(target_arch = "wasm32"))]
        { entry.native_witness = None; }
        Some(sequence)
    }

    /// 🪪️ Whether this owner opted into pick scheduling during its mounted lifetime.
    pub fn has_owner(&self, owner: &(String, u32)) -> bool { self.owners.contains_key(owner) }

    /// 🌿️ Releases admission and pending receipts once a mounted owner retires.
    pub fn retain_owners(&mut self, mut live: impl FnMut(&(String, u32)) -> bool) {
        self.owners.retain(|owner, _| live(owner));
        self.operations.retain(|owner, _| self.owners.contains_key(owner));
    }

    /// ⏳️ Whether an owner is still waiting for its exact terminal receipt.
    pub fn busy(&self, owner: &(String, u32)) -> bool { self.operations.contains_key(owner) }

    /// 🎫️ The exact operation and generation of this owner's selected pick.
    pub fn pending(&self, owner: &(String, u32), sequence: &str) -> Option<(u64, u64, PickOperationStage)> {
        let pending = self.operations.get(owner).filter(|pending| pending.sequence == sequence)?;
        Some((pending.key.0, pending.key.1, pending.stage))
    }

    /// 🛑️ A missing identity or result page invalidates all further picks on this mounted owner.
    pub fn quarantine(&mut self, owner: &(String, u32)) {
        if let Some(entry) = self.owners.get_mut(owner) {
            entry.unconfirmed = true;
            entry.admitted = false;
            #[cfg(not(target_arch = "wasm32"))]
            { entry.native_witness = None; }
        }
        self.operations.remove(owner);
    }

    /// 🔎️ Whether a sequence is the current pending or admitted pick.
    pub fn current(&mut self, owner: &(String, u32), sequence: &str) -> bool {
        self.owners.get_mut(owner).is_some_and(|entry| !entry.unconfirmed && entry.lifecycle.apply("file", sequence))
    }

    /// ✅️ Admits callbacks after the begin action has completed successfully.
    pub fn admit(&mut self, owner: &(String, u32), sequence: &str) -> bool {
        let Some(entry) = self.owners.get_mut(owner) else { return false };
        if entry.unconfirmed || entry.admitted || !entry.lifecycle.apply("file", sequence) { return false; }
        entry.admitted = true;
        #[cfg(not(target_arch = "wasm32"))]
        { entry.native_witness = Some(std::sync::Arc::new(())); }
        true
    }

    /// 🪟️ Captures only an already admitted native sequence.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_witness(&mut self, owner: &(String, u32), sequence: &str) -> Option<NativePickWitness> {
        if !self.accepts(owner, sequence) { return None; }
        Some(NativePickWitness(std::sync::Arc::downgrade(self.owners.get(owner)?.native_witness.as_ref()?)))
    }

    /// 🧾️ Tracks one retained pick action until its exact terminal publication.
    pub fn track(&mut self, owner: &(String, u32), operation: u64, generation: u64, sequence: &str, stage: PickOperationStage) -> bool {
        if self.busy(owner) || !self.current(owner, sequence) { return false; }
        self.operations.insert(owner.clone(), PendingPickOperation { key: (operation, generation), sequence: sequence.to_string(), stage });
        true
    }

    /// 🏁️ Applies the exact terminal outcome and releases the owner's operation lane.
    pub fn complete(&mut self, owner: &(String, u32), operation: u64, generation: u64, success: bool) -> Option<PickCompletion> {
        let pending = self.operations.get(owner)?;
        if pending.key != (operation, generation) { return None; }
        let PendingPickOperation { sequence, stage, .. } = self.operations.remove(owner)?;
        let active = self.current(owner, &sequence);
        if !success && matches!(stage, PickOperationStage::Finish | PickOperationStage::Abort) {
            self.quarantine(owner);
        } else if active {
            match (stage, success) {
                (PickOperationStage::Begin, true) => { self.admit(owner, &sequence); }
                (PickOperationStage::File, true) => {}
                (PickOperationStage::File, false) => {
                    if let Some(entry) = self.owners.get_mut(owner) {
                        entry.admitted = false;
                        #[cfg(not(target_arch = "wasm32"))]
                        { entry.native_witness = None; }
                    }
                }
                _ => { self.retire(owner, &sequence); }
            }
        }
        Some(PickCompletion { sequence, stage, active })
    }

    /// 📥️ Whether a callback belongs to the currently admitted pick.
    pub fn accepts(&mut self, owner: &(String, u32), sequence: &str) -> bool {
        self.owners.get_mut(owner).is_some_and(|entry| !entry.unconfirmed && entry.admitted && entry.lifecycle.apply("file", sequence))
    }

    /// 🛑️ Retires only the current pick, keeping its sequence to reject late work.
    pub fn retire(&mut self, owner: &(String, u32), sequence: &str) -> bool {
        self.owners.get_mut(owner).is_some_and(|entry| {
            if !entry.lifecycle.apply("abort", sequence) { return false; }
            entry.admitted = false;
            #[cfg(not(target_arch = "wasm32"))]
            { entry.native_witness = None; }
            true
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📜️native-archive-roots.rs"]
mod native_archive_roots;

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_byte_staging;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use semio_renderer_wgpu_native_archive::native_portable_catalog;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️native-catalog-picker.rs"]
mod native_catalog_picker;
#[cfg(not(target_arch = "wasm32"))]
pub use native_catalog_picker::{native_catalog_schema_for, read_native_action_import, request_native_action_import, NativeCatalogReadControl, NativeCatalogReadTask};

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_stored_download;

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_stored_zip;

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_current_byte_receipt;

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_retained_zip_plan;

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::retained_byte_plan;
