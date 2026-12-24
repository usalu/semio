//! 🧮️ The value tree as leaves: every scalar and empty container with its path (`members[0].span`), the cell text of a leaf, and the snapshot schema that types a cell read back.

use crate::ExchangeError;
use semio_framework_value::{DslValue, Number};

/// 🧭️ One step of a leaf path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Key(String),
    Index(usize),
}

pub type Path = Vec<Segment>;

/// 🔤️ What the snapshot schema says a leaf holds; `Free` leaves the cell to be read as a JSON literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Integer,
    Boolean,
    Free,
}

const ESCAPED: [char; 5] = ['\\', '.', '[', ']', '#'];

/// 🔑️ A key with the path punctuation escaped.
pub fn escape_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for character in key.chars() {
        if ESCAPED.contains(&character) {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// 🖨️ The path as text: keys joined by `.`, indices in brackets.
pub fn path_text(path: &[Segment]) -> String {
    let mut out = String::new();
    for (position, segment) in path.iter().enumerate() {
        match segment {
            Segment::Key(key) => {
                if position > 0 {
                    out.push('.');
                }
                out.push_str(&escape_key(key));
            }
            Segment::Index(index) => out.push_str(&format!("[{index}]")),
        }
    }
    out
}

/// 📖️ Reads [`path_text`] back.
pub fn parse_path(text: &str) -> Result<Path, ExchangeError> {
    let fail = |reason: &str| ExchangeError::new(text, reason);
    let mut path = Path::new();
    let mut characters = text.chars().peekable();
    let mut key = String::new();
    let mut has_key = false;
    while let Some(character) = characters.next() {
        match character {
            '\\' => {
                key.push(characters.next().ok_or_else(|| fail("trailing escape"))?);
                has_key = true;
            }
            '.' => {
                if has_key {
                    path.push(Segment::Key(std::mem::take(&mut key)));
                    has_key = false;
                } else if !matches!(path.last(), Some(Segment::Index(_))) {
                    return Err(fail("empty path step"));
                }
            }
            '[' => {
                if has_key {
                    path.push(Segment::Key(std::mem::take(&mut key)));
                    has_key = false;
                }
                let mut digits = String::new();
                loop {
                    match characters.next() {
                        Some(']') => break,
                        Some(digit) => digits.push(digit),
                        None => return Err(fail("unclosed index")),
                    }
                }
                path.push(Segment::Index(digits.trim().parse().map_err(|_| fail("an index is not a whole number"))?));
            }
            other => {
                key.push(other);
                has_key = true;
            }
        }
    }
    if has_key {
        path.push(Segment::Key(key));
    }
    Ok(path)
}

/// 🍃️ Every scalar and every empty container of `value`, in document order.
pub fn flatten(value: &DslValue) -> Vec<(Path, DslValue)> {
    fn walk(value: &DslValue, path: &mut Path, out: &mut Vec<(Path, DslValue)>) {
        match value {
            DslValue::Object(entries) if !entries.is_empty() => {
                for (key, child) in entries {
                    path.push(Segment::Key(key.clone()));
                    walk(child, path, out);
                    path.pop();
                }
            }
            DslValue::Array(items) if !items.is_empty() => {
                for (index, child) in items.iter().enumerate() {
                    path.push(Segment::Index(index));
                    walk(child, path, out);
                    path.pop();
                }
            }
            leaf => out.push((path.clone(), leaf.clone())),
        }
    }
    let mut out = Vec::new();
    walk(value, &mut Path::new(), &mut out);
    out
}

enum Node {
    Leaf(DslValue),
    Object(Vec<(String, Node)>),
    Array(std::collections::BTreeMap<usize, Node>),
}

impl Node {
    fn insert(&mut self, path: &[Segment], value: DslValue, place: &str) -> Result<(), ExchangeError> {
        let conflict = || ExchangeError::new(place, "the same path is given two different shapes");
        let Some((head, rest)) = path.split_first() else {
            *self = Node::Leaf(value);
            return Ok(());
        };
        if matches!(self, Node::Leaf(DslValue::Null)) {
            *self = match head {
                Segment::Key(_) => Node::Object(Vec::new()),
                Segment::Index(_) => Node::Array(Default::default()),
            };
        }
        match (self, head) {
            (Node::Object(entries), Segment::Key(key)) => {
                let position = match entries.iter().position(|(name, _)| name == key) {
                    Some(position) => position,
                    None => {
                        entries.push((key.clone(), Node::Leaf(DslValue::Null)));
                        entries.len() - 1
                    }
                };
                entries[position].1.insert(rest, value, place)
            }
            (Node::Array(items), Segment::Index(index)) => items.entry(*index).or_insert(Node::Leaf(DslValue::Null)).insert(rest, value, place),
            _ => Err(conflict()),
        }
    }

    fn finish(self) -> DslValue {
        match self {
            Node::Leaf(value) => value,
            Node::Object(entries) => DslValue::Object(entries.into_iter().map(|(key, node)| (key, node.finish())).collect()),
            Node::Array(items) => DslValue::Array(items.into_values().map(Node::finish).collect()),
        }
    }
}

/// 🌳️ Rebuilds the value tree from leaves; gaps in array indices close up, so a deleted spreadsheet row stays deleted.
pub fn unflatten(leaves: impl IntoIterator<Item = (Path, DslValue)>) -> Result<DslValue, ExchangeError> {
    let mut root = Node::Leaf(DslValue::Null);
    for (path, value) in leaves {
        let place = path_text(&path);
        root.insert(&path, value, &place)?;
    }
    Ok(match root {
        Node::Leaf(DslValue::Null) => DslValue::Object(Vec::new()),
        node => node.finish(),
    })
}

fn literal(text: &str) -> Option<DslValue> {
    match text {
        "true" | "TRUE" => Some(DslValue::Bool(true)),
        "false" | "FALSE" => Some(DslValue::Bool(false)),
        _ => number(text),
    }
}

fn number(text: &str) -> Option<DslValue> {
    let shaped = text.starts_with(|c: char| c.is_ascii_digit() || c == '-') && !text.ends_with(|c: char| !c.is_ascii_digit());
    if !shaped {
        return None;
    }
    if !text.contains(['.', 'e', 'E']) {
        if let Ok(value) = text.parse::<u64>() {
            return Some(DslValue::uint(value));
        }
        if let Ok(value) = text.parse::<i64>() {
            return Some(DslValue::int(value));
        }
    }
    text.parse::<f64>().ok().filter(|value| value.is_finite()).map(DslValue::float)
}

fn quoted(text: &str, kind: Kind) -> bool {
    text.is_empty() || matches!(text, "null" | "[]" | "{}") || text.starts_with('"') || text.chars().any(char::is_control) || (kind != Kind::Text && literal(text).is_some())
}

/// 🖨️ The cell text of one leaf. Strings stand verbatim unless they would read back as something else, then they are JSON strings.
pub fn cell_text(value: &DslValue, kind: Kind) -> String {
    match value {
        DslValue::Null => "null".into(),
        DslValue::Bool(flag) => flag.to_string(),
        DslValue::Number(Number::UInt(number)) => number.to_string(),
        DslValue::Number(Number::Int(number)) => number.to_string(),
        DslValue::Number(Number::Float(number)) => format!("{number:?}"),
        DslValue::String(text) if quoted(text, kind) => semio_framework_pack_json::to_json_string(value),
        DslValue::String(text) => text.clone(),
        DslValue::Array(items) if items.is_empty() => "[]".into(),
        DslValue::Object(entries) if entries.is_empty() => "{}".into(),
        other => semio_framework_pack_json::to_json_string(other),
    }
}

/// 📖️ Reads one cell under the schema's kind; a blank cell means the field is absent.
pub fn parse_cell(text: &str, kind: Kind, place: &str) -> Result<Option<DslValue>, ExchangeError> {
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |reason: String| ExchangeError::new(place, reason);
    let value = match text {
        "null" => DslValue::Null,
        "[]" => DslValue::Array(Vec::new()),
        "{}" => DslValue::Object(Vec::new()),
        _ if text.starts_with('"') => semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| fail(error.to_string()))?,
        _ => match kind {
            Kind::Text => DslValue::String(text.to_string()),
            Kind::Number => number(text.trim()).map(|value| DslValue::float(value.as_f64().unwrap_or_default())).ok_or_else(|| fail(format!("'{text}' is not a number")))?,
            Kind::Integer => match number(text.trim()) {
                Some(value) if value.as_u64().is_some() || value.as_i64().is_some() => value,
                _ => return Err(fail(format!("'{text}' is not a whole number"))),
            },
            Kind::Boolean => match literal(text.trim()) {
                Some(value @ DslValue::Bool(_)) => value,
                _ => return Err(fail(format!("'{text}' is not true or false"))),
            },
            Kind::Free => literal(text).unwrap_or_else(|| DslValue::String(text.to_string())),
        },
    };
    Ok(Some(value))
}

/// 🧬️ The snapshot JSON schema of one norm, asked which kind a path holds.
#[derive(Clone, Debug)]
pub struct Schema {
    root: DslValue,
}

impl Schema {
    pub fn parse(source: &str) -> Result<Self, ExchangeError> {
        semio_framework_pack_json::from_json_str::<DslValue>(source, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|root| Self { root }).map_err(|error| ExchangeError::new("schema", error.to_string()))
    }

    fn expand<'a>(&'a self, node: &'a DslValue, depth: usize, out: &mut Vec<&'a DslValue>) {
        if depth > 32 {
            return;
        }
        if let Some(reference) = node.get("$ref").and_then(DslValue::as_str) {
            if let Some(target) = reference.strip_prefix("#/").and_then(|pointer| pointer.split('/').try_fold(&self.root, |at, key| at.get(key))) {
                self.expand(target, depth + 1, out);
            }
            return;
        }
        let mut branched = false;
        for union in ["oneOf", "anyOf", "allOf"] {
            if let Some(branches) = node.get(union).and_then(DslValue::as_array) {
                branched = true;
                branches.iter().for_each(|branch| self.expand(branch, depth + 1, out));
            }
        }
        if !branched || node.get("properties").is_some() || node.get("type").is_some() {
            out.push(node);
        }
    }

    /// 🔎️ The kind of the leaf at `path`.
    pub fn kind(&self, path: &[Segment]) -> Kind {
        let mut nodes = Vec::new();
        self.expand(&self.root, 0, &mut nodes);
        for segment in path {
            let mut next = Vec::new();
            for node in &nodes {
                let child = match segment {
                    Segment::Key(key) => node.get("properties").and_then(|properties| properties.get(key)).or_else(|| node.get("additionalProperties").filter(|extra| extra.as_object().is_some())),
                    Segment::Index(index) => node.get("prefixItems").and_then(DslValue::as_array).and_then(|items| items.get(*index)).or_else(|| node.get("items")),
                };
                if let Some(child) = child {
                    self.expand(child, 0, &mut next);
                }
            }
            nodes = next;
        }
        let mut kinds = Vec::new();
        for node in nodes {
            let names: Vec<&str> = match node.get("type") {
                Some(DslValue::String(name)) => vec![name.as_str()],
                Some(DslValue::Array(names)) => names.iter().filter_map(DslValue::as_str).collect(),
                _ => match node.get("enum").and_then(DslValue::as_array).map(<[DslValue]>::to_vec).or_else(|| node.get("const").map(|value| vec![value.clone()])) {
                    Some(values) if values.iter().all(|value| matches!(value, DslValue::String(_) | DslValue::Null)) => vec!["string"],
                    _ => vec![""],
                },
            };
            for name in names {
                let kind = match name {
                    "null" => continue,
                    "string" => Kind::Text,
                    "number" => Kind::Number,
                    "integer" => Kind::Integer,
                    "boolean" => Kind::Boolean,
                    _ => Kind::Free,
                };
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
        match kinds.as_slice() {
            [kind] => *kind,
            [Kind::Number, Kind::Integer] | [Kind::Integer, Kind::Number] => Kind::Number,
            _ => Kind::Free,
        }
    }
}
