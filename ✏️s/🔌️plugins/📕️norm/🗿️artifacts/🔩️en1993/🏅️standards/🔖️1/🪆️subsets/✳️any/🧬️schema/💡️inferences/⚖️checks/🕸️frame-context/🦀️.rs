//! 🕸️ EN 1993 combinations, joint stiffness and frame-derived effects.

use semio_s_artifact_norm_en1993_model::{En1993Snapshot, LoadCase, SteelJoint, SteelMaterial, SteelMember, SteelSection, TowerLeg, rolled_heb_catalogue};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef, UnitId};

pub use semio_s_artifact_norm_en1993_clauses as clauses;
pub use semio_s_artifact_norm_en1993_parts::*;

/// 🌐️ Creates bilingual copy for a check.
pub fn loc(en: &str, de: &str) -> LocalizedCopy { LocalizedCopy::new(en, de) }

#[path = "../🔢️model-range/🦀️.rs"]
pub mod model_range;

#[path = "../🧮️combinations/🦀️.rs"]
pub mod combinations;
pub use combinations::*;

#[path = "../🔗️special-checks/🔩️joint-row-model/🦀️.rs"]
pub mod joint_row_model;
pub use joint_row_model::{joint_row_summary, joint_secant, JointRowSummary};

#[path = "../🕸️frame-envelope/🦀️.rs"]
pub mod frame_envelope;
pub use frame_envelope::frame_derived_effects;
