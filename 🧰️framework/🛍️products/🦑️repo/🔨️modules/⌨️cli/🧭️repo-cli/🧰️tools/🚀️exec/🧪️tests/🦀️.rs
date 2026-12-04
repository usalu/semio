//! 🧪️ Checks light admission, byte streams and owned run settlement.
use super::*;
use std::io::Write;

#[test]
fn execution_registry_keeps_the_compiled_authority() {
    let compiled = document(REGISTRY);
    let cases = document(include_str!("registry-authority.json"));
    for case in array(&cases) {
        let source = match text(&case["edit"]) {
            "original" => REGISTRY.to_owned(),
            "compact" => compiled.to_string(),
            "duplicate" => REGISTRY.replacen(text(&case["needle"]), text(&case["replacement"]), 1),
            edit => {
                let mut live = compiled.clone();
                let entry = if let Some(id) = case["tool"].as_str() {
                    live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == id).unwrap()
                } else { &mut live };
                let field = entry.pointer_mut(text(&case["pointer"])).unwrap();
                if edit == "reverse" { field.as_array_mut().unwrap().reverse(); } else { *field = case["value"].clone(); }
                live.to_string()
            }
        };
        let actual = super::super::execution_registry(source.as_bytes());
        assert_eq!(actual.as_ref(), (case["allow"] == true).then_some(&compiled), "{}", case["id"]);
    }
}

#[test]
fn recognizes_light_and_preserves_every_tool_operand() {
    let args = ["--tool=bazel", "tools", "exec", "--cwd", "door with space", "--light", "node.exe", "--lang=de", "--", "--help", "--workers=fake", "", "🎫️"].map(String::from);
    let selected = arguments(&args, &|_| None).unwrap();
    assert_eq!((selected.tool, selected.cwd, selected.tail), ("node.exe", Some("door with space"), &args[9..]));
    let outside = ["tools", "exec", "node", "--", "--light"].map(String::from);
    assert!(arguments(&outside, &|_| None).is_none());
    assert!(arguments(&args, &|name| (name == "SEMIO_BUILD_WORKERS").then(|| "yes".into())).is_none());
}

#[test]
fn admits_inherited_and_unmetered_tools_without_skipping_compiler_custody() {
    let registry = document(REGISTRY);
    for (name, platform, args, expected) in [
        ("node", "linux", vec!["-p", "1"], true), ("cc", "darwin", vec!["--version"], true),
        ("cc", "win32", vec!["--version"], false), ("cargo", "linux", vec!["--version"], false),
        ("rustc", "win32", vec!["--version"], false), ("rustup", "linux", vec!["--version"], true),
        ("rustup", "linux", vec!["--quiet", "run", "--install", "nightly", "--", "cargo", "check"], false),
    ] {
        assert_eq!(admitted_here(&registry, owner(&registry, name, true).unwrap(), name, &args.into_iter().map(str::to_owned).collect::<Vec<_>>(), platform), expected, "{name}");
    }
}

#[test]
fn sanitizes_environment_from_the_registry() {
    let registry = document(REGISTRY);
    let input = ["PATH", "LC_CTYPE", "NODE_OPTIONS", "VSCODE_INJECTION", "MINE"].map(|name| (name.into(), "present".into()));
    let node = environment(&registry, owner(&registry, "node", true).unwrap(), input.clone().into(), Path::new("root"), cfg!(windows));
    let tar = environment(&registry, owner(&registry, "tar", true).unwrap(), input.into(), Path::new("root"), cfg!(windows));
    assert_eq!(node["SEMIO_TOOL_RUN"], "node");
    assert_eq!(tar["SEMIO_TOOL_RUN"], "tar");
    assert!(node.contains_key("MINE") && !tar.contains_key("MINE"));
    for env in [&node, &tar] {
        assert!(env.contains_key("LC_CTYPE") && env.contains_key("PATH"));
        assert!(!env.contains_key("NODE_OPTIONS") && !env.contains_key("VSCODE_INJECTION"));
    }
    assert!(wildcard("npm_*_name", "NPM_x_Name", true));
    assert!(!wildcard("npm_*_name", "NPM_x_Name", false));
}

#[test]
fn registered_environment_spelling_matches_neutral_vectors() {
    let registry = document(REGISTRY);
    let cases = document(include_str!("../../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️environment/🧪️tests/🔣️.json"));
    for case in array(&cases) {
        let windows = case["platform"] == "win32";
        let ambient: BTreeMap<_, OsString> = case["ambient"].as_object().unwrap().iter()
            .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.into()))).collect();
        let variables = canonical_environment(ambient.clone(), windows);
        for (name, value) in case["lookup"].as_object().unwrap() {
            let actual = variables.get(&variable_name(name, windows)).and_then(|row| row.to_str());
            assert_eq!(actual, value.as_str(), "{}: {name}", case["name"]);
        }
        let entry = owner(&registry, text(&case["tool"]), true).unwrap();
        let prepared = environment(&registry, entry, ambient, Path::new("/repo"), windows);
        let expected = case["base"].as_object().unwrap();
        assert_eq!(prepared.len(), expected.len(), "{}", case["name"]);
        for (name, value) in expected {
            assert_eq!(prepared[name].to_string_lossy().replace('\\', "/"), text(value), "{}: {name}", case["name"]);
        }
    }
}

#[test]
fn owned_child_fixture() {
    if std::env::var_os("SEMIO_NATIVE_TOOLS_CHILD").is_some() {
        std::io::stdout().write_all(b"owned-tool-stdout\n").unwrap();
        std::io::stderr().write_all(b"owned-tool-stderr\n").unwrap();
        std::process::exit(19);
    }
}

#[test]
fn settles_run_with_both_child_streams() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = artifacts.join(format!("te-{}", std::process::id()));
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let _scratch = Scratch(root.clone());
    let args = ["tools", "exec", "--light", "node"].map(String::from);
    let record = Run::start(&root, &args, &|_| None).unwrap();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["tools::exec::tests::owned_child_fixture", "--nocapture"]).env("SEMIO_NATIVE_TOOLS_CHILD", "1");
    record.command_environment(&mut command);
    assert_eq!(process::run(command, Some(record)), 19);
    let directory = std::fs::read_dir(root.join(".cache/f/runs")).unwrap().next().unwrap().unwrap().path();
    let record = document(&std::fs::read_to_string(directory.join("run.json")).unwrap());
    assert_eq!(record["exitCode"], 19);
    assert_eq!(record["state"], "finished");
    let output = std::fs::read_to_string(directory.join("output.log")).unwrap();
    assert!(output.contains("owned-tool-stdout\n"));
    assert!(output.contains("owned-tool-stderr\n"));
}

#[test]
fn stream_settles_after_owner_exit_with_a_retained_writer() {
    use crate::repo_cli::run_record::tee;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    let case = document(include_str!("pipe-drain.json"));
    let bytes = vec![b'x'; case["bytesPerStream"].as_u64().unwrap() as usize];
    let limit = Duration::from_millis(case["maximumExitMilliseconds"].as_u64().unwrap());
    let exited = AtomicBool::new(false);
    let (reader, mut writer) = std::io::pipe().unwrap();
    let descendant = writer.try_clone().unwrap();
    let (send, receive) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut output = Vec::new();
            tee::relay(reader, &mut output, &exited, |_| {}).unwrap();
            send.send(output).unwrap();
        });
        writer.write_all(&bytes).unwrap();
        drop(writer);
        exited.store(true, Ordering::Release);
        let received = receive.recv_timeout(limit);
        drop(descendant);
        assert_eq!(received.unwrap(), bytes);
    });
}

#[test]
fn direct_bun_routes_follow_the_script_and_build_corpus() {
    let cases = document(include_str!("bun-routes.json"));
    for case in array(&cases) {
        let arguments = serde_json::from_value::<Vec<String>>(case["arguments"].clone()).unwrap();
        assert_eq!(direct_bun_command(text(&case["command"]), &arguments), case["direct"] == true, "{case}");
    }
}
