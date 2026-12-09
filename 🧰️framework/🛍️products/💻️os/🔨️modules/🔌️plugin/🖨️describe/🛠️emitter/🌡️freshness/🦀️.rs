//! 🌡️ Freshness of the published descriptor emitter: which hashed workspace sources of its compiler receipt are missing or changed now. File digests, the Cargo lock projection and cancellation are ports, so the decision is the same on every host.
//! @see ../📋️contract/🦀️.rs

use crate::contract::is_digest;
use crate::path::{is_absolute, join, js_order, relative, resolve};
use crate::text::Text;
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use std::collections::BTreeMap;

const SNAPSHOT_SCHEMA: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json");

/// 🎯️ The Cargo target of the emitter build.
pub const BUILD_TARGET: &str = "@semio-tech/os-plugin-describe-rs:build";

/// 📸️ The directory and id width of a checkout snapshot, `definitions.Protocol` of the checkout snapshot schema.
fn snapshot_place() -> (String, usize) {
    let schema = Json::parse(SNAPSHOT_SCHEMA).expect("the checkout snapshot schema is valid JSON");
    let place = schema.get("definitions").and_then(|rows| rows.get("Protocol")).and_then(|row| row.get("const")).expect("protocol");
    (place.get("directory").and_then(Json::as_str).expect("directory").to_owned(), place.get("idCharacters").and_then(Json::as_f64).expect("id width") as usize)
}

fn line_terminator(character: char) -> bool { matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

/// 🧭️ The workspace-relative path (posix) of a file below ANY checkout snapshot root (`<state>/c/<id>/<path>`), or `None` for every other path.
pub fn checkout_snapshot_relative(path: &str) -> Option<String> {
    let (directory, width) = snapshot_place();
    let characters: Vec<char> = path.chars().collect();
    let separator = |character: char| character == '/' || character == '\\';
    let name: Vec<char> = directory.chars().collect();
    for start in 1..characters.len() {
        if characters[..start].iter().any(|character| line_terminator(*character)) { break; }
        if !separator(characters[start - 1]) || characters.get(start..start + name.len()) != Some(&name[..]) { continue; }
        let after = start + name.len();
        if !characters.get(after).is_some_and(|character| separator(*character)) { continue; }
        let id = characters.get(after + 1..after + 1 + width);
        if !id.is_some_and(|id| id.iter().all(|character| character.is_ascii_digit() || ('a'..='f').contains(character))) { continue; }
        let rest = &characters[after + 1 + width..];
        if rest.is_empty() { return None; }
        if !separator(rest[0]) || rest[1..].iter().any(|character| line_terminator(*character)) { continue; }
        let tail: String = rest[1..].iter().collect();
        return if tail.is_empty() { None } else { Some(tail.split(['/', '\\']).collect::<Vec<_>>().join("/")) };
    }
    None
}

/// 🔁️ Names the file of `root` that a recorded absolute path stands for: the path itself when it lies in `root`, the same workspace-relative file of `root` when it was recorded below a checkout snapshot or below the live `origin` workspace, else the path unchanged.
pub fn recorded_path(root: &str, path: &str, origin: Option<&str>) -> String {
    if let Some(snapshot) = checkout_snapshot_relative(path) { return join(&[root, &snapshot]); }
    let local = relative(root, path);
    if !local.is_empty() && !local.starts_with("..") && !is_absolute(&local) { return path.to_owned(); }
    let Some(origin) = origin.filter(|origin| resolve(origin) != root) else { return path.to_owned() };
    let live = relative(&resolve(origin), path);
    if live.is_empty() || live.starts_with("..") || is_absolute(&live) || live.split('/').next() == Some(".cache") { path.to_owned() } else { join(&[root, &live]) }
}

/// 📇️ The file digests the freshness check compares against; `None` stands for a file that cannot be read now.
pub trait FileDigests {
    fn sha256(&self, path: &str) -> Option<String>;
}

/// 📇️ Digests the files of the local file system.
pub struct DiskDigests;

impl FileDigests for DiskDigests {
    fn sha256(&self, path: &str) -> Option<String> { std::fs::read(path).ok().map(|bytes| sha256_hex(&bytes)) }
}

/// 🌡️ How many workspace sources were checked and which of them, as posix paths relative to the workspace, are stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stale { pub checked: usize, pub stale: Vec<String> }

fn refuse(en: &str, de: &str) -> Text { Text::new(en, de) }

/// 🌡️ Lists the workspace sources that the emitter's compiler receipt hashed and that are missing or differ now. Dependency sources under `.cache` are versioned and immutable, so only authored files count; a cancelled run is `Err(None)`.
pub fn stale_inputs(receipt: &str, workspace: &str, origin: Option<&str>, digests: &dyn FileDigests, cancelled: &dyn Fn() -> bool) -> Result<Stale, Option<Text>> {
    let root = resolve(workspace);
    let missing = || Some(refuse("Descriptor emitter compiler receipt without hashed inputs", "Beleg des Deskriptor-Emitter-Compilers ohne gehashte Eingaben"));
    let parsed = Json::parse(receipt).ok_or_else(missing)?;
    let (Some(Json::Arr(strings)), Some(Json::Arr(inputs))) = (parsed.get("strings"), parsed.get("inputs")) else { return Err(missing()) };
    let mut sources: Vec<(String, String, String)> = Vec::new();
    for input in inputs {
        let Json::Arr(row) = input else { return Err(missing()) };
        let recorded = row.first().and_then(Json::as_f64).filter(|index| index.fract() == 0.0 && *index >= 0.0).and_then(|index| strings.get(index as usize)).and_then(Json::as_str);
        let path = recorded.map(|recorded| if is_absolute(recorded) { recorded_path(&root, recorded, origin) } else { recorded.to_owned() });
        let (Some(path), Some("file"), Some(sha256)) = (path, row.get(1).and_then(Json::as_str), row.get(2).and_then(Json::as_str)) else { continue };
        if !is_digest(sha256) || !is_absolute(&path) { continue; }
        let local = relative(&root, &path);
        if local.is_empty() || local.starts_with("..") || is_absolute(&local) || local.split('/').next() == Some(".cache") { continue; }
        sources.push((path, local, sha256.to_owned()));
    }
    let mut stale = Vec::new();
    for (path, local, sha256) in &sources {
        if cancelled() { return Err(None); }
        if digests.sha256(path).as_deref() != Some(sha256) { stale.push(local.clone()); }
    }
    stale.sort_by(|left, right| js_order(left, right));
    Ok(Stale { checked: sources.len(), stale })
}

/// 🧷️ The Cargo lock and manifest projection of the native build: the digest two files share when only unselected parts differ. The projection is owned by the Cargo component pass, never by this model.
pub trait CargoProjection {
    fn lock_path(&self, arguments: &[String]) -> Option<String>;
    fn lock_roots(&self, manifest: &str, arguments: &[String]) -> Vec<String>;
    fn lock_digest(&self, bytes: &[u8], roots: &[String]) -> String;
    fn manifest_digest(&self, bytes: &[u8]) -> String;
}

/// 🧷️ One recorded invocation input: a path and the digest it had, `None` when it was absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvocationInput { pub path: String, pub sha256: Option<String> }

/// 🧷️ The parts of a recorded Cargo observation the freshness of the captured emitter reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation { pub manifest: String, pub arguments: Vec<String>, pub unit_manifests: Vec<String>, pub inputs: Vec<InvocationInput> }

/// 🧷️ The retained compilation: the Cargo home of its origin and its retained blobs by logical name.
pub struct Retained { pub cargo_home: String, pub files: BTreeMap<String, String> }

/// 📖️ Reads the bytes of a file; `None` when it does not exist, `Err` for any other failure.
pub trait FileReader {
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, Text>;
}

/// 🧷️ Checks the manifests and configuration of the captured emitter, comparing the workspace lock's selected package closure to its verified retained bytes.
pub fn stale_cargo_inputs(recorded: &Observation, workspace: &str, retained: &Retained, live_origin: Option<&str>, projection: &dyn CargoProjection, reader: &dyn FileReader, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, Option<Text>> {
    let root = resolve(workspace);
    let to = |path: &str| if is_absolute(path) { recorded_path(&root, path, live_origin) } else { path.to_owned() };
    let manifest = recorded_path(&root, &recorded.manifest, live_origin);
    let arguments: Vec<String> = recorded.arguments.iter().map(|argument| to(argument)).collect();
    let lock = join(&[&root, "Cargo.lock"]);
    let root_manifest = join(&[&root, "Cargo.toml"]);
    let mut manifests: Vec<String> = vec![manifest.clone(), root_manifest.clone()];
    let recorded_lock = projection.lock_path(&arguments).unwrap_or_else(|| lock.clone());
    let config: Vec<String> = ["config", "config.toml"].iter().map(|name| join(&[&retained.cargo_home, name])).collect();
    manifests.extend(recorded.unit_manifests.iter().map(|path| resolve(&recorded_path(&root, path, live_origin))));
    let inputs: Vec<InvocationInput> = recorded.inputs.iter().map(|row| InvocationInput { path: recorded_path(&root, &row.path, live_origin), sha256: row.sha256.clone() }).filter_map(|row| if row.path == recorded_lock { Some(InvocationInput { path: lock.clone(), ..row }) } else if row.path == lock { None } else { Some(row) }).filter(|row| {
        if config.contains(&row.path) { return true; }
        let local = relative(&root, &row.path);
        let name = row.path.rsplit('/').next().unwrap_or("");
        !local.is_empty() && !local.starts_with("..") && !is_absolute(&local) && local.split('/').next() != Some(".cache") && (manifests.contains(&row.path) || row.path == lock || ["config", "config.toml", "rust-toolchain", "rust-toolchain.toml"].contains(&name))
    }).collect();
    if !inputs.iter().any(|row| row.path == lock && row.sha256.is_some()) || !inputs.iter().any(|row| row.path == manifest && row.sha256.is_some()) {
        return Err(Some(refuse("Descriptor emitter receipt without its Cargo lock and manifest", "Beleg des Deskriptor-Emitters ohne Cargo-Sperrdatei und Manifest")));
    }
    let text = reader.read(&manifest).map_err(Some)?.ok_or_else(|| Some(refuse("Descriptor emitter receipt without its Cargo lock and manifest", "Beleg des Deskriptor-Emitters ohne Cargo-Sperrdatei und Manifest")))?;
    let roots = projection.lock_roots(&String::from_utf8_lossy(&text), &arguments);
    let mut stale = Vec::new();
    for row in &inputs {
        if cancelled() { return Err(None); }
        let fresh = match reader.read(&row.path) {
            Ok(Some(current)) => {
                if Some(sha256_hex(&current)) == row.sha256 { true } else if let Some(expected) = row.sha256.as_deref().filter(|_| row.path == lock || row.path == root_manifest) {
                    match retained.files.get(&format!("blobs/{expected}")).map(|path| reader.read(path)) {
                        Some(Ok(Some(original))) if sha256_hex(&original) == expected => if row.path == lock { projection.lock_digest(&current, &roots) == projection.lock_digest(&original, &roots) } else { projection.manifest_digest(&current) == projection.manifest_digest(&original) },
                        _ => false,
                    }
                } else { false }
            }
            Ok(None) => row.sha256.is_none(),
            Err(_) => false,
        };
        if !fresh { stale.push(relative(&root, &row.path)); }
    }
    stale.sort_by(|left, right| js_order(left, right));
    Ok(stale)
}
