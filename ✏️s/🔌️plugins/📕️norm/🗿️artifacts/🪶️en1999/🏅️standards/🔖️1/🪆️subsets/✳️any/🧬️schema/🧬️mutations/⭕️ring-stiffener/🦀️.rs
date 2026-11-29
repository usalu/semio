//! ⭕️ EN 1999 ring stiffener mutation leaves: shell id, x, depth and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⭕️change-ring-shell-id/🦀️.rs"]
pub mod change_ring_shell_id;
#[path = "../⭕️change-ring-x/🦀️.rs"]
pub mod change_ring_x;
#[path = "../⭕️change-ring-depth/🦀️.rs"]
pub mod change_ring_depth;
#[path = "../⭕️change-ring-thickness/🦀️.rs"]
pub mod change_ring_thickness;
#[path = "../⭕️change-ring-internal/🦀️.rs"]
pub mod change_ring_internal;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the ring stiffener mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum RingStiffenerMutation {
    ChangeRingShellId(change_ring_shell_id::ChangeRingShellId),
    ChangeRingX(change_ring_x::ChangeRingX),
    ChangeRingDepth(change_ring_depth::ChangeRingDepth),
    ChangeRingThickness(change_ring_thickness::ChangeRingThickness),
    ChangeRingInternal(change_ring_internal::ChangeRingInternal),
}
