//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➖remove-characteristic-basis/🦀️.rs"]
pub mod remove_characteristic_basis;
#[path = "../➖remove-ground-investigation/🦀️.rs"]
pub mod remove_ground_investigation;
#[path = "../➖remove-pile-group/🦀️.rs"]
pub mod remove_pile_group;
#[path = "../➕insert-characteristic-basis/🦀️.rs"]
pub mod insert_characteristic_basis;
#[path = "../➕insert-ground-investigation/🦀️.rs"]
pub mod insert_ground_investigation;
#[path = "../➕insert-pile-group/🦀️.rs"]
pub mod insert_pile_group;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🔬️investigation-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum InvestigationMoreMutation {
    InsertPileGroup(insert_pile_group::InsertPileGroup),
    RemovePileGroup(remove_pile_group::RemovePileGroup),
    InsertCharacteristicBasis(insert_characteristic_basis::InsertCharacteristicBasis),
    RemoveCharacteristicBasis(remove_characteristic_basis::RemoveCharacteristicBasis),
    InsertGroundInvestigation(insert_ground_investigation::InsertGroundInvestigation),
    RemoveGroundInvestigation(remove_ground_investigation::RemoveGroundInvestigation),
}
//#endregion 🔖️Group
