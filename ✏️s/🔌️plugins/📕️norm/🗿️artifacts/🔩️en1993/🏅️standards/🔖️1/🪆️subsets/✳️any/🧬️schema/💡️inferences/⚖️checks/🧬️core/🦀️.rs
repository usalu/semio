//! 🧬️ EN 1993 checks core: shared compliance helpers, scope and structure helpers.

#![allow(async_fn_in_trait)]
#![allow(unused_imports)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1993_model::{LoadCase, SteelJoint, SteelMaterial, SteelMember, SteelSection, TowerLeg};

//#region 🔖️ComplianceHelpers
/// 📐️ Pure EN 1993 compliance helpers — hierarchical subject, computed χ/χ_LT, remedies.
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef, UnitId};
pub use semio_s_plugin_norm_compliance::record_ndp_reads;
use semio_s_artifact_norm_en1993_model::rolled_heb_catalogue;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

pub use semio_s_artifact_norm_en1993_checks_domain::*;
pub use semio_s_artifact_norm_en1993_checks_frame_context::*;

pub fn subject_member(member: &SteelMember, path: &str) -> SubjectRef {
    let de_label = format!("Bauteil {} ({})", member.id, member.label);
    SubjectRef::new(&member.id, path, loc(&member.label, &de_label))
}

pub fn subject_joint(joint: &SteelJoint, path: &str) -> SubjectRef {
    SubjectRef::new(&joint.id, path, loc(&format!("Joint {}", joint.id), &format!("Anschluss {}", joint.id)))
}

/// 🔢️ A number of the registry in German notation for an explanation.
pub fn german(value: f64) -> String {
    value.to_string().replace('.', ",")
}

pub fn force_n(n: f64) -> Quantity {
    Quantity::new(QuantityKind::Force, n)
}

pub fn moment_nm(m: f64) -> Quantity {
    Quantity::new(QuantityKind::Moment, m)
}

pub fn stress_pa(s: f64) -> Quantity {
    Quantity::new(QuantityKind::Stress, s)
}

pub fn length_m(l: f64) -> Quantity {
    Quantity::length_m(l)
}

pub fn area_m2(a: f64) -> Quantity {
    Quantity::area_m2(a)
}

pub fn dimensionless(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}

pub use semio_s_plugin_norm_compliance::{celsius_ratio, rated_in_celsius, temperature_c};

/// 🎯️ Restricts the per-row check loops to one row: `(scope tag, id)`; the default admits every row, `nothing` admits none.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scope<'a>(Option<(&'a str, &'a str)>, bool);

impl<'a> Scope<'a> {
    pub fn row(tag: &'a str, id: &'a str) -> Self {
        Self(Some((tag, id)), false)
    }

    pub fn nothing() -> Self {
        Self(None, true)
    }

    pub fn includes(&self, tag: &str, id: &str) -> bool {
        !self.1 && self.0.is_none_or(|(t, i)| t == tag && i == id)
    }

    /// 🚪️ Enters the row when the scope covers it: the NDP reads no check of the previous row cited are discarded, so a check cites exactly the NDPs its own row read, in the unit fold and the full run alike.
    pub fn admits(&self, tag: &str, id: &str) -> bool {
        let covered = self.includes(tag, id);
        if covered {
            let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        }
        covered
    }
}

pub use semio_s_artifact_norm_en1993_clauses as clauses;

pub use semio_s_artifact_norm_en1993_checks_catalogue as case_catalogue;
pub use semio_s_artifact_norm_en1993_parts::*;

#[path = "../🏷️choice-names/🦀️.rs"]
pub mod choice_names;
pub use choice_names::*;

#[path = "../🧩️stand-ins/🦀️.rs"]
pub mod stand_ins;

#[path = "../🗃️section-analysis/🦀️.rs"]
pub mod section_analysis;

#[path = "../🧯️senseless-values/🦀️.rs"]
pub mod senseless_values;

//#endregion 🔖️ComplianceHelpers
