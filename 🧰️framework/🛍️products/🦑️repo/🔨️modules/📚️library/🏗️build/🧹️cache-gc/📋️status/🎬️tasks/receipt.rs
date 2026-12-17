//! 🧾️ Compares a bounded local Semio entry with one named empty-output action.

use serde::Deserialize;
use serde_json::{Number, Value};

#[derive(Clone, Copy)]
pub(super) struct ReceiptRequest<'a> {
    pub task: &'a str,
    pub key: &'a str,
}

impl<'a> ReceiptRequest<'a> {
    pub fn parse(task: &'a str, key: &'a str, maximum_task_length: usize) -> Option<Self> {
        (key.len() == 64 && key.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
            && !task.is_empty() && task.chars().count() <= maximum_task_length && !task.chars().any(|character| character.is_ascii_control()))
            .then_some(Self { task, key })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    version: Number,
    task: String,
    key: String,
    files: Vec<Value>,
    digest: String,
}

pub(super) fn matches_entry(bytes: &[u8], request: ReceiptRequest<'_>, empty_digest: &str) -> bool {
    serde_json::from_slice::<Value>(bytes).and_then(serde_json::from_value::<Entry>).is_ok_and(|entry|
        entry.version.as_f64() == Some(1.0) && entry.task == request.task
            && entry.key == request.key && entry.files.is_empty() && entry.digest == empty_digest)
}
