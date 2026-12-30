//! 🏢️ EN 1998 buildings mutation leaves: annex, building.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-building-drift-limit-class/🦀️.rs"]
pub mod change_building_drift_limit_class;
#[path = "../✏️change-building-nu/🦀️.rs"]
pub mod change_building_nu;
#[path = "../✏️change-building-multi-resisting-systems/🦀️.rs"]
pub mod change_building_multi_resisting_systems;
#[path = "../✏️change-building-claims-simple-masonry/🦀️.rs"]
pub mod change_building_claims_simple_masonry;
#[path = "../✏️change-building-accidental-ecc-ratio/🦀️.rs"]
pub mod change_building_accidental_ecc_ratio;
#[path = "../📎️change-annex/🦀️.rs"]
pub mod change_annex;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the annex building mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AnnexBuildingMutation {
    ChangeAnnex(change_annex::ChangeAnnex),
    ChangeBuildingDriftLimitClass(change_building_drift_limit_class::ChangeBuildingDriftLimitClass),
    ChangeBuildingNu(change_building_nu::ChangeBuildingNu),
    ChangeBuildingMultiResistingSystems(change_building_multi_resisting_systems::ChangeBuildingMultiResistingSystems),
    ChangeBuildingClaimsSimpleMasonry(change_building_claims_simple_masonry::ChangeBuildingClaimsSimpleMasonry),
    ChangeBuildingAccidentalEccRatio(change_building_accidental_ecc_ratio::ChangeBuildingAccidentalEccRatio),
}
