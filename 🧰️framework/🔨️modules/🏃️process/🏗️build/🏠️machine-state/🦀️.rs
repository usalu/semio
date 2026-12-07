//! 🏠️ Resolves the machine-owned state namespace using the shared routing protocol.

use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("machine-state protocol"));

pub fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if matches!(result.components().next_back(), Some(Component::Normal(_))) => { result.pop(); }
            Component::ParentDir if result.has_root() => {}
            part => result.push(part),
        }
    }
    result
}

/// 🗂️ Resolves the declared absolute machine root in its normalized wire spelling.
pub fn declared(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let protocol = &SCHEMA["definitions"]["Protocol"]["const"];
    let named = env(protocol["environment"].as_str()?)?;
    let path = Path::new(&named);
    if !path.is_absolute() || named.contains('\0') || named.encode_utf16().count() as u64 > protocol["maximumDirectoryCharacters"].as_u64()? { return None; }
    let mut directory = normalize(path);
    if named.ends_with(std::path::is_separator) && directory.file_name().is_some() { directory.push(""); }
    Some(directory)
}

/// 🏛️ Roots a machine-wide store (the lease store) at the live root of a snapshot lane when one is declared, absolute and canonical; else at `root` itself.
pub fn shared_root(root: &Path, relative: &Path, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let shared = &SCHEMA["definitions"]["Protocol"]["const"]["shared"];
    let live = shared["liveRootEnvironment"].as_str().and_then(env).map(PathBuf::from).filter(|live| live.is_absolute() && normalize(live).as_os_str() == live.as_os_str());
    let inside = shared["prefixes"].as_array().expect("machine state shared prefixes").iter().any(|prefix| relative.starts_with(prefix.as_str().expect("machine state shared prefix")));
    match live { Some(live) if inside => live, _ => normalize(root) }
}

/// 🧭️ Routes machine-owned cache and Nx paths without redirecting checkouts already inside the declared state.
pub fn path<'a>(root: &Path, parts: impl IntoIterator<Item = &'a str>, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let protocol = &SCHEMA["definitions"]["Protocol"]["const"];
    let joined = parts.into_iter().collect::<PathBuf>();
    let relative = normalize(&joined);
    let root = shared_root(root, &relative, env);
    let state = declared(env).filter(|directory| !root.starts_with(directory));
    if let Some(state) = state {
        let rules = protocol["moved"].as_array().expect("machine state routes");
        for rule in rules {
            let prefix = rule["prefix"].as_str().expect("machine state route prefix");
            if let Ok(tail) = relative.strip_prefix(prefix) {
                let route = rule["to"].as_array().expect("machine state destination");
                let mut path = state;
                path.extend(route.iter().map(|value| value.as_str().expect("machine state destination segment")));
                return normalize(&path.join(tail));
            }
        }
    }
    normalize(&root.join(relative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_machine_state_routing_vectors() {
        let fixture: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/routing.json")).unwrap();
        let base = if cfg!(windows) { "C:\\" } else { "/" };
        for row in fixture {
            let root = Path::new(base).join(row["root"].as_str().unwrap());
            let state = if let Some(length) = row["stateLength"].as_u64() {
                format!("{base}{}", "é".repeat(length as usize - base.len()))
            } else {
                let state = row["state"].as_str().unwrap();
                if row["relative"] == true { state.into() } else { Path::new(base).join(state).to_str().unwrap().into() }
            };
            let expected = row["expected"].as_str().unwrap();
            let (authority, tail) = expected.split_once('/').unwrap();
            let expected = if authority == "$state" { Path::new(&state).join(tail) } else { root.join(tail) };
            let segments = row["segments"].as_array().unwrap().iter().map(|part| part.as_str().unwrap());
            assert_eq!(path(&root, segments, &|_| Some(state.clone())), normalize(&expected), "{row}");
        }
    }

    #[test]
    fn shared_store_root_vectors() {
        let fixture: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/shared.json")).unwrap();
        let spell = |text: &str| if cfg!(windows) && text.starts_with('/') { format!("C:{text}") } else { text.to_string() };
        for row in fixture {
            let workspace = spell(row["workspace"].as_str().unwrap());
            let live = row["live"].as_str().map(spell);
            let segments = row["segments"].as_array().unwrap().iter().map(|part| part.as_str().unwrap()).collect::<PathBuf>();
            let env = |name: &str| if name == "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT" { live.clone() } else { None };
            assert_eq!(shared_root(Path::new(&workspace), &normalize(&segments), &env), normalize(Path::new(&spell(row["root"].as_str().unwrap()))), "{row}");
        }
    }
}
