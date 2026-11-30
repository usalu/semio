//! 🌍️ EN 1997 design mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌍️change-annex/🦀️.rs"]
pub mod change_annex;
#[path = "../🧭️change-design-approach/🦀️.rs"]
pub mod change_design_approach;
#[path = "../📅️change-design-situation/🦀️.rs"]
pub mod change_design_situation;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_design_more::{change_geotechnical_category, change_groundwater_level, change_investigation_depth, change_structure_id};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🌍️design` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum DesignMutation {
    ChangeAnnex(change_annex::ChangeAnnex),
    ChangeDesignSituation(change_design_situation::ChangeDesignSituation),
    ChangeDesignApproach(change_design_approach::ChangeDesignApproach),
}
//#endregion 🔖️Group
