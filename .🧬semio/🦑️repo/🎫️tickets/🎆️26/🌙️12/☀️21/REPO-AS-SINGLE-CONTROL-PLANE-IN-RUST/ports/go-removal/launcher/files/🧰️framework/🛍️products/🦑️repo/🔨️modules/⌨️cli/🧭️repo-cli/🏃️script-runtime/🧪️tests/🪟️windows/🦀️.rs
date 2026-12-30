//! 🪟️ Windows child lifetime, job layout, console flags, rename refusals and the one name of a worktree.
use super::*;

const WINDOWS: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/🪟️windows-contract/🔣️.json");

fn load(source: &str) -> Value { serde_json::from_str(source).unwrap() }

#[test]
fn only_a_windows_scanner_hold_is_transient() {
    for row in load(WINDOWS)["renameErrors"].as_array().unwrap() {
        let errno = row["errno"].as_i64().map(|code| code as i32);
        assert_eq!(adoption::rename_transient(true, errno), row["windowsTransient"] == true, "{row}");
        assert!(!adoption::rename_transient(false, errno), "{row}");
    }
}

#[test]
fn a_worktree_reached_another_way_keeps_its_name() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base = base.join(format!("name-{}", std::process::id()));
    let directory = base.join("Mixed Case Root");
    std::fs::create_dir_all(&directory).unwrap();
    #[cfg(windows)]
    let variant = {
        let spelled = directory.to_str().unwrap();
        PathBuf::from(format!("{}{}", spelled[..1].to_lowercase(), spelled[1..].to_uppercase()))
    };
    #[cfg(unix)]
    let variant = {
        let link = base.join("link");
        std::os::unix::fs::symlink(&directory, &link).unwrap();
        link
    };
    let (named, reached) = (semio_framework_agent_sessions::physical(&directory), semio_framework_agent_sessions::physical(&variant));
    std::fs::remove_dir_all(&base).unwrap();
    assert_eq!(reached, named);
    assert!(!named.to_string_lossy().starts_with(r"\\?\"));
}

#[cfg(windows)]
mod host {
    use super::*;
    use std::time::{Duration, Instant};

    const ROLE: &str = "SEMIO_TEST_WINDOWS_ROLE";
    const PID: &str = "SEMIO_TEST_WINDOWS_PID";
    const CHILDREN: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/🫥️hidden-children/🔣️.json");

    fn helper() -> Command {
        let name = format!("{}::launcher_role_helper", module_path!().split_once("::").unwrap().1);
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", &name, "--nocapture"]);
        command
    }

    fn alive(pid: u32) -> bool {
        let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).output().unwrap();
        String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
    }

    #[test]
    fn launcher_role_helper() {
        let Ok(role) = std::env::var(ROLE) else { return; };
        if role == "sleeper" {
            std::fs::write(std::env::var_os(PID).unwrap(), std::process::id().to_string()).unwrap();
            std::thread::sleep(Duration::from_secs(60));
            return;
        }
        let mut command = helper();
        command.env(ROLE, "sleeper");
        let (mut child, _job) = windows_child::ChildJob::spawn(&mut command, true).unwrap();
        child.wait().unwrap();
    }

    #[test]
    fn the_runtime_ends_when_the_launcher_is_terminated() {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let file = base.join(format!("sleeper-{}", std::process::id()));
        let mut launcher = helper().env(ROLE, "launcher").env(PID, &file).spawn().unwrap();
        let started = Instant::now();
        let sleeper = loop {
            if let Some(pid) = std::fs::read_to_string(&file).ok().and_then(|text| text.parse::<u32>().ok()) { break pid; }
            assert!(started.elapsed() < Duration::from_secs(30), "the runtime did not start");
            std::thread::sleep(Duration::from_millis(50));
        };
        assert!(alive(sleeper));
        launcher.kill().unwrap();
        launcher.wait().unwrap();
        let ended = Instant::now();
        while alive(sleeper) && ended.elapsed() < Duration::from_secs(5) { std::thread::sleep(Duration::from_millis(50)); }
        std::fs::remove_file(&file).unwrap();
        assert!(!alive(sleeper), "the runtime outlived the terminated launcher");
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn the_job_limit_block_has_the_documented_layout() {
        let documented = &load(WINDOWS)["jobLayout"];
        let expected: Vec<_> = ["size", "limitFlagsOffset", "ioCountersOffset", "processMemoryLimitOffset"].into_iter()
            .map(|key| documented[key].as_u64().unwrap() as usize).collect();
        assert_eq!(windows_child::job_limit_layout().to_vec(), expected);
    }

    #[test]
    fn a_child_keeps_an_existing_console_and_otherwise_opens_no_window() {
        assert_eq!(windows_child::console_flags(true), 0);
        assert_eq!(u64::from(windows_child::console_flags(false)), load(CHILDREN)["createNoWindow"].as_u64().unwrap());
    }
}
