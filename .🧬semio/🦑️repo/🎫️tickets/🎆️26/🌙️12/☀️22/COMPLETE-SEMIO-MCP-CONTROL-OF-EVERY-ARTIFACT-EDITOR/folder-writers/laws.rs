//! 🤝️ Two writers on one folder: a second writer waits for the lock and goes on, a holder that dies frees it, and a turn
//! can be given up. Language-neutral cases: `🧫️fixtures/🤝️writers.json`.
use super::*;
use std::io::BufRead;
use std::time::{Duration, Instant};

const HOLDER: &str = "SEMIO_FOLDER_TURN_HOLDER";

fn folder(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("semio-folder-writers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join(".semio")).expect("folder");
    path
}

#[test]
fn a_folder_turn_holder_process() {
    let Ok(folder) = std::env::var(HOLDER) else { return };
    let turn = FolderEventLogStorage::new(folder.into()).writer_turn("shared", Duration::ZERO, &mut || true).expect("lock").expect("free");
    println!("held");
    std::thread::sleep(Duration::from_secs(60));
    drop(turn);
}

#[test]
fn a_second_writer_waits_gives_up_or_takes_over_as_the_cases_say() {
    let cases: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🧫️fixtures/🤝️writers.json")).expect("cases");
    for case in cases.as_array().expect("rows") {
        let name = case["name"].as_str().expect("name");
        let root = folder(name);
        let storage = FolderEventLogStorage::new(root.clone());
        let millis = |key: &str| case[key].as_u64().map(Duration::from_millis);
        let mut holder = None;
        let mut child = None;
        match case["holder"].as_str().expect("holder") {
            "process" => {
                let mut spawned = std::process::Command::new(std::env::current_exe().expect("test binary")).args(["a_folder_turn_holder_process", "--nocapture"]).env(HOLDER, &root).stdout(std::process::Stdio::piped()).spawn().expect("holder process");
                let lines = std::io::BufReader::new(spawned.stdout.take().expect("piped")).lines();
                assert!(lines.map_while(Result::ok).any(|line| line.contains("held")), "{name}: the holder never held the lock");
                child = Some(spawned);
            }
            document => holder = storage.writer_turn(document, Duration::ZERO, &mut || true).expect("lock"),
        }
        let started = Instant::now();
        let turn = std::thread::scope(|scope| {
            if let Some(after) = millis("releaseAfterMs") {
                let (holder, child) = (holder.take(), child.as_mut());
                scope.spawn(move || {
                    std::thread::sleep(after);
                    drop(holder);
                    if let Some(child) = child {
                        child.kill().expect("kill the holder");
                        child.wait().expect("reap the holder");
                    }
                });
            }
            storage.writer_turn("shared", millis("patienceMs").expect("patience"), &mut || millis("cancelAfterMs").is_none_or(|after| started.elapsed() < after)).expect("lock file")
        });
        assert_eq!(turn.is_some(), case["expected"] == "held", "{name}");
        if let Some(mut child) = child {
            let _ = child.kill();
            let _ = child.wait();
        }
        drop(holder);
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn a_save_waits_for_the_log_lock_and_the_second_of_two_saves_from_one_baseline_writes_nothing() {
    let root = folder("save");
    let (first, second) = (FolderEventLogStorage::new(root.clone()), FolderEventLogStorage::new(root.clone()));
    let save = |storage: &FolderEventLogStorage, expected: Option<(&[u8], &[u8])>, pack: &[u8]| semio_framework_async::block_on(storage.write_if_current("shared", "law.schema", expected, pack, b""));
    assert!(save(&first, None, b"one").expect("first save"));
    let held = std::fs::OpenOptions::new().read(true).write(true).open(first.event_path()).expect("log");
    held.try_lock().expect("another process holds the log");
    std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(held);
        });
        assert!(save(&second, Some((b"one", b"")), b"two").expect("the save waits for the lock"));
    });
    assert!(!save(&first, Some((b"one", b"")), b"three").expect("stale baseline"), "the other writer's record must stay");
    assert_eq!(semio_framework_async::block_on(first.read("shared")).expect("read").expect("stored").0, b"two");
    let _ = std::fs::remove_dir_all(root);
}
