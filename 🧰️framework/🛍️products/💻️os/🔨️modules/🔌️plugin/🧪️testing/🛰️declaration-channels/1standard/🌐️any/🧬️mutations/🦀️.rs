//#region 🧬️Std1AnyMutationRoster
//! 🧬️ Std1Any declaration-channel direct mutation roster.
use crate::declarations_fixture_tests::fixture::{Std1AnyDiff, Std1AnySnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

#[path = "📝️set-value/🦀️.rs"]
pub mod set_value;
pub use crate::declaration_fixture_mutations::std1_any::set_value::SetValue;

#[derive(semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, dsl::Mutations)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
#[mutations(snapshot = Std1AnySnapshot, diff = Std1AnyDiff, schema = "semio.testkit.w1c-fixture.std1-any/v1", reference = Std1AnySnapshot, reference_diff = Std1AnyDiff)]
pub enum Std1AnyMutation {
    SetValue(SetValue),
}
semio_os_kernel::original_pack_value_operation_receiving!(Std1AnyMutation);
semio_os_kernel::artifact_persisted_pack_value_operation!(Std1AnyMutation);
//#endregion 🧬️Std1AnyMutationRoster
