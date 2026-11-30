//! 🧩️ View model, rendered scene and demo-session laws of the CAD editor, linked as the `cad_editor_view` test executable of `semio-s-artifact-cad-cad-editor` (a former submodule group of the lib test binary).
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_view::render_registered_fixture_app;
}

#[path = "../../🔬️unit/👁️view-model/🦀️.rs"]
mod view_model;
#[path = "../../🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs"]
mod rendered_scene_and_manifest;
#[path = "../../../📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
mod example;
