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

/// 🪪️ The machine state of a service identity: the declared directory, `None` when none is declared or when it names the checkout's own `.cache`, so one state is never spelled two ways into two graph services.
#[allow(dead_code)]
pub fn identity(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let declared = declared(env)?;
    (physical(&declared) != physical(&root.join(".cache"))).then_some(declared)
}

/// 🧭️ The path with its longest existing prefix resolved physically, so a state directory that does not exist yet is compared the way one that does.
fn physical(path: &Path) -> PathBuf {
    let path = normalize(path);
    std::fs::canonicalize(&path).unwrap_or_else(|_| match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => physical(parent).join(name),
        _ => path.clone(),
    })
}

/// 🪪️ Whether `root` is exactly a root this process was started for (`shared.rootEnvironments`, or the snapshot its receipt lies beside, `shared.receipt`), by spelling or by its real place; `None` when the process names none. Only such a root shares the state of another tree, like `machineNamedRootV1`.
fn named_root(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let shared = &SCHEMA["definitions"]["Protocol"]["const"]["shared"];
    let receipt = shared["receipt"]["environment"].as_str().and_then(env);
    let beside = receipt.as_deref().and_then(|file| file.strip_suffix(shared["receipt"]["suffix"].as_str()?)).map(PathBuf::from);
    let named = shared["rootEnvironments"].as_array().expect("machine state root environments").iter();
    let named = named.filter_map(|name| name.as_str().and_then(env)).map(PathBuf::from).chain(beside).filter(|path| path.is_absolute()).collect::<Vec<_>>();
    (!named.is_empty()).then(|| named.iter().any(|path| normalize(path) == normalize(root) || physical(path) == physical(root)))
}

/// 🏛️ Roots a machine-wide store (the lease store) at the live root of a snapshot lane when one is declared, absolute and canonical, and `root` is exactly the root of that lane; every other folder keeps its own. A run on a snapshot that names no root is refused in English and German, like `requireNamedRootV1`.
pub fn shared_root(root: &Path, relative: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<PathBuf, String> {
    let shared = &SCHEMA["definitions"]["Protocol"]["const"]["shared"];
    let live = shared["liveRootEnvironment"].as_str().and_then(env).map(PathBuf::from).filter(|live| live.is_absolute() && normalize(live).as_os_str() == live.as_os_str());
    let inside = shared["prefixes"].as_array().expect("machine state shared prefixes").iter().any(|prefix| relative.starts_with(prefix.as_str().expect("machine state shared prefix")));
    let own = normalize(root);
    let Some(live) = live.filter(|live| inside && *live != own) else { return Ok(own) };
    match named_root(root, env) {
        Some(true) => Ok(live),
        Some(false) => Ok(own),
        None => Err(["en", "de"].map(|language| {
            let text = SCHEMA["definitions"]["Texts"]["const"][language]["unnamed"].as_str().expect("machine state text");
            text.replace("{live}", &live.to_string_lossy()).replace("{root}", &own.to_string_lossy())
        }).join(" / ")),
    }
}

/// 🧭️ Routes machine-owned cache and Nx paths without redirecting checkouts already inside the declared state, nor a root that is not exactly one this process names when it names one. Panics with the bilingual refusal of [`shared_root`] when a run on a snapshot names no root.
pub fn path<'a>(root: &Path, parts: impl IntoIterator<Item = &'a str>, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let protocol = &SCHEMA["definitions"]["Protocol"]["const"];
    let joined = parts.into_iter().collect::<PathBuf>();
    let relative = normalize(&joined);
    let named = named_root(root, env);
    let root = shared_root(root, &relative, env).unwrap_or_else(|refusal| panic!("{refusal}"));
    let state = declared(env).filter(|directory| named != Some(false) && !root.starts_with(directory));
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

/// 🧮️ The facts the choice of the state directory rests on; the strings are the vocabulary of `Protection.choices` in the schema.
#[cfg(test)]
pub struct Facts<'a> { pub declared: bool, pub protected: bool, pub provisioned: bool, pub marker: &'a str, pub probe: &'a str }

/// 🧮️ The outcome: where the state lives, whether the exec probe must still run, what happens to the marker, and whether to notify or fail.
#[derive(Debug, PartialEq, Eq)]
#[cfg(test)]
pub struct Choice { pub directory: &'static str, pub probe: bool, pub marker: &'static str, pub notice: bool, pub fail: bool }

/// 🧮️ The same pure decision as `machineStateChooseV1`: a declaration wins, an unprotected checkout stays, a protected one without provisioned state takes the default directory, a protected provisioned one takes it while a fresh marker says so, else it probes (`probe: true` until the result is given): `ok` stays and drops a stale marker, `hung` takes the default and writes the marker, `failed` stays and fails.
#[cfg(test)]
pub fn choose(facts: &Facts<'_>) -> Choice {
    let make = |directory, marker, probe, notice, fail| Choice { directory, probe, marker, notice, fail };
    if facts.declared { return make("declared", "none", false, false, false); }
    if !facts.protected { return make("checkout", "none", false, false, false); }
    if !facts.provisioned { return make("default", "none", false, false, false); }
    if facts.marker == "fresh" { return make("default", "keep", false, false, false); }
    match facts.probe {
        "unprobed" => make("checkout", "none", true, false, false),
        "hung" => make("default", "write", false, true, false),
        "failed" => make("checkout", "none", false, false, true),
        _ => make("checkout", if facts.marker == "stale" { "clear" } else { "none" }, false, false, false),
    }
}

/// 📌️ Classifies marker content (`None` when the file is absent) as `none`, `fresh` (the default choice, at most a day old, never from the future) or `stale`, like `machineStateMarkerClassifyV1`.
#[cfg(test)]
pub fn marker_state(text: Option<&str>, now: u64) -> &'static str {
    let Some(text) = text else { return "none" };
    let marker = &SCHEMA["definitions"]["Protection"]["const"]["marker"];
    let Ok(row) = serde_json::from_str::<Value>(text) else { return "stale" };
    let (Some(choice), Some(checked)) = (row["choice"].as_str(), row["checkedMilliseconds"].as_u64()) else { return "stale" };
    let maximum = marker["maximumAgeMilliseconds"].as_u64().expect("machine state marker age");
    if marker["choice"].as_str() == Some(choice) && now >= checked && now - checked <= maximum { "fresh" } else { "stale" }
}

/// 🎚️ Which placement is selected: the environment value when it is a listed value, else the policy value when it is, else the default; like `machineStatePlacementV1`.
#[cfg(test)]
pub fn placement(environment: Option<&str>, policy: Option<&str>) -> String {
    let place = &SCHEMA["definitions"]["Placement"]["const"];
    let values: Vec<&str> = place["values"].as_array().expect("placement values").iter().filter_map(Value::as_str).collect();
    [environment, policy].into_iter().flatten().find(|value| values.contains(value)).unwrap_or_else(|| place["default"].as_str().expect("placement default")).to_owned()
}

/// 📚️ The directory below which the `library` placement keeps one state directory per checkout (`<hash>` is appended by the TypeScript door, which owns the hash), like `machineStateLibraryDirectoryV1` without its last segment; `cache_home` is the value of the platform's cache environment variable.
#[cfg(test)]
pub fn library_base(platform: &str, home: &Path, cache_home: Option<&str>) -> PathBuf {
    let library = &SCHEMA["definitions"]["Placement"]["const"]["library"];
    let row = if library[platform].is_object() { &library[platform] } else { &library["linux"] };
    let segments = |key: &str| row[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    match cache_home.filter(|value| Path::new(value).is_absolute() && row["environment"].is_string()) {
        Some(named) => segments("environmentFolder").iter().fold(PathBuf::from(named), |path, part| path.join(part)),
        None => segments("folder").iter().fold(home.to_path_buf(), |path, part| path.join(part)),
    }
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
            let env = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| state.clone());
            assert_eq!(path(&root, segments, &env), normalize(&expected), "{row}");
        }
    }

    #[test]
    fn state_identity_vectors() {
        let fixture: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/identity.json")).unwrap();
        let spell = |text: &str| if cfg!(windows) && text.starts_with('/') { format!("C:{text}") } else { text.to_string() };
        for row in fixture {
            let state = row["state"].as_str().map(spell);
            let env = |name: &str| if name == "SEMIO_MACHINE_STATE_DIRECTORY" { state.clone() } else { None };
            let expected = row["expected"].as_str().map(|text| normalize(Path::new(&spell(text))));
            assert_eq!(identity(Path::new(&spell(row["root"].as_str().unwrap())), &env), expected, "{row}");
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
            let snapshot = row["snapshot"].as_str().map(spell);
            let env = |name: &str| match name { "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT" => live.clone(), "SEMIO_WORKSPACE_ROOT" => snapshot.clone(), _ => None };
            let found = shared_root(Path::new(&workspace), &normalize(&segments), &env);
            match row["root"].as_str() {
                Some(root) => assert_eq!(found, Ok(normalize(Path::new(&spell(root)))), "{row}"),
                None => assert!(found.is_err_and(|refusal| refusal.contains("nothing was opened") && refusal.contains("nichts wurde geöffnet")), "{row}"),
            }
        }
    }

    #[test]
    fn only_the_named_root_of_a_snapshot_shares_the_live_state() {
        let parent = std::env::temp_dir().join(format!("machine-state-incident-{}", std::process::id()));
        let (live, lane) = (parent.join("live"), parent.join("lane"));
        let own = lane.join(".cache/scratch/59439-process-lj0c6Y/fleet-storage-O62s9g");
        for folder in [&live, &own] { std::fs::create_dir_all(folder).unwrap(); }
        let text = |path: &Path| Some(path.to_string_lossy().into_owned());
        for by_receipt in [false, true] {
            let env = |name: &str| match name {
                "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT" => text(&live),
                "SEMIO_MACHINE_STATE_DIRECTORY" => text(&live.join(".cache")),
                "SEMIO_WORKSPACE_ROOT" if !by_receipt => text(&lane),
                "SEMIO_SOURCE_SNAPSHOT_RECEIPT" if by_receipt => Some(format!("{}.receipt.json", lane.to_string_lossy())),
                _ => None,
            };
            for relative in [".cache/b/p", ".cache/f/x"] {
                assert_eq!(path(&own, relative.split('/'), &env), normalize(&own.join(relative)));
                assert_eq!(path(&lane, relative.split('/'), &env), normalize(&live.join(relative)));
                assert_eq!(path(&live, relative.split('/'), &env), normalize(&live.join(relative)));
            }
        }
        std::fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn state_choice_decision_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/decision.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let facts = &row["facts"];
            let given = Facts { declared: facts["declared"].as_bool().unwrap(), protected: facts["protected"].as_bool().unwrap(), provisioned: facts["provisioned"].as_bool().unwrap(), marker: facts["marker"].as_str().unwrap(), probe: facts["probe"].as_str().unwrap() };
            let expected = &row["expected"];
            let wanted = (expected["directory"].as_str().unwrap(), expected["probe"].as_bool().unwrap(), expected["marker"].as_str().unwrap(), expected["notice"].as_bool().unwrap(), expected["fail"].as_bool().unwrap());
            let chosen = choose(&given);
            assert_eq!((chosen.directory, chosen.probe, chosen.marker, chosen.notice, chosen.fail), wanted, "{row}");
        }
    }

    #[test]
    fn state_choice_marker_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/decision.json")).unwrap();
        for row in fixture["markers"].as_array().unwrap() {
            assert_eq!(marker_state(row["text"].as_str(), row["now"].as_u64().unwrap()), row["expected"].as_str().unwrap(), "{row}");
        }
    }
    #[test]
    fn placement_vectors_are_shared_with_the_typescript_door() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/placement.json")).unwrap();
        for row in fixture["selection"].as_array().unwrap() {
            assert_eq!(placement(row["environment"].as_str(), row["policy"].as_str()), row["expected"].as_str().unwrap(), "{row}");
        }
        for row in fixture["library"].as_array().unwrap() {
            let cache_home = row["environment"].as_object().and_then(|map| map.values().next()).and_then(Value::as_str);
            let expected = Path::new(row["expected"].as_str().unwrap()).parent().unwrap().to_path_buf();
            assert_eq!(library_base(row["platform"].as_str().unwrap(), Path::new(row["home"].as_str().unwrap()), cache_home), expected, "{row}");
        }
    }
}
