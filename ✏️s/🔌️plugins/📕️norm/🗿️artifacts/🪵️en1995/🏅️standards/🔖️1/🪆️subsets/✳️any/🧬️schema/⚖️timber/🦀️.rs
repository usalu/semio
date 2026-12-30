//! 🪵 EN 1995-1-1 / DIN NA / 1-2 / 2 timber compliance formulas and check builders.

use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, Station, SubjectRef};
use semio_s_artifact_norm_en1995_model::{Bracing, BracingKind, BracingProduct, CaseRow, CharacteristicAction, ConnectionAction, Cutout, CutoutFace, CutoutKind, Deck, Diaphragm, DiaphragmKind, DiaphragmMethod, En1995Snapshot, Fastener, Floor, LaminationProduct, LayerOrientation, MemberRole, Panel, PanelLayer, Placement, PrestressBarProduct, SupportType, Taper, TaperKind, TensionSide, TimberConnection, TimberMember, TimberProduct, TimberProperties, Truss, TrussKind};

use semio_s_artifact_norm_en1995_schema_timber_validation::*;

#[path = "🌲️material-and-annex-factors/🦀️.rs"]
mod material_and_annex_factors;
pub use material_and_annex_factors::*;

#[path = "🔩️fasteners-and-johansen/🦀️.rs"]
mod fasteners_and_johansen;
pub use fasteners_and_johansen::*;

#[path = "🧮️load-combinations/🦀️.rs"]
mod load_combinations;
pub use load_combinations::*;

#[path = "📉️effect-profile/🦀️.rs"]
mod effect_profile;
pub use effect_profile::{row_shares, Profile};
use effect_profile::deflection_at;

#[path = "🧰️assessment-vocabulary/🦀️.rs"]
mod assessment_vocabulary;
pub use assessment_vocabulary::*;

use semio_s_artifact_norm_en1995_schema_timber_validation::input_gaps;
use input_gaps::*;

use semio_s_artifact_norm_en1995_schema_timber_validation::input_bounds;
pub use input_bounds::{declared_bounds, DeclaredBound, MODEL_COUNT_MAX};
use input_bounds::{connection_violations, entity_violations, member_violations, with_violations};

#[path = "🏗️structure-and-members/🦀️.rs"]
mod structure_and_members;
pub use structure_and_members::*;

#[path = "🧱️entities/🦀️.rs"]
mod entities;
pub use entities::*;

#[path = "🧮️units/🦀️.rs"]
mod units;
pub use units::*;

#[path = "🌉️bridge-and-connections/🦀️.rs"]
mod bridge_and_connections;
use bridge_and_connections::*;

pub use semio_s_artifact_norm_en1995_kernel::*;
