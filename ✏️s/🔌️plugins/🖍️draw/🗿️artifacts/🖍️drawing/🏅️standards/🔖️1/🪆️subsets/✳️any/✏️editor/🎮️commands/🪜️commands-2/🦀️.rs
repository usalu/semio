//! 🪜️ Drawing editor commands: the layer, selection, camera, document and engagement commands and the clipboard model (part 2).

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🪢️TaxonomyMounts
#[path = "../✒️outline-stroke/🦀️.rs"]
pub mod outline_stroke;
#[path = "../🫓️flatten-boolean/🦀️.rs"]
pub mod flatten_boolean;
#[path = "../👻️preview-path-operation/🦀️.rs"]
pub mod preview_path_operation;
#[path = "../🧽️erase-paths/🦀️.rs"]
pub mod erase_paths;
#[path = "../📉️simplify-paths/🦀️.rs"]
pub mod simplify_paths;
#[path = "../📏️offset-path/🦀️.rs"]
pub mod offset_path;
#[path = "../🔀️combine-boolean/🦀️.rs"]
pub mod combine_boolean;
#[path = "../📃️commit-document/🦀️.rs"]
pub mod commit_document;
#[path = "../🗑️delete-layer/🦀️.rs"]
pub mod delete_layer;
#[path = "../✂️delete-selection/🦀️.rs"]
pub mod delete_selection;
#[path = "../📋️duplicate-layer/🦀️.rs"]
pub mod duplicate_layer;
#[path = "../✏️edit-path/🦀️.rs"]
pub mod edit_path;
#[path = "../🚚️move-layer/🦀️.rs"]
pub mod move_layer;
#[path = "../🎛️edit-selection/🦀️.rs"]
pub mod edit_selection;
#[path = "../📤️engagement-submit/🦀️.rs"]
pub mod engagement_submit;
#[path = "../📄️load-document-json/🦀️.rs"]
pub mod load_document_json;
#[path = "../🖼️set-active-example/🦀️.rs"]
pub mod set_active_example;
#[path = "../🔭️set-camera-zoom/🦀️.rs"]
pub mod set_camera_zoom;
#[path = "../📸️replace-document/🦀️.rs"]
pub mod replace_document;
#[path = "../🌐️set-snap-grid/🦀️.rs"]
pub mod set_snap_grid;
#[path = "../🧲️set-snap-objects/🦀️.rs"]
pub mod set_snap_objects;
#[path = "../📌️set-keep-tool-active/🦀️.rs"]
pub mod set_keep_tool_active;
//#endregion 🪢️TaxonomyMounts
