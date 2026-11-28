//! 🔥️ EN 1993 fire exposure mutation leaves: member id, rating, protection thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔥️change-fire-member-id/🦀️.rs"]
pub mod change_fire_member_id;
#[path = "../🔥️change-fire-rating/🦀️.rs"]
pub mod change_fire_rating;
#[path = "../🔥️change-fire-protection-thickness/🦀️.rs"]
pub mod change_fire_protection_thickness;
#[path = "../🔥️change-fire-section-factor/🦀️.rs"]
pub mod change_fire_section_factor;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_fire_exposure_more::{change_fire_mu0, change_fire_design_temperature, change_fire_prot_conductivity, change_fire_protection_density, change_fire_prot_specific_heat};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔥️fire-exposure` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FireExposureMutation {
    ChangeFireMemberId(change_fire_member_id::ChangeFireMemberId),
    ChangeFireRating(change_fire_rating::ChangeFireRating),
    ChangeFireProtectionThickness(change_fire_protection_thickness::ChangeFireProtectionThickness),
    ChangeFireSectionFactor(change_fire_section_factor::ChangeFireSectionFactor),
}
//#endregion 🔖️Group
