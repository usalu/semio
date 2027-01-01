//! 🎮️ Drawing editor commands: the layer, selection, camera, document and engagement commands and the clipboard model.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🪢️TaxonomyMounts
#[path = "➕️add-layer/🦀️.rs"]
pub mod add_layer;
#[path = "📥️drop-layer-kind/🦀️.rs"]
pub mod drop_layer_kind;
#[path = "🖌️edit-stroke-paint/🦀️.rs"]
pub mod edit_stroke_paint;
#[path = "🎨️edit-fill/🦀️.rs"]
pub mod edit_fill;
#[path = "🧭️engagement-input/🦀️.rs"]
pub mod engagement_input;
#[path = "📤️export-document/🦀️.rs"]
pub mod export_document;
#[path = "📥️import-image/🦀️.rs"]
pub mod import_image;
#[path = "📥️import-document/🦀️.rs"]
pub mod import_document;
#[path = "🪂️drop-on-layer-tree/🦀️.rs"]
pub mod drop_on_layer_tree;
#[path = "🔁️cycle-selection/🦀️.rs"]
pub mod cycle_selection;
#[path = "🕹️nudge-selection/🦀️.rs"]
pub mod nudge_selection;
#[path = "🩹️patch-layer/🦀️.rs"]
pub mod patch_layer;
#[path = "🖌️style-transfer/🦀️.rs"]
pub mod style_transfer;
#[path = "📋️copy-style/🦀️.rs"]
pub mod copy_style;
#[path = "🔤️text-edit/🦀️.rs"]
mod text_edit;
pub use text_edit::{edit_text, text_edit_cancel, text_edit_commit, text_edit_input};
#[path = "🖨️paste-style/🦀️.rs"]
pub mod paste_style;
#[path = "🧵️patch-layers/🦀️.rs"]
pub mod patch_layers;
#[path = "📷️set-camera/🦀️.rs"]
pub mod set_camera;
#[path = "📏️canvas-viewport/🦀️.rs"]
pub mod canvas_viewport;
#[path = "🎚️set-tool-option/🦀️.rs"]
pub mod set_tool_option;
#[path = "🌫️set-selected-opacity/🦀️.rs"]
pub mod set_selected_opacity;
#[path = "👁️toggle-layer-visible/🦀️.rs"]
pub mod toggle_layer_visible;
#[path = "🔒️toggle-layer-locked/🦀️.rs"]
pub mod toggle_layer_locked;
#[path = "🚩️layer-flags/🦀️.rs"]
pub mod layer_flags;
#[path = "🖼️artboard/🦀️.rs"]
pub mod artboard;
#[path = "🔭️view-window/🦀️.rs"]
pub mod view_window;
#[path = "🆕️new-drawing/🦀️.rs"]
mod drawing_creation;
pub use drawing_creation::{new_drawing, new_drawing_answer};
//#endregion 🪢️TaxonomyMounts

pub use semio_s_artifact_draw_drawing_editor_commands_2::{combine_boolean, commit_document, delete_layer, delete_selection, duplicate_layer, edit_path, edit_selection, erase_paths, flatten_boolean, offset_path, outline_stroke, preview_path_operation, simplify_paths, engagement_submit, load_document_json, move_layer, set_active_example, set_camera_zoom, replace_document};

pub use semio_s_artifact_draw_drawing_editor_commands_2::{set_snap_grid, set_snap_objects, set_keep_tool_active};
#[cfg(feature = "testkit")]
pub use drawing_creation::{created, request, NewDrawing, NewDrawingAnswer};
