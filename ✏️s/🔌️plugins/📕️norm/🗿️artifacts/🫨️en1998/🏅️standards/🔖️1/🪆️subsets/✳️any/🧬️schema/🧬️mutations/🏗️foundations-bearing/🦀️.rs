//! 🏗️ EN 1998 foundations bearing mutation leaves: liq layer thickness m, footing width m, bearing axial n.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-foundation-liq-layer-m/🦀️.rs"]
pub mod change_foundation_liq_layer_m;
#[path = "../✏️change-foundation-footing-width-m/🦀️.rs"]
pub mod change_foundation_footing_width_m;
#[path = "../✏️change-foundation-bear-axial-n/🦀️.rs"]
pub mod change_foundation_bear_axial_n;
#[path = "../✏️change-foundation-bear-shear-n/🦀️.rs"]
pub mod change_foundation_bear_shear_n;
#[path = "../✏️change-foundation-bear-moment-nm/🦀️.rs"]
pub mod change_foundation_bear_moment_nm;
#[path = "../✏️change-foundation-bearing-n-max-n/🦀️.rs"]
pub mod change_foundation_bearing_n_max_n;
#[path = "../✏️change-foundation-soil-phi-deg/🦀️.rs"]
pub mod change_foundation_soil_phi_deg;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations bearing mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsBearingMutation {
    ChangeFoundationLiqLayerM(change_foundation_liq_layer_m::ChangeFoundationLiqLayerM),
    ChangeFoundationFootingWidthM(change_foundation_footing_width_m::ChangeFoundationFootingWidthM),
    ChangeFoundationBearAxialN(change_foundation_bear_axial_n::ChangeFoundationBearAxialN),
    ChangeFoundationBearShearN(change_foundation_bear_shear_n::ChangeFoundationBearShearN),
    ChangeFoundationBearMomentNm(change_foundation_bear_moment_nm::ChangeFoundationBearMomentNm),
    ChangeFoundationBearingNMaxN(change_foundation_bearing_n_max_n::ChangeFoundationBearingNMaxN),
    ChangeFoundationSoilPhiDeg(change_foundation_soil_phi_deg::ChangeFoundationSoilPhiDeg),
}
