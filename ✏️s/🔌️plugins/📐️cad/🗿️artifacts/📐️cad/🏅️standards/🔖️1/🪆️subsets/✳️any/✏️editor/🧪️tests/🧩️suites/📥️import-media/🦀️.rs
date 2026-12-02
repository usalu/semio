//! 🧩️ Geometry, media-owner and load-budget laws of the CAD editor, linked as the `cad_editor_import_media` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_media::{admit_document_archive_load, import_media, load_document_measured, settle_document_archive_load};
    pub use semio_s_artifact_cad_cad_editor_fixture_history::settle_history_verb;
}

#[path = "../../🔬️unit/🧬️geometry-media-and-owners/🦀️.rs"]
mod geometry_media_and_owners;
#[path = "../../🔬️unit/📈️load-budget/🦀️.rs"]
mod load_budget;
