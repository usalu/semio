//! 🏛️ EN 1997 footing load case mutation leaves: design situation, vertical permanent, variable actions and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏛️change-load-case-design-situation/🦀️.rs"]
pub mod change_load_case_design_situation;
#[path = "../🏛️change-load-case-vertical-perm/🦀️.rs"]
pub mod change_load_case_vertical_perm;
#[path = "../🏛️change-variable-action-category/🦀️.rs"]
pub mod change_variable_action_category;
#[path = "../🏛️change-variable-action-vertical/🦀️.rs"]
pub mod change_variable_action_vertical;
#[path = "../🏛️change-load-case-horiz-permanent/🦀️.rs"]
pub mod change_load_case_horiz_permanent;
#[path = "../🏛️change-variable-action-horizontal/🦀️.rs"]
pub mod change_variable_action_horizontal;
#[path = "../🏛️change-load-case-moment-permanent/🦀️.rs"]
pub mod change_load_case_moment_permanent;
#[path = "../🏛️change-variable-action-moment/🦀️.rs"]
pub mod change_variable_action_moment;
#[path = "../🏛️change-load-case-precautions/🦀️.rs"]
pub mod change_load_case_precautions;
#[path = "../🏛️change-load-case-lengthwise/🦀️.rs"]
pub mod change_load_case_lengthwise;
#[path = "../🏛️change-variable-action-lengthwise/🦀️.rs"]
pub mod change_variable_action_lengthwise;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🏛️load-case` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LoadCaseMutation {
    ChangeLoadCaseDesignSituation(change_load_case_design_situation::ChangeLoadCaseDesignSituation),
    ChangeLoadCaseVerticalPerm(change_load_case_vertical_perm::ChangeLoadCaseVerticalPerm),
    ChangeVariableActionCategory(change_variable_action_category::ChangeVariableActionCategory),
    ChangeVariableActionVertical(change_variable_action_vertical::ChangeVariableActionVertical),
    ChangeLoadCaseHorizPermanent(change_load_case_horiz_permanent::ChangeLoadCaseHorizPermanent),
    ChangeVariableActionHorizontal(change_variable_action_horizontal::ChangeVariableActionHorizontal),
    ChangeLoadCaseMomentPermanent(change_load_case_moment_permanent::ChangeLoadCaseMomentPermanent),
    ChangeVariableActionMoment(change_variable_action_moment::ChangeVariableActionMoment),
    ChangeLoadCasePrecautions(change_load_case_precautions::ChangeLoadCasePrecautions),
    ChangeLoadCaseLengthwise(change_load_case_lengthwise::ChangeLoadCaseLengthwise),
    ChangeVariableActionLengthwise(change_variable_action_lengthwise::ChangeVariableActionLengthwise),
}
//#endregion 🔖️Group
