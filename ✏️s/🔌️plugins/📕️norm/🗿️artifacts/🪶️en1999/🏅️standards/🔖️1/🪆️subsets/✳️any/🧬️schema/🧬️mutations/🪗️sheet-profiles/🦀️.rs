//! 🪗️ SheetProfile mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-sheet-profile/🦀️.rs"]
pub mod insert_sheet_profile;
#[path = "../➖remove-sheet-profile/🦀️.rs"]
pub mod remove_sheet_profile;
#[path = "../🦴️change-sheet-profile-sheet-id/🦀️.rs"]
pub mod change_sheet_profile_sheet_id;
#[path = "../🦴️change-sheet-profile-web-height/🦀️.rs"]
pub mod change_sheet_profile_web_height;
#[path = "../🦴️change-sheet-profile-bottom-flange/🦀️.rs"]
pub mod change_sheet_profile_bottom_flange;
#[path = "../🦴️change-sheet-profile-top-flange/🦀️.rs"]
pub mod change_sheet_profile_top_flange;
#[path = "../🦴️change-sheet-profile-pitch/🦀️.rs"]
pub mod change_sheet_profile_pitch;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the sheet profiles mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SheetProfilesMutation {
    InsertSheetProfile(insert_sheet_profile::InsertSheetProfile),
    RemoveSheetProfile(remove_sheet_profile::RemoveSheetProfile),
    ChangeSheetProfileSheetId(change_sheet_profile_sheet_id::ChangeSheetProfileSheetId),
    ChangeSheetProfileWebHeight(change_sheet_profile_web_height::ChangeSheetProfileWebHeight),
    ChangeSheetProfileBottomFlange(change_sheet_profile_bottom_flange::ChangeSheetProfileBottomFlange),
    ChangeSheetProfileTopFlange(change_sheet_profile_top_flange::ChangeSheetProfileTopFlange),
    ChangeSheetProfilePitch(change_sheet_profile_pitch::ChangeSheetProfilePitch),
}
