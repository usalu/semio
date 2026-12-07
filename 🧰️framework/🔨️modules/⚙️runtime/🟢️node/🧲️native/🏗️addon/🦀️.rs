//! 🧲 Read-only observation of the source-bound Node native addon.

use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::OnceLock;

#[cfg(test)]
fn schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("Node native protocol"))
}

fn append_segments(mut path: PathBuf, segments: &Value) -> Option<PathBuf> {
    #[cfg(windows)]
    if let Some(base) = path.to_str() {
        let bytes = base.as_bytes();
        if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            path.push(std::path::MAIN_SEPARATOR_STR);
        } else if !bytes.is_empty() && bytes.iter().all(|byte| matches!(byte, b'/' | b'\\')) {
            path = PathBuf::from(std::path::MAIN_SEPARATOR_STR);
        }
    }
    for segment in segments.as_array()? {
        path.push(segment.as_str()?);
    }
    Some(path)
}

#[path = "🔗️linker/🦀️.rs"]
mod linker;

fn cache_key(definitions: &Value, platform: &str, arch: &str, source: &[u8], linker: Option<&str>) -> Option<String> {
    let protocol = &definitions["Protocol"]["const"];
    let target = protocol["targets"].as_array()?.iter().find(|row| row["platform"] == platform && row["arch"] == arch)?;
    let linker = match linker {
        Some(wire) => linker::linker_json(definitions, platform, wire)?,
        None => "null".to_owned(),
    };
    let shape = format!("[{},{},{},{}]", protocol["version"], protocol["compiler"]["arguments"], target["linkArguments"], linker);
    let mut digest = semio_framework_hash::Sha256::new();
    digest.update(source);
    digest.update(&[0]);
    digest.update(shape.as_bytes());
    let hex = semio_framework_hash::hex_lower(&digest.finalize());
    Some(format!("{platform}-{arch}-{}", hex.get(..protocol["addon"]["digestCharacters"].as_u64()? as usize)?))
}

fn normalize_cache_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if result.file_name().is_some() => { result.pop(); }
            Component::ParentDir if result.has_root() => {}
            value => result.push(value.as_os_str()),
        }
    }
    result
}

/// 🧾 Observes the addon against the checkout protocol read during pin resolution.
pub fn observe_with_schema(root: &Path, platform: &str, arch: &str, home: &Path, observed_schema: &Value, environment: impl Fn(&str) -> Option<OsString>) -> Option<(u64, PathBuf, bool)> {
    let definitions = observed_schema.get("definitions")?;
    let protocol = &definitions["Protocol"]["const"];
    let addon = &protocol["addon"];
    let names = &addon["environment"];
    let observed_environment = |name: &str| {
        let value = environment(name)?;
        #[cfg(unix)]
        let value = OsString::from(value.to_string_lossy().as_ref());
        Some(value)
    };
    let env = |name: &Value| observed_environment(name.as_str()?).filter(|v| !v.is_empty());
    let file = if let Some(named) = env(&names["addon"]) {
        PathBuf::from(named)
    } else {
        let source = std::fs::read(root.join("🧰️framework/🔨️modules/⚙️runtime/🟢️node/🧲️native/🦀️.rs")).ok()?;
        let linker = observed_environment(names["linker"].as_str()?);
        let wire = match linker.as_ref() { Some(value) => Some(value.to_str()?), None => None };
        let key = cache_key(definitions, platform, arch, &source, wire)?;
        let base = if let Some(cache) = env(&names["cache"]) {
            PathBuf::from(cache)
        } else {
            let row = protocol["cacheRoots"].get(platform)?;
            let base = match env(&row["environment"]) {
                Some(base) => PathBuf::from(base),
                None => append_segments(home.to_owned(), &row["homeSegments"])?,
            };
            append_segments(base, &row["segments"])?
        };
        let file = append_segments(base, &addon["directory"])?.join(key).join(addon["file"].as_str()?);
        let file = normalize_cache_path(&file);
        if file.to_str()?.encode_utf16().count() > addon["maximumPathCharacters"].as_u64()? as usize { return None; }
        file
    };
    let exists = file.exists();
    Some((protocol["version"].as_u64()?, file, exists))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addon_cache_key_matches_cross_language_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/cache-key.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let wire = (!row["linker"].is_null()).then(|| row["linker"].to_string());
            let actual = cache_key(&schema()["definitions"], row["platform"].as_str().unwrap(), row["arch"].as_str().unwrap(),
                fixture["source"].as_str().unwrap().as_bytes(), wire.as_deref());
            assert_eq!(actual.as_deref(), row["key"].as_str());
        }
    }
}
