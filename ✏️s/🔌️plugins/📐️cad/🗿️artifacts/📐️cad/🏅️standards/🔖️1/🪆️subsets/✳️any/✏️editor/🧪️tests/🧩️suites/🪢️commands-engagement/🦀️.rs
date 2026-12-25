//! 🧩️ Engagement, import-action and commit/render-probe laws of the CAD editor, linked as the `cad_editor_commands_engagement` test executable of `semio-s-artifact-cad-cad-editor`.
include!("../../🧷️prelude/🦀️.rs");

mod context {
    pub use semio_s_artifact_cad_cad_editor_fixture_dispatch::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_actions::*;
    pub use semio_s_artifact_cad_cad_editor_fixture_history::settle_history_verb;
    pub use semio_s_artifact_cad_cad_editor_fixture_media::{admit_document_archive_load, settle_document_archive_load};
}

#[path = "../../🔬️unit/🎮️engagement-and-import/🦀️.rs"]
mod engagement_and_import;
#[path = "../../🔬️unit/🎚️engagement-commit-and-render-probes/🦀️.rs"]
mod engagement_commit_and_render_probes;
#[path = "../../🔬️unit/🧱️hosted-openings/🦀️.rs"]
mod hosted_openings;
#[path = "../../🔬️unit/🧠️caches-and-faults/🦀️.rs"]
mod caches_and_faults;
#[path = "../../🔬️unit/⏱️open-speed/🦀️.rs"]
mod open_speed;
#[path = "../../🔬️unit/🧩️component-picks/🦀️.rs"]
mod component_picks;
#[path = "../../🔬️unit/🔌️backbone-commits/🦀️.rs"]
mod backbone_commits;
#[path = "../../🔬️unit/📋️visibility-and-clipboard/🦀️.rs"]
mod visibility_and_clipboard;
