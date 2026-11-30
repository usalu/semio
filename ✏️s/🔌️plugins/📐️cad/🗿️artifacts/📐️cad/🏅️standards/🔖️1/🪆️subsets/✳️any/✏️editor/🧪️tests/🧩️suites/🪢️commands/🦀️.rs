//! 🧩️ Command, retained-lane, contribution, engagement and member-authority laws of the CAD editor, linked as the `cad_editor_commands` test executable of `semio-s-artifact-cad-cad-editor` (a former submodule group of the lib test binary).
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_media::{admit_document_archive_load, settle_document_archive_load};
}

#[path = "../../🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs"]
mod command_fixtures_and_retained_lanes;
#[path = "../../🔬️unit/⚙️operations-and-file-effects/🦀️.rs"]
mod operations_and_file_effects;
#[path = "../../🔬️unit/🧩️contributions/🦀️.rs"]
mod contributions;
#[path = "../../🔬️unit/🎮️engagement-and-import/🦀️.rs"]
mod engagement_and_import;
#[path = "../../🔬️unit/🎚️engagement-commit-and-render-probes/🦀️.rs"]
mod engagement_commit_and_render_probes;

include!("../../📦️member-authority/🦀️.rs");
