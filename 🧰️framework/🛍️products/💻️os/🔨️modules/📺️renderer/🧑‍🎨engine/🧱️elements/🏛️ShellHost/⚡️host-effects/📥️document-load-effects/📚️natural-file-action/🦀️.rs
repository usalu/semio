//! 📚️ What an import action declares about the files it takes, and which operations several files make: the Rust twin of
//! `🟦️.ts` (`naturalFileActionV1`, the admission of `sendNaturalFilesToActionV1`), bound by `🧫️fixtures/🔣️.json`.

use semio_framework::{ActionArgDef, AppDefinition, DslValue};

const EXTENSIONS: &[(&str, &[&str])] = &[
    ("image/png", &[".png"]),
    ("image/jpeg", &[".jpg", ".jpeg"]),
    ("image/gif", &[".gif"]),
    ("image/webp", &[".webp"]),
    ("image/bmp", &[".bmp"]),
    ("image/tiff", &[".tiff", ".tif"]),
    ("image/svg+xml", &[".svg"]),
    ("application/pdf", &[".pdf"]),
    ("application/json", &[".json"]),
    ("model/obj", &[".obj"]),
    ("model/stl", &[".stl"]),
];

/// 📎️ One declared file route; with `maximum_count` one operation takes several files and `maximum_bytes` bounds their total.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NaturalFileAction {
    pub accept: Vec<String>,
    pub media_type: String,
    pub maximum_bytes: u64,
    pub maximum_count: Option<u32>,
}

impl NaturalFileAction {
    /// 🎛️ Allows the browser picker to offer a declared model type matching the accepted suffixes.
    pub fn browser_accept(&self) -> String {
        let media_type = self.media_type.to_ascii_lowercase();
        let mut accept = self.accept.join(",");
        if media_type.starts_with("model/") && EXTENSIONS.iter().any(|(mime, extensions)| {
            *mime == media_type && extensions.iter().all(|extension| self.accept.iter().any(|accepted| accepted.as_str() == *extension))
        }) {
            accept.push(',');
            accept.push_str(&media_type);
        }
        accept
    }
}

/// 🔎️ Reads the argument defaults `fileAccept`, `fileMediaType`, `fileMaximumBytes` and `fileMaximumCount`.
pub fn natural_file_action(app: &AppDefinition, action: &str) -> Option<NaturalFileAction> {
    let commands = app.commands.iter().chain(app.modes.iter().flat_map(|mode| mode.commands.iter())).map(|verb| (&verb.id, &verb.args));
    let actions = app.actions.iter().chain(app.window_kinds.iter().flat_map(|kind| kind.actions.iter())).map(|verb| (&verb.id, &verb.args));
    let (_, args) = actions.chain(commands).find(|(id, _)| *id == action)?;
    declared(args)
}

fn declared(args: &[ActionArgDef]) -> Option<NaturalFileAction> {
    let default = |id: &str| args.iter().find(|arg| arg.id == id).and_then(|arg| arg.default.as_ref());
    let accept: Vec<String> = default("fileAccept")?
        .as_str()?
        .split(',')
        .map(|entry| entry.trim().to_ascii_lowercase())
        .filter(|entry| entry.len() > 1 && entry.starts_with('.') && entry[1..].bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .collect();
    let maximum_bytes = default("fileMaximumBytes")?.as_f64().filter(|bytes| *bytes >= 1.0)? as u64;
    let maximum_count = default("fileMaximumCount").and_then(DslValue::as_f64).filter(|count| *count > 1.0).map(|count| count as u32);
    let media_type = default("fileMediaType")?.as_str()?.to_string();
    (!accept.is_empty()).then_some(NaturalFileAction { accept, media_type, maximum_bytes, maximum_count })
}

/// 📄️ One file a host holds.
#[derive(Clone, Debug)]
pub struct NaturalFileItem<H> {
    pub handle: H,
    pub name: String,
    pub media_type: String,
    pub size: u64,
}

/// 📦️ One guest operation: the bytes of `files` joined, `args` listing them when the action takes several.
#[derive(Debug)]
pub struct NaturalFileOperation<H> {
    pub name: String,
    pub extension: String,
    pub args: DslValue,
    pub extent: u64,
    pub files: Vec<H>,
}

/// 🚫️ A file the declaration leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NaturalFileLeftOut {
    TooLarge(String),
    Unfit(String),
}

/// 🗺️ One operation per file, or one for all when the action declares `maximum_count`.
pub fn plan_natural_files<H>(spec: &NaturalFileAction, args: Option<&DslValue>, files: Vec<NaturalFileItem<H>>) -> (Vec<NaturalFileOperation<H>>, Vec<NaturalFileLeftOut>) {
    let base = || args.and_then(DslValue::as_object).map(<[_]>::to_vec).unwrap_or_default();
    let mut admitted = Vec::new();
    let mut left = Vec::new();
    let mut total = 0;
    for file in files {
        let named = file.name.rfind('.').map(|at| file.name[at..].to_ascii_lowercase());
        let extension = named.filter(|named| spec.accept.contains(named)).or_else(|| {
            let media_type = file.media_type.split(';').next().unwrap_or("").trim();
            let (_, known) = EXTENSIONS.iter().find(|(mime, _)| mime.eq_ignore_ascii_case(media_type))?;
            known.iter().find(|entry| spec.accept.iter().any(|accept| accept == *entry)).map(|entry| (*entry).to_string())
        });
        let too_large = file.size + if spec.maximum_count.is_some() { total } else { 0 } > spec.maximum_bytes;
        let full = spec.maximum_count.is_some_and(|count| admitted.len() >= count as usize);
        match extension {
            _ if too_large => left.push(NaturalFileLeftOut::TooLarge(file.name)),
            Some(extension) if file.size > 0 && !full => {
                total += file.size;
                admitted.push((file, extension));
            }
            _ => left.push(NaturalFileLeftOut::Unfit(file.name)),
        }
    }
    if spec.maximum_count.is_none() {
        let operations = admitted.into_iter().map(|(file, extension)| NaturalFileOperation { name: file.name, extension, args: DslValue::object(base()), extent: file.size, files: vec![file.handle] }).collect();
        return (operations, left);
    }
    let Some((_, extension)) = admitted.first() else { return (Vec::new(), left) };
    let extension = extension.clone();
    let name = admitted.iter().map(|(file, _)| file.name.as_str()).collect::<Vec<_>>().join(", ");
    let listed = admitted.iter().map(|(file, _)| DslValue::object([("name".to_string(), DslValue::String(file.name.clone())), ("mediaType".to_string(), DslValue::String(file.media_type.clone())), ("byteLength".to_string(), DslValue::uint(file.size))])).collect();
    let mut joined = base();
    joined.push(("files".to_string(), DslValue::Array(listed)));
    let files = admitted.into_iter().map(|(file, _)| file.handle).collect();
    (vec![NaturalFileOperation { name, extension, args: DslValue::object(joined), extent: total, files }], left)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
