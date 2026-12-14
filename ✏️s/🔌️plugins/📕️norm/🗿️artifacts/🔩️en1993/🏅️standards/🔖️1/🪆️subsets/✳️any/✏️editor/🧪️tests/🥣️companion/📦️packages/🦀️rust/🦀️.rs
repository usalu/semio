//! 🧪️ Laws of the EN 1993 play app editor that need only its public surface.

#![cfg(test)]
#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_norm_en1993_editor::*;
use semio_s_artifact_norm_en1993_editor::commands::{insert_item, remove_item, selected_check, set_field};
use semio_s_artifact_norm_en1993_editor::modes::edit::windows::standard::standard;
use semio_s_artifact_norm_en1993_editor::modes::edit::windows::{diagrams, viewport};
use semio_s_artifact_norm_en1993_editor::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_plugin::InteractiveJobClassification;

#[path = "../../../🔬️unit/🦀️.rs"]
mod unit_tests;

#[path = "../../../📚️assets/🦀️.rs"]
mod asset_laws;

#[path = "../../../../🎭️modes/✏️edit/🪟️windows/🖐️signature/🧪️tests/🔬️unit/🦀️.rs"]
mod signature_tests;

#[path = "../../../../🎭️modes/✏️edit/🪟️windows/📉️buckling/🧪️tests/🔬️unit/🦀️.rs"]
mod buckling_tests;

#[path = "../../../../🎭️modes/✏️edit/🪟️windows/🔩️connection/🧪️tests/🔬️unit/🦀️.rs"]
mod connection_tests;

#[path = "../../../../🎭️modes/✏️edit/🪟️windows/🪪️profile/🧪️tests/🔬️unit/🦀️.rs"]
mod profile_tests;
