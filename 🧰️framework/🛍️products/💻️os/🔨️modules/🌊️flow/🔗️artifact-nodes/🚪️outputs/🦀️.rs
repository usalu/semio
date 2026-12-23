//! 🚪️ The requests behind the `outputAction` and `outputExport` widgets: an action to run and a file to download. Every format,
//! action and refusal, with its words, is one list: `🔣️.json`.

use crate::ports::Label;
use crate::write_value;
use semio_framework_io_base64::{base64_standard_decode, base64_standard_encode};
use semio_framework_mesh_engine::io::text::mesh_to_obj;
use semio_framework_mesh_engine::io::{GlbExporter, MeshExporter};
use semio_framework_mesh_engine::MeshData;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_value::{DslValue, Number};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// 🗂️ One export format: what it is called and which value it needs.
#[derive(Clone, Debug, PartialEq, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Format {
    pub id: String,
    pub mime_type: String,
    pub label: Label,
    pub summary: Label,
    pub needs: Label,
}

/// 🎚️ One argument of an action: `text`, `number`, `boolean` or `list`.
#[derive(Clone, Debug, PartialEq, FromValue)]
pub struct Argument {
    pub name: String,
    #[value(rename = "type")]
    pub value_type: String,
    pub required: bool,
    pub label: Label,
}

/// 🕹️ One action an action widget can run.
#[derive(Clone, Debug, PartialEq, FromValue)]
pub struct ActionKind {
    pub id: String,
    pub label: Label,
    pub args: Vec<Argument>,
}

/// 🗣️ The words of one refusal.
#[derive(Clone, Debug, PartialEq, FromValue)]
pub struct RefusalText {
    pub code: String,
    pub label: Label,
}

/// 📚️ The whole list.
#[derive(Clone, Debug, PartialEq, FromValue)]
pub struct Catalogue {
    pub formats: Vec<Format>,
    pub actions: Vec<ActionKind>,
    pub refusals: Vec<RefusalText>,
}

/// 📚️ The list every palette, inspector and run reads.
pub fn catalogue() -> &'static Catalogue {
    static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| from_json_str(include_str!("🔣️.json"), JsonMemberPolicy::Reject).expect("the output catalogue is well formed"));
    &CATALOGUE
}

/// 📄️ A file the host downloads, in the shape of the `downloadMediaExport` effect.
#[derive(Clone, Debug, PartialEq, ToValue)]
#[value(rename_all = "camelCase")]
pub struct File {
    pub filename: String,
    pub mime_type: String,
    pub data: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
}

/// ▶️ An action the host dispatches.
#[derive(Clone, Debug, PartialEq, ToValue)]
pub struct Action {
    pub action: String,
    pub args: DslValue,
}

/// 🧯️ Why an output widget cannot run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    UnsupportedFormat,
    Unfit,
    NoAction,
    UnknownAction,
    MissingArgument,
}

impl Refusal {
    /// 🔖️ The stable code.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnsupportedFormat => "unsupported-format",
            Self::Unfit => "unfit-value",
            Self::NoAction => "no-action",
            Self::UnknownAction => "unknown-action",
            Self::MissingArgument => "missing-argument",
        }
    }

    /// 🗣️ The words the user reads; a value that does not fit a known format says what the format needs.
    pub fn label(self, format: &str) -> Label {
        let needs = (self == Self::Unfit).then(|| catalogue().formats.iter().find(|entry| entry.id == format).map(|entry| entry.needs.clone())).flatten();
        needs.or_else(|| catalogue().refusals.iter().find(|entry| entry.code == self.code()).map(|entry| entry.label.clone())).unwrap_or_else(|| Label { en: self.code().into(), de: self.code().into() })
    }
}

/// 🫳️ A wired value without its value-type wrappers: numbers, texts and booleans are bare, lists are arrays in index order.
pub fn plain(value: &DslValue) -> DslValue {
    match value {
        DslValue::Array(items) => DslValue::Array(items.iter().map(plain).collect()),
        DslValue::Object(entries) => match value.get("$schema").and_then(DslValue::as_str) {
            Some("number" | "text" | "boolean") => value.get("value").map_or(DslValue::Null, plain),
            Some("list") => {
                let mut rows: Vec<(usize, &DslValue)> = entries.iter().filter_map(|(key, item)| key.parse().ok().map(|index| (index, item))).collect();
                rows.sort_by_key(|row| row.0);
                DslValue::Array(rows.into_iter().map(|row| plain(row.1)).collect())
            }
            schema => DslValue::Object(entries.iter().filter(|(key, _)| !(key == "$schema" && schema == Some("dictionary"))).map(|(key, item)| (key.clone(), plain(item))).collect()),
        },
        other => other.clone(),
    }
}

/// 🔤️ Plain JSON of a value with sorted keys.
pub(crate) fn json(value: &DslValue) -> String {
    let mut out = String::new();
    write_value(value, &mut out, &|number, out| match number {
        Number::UInt(value) => out.push_str(&value.to_string()),
        Number::Int(value) => out.push_str(&value.to_string()),
        Number::Float(value) if value.is_finite() => out.push_str(&value.to_string()),
        Number::Float(_) => out.push_str("null"),
    });
    out
}

fn cell(value: &DslValue) -> String {
    let text = match value {
        DslValue::Null => String::new(),
        DslValue::String(text) => text.clone(),
        other => json(other),
    };
    if text.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

fn csv(value: &DslValue) -> String {
    let rows = match value {
        DslValue::Array(items) => items.as_slice(),
        other => std::slice::from_ref(other),
    };
    let records = !rows.is_empty() && rows.iter().all(|row| matches!(row, DslValue::Object(_)));
    let table: Vec<Vec<DslValue>> = if records {
        let header: BTreeSet<&str> = rows.iter().filter_map(DslValue::as_object).flatten().map(|(key, _)| key.as_str()).collect();
        std::iter::once(header.iter().map(|key| DslValue::String((*key).to_string())).collect())
            .chain(rows.iter().map(|row| header.iter().map(|key| row.get(key).cloned().unwrap_or(DslValue::Null)).collect()))
            .collect()
    } else {
        rows.iter().map(|row| row.as_array().map_or_else(|| vec![row.clone()], <[DslValue]>::to_vec)).collect()
    };
    table.iter().map(|row| format!("{}\r\n", row.iter().map(cell).collect::<Vec<_>>().join(","))).collect()
}

fn svg(value: &DslValue) -> Result<String, Refusal> {
    let text = value.as_str().ok_or(Refusal::Unfit)?;
    let head = text.trim_start();
    (head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))).then(|| text.to_string()).ok_or(Refusal::Unfit)
}

fn binary(text: &str, signature: &[u8]) -> Result<String, Refusal> {
    let bytes = base64_standard_decode(text).map_err(|_| Refusal::Unfit)?;
    bytes.starts_with(signature).then(|| text.to_string()).ok_or(Refusal::Unfit)
}

fn png(value: &DslValue) -> Result<String, Refusal> {
    let url = value.as_str().or_else(|| value.get("dataUrl").and_then(DslValue::as_str)).ok_or(Refusal::Unfit)?;
    binary(url.strip_prefix("data:image/png;base64,").ok_or(Refusal::Unfit)?, b"\x89PNG\r\n\x1a\n")
}

fn mesh(value: &DslValue) -> Result<MeshData, Refusal> {
    let data = value.get("data").and_then(DslValue::as_str).filter(|_| value.get("$schema").and_then(DslValue::as_str) == Some("mesh")).ok_or(Refusal::Unfit)?;
    let source: DslValue = from_json_str(data, JsonMemberPolicy::Reject).map_err(|_| Refusal::Unfit)?;
    let rows = |key: &str| source.get(key).and_then(DslValue::as_array).ok_or(Refusal::Unfit);
    let mut mesh = MeshData::default();
    for vertex in rows("vertices")? {
        let axes = vertex.as_array().filter(|axes| axes.len() == 3).ok_or(Refusal::Unfit)?;
        for axis in axes {
            mesh.positions.push(axis.as_f64().ok_or(Refusal::Unfit)? as f32);
        }
    }
    let vertices = mesh.positions.len() / 3;
    for face in rows("faces")? {
        let corners = face.as_array().ok_or(Refusal::Unfit)?.iter().map(|corner| corner.as_u64().filter(|index| (*index as usize) < vertices).map(|index| index as u32).ok_or(Refusal::Unfit)).collect::<Result<Vec<_>, _>>()?;
        for pair in corners.windows(2).skip(1) {
            mesh.indices.extend([corners[0], pair[0], pair[1]]);
        }
    }
    (!mesh.indices.is_empty()).then_some(mesh).ok_or(Refusal::Unfit)
}

fn obj(value: &DslValue) -> Result<String, Refusal> {
    match value.as_str() {
        Some(text) => text.lines().any(|line| line.starts_with("v ")).then(|| text.to_string()).ok_or(Refusal::Unfit),
        None => mesh(value).map(|mesh| mesh_to_obj(&mesh, "mesh")),
    }
}

fn glb(value: &DslValue) -> Result<String, Refusal> {
    match value.as_str() {
        Some(text) => binary(text, b"glTF"),
        None => GlbExporter.export(&mesh(value)?).map(base64_standard_encode).map_err(|_| Refusal::Unfit),
    }
}

/// 💾️ The file of an export widget in one of the listed formats; `png` and `glb` travel as base64.
pub fn export(format: &str, name: &str, value: &DslValue) -> Result<File, Refusal> {
    let kind = catalogue().formats.iter().find(|entry| entry.id == format).ok_or(Refusal::UnsupportedFormat)?;
    let value = plain(value);
    let (data, encoding) = match format {
        "json" => (json(&value), None),
        "csv" => (csv(&value), None),
        "txt" => (value.as_str().map_or_else(|| json(&value), str::to_string), None),
        "svg" => (svg(&value)?, None),
        "obj" => (obj(&value)?, None),
        "png" => (png(&value)?, Some("base64".to_string())),
        "glb" => (glb(&value)?, Some("base64".to_string())),
        _ => return Err(Refusal::UnsupportedFormat),
    };
    let stem: String = if name.is_empty() { "export" } else { name }.chars().map(|character| if "/\\:*?\"<>|".contains(character) || character < ' ' { '_' } else { character }).collect();
    Ok(File { filename: format!("{stem}.{format}"), mime_type: kind.mime_type.clone(), data, encoding })
}

/// 🎚️ `value` as an argument of type `value_type`; a text is read as that type.
pub fn argument(value_type: &str, value: &DslValue) -> Option<DslValue> {
    let value = plain(value);
    let text = |value: &DslValue| value.as_str().map(str::to_string).or_else(|| matches!(value, DslValue::Number(_) | DslValue::Bool(_)).then(|| json(value)));
    match value_type {
        "text" => text(&value).filter(|text| !text.is_empty()).map(DslValue::String),
        "number" => value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).filter(|number: &f64| number.is_finite()).map(|number| DslValue::Number(Number::Float(number))),
        "boolean" => value.as_bool().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).map(DslValue::Bool),
        "list" => {
            let items: Vec<DslValue> = match &value {
                DslValue::Array(items) => items.iter().filter_map(text).map(DslValue::String).collect(),
                other => text(other).map(|joined| joined.split(',').map(str::trim).filter(|item| !item.is_empty()).map(|item| DslValue::String(item.to_string())).collect()).unwrap_or_default(),
            };
            (!items.is_empty()).then_some(DslValue::Array(items))
        }
        _ => None,
    }
}

/// 🕹️ The request of an action widget. Its arguments are its input: a wired dictionary names them, and a wired single value fills
/// the only argument, or the only required one.
pub fn action(id: &str, wired: Option<&DslValue>) -> Result<Action, Refusal> {
    if id.is_empty() {
        return Err(Refusal::NoAction);
    }
    let kind = catalogue().actions.iter().find(|entry| entry.id == id).ok_or(Refusal::UnknownAction)?;
    let wired = wired.map(plain);
    let named = wired.as_ref().filter(|value| kind.args.iter().any(|arg| value.get(&arg.name).is_some()));
    let required: Vec<&Argument> = kind.args.iter().filter(|arg| arg.required).collect();
    let single = match (kind.args.as_slice(), required.as_slice()) {
        ([only], _) => Some(only.name.as_str()),
        (_, [only]) => Some(only.name.as_str()),
        _ => None,
    };
    let mut args = Vec::new();
    for arg in &kind.args {
        let given = match (named, wired.as_ref()) {
            (Some(value), _) => value.get(&arg.name),
            (None, Some(value)) if single == Some(arg.name.as_str()) => Some(value),
            _ => None,
        };
        match given.and_then(|value| argument(&arg.value_type, value)) {
            Some(value) => args.push((arg.name.clone(), value)),
            None if arg.required => return Err(Refusal::MissingArgument),
            None => {}
        }
    }
    Ok(Action { action: id.into(), args: DslValue::Object(args) })
}
