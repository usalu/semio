//! 🧪️ Reads the same process, admission and namespace fixtures as the launcher oracles.
use super::*;
use serde_json::json;

const CASES: &str = include_str!("🔣️.json");
const LAUNCH: &str = include_str!("../../../../🚀️launcher/🧫️fixtures/🔣️.json");

#[test]
fn only_nonpromoting_builds_can_use_pre_runtime_native_routes() {
    let rows: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚪️entrypoint/seal-promotion.json")).unwrap();
    let policy: Value = serde_json::from_str(include_str!("../../../../📚️library/🏗️build/🏛️sealed/🔣️.json")).unwrap();
    let variable = policy["modeVariable"].as_str().unwrap();
    for row in rows.as_array().unwrap() {
        let env = |name: &str| (name == variable).then(|| row["value"].as_str().map(str::to_owned)).flatten();
        assert_eq!(allows_native_build("build", &env), row["promotion"] != true, "{}", row["value"]);
    }
    for kind in ["workspace", "script"] {
        assert!(!allows_native_build(kind, &|_| panic!("non-build route observed promotion")));
    }
}

#[test]
fn registry_bound_test_file_handoff_preserves_only_its_frontend() {
    let cwd=std::env::current_dir().unwrap();
    let root=version::required_root(&cwd).unwrap();
    let executable=native_frontend_executable().unwrap();
    let path=root.join(version::REGISTRY_PATH);
    let cases:Value=serde_json::from_str::<Value>(CASES).unwrap()["registryHandoff"].take();
    for row in cases.as_array().unwrap(){
        let mut registry=registry::load(&path).unwrap();
        registry.supported=row["supported"]==true;
        let argv=text_list(&row["args"]).unwrap();
        let authority=RegistryHandoff::prepare(&registry,root,row["kind"].as_str(),&argv).unwrap();
        let mut command=Command::new("unused");
        for key in ["SEMIO_TEST_FILE_CARGO_EXECUTOR","SEMIO_TEST_FILE_CARGO_VERDICT_EXECUTOR"]{command.env(key,"inherited");}
        authority.apply(&mut command);
        assert_eq!(command.get_args().collect::<Vec<_>>(),[registry.handoff(root).unwrap().as_os_str()]);
        for variable in ["SEMIO_TOOL_REPO","SEMIO_FLEET_NATIVE_READER","SEMIO_TEST_FILE_CARGO_EXECUTOR","SEMIO_TEST_FILE_CARGO_VERDICT_EXECUTOR"]{
            let selected=row["provider"]==true && variable!="SEMIO_FLEET_NATIVE_READER" || row["fleetReader"]==true && matches!(variable,"SEMIO_TOOL_REPO"|"SEMIO_FLEET_NATIVE_READER");
            let expected=if selected{Some(Some(executable.as_os_str()))}else{(variable!="SEMIO_TOOL_REPO"&&variable!="SEMIO_FLEET_NATIVE_READER").then_some(None)};
            let actual=command.get_envs().find(|(key,_)|*key==variable).map(|(_,value)|value);
            assert_eq!(actual,expected,"{}: {variable}",row["name"]);
        }
    }
}

#[test]
fn build_workers_use_the_selected_repository_executable() {
    let rows: Value = serde_json::from_str::<Value>(CASES).unwrap()["repositoryExecutable"].take();
    for row in rows.as_array().unwrap() {
        let mut command = Command::new("unused");
        if let Some(inherited) = row["inherited"].as_str() { command.env("SEMIO_TOOL_REPO", inherited); }
        let selected = Path::new(row["selected"].as_str().unwrap());
        configure_build_executable(&mut command, selected);
        assert!(command.get_envs().any(|(key, value)| key == "SEMIO_TOOL_REPO" && value == Some(selected.as_os_str())));
    }
}

#[test]
fn workspace_failure_retains_both_diagnostics() {
    let error = std::io::Error::other("workspace capture failed");
    assert_eq!(workspace_failure_fallback(&error, "language protocol unavailable"), "workspace capture failed\nlanguage protocol unavailable");
}

#[test]
fn plans_match_launcher_vectors() {
    let contract: Value = serde_json::from_str(registry::RAW).unwrap();
    let runtime = &contract["runtimes"]["bun"];
    let corpus: Value = serde_json::from_str(LAUNCH).unwrap();
    for row in corpus["scriptArguments"].as_array().unwrap() {
        let args = text_list(&row["args"]).unwrap();
        let parsed = script_arguments(runtime, &args);
        let normalized = parsed.map_or(json!([null, null, null]), |(flags, script, rest)| json!([flags, script, rest]));
        assert_eq!(normalized, json!([row["flags"], row["script"], row["rest"]]), "{}", row["name"]);
    }
    for row in corpus["launch"].as_array().unwrap() {
        let argv = launch_arguments(&text_list(&row["before"]).unwrap(),
            &text_list(&row["flags"]).unwrap(), OsStr::new(row["script"].as_str().unwrap()),
            &text_list(&row["prefix"]).unwrap(), &text_list(&row["args"]).unwrap());
        let argv: Vec<_> = [row["executable"].as_str().unwrap()].into_iter().chain(argv.iter().map(|value| value.to_str().unwrap())).collect();
        assert_eq!(json!(argv), row["argv"], "{}", row["name"]);
    }
}

#[test]
fn opaque_tail_matches_process_vector() {
    let contract: Value = serde_json::from_str(registry::RAW).unwrap();
    let runtime = &contract["runtimes"]["bun"];
    let vector: Value = serde_json::from_str::<Value>(CASES).unwrap()["argv"].take();
    let tail = text_list(&vector["tail"]).unwrap();
    let args: Vec<_> = ["--cwd=dir with space".to_string(), "./probe.ts".to_string()]
        .into_iter().chain(tail.iter().cloned()).collect();
    let (flags, script, rest) = script_arguments(runtime, &args).unwrap();
    assert_eq!(flags, ["--cwd", "dir with space"]);
    assert_eq!(script, "./probe.ts");
    assert_eq!(rest, tail);
}

#[test]
fn warm_admission_matches_platform_vectors() {
    let corpus: Value = serde_json::from_str(CASES).unwrap();
    for row in corpus["warmAdmission"].as_array().unwrap() {
        let namespace = match row["namespace"].as_str().unwrap() {
            "managed" => Some(Namespace::Managed),
            "detached" => Some(Namespace::Detached),
            "drifted" => Some(Namespace::Drifted),
            "unmanaged" => Some(Namespace::Unmanaged),
            "cold" => Some(Namespace::Cold),
            "invalid" => None,
            value => panic!("unknown namespace {value}"),
        };
        assert_eq!(accepts_route(row["kind"].as_str().unwrap(), namespace, row["runtime"].as_bool().unwrap()),
            row["admitted"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[cfg(unix)]
mod filesystem {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    const MANAGED: &str = include_str!("../../../../🚀️launcher/📦️workspaces/🧫️fixtures/🏷️managed.json");
    const DETACHED: &str = include_str!("../../../../🚀️launcher/📦️workspaces/🧫️fixtures/🔌️detached.json");

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new() -> Self {
            let path = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
                .join(format!("ns-{}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
    }

    #[test]
    fn managed_and_detached_links_match_launcher_vectors() {
        let sandbox = Sandbox::new();
        let declarations = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
            .find(|path| path.join(version::REGISTRY_PATH).is_file()).unwrap();
        let classification = |root: &Path| namespace::observe(root, declarations, |relative| machine_state::path(root, [relative], &|_| None), &|| false).unwrap();
        let contents = fs::symlink_metadata(&sandbox.0).unwrap().modified().unwrap();
        assert_eq!(classification(&sandbox.0), Some(Namespace::Cold));
        assert_eq!(fs::symlink_metadata(&sandbox.0).unwrap().modified().unwrap(), contents);
        let unmanaged = sandbox.0.join("node_modules");
        fs::create_dir(&unmanaged).unwrap();
        assert_eq!(classification(&sandbox.0), Some(Namespace::Unmanaged));
        fs::remove_dir(unmanaged).unwrap();

        let generation = "a".repeat(64);
        for (index, corpus) in [MANAGED, DETACHED].into_iter().enumerate() {
            let rows: Vec<Value> = serde_json::from_str(corpus).unwrap();
            for (position, row) in rows.iter().enumerate() {
                let mutation = row["mutation"].as_str().unwrap();
                let root = sandbox.0.join(format!("{index}{position:02}"));
                fs::create_dir(&root).unwrap();
                let mut store = root.join(".cache/b/d/m/j");
                let endpoint = root.join("node_modules");
                let mut endpoint_name = "node_modules";
                let mut generation_name = &generation[..20];
                let invalid_generation_name = "z".repeat(20);
                match mutation {
                    "path" | "foreign-store" | "foreign-attached" => store = root.join("foreign"),
                    "other-store-depth" => store.push("deeper"),
                    "wrong-name" => endpoint_name = "elsewhere",
                    "wrong-generation" => generation_name = &invalid_generation_name,
                    _ => {}
                }
                let image = store.join(generation_name);
                let target = image.join(endpoint_name);
                let neutral = mutation.starts_with("neutral");
                let linked = mutation.starts_with("neutral-linked");
                let consumer_store = store.parent().unwrap().to_path_buf();
                let physical = root.join("physical");
                let mut neutral_source = consumer_store.join("consumer/neutral/node_modules");
                if linked {
                    fs::create_dir_all(physical.join("consumer/neutral")).unwrap();
                    fs::create_dir_all(consumer_store.parent().unwrap()).unwrap();
                    symlink(&physical, &consumer_store).unwrap();
                    neutral_source = if mutation == "neutral-linked-wrong" { root.join("foreign-store/consumer/neutral/node_modules") } else { physical.canonicalize().unwrap().join("consumer/neutral/node_modules") };
                } else if mutation == "neutral-wrong" {
                    neutral_source = root.join("foreign/neutral/node_modules");
                }
                if index == 0 || matches!(mutation, "unready-image" | "foreign-attached") {
                    fs::create_dir_all(&target).unwrap();
                    let receipt = image.join("bindings.json");
                    if index == 0 {
                        let mut claim = json!({
                            "version": 1, "purpose": "source-owner-ready", "scope": ".", "generation": generation,
                            "ownerRelationSha256": "b".repeat(64), "groupSha256": "c".repeat(64), "recipeSha256": "d".repeat(64),
                            "members": [], "ownerReferences": [], "singletons": [],
                            "bindings": [{"sourceDirectory": endpoint, "targetDirectory": target}],
                        });
                        let live = fs::read_to_string(declarations.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json")).unwrap();
                        let workspace: Value = serde_json::from_str(&live).unwrap();
                        let source = workspace["$defs"]["Protocol"]["const"]["managed"]["sourceSchema"].as_str().unwrap();
                        let source: Value = serde_json::from_slice(&fs::read(declarations.join(source)).unwrap()).unwrap();
                        let properties = &source["$defs"]["SourceOwnerReady"]["properties"];
                        claim["purpose"] = properties["purpose"]["const"].clone();
                        claim["version"] = properties["version"]["const"].clone();
                        if neutral {
                            claim["bindings"][0]["sourceDirectory"] = json!(neutral_source);
                            match mutation {
                                "neutral-target" => {
                                    let provider = image.join("provider");
                                    fs::create_dir(&provider).unwrap();
                                    claim["bindings"][0]["targetDirectory"] = json!(provider);
                                }
                                "neutral-duplicate" => claim["bindings"] = json!([claim["bindings"][0].clone(), claim["bindings"][0].clone()]),
                                _ => {}
                            }
                            let consumers: Value = serde_json::from_slice(&fs::read(declarations.join(workspace["$defs"]["Protocol"]["const"]["managed"]["consumerSchema"].as_str().unwrap())).unwrap()).unwrap();
                            let protocol = &consumers["$defs"]["Protocol"]["const"];
                            let identity = &semio_framework_hash::sha256_hex(root.to_str().unwrap().as_bytes())[..protocol["idUnits"].as_u64().unwrap() as usize];
                            let directory = consumer_store.join(protocol["directory"].as_str().unwrap());
                            fs::create_dir_all(&directory).unwrap();
                            let record = json!({"version": 1, "purpose": "dependency-consumer", "root": &root, "atMs": 0,
                                "rows": [{"scope": ".", "generation": generation, "links": ["node_modules"]}]});
                            fs::write(directory.join(format!("{identity}{}", protocol["suffix"].as_str().unwrap())), record.to_string()).unwrap();
                        }
                        match mutation {
                            "generation" => claim["generation"] = json!("e".repeat(64)),
                            "binding-source" => claim["bindings"][0]["sourceDirectory"] = json!(root.join("wrong")),
                            "binding-target" => claim["bindings"][0]["targetDirectory"] = json!(&image),
                            "purpose" => claim["purpose"] = json!("forged"),
                            "version" => claim["version"] = json!(0),
                            "unknown-field" => claim["authority"] = json!(true),
                            "missing-members" => { claim.as_object_mut().unwrap().remove("members"); }
                            _ => {}
                        }
                        fs::write(receipt, serde_json::to_vec(&claim).unwrap()).unwrap();
                    }
                }
                let link = if mutation == "relative" { target.strip_prefix(&root).unwrap() } else { &target };
                symlink(link, &endpoint).unwrap();
                let expectation = if index == 0 { Namespace::Managed } else { Namespace::Detached };
                assert_eq!(classification(&root), (row["accepted"] == true).then_some(expectation), "{}", row["id"]);
                assert_eq!(fs::read_link(&endpoint).unwrap(), link, "{}", row["id"]);
            }
        }
    }
}

#[test]
fn selected_runtime_failure_stays_with_its_owner() {
    let case: Value = serde_json::from_str::<Value>(CASES).unwrap()["launchError"].take();
    let missing = std::env::current_exe().unwrap().join(case["program"].as_str().unwrap());
    assert_eq!(super::run(Command::new(missing), None), case["exitCode"].as_i64().unwrap() as i32);
}

#[test]
fn native_script_preserves_os_tail_only_after_the_script_path() {
    let vector: Value = serde_json::from_str::<Value>(CASES).unwrap()["opaqueTail"].take();
    #[cfg(unix)]
    let opaque = {
        use std::os::unix::ffi::OsStringExt;
        let bytes = vector["unixBytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
        OsString::from_vec(bytes)
    };
    #[cfg(windows)]
    let opaque = {
        use std::os::windows::ffi::OsStringExt;
        let words: Vec<_> = vector["windowsWords"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u16).collect();
        OsString::from_wide(&words)
    };
    let following = text_list(&vector["following"]).unwrap();
    for (before, accepted) in [(vec!["run.ts"], true), (vec!["--cwd", "work", "run.ts"], true), (vec!["--cwd"], false), (vec!["run"], false)] {
        let prefix: Vec<_> = before.iter().map(OsString::from).collect();
        let raw: Vec<_> = prefix.iter().cloned().chain([opaque.clone()]).chain(following.iter().map(OsString::from)).collect();
        let text: Vec<_> = raw.iter().map(|value| value.to_string_lossy().into_owned()).collect();
        let plan = super::super::entrypoint::plan_native_entrypoint(&text);
        let selection = plan.runtime_arguments(&raw, prefix.len());
        assert_eq!(selection.is_some(), accepted);
        if let Some(input) = selection {
            assert_eq!(input.options, &text[..prefix.len()]);
            assert_eq!(input.script_path, prefix.last().map(OsString::as_os_str));
            assert_eq!(input.tail, &raw[prefix.len()..]);
        }
    }
}
