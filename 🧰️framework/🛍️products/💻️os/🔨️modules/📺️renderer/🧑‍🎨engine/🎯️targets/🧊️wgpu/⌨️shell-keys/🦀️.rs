//! ⌨️ Shell keys: the keyboard, touch and focus use-cases and the deferred action pump, as extension traits of the pointer context.

extern crate infinite_canvas as infinite_world;
use semio_renderer_wgpu_shell_frame_pumps::ActionsGesture;
use semio_renderer_wgpu_shell_pointer::*;
use semio_renderer_wgpu_shell_async::{chrome_now_ms, debug_log};
use semio_renderer_wgpu_shell_chrome_state::{window_actions_surface_id, window_search_surface_id};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_doc_open::read_file_open_answer;
#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_shell_doc_open::read_dropped_file_answer;
use semio_renderer_wgpu_shell_dock::ShellKeyboardStop;
use semio_renderer_wgpu_shell_docs::{SHELL_MENU_CONTROLLER_ID, command_host_platform, key_event_matches_chord, resolve_tool_shortcut_id_v1};
use semio_renderer_wgpu_shell_input::{set_submenu_children, suggestion_rows, suggestion_popup_owns_window, suggestion_popup_title, SuggestionHover, SuggestionSearch, ContextMenuItem, ContextMenuKeyOutcome, ContextMenuState, OverlayState, ShellPaletteKind, context_menu_item_at_path};
use semio_renderer_wgpu_shell_plugins::flatten_panel_tab_leaves;
use semio_renderer_wgpu_shell_prefs::dsl_value_as_json;
use semio_renderer_wgpu_shell_session::{claim_app_catalogue_fetch, resident_census};
use semio_renderer_wgpu_shell_surfaces::{FileOpenAnswer, PickedImport, ShellIoCompletion, ShellDetached, ShellSettleStep};
use semio_renderer_wgpu_shell_sync::{SHELL_CLOSE_FLUSH_TIMEOUT_MS, ShellCloseGuard, ShellSavedState};
use semio_renderer_wgpu_shell_window_actions::SHELL_DEFERRED_CHAIN_ROUNDS;
use semio_framework::kernel::{UiDirtyScope, UiDirtySection};
use semio_renderer_wgpu_shell_vocab::shell_chrome_string;
use semio_framework_value::DslValue;
use serde_json::Value;
use std::collections::BTreeMap;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_wgpu_input::{InputState, PointerModifiers};

#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs"]
mod deferred_and_menus;
pub use deferred_and_menus::PointerDeferred;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs"]
mod keyboard_handling;
pub use keyboard_handling::PointerKeyboard;
