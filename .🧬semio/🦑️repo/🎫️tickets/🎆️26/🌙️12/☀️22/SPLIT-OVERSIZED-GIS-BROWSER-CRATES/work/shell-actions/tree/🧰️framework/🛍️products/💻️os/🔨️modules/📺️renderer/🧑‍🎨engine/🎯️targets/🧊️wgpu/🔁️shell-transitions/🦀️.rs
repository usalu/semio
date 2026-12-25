//! 🔁️ Shell transitions: switching the mounted app, changing the installed extensions, binding and retiring the document backbone and folding its history.
//!
//! 🧭️ Native and wasm32: `TransitionsCtx` is the borrowed split of `ShellState` these use cases run on; `shell-actions` sits above and re-exports the public items.

extern crate semio_os_kernel as store_sync;
use semio_renderer_wgpu_shell_async::{chrome_now_ms, debug_log};
use semio_renderer_wgpu_shell_chrome_state::ChromeState;
use semio_renderer_wgpu_shell_commands::CommandState;
use semio_renderer_wgpu_shell_directory::DirectoryState;
use semio_renderer_wgpu_shell_doc_open::OpeningState;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_doc_open::default_persistence_bindings;
use semio_renderer_wgpu_shell_dock::ShellDockState;
use semio_renderer_wgpu_shell_docs::DocumentState;
use semio_renderer_wgpu_shell_history::HistoryState;
use semio_renderer_wgpu_shell_input::ShellInputState;
use semio_renderer_wgpu_shell_plugins::{PluginState, ShellExtensionStoreRecord};
use semio_renderer_wgpu_shell_prefs::{ActiveSession, PrefsState, ReplayRefusalReasonV1};
use semio_renderer_wgpu_shell_session::{SessionCtx, fold_history_patch, panel_json};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_session::{program_space_index, same_session};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_shell_surfaces::{SettleState, SurfaceState, TutorialState};
use semio_renderer_wgpu_shell_sync::{ShellPreparedDocumentOpen, ShellSyncChannel, SyncState, shell_hub_document_key};
use semio_renderer_wgpu_shell_window_actions::{WindowActionsCtx, checkpoint_landed, route_document_backbone_effects, shell_sync_owner_matches, surface_role_apps, uncommitted_edit_count};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_window_actions::{SPACE_INDEX_DOCUMENT_ID, bind_wgpu_document_socket_surface, find_space_index_app};
use semio_renderer_wgpu_shell_windows::WindowState;
use semio_framework::{AppDefinition, ViewModel};
use semio_framework::kernel::UiDirtyScope;
use semio_renderer_wgpu_contracts::ShellHubRemoteV1;
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
#[cfg(not(target_arch = "wasm32"))]
use semio_framework_value::DslValue;
#[cfg(not(target_arch = "wasm32"))]
use std::collections::BTreeMap;
use store_sync::sync::{ArtifactActorConfig, ArtifactActorMsg, DocumentLinkStatus};

#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/🧺️bundle/🦀️.rs"]
mod transitions__bundle;
pub use transitions__bundle::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/🧵️shell-turn/🦀️.rs"]
mod transitions__shell_turn;
pub use transitions__shell_turn::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/🪟️app-switch/🦀️.rs"]
mod transitions__app_switch;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/📮️owned-turns/🦀️.rs"]
mod transitions__owned_turns;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/🔗️document-binding/🦀️.rs"]
mod transitions__document_binding;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/🕒️invocation-history/🦀️.rs"]
mod transitions__invocation_history;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🧱️chrome-paint-and-navbar/🦀️.rs"]
mod transitions__role_switch;
pub use transitions__role_switch::*;
