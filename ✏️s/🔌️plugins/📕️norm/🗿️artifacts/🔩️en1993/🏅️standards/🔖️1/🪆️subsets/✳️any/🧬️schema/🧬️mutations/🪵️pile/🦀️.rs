//! 🪵️ EN 1993 pile mutation leaves: section id, material id, driving stress and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪵️change-pile-section-id/🦀️.rs"]
pub mod change_pile_section_id;
#[path = "../🪵️change-pile-material-id/🦀️.rs"]
pub mod change_pile_material_id;
#[path = "../🪵️change-pile-driving-stress/🦀️.rs"]
pub mod change_pile_driving_stress;
#[path = "../🪵️change-pile-embedded-length/🦀️.rs"]
pub mod change_pile_embedded_length;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_pile_more::{change_pile_shaft_perimeter, change_pile_environment, change_pile_design_life, change_pile_wall_thickness};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪵️pile` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PileMutation {
    ChangePileSectionId(change_pile_section_id::ChangePileSectionId),
    ChangePileMaterialId(change_pile_material_id::ChangePileMaterialId),
    ChangePileDrivingStress(change_pile_driving_stress::ChangePileDrivingStress),
    ChangePileEmbeddedLength(change_pile_embedded_length::ChangePileEmbeddedLength),
}
//#endregion 🔖️Group
