//! 🧪️ Session ownership against the language-agnostic fixture and against real processes that lose their owner.
use super::*;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

#[test]
fn the_fixture_rows_are_tagged_and_only_ownerless_build_programs_are_orphans() {
    let darwin = &fixture()["darwin"];
    let tagged = parse_tagged(darwin["text"].as_str().unwrap());
    let expected: Vec<Tagged> = darwin["tagged"].as_array().unwrap().iter().map(|row| Tagged { pid: row["pid"].as_i64().unwrap() as i32, program: row["program"].as_str().unwrap().to_owned(), owner: row["owner"].as_i64().unwrap() as i32 }).collect();
    assert_eq!(tagged, expected);
    let alive: Vec<i32> = darwin["alive"].as_array().unwrap().iter().map(|pid| pid.as_i64().unwrap() as i32).collect();
    let found: Vec<i32> = orphans(&tagged, &|pid| alive.contains(&pid)).iter().map(|row| row.pid).collect();
    let wanted: Vec<i32> = darwin["orphans"].as_array().unwrap().iter().map(|pid| pid.as_i64().unwrap() as i32).collect();
    assert_eq!(found, wanted);
}

#[test]
fn a_token_names_its_owner_and_nothing_else_does() {
    assert_eq!(owner_of(&token()), Some(std::process::id() as i32));
    for bad in ["", "x-1", "1-1", "0-5", "12-", "12-3x", "12"] { assert_eq!(owner_of(bad), None, "{bad}"); }
}

#[test]
fn the_notice_is_bilingual_and_lists_the_victims() {
    let text = notice(&[Tagged { pid: 7, program: "rustc".into(), owner: 9 }]);
    assert!(text.contains("7 rustc (session 9)") && text.contains(" / ") && text.contains("verwaiste"), "{text}");
}

#[cfg(unix)]
mod processes {
    use super::*;
    use std::os::unix::process::CommandExt;
    use std::time::{Duration, Instant};

    fn gone(pid: i32, within: Duration) -> bool {
        let deadline = Instant::now() + within;
        while Instant::now() < deadline { if !alive(pid) { return true; } std::thread::sleep(Duration::from_millis(50)); }
        !alive(pid)
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("semio-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn owner(mode: &str, marker: &std::path::Path) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", "session::tests::processes::owner_fixture", "--nocapture"]).env("SEMIO_SESSION_TEST_MODE", mode).env("SEMIO_SESSION_TEST_MARKER", marker);
        command
    }

    #[test]
    fn owner_fixture() {
        let Ok(mode) = std::env::var("SEMIO_SESSION_TEST_MODE") else { return };
        let marker = std::path::PathBuf::from(std::env::var_os("SEMIO_SESSION_TEST_MARKER").unwrap());
        if mode == "idle" { std::thread::sleep(Duration::from_secs(300)); return; }
        let mut command = if mode == "cargo" {
            let mut command = Command::new(std::env::var_os("CARGO").unwrap());
            command.args(["build", "--offline", "--quiet"]).current_dir(marker.parent().unwrap().join("crate")).env("CARGO_TARGET_DIR", marker.parent().unwrap().join("target")).env("SEMIO_SESSION_TEST_MARKER", &marker);
            command
        } else {
            let mut command = Command::new("sleep");
            command.arg("300");
            command
        };
        if mode == "cargo" {
            let _ = crate::drive_tool(&mut command, None, None, || {}, |mut child, _| child.wait());
            return;
        }
        unsafe { command.pre_exec(|| { unsafe extern "C" { fn setsid() -> i32; } setsid(); Ok(()) }); }
        let child = command.spawn().unwrap();
        let _sentinel = Sentinel::arm(child.id() as i32);
        std::fs::write(&marker, child.id().to_string()).unwrap();
        std::thread::sleep(Duration::from_secs(300));
    }

    #[test]
    fn a_group_whose_owner_is_killed_is_ended_by_its_sentinel() {
        let home = scratch("sentinel");
        let marker = home.join("pid");
        let mut owner = owner("group", &marker).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(20);
        while !marker.is_file() { assert!(Instant::now() < deadline, "the owner fixture published nothing"); std::thread::sleep(Duration::from_millis(20)); }
        let member: i32 = std::fs::read_to_string(&marker).unwrap().trim().parse().unwrap();
        assert!(alive(member));
        owner.kill().unwrap();
        owner.wait().unwrap();
        assert!(gone(member, Duration::from_secs(20)), "the group of a SIGKILLed owner must be ended by its sentinel");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_group_whose_owner_finished_is_left_alone_by_its_sentinel() {
        let mut group = Command::new("sleep");
        group.arg("30");
        unsafe { group.pre_exec(|| { unsafe extern "C" { fn setsid() -> i32; } setsid(); Ok(()) }); }
        let mut child = group.spawn().unwrap();
        drop(Sentinel::arm(child.id() as i32));
        std::thread::sleep(Duration::from_millis(500));
        assert!(alive(child.id() as i32));
        child.kill().unwrap();
        child.wait().unwrap();
    }

    #[test]
    fn the_sweep_ends_a_build_process_whose_session_is_gone_and_spares_a_living_owner() {
        let mut done = Command::new("true").spawn().unwrap();
        let dead = done.id();
        done.wait().unwrap();
        let spawn = |owner: u32| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.arg0("rustc").args(["--exact", "session::tests::processes::owner_fixture", "--nocapture"]).env("SEMIO_SESSION_TEST_MODE", "idle").env("SEMIO_SESSION_TEST_MARKER", "unused").env(variable(), format!("{owner}-1"));
            command.spawn().unwrap()
        };
        let mut orphan = spawn(dead);
        let mut kept = spawn(std::process::id());
        let orphan_pid = orphan.id() as i32;
        let waiter = std::thread::spawn(move || { let _ = orphan.wait(); });
        let deadline = Instant::now() + Duration::from_secs(60);
        while !table().iter().any(|row| row.pid == orphan_pid) { assert!(Instant::now() < deadline, "the tagged fixture process never showed in the process table"); std::thread::sleep(Duration::from_millis(100)); }
        let ended = sweep();
        waiter.join().unwrap();
        assert!(ended.iter().any(|row| row.pid == orphan_pid && row.owner == dead as i32), "{ended:?}");
        assert!(!ended.iter().any(|row| row.pid == kept.id() as i32));
        assert!(alive(kept.id() as i32));
        kept.kill().unwrap();
        kept.wait().unwrap();
    }

    #[test]
    fn a_real_cargo_build_script_dies_with_its_killed_owner() {
        let Some(_) = std::env::var_os("CARGO") else { return };
        let home = scratch("cargo");
        let krate = home.join("crate");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        std::fs::write(krate.join("Cargo.toml"), "[package]\nname = \"orphan_probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\nbuild = \"build.rs\"\n[workspace]\n").unwrap();
        std::fs::write(krate.join("src").join("lib.rs"), "").unwrap();
        std::fs::write(krate.join("build.rs"), "fn main() { std::fs::write(std::env::var(\"SEMIO_SESSION_TEST_MARKER\").unwrap(), std::process::id().to_string()).unwrap(); std::thread::sleep(std::time::Duration::from_secs(300)); }").unwrap();
        let marker = home.join("pid");
        let mut owner = owner("cargo", &marker).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(120);
        while !marker.is_file() { assert!(Instant::now() < deadline, "cargo never ran the build script"); std::thread::sleep(Duration::from_millis(50)); }
        let script: i32 = std::fs::read_to_string(&marker).unwrap().trim().parse().unwrap();
        assert!(alive(script));
        owner.kill().unwrap();
        owner.wait().unwrap();
        assert!(gone(script, Duration::from_secs(30)), "the build script of a SIGKILLed cargo owner must not survive");
        let _ = std::fs::remove_dir_all(&home);
    }
}
