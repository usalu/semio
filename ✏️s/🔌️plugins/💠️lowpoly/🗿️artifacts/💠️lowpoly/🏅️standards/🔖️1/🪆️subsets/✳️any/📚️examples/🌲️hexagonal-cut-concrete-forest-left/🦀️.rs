//! 📚️ Example `hexagonal-cut-concrete-forest-left`.

extern crate semio_os_kernel as protocol;

//#region 🧩️Modules
#[path = "../🧱️gallery/🦀️.rs"]
pub mod gallery;
#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod art_lowpoly_hexagonal_cut_concrete_forest_left_tests;
//#endregion 🧩️Modules

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "hexagonal-cut-concrete-forest-left";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Hexagonal Cut Concrete Forest Left", "Sechseckig geschnittener Betonwald links")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🗣️.dsl.semio");
/// 🌲️ Builds the current managed document from the authored mesh.
fn document() -> String {
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::component::text::snapshot::concrete_forest_left_owned_document().snapshot;
    semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::print_dsl(&snapshot)
}

pub fn source() -> ExampleSource {
    ExampleSource::deferred(ID, label(), ICON, ".mesh.json", include_bytes!("🖼️assets/🧊️.mesh.json"), document)
}
