//! 🧱️ EN 1993 plated panel mutation leaves: stiffener inertia, stiffener area, stiffener eccentricity and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-stiffener-inertia/🦀️.rs"]
pub mod change_plated_stiffener_inertia;
#[path = "../🧱️change-plated-stiffener-area/🦀️.rs"]
pub mod change_plated_stiffener_area;
#[path = "../🧱️change-plated-stiffener-ecc/🦀️.rs"]
pub mod change_plated_stiffener_ecc;
#[path = "../🧱️change-plated-stiffener-alpha/🦀️.rs"]
pub mod change_plated_stiffener_alpha;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_plated_stiffener_more::{change_plated_compression_stress, change_plated_half_width, change_plated_equivalent_span, change_plated_hogging};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-stiffener` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedStiffenerMutation {
    ChangePlatedStiffenerInertia(change_plated_stiffener_inertia::ChangePlatedStiffenerInertia),
    ChangePlatedStiffenerArea(change_plated_stiffener_area::ChangePlatedStiffenerArea),
    ChangePlatedStiffenerEcc(change_plated_stiffener_ecc::ChangePlatedStiffenerEcc),
    ChangePlatedStiffenerAlpha(change_plated_stiffener_alpha::ChangePlatedStiffenerAlpha),
}
//#endregion 🔖️Group
