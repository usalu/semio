//! 🧾️ The closed shapes of the journal: events (one line of a segment), manifest entries, heads and cursors, with the hand-written twin checks of the TypeScript client.
//! @see ../🧬️schema/🔣️.json `Event`, `ManifestEntry`, `Head`, `Cursor`

use super::{hlc, Error};
use serde_json::Value;

/// ✏️ What an event does to a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation { Put { sha256: String, bytes: u64, executable: bool }, Delete, Link { target: String } }

/// 🧷️ The entry kind an event carries so a restore is exact: a regular file (the executable mode of a delete; a put carries its mode in the operation), a symbolic link with its target, or `Reassert`: a put of a regular file that a holder of a stale put republishes on top of it to bring the fleet back to the head it kept (the explicit marker `reassert: true` of the schema; a receiver treats the put as written on the head it names, so it is not a blind re-put).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind { File { executable: Option<bool> }, Link { target: String }, Reassert }

/// 🧾️ One line of a segment; `kind` is `None` for events written without the entry kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event { pub hlc: String, pub path: String, pub operation: Operation, pub base: Option<String>, pub kind: Option<Kind> }

/// 📋️ The state of one path in a manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry { pub hlc: String, pub operation: Operation }

/// 🔖️ The published end of an origin's journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head { pub segment: u64, pub bytes: u64, pub events: u64, pub hlc: String }

/// 📍️ A read position: segment and byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Cursor { pub segment: u64, pub bytes: u64 }

const MAX_SAFE: u64 = 9_007_199_254_740_991;

fn count(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_f64().filter(|number| number.fract() == 0.0 && *number >= 0.0).map(|number| number as u64)).filter(|number| *number <= MAX_SAFE)
}

/// 🔡️ Whether the text is a sha-256 in lowercase hex.
pub fn is_sha(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🔡️ Whether the text is a closed relative path: no empty part, no backslash, no NUL, at most 1024 characters.
pub fn is_path(text: &str) -> bool { !text.is_empty() && !text.starts_with('/') && !text.ends_with('/') && !text.contains("//") && !text.contains(['\\', '\0']) && text.chars().count() <= 1024 }

fn dotted(text: &str) -> bool { text.split('/').any(|part| part == "." || part == "..") }

fn is_target(text: &str) -> bool { !text.is_empty() && text.chars().count() <= 4096 }

fn base(value: &Value) -> Option<Option<String>> { match value { Value::Null => Some(None), Value::String(text) if is_sha(text) => Some(Some(text.clone())), _ => None } }

/// 🧳️ Whether `value` is a change-set mark `{id, size}`: an hlc and a member count of 2 to 256 (twin of `isSetMarkV1`).
pub fn is_set_mark(value: &Value) -> bool {
    value.as_object().is_some_and(|mark| mark.len() == 2 && mark.get("id").and_then(Value::as_str).is_some_and(hlc::is_hlc) && mark.get("size").and_then(Value::as_u64).is_some_and(|size| (2..=256).contains(&size)))
}

/// 🧳️ The change-set mark `(id, size)` of a raw event line, `None` when the event carries none or an invalid one (twin of `isSetMarkV1` on `event.set`).
pub fn set_mark_of(value: &Value) -> Option<(String, u64)> {
    let mark = value.get("set").filter(|mark| is_set_mark(mark))?;
    Some((mark.get("id")?.as_str()?.to_owned(), mark.get("size")?.as_u64()?))
}

/// 🧳️ The shape of an event whose optional `set` mark is valid and read past: the mark is set aside before the count-based shape check, so a marked event is an event of the same shape (the atomic apply of a set is the `🧳️engine-sets` gate, not the journal).
fn event_shape(object: &serde_json::Map<String, Value>) -> Option<(Operation, Option<Kind>)> {
    match object.get("set") {
        None => event_shape_unmarked(object),
        Some(mark) if is_set_mark(mark) => { let mut plain = object.clone(); plain.remove("set"); event_shape_unmarked(&plain) }
        Some(_) => None,
    }
}

fn event_shape_unmarked(object: &serde_json::Map<String, Value>) -> Option<(Operation, Option<Kind>)> {
    let kind = || object.get("kind").and_then(Value::as_str);
    match (object.get("operation")?.as_str()?, object.len()) {
        ("put", 8) => Some((shape(object, false)?, None)),
        ("put", 9) if kind()? == "file" => {
            let mut plain = object.clone();
            plain.remove("kind");
            Some((shape(&plain, false)?, Some(Kind::File { executable: None })))
        }
        ("put", 10) if kind()? == "file" && object.get("reassert").and_then(Value::as_bool)? => {
            let mut plain = object.clone();
            plain.remove("kind");
            plain.remove("reassert");
            Some((shape(&plain, false)?, Some(Kind::Reassert)))
        }
        ("delete", 5) | ("link", 6) => Some((shape(object, false)?, None)),
        ("delete", 7) => match kind()? {
            "file" => Some((Operation::Delete, Some(Kind::File { executable: Some(object.get("executable")?.as_bool()?) }))),
            "link" => Some((Operation::Delete, Some(Kind::Link { target: object.get("target")?.as_str().filter(|text| is_target(text))?.to_owned() }))),
            _ => None,
        },
        _ => None,
    }
}

fn shape(object: &serde_json::Map<String, Value>, entry: bool) -> Option<Operation> {
    let (put, delete, link) = if entry { (5, 2, 3) } else { (8, 5, 6) };
    match object.get("operation")?.as_str()? {
        "put" if object.len() == put => Some(Operation::Put { sha256: object.get("sha256")?.as_str().filter(|text| is_sha(text))?.to_owned(), bytes: count(object.get("bytes")?)?, executable: object.get("executable")?.as_bool()? }),
        "delete" if object.len() == delete => Some(Operation::Delete),
        "link" if object.len() == link => Some(Operation::Link { target: object.get("target")?.as_str().filter(|text| is_target(text))?.to_owned() }),
        _ => None,
    }
}

impl Event {
    /// ☑️ Validates one event against the closed schema and refuses paths with `.` or `..` parts.
    pub fn from_value(value: &Value) -> Result<Event, Error> {
        let refused = || Error::Refused("event", value.to_string());
        let object = value.as_object().ok_or_else(refused)?;
        if object.get("version").and_then(count) != Some(1) { return Err(refused()); }
        let stamp = object.get("hlc").and_then(Value::as_str).filter(|text| hlc::is_hlc(text)).ok_or_else(refused)?;
        let path = object.get("path").and_then(Value::as_str).filter(|text| is_path(text)).ok_or_else(refused)?;
        let base = base(object.get("base").ok_or_else(refused)?).ok_or_else(refused)?;
        let (operation, kind) = event_shape(object).ok_or_else(refused)?;
        if dotted(path) { return Err(Error::Refused("event", "path must stay relative".into())); }
        Ok(Event { hlc: stamp.to_owned(), path: path.to_owned(), operation, base, kind })
    }

    /// 🖨️ The segment line without the newline, in the key order of the TypeScript client.
    pub fn to_line(&self) -> String {
        let text = |value: &str| serde_json::to_string(value).expect("string");
        let tail = match (&self.operation, &self.kind) {
            (Operation::Put { sha256, bytes, executable }, kind) => format!(",\"sha256\":\"{sha256}\",\"bytes\":{bytes},\"executable\":{executable}{}", match kind { Some(Kind::Reassert) => ",\"kind\":\"file\",\"reassert\":true", Some(_) => ",\"kind\":\"file\"", None => "" }),
            (Operation::Delete, Some(Kind::File { executable })) => format!(",\"kind\":\"file\",\"executable\":{}", executable.unwrap_or(false)),
            (Operation::Delete, Some(Kind::Link { target })) => format!(",\"kind\":\"link\",\"target\":{}", text(target)),
            (Operation::Delete, None | Some(Kind::Reassert)) => String::new(),
            (Operation::Link { target }, _) => format!(",\"target\":{}", text(target)),
        };
        let kind = match self.operation { Operation::Put { .. } => "put", Operation::Delete => "delete", Operation::Link { .. } => "link" };
        let base = self.base.as_ref().map_or_else(|| "null".to_owned(), |sha| format!("\"{sha}\""));
        format!("{{\"version\":1,\"hlc\":\"{}\",\"operation\":\"{kind}\",\"path\":{}{tail},\"base\":{base}}}", self.hlc, text(&self.path))
    }

    /// 📋️ The manifest entry this event leaves.
    pub fn entry(&self) -> Entry { Entry { hlc: self.hlc.clone(), operation: self.operation.clone() } }
}

impl Entry {
    /// ✔️ Validates one manifest entry.
    pub fn from_value(value: &Value) -> Result<Entry, Error> {
        let refused = || Error::Refused("manifest entry", value.to_string());
        let object = value.as_object().ok_or_else(refused)?;
        Ok(Entry { hlc: object.get("hlc").and_then(Value::as_str).filter(|text| hlc::is_hlc(text)).ok_or_else(refused)?.to_owned(), operation: shape(object, true).ok_or_else(refused)? })
    }

    /// 📤️ The JSON object of the entry.
    pub fn to_value(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("hlc".into(), self.hlc.clone().into());
        match &self.operation {
            Operation::Put { sha256, bytes, executable } => { object.insert("operation".into(), "put".into()); object.insert("sha256".into(), sha256.clone().into()); object.insert("bytes".into(), (*bytes).into()); object.insert("executable".into(), (*executable).into()); }
            Operation::Delete => { object.insert("operation".into(), "delete".into()); }
            Operation::Link { target } => { object.insert("operation".into(), "link".into()); object.insert("target".into(), target.clone().into()); }
        }
        Value::Object(object)
    }
}

impl Head {
    /// 🔖️ Validates a head record.
    pub fn from_value(value: &Value) -> Result<Head, Error> {
        let refused = || Error::Refused("head", value.to_string());
        let object = value.as_object().ok_or_else(refused)?;
        if object.len() != 5 || object.get("version").and_then(count) != Some(1) { return Err(refused()); }
        let field = |name: &str| object.get(name).and_then(count).ok_or_else(refused);
        Ok(Head { segment: field("segment")?, bytes: field("bytes")?, events: field("events")?, hlc: object.get("hlc").and_then(Value::as_str).filter(|text| hlc::is_hlc(text)).ok_or_else(refused)?.to_owned() })
    }

    /// 🖨️ The `head.json` text.
    pub fn to_json(&self) -> String { format!("{{\"version\":1,\"segment\":{},\"bytes\":{},\"events\":{},\"hlc\":\"{}\"}}", self.segment, self.bytes, self.events, self.hlc) }

    /// 📏️ Whether this head is later than the other in the journal order.
    pub fn later_than(&self, other: &Head) -> bool { self.segment > other.segment || (self.segment == other.segment && self.bytes > other.bytes) }
}
