//! 🧩️ Forest, mesh and schema laws of the CAD editor, linked as the `cad_editor_history_forest` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_history::{assert_undo_redo_round_trip, settle_history_verb};
    pub use semio_s_artifact_cad_cad_editor_fixture_media::load_document;
}

#[path = "../../🔬️unit/🌲️forest-mesh-and-schema/🦀️.rs"]
mod forest_mesh_and_schema;
