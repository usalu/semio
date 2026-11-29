//! 🏠 EN 1991 roof content mutation leaves: roof c e, roof c t, roof has parapet and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏠️change-roof-roof-type/🦀️.rs"]
pub mod change_roof_roof_type;
#[path = "../🏠️change-roof-ce/🦀️.rs"]
pub mod change_roof_c_e;
#[path = "../🏠️change-roof-ct/🦀️.rs"]
pub mod change_roof_c_t;
#[path = "../🏠️change-roof-has-parapet/🦀️.rs"]
pub mod change_roof_has_parapet;
#[path = "../🏠️change-roof-multi-span/🦀️.rs"]
pub mod change_roof_multi_span;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the roof content mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RoofContentMutation {
    ChangeRoofRoofType(change_roof_roof_type::ChangeRoofRoofType),
    ChangeRoofCE(change_roof_c_e::ChangeRoofCE),
    ChangeRoofCT(change_roof_c_t::ChangeRoofCT),
    ChangeRoofHasParapet(change_roof_has_parapet::ChangeRoofHasParapet),
    ChangeRoofMultiSpan(change_roof_multi_span::ChangeRoofMultiSpan),
}
