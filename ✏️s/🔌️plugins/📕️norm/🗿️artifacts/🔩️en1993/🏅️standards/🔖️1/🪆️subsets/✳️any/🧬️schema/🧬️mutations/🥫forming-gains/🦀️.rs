//! 🥫 FormingGain mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-forming-gain-forming/🦀️.rs"]
pub mod change_forming_gain_forming;
#[path = "../➕️insert-forming-gain/🦀️.rs"]
pub mod insert_forming_gain;
#[path = "../➖️remove-forming-gain/🦀️.rs"]
pub mod remove_forming_gain;
#[path = "../🧱️change-forming-gain-bends/🦀️.rs"]
pub mod change_forming_gain_bends;
#[path = "../🧱️change-forming-gain-member-id/🦀️.rs"]
pub mod change_forming_gain_member_id;
#[path = "../🧱️change-forming-gain-gross-area/🦀️.rs"]
pub mod change_forming_gain_gross_area;
#[path = "../🧱️change-forming-gain-ultimate-strength/🦀️.rs"]
pub mod change_forming_gain_ultimate_strength;
#[path = "../🧱️change-forming-gain-used-yield/🦀️.rs"]
pub mod change_forming_gain_used_yield;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🥫forming-gains` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FormingGainsMutation {
    ChangeFormingGainForming(change_forming_gain_forming::ChangeFormingGainForming),
    InsertFormingGain(insert_forming_gain::InsertFormingGain),
    RemoveFormingGain(remove_forming_gain::RemoveFormingGain),
    ChangeFormingGainBends(change_forming_gain_bends::ChangeFormingGainBends),
    ChangeFormingGainMemberId(change_forming_gain_member_id::ChangeFormingGainMemberId),
    ChangeFormingGainGrossArea(change_forming_gain_gross_area::ChangeFormingGainGrossArea),
    ChangeFormingGainUltimateStrength(change_forming_gain_ultimate_strength::ChangeFormingGainUltimateStrength),
    ChangeFormingGainUsedYield(change_forming_gain_used_yield::ChangeFormingGainUsedYield),
}
//#endregion 🔖️Group
