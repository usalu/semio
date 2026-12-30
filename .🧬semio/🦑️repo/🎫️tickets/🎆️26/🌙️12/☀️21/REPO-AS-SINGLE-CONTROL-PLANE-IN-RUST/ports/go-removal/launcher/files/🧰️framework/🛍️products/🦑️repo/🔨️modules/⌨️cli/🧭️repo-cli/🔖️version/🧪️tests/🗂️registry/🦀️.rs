//! 🗂️ Distribution selection, launch environment, later contracts and release agreement of the runtime registry.
use super::*;

const LAUNCHER: &str = include_str!("../../../../../🚀️launcher/🧫️fixtures/🔣️.json");
const SCHEMA: &str = include_str!("../../../../../🚀️launcher/🗂️registry/🧬️schema/🔣️.json");
const RELEASE: &str = include_str!("../../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/🧬️schema/🔣️.json");

fn load(source: &str) -> Value { serde_json::from_str(source).unwrap() }

fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().filter(|key| !matches!(key.as_str(), "description" | "$comment")).collect();
            keys.sort_unstable();
            let rows: Vec<_> = keys.into_iter().map(|key| format!("{}:{}", Value::from(key.as_str()), canonical(&map[key]))).collect();
            format!("{{{}}}", rows.join(","))
        }
        Value::Array(rows) => format!("[{}]", rows.iter().map(canonical).collect::<Vec<_>>().join(",")),
        value => value.to_string(),
    }
}

#[test]
fn every_host_of_the_shared_selection_gets_exactly_its_pinned_archive() {
    let registry = load(registry::RAW);
    let runtime = &registry["runtimes"]["bun"];
    for row in load(LAUNCHER)["selection"].as_array().unwrap() {
        let libc = if row["musl"] == true { "musl" } else { "gnu" };
        let selected = distribution(runtime, row["platform"].as_str().unwrap(), row["arch"].as_str().unwrap(), libc);
        assert_eq!(selected.and_then(|found| found["archive"].as_str()), row["archive"].as_str(), "{row}");
    }
}

#[test]
fn the_pinned_runtime_starts_with_exactly_the_declared_launch_environment() {
    assert_eq!(load(registry::RAW)["runtimes"]["bun"]["launch"]["environment"], load(LAUNCHER)["cacheIsolation"]["launchEnvironment"]);
}

#[test]
fn the_registry_pins_exactly_the_distributions_of_the_bun_release_record() {
    let registry = load(registry::RAW);
    let runtime = &registry["runtimes"]["bun"];
    let release = &load(RELEASE)["definitions"]["Release"]["const"];
    assert_eq!(runtime["version"], release["version"]);
    assert_eq!(runtime["download"]["base"], release["release"]);
    let rows = release["distributions"].as_array().unwrap();
    assert_eq!(runtime["distributions"].as_array().unwrap().len(), rows.len());
    for row in rows {
        let libc = if row["musl"] == true { "musl" } else { "gnu" };
        let pinned = distribution(runtime, row["platform"].as_str().unwrap(), row["arch"].as_str().unwrap(), libc).unwrap();
        for field in ["archive", "bytes", "sha256"] { assert_eq!(pinned[field], row[field], "{field}: {row}"); }
    }
}

#[test]
fn a_later_contract_is_refused_with_the_reinstall_command_in_both_languages() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let folder = base.join(format!("contract-{}", std::process::id()));
    fs::create_dir_all(folder.join("🗂️registry")).unwrap();
    let path = folder.join("🗂️registry").join("🔣️.json");
    let mut later = load(registry::RAW);
    later["contract"] = 2.into();
    later["blockOfALaterContract"] = serde_json::json!({"restart": false});
    fs::write(&path, later.to_string()).unwrap();
    let refusal = registry::load(&path).err().unwrap();
    fs::remove_dir_all(&folder).unwrap();
    for text in ["declares contract 2", "deklariert Vertrag 2", "Rebuild and reinstall the launcher with: ",
        "Baue den Launcher neu und installiere ihn mit: ", "📥️install"] {
        assert!(refusal.contains(text), "{text}: {refusal}");
    }
}

#[test]
fn the_registry_schema_keeps_the_shape_the_contract_number_names() {
    let shape = &load(LAUNCHER)["registryShape"];
    assert_eq!(load(registry::RAW)["contract"], shape["contract"]);
    assert_eq!(semio_framework_hash::sha256_hex(canonical(&load(SCHEMA)).as_bytes()), shape["schemaDigest"].as_str().unwrap());
}

#[test]
fn a_cached_runtime_is_trusted_up_to_the_extraction_ceiling_and_only_with_its_own_receipt() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let folder = base.join(format!("ceiling-{}", std::process::id()));
    let tools = folder.join("tools");
    fs::create_dir_all(&tools).unwrap();
    let image = tools.join("runtime");
    fs::write(&image, b"binary").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&image, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let distribution = Value::Null;
    let locate = |ceiling, archive: &str| {
        fs::write(tools.join(".toolchain.json"), serde_json::json!({"archive": archive}).to_string()).unwrap();
        RuntimeStores { tools: tools.clone(), user: folder.join("user"), archive: "abc", executable: "runtime",
            distribution: &distribution, maximum_extracted_bytes: ceiling }.locate(false, None).unwrap()
    };
    let found = [locate(6, "abc"), locate(5, "abc"), locate(6, "0000")];
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(found, [Some(image), None, None]);
}
