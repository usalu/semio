//! 🧾️ Binds a typed Semio receipt to the exact local MCP request.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::sync::LazyLock;

use super::structured_result::{self, Error};

const ENGINE: &str = include_str!("../../📚️library/🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(ENGINE).expect("authored Semio engine schema"));
static VALIDATOR: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| {
    let contract = json!({
        "definitions": SCHEMA["definitions"],
        "$ref": "#/definitions/ActionReceiptReport"
    });
    OwnedJsonSchemaValidator::compile(&contract.to_string()).ok()
});
static TASK_LIMIT: LazyLock<usize> = LazyLock::new(|| {
    let limit = SCHEMA.pointer("/definitions/ActionReceiptRequest/properties/task/maxLength")
        .and_then(Value::as_u64).expect("authored action receipt task limit");
    usize::try_from(limit).expect("bounded action receipt task limit")
});

pub(super) struct ReceiptRequest<'a> {
    task: &'a str,
    key: &'a str,
}

impl<'a> ReceiptRequest<'a> {
    pub(super) fn bind(arguments: &'a Value) -> Result<Option<Self>, &'static str> {
        let provided = |name| arguments.get(name).filter(|value| !value.is_null());
        match (provided("action_key"), provided("task")) {
            (None, None) => Ok(None),
            (Some(key), Some(task)) => {
                let key = key.as_str().filter(|key| key.len() == 64 &&
                    key.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')))
                    .ok_or("action_key must be a lowercase SHA-256 digest")?;
                let task = task.as_str().filter(|task| !task.is_empty() && task.chars().count() <= *TASK_LIMIT &&
                    !task.chars().any(|character| character.is_ascii_control()))
                    .ok_or("task must be a bounded name without ASCII control characters")?;
                Ok(Some(Self { task, key }))
            }
            _ => Err("action_key and task must be supplied together"),
        }
    }

    pub(super) fn decode(&self, stdout: &[u8], total: usize, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<(Value, usize), Error> {
        let (report, size) = structured_result::decode(&VALIDATOR, stdout, total, limit, cancelled)?;
        if report["task"].as_str() != Some(self.task) || report["key"].as_str() != Some(self.key) {
            return Err(Error::IdentityMismatch);
        }
        Ok((report, size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_report_is_closed_and_bound_to_the_request() {
        let fixture: Value = serde_json::from_str(include_str!("action-receipt.json")).unwrap();
        let request = ReceiptRequest::bind(&fixture["request"]).unwrap().unwrap();
        for row in fixture["reports"].as_array().unwrap() {
            let mut value = row.get("replace").unwrap_or(&fixture["report"]).clone();
            if let Some(fields) = row["set"].as_object() {
                value.as_object_mut().unwrap().extend(fields.clone());
            }
            if let Some(field) = row["remove"].as_str() { value.as_object_mut().unwrap().remove(field); }
            let raw = row["raw"].as_str().map_or_else(|| value.to_string(), str::to_owned);
            let limit = row["limit"].as_u64().unwrap_or(4096) as usize;
            let received = request.decode(raw.as_bytes(), raw.len(), limit, &|| false);
            assert_eq!(received.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
            if let Ok((received, _)) = received { assert_eq!(received, value); }
            assert!(matches!(request.decode(raw.as_bytes(), raw.len()+1, limit, &|| false), Err(Error::Incomplete(_))));
            assert!(matches!(request.decode(raw.as_bytes(), raw.len(), limit, &|| true), Err(Error::Cancelled)));
        }
    }

    #[test]
    fn incomplete_or_invalid_request_does_not_bind() {
        assert!(ReceiptRequest::bind(&json!({"tasks": true})).unwrap().is_none());
        assert!(ReceiptRequest::bind(&json!({"task": "crate:check"})).is_err());
        assert!(ReceiptRequest::bind(&json!({"action_key": "wrong", "task": "crate:check"})).is_err());
        assert!(ReceiptRequest::bind(&json!({"action_key": "a".repeat(64), "task": "crate:\tcheck"})).is_err());
    }
}
