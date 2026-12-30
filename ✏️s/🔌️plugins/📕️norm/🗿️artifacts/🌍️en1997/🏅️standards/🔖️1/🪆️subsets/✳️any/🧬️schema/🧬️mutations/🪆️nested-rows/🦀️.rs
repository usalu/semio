//! 🪆 EN 1997 nested row mutation leaves: insert and remove of loadCases, variableActions, testProfiles, tests and points.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-load-case/🦀️.rs"]
pub mod insert_load_case;
#[path = "../➖️remove-load-case/🦀️.rs"]
pub mod remove_load_case;
#[path = "../➕️insert-variable-action/🦀️.rs"]
pub mod insert_variable_action;
#[path = "../➖️remove-variable-action/🦀️.rs"]
pub mod remove_variable_action;
#[path = "../➕️insert-test-profile/🦀️.rs"]
pub mod insert_test_profile;
#[path = "../➖️remove-test-profile/🦀️.rs"]
pub mod remove_test_profile;
#[path = "../➕️insert-pile-action/🦀️.rs"]
pub mod insert_pile_action;
#[path = "../➖️remove-pile-action/🦀️.rs"]
pub mod remove_pile_action;
#[path = "../➕️insert-uplift-action/🦀️.rs"]
pub mod insert_uplift_action;
#[path = "../➖️remove-uplift-action/🦀️.rs"]
pub mod remove_uplift_action;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_nested_rows_more::{insert_anchor_test, remove_anchor_test, insert_lab_point, remove_lab_point, insert_ground_investigation_reading, remove_ground_investigation_reading};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🪆️nested-rows` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum NestedRowsMutation {
    InsertLoadCase(insert_load_case::InsertLoadCase),
    RemoveLoadCase(remove_load_case::RemoveLoadCase),
    InsertVariableAction(insert_variable_action::InsertVariableAction),
    RemoveVariableAction(remove_variable_action::RemoveVariableAction),
    InsertTestProfile(insert_test_profile::InsertTestProfile),
    RemoveTestProfile(remove_test_profile::RemoveTestProfile),
    InsertPileAction(insert_pile_action::InsertPileAction),
    RemovePileAction(remove_pile_action::RemovePileAction),
    InsertUpliftAction(insert_uplift_action::InsertUpliftAction),
    RemoveUpliftAction(remove_uplift_action::RemoveUpliftAction),
}
//#endregion 🔖️Group
