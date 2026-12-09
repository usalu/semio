//! 🧪 Proves the test policy against the vectors of the TypeScript runners (`cargo-test-policy-oracle.ts` of the ticket), the independent Python recomputation, `regex` and `sha2`, and the language-agnostic request grammar.

use super::*;
use serde_json::Value;

fn disk(path: &str) -> String { std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap_or_else(|error| panic!("{path}: {error}")) }
fn vectors() -> Value { serde_json::from_str(&disk("../../🧪️tests/🧫️fixtures/🔣️.json")).expect("vectors") }
fn text_map(value: &Value) -> Environment { value.as_object().map(|map| map.iter().filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_owned()))).collect()).unwrap_or_default() }
fn strings(value: &Value) -> Vec<String> { value.as_array().map(|list| list.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default() }
fn outcome<T>(result: Result<T, Refusal>, convert: impl Fn(T) -> Value) -> Value { result.map_or_else(|_| json!({"refused": true}), |value| json!({"ok": convert(value)})) }

#[test]
fn the_schema_constants_equal_the_typescript_constants() {
    let vectors = vectors();
    let constants = &vectors["constants"];
    assert_eq!(json!(levels()), constants["levels"]);
    assert_eq!(constant("Levels")["budgetsMs"], constants["budgetsMs"]);
    assert_eq!(*constant("PackageFloors"), constants["packageFloors"]);
    assert_eq!(constant("Workers")["hostShareBasisPoints"], constants["workers"]["hostShareBasisPoints"]);
    assert_eq!(constant("Workers")["runner"], constants["workers"]["runner"]);
}

#[test]
fn the_policy_definition_equals_the_typescript_policy_schema() {
    let mut full: Value = serde_json::from_str(&disk("../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🦀️cargo/🔣️policy/🧬️schema/🔣️.json")).expect("TypeScript policy schema");
    full.as_object_mut().expect("object").remove("$schema");
    assert_eq!(SCHEMA["definitions"]["Policy"], full);
}

#[test]
fn levels_equal_the_typescript_vectors() {
    for case in vectors()["levels"].as_array().expect("levels") {
        let environment = text_map(&case["environment"]);
        let minimum = case["minimum"].as_str().unwrap_or("fundamental");
        let resolved = resolve_level(&strings(&case["segments"]), minimum, &environment);
        let mut effective = environment.clone();
        effective.extend(resolved.environment.clone());
        let expected = &case["expect"];
        assert_eq!(resolved.level, expected["level"].as_str().unwrap(), "{case}");
        assert_eq!(json!(resolved.rest), expected["rest"], "{case}");
        for name in ["SEMIO_TEST_LEVEL", "SEMIO_COVERAGE"] { assert_eq!(effective.get(name).map(String::as_str), expected["environment"][name].as_str(), "{name} {case}"); }
    }
}

#[test]
fn budgets_equal_the_typescript_vectors() {
    let vectors = vectors();
    for case in vectors["budgets"].as_array().expect("budgets") {
        let got = outcome(package_budget_ms(&strings(&case["packages"]), case["level"].as_str().unwrap(), &text_map(&case["environment"])), |value| json!(value));
        assert_eq!(got, case["expect"], "{case}");
    }
    for case in vectors["buildBudgets"].as_array().expect("build budgets") { assert_eq!(outcome(build_budget_ms(&text_map(&case["environment"])), |value| json!(value)), case["expect"], "{case}"); }
}

#[test]
fn workers_and_host_facts_equal_the_typescript_vectors() {
    let vectors = vectors();
    for case in vectors["workers"].as_array().expect("workers") {
        let cores = case["cores"].as_u64().unwrap();
        let facts = Facts { cores, host_cores: cores, memory_megabytes: case["memoryMegabytes"].as_u64().unwrap() };
        let environment: Environment = case["override"].as_str().map(|value| (variable_override(), value.to_owned())).into_iter().collect();
        let got = outcome(plan_workers(&facts, &environment), |plan| json!({"workers": plan.workers, "wanted": plan.wanted, "bound": plan.bound, "workerMegabytes": plan.worker_megabytes, "declaredMegabytes": plan.declared_megabytes}));
        assert_eq!(got, case["expect"], "{case}");
    }
    for case in vectors["facts"].as_array().expect("facts") {
        let facts = host_facts(&text_map(&case["environment"]), case["cores"].as_u64().unwrap(), case["totalMegabytes"].as_u64().unwrap());
        assert_eq!(json!({"cores": facts.cores, "hostCores": facts.host_cores, "memoryMegabytes": facts.memory_megabytes}), case["expect"], "{case}");
    }
}

fn variable_override() -> String { constant("Workers")["runner"]["override"].as_str().unwrap().to_owned() }

#[test]
fn worker_overrides_and_declarations_follow_their_regular_expressions() {
    let override_pattern = regex::Regex::new(r"^[1-9][0-9]{0,2}$").unwrap();
    for text in ["1", "07", "32", "100", "1000", "abc", "", "-1", "3 "] {
        let environment = Environment::from([(variable_override(), text.to_owned())]);
        let accepted = plan_workers(&Facts { cores: 64, host_cores: 64, memory_megabytes: 65536 }, &environment).is_ok();
        let expected = override_pattern.is_match(text) && text.parse::<u64>().is_ok_and(|count| (1..=32).contains(&count));
        assert_eq!(accepted, expected, "{text:?}");
    }
    let declaration = regex::Regex::new(r"^[1-9][0-9]{3,8}$").unwrap();
    for text in ["1000", "999", "123456789", "1234567890", "0512", "2048x"] {
        let environment = Environment::from([("SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES".to_owned(), text.to_owned())]);
        assert_eq!(host_facts(&environment, 4, 10_000_000_000).memory_megabytes != 5_000_000_000, declaration.is_match(text), "{text:?}");
    }
}

#[test]
fn nextest_partitions_equal_the_typescript_vectors() {
    for case in vectors()["partitions"].as_array().expect("partitions") {
        let got = outcome(partition_nextest_filters(&strings(&case["args"])), |partition| serde_json::to_value(partition).unwrap());
        assert_eq!(got, case["expect"], "{case}");
    }
}

#[test]
fn plans_equal_the_typescript_vectors() {
    let vectors = vectors();
    let policies = vectors["policies"].as_array().expect("policies");
    let (mut compared, mut refused) = (0, 0);
    for case in vectors["plans"].as_array().expect("plans") {
        let selection: Selection = serde_json::from_value(case["request"].clone()).expect("selection");
        let policy: Result<Policy, _> = serde_json::from_value(policies[case["policy"].as_u64().unwrap() as usize].clone());
        let (metadata, cargo, manifest) = (case["metadataPath"].as_str().unwrap(), case["cargoMetadataPath"].as_str(), case["metadataManifest"].as_str());
        let steps = |result: Result<Vec<Step>, Refusal>| outcome(result, |steps| json!({"steps": steps, "executionArgs": steps.iter().map(execution_arguments).collect::<Vec<_>>()}));
        let test = policy.as_ref().map_err(|error| error.to_string()).and_then(|policy| plan(&selection, policy, metadata, cargo, manifest));
        assert_eq!(steps(test), case["test"], "test {case}");
        if !case["lint"].is_null() {
            let lint = policy.as_ref().map_err(|error| error.to_string()).and_then(|policy| lint_plan(&selection, policy).map(|step| vec![step]));
            assert_eq!(steps(lint), case["lint"], "lint {case}");
        }
        compared += 1;
        refused += usize::from(case["test"].get("refused").is_some());
    }
    assert!(compared > 500 && refused > 100, "{compared} {refused}");
}

#[test]
fn reading_the_policy_equals_the_typescript_vectors() {
    for case in vectors()["reads"].as_array().expect("reads") {
        let got = match serde_json::from_value::<Policy>(case["policy"].clone()) {
            Ok(policy) => outcome(read_policy(&policy, &text_map(&case["environment"])), |policy| json!({"level": policy.level, "coverageEnabled": policy.coverage_enabled})),
            Err(_) => json!({"refused": true}),
        };
        assert_eq!(got, case["expect"], "{case}");
    }
}

#[test]
fn nextest_availability_equals_the_typescript_vectors() {
    for case in vectors()["available"].as_array().expect("available") {
        let present = strings(&case["present"]);
        let got = nextest_available(&text_map(&case["environment"]), case["platform"] == "win32", &|path| present.iter().any(|candidate| candidate == path));
        assert_eq!(json!(got), case["expect"], "{case}");
    }
}

#[test]
fn coverage_file_names_equal_the_typescript_names_and_the_sha2_crate() {
    use sha2::{Digest, Sha256};
    for case in vectors()["coveragePaths"].as_array().expect("coverage") {
        let (name, relative) = (case["name"].as_str().unwrap(), case["relativePath"].as_str().unwrap());
        let digest = Sha256::digest(relative.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        assert_eq!(coverage_file_name(name, relative), case["expect"].as_str().unwrap());
        assert_eq!(&digest[..16], &semio_framework_hash::sha256_hex(relative.as_bytes())[..16]);
    }
}

fn scratch(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("semio-test-policy-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("scratch");
    directory
}

fn write(root: &Path, path: &str, text: &str) { let file = root.join(path); std::fs::create_dir_all(file.parent().unwrap()).unwrap(); std::fs::write(file, text).unwrap(); }

#[test]
fn workspace_selection_and_nextest_configuration_equal_the_typescript_vectors() {
    let vectors = vectors();
    let root = scratch("configuration");
    for (path, text) in vectors["configurations"]["files"].as_object().expect("files") { write(&root, path, text.as_str().unwrap()); }
    for case in vectors["configurations"]["cases"].as_array().expect("cases") {
        let manifest = root.join(case["manifest"].as_str().unwrap());
        let got = outcome(workspace_directory(&root, &manifest).and_then(|directory| nextest_configuration(&root, &manifest).map(|path| (directory, path))), |(directory, path)| json!({"directory": directory.strip_prefix(&root).unwrap().to_string_lossy().into_owned(), "configuration": path.strip_prefix(&root).unwrap().to_string_lossy().into_owned()}));
        assert_eq!(got, case["expect"], "{case}");
    }
    let _ = std::fs::remove_dir_all(root);
}

fn args(words: &[&str]) -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() }

#[test]
fn the_request_grammar_follows_the_language_agnostic_cases() {
    let cases: Value = serde_json::from_str(&disk("../../🧪️tests/🧫️fixtures/cli.json")).expect("cli cases");
    let directory = Path::new("/work/crate");
    for case in cases["cases"].as_array().expect("cases") {
        let got = parse_cli(&strings(&case["args"]), &text_map(&case["environment"]), directory);
        match (&case["expect"]["refused"], got) {
            (Value::Null, Ok(request)) => {
                let mut actual = serde_json::to_value(&request).unwrap();
                actual.as_object_mut().unwrap().remove("environment");
                assert_eq!(actual, case["expect"]["request"], "{case}");
                assert_eq!(json!(request.environment), case["expect"]["environment"], "{case}");
            }
            (Value::String(prefix), Err(refusal)) => assert!(refusal.contains(prefix.as_str()) && refusal.contains(" / "), "{case} {refusal}"),
            (expected, got) => panic!("{case}: expected {expected}, got {got:?}"),
        }
    }
}

#[test]
fn a_request_resolves_into_the_policy_steps_and_environment_of_the_runner() {
    let root = scratch("resolve");
    write(&root, ".config/nextest.toml", "");
    write(&root, "Cargo.toml", "[workspace]\nmembers = [\"p\"]\n");
    write(&root, "p/Cargo.toml", "[package]\nname = \"semio-hub-writer\"\nworkspace = \"..\"\n");
    let (target, build, artifact, metadata) = (root.join("t"), root.join("b"), root.join("c"), root.join("c/semio-nextest-1"));
    let layout = Layout { root: &root, target_directory: &target, build_directory: &build, artifact_directory: &artifact, metadata_directory: &metadata, host: Facts { cores: 8, host_cores: 8, memory_megabytes: 8192 }, nextest: true };
    let ambient = Environment::from([("SEMIO_BUILD_MODE".to_owned(), "prototype".to_owned()), ("PATH".to_owned(), "/usr/bin".to_owned()), ("HOME".to_owned(), "/home".to_owned())]);
    let request = parse_cli(&args(&["test", "--packages", "semio-hub-writer", "--manifest-path", &root.join("p/Cargo.toml").to_string_lossy(), "--level", "quick", "--", "--lib", "name"]), &ambient, &root).unwrap();
    assert_eq!(request.environment.keys().cloned().collect::<Vec<_>>(), ["PATH", "SEMIO_BUILD_MODE"]);
    let resolution = resolve(&request, &layout).unwrap();
    assert_eq!(resolution.level, "quick");
    assert_eq!(resolution.policy.assertion_budgets["quick"], 600_000);
    assert_eq!(resolution.policy.assertion_threads, 8);
    assert_eq!(resolution.environment["SEMIO_TEST_LEVEL"], "quick");
    assert_eq!(resolution.environment["CARGO_TARGET_DIR"], target.to_string_lossy());
    assert_eq!(resolution.steps.len(), 2);
    assert_eq!(resolution.steps[1].budget_ms, 600_000);
    let assert_args = &resolution.steps[1].args;
    assert!(assert_args.windows(2).any(|pair| pair == ["--skip", "long::"]) && !assert_args.windows(2).any(|pair| pair == ["--skip", "quick::"]));
    assert!(resolution.steps[0].capture && resolution.steps[0].args[..2] == ["nextest", "list"]);
    let without = Layout { nextest: false, ..layout };
    assert!(resolve(&request, &without).unwrap_err().contains("Prepared pinned Cargo test runner required / "));
    let plain = parse_cli(&args(&["test", "--packages", "semio-hub-writer", "--manifest-path", &root.join("p/Cargo.toml").to_string_lossy(), "--runner", "cargo"]), &ambient, &root).unwrap();
    assert_eq!(resolve(&plain, &without).unwrap().steps[1].args[0], "test");
    let lint = parse_cli(&args(&["lint", "--packages", "semio-hub-writer", "--manifest-path", &root.join("p/Cargo.toml").to_string_lossy()]), &ambient, &root).unwrap();
    assert_eq!(resolve(&lint, &without).unwrap().steps[0].args[0], "clippy");
    let conflicting = parse_cli(&args(&["test", "--configuration", "release"]), &ambient, &root).unwrap();
    assert!(resolve(&conflicting, &layout).unwrap_err().contains("conflicts with SEMIO_BUILD_MODE"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_shapes_of_the_schema_are_valid_requests() {
    let shapes = constant("Shapes").as_array().expect("shapes").clone();
    assert!(!shapes.is_empty());
    for shape in shapes {
        let command = strings(&shape["command"]);
        assert_eq!(command[..2], ["repo", "cargo"]);
        let request = parse_cli(&command[2..], &Environment::new(), Path::new("/work/crate")).unwrap_or_else(|error| panic!("{shape}: {error}"));
        assert_eq!(request.verb, command[2]);
    }
}

#[test]
fn the_redirect_child() {
    let Some(path) = std::env::var_os("SEMIO_TEST_POLICY_REDIRECT") else { return };
    os::redirect_stdout(Path::new(&path), || {
        println!("from the process");
        let status = std::process::Command::new(if cfg!(windows) { "cmd" } else { "sh" }).args(if cfg!(windows) { ["/C", "echo from the child"] } else { ["-c", "echo from the child"] }).status().unwrap();
        assert!(status.success());
    }).unwrap();
}

#[test]
fn the_standard_output_of_the_process_and_of_an_inheriting_child_is_captured() {
    let directory = scratch("redirect");
    let file = directory.join("captured.txt");
    let status = std::process::Command::new(std::env::current_exe().unwrap()).args(["tests::the_redirect_child", "--exact", "--nocapture", "--test-threads=1"]).env("SEMIO_TEST_POLICY_REDIRECT", &file).stdout(std::process::Stdio::null()).status().unwrap();
    assert!(status.success());
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("from the process") && text.contains("from the child"), "{text:?}");
    let _ = std::fs::remove_dir_all(directory);
}
