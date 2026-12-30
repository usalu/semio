//! 🌱️ EN 1997 foundational geotechnical parts, actions, ground derivation and input evidence.

use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1997_model::{En1997Snapshot, FoundationLoadCase, SoilLayer, SpreadFoundation};
use semio_s_plugin_norm_compliance::{CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};

pub use semio_s_artifact_norm_en1997_checks_catalogue::*;

#[path = "../📐️geotechnical-parts/🦀️.rs"]
pub mod geotechnical_parts;
pub use geotechnical_parts::*;

#[path = "../🪨️layer-and-duplicate-id-helpers/🦀️.rs"]
pub mod layer_and_duplicate_id_helpers;
pub use layer_and_duplicate_id_helpers::*;

#[path = "../🌊️variable-actions/🦀️.rs"]
pub mod variable_actions;
pub use variable_actions::*;

#[path = "../🕳️missing-inputs/🦀️.rs"]
pub mod missing_inputs;

#[path = "../🧩️stand-ins/🦀️.rs"]
pub mod stand_ins;

#[path = "../🎯️ground-derivation/🦀️.rs"]
pub mod ground_derivation;

