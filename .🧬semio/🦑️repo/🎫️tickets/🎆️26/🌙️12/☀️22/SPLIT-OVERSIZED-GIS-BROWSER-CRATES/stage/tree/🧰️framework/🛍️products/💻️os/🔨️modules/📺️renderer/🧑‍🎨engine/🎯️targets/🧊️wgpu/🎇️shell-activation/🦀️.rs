//! 🎇️ Shell activation: what a press, chord or settle step sets off — the context menu and menu bar, palette and find rows, panel tabs, app keybindings, drops and the settle pump crossing.
//!
//! 🧭️ Native and wasm32: the staging modules of the Shell element tree (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`) are mounted here; `shell-pointer` builds on this crate and re-exports it.

use semio_renderer_wgpu_shell_actions::{ActionsCtx, keybinding_unowned_text_v1, settle_watch_verdict};
use semio_renderer_wgpu_shell_async::debug_log;
use semio_renderer_wgpu_shell_chrome_state::{ChromeState, format_keybinding_shortcut};
use semio_renderer_wgpu_shell_commands::CommandState;
use semio_renderer_wgpu_shell_directory::DirectoryState;
use semio_renderer_wgpu_shell_doc_open::OpeningState;
use semio_renderer_wgpu_shell_dock::ShellDockState;
use semio_renderer_wgpu_shell_docs::{DocumentState, FRAMEWORK_COMMAND_CATEGORY_TAB_PREFIX, FRAMEWORK_TOOL_PANEL_TAB_PREFIX, SHELL_MENU_COMPACT_CONTROL_ID, SHELL_MENU_CONTROLLER_ID, SHELL_MENU_CONTROL_PREFIX, ShellMenuBarMenu};
use semio_renderer_wgpu_shell_history::HistoryState;
use semio_renderer_wgpu_shell_input::{CANVAS_VIEW_CONTROLLER, ContextMenuItem, ContextMenuState, ContextMenuSurfaceResolution, OverlayState, SUGGESTION_SUBMENU_CLOSE_ACTION, SUGGESTION_SUBMENU_OPEN_ACTION, ShellInputState, SuggestionHover, SuggestionKind, SuggestionSearch, set_submenu_children, suggestion_popup_owns_window, suggestion_popup_title, suggestion_rows, suggestion_submenu_target, text_selection_menu_items, tree_hit_item_id, with_suggestion_submenu};
use semio_renderer_wgpu_shell_plugins::{PendingExtensionInvocation, PluginState};
use semio_renderer_wgpu_shell_prefs::{PrefsState, command_address_stable_key};
use semio_renderer_wgpu_shell_session::{FRAMEWORK_CATEGORY_COMMAND_ID, SessionCtx, ShellShortcut};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_shell_surfaces::{SettleState, ShellSettleStep, SurfaceState, TutorialState, World3dComputeStatus};
use semio_renderer_wgpu_shell_sync::SyncState;
use semio_renderer_wgpu_shell_vocab::shell_chrome_string;
use semio_renderer_wgpu_shell_window_actions::{KEYBINDING_UNOWNED_CODE, SHELL_SETTLE_STALL_STEPS, ShellSettleVerdict, WindowActionsCtx, WindowScopeInstanceV1, WindowScopeTargetKindV1, merge_committed_args, scope_action_to_window, window_action_definition};
use semio_renderer_wgpu_shell_windows::{PanelAnchor, WindowState};
use semio_framework::kernel::UiDirtyScope;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_input::{HitTarget, InputState, PointerModifiers};
use serde_json::Value;
use std::collections::HashMap;

#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎇️activation/🧺️bundle/🦀️.rs"]
mod staged_activation__bundle;
pub use staged_activation__bundle::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎇️activation/🖼️canvas-edit/🦀️.rs"]
mod staged_activation__canvas_edit;
pub use staged_activation__canvas_edit::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎇️activation/🍔️context-menu/🦀️.rs"]
mod staged_activation__context_menu;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs"]
mod staged_activation__pump_activation;
pub use staged_activation__pump_activation::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🍔️menu-bar/🦀️.rs"]
mod staged_activation__menu_bar;
pub use staged_activation__menu_bar::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🔖️identity-and-types/🦀️.rs"]
mod staged_activation__identity_and_types;
pub use staged_activation__identity_and_types::*;
