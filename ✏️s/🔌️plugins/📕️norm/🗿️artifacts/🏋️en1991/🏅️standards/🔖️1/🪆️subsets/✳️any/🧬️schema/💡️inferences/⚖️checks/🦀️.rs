//! ⚖️ EN 1991 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::AnnexChoice;

//#region 🔖️ComplianceHelpers
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};

pub use semio_s_artifact_norm_en1991_checks_parts::*;

pub use semio_s_artifact_norm_en1991_spec_trace as spec_trace;

/// 📄️ The check families that belong to the document as a whole (invalid-input and integrity notes of the scalars, and the `none` notes of a structure the document does not claim); they have no 3D owner and select the global badge.
pub const DOCUMENT_CHECKS: &[&str] = &[
    "en1991.input.", "en1991.integrity.", "en1991.1-1.imposed.none", "en1991.1-1.self-weight.none", "en1991.1-2.fire.none", "en1991.1-3.snow.none", "en1991.1-4.wind.none", "en1991.1-6.construction", "en1991.1-7.accidental.none", "en1991.2.bridge.none", "en1991.3.crane.none", "en1991.4.silo.none",
];

#[path = "📇️catalogue/🦀️.rs"]
pub mod catalogue;
//#endregion 🔖️ComplianceHelpers

//#region 🧪️ComplianceTests
#[cfg(test)]
#[path = "../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;
//#endregion 🧪️ComplianceTests
