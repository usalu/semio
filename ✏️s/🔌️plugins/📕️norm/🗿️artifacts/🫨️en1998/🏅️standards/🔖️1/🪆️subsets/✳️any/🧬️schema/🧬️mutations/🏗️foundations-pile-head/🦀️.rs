//! 🏗️ EN 1998 foundations pile head mutation leaves: pile head shear n, pile head fixed, pile upper vs m s.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-foundation-pile-head-shear-n/🦀️.rs"]
pub mod change_foundation_pile_head_shear_n;
#[path = "../✏️change-foundation-pile-axial-load-n/🦀️.rs"]
pub mod change_foundation_pile_axial_load_n;
#[path = "../✏️change-foundation-pile-head-fixed/🦀️.rs"]
pub mod change_foundation_pile_head_fixed;
#[path = "../✏️change-foundation-pile-up-vs-ms/🦀️.rs"]
pub mod change_foundation_pile_up_vs_m_s;
#[path = "../✏️change-foundation-pile-low-vs-ms/🦀️.rs"]
pub mod change_foundation_pile_low_vs_m_s;
#[path = "../✏️change-foundation-pile-moment-rd-nm/🦀️.rs"]
pub mod change_foundation_pile_moment_rd_nm;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations pile head mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsPileHeadMutation {
    ChangeFoundationPileHeadShearN(change_foundation_pile_head_shear_n::ChangeFoundationPileHeadShearN),
    ChangeFoundationPileAxialLoadN(change_foundation_pile_axial_load_n::ChangeFoundationPileAxialLoadN),
    ChangeFoundationPileHeadFixed(change_foundation_pile_head_fixed::ChangeFoundationPileHeadFixed),
    ChangeFoundationPileUpVsMS(change_foundation_pile_up_vs_m_s::ChangeFoundationPileUpVsMS),
    ChangeFoundationPileLowVsMS(change_foundation_pile_low_vs_m_s::ChangeFoundationPileLowVsMS),
    ChangeFoundationPileMomentRdNm(change_foundation_pile_moment_rd_nm::ChangeFoundationPileMomentRdNm),
}
