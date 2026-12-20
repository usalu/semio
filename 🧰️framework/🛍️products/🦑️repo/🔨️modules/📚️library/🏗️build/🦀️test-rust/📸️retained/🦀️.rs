use super::{Metadata, Part, cargo_arguments, library_kind, normalize};
use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

#[path = "🧾️receipt/🦀️.rs"]
pub mod receipt;

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Selector {
    version: u8,
    digest: String,
    manifest: String,
    package: String,
    target: Target,
    filter: String,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Target {
    Lib {},
    Test { name: String },
}

impl Selector {
    fn valid(&self) -> bool {
        self.version == 1 && lower_hex(&self.digest, 64) && manifest_name(&self.manifest)
            && cargo_name(&self.package) && filter_name(&self.filter)
            && match &self.target {
                Target::Lib {} => true,
                Target::Test { name } => cargo_name(name),
            }
    }
}

fn lower_hex(value: &str, width: usize) -> bool {
    value.len() == width && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Request,
    Source,
    Package,
    Target,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Selection {
    pub binary: String,
    pub arguments: Vec<String>,
}

fn cargo_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 128 && bytes.next().is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_') && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn filter_name(name: &str) -> bool {
    name.len() <= 256
        && name.split("::").all(|part| {
            let mut bytes = part.bytes();
            bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_') && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
}

fn manifest_name(name: &str) -> bool {
    let mut parts = name.rsplit('/');
    name.chars().count() <= 256 && parts.next() == Some("Cargo.toml") && parts.all(|part| !part.is_empty() && !part.ends_with(['.', ' ']) && !part.chars().any(|letter| letter <= '\u{1f}' || "\\:\"<>|?*".contains(letter)))
}

fn unique<T>(values: impl IntoIterator<Item = T>) -> Option<T> {
    let mut values = values.into_iter();
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

/// 🧊️ Resolves one literal test against metadata discovered by the owner of the retained source.
pub fn select(request: &[u8], held_root: &Path, held_digest: &str, metadata: &[u8], physical: impl Fn(&Path) -> Option<PathBuf>) -> Result<Selection, Refusal> {
    let request: Selector = serde_json::from_slice(request).map_err(|_| Refusal::Request)?;
    if !request.valid() {
        return Err(Refusal::Request);
    }
    let target = match &request.target {
        Target::Lib {} => None,
        Target::Test { name } => Some(name.as_str()),
    };
    let manifest = held_root.join(&request.manifest);
    let at = |path: &Path| path.is_absolute().then(|| physical(path)).flatten();
    if request.digest != held_digest || at(held_root).as_deref() != Some(held_root) || at(&manifest).as_deref() != Some(manifest.as_path()) {
        return Err(Refusal::Source);
    }
    let metadata: Metadata = serde_json::from_slice(metadata).map_err(|_| Refusal::Source)?;
    if metadata.workspace_root.as_deref().map(Path::new).and_then(at).as_deref() != manifest.parent() {
        return Err(Refusal::Source);
    }
    let inside = |path: Option<&str>| path.map(Path::new).and_then(at).is_some_and(|path| path != held_root && path.starts_with(held_root) && !path.components().any(|part| matches!(part, Component::ParentDir)));
    let owner = unique(metadata.packages.iter().filter(|row| row.name == request.package && metadata.workspace_members.contains(&row.id))).ok_or(Refusal::Package)?;
    if !inside(owner.manifest_path.as_deref()) {
        return Err(Refusal::Source);
    }
    let chosen = unique(owner.targets.iter().filter(|row| match target {
        None => row.kind.iter().any(|kind| library_kind(kind)),
        Some(name) => row.name == name && row.kind.iter().any(|kind| kind == "test"),
    }))
    .filter(|row| row.test == Some(true) && cargo_name(&row.name))
    .ok_or(Refusal::Target)?;
    if !inside(chosen.src_path.as_deref()) {
        return Err(Refusal::Source);
    }
    let binary = normalize(&chosen.name);
    let part = Part { package: request.package, binary: binary.clone(), filters: vec![request.filter] };
    let mut arguments = cargo_arguments(target, &[part]);
    arguments.splice(1..1, ["--manifest-path".into(), request.manifest, "--offline".into(), "--locked".into()]);
    Ok(Selection { binary, arguments })
}
