//! 🍎 Drops the variables the macOS xcrun shim injects next to the default SDK from the environment of a native Cargo launch, by the policy data the TypeScript unit cache reads for its keys.
//! @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🍎️sdk-environment/🧬️schema/🔣️.json

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🍎️sdk-environment/🔣️.json")).expect("sdk environment policy"));

fn words(array: &Value) -> impl Iterator<Item = &str> { array.as_array().into_iter().flatten().filter_map(Value::as_str) }

fn resolved(path: &Path) -> Option<PathBuf> { std::fs::canonicalize(path).ok() }

fn root_end(path: &str, root: &Value) -> Option<usize> {
    let prefix = root["prefix"].as_str()?;
    let rest = path.strip_prefix(prefix)?;
    let Some(suffix) = root["suffix"].as_str() else { return Some(prefix.len()) };
    let (slash, inside) = (rest.find('/')?, suffix.find('/')?);
    let start = slash.checked_sub(inside)?;
    rest[start..].starts_with(suffix).then_some(prefix.len() + start + suffix.len())
}

fn default_sdk(path: &str) -> bool {
    let sdk = POLICY["sdk"].as_str().unwrap_or_default();
    POLICY["roots"].as_array().into_iter().flatten().any(|root| words(&POLICY["platforms"]).any(|platform| {
        let tail = format!("{platform}{sdk}");
        let Some(head) = path.strip_suffix(tail.as_str()) else { return false };
        let prefix = root["prefix"].as_str().unwrap_or_default();
        match root["suffix"].as_str() {
            None => head == prefix,
            Some(suffix) => head.len() >= prefix.len() + suffix.len() && head.starts_with(prefix) && head.ends_with(suffix) && !head[prefix.len()..head.len() - suffix.len()].contains('/'),
        }
    }))
}

fn injected_search_path(value: &str, separator: &str) -> bool {
    let mut entries: Vec<&str> = value.split(separator).collect();
    if entries.last() == Some(&"") { entries.pop(); }
    !entries.is_empty() && entries.iter().all(|entry| POLICY["roots"].as_array().into_iter().flatten().any(|root| root_end(entry, root).is_some()))
}

/// 🧭 The versionless SDK directory xcrun picks by default, resolved to its real path: `DEVELOPER_DIR`, else the directory `xcode-select` links, else the first developer directory of the policy that has an SDK.
pub fn default_sdk_real_path(environment: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let developer = environment("DEVELOPER_DIR").filter(|value| !value.is_empty()).or_else(|| resolved(Path::new(POLICY["selectionLink"].as_str()?)).map(|path| path.to_string_lossy().into_owned()));
    let directories: Vec<String> = developer.into_iter().chain(words(&POLICY["developerDirectories"]).map(str::to_owned)).collect();
    directories.iter().flat_map(|directory| words(&POLICY["sdkDirectories"]).map(move |sdk| Path::new(directory).join(sdk))).find_map(|path| resolved(&path))
}

/// 🍎 The names of the variables of an environment that the xcrun shim injected: `SDKROOT` at the default SDK and the injected `CPATH`, `LIBRARY_PATH` and `MANPATH`; none on another platform, for a deliberate SDK or without an `SDKROOT`.
pub fn injected(environment: &dyn Fn(&str) -> Option<String>, platform: &str) -> Vec<String> {
    let sdk = environment("SDKROOT").unwrap_or_default();
    if platform != POLICY["platform"].as_str().unwrap_or_default() || sdk.is_empty() { return Vec::new(); }
    if !(default_sdk(&sdk) || resolved(Path::new(&sdk)).is_some_and(|real| Some(real) == default_sdk_real_path(environment))) { return Vec::new(); }
    let mut names = vec!["SDKROOT".to_owned()];
    for (name, exact) in POLICY["injected"].as_object().into_iter().flatten() {
        if environment(name).is_some_and(|value| Some(value.as_str()) == exact.as_str()) { names.push(name.clone()); }
    }
    for (name, separator) in POLICY["searchPaths"].as_object().into_iter().flatten() {
        if environment(name).is_some_and(|value| injected_search_path(&value, separator.as_str().unwrap_or(":"))) { names.push(name.clone()); }
    }
    names
}

/// 🍎 Removes the injected variables from the environment of this process, so every Cargo child of the launch keys like one started from a shell.
pub fn release() { for name in injected(&|name| std::env::var(name).ok(), if cfg!(target_os = "macos") { "darwin" } else { std::env::consts::OS }) { std::env::remove_var(name); } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fill(value: &Value, root: &Path) -> BTreeMap<String, String> {
        value.as_object().unwrap().iter().map(|(name, text)| (name.clone(), text.as_str().unwrap().replace("⟨root⟩", &root.to_string_lossy()))).collect()
    }

    #[test]
    fn the_typescript_vectors_hold() {
        let cases: Value = serde_json::from_str(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🍎️sdk-environment/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let root = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("sdk-environment-{}-{}", std::process::id(), row["name"].as_str().unwrap().len()));
            let _ = std::fs::remove_dir_all(&root);
            for directory in words(&row["layout"]["directories"]) { std::fs::create_dir_all(root.join(directory)).unwrap(); }
            for (link, target) in row["layout"]["links"].as_object().into_iter().flatten() {
                std::fs::create_dir_all(root.join(link).parent().unwrap()).unwrap();
                #[cfg(unix)]
                std::os::unix::fs::symlink(target.as_str().unwrap(), root.join(link)).unwrap();
            }
            if cfg!(not(unix)) && row.get("layout").is_some() { continue; }
            let environment = fill(&row["environment"], &root);
            let expected = fill(&row["expected"], &root);
            let removed = injected(&|name| environment.get(name).cloned(), row["platform"].as_str().unwrap());
            let kept: BTreeMap<String, String> = environment.into_iter().filter(|(name, _)| !removed.contains(name)).collect();
            assert_eq!(kept, expected, "{}", row["name"]);
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn a_shell_and_a_python_launch_normalize_alike_and_a_deliberate_sdk_stays() {
        let shell = |name: &str| (name == "PATH").then(|| "/usr/bin".to_owned());
        let python = |name: &str| match name { "PATH" => Some("/usr/bin".to_owned()), "SDKROOT" => Some("/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk".to_owned()), "CPATH" => Some("/usr/local/include".to_owned()), "LIBRARY_PATH" => Some("/usr/local/lib".to_owned()), _ => None };
        assert_eq!(injected(&shell, "darwin"), Vec::<String>::new());
        assert_eq!(injected(&python, "darwin"), vec!["SDKROOT", "CPATH", "LIBRARY_PATH"]);
        let versioned = |name: &str| (name == "SDKROOT").then(|| "/Library/Developer/CommandLineTools/SDKs/MacOSX15.2.sdk".to_owned());
        assert!(injected(&versioned, "darwin").is_empty());
    }
}
