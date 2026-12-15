use super::*;

/// 🧪️ The check comes first among the requirements of a launch.
#[test]
fn the_check_is_required_before_everything_else() {
    let launch = |id: &str| Launch { command_id: id.into(), label: Default::default(), processes: Vec::new(), requires: Vec::new(), group: None, stop: Default::default() };
    let mut base = launch("run");
    base.requires.push(launch("service"));
    let gated = gated(base, launch("prelaunch-check"));
    assert_eq!(gated.requires.iter().map(|member| member.command_id.as_str()).collect::<Vec<_>>(), vec!["prelaunch-check", "service"]);
}

/// 🧪️ A launch that runs a Rust project gets one check process for it first, and a launch of anything else gets none.
#[test]
fn a_launch_of_a_rust_project_gets_a_check_and_other_launches_do_not() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let root = artifacts.join(format!("semio-prelaunch-launch-{}", std::process::id()));
    let member = root.join("crate/a");
    std::fs::create_dir_all(&member).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = [\n    \"crate/a\",\n]\n").unwrap();
    std::fs::write(member.join("Cargo.toml"), "[package]\nname = \"semio-alpha\"\n\n[package.metadata.semio]\nid = \"os-alpha\"\n").unwrap();
        let process = |args: &[&str]| LaunchProcess { command_id: "x".into(), cmd: "repo".into(), args: args.iter().map(|word| (*word).to_owned()).collect(), cwd: root.clone(), env: Vec::new(), label: Default::default(), ready: None, long_running: true };
    let launch = |processes: Vec<LaunchProcess>| Launch { command_id: "x".into(), label: Default::default(), processes, requires: Vec::new(), group: None, stop: Default::default() };
    let rust = check_of(&root, &launch(vec![process(&["run", "os-alpha:dev"]), process(&["run", "os-alpha:build"])])).unwrap();
    assert_eq!(rust.processes.len(), 1);
    assert_eq!(rust.processes[0].args, ["prelaunch", "os-alpha"]);
    assert!(!rust.processes[0].long_running);
    assert!(check_of(&root, &launch(vec![process(&["run", "web-only:dev"])])).is_none());
    assert!(check_of(&root, &launch(vec![process(&["tasks"])])).is_none());
    std::fs::remove_dir_all(&root).unwrap();
}
