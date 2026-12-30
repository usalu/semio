//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-seismic-slope-governing-layer-id/🦀️.rs"]
pub mod change_seismic_slope_governing_layer_id;
#[path = "../✏️change-foundation-area-m2/🦀️.rs"]
pub mod change_foundation_area_m2;
#[path = "../✏️change-foundation-p-rd-pa/🦀️.rs"]
pub mod change_foundation_p_rd_pa;
#[path = "../✏️change-foundation-passive-resistance-n/🦀️.rs"]
pub mod change_foundation_passive_resistance_n;
#[path = "../✏️change-foundation-k-foundation/🦀️.rs"]
pub mod change_foundation_k_foundation;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsMoreMutation {
    ChangeSeismicSlopeGoverningLayerId(change_seismic_slope_governing_layer_id::ChangeSeismicSlopeGoverningLayerId),
    ChangeFoundationAreaM2(change_foundation_area_m2::ChangeFoundationAreaM2),
    ChangeFoundationPRdPa(change_foundation_p_rd_pa::ChangeFoundationPRdPa),
    ChangeFoundationPassiveResistanceN(change_foundation_passive_resistance_n::ChangeFoundationPassiveResistanceN),
    ChangeFoundationKFoundation(change_foundation_k_foundation::ChangeFoundationKFoundation),
}
