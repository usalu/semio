use crate::testing_laws_unit_1::mutation_fixture::transaction::{TxnDiff, TxnSnapshot};
use crate::testing_laws_unit_1::mutation_fixture::transaction::mutations::TxnMutation;
use protocol::{MutationKind, MutationOutcome, OpBinary, OpText, ProtocolError, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
#[derive(semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, ToValue, FromValue, dsl::MutationLeaf)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SetTransactionCountAndNotify {
    pub value: i32,
}
impl SetTransactionCountAndNotify {
    pub const OPCODE: &'static str = "set-transaction-count-and-notify";
    pub const TAG: u8 = 0x64;
}
impl OpText for SetTransactionCountAndNotify {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(Self {
            value: line
                .strip_prefix("set-transaction-count-and-notify ")
                .ok_or_else(|| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected set-transaction-count-and-notify", semio_framework_diagnostic::TextSpan::at(1, 1)))?
                .parse()
                .map_err(|_| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "transaction count must be i32", semio_framework_diagnostic::TextSpan::at(1, 1)))?,
        })
    }
    fn print_op(&self) -> String {
        format!("{} {}", Self::OPCODE, self.value)
    }
}
impl OpBinary for SetTransactionCountAndNotify {
    fn encode_op(&self) -> Result<Vec<u8>, ProtocolError> {
        let mut bytes = vec![Self::TAG];
        bytes.extend_from_slice(&self.value.to_be_bytes());
        Ok(bytes)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() != 5 || bytes.first() != Some(&Self::TAG) {
            return Err(ProtocolError::Malformed { what: "set-transaction-count-and-notify", offset: 0, detail: "expected tag 0x64 and four i32 bytes".into() });
        }
        Ok(Self { value: i32::from_be_bytes(bytes[1..].try_into().expect("exact i32 width")) })
    }
}
impl MutationKind<TxnSnapshot, TxnMutation> for SetTransactionCountAndNotify {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "transaction-count-and-notify", kind: "set-transaction-count-and-notify", record: "SetTransactionCountAndNotify" };


    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set transaction count and notify to {}", self.value), &format!("Transaktionsanzahl und Benachrichtigung auf {} setzen", self.value))
    }
    fn foreign_step_source<'a>(&'a self, _: &'a TxnSnapshot, index: usize) -> Result<Option<protocol::ForeignStepSource<'a>>, semio_framework_value::ValueError> {
        Ok((index == 0).then_some(protocol::ForeignStepSource { artifact_id: "peer-doc", artifact_kind: "s.testkit.txn", dialect: None, mutation_id: "semio.testkit-txn/v1#notify", payload: &[], label: "notify" }))
    }
    fn may_emit_foreign_steps(&self) -> bool {
        true
    }
}

impl semio_os_command::ColdMutationKind<TxnSnapshot, TxnMutation> for SetTransactionCountAndNotify {
    fn diff(&self, _: &TxnSnapshot) -> MutationOutcome<TxnDiff> {
        MutationOutcome::new(TxnDiff { count: Some(self.value) })
    }
    fn inverse(&self, base: &TxnSnapshot) -> Result<Vec<TxnMutation>, semio_framework_value::ValueError> {
        Ok((|| vec![SetTransactionCount { value: base.count }.into()])())
    }
    fn foreign_step_source<'a>(&'a self, _: &'a TxnSnapshot, index: usize) -> Result<Option<protocol::ForeignStepSource<'a>>, semio_framework_value::ValueError> {
        Ok((index == 0).then_some(protocol::ForeignStepSource { artifact_id: "peer-doc", artifact_kind: "s.testkit.txn", dialect: None, mutation_id: "semio.testkit-txn/v1#notify", payload: &[], label: "notify" }))
    }
}
use crate::testing_laws_unit_1::mutation_fixture::transaction::mutations::set_transaction_count::SetTransactionCount;

#[cfg(test)]
#[path = "🧪️tests/🧪️sum-law/🦀️.rs"]
mod sum_law_tests;
