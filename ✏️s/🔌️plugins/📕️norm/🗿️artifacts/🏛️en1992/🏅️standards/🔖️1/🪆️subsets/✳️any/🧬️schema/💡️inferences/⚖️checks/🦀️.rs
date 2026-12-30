//! ⚖️ EN 1992 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1992_model::{Anchor, DuctilityClass, En1992Snapshot, ExposureClass, FireRating, LoadCaseActions, MemberKind, RcMember, SupportCondition, TightnessClass};
use semio_s_plugin_norm_compliance::{ndp_is_verified, within_limit, record_ndp_reads, NDP_TABLE, AnnexChoice, CheckBuilder, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, Station, SubjectRef};

pub use semio_s_artifact_norm_en1992_checks_specials::*;

pub use semio_s_artifact_norm_en1992_spec_trace as spec_trace;

pub use semio_s_artifact_norm_en1992_checks_evidence::catalogue_registry;
pub use catalogue_registry::*;

//#region 🔖️ComplianceHelpers

// #region 🔖️NaDe

pub use semio_s_artifact_norm_en1992_checks_evidence::{names, na_de, part_1_1, part_1_2_fire, part_2, part_3_liquid, part_4};
use semio_s_artifact_norm_en1992_checks_evidence::{area_m2, clause_11, coded_rule, force_n, l, layer_path, length_m, member_path, member_ref, moment_nm, ndps, part_11, part_12, part_3, stress_pa, unsourced};

//#region 🔖️MemberEvaluate

use semio_s_artifact_norm_en1992_checks_evidence::input_bounds;
pub use input_bounds::{anchor_input_bounds, document_input_bounds, evaluate_document_inputs, member_input_bounds, refused_rows, InputBound};
use input_bounds::{bound_failures, comparable, member_bound_failures};

#[path = "📋️members/🦀️.rs"]
mod member_evaluation;
pub use member_evaluation::*;

#[path = "⚓️anchor-evaluation/🦀️.rs"]
mod anchor_evaluation;
pub use anchor_evaluation::*;

//#endregion 🔖️MemberEvaluate

/// 🧭 Field metadata hook for structured inputs editor (B2).
/// 🏷️ Prefer [`crate::field_meta::en1992_field_meta`] (B2 NormFieldMetaFn).
pub fn field_metadata() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    &[]
}

#[cfg(test)]
#[path = "🧪️tests/🩹️remedies/🦀️.rs"]
mod remedies_tests;
