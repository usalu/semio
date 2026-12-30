//! 🧪️ Surface laws and example-roster laws for the families this plugin owns (contract §2.5).

const ARTIFACTS_ROOT: &str = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts";

include!("../../../../🧪️tests/🧰️laws/🔬️surface/🦀️.rs");

surface_law!(en1995_surface_laws_hold, semio_s_artifact_norm_en1995_editor::En1995PlayApp, semio_s_artifact_norm_en1995_viewer::En1995Viewer);
surface_law!(en1996_surface_laws_hold, semio_s_artifact_norm_en1996_editor::En1996PlayApp, semio_s_artifact_norm_en1996_viewer::En1996Viewer);
surface_law!(en1999_surface_laws_hold, semio_s_artifact_norm_en1999_editor::En1999PlayApp, semio_s_artifact_norm_en1999_viewer::En1999Viewer);

roster_examples_case!(en1995_roster_examples_all_load, semio_s_artifact_norm_en1995_editor::En1995PlayApp, semio_s_artifact_norm_en1995_model::En1995Snapshot, "🪵️en1995");
roster_examples_case!(en1996_roster_examples_all_load, semio_s_artifact_norm_en1996_editor::En1996PlayApp, semio_s_artifact_norm_en1996_model::En1996Snapshot, "🪨️en1996");
roster_examples_case!(en1999_roster_examples_all_load, semio_s_artifact_norm_en1999_editor::En1999PlayApp, semio_s_artifact_norm_en1999_model::En1999Snapshot, "🪶️en1999");
