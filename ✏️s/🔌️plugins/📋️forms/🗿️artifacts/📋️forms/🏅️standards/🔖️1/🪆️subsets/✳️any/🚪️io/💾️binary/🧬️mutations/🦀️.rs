//! ⚖️ Forms artifact — state-patch-representation wire codec + laws (was: constitutional `protocol`).
//!
//! `protocol::OpBinary for FormMutation` is implemented directly in the shared `playbook` kernel crate;
//! see `🗿️artifacts/📋️forms/🦀️.rs` for why. This component only adds the thin artifact-facing
//! `encode_op`/`decode_op` wrappers plus the op text↔binary equivalence law.
//!
//! The app's typed `FormsCommand` enum — which used to share the old `📡️protocol` crate with this codec —
//! is an APP concern, not an artifact one: it now lives in the `✏️editor` surface's own root
//! `🦀️.rs`, assembled from
//! the `🎮️commands/*` payload modules by `semio_plugin::app_commands!`.

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::op::FormMutation;
use protocol::OpBinary;

/// 📦️ Encodes a `FormMutation` to its binary state-patch form.
pub fn encode_op(operation: &FormMutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    operation.encode_op()
}

/// 📖️ Decodes a `FormMutation` from its binary state-patch form.
pub fn decode_op(bytes: &[u8]) -> Result<FormMutation, protocol::ProtocolError> {
    FormMutation::decode_op(bytes)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

mod native_codec {
pub use crate::mutations::FormMutation;
use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🔢️ Wire ordinals of the mutation names, in declaration order.
const ORDINALS: [&str; 15] = [
    "createStep", "deleteStep", "reorderStep", "renameStep", "changeStepDescription", "createBlock", "deleteBlock", "moveBlockToStep", "replaceBlock", "changeBlockField",
    "changeFormTitle", "commitResponse", "discardResponse", "changeStepCondition", "changeFormSetting",
];

protocol::original_decoded_operation_receiving!(FormMutation);
protocol::artifact_persisted_binary_operation!(FormMutation);

/// 📦️ `format, ordinal, wire value of the payload`: the wire value keeps bytes, integer signedness, floats and member order.
impl protocol::OpBinary for FormMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        let malformed = |detail: &str| protocol::ProtocolError::Malformed { what: "op", offset: 0, detail: detail.into() };
        let DslValue::Object(mut entries) = self.to_value() else { return Err(malformed("mutation is not a record")) };
        let position = entries.iter().position(|(key, _)| key == "mutation").ok_or_else(|| malformed("mutation name is absent"))?;
        let (_, name) = entries.remove(position);
        let ordinal = ORDINALS.iter().position(|known| matches!(&name, DslValue::String(name) if name == known)).ok_or_else(|| malformed("mutation has no wire ordinal"))?;
        let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut control = semio_framework_value::NativeEncodeControl::new(usize::MAX, &mut observer);
        let body = store::pack_rt::encode_wire_value_controlled(&DslValue::Object(entries), &Default::default(), &mut control).map_err(|e| malformed(&e.to_string()))?;
        let mut out = vec![store::pack_rt::OP_BINARY_FORMAT, ordinal as u8];
        out.extend_from_slice(&body);
        Ok(out)
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |what: &'static str, offset: u64, detail: String| protocol::ProtocolError::Malformed { what, offset, detail };
        let [format, ordinal, body @ ..] = bytes else { return Err(malformed("op", bytes.len() as u64, "truncated header".into())) };
        if *format != store::pack_rt::OP_BINARY_FORMAT { return Err(malformed("op format", 0, format!("unknown format {format}"))); }
        let name = ORDINALS.get(usize::from(*ordinal)).ok_or_else(|| malformed("op ordinal", 1, format!("unknown ordinal {ordinal}")))?;
        let DslValue::Object(payload) = store::pack_rt::decode_wire_value(body).map_err(|e| malformed("op payload", 2, e.to_string()))? else { return Err(malformed("op payload", 2, "payload is not a record".into())) };
        let mut entries = vec![("mutation".to_string(), DslValue::String((*name).into()))];
        entries.extend(payload);
        let operation = Self::from_value(DslValue::Object(entries)).map_err(|e| malformed("op payload", 2, e.to_string()))?;
        if operation.encode_op()? != bytes { return Err(malformed("op payload", 2, "bytes are not canonical".into())); }
        Ok(operation)
    }
}
}
