//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➖️remove-joint/🦀️.rs"]
pub mod remove_joint;
#[path = "../➕️insert-tie-beam/🦀️.rs"]
pub mod insert_tie_beam;
#[path = "../➖️remove-tie-beam/🦀️.rs"]
pub mod remove_tie_beam;
#[path = "../➕️insert-seismic-slope/🦀️.rs"]
pub mod insert_seismic_slope;
#[path = "../➖️remove-seismic-slope/🦀️.rs"]
pub mod remove_seismic_slope;
#[path = "../➕️insert-joint/🦀️.rs"]
pub mod insert_joint;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members joints rest mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersJointsRestMutation {
    InsertJoint(insert_joint::InsertJoint),
    InsertTieBeam(insert_tie_beam::InsertTieBeam),
    InsertSeismicSlope(insert_seismic_slope::InsertSeismicSlope),
    RemoveJoint(remove_joint::RemoveJoint),
    RemoveTieBeam(remove_tie_beam::RemoveTieBeam),
    RemoveSeismicSlope(remove_seismic_slope::RemoveSeismicSlope),
}
