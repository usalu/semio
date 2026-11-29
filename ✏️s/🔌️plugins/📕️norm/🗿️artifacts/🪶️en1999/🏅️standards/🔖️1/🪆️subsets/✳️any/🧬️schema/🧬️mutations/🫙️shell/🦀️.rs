//! 🫙 EN 1999 shell mutation leaves: material id, radius, thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🫙️change-shell-material-id/🦀️.rs"]
pub mod change_shell_material_id;
#[path = "../🫙️change-shell-radius/🦀️.rs"]
pub mod change_shell_radius;
#[path = "../🫙️change-shell-thickness/🦀️.rs"]
pub mod change_shell_thickness;
#[path = "../🫙️change-shell-length/🦀️.rs"]
pub mod change_shell_length;
#[path = "../🫙️change-shell-welded/🦀️.rs"]
pub mod change_shell_welded;
#[path = "../🫙️change-shell-fabrication-class/🦀️.rs"]
pub mod change_shell_fabrication_class;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the shell mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ShellMutation {
    ChangeShellMaterialId(change_shell_material_id::ChangeShellMaterialId),
    ChangeShellRadius(change_shell_radius::ChangeShellRadius),
    ChangeShellThickness(change_shell_thickness::ChangeShellThickness),
    ChangeShellLength(change_shell_length::ChangeShellLength),
    ChangeShellWelded(change_shell_welded::ChangeShellWelded),
    ChangeShellFabricationClass(change_shell_fabrication_class::ChangeShellFabricationClass),
}
