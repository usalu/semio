//! 🧩️ Retained-lane and command-fixture laws of the CAD editor, linked as the `cad_editor_commands_lanes` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_media::{admit_document_archive_load, settle_document_archive_load};
}

#[path = "../../🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs"]
mod command_fixtures_and_retained_lanes;
