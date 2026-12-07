//! 🧬️ Worksheet pin mutation dispatch.

use crate::{dsl, WorksheetPin};
use crate::config::WorksheetPinDiff;
use semio_framework_value::{FromValue, ToValue};

#[path = "📌️set-worksheet-pin/🦀️.rs"]
mod set_worksheet_pin;
pub use set_worksheet_pin::SetWorksheetPin;

#[derive(
    Clone,
    Debug,
    PartialEq,
    ToValue,
    FromValue,
    semio_framework_dsl_record_derive::DslEnum,
    dsl::Mutations,
    semio_framework_value::RetireOwned,
    semio_framework_value::CanonicalJsonTree,
    semio_framework_value::RetainedClone,
    semio_framework_value::NativeReceive,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
#[mutations(snapshot = WorksheetPin, diff = WorksheetPinDiff, schema = "stdio.xlsx.worksheet-pin", reference = WorksheetPin, reference_diff = WorksheetPinDiff)]
pub enum WorksheetPinMutation {
    #[dsl(key = "set-worksheet-pin")]
    SetWorksheetPin(SetWorksheetPin),
}

