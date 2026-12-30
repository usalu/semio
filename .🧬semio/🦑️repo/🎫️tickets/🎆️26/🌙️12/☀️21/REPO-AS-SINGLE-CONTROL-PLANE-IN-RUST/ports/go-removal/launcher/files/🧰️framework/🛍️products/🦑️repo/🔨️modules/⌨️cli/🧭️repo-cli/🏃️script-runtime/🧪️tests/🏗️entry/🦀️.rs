//! 🏗️ Route refusals, the build entry version, the build service switch and what the child of a start receives.
use super::*;

const CASES: &str = include_str!("🔣️.json");
const PATHS: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/🏗️entry-contract/🔣️.json");
const RUN_ROOT: &str = "SEMIO_TEST_RUN_LINE_ROOT";

fn load(source: &str) -> Value { serde_json::from_str(source).unwrap() }

fn words(value: &Value) -> Vec<String> { text_list(value).unwrap() }

fn checkout() -> PathBuf { version::required_root(&std::env::current_dir().unwrap()).unwrap().to_path_buf() }

#[test]
fn only_the_build_entry_with_its_prefix_and_a_version_flag_is_answered_by_the_launcher() {
    let registry = load(registry::RAW);
    let root = checkout();
    let build = registry["implementation"]["entries"]["build"]["script"].as_str().unwrap();
    for row in load(CASES)["versionRoute"].as_array().unwrap() {
        let script = if row["script"] == "build" { root.join(build) } else { root.join(row["script"].as_str().unwrap()) };
        let answered = build_version(&root, &root, &registry, script.to_str().unwrap(), &words(&row["tail"]));
        assert_eq!(answered, row["answered"] == true, "{}", row["name"]);
    }
}

#[test]
fn the_service_switch_is_refused_only_before_the_argument_fence() {
    for row in load(CASES)["buildService"].as_array().unwrap() {
        assert_eq!(version::reserved_build_service_argument(&words(&row["args"])), row["refused"] == true, "{}", row["name"]);
    }
}

#[test]
fn an_unknown_entry_and_an_unknown_runtime_are_each_named() {
    let root = checkout();
    for row in load(CASES)["routeRefusals"].as_array().unwrap() {
        let mut registry = load(registry::RAW);
        if let Some(entry) = row["without"].as_str() {
            registry["implementation"]["entries"].as_object_mut().unwrap().remove(entry);
        }
        let env = |name: &str| row["environment"][name].as_str().map(str::to_owned);
        let refusal = route_runtime(row["kind"].as_str().unwrap(), &root, &registry, &env).err().flatten().unwrap();
        assert_eq!((refusal.id, refusal.code), (row["id"].as_str().unwrap(), 2), "{}", row["name"]);
        assert_eq!(refusal.field(row["field"].as_str().unwrap()), row["value"].as_str(), "{}", row["name"]);
    }
}

#[cfg(unix)]
#[test]
fn the_child_keeps_its_environment_and_finds_the_runtime_first() {
    for row in load(PATHS)["path"].as_array().unwrap() {
        let directories = words(&row["directories"]);
        let inherited = words(&row["environ"]).into_iter().find_map(|entry| entry.strip_prefix("PATH=").map(OsString::from));
        let mut command = Command::new("unused");
        configure_launch_environment(&mut command, &serde_json::json!({"launch": {"environment": row["fixed"]}}),
            Path::new(&directories[0]), Path::new(directories.last().unwrap()), inherited.as_deref()).unwrap();
        let mut environment: std::collections::BTreeMap<String, String> = words(&row["environ"]).iter()
            .map(|entry| entry.split_once('=').map(|(key, value)| (key.into(), value.into())).unwrap()).collect();
        for (key, value) in command.get_envs() {
            environment.insert(key.to_string_lossy().into_owned(), value.unwrap().to_string_lossy().into_owned());
        }
        let expected: std::collections::BTreeMap<String, String> = words(&row["expected"]).iter()
            .map(|entry| entry.split_once('=').map(|(key, value)| (key.to_owned(), value.to_owned())).unwrap()).collect();
        assert_eq!(environment, expected, "{}", row["name"]);
    }
}

#[test]
fn run_line_helper() {
    let Some(root) = std::env::var_os(RUN_ROOT) else { return; };
    let record = Run::start_build(Path::new(&root), &["run".into(), "a:b".into()], &|_| None).unwrap();
    let mut command = Command::new("unused");
    record.command_environment(&mut command);
    for (key, value) in command.get_envs() {
        println!("child {}={}", key.to_string_lossy(), value.unwrap().to_string_lossy());
    }
    record.finish(0);
}

#[test]
fn a_recorded_start_announces_its_run_in_both_languages_and_hands_it_to_the_child() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("run-line-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let helper = format!("{}::run_line_helper", module_path!().split_once("::").unwrap().1);
    let output = Command::new(std::env::current_exe().unwrap()).args(["--exact", &helper, "--nocapture"])
        .env(RUN_ROOT, &root).env_remove("SEMIO_RUN_DIRECTORY").env_remove("SEMIO_TICKET_FOLDER").output().unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(output.status.success());
    let (stdout, stderr) = (String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap());
    let line = stderr.lines().find(|line| line.starts_with("Run ")).unwrap();
    assert!(line.contains(" / Lauf "), "{line}");
    let id = line.strip_prefix("Run ").and_then(|tail| tail.split_once(':')).unwrap().0;
    assert!(stdout.contains(&format!("child SEMIO_RUN_ID={id}")), "{stdout}");
    assert!(stdout.lines().any(|line| line.starts_with("child SEMIO_RUN_DIRECTORY=") && line.ends_with(id)), "{stdout}");
}

#[test]
fn a_runtime_of_the_replaceable_partition_is_used_adopted_or_refused_as_the_shared_rows_state() {
    for row in load(include_str!("../runtime-custody.json"))["cases"].as_array().unwrap() {
        let path = |key: &str| Path::new(row[key].as_str().unwrap());
        assert_eq!(runtime_custody_route(path("selected"), path("tools"), path("user"), "bun"), row["action"].as_str().unwrap(), "{}", row["id"]);
    }
}
