use super::{native_probe::{decode_pin, select_ids, Installation, RuntimeLocations}, Observation, VersionProbe, TABLE};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}};

#[test]
fn native_version_probes_follow_the_shared_contract_vectors() {
    let contract: Value = serde_json::from_str(include_str!("native-version.json")).unwrap();
    let selected = TABLE["tools"].as_array().unwrap().iter().filter_map(|row| {
        let id = row["id"].as_str().unwrap();
        VersionProbe::select(&TABLE, id).map(|_| id)
    }).collect::<Vec<_>>();
    assert_eq!(serde_json::json!(selected), contract["selected"]);
    for row in contract["requests"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        assert_eq!(serde_json::json!(select_ids(&args, "--language")), row["ids"], "{row}");
    }
    for row in contract["probes"].as_array().unwrap() {
        let probe = VersionProbe::select(&TABLE, row["id"].as_str().unwrap()).unwrap();
        let found = probe.pattern.unwrap().find(row["output"].as_str().unwrap());
        assert_eq!(serde_json::json!(found), row["found"], "{row}");
    }
    for row in contract["runtimePins"].as_array().unwrap() {
        let probe = VersionProbe::select(&TABLE, row["id"].as_str().unwrap()).unwrap();
        let pin = decode_pin(&probe, row["source"].as_str().unwrap().as_bytes()).map(|pin| pin.version);
        assert_eq!(serde_json::json!(pin), row["pin"], "{row}");
    }
    let releases: [(&str, &[u8], &str); 2] = [
        ("bazel", include_bytes!("../../../../⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/🧬️schema/🔣️.json"), "bazelDistributions"),
        ("wasm-opt", include_bytes!("../../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🧬️schema/🔣️.json"), "binaryenDistributions"),
    ];
    for (id, source, vectors) in releases {
        let probe = VersionProbe::select(&TABLE, id).unwrap();
        let release = decode_pin(&probe, source).unwrap();
        for row in contract[vectors].as_array().unwrap() {
            let distribution = super::native_probe::packaged_distribution(id, &release.document, row["host"].as_str().unwrap());
            assert_eq!(distribution.map_or(&Value::Null, |row| &row["sha256"]), &row["sha256"]);
        }
    }
    let listed = VersionProbe::select(&TABLE, "dotnet").unwrap();
    for row in contract["listed"].as_array().unwrap() {
        let report = listed.observe(Observation::Captured {
            pin: row["pin"].as_str().unwrap(), path: "/fixture/dotnet",
            output: row["output"].as_str().unwrap(),
        }).0;
        assert_eq!(report["found"], row["found"], "{row}");
        assert_eq!(report["status"], if row["found"].is_null() { "differs" } else { "ok" });
    }
    let mut altered = TABLE.clone();
    let uv = altered["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "uv").unwrap();
    uv["locate"][0]["tool"] = Value::String("go".into());
    assert!(VersionProbe::select(&altered, "uv").is_none());
}

struct TestRoot(PathBuf);

impl Drop for TestRoot {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn sdk_file(directory: &Path) -> PathBuf {
    fs::create_dir_all(directory).unwrap();
    let path = directory.join(format!("dotnet{}", std::env::consts::EXE_SUFFIX));
    fs::write(&path, b"sdk").unwrap();
    path
}

#[test]
fn dotnet_locator_orders_managed_root_home_and_path() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let root = TestRoot(base.join(format!("repo-dotnet-locator-{}", std::process::id())));
    let tool = VersionProbe::select(&TABLE, "dotnet").unwrap();
    let pin = decode_pin(&tool, br#"{"dotnet":{"sdk":"8.0.421"}}"#).unwrap();
    let platform = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let architecture = if std::env::consts::ARCH == "aarch64" { "arm64" } else { "x64" };
    let host = format!("{platform}-{architecture}");
    let tools = root.0.join("tools");
    let digest = "f".repeat(64);
    let assets = serde_json::json!({"definitions":{"Pins":{"const":{"assets":[
        {"tool":"dotnet-install","sha256":digest},
        {"tool":"dotnet-install-powershell","arch":architecture,"sha256":digest}
    ]}}}});
    let home = root.0.join("home");
    let explicit = root.0.join("sdk");
    let ambient = root.0.join("path");
    let mut locations = RuntimeLocations::default();
    locations.establish_dotnet(&assets, Some(&explicit)).unwrap();
    locations.establish_search(home.clone(), &root.0.join("launcher"), None, ambient.as_os_str()).unwrap();
    let find = || Installation::locate(&tool, &pin, &tools, &host, &locations, &|| false);
    assert!(find().is_none());
    let path = sdk_file(&ambient);
    assert_eq!(find().unwrap().program(), path);
    let user = sdk_file(&home.join(".dotnet"));
    assert_eq!(find().unwrap().program(), user);
    let preferred = sdk_file(&explicit);
    assert_eq!(find().unwrap().program(), preferred);
    let managed = sdk_file(&tools.join("native/dotnet/8.0.421").join(format!("{host}-{}", &digest[..16])));
    let selected = find().unwrap();
    assert_eq!(selected.program(), managed);
    assert!(!selected.installed(&tools, |_| None, &|| false));
    let basename = managed.file_name().unwrap().to_str().unwrap();
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"sdk");
    let receipt = serde_json::json!({"owner":"workspace:native-tools","identity":format!("dotnet:8.0.421:{host}:{digest}"),
        "files":{(basename):semio_framework_hash::hex_lower(&hash.finalize())}});
    assert!(selected.installed(&tools, |_| Some(receipt.clone()), &|| false));
    fs::write(managed, b"tampered").unwrap();
    assert!(!selected.installed(&tools, |_| Some(receipt), &|| false));
}

#[test]
fn managed_content_matches_independent_sha256_vectors() {
    let contract: Value = serde_json::from_str(include_str!("native-version.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let root = TestRoot(base.join(format!("repo-micromamba-content-{}", std::process::id())));
    fs::create_dir_all(&root.0).unwrap();
    let file = root.0.join("micromamba");
    for row in contract["micromambaDigest"].as_array().unwrap() {
        let _ = fs::remove_file(&file);
        if let Some(payload) = row["payload"].as_str() { fs::write(&file, payload).unwrap(); }
        let bytes = row["bytes"].as_u64().unwrap();
        let digest = row["sha256"].as_str().unwrap();
        assert_eq!(super::native_probe::content_matches(&file, bytes, digest, &|| false), row["valid"].as_bool().unwrap());
        assert!(!super::native_probe::content_matches(&file, bytes, digest, &|| true));
    }
}

#[test]
fn default_selection_preserves_catalogue_order_and_host_eligibility() {
    let cases: Value = serde_json::from_str(include_str!("default-selection.json")).unwrap();
    for (platform, omitted) in cases["omitted"].as_object().unwrap() {
        let expected = cases["order"].as_array().unwrap().iter()
            .filter(|id| !omitted.as_array().unwrap().contains(id))
            .collect::<Vec<_>>();
        let selected = super::native_probe::select_probes(&TABLE, Vec::new(), platform).unwrap();
        let ids: Vec<_> = selected.iter().map(|(id, _)| id).collect();
        assert_eq!(serde_json::json!(ids), serde_json::json!(expected));
        let named = vec!["micromamba", "node", "micromamba"];
        let explicit = super::native_probe::select_probes(&TABLE, named.clone(), platform).unwrap();
        assert_eq!(explicit.into_iter().map(|(id, _)| id).collect::<Vec<_>>(), named);
    }
}

#[test]
fn windows_node_locations_follow_the_bootstrap_and_program_order() {
    let fixtures: Value = serde_json::from_str(include_str!("windows-node-locations.json")).unwrap();
    for row in fixtures.as_array().unwrap() {
        let paths = super::native_probe::WindowsNodeLocations::read(
            |name| row["environment"][name].as_str().map(PathBuf::from)
        );
        let text = |p: PathBuf| p.to_string_lossy().replace('\\', "/");
        assert_eq!(serde_json::json!(paths.bootstrap(row["pin"].as_str().unwrap()).map(text)), row["bootstrap"]);
        assert_eq!(serde_json::json!(paths.program_directories(&serde_json::json!(["nodejs"])).map(text).collect::<Vec<_>>()), row["programs"]);
    }
}

#[test]
fn workspace_namespace_matches_the_shared_verification_vectors() {
    use super::native_probe::{requires_workspace_namespace, select_probes};
    let cases: Vec<Value> = serde_json::from_str(include_str!("namespace-selection.json")).unwrap();
    for row in cases {
        let arguments: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
        let selection = select_ids(&arguments, "--language").and_then(|ids| select_probes(&TABLE, ids, "macos"));
        let required = selection.as_ref().map(|probes| requires_workspace_namespace(probes.iter().map(|(_, probe)| probe)));
        assert_eq!(serde_json::json!(required), row["requiresWorkspaceNamespace"], "{row}");
    }
}
