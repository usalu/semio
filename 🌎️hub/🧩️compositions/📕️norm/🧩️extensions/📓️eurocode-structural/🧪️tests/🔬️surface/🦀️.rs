//! 🧪️ Surface laws and example-roster laws for the families this plugin owns (contract §2.5).

const ARTIFACTS_ROOT: &str = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts";

include!("../../../../🧪️tests/🧰️laws/🔬️surface/🦀️.rs");

surface_law!(en1992_surface_laws_hold, semio_s_artifact_norm_en1992_editor::En1992PlayApp, semio_s_artifact_norm_en1992_viewer::En1992Viewer);
surface_law!(en1993_surface_laws_hold, semio_s_artifact_norm_en1993_editor::En1993PlayApp, semio_s_artifact_norm_en1993_viewer::En1993Viewer);
surface_law!(en1994_surface_laws_hold, semio_s_artifact_norm_en1994_editor::En1994PlayApp, semio_s_artifact_norm_en1994_viewer::En1994Viewer);

roster_examples_case!(en1992_roster_examples_all_load, semio_s_artifact_norm_en1992_editor::En1992PlayApp, semio_s_artifact_norm_en1992_model::En1992Snapshot, "🏛️en1992");
roster_examples_case!(en1993_roster_examples_all_load, semio_s_artifact_norm_en1993_editor::En1993PlayApp, semio_s_artifact_norm_en1993_model::En1993Snapshot, "🔩️en1993");
roster_examples_case!(en1994_roster_examples_all_load, semio_s_artifact_norm_en1994_editor::En1994PlayApp, semio_s_artifact_norm_en1994_model::En1994Snapshot, "🧩️en1994");
