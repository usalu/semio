//! ⚓️ EN 1997 anchor mutation leaves: bond stress, design force, tendon yield force and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚓️change-anchor-bond-stress/🦀️.rs"]
pub mod change_anchor_bond_stress;
#[path = "../⚓️change-anchor-design-force/🦀️.rs"]
pub mod change_anchor_design_force;
#[path = "../⚓️change-anchor-tendon-yield-force/🦀️.rs"]
pub mod change_anchor_tendon_yield_force;
#[path = "../⚓️change-anchor-min-free-length/🦀️.rs"]
pub mod change_anchor_min_free_length;
#[path = "../⚓️change-anchor-test-factor/🦀️.rs"]
pub mod change_anchor_test_factor;
#[path = "../⚓️change-anchor-spacing/🦀️.rs"]
pub mod change_anchor_spacing;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `⚓️anchor-proof` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AnchorProofMutation {
    ChangeAnchorBondStress(change_anchor_bond_stress::ChangeAnchorBondStress),
    ChangeAnchorDesignForce(change_anchor_design_force::ChangeAnchorDesignForce),
    ChangeAnchorTendonYieldForce(change_anchor_tendon_yield_force::ChangeAnchorTendonYieldForce),
    ChangeAnchorMinFreeLength(change_anchor_min_free_length::ChangeAnchorMinFreeLength),
    ChangeAnchorTestFactor(change_anchor_test_factor::ChangeAnchorTestFactor),
    ChangeAnchorSpacing(change_anchor_spacing::ChangeAnchorSpacing),
}
//#endregion 🔖️Group
