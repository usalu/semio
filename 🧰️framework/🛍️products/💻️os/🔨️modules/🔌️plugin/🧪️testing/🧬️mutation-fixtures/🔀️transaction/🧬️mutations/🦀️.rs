#[path = "📝️set-transaction/🦀️.rs"]
pub mod set_transaction_count;
#[path = "📣️set-transaction/🦀️.rs"]
pub mod set_transaction_count_and_notify;
#[path = "⏩️set-transaction/🦀️.rs"]
pub mod set_transaction_count_without_preflight;
pub(crate) use crate::testing_laws_unit_1::mutation_fixture::transaction::mutations::set_transaction_count::SetTransactionCount;
pub(crate) use crate::testing_laws_unit_1::mutation_fixture::transaction::mutations::set_transaction_count_and_notify::SetTransactionCountAndNotify;
pub(crate) use crate::testing_laws_unit_1::mutation_fixture::transaction::mutations::set_transaction_count_without_preflight::SetTransactionCountWithoutPreflight;

#[derive(semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, dsl::Mutations)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(tag = "operation", content = "payload", rename_all = "camelCase", deny_unknown_fields)]
#[value(tag = "operation", content = "payload", rename_all = "camelCase", deny_unknown_fields)]
#[mutations(snapshot = crate::testing_laws_unit_1::mutation_fixture::transaction::TxnSnapshot, diff = crate::testing_laws_unit_1::mutation_fixture::transaction::TxnDiff, schema = "plugin.testkit.transaction", reference = crate::testing_laws_unit_1::mutation_fixture::transaction::TxnSnapshot, reference_diff = crate::testing_laws_unit_1::mutation_fixture::transaction::TxnDiff)]
pub(crate) enum TxnMutation {
    SetTransactionCount(SetTransactionCount),
    SetTransactionCountWithoutPreflight(SetTransactionCountWithoutPreflight),
    SetTransactionCountAndNotify(SetTransactionCountAndNotify),
}
impl protocol::OpText for TxnMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        if line.starts_with("set-transaction-count-and-notify ") {
            Ok(SetTransactionCountAndNotify::parse_op(line)?.into())
        } else if line.starts_with("set-transaction-count-without-preflight ") {
            Ok(SetTransactionCountWithoutPreflight::parse_op(line)?.into())
        } else {
            Ok(SetTransactionCount::parse_op(line)?.into())
        }
    }
    fn print_op(&self) -> String {
        match self {
            Self::SetTransactionCount(value) => value.print_op(),
            Self::SetTransactionCountWithoutPreflight(value) => value.print_op(),
            Self::SetTransactionCountAndNotify(value) => value.print_op(),
        }
    }
}
impl protocol::OpBinary for TxnMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        match self {
            Self::SetTransactionCount(value) => value.encode_op(),
            Self::SetTransactionCountWithoutPreflight(value) => value.encode_op(),
            Self::SetTransactionCountAndNotify(value) => value.encode_op(),
        }
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        match bytes.first() {
            Some(0x62) => Ok(SetTransactionCount::decode_op(bytes)?.into()),
            Some(0x63) => Ok(SetTransactionCountWithoutPreflight::decode_op(bytes)?.into()),
            Some(0x64) => Ok(SetTransactionCountAndNotify::decode_op(bytes)?.into()),
            _ => Err(protocol::ProtocolError::Malformed { what: "transaction-counter", offset: 0, detail: "unknown transaction counter tag".into() }),
        }
    }
}
semio_os_kernel::original_decoded_operation_receiving!(TxnMutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(TxnMutation);
