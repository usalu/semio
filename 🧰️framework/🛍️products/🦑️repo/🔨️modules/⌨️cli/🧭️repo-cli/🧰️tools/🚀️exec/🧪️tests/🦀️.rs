//! 🧪️ Checks light admission, byte streams and owned run settlement.
use super::*;
use std::io::Write;

#[test]
fn recognizes_light_and_preserves_every_tool_operand() {
    let args = ["--tool=bazel", "tools", "exec", "--cwd", "door with space", "--light", "node.exe", "--language=de", "--", "--help", "--workers=fake", "", "🎫️"].map(String::from);
    let Invocation::Ready(selected) = tool_policy::arguments(&args, &|_| None, valid_build_options) else { panic!("native tool syntax refused"); };
    assert_eq!((selected.tool, selected.cwd, selected.tail), ("node.exe", Some("door with space"), &args[9..]));
    let outside = ["tools", "exec", "node", "--", "--light"].map(String::from);
    assert!(matches!(tool_policy::arguments(&outside, &|_| None, valid_build_options), Invocation::Ready(parsed) if !parsed.light));
    assert!(matches!(tool_policy::arguments(&args, &|name| (name == "SEMIO_BUILD_WORKERS").then(|| "yes".into()), valid_build_options), Invocation::Unclaimed));
}

#[test]
fn admits_inherited_and_unmetered_tools_without_skipping_compiler_custody() {
    let registry = document(REGISTRY);
    for (name, platform, args, expected) in [
        ("node", "linux", vec!["-p", "1"], true), ("cc", "darwin", vec!["--version"], true),
        ("cc", "win32", vec!["--version"], false), ("cargo", "linux", vec!["--version"], true), ("cargo", "linux", vec!["build"], false),
        ("rustc", "darwin", vec!["-vV"], true), ("rustdoc", "linux", vec!["-V"], true), ("rustfmt", "linux", vec!["--version"], false),
        ("rustc", "win32", vec!["--version"], false), ("rustup", "linux", vec!["--version"], true),
        ("rustup", "linux", vec!["--quiet", "run", "--install", "nightly", "--", "cargo", "check"], false),
    ] {
        assert_eq!(admitted_here(&registry, owner(&registry, name, true).unwrap(), name, &args.into_iter().map(str::to_owned).collect::<Vec<_>>(), platform, true), expected, "{name}");
    }
}

#[test]
fn registered_tool_route_matches_portable_cases() {
    let registry=document(REGISTRY);
    let cases=document(include_str!("🔣️.json"))["routing"].take();
    for row in array(&cases) {
        let args=array(&row["args"]).iter().map(|word|text(word).to_owned()).collect::<Vec<_>>();
        let accepted=if let Invocation::Ready(parsed)=tool_policy::arguments(&args,&|_|None,valid_build_options) {
            owner(&registry,parsed.tool,true).or_else(||owner(&registry,command_name(parsed.tool),false)).is_some_and(|entry| {
                let command=if entry["id"]==parsed.tool { text(&entry["commands"][0]) } else { command_name(parsed.tool) };
                admitted_here(&registry,entry,command,parsed.tail,text(&row["platform"]),parsed.light)
            })
        }else{false};
        assert_eq!(accepted,row["native"]==true,"{}",row["id"]);
    }
}

#[test]
fn ordinary_tool_request_matches_the_registry_prefix_oracle() {
    let registry=document(REGISTRY);
    let cases=document(include_str!("../../../../../📚️library/🏗️build/🧰️tool-registry/⌨️command/🚦️admission/🧪️tests/🔣️.json"));
    let policy=document(include_str!("../../../../../📚️library/🏗️build/🔣️policy.json"));
    for row in array(&cases) {
        let tool=text(&row["tool"]);
        let args=array(&row["arguments"]).iter().map(|word|text(word).to_owned()).collect::<Vec<_>>();
        let entry=owner(&registry,tool,true).or_else(||owner(&registry,command_name(tool),false)).unwrap();
        let command=if entry["id"]==tool {text(&entry["commands"][0])} else {command_name(tool)};
        let actual=declared_request(&registry,entry,command,&args,row["light"]==true)
            .filter(|(operation,kind)| policy["hostCapacity"]["kinds"].get(*kind).is_some() &&
                array(&policy["hostCapacity"]["operations"]).iter().any(|row|row["name"]==*operation && row["shape"]=="fixed"))
            .map(|(operation,kind)|serde_json::json!({"operation":operation,"kind":kind}));
        assert_eq!(actual.unwrap_or_default(),row["admission"],"{}",row["name"]);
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
    assert_eq!(record["state"], "failed", "a run that ended with a non-zero exit code is failed; only exit code 0 is finished");
    let output = std::fs::read_to_string(directory.join("output.log")).unwrap();
    assert!(output.contains("owned-tool-stdout\n"));
    assert!(output.contains("owned-tool-stderr\n"));
}

#[test]
fn admitted_tool_finalizes_refusal_and_relays_both_child_streams() {
    let artifacts=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base=artifacts.join(format!("te-admit-{}",std::process::id()));
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}
    }
    let _scratch=Scratch(base.clone());
    let args=["--language=en","tools","exec","go","--","version"].map(String::from);
    for started in [false,true]{
        let root=base.join(if started{"executed"}else{"refused"});
        let record=Run::start_build(&root,&args,&|_|None).unwrap();
        let mut command=Command::new(std::env::current_exe().unwrap());
        command.args(["tools::exec::tests::owned_child_fixture","--nocapture"]).env("SEMIO_NATIVE_TOOLS_CHILD","1");
        record.command_environment(&mut command);
        let code=process::run_admitted(command,Some(record),|child|{
            if !started{return 75;}
            use semio_framework_process_owned_child::{Settlement,run_admitted};
            match run_admitted(child,&||None).unwrap(){
                Settlement::Exited(code)=>code,
                status=>panic!("unexpected prepared child settlement: {status:?}"),
            }
        });
        let directory=std::fs::read_dir(root.join(".cache/f/runs")).unwrap().next().unwrap().unwrap().path();
        let settled=document(&std::fs::read_to_string(directory.join("run.json")).unwrap());
        let output=std::fs::read_to_string(directory.join("output.log")).unwrap();
        assert_eq!(code,if started{19}else{75});
        assert_eq!(settled["exitCode"],code);
        assert_eq!(output.contains("owned-tool-stdout"),started);
        assert_eq!(output.contains("owned-tool-stderr"),started);
    }
}

#[test]
fn detached_writer_process_fixture() {
    let Some(address)=std::env::var_os("SEMIO_NATIVE_TOOLS_DETACHED_WRITER") else{return;};
    let address=PathBuf::from(address);
    let release=address.join("release");
    if std::env::var_os("SEMIO_NATIVE_TOOLS_DETACHED_HOLD").is_some(){
        let until=std::time::Instant::now()+std::time::Duration::from_secs(8);
        while !release.is_file()&&std::time::Instant::now()<until{
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::fs::write(address.join("finished"),b"").unwrap();
        return;
    }
    Command::new(std::env::current_exe().unwrap())
        .args(["tools::exec::tests::detached_writer_process_fixture","--nocapture"])
        .env("SEMIO_NATIVE_TOOLS_DETACHED_HOLD","1")
        .spawn().unwrap();
    let _=writeln!(std::io::stdout(),"detached-pipe-stdout");
    let _=writeln!(std::io::stderr(),"detached-pipe-stderr");
}

#[test]
fn admitted_tool_returns_while_detached_child_retains_output() {
    let artifacts=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root=artifacts.join(format!("te-detach-{}",std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}
    }
    let _scratch=Scratch(root.clone());
    let args=["--language=en","tools","exec","go","--","version"].map(String::from);
    let record=Run::start_build(&root,&args,&|_|None).unwrap();
    let mut command=Command::new(std::env::current_exe().unwrap());
    command.args(["tools::exec::tests::detached_writer_process_fixture","--nocapture"])
        .env("SEMIO_NATIVE_TOOLS_DETACHED_WRITER",&root);
    record.command_environment(&mut command);
    let started=std::time::Instant::now();
    let code=process::run_admitted(command,Some(record),|mut child|child.status().unwrap().code().unwrap());
    let elapsed=started.elapsed();
    let finish=root.join("finished");
    let held=!finish.is_file();
    std::fs::write(root.join("release"),b"").unwrap();
    let deadline=std::time::Instant::now()+std::time::Duration::from_secs(2);
    while !finish.is_file()&&std::time::Instant::now()<deadline{
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let case=document(include_str!("🔣️.json"))["pipeDrain"].take();
    let budget=std::time::Duration::from_millis(case["maximumExitMilliseconds"].as_u64().unwrap());
    let directory=std::fs::read_dir(root.join(".cache/f/runs")).unwrap().next().unwrap().unwrap().path();
    let output=std::fs::read_to_string(directory.join("output.log")).unwrap();
    assert_eq!(code,0);
    assert!(held&&finish.is_file()&&elapsed<budget,"portable pipe drain exceeded {elapsed:?}");
    assert!(output.contains("detached-pipe-stdout")&&output.contains("detached-pipe-stderr"));
}

#[test]
fn stream_settles_after_owner_exit_with_a_retained_writer() {
    use crate::repo_cli::run_record::tee;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    let case = document(include_str!("🔣️.json"))["pipeDrain"].take();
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
    let cases = document(include_str!("🔣️.json"))["bunRoutes"].take();
    for case in array(&cases) {
        let arguments = serde_json::from_value::<Vec<String>>(case["arguments"].clone()).unwrap();
        assert_eq!(direct_bun_command(text(&case["command"]), &arguments), case["direct"] == true, "{case}");
    }
}


/// 📍 Pins that every preparation step the source names is authored in the language-agnostic vector, so a refusal that recorded nothing still names where the preparation ended.
#[test]
fn every_preparation_step_is_authored_in_the_vector_and_named_by_the_unreasoned_refusal() {
    let authored: serde_json::Value = serde_json::from_str(include_str!("../../../../../📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🧪️tests/prepare-steps.json")).unwrap();
    let names: Vec<&str> = authored["steps"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
    let source = include_str!("../🦀️.rs");
    let used: Vec<&str> = source.split("    at(\"").skip(1).map(|part| part.split('"').next().unwrap()).collect();
    assert_eq!(used, names);
    assert!(source.contains("\"{} after {}\", parsed.tool, STEP.get()"));
}

#[test]
fn every_preparation_refusal_reason_is_authored_in_both_languages() {
    let authored: serde_json::Value = serde_json::from_str(include_str!("../../../../../📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🧪️tests/prepare-refusals.json")).unwrap();
    let names: Vec<&str> = authored.as_array().unwrap().iter().map(|row| row["reason"].as_str().unwrap()).collect();
    let source = include_str!("../🦀️.rs");
    let mut used = 0;
    for part in source.split("deny(\"").skip(1) {
        let reason = part.split('"').next().unwrap();
        assert!(names.contains(&reason), "{reason}");
        used += 1;
    }
    assert!(used >= 25);
}

#[test]
fn only_runtime_tools_and_runtime_scripts_need_the_dependency_namespace() {
    let bun = serde_json::json!("bun");
    let cargo = serde_json::json!("cargo");
    let script = vec!["node_modules/vite/bin/vite.js".to_owned()];
    assert!(needs_workspace(&bun, "bun", &[]));
    assert!(needs_workspace(&cargo, "bun", &script));
    assert!(!needs_workspace(&cargo, "bun", &[]));
}

/// 🧵️ The lane a build directory names comes from its path, in both layouts.
#[test]
fn a_build_directory_names_its_lane() {
    let named=|path:&str| super::lane_in_path(std::path::Path::new(path));
    assert_eq!(named("/w/.cache/b/r/m/u/l/p0c2d4/debug/build"),Some((std::path::PathBuf::from("/w/.cache/b/r/m/u"),"p0c2d4".to_owned())));
    assert_eq!(named(".cache/b/r/m/u/l/d/b"),Some((std::path::PathBuf::from(".cache/b/r/m/u"),"d".to_owned())));
    assert_eq!(named("/w/target/debug"),None);
    assert_eq!(named("/w/u/l"),None);
}

#[test]
fn only_the_owning_cargo_command_resolves_cargo_without_a_grant_and_a_probe_names_why_it_is_refused() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|directory| directory.join("🧰️framework").is_dir()).expect("repository root");
    let env = |name: &str| std::env::var(name).ok();
    let arguments = |tool| Arguments { tool, cwd: root.to_str(), tail: &[], light: true, capture: false, expected: None };
    capacity_observation::clear_refusal();
    assert!(prepare(&arguments("cargo"), &[], root, &env, Preparation::Light, &mut None).is_none());
    let reason = capacity_observation::take_refusal().expect("a refused probe records its reason");
    assert!(reason.contains("read-only probe") && reason.contains("cargo"), "{reason}");
    let owned = prepare(&arguments("cargo"), &[], root, &env, Preparation::Owner, &mut None).expect("the owning command resolves cargo");
    assert!(Path::new(owned.command.get_program()).is_absolute() && owned.admission.is_none());
    for other in ["go", "git", "bun", "python"] {
        capacity_observation::clear_refusal();
        let light = prepare(&arguments(other), &[], root, &env, Preparation::Light, &mut None).is_some();
        capacity_observation::clear_refusal();
        let owner = prepare(&arguments(other), &[], root, &env, Preparation::Owner, &mut None);
        assert_eq!(owner.is_some(), light, "{other}: the owner mode grants nothing beyond cargo");
        assert_eq!(capacity_observation::take_refusal().is_some(), !light, "{other} names its refusal exactly when refused");
    }
}
