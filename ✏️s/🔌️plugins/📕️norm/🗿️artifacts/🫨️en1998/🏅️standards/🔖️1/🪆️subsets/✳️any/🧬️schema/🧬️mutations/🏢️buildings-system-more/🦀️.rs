//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-system-q0/🦀️.rs"]
pub mod change_system_q0;
#[path = "../✏️change-system-alpha-u-over-alpha1/🦀️.rs"]
pub mod change_system_alpha_u_over_alpha_1;
#[path = "../✏️change-system-kw/🦀️.rs"]
pub mod change_system_k_w;
#[path = "../➕️insert-system/🦀️.rs"]
pub mod insert_system;
#[path = "../➖️remove-system/🦀️.rs"]
pub mod remove_system;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings system more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsSystemMoreMutation {
    ChangeSystemQ0(change_system_q0::ChangeSystemQ0),
    ChangeSystemAlphaUOverAlpha1(change_system_alpha_u_over_alpha_1::ChangeSystemAlphaUOverAlpha1),
    ChangeSystemKW(change_system_k_w::ChangeSystemKW),
    InsertSystem(insert_system::InsertSystem),
    RemoveSystem(remove_system::RemoveSystem),
}
