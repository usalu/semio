//! 🪧️ Editor pane laws, linked once: the Koordinator pane smoke law, the transform tool laws and the three panel laws (inspection, artifact, catalogue) share ONE fixture support (`context`) in ONE test executable against the public editor API, instead of five executables that each linked the aggregate `semio-s-artifact-cad-cad` closure.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_plugin::ViewModel;
use semio_s_artifact_cad_cad_commands::node::add_node;
use semio_s_artifact_cad_cad_commands::model_definition::set_active_example;
use semio_s_artifact_cad_cad_editor::*;
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::cad_labels;
use semio_s_artifact_cad_cad_panels::document;

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_view::assert_pane_smoke_by_example;
}
use context::*;

#[path = "../🔬️unit/🪧️pane-smoke/🦀️.rs"]
mod pane_smoke;
#[path = "../../🎭️modes/✏️edit/🛠️tools/🧭️transform/🧪️tests/🔬️unit/🦀️.rs"]
mod transform_tool;
#[path = "../../📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs"]
mod panels_inspection;
#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod panels_artifact;
#[path = "../../📌️panels/🛍️catalogue/🧪️tests/🔬️unit/🦀️.rs"]
mod panels_catalogue;
