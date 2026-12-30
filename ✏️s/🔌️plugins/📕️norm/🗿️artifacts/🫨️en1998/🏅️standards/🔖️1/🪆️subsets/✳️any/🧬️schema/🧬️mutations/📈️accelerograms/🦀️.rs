//! 📈️ EN 1998 accelerograms mutation leaves: building id, label, samples.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-accelerogram-building-id/🦀️.rs"]
pub mod change_accelerogram_building_id;
#[path = "../✏️change-accelerogram-label/🦀️.rs"]
pub mod change_accelerogram_label;
#[path = "../✏️change-accelerogram-samples/🦀️.rs"]
pub mod change_accelerogram_samples;
#[path = "../✏️change-accelerogram-dt-s/🦀️.rs"]
pub mod change_accelerogram_dt_s;
#[path = "../✏️change-accelerogram-scale-factor/🦀️.rs"]
pub mod change_accelerogram_scale_factor;
#[path = "../➕️insert-accelerogram/🦀️.rs"]
pub mod insert_accelerogram;
#[path = "../➖️remove-accelerogram/🦀️.rs"]
pub mod remove_accelerogram;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the accelerograms mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AccelerogramsMutation {
    ChangeAccelerogramBuildingId(change_accelerogram_building_id::ChangeAccelerogramBuildingId),
    ChangeAccelerogramLabel(change_accelerogram_label::ChangeAccelerogramLabel),
    ChangeAccelerogramSamples(change_accelerogram_samples::ChangeAccelerogramSamples),
    ChangeAccelerogramDtS(change_accelerogram_dt_s::ChangeAccelerogramDtS),
    ChangeAccelerogramScaleFactor(change_accelerogram_scale_factor::ChangeAccelerogramScaleFactor),
    InsertAccelerogram(insert_accelerogram::InsertAccelerogram),
    RemoveAccelerogram(remove_accelerogram::RemoveAccelerogram),
}
