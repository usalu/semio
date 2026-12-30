//! 🧪️ Surface laws and example-roster laws for the families this plugin owns (contract §2.5).

const ARTIFACTS_ROOT: &str = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts";

include!("../../../../🧪️tests/🧰️laws/🔬️surface/🦀️.rs");

surface_law!(en1997_surface_laws_hold, semio_s_artifact_norm_en1997_editor::En1997PlayApp, semio_s_artifact_norm_en1997_viewer::En1997Viewer);
surface_law!(en1998_surface_laws_hold, semio_s_artifact_norm_en1998_editor::En1998PlayApp, semio_s_artifact_norm_en1998_viewer::En1998Viewer);
roster_examples_case!(en1997_roster_examples_all_load, semio_s_artifact_norm_en1997_editor::En1997PlayApp, semio_s_artifact_norm_en1997_model::En1997Snapshot, "🌍️en1997");
roster_examples_case!(en1998_roster_examples_all_load, semio_s_artifact_norm_en1998_editor::En1998PlayApp, semio_s_artifact_norm_en1998_model::En1998Snapshot, "🫨️en1998");
