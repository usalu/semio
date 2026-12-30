//! 🏢️ EN 1998 building storey stiffness mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-storey-centre-of-stiffness-xm/🦀️.rs"]
pub mod change_storey_centre_of_stiffness_x_m;
#[path = "../✏️change-storey-centre-of-stiffness-ym/🦀️.rs"]
pub mod change_storey_centre_of_stiffness_y_m;
#[path = "../✏️change-storey-drift-ym/🦀️.rs"]
pub mod change_storey_drift_y_m;
#[path = "../✏️change-storey-shear-resistance-n/🦀️.rs"]
pub mod change_storey_shear_resistance_n;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the storey stiffness mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum StoreyStiffnessMutation {
    ChangeStoreyCentreOfStiffnessXM(change_storey_centre_of_stiffness_x_m::ChangeStoreyCentreOfStiffnessXM),
    ChangeStoreyCentreOfStiffnessYM(change_storey_centre_of_stiffness_y_m::ChangeStoreyCentreOfStiffnessYM),
    ChangeStoreyDriftYM(change_storey_drift_y_m::ChangeStoreyDriftYM),
    ChangeStoreyShearResistanceN(change_storey_shear_resistance_n::ChangeStoreyShearResistanceN),
}
