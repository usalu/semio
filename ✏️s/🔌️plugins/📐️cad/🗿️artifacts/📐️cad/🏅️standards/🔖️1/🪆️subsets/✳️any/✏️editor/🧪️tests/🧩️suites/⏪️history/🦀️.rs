//! 🧩️ History, convergence and forest/mesh/schema laws of the CAD editor, linked as the `cad_editor_history` test executable of `semio-s-artifact-cad-cad-editor` (a former submodule group of the lib test binary).
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_history::{assert_undo_redo_round_trip, settle_history_verb};
    pub use semio_s_artifact_cad_cad_editor_fixture_media::load_document;

    #[test]
    fn closes_mid_reserved_commit() {
        semio_s_artifact_cad_cad_editor_fixture_history::closes_mid_reserved_commit();
    }

    #[test]
    fn history_edit_inputs_resolve() {
        semio_s_artifact_cad_cad_editor_fixture_history::history_edit_inputs_resolve();
    }

    #[test]
    fn documents_reload_identically() {
        semio_s_artifact_cad_cad_editor_fixture_history::documents_reload_identically();
    }

    #[test]
    fn child_history_edits_end_to_end() {
        semio_s_artifact_cad_cad_editor_fixture_history::child_history_edits_end_to_end();
    }

    mod quick {
        #[test]
        fn history_edits_end_to_end() {
            ::semio_s_artifact_cad_cad_editor_fixture_history::history_edits_end_to_end();
        }

        #[test]
        fn conflict_history_edits_end_to_end() {
            ::semio_s_artifact_cad_cad_editor_fixture_history::conflict_history_edits_end_to_end();
        }
    }
}

#[path = "../../🔬️unit/⏪️history-and-convergence/🦀️.rs"]
mod history_and_convergence;
#[path = "../../🔬️unit/🌲️forest-mesh-and-schema/🦀️.rs"]
mod forest_mesh_and_schema;
