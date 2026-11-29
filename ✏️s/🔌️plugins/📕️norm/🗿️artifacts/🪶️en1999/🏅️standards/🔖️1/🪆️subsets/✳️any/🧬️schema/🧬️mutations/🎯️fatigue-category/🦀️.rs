//! 🎯️ EN 1999 fatigue detail site mutation leaves: member id, element id, detail category and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🎯️change-category-member-id/🦀️.rs"]
pub mod change_category_member_id;
#[path = "../🎯️change-category-element-id/🦀️.rs"]
pub mod change_category_element_id;
#[path = "../🎯️change-category-detail-category/🦀️.rs"]
pub mod change_category_detail_category;
#[path = "../🎯️change-category-detail-type/🦀️.rs"]
pub mod change_category_detail_type;
#[path = "../🎯️change-category-location-x/🦀️.rs"]
pub mod change_category_location_x;
#[path = "../🎯️change-category-m1/🦀️.rs"]
pub mod change_category_m1;
#[path = "../🎯️change-category-m2/🦀️.rs"]
pub mod change_category_m2;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the fatigue category mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FatigueCategoryMutation {
    ChangeCategoryMemberId(change_category_member_id::ChangeCategoryMemberId),
    ChangeCategoryElementId(change_category_element_id::ChangeCategoryElementId),
    ChangeCategoryDetailCategory(change_category_detail_category::ChangeCategoryDetailCategory),
    ChangeCategoryDetailType(change_category_detail_type::ChangeCategoryDetailType),
    ChangeCategoryLocationX(change_category_location_x::ChangeCategoryLocationX),
    ChangeCategoryM1(change_category_m1::ChangeCategoryM1),
    ChangeCategoryM2(change_category_m2::ChangeCategoryM2),
}
