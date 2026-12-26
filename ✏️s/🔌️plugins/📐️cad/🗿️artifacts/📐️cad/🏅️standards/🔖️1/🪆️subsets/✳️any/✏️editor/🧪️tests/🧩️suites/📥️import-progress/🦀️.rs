//! 🧩️ Import admission, progress and fault laws of the CAD editor, linked as the `cad_editor_import_progress` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_media::{admit_document_archive_load, import_media, load_document_measured, settle_document_archive_load};
    pub use semio_s_artifact_cad_cad_editor_fixture_history::settle_history_verb;
}

#[path = "../../📥️import-and-progress/🦀️.rs"]
mod import_and_progress;

#[path = "../../🗺️document-copy/🦀️.rs"]
mod document_copy;
