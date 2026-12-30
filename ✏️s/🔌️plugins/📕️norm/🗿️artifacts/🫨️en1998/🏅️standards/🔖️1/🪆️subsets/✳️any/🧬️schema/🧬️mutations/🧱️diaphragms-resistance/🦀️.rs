//! 🧱️ EN 1998 diaphragms resistance mutation leaves: span m, depth m, opening width m.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-diaphragm-span-m/🦀️.rs"]
pub mod change_diaphragm_span_m;
#[path = "../✏️change-diaphragm-depth-m/🦀️.rs"]
pub mod change_diaphragm_depth_m;
#[path = "../✏️change-diaphragm-opening-width-m/🦀️.rs"]
pub mod change_diaphragm_opening_width_m;
#[path = "../✏️change-diaphragm-shear-str-mpa/🦀️.rs"]
pub mod change_diaphragm_shear_str_mpa;
#[path = "../✏️change-diaphragm-chord-area-m2/🦀️.rs"]
pub mod change_diaphragm_chord_area_m2;
#[path = "../✏️change-diaphragm-chord-str-mpa/🦀️.rs"]
pub mod change_diaphragm_chord_str_mpa;
#[path = "../✏️change-diaphragm-gamma-d/🦀️.rs"]
pub mod change_diaphragm_gamma_d;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the diaphragms resistance mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum DiaphragmsResistanceMutation {
    ChangeDiaphragmSpanM(change_diaphragm_span_m::ChangeDiaphragmSpanM),
    ChangeDiaphragmDepthM(change_diaphragm_depth_m::ChangeDiaphragmDepthM),
    ChangeDiaphragmOpeningWidthM(change_diaphragm_opening_width_m::ChangeDiaphragmOpeningWidthM),
    ChangeDiaphragmShearStrMpa(change_diaphragm_shear_str_mpa::ChangeDiaphragmShearStrMpa),
    ChangeDiaphragmChordAreaM2(change_diaphragm_chord_area_m2::ChangeDiaphragmChordAreaM2),
    ChangeDiaphragmChordStrMpa(change_diaphragm_chord_str_mpa::ChangeDiaphragmChordStrMpa),
    ChangeDiaphragmGammaD(change_diaphragm_gamma_d::ChangeDiaphragmGammaD),
}
