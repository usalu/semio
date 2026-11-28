//! 🧱️ EN 1993 plated panel mutation leaves: patch moment, patch moment resistance, bending moment and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-patch-moment/🦀️.rs"]
pub mod change_plated_patch_moment;
#[path = "../🧱️change-plated-patch-moment-res/🦀️.rs"]
pub mod change_plated_patch_moment_res;
#[path = "../🧱️change-plated-bending-moment/🦀️.rs"]
pub mod change_plated_bending_moment;
#[path = "../🧱️change-plated-plastic-moment/🦀️.rs"]
pub mod change_plated_plastic_moment;
#[path = "../🧱️change-plated-flange-moment/🦀️.rs"]
pub mod change_plated_flange_moment;
#[path = "../🧱️change-plated-shear-force/🦀️.rs"]
pub mod change_plated_shear_force;
#[path = "../🧱️change-plated-trans-stiff-inert/🦀️.rs"]
pub mod change_plated_trans_stiff_inert;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-patch-moment` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedPatchMomentMutation {
    ChangePlatedPatchMoment(change_plated_patch_moment::ChangePlatedPatchMoment),
    ChangePlatedPatchMomentRes(change_plated_patch_moment_res::ChangePlatedPatchMomentRes),
    ChangePlatedBendingMoment(change_plated_bending_moment::ChangePlatedBendingMoment),
    ChangePlatedPlasticMoment(change_plated_plastic_moment::ChangePlatedPlasticMoment),
    ChangePlatedFlangeMoment(change_plated_flange_moment::ChangePlatedFlangeMoment),
    ChangePlatedShearForce(change_plated_shear_force::ChangePlatedShearForce),
    ChangePlatedTransStiffInert(change_plated_trans_stiff_inert::ChangePlatedTransStiffInert),
}
//#endregion 🔖️Group
