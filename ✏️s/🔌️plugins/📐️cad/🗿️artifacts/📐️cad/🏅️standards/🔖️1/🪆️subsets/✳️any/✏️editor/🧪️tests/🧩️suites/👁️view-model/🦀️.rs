//! 🧩️ View-model laws of the CAD editor, linked as the `cad_editor_view_model` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_view::render_registered_fixture_app;
}

#[path = "../../🔬️unit/👁️view-model/🦀️.rs"]
mod view_model;
