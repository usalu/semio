//! 🪜️ EN 1993 general material and section mutation leaves.

//#region 🪢️Mounts
#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;
#[path = "../➕️insert-material/🦀️.rs"]
pub mod insert_material;
#[path = "../➕️insert-section/🦀️.rs"]
pub mod insert_section;
#[path = "../➖️remove-material/🦀️.rs"]
pub mod remove_material;
#[path = "../➖️remove-section/🦀️.rs"]
pub mod remove_section;
#[path = "../➕️insert-case/🦀️.rs"]
pub mod insert_case;
#[path = "../➖️remove-case/🦀️.rs"]
pub mod remove_case;
#[path = "../🔢️change-case-number/🦀️.rs"]
pub mod change_case_number;
#[path = "../🔤️change-case-text/🦀️.rs"]
pub mod change_case_text;
#[path = "../🏷️change-case-label-en/🦀️.rs"]
pub mod change_case_label_en;
#[path = "../🏷️change-case-label-de/🦀️.rs"]
pub mod change_case_label_de;
#[path = "../📇️change-case-entry-id/🦀️.rs"]
pub mod change_case_entry_id;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪜️general-materials` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum GeneralMaterialsMutation {
    InsertCase(insert_case::InsertCase),
    RemoveCase(remove_case::RemoveCase),
    ChangeCaseNumber(change_case_number::ChangeCaseNumber),
    ChangeCaseText(change_case_text::ChangeCaseText),
    ChangeCaseLabelEn(change_case_label_en::ChangeCaseLabelEn),
    ChangeCaseLabelDe(change_case_label_de::ChangeCaseLabelDe),
    ChangeCaseEntryId(change_case_entry_id::ChangeCaseEntryId),

    InsertMaterial(insert_material::InsertMaterial),
    RemoveMaterial(remove_material::RemoveMaterial),
    InsertSection(insert_section::InsertSection),
    RemoveSection(remove_section::RemoveSection),
}
//#endregion 🔖️Group
