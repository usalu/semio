//! 🕰️ Generation: the published pointer and manifest of the graph store read as plain files (the owner table is counted, not walked), with how many owners the last verification covered; the graph itself is never loaded.
//!
//! @see ../🟦️.ts `readFleetGenerationV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../🕸️graph/🕰️generations/🧬️schema/🔣️.json")).expect("generation schema")["definitions"]["Policy"]["const"].clone());

fn digest(value: &Json) -> bool { value.text().len() == 64 && value.text().bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn whole(value: &Json) -> bool { value.is_number() && value.num().fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&value.num()) }

fn pointer_valid(pointer: &Json) -> bool {
    let known = pointer.entries().iter().all(|(key, _)| ["version", "generation", "manifest", "parent", "reason", "verified"].contains(&key.as_str()));
    let verified = pointer.at("verified");
    let verified_valid = !pointer.is_defined("verified") || verified.entries().len() == 3 && whole(verified.at("atMs")) && whole(verified.at("count")) && verified.at("owners").as_str().is_some();
    known && pointer.at("version").num() == 1.0 && whole(pointer.at("generation")) && (pointer.at("manifest").is_null() || digest(pointer.at("manifest")))
        && pointer.is_defined("parent") && (pointer.at("parent").is_null() || digest(pointer.at("parent"))) && verified_valid
}

fn popcount(owners: &str) -> u64 {
    semio_framework_io_base64::base64_standard_decode(owners).map_or(0, |bytes| bytes.iter().map(|byte| u64::from(byte.count_ones())).sum())
}

fn read_file(path: &Path) -> Result<Json, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Json::parse(&text).ok_or_else(|| format!("{}: not JSON", path.display()))
}

/// 🕰️ The generation fact: the pointer, the manifest and the verification of the graph store; nothing while no generation is published.
pub fn read_facts(directory: &Path) -> Result<Json, String> { read_facts_cached(directory, None) }

/// 🗃️ The same fact with the digest of the manifest (its name), its size and its stamp as the key of a remembered projection: a manifest is named by its digest, so an equal key is the same manifest and the owner table is not parsed again.
pub fn read_facts_cached(directory: &Path, cache: Option<&Path>) -> Result<Json, String> {
    let (pointer_name, manifests) = (POLICY["pointer"].as_str().unwrap_or("current.json"), POLICY["manifests"].as_str().unwrap_or("m"));
    if !directory.join(pointer_name).exists() { return Ok(Json::obj()); }
    let pointer = read_file(&directory.join(pointer_name))?;
    if !pointer_valid(&pointer) { return Err(format!("fleet.generation-pointer-invalid: {}", pointer.compact())); }
    if pointer.at("manifest").is_null() { return Ok(Json::obj()); }
    let path = directory.join(manifests).join(format!("{}.json", pointer.at("manifest").text()));
    let meta = std::fs::metadata(&path).ok();
    let stamp = meta.as_ref().map(|meta| (meta.len(), meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |time| time.as_nanos() as u64)));
    let key = stamp.map(|(size, nanos)| format!("{}:{size}:{nanos}", pointer.at("manifest").text()));
    let remembered = cache.zip(key.as_ref()).and_then(|(file, key)| Json::parse(&std::fs::read_to_string(file).ok()?).filter(|row| row.at("key").text() == key));
    let projection = match remembered {
        Some(row) => row.at("manifest").clone(),
        None => {
            let manifest = read_file(&path)?;
            let built = manifest.at("built");
            if !whole(manifest.at("generation")) || !matches!(manifest.at("owners"), Json::Obj(_)) || !digest(manifest.at("implementation")) || !["cold", "delta", "refresh"].contains(&built.at("kind").text()) || !matches!(built.at("dirty"), Json::Arr(_)) {
                return Err(format!("fleet.generation-manifest-invalid: {}", path.display()));
            }
            let projection = obj! {"kind" => built.at("kind").clone(), "dirty" => built.at("dirty").list().len(), "owners" => manifest.at("owners").entries().len(), "implementation" => manifest.at("implementation").clone()};
            if let Some((file, key)) = cache.zip(key.as_ref()) { remember(file, &obj! {"key" => key.as_str(), "manifest" => projection.clone()}); }
            projection
        }
    };
    let published = std::fs::metadata(&path).ok().and_then(|meta| meta.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |time| time.as_millis() as u64);
    let verified = pointer.at("verified");
    Ok(obj! {"generation" => obj! {
        "number" => pointer.at("generation").clone(),
        "built" => obj! {"kind" => projection.at("kind").clone(), "dirty" => projection.at("dirty").clone()},
        "owners" => projection.at("owners").clone(),
        "implementation" => projection.at("implementation").clone(),
        "publishedAtMs" => published,
        "verified" => if pointer.is_defined("verified") { obj! {"atMs" => verified.at("atMs").clone(), "covered" => popcount(verified.at("owners").text()), "count" => verified.at("count").clone()} } else { Json::Null },
    }})
}

/// 💾️ Writes the remembered projection atomically; a failing disk only loses the shortcut.
fn remember(file: &Path, row: &Json) {
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    if let Some(parent) = file.parent() { let _ = std::fs::create_dir_all(parent); }
    if std::fs::write(&temporary, row.compact()).and_then(|()| std::fs::rename(&temporary, file)).is_err() { let _ = std::fs::remove_file(&temporary); }
}

/// 🕰️ Reads the generation fact of this checkout's graph partition.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let directory = machine_state::path(&ctx.root, [".cache", "b", "g", "m", "generations"], &env);
    let cache = machine_state::path(&ctx.root, [".cache", "f", "fleet-status-generation.json"], &env);
    read_facts_cached(&directory, Some(&cache))
}
