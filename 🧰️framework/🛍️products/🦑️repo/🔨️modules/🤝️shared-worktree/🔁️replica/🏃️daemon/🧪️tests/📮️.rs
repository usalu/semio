//! 🧪️ Plays the multi-round stage scenarios (`⚙️engine/🧪️tests/🧫️fixtures/📮️stage.json`) against the Rust daemon pieces with the real git as oracle: after every round the member's index must answer exactly like the archivist's; the TypeScript daemon plays the same file.
//! @see ../../⚙️engine/🧪️tests/📮️stage.ts

use crate::git_glue::Glue;
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::Settings;
use semio_framework_replica_engine_refresh::{follow::Follow, publish::Publish};
use serde_json::Value;
use std::{cell::Cell, collections::BTreeMap, fs, path::{Path, PathBuf}, io::Read, process::{Command, Stdio}, rc::Rc, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

fn temp(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("stage-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    path
}

/// 🛡️ Runs git with no stdin, both pipes drained concurrently, and a deadline after which the child is killed and the test fails loudly.
fn git(root: &Path, args: &[String]) -> String {
    let mut child = Command::new("git").args(args).current_dir(root).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@example.test").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@example.test").env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_TERMINAL_PROMPT", "0").spawn().unwrap();
    let (mut out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let out = std::thread::spawn(move || { let mut bytes = Vec::new(); let _ = out.read_to_end(&mut bytes); bytes });
    let err = std::thread::spawn(move || { let mut bytes = Vec::new(); let _ = err.read_to_end(&mut bytes); bytes });
    let started = Instant::now();
    let status = loop {
        match child.try_wait().unwrap() {
            Some(status) => break status,
            None if started.elapsed() < GIT_DEADLINE => std::thread::sleep(Duration::from_millis(5)),
            None => { let _ = child.kill(); let _ = child.wait(); panic!("git {args:?} exceeded {GIT_DEADLINE:?} in {}", root.display()); }
        }
    };
    let (out, err) = (out.join().unwrap(), err.join().unwrap());
    assert!(status.success(), "git {args:?}: {}", String::from_utf8_lossy(&err));
    String::from_utf8_lossy(&out).into_owned()
}

const GIT_DEADLINE: Duration = Duration::from_secs(120);

fn words(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

struct Machine { replica: Replica, glue: Glue, root: PathBuf }

fn play(scenario: &Value) {
    let name = scenario["name"].as_str().unwrap();
    let store = temp("store");
    let mut people: BTreeMap<String, Machine> = BTreeMap::new();
    let clock = Rc::new(Cell::new(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64));
    for origin in ["g1-server", "g1-m01"] {
        let root = temp(origin);
        let settings = Settings { worktree: root.clone(), store: store.clone(), origin: origin.to_owned(), group: "g1".into(), key: None, modeless: false, now: { let clock = clock.clone(); Rc::new(move || clock.get()) }, kill: None };
        people.insert(origin.to_owned(), Machine { replica: Replica::open(settings).unwrap(), glue: Glue::new(0), root });
    }
    let quiet = &mut |_: Value| {};
    for step in scenario["steps"].as_array().unwrap() {
        let who = step["who"].as_str().unwrap_or("g1-server").to_owned();
        match step["do"].as_str().unwrap() {
            "git" => { git(&people[&who].root, &words(&step["args"])); }
            "write" => {
                let target = step["path"].as_str().unwrap().split('/').fold(people[&who].root.clone(), |base, part| base.join(part));
                fs::create_dir_all(target.parent().unwrap()).unwrap();
                fs::write(target, step["text"].as_str().unwrap()).unwrap();
            }
            "settle" => {
                for _ in 0..step["rounds"].as_u64().unwrap() {
                    for machine in people.values_mut() {
                        clock.set(clock.get() + 600_000);
                        machine.replica.publish_all().unwrap();
                        machine.glue.publish(&mut machine.replica, clock.get(), quiet, &|| false);
                    }
                    for machine in people.values_mut() {
                        for _ in 0..2 {
                            clock.set(clock.get() + 600_000);
                            machine.replica.follow_once().unwrap();
                            machine.glue.apply(&mut machine.replica, quiet, &|| false);
                            machine.glue.watch(&mut machine.replica, clock.get(), quiet, &|| false);
                        }
                    }
                }
            }
            "expect" => {
                let commands: Vec<Vec<String>> = step["commands"].as_array().unwrap().iter().map(words).collect();
                if let Some(other) = step["same"].as_str() { for command in &commands { assert_eq!(git(&people[&who].root, command), git(&people[other].root, command), "{name}: git {command:?} on {who}"); } }
                if let Some(answer) = step.get("answer") { assert_eq!(git(&people[&who].root, &commands[0]).lines().map(str::to_owned).collect::<Vec<_>>(), words(answer), "{name}: {:?} on {who}", commands[0]); }
            }
            other => panic!("{other}"),
        }
    }
}

#[test]
fn the_stage_scenarios_agree_with_git_on_both_machines_after_every_round() {
    let _serial = super::tests::serial();
    let fixture: Value = serde_json::from_str(include_str!("../../⚙️engine/🧪️tests/🧫️fixtures/📮️stage.json")).unwrap();
    for scenario in fixture["scenarios"].as_array().unwrap() { play(scenario); }
}
