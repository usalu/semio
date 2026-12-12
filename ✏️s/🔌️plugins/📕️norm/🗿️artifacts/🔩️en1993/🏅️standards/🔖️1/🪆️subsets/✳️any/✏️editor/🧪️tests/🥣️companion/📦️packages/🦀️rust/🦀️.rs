//! 🧪️ Laws of the EN 1993 play app editor that need only its public surface.

#![cfg(test)]
#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_norm_en1993_editor::*;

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
