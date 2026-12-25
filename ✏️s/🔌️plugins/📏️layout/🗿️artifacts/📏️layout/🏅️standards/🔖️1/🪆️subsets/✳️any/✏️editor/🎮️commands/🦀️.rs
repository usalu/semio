//! 🎮️ Layout editor commands: the canvas, frame, page, document, export and engagement commands with the edit mode's windows, the canvas and the terminology.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;



pub use semio_s_artifact_layout_layout_editor_commands_2::{cards, config, presence};
pub use semio_s_artifact_layout_layout_editor_commands_2::{LAYOUT_PLAY_APP_ID, layout_action, ui_label, ui_value_text, ui_value_map, LAYOUT_INTERACTION_ELEMENTS, LAYOUT_GRANULARITY_ELEMENT, LayoutInteractionSnapshot, layout_select_action_args, layout_hover_action_args, layout_select_effect, layout_hover_effect, layout_clear_selection_effect, NATIVE_PLACEMENTS, native_artifact_kind, NATIVE_OPEN, native_open};
//#region 🪢️TaxonomyMounts
#[path = "../📂️image-picker/🧬️command.rs"]
pub mod pick_image;
#[path = "🖼️add-frame/🦀️.rs"]
pub mod add_frame;
#[path = "➕️add-page/🦀️.rs"]
pub mod add_page;
#[path = "🌱️create-page-drawing/🦀️.rs"]
pub mod create_page_drawing;
#[path = "../🖼️canvas/🦀️.rs"]
pub mod canvas;
#[path = "🛬️canvas-drag-over/🦀️.rs"]
pub mod canvas_drag_over;
#[path = "📥️canvas-drop/🦀️.rs"]
pub mod canvas_drop;
#[path = "📂️import-file/🦀️.rs"]
pub mod import_file;
#[path = "📂️import-file/🧭️picker/🦀️.rs"]
pub mod pick_import_file;
#[path = "📂️import-document/🦀️.rs"]
pub mod import_document;
#[path = "🗃️import-document-request/🦀️.rs"]
pub mod import_document_request;
#[path = "🔣️export-json/🦀️.rs"]
pub mod export_json;
#[path = "👇️canvas-pointer-down/🦀️.rs"]
pub mod canvas_pointer_down;
#[path = "↔️canvas-pointer-move/🦀️.rs"]
pub mod canvas_pointer_move;
#[path = "👆️canvas-pointer-up/🦀️.rs"]
pub mod canvas_pointer_up;
#[path = "🧭️gumball/🦀️.rs"]
pub mod gumball;
#[path = "☑️set-window-option/🦀️.rs"]
pub mod set_window_option;
#[path = "🔭️zoom-to-page/🦀️.rs"]
pub mod zoom_to_page;
#[path = "🎯️zoom-to-selection/🦀️.rs"]
pub mod zoom_to_selection;
#[path = "🔄️rotate-selection/🦀️.rs"]
pub mod rotate_selection;
#[path = "🧺️selection-scope/🦀️.rs"]
pub mod selection_scope;
#[path = "🧺️group-selection/🦀️.rs"]
pub mod group_selection;
#[path = "↔️nudge-selection/🦀️.rs"]
pub mod nudge_selection;
#[path = "👯️duplicate-selection/🦀️.rs"]
pub mod duplicate_selection;
#[path = "📐️align-selection/🦀️.rs"]
pub mod align_selection;
#[path = "🗂️order-selection/🦀️.rs"]
pub mod order_selection;
#[path = "🚩️flag-selection/🦀️.rs"]
pub mod flag_selection;
#[path = "🗃️arrange-page/🦀️.rs"]
pub mod arrange_page;
#[path = "🔎️find-text/🦀️.rs"]
pub mod find_text;
#[path = "⏭️select-frame/🦀️.rs"]
pub mod select_frame;
#[path = "🔍️zoom-view/🦀️.rs"]
pub mod zoom_view;
#[path = "📏scale-selection/🦀️.rs"]
pub mod scale_selection;
#[path = "🔤️text-edit/🦀️.rs"]
pub mod text_edit;
//#endregion 🪢️TaxonomyMounts

//#region 🪢️TaxonomyMounts
//#endregion 🪢️TaxonomyMounts

//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod modes {
    #[path = "../🎭️modes/✏️edit/🦀️.rs"]
    pub mod edit;
}
//#endregion 🪢️TaxonomyMounts

pub use semio_s_artifact_layout_layout_editor_commands_4::{patch_page, patch_frame};
pub use semio_s_artifact_layout_layout_editor_commands_3::{export_package, export_pdf, export_step, export_idml, export_dxf, export_dwg, export_png, export_svg};
pub use semio_s_artifact_layout_layout_editor_commands_2::{clear_page_drawing, faults, canvas_drag_leave, set_transform_handle, delete_selection, patch_document, set_active_page, set_camera};
