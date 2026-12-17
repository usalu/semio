//! 🪪️ Private prune and compare-and-publish transaction for the test spawn ledger.

#[path = "../ordered_json.rs"]
mod ordered;

use super::{Form, Scope, Summary};
use ordered::Value;
use semio_framework_filesystem_workspace::{self as workspace, Progress, Workspace};
#[cfg(test)]
use semio_framework_filesystem_workspace::Revision;
use semio_framework_hash::sha256_hex;
use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

const SAFE_COUNT: u64 = 9_007_199_254_740_991;

type Object = [(String, Value)];
type Key<'a> = (&'a str, &'a str, Form);

/// 🚧️ Conditions that prevent returning an authenticated ledger write receipt.
#[derive(Debug)]
pub enum Error {
    InvalidLedger,
    InvalidSummary,
    DigestMismatch { observed: String },
    Workspace(workspace::Error),
}

impl From<workspace::Error> for Error {
    fn from(error: workspace::Error) -> Self {
        Self::Workspace(error)
    }
}

fn object(value: &Value) -> Result<&Object, Error> {
    if let Value::Object(fields) = value { Ok(fields) } else { Err(Error::InvalidLedger) }
}

fn field<'a>(fields: &'a Object, name: &str) -> Option<&'a Value> {
    fields.iter().find(|(key, _)| key == name).map(|(_, value)| value)
}

fn string(value: Option<&Value>) -> Result<&str, Error> {
    if let Some(Value::String(text)) = value { Ok(text) } else { Err(Error::InvalidLedger) }
}

fn valid_key(path: &str, tool: &str, form: Form, count: u64) -> bool {
    let mut name = tool.bytes();
    !path.is_empty() && name.next().is_some_and(|first| first.is_ascii_lowercase())
        && name.all(|part| part.is_ascii_lowercase() || part.is_ascii_digit() || part == b'-')
        && matches!(form, Form::Spawn | Form::Shell) && (1..=SAFE_COUNT).contains(&count)
}

#[derive(Serialize)]
struct Record<'a> {
    path: &'a str,
    tool: &'a str,
    form: Form,
    count: u64,
}

impl<'a> Record<'a> {
    fn key(&self) -> Key<'a> { (self.path, self.tool, self.form) }

    fn read(value: &'a Value) -> Result<Self, Error> {
        let fields = object(value)?;
        if fields.len() != 4 { return Err(Error::InvalidLedger); }
        let path = string(field(fields, "path"))?;
        let tool = string(field(fields, "tool"))?;
        let form = match string(field(fields, "form"))? {
            "spawn" => Form::Spawn,
            "shell" => Form::Shell,
            _ => return Err(Error::InvalidLedger),
        };
        let Some(Value::Unsigned(count)) = field(fields, "count") else { return Err(Error::InvalidLedger) };
        if !valid_key(path, tool, form, *count) { return Err(Error::InvalidLedger); }
        Ok(Self { path, tool, form, count: *count })
    }
}

struct Reasons<'a>(Vec<(&'a str, &'a str)>);

impl Serialize for Reasons<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_map(Some(self.0.len()))?;
        for (language, reason) in &self.0 {
            output.serialize_entry(language, reason)?;
        }
        output.end()
    }
}

fn index<'a>(records: impl IntoIterator<Item = Record<'a>>) -> (Vec<Key<'a>>, HashMap<Key<'a>, u64>) {
    let mut order = Vec::new();
    let mut counts = HashMap::new();
    for row in records {
        let key = row.key();
        if counts.insert(key, row.count).is_none() {
            order.push(key);
        }
    }
    (order, counts)
}

/// 🧾️ Canonical authored replacement and the row counts reported by the mutation.
pub struct Draft {
    pub text: String,
    pub before_rows: usize,
    pub after_rows: usize,
}

/// 🪚️ Plans the authored test-only prune while retaining reason order and row formatting.
pub fn plan(source: &str, actual: &Summary<'_>, accept_new: bool) -> Result<Draft, Error> {
    let root = serde_json::from_str::<Value>(source).map_err(|_| Error::InvalidLedger)?;
    let fields = object(&root)?;
    if fields.iter().any(|(name, _)| !matches!(name.as_str(), "$schema" | "version" | "reason" | "entries")) ||
        field(fields, "$schema").is_some_and(|value| !matches!(value, Value::String(_))) ||
        !matches!(field(fields, "version"), Some(Value::Unsigned(1)))
    { return Err(Error::InvalidLedger); }
    let reasons = object(field(fields, "reason").ok_or(Error::InvalidLedger)?)?;
    if reasons.len() != 2 || !reasons.iter().all(|(name, _)| matches!(name.as_str(), "en" | "de")) {
        return Err(Error::InvalidLedger);
    }
    let reasons = reasons.iter().map(|(name, value)| {
        let text = string(Some(value))?;
        if text.is_empty() { return Err(Error::InvalidLedger); }
        Ok((name.as_str(), text))
    }).collect::<Result<Vec<_>, _>>()?;
    let Some(Value::Array(rows)) = field(fields, "entries") else { return Err(Error::InvalidLedger) };
    let old = rows.iter().map(Record::read).collect::<Result<Vec<_>, _>>()?;
    let before_rows = old.len();
    let (old_order, old_counts) = index(old);
    let observed = actual.entries.iter().filter(|row| row.scope == Scope::Test).map(|row| {
        let count = u64::try_from(row.count).map_err(|_| Error::InvalidSummary)?;
        if !valid_key(row.path, row.tool, row.form, count) { return Err(Error::InvalidSummary); }
        Ok(Record { path: row.path, tool: row.tool, form: row.form, count })
    }).collect::<Result<Vec<_>, _>>()?;
    let (seen_order, seen_counts) = index(observed);
    let order = if accept_new { seen_order } else { old_order };
    let rows = order.into_iter().filter_map(|(path, tool, form)| {
        let key = (path, tool, form);
        let count = *seen_counts.get(&key)?;
        let count = if accept_new { count } else { count.min(old_counts[&key]) };
        Some(Record { path, tool, form, count })
    }).collect::<Vec<_>>();
    let reason = serde_json::to_string(&Reasons(reasons)).map_err(|_| Error::InvalidLedger)?;
    let encoded = rows.iter().map(|row| serde_json::to_string(row).map(|json| format!("  {json}")))
        .collect::<Result<Vec<_>, _>>().map_err(|_| Error::InvalidSummary)?;
    let text = format!("{{\"$schema\": \"../🧬️schema/🔣️.json\", \"version\": 1,\n \"reason\": {reason},\n \"entries\": [\n{}\n ]}}\n", encoded.join(",\n"));
    Ok(Draft { text, before_rows, after_rows: rows.len() })
}

/// 🔒️ The precise predecessor and scan evidence authorized for one mutation.
pub struct Update<'a> {
    pub path: &'a str,
    pub expected_sha256: &'a str,
    pub summary: &'a Summary<'a>,
    pub accept_new: bool,
}

/// 🧷️ A publication acknowledgment with an opaque authority to restore its own predecessor.
pub struct Receipt {
    #[cfg(test)]
    pub before_sha256: String,
    #[cfg(test)]
    pub after_sha256: String,
    pub before_rows: usize,
    pub after_rows: usize,
    #[cfg(test)]
    path: String,
    #[cfg(test)]
    previous: String,
    #[cfg(test)]
    published: Revision,
}

/// 💾️ Publishes only against the requested digest and the observed physical predecessor.
pub fn commit(workspace: &Workspace, update: Update<'_>, cancel: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Receipt, Error> {
    let before = workspace.load(update.path, cancel, progress)?;
    let observed = sha256_hex(before.text.as_bytes());
    if observed != update.expected_sha256 {
        return Err(Error::DigestMismatch { observed });
    }
    let draft = plan(&before.text, update.summary, update.accept_new)?;
    let published = workspace.save(update.path, &before.revision, &draft.text, cancel, progress)?;
    #[cfg(not(test))]
    drop(published);
    Ok(Receipt {
        before_rows: draft.before_rows, after_rows: draft.after_rows,
        #[cfg(test)]
        before_sha256: observed,
        #[cfg(test)]
        after_sha256: sha256_hex(published.text.as_bytes()),
        #[cfg(test)]
        path: published.path,
        #[cfg(test)]
        previous: before.text,
        #[cfg(test)]
        published: published.revision,
    })
}

/// ↩️ Restores the retained predecessor only while this receipt owns the current revision.
#[cfg(test)]
pub fn restore(workspace: &Workspace, receipt: &Receipt, cancel: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<(), Error> {
    workspace.save(&receipt.path, &receipt.published, &receipt.previous, cancel, progress)?;
    Ok(())
}
