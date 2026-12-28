//! 🚪️ The xlsx base import and export laws, as an integration target over the base artifact's public API.

extern crate semio_os_kernel as protocol;

#[path = "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️native-document/🦀️.rs"]
mod native_document_tests;
#[path = "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️controlled-import/🦀️.rs"]
mod controlled_import_tests;

#[path = "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🔬️canonical-save-laws/🦀️.rs"]
mod canonical_save_laws;

#[path = "fidelity.rs"]
mod fidelity;
