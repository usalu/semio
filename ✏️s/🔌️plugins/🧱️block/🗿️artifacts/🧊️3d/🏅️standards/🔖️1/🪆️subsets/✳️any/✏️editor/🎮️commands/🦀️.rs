//! 🎮️ block-3d-editor commands.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "🧱️add-representation/🦀️.rs"]
pub mod add_representation;
#[path = "🎨️edit/🦀️.rs"]
pub mod edit;
#[path = "📤️export-brep-source/🦀️.rs"]
pub mod export_brep_source;
#[path = "📤️export-puzzle-catalog/🦀️.rs"]
pub mod export_puzzle_catalog;
#[path = "📤️export-snapshot/🦀️.rs"]
pub mod export_snapshot;
#[path = "📥️import-snapshot/🦀️.rs"]
pub mod import_snapshot;
#[path = "🧊️import-mesh/🦀️.rs"]
pub mod import_mesh;
#[path = "🗂️open-import-snapshot/🦀️.rs"]
pub mod open_import_snapshot;
#[path = "🗂️open-import-mesh/🦀️.rs"]
pub mod open_import_mesh;
#[path = "🏷️patch-object-kind/🦀️.rs"]
pub mod patch_object_kind;
#[path = "🩹️patch-representation/🦀️.rs"]
pub mod patch_representation;
#[path = "🚮️remove-representation/🦀️.rs"]
pub mod remove_representation;
#[path = "🎬️set-active-example/🦀️.rs"]
pub mod set_active_example;
#[path = "✂️selection/🦀️.rs"]
pub mod selection;
#[path = "🚨️refusal/🦀️.rs"]
pub mod refusal;
#[path = "🗃️metadata/🦀️.rs"]
pub mod metadata;
#[path = "🏷️patch-metadata/🦀️.rs"]
pub mod patch_metadata;
#[path = "selection_commands.rs"]
mod selection_commands;
pub use selection_commands::{delete_selection, duplicate_selection, translate_selection, rotate_selection, focus_selection};
#[path = "brush_commands.rs"]
mod brush_commands;
pub use brush_commands::{hover_surface, leave_surface, place_vortex, set_brush_flip, set_brush_radius, set_brush_vortex_kind};
#[path = "window_commands.rs"]
mod window_commands;
pub use window_commands::{set_active_representation, set_window_representations, set_window_arrangement, set_window_spacing, toggle_window_representation, set_camera, standard_view};
#[path = "vortex_commands.rs"]
mod vortex_commands;
pub use vortex_commands::{add_vortex, add_vortex_kind, remove_vortex, remove_vortex_kind, patch_vortex, drop_vortex};
//#endregion 🪢️Mounts

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod manipulation_tests;
