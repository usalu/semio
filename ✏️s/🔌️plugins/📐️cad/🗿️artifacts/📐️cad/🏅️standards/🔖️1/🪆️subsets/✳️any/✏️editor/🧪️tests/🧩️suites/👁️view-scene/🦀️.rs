//! 🧩️ Rendered scene and manifest laws of the CAD editor, linked as the `cad_editor_view_scene` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_view::render_registered_fixture_app;
}

#[path = "../../🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs"]
mod rendered_scene_and_manifest;
