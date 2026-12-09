#[path = "📝️set-dummy-count/🦀️.rs"]
pub mod set_dummy_count;
pub(crate) use crate::testing_laws_unit_1::mutation_fixture::dummy::mutations::set_dummy_count::SetDummyCount;

#[derive(semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, dsl::Mutations)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(tag = "operation", content = "payload", rename_all = "camelCase", deny_unknown_fields)]
#[value(tag = "operation", content = "payload", rename_all = "camelCase", deny_unknown_fields)]
#[mutations(snapshot = crate::testing_laws_unit_1::mutation_fixture::dummy::DummySnapshot, diff = crate::testing_laws_unit_1::mutation_fixture::dummy::DummyDiff, schema = "plugin.testkit.dummy", reference = crate::testing_laws_unit_1::mutation_fixture::dummy::DummySnapshot, reference_diff = crate::testing_laws_unit_1::mutation_fixture::dummy::DummyDiff)]
pub(crate) enum DummyMutation {
    SetDummyCount(SetDummyCount),
}
impl protocol::OpText for DummyMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(SetDummyCount::parse_op(line)?.into())
    }
    fn print_op(&self) -> String {
        match self {
            Self::SetDummyCount(value) => value.print_op(),
        }
    }
}
impl protocol::OpBinary for DummyMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        match self {
            Self::SetDummyCount(value) => value.encode_op(),
        }
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(SetDummyCount::decode_op(bytes)?.into())
    }
}
semio_os_kernel::original_decoded_operation_receiving!(DummyMutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(DummyMutation);
