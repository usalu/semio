//! 🧱️ EN 1993 plated panel mutation leaves: flange induced k, flange area, stress x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-flange-induced-k/🦀️.rs"]
pub mod change_plated_flange_induced_k;
#[path = "../🧱️change-plated-flange-area/🦀️.rs"]
pub mod change_plated_flange_area;
#[path = "../🧱️change-plated-stress-x/🦀️.rs"]
pub mod change_plated_stress_x;
#[path = "../🧱️change-plated-stress-z/🦀️.rs"]
pub mod change_plated_stress_z;
#[path = "../🧱️change-plated-shear-stress/🦀️.rs"]
pub mod change_plated_shear_stress;
#[path = "../🧱️change-plated-alpha-cr/🦀️.rs"]
pub mod change_plated_alpha_cr;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-flange` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedFlangeMutation {
    ChangePlatedFlangeInducedK(change_plated_flange_induced_k::ChangePlatedFlangeInducedK),
    ChangePlatedFlangeArea(change_plated_flange_area::ChangePlatedFlangeArea),
    ChangePlatedStressX(change_plated_stress_x::ChangePlatedStressX),
    ChangePlatedStressZ(change_plated_stress_z::ChangePlatedStressZ),
    ChangePlatedShearStress(change_plated_shear_stress::ChangePlatedShearStress),
    ChangePlatedAlphaCr(change_plated_alpha_cr::ChangePlatedAlphaCr),
}
//#endregion 🔖️Group
