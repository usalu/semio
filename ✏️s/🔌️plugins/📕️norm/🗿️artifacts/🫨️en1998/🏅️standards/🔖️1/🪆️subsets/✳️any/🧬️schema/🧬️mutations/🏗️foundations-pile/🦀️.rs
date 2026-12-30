//! 🏗️ EN 1998 foundations pile mutation leaves: pile diameter m, pile length m, pile modulus pa.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-foundation-pile-diameter-m/🦀️.rs"]
pub mod change_foundation_pile_diameter_m;
#[path = "../✏️change-foundation-pile-length-m/🦀️.rs"]
pub mod change_foundation_pile_length_m;
#[path = "../✏️change-foundation-pile-modulus-pa/🦀️.rs"]
pub mod change_foundation_pile_modulus_pa;
#[path = "../✏️change-foundation-pile-ks-nm3/🦀️.rs"]
pub mod change_foundation_pile_ks_n_m3;
#[path = "../✏️change-foundation-pile-iface-m/🦀️.rs"]
pub mod change_foundation_pile_iface_m;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations pile mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsPileMutation {
    ChangeFoundationPileDiameterM(change_foundation_pile_diameter_m::ChangeFoundationPileDiameterM),
    ChangeFoundationPileLengthM(change_foundation_pile_length_m::ChangeFoundationPileLengthM),
    ChangeFoundationPileModulusPa(change_foundation_pile_modulus_pa::ChangeFoundationPileModulusPa),
    ChangeFoundationPileKsNM3(change_foundation_pile_ks_n_m3::ChangeFoundationPileKsNM3),
    ChangeFoundationPileIfaceM(change_foundation_pile_iface_m::ChangeFoundationPileIfaceM),
}
