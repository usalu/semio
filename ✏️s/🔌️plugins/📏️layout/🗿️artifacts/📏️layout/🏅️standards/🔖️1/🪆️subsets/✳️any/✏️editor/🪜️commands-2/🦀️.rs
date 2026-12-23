//! 🪜️ Layout editor commands: the canvas, frame, page, document, export and engagement commands with the edit mode's windows, the canvas and the terminology (part 2).

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

#[path = "../🎚️config/🦀️.rs"]
pub mod config;
#[path = "🎯️actions/🦀️.rs"]
pub mod actions;
#[path = "🧲️interaction/🦀️.rs"]
pub mod interaction;
#[path = "🛍️native/🦀️.rs"]
pub mod native;
#[path = "🃏️cards/🦀️.rs"]
pub mod cards;
pub use actions::{LAYOUT_PLAY_APP_ID, layout_action, ui_label, ui_value_text, ui_value_map};
pub use interaction::{LAYOUT_INTERACTION_ELEMENTS, LAYOUT_GRANULARITY_ELEMENT, LayoutInteractionSnapshot, layout_select_action_args, layout_hover_action_args, layout_select_effect, layout_hover_effect, layout_clear_selection_effect};
pub use native::{NATIVE_PLACEMENTS, native_artifact_kind, NATIVE_OPEN, native_open};
#[path = "../🎮️commands/🚪️canvas-drag-leave/🦀️.rs"]
pub mod canvas_drag_leave;
#[path = "../🎮️commands/👆️canvas-pointer-up/🦀️.rs"]
pub mod canvas_pointer_up;
#[path = "../🎮️commands/🗑️delete-selection/🦀️.rs"]
pub mod delete_selection;
#[path = "../🎮️commands/🧹️clear-page-drawing/🦀️.rs"]
pub mod clear_page_drawing;
#[path = "../🎮️commands/🚫️faults/🦀️.rs"]
pub mod faults;
#[path = "../🎮️commands/📄️patch-document/🦀️.rs"]
pub mod patch_document;
#[path = "../🎮️commands/📑️set-active-page/🦀️.rs"]
pub mod set_active_page;
#[path = "../🎮️commands/📷️set-camera/🦀️.rs"]
pub mod set_camera;
#[path = "../🎮️commands/🎛️set-transform-handle/🦀️.rs"]
pub mod set_transform_handle;

