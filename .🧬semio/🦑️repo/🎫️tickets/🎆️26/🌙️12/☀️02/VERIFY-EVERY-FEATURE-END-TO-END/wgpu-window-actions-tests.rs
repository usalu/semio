extern crate infinite_canvas as infinite_world;
use semio_framework_value::DslValue;
use semio_renderer_wgpu_shell_actions::ActionsCtx;
use semio_renderer_wgpu_shell_chrome_state::{window_actions_surface_id, window_search_surface_id};
use semio_renderer_wgpu_shell_commands::{filter_search_possibles, normalize_engagement_action_text};
use semio_renderer_wgpu_shell_input::{PointerCapture, PointerHitOwner};
use semio_renderer_wgpu_shell_session::{SessionCtx, panel_ui_records};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx;
use semio_renderer_wgpu_shell_view_panels::{PanelsViewCtx, ShellChromeFrameCursor};
use semio_renderer_wgpu_shell_window_actions::{FRAMEWORK_RESERVED_ACTION_IDS, WindowActionsCtx};
use semio_renderer_wgpu_shell_windows::{WindowPaneChip, panel_ui_scroll_records};
use semio_ui_declaration::{layout::WindowEngagement, ui::UiNode};
use semio_ui_draw_contract::{DrawList, IconAtlas};
use semio_ui_layout::layout::ActionDescriptor;
use semio_ui_locale::LocalizedLabel;
use semio_ui_text::FontAtlas;
use semio_ui_theme::Theme;
use semio_ui_wgpu_input::{HitKind, InputState};
use serde_json::Value;

#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎬️wgpu-window-actions-search-panes/🦀️.rs"]
mod window_actions_search_pane_tests;
