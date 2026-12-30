//! 🧪️ Surface laws and example-roster laws for the families this plugin owns (contract §2.5).

const ARTIFACTS_ROOT: &str = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts";

include!("../../../../🧪️tests/🧰️laws/🔬️surface/🦀️.rs");

surface_law!(en1990_surface_laws_hold, semio_s_artifact_norm_en1990_editor::En1990PlayApp, semio_s_artifact_norm_en1990_viewer::En1990Viewer);
surface_law!(en1991_surface_laws_hold, semio_s_artifact_norm_en1991_editor::En1991PlayApp, semio_s_artifact_norm_en1991_viewer::En1991Viewer);
roster_examples_case!(en1990_roster_examples_all_load, semio_s_artifact_norm_en1990_editor::En1990PlayApp, semio_s_artifact_norm_en1990_model::En1990Snapshot, "⚖️en1990");
roster_examples_case!(en1991_roster_examples_all_load, semio_s_artifact_norm_en1991_editor::En1991PlayApp, semio_s_artifact_norm_en1991_model::En1991Snapshot, "🏋️en1991");
