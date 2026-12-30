//! 🧭️ EN 1993 input-domain and structure checks shared by the check producers.

use semio_s_artifact_norm_en1993_model::{En1993Snapshot, LoadCase, SteelJoint, SteelMaterial, SteelMember, SteelSection, TowerLeg, rolled_heb_catalogue};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
use semio_s_artifact_norm_en1993_checks_frame_context::frame_derived_effects;
pub use semio_s_artifact_norm_en1993_checks_frame_context::{loc, model_range};

pub use semio_s_artifact_norm_en1993_clauses as clauses;
pub use semio_s_artifact_norm_en1993_parts::*;

#[path = "../🧰️structure-helpers/🦀️.rs"]
pub mod structure_helpers;
pub use structure_helpers::*;
pub(crate) use structure_helpers::push_dangling_ref;

#[path = "../🕳️forgotten-entries/🦀️.rs"]
pub mod forgotten_entries;

#[path = "../🚫️input-domain/🦀️.rs"]
pub mod input_domain;
pub use input_domain::push_input_domain;

#[path = "../📏️input-bounds/🦀️.rs"]
pub mod input_bounds;
pub use input_bounds::{declared_bounds, DeclaredBound};

