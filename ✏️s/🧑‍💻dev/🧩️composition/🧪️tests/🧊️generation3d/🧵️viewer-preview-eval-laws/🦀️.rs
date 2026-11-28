//! 🧵️ Viewer preview-eval laws: the preview-eval laws and the serial-lock discipline, which spans the editor and viewer harness doors.
#![allow(dead_code, unused_imports)]

include!("../🦀️.rs");

#[path = "../🧪️tests/🔒️serial-lock-discipline/🦀️.rs"]
pub(crate) mod serial_lock_discipline;

#[path = ".."]
mod editor_domain {
include!("../📥️editor-imports/🦀️.rs");
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod editor_laws;
}

#[path = ".."]
mod viewer_domain {
include!("../📥️viewer-imports/🦀️.rs");
pub(crate) mod viewer_laws {
include!("../🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🧰️context/🦀️.rs");
}
}

#[path = ".."]
mod preview_eval_tests_laws {
use super::*;
use semio_s_artifact_procedural_3d_preview_eval::*;
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs"]
mod laws;
}
