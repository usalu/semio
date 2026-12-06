#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/🖥️terminal/🦀️.rs"]
mod terminal;

use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn publish(root: &Path) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let staging = root.join("pending.json");
    std::fs::write(&staging, json!({"state":"ready","ready":true,"updatedMs":now,"platform":"linux"}).to_string()).unwrap();
    std::fs::rename(staging, root.join("ready.json")).unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (binary, root, locale) = (Path::new(&args[0]), Path::new(&args[1]), &args[2]);
    let law: Value = serde_json::from_str(include_str!("dashboard-task-fleet-public.json")).unwrap();
    let labels = &law["locales"][locale];
    let label = |key| labels[key].as_str().unwrap();
    let setting = |key| law[key].as_str().unwrap();
    let deadline = Duration::from_secs(law["deadlineSeconds"].as_u64().unwrap());
    let tool = setting("tool");
    let store = root.join("s/v1/origins");
    let first = store.join(setting("origin"));
    let second = store.join(setting("secondOrigin"));
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    publish(&first);

    let mut term = terminal::Terminal::spawn(binary, &["--language", locale, "--root", &args[1]], root, &[], 32, 132);
    term.wait_for(label("newTask"), deadline).unwrap();
    term.leader("n");
    term.wait_for(label("commands"), deadline).unwrap();
    term.type_text(tool);
    term.wait_for(label("matched"), deadline).unwrap();
    term.send(terminal::ENTER);
    term.wait_for(label("start"), deadline).unwrap();
    let began = Instant::now();
    term.send(terminal::ENTER);
    term.wait_for(setting("started"), deadline).unwrap();
    let first_output_ms = began.elapsed().as_millis() as u64;
    term.leader("W");
    term.wait_until("fleet initial ready count", deadline, |screen|
        screen.contains(setting("origin")) && screen.contains(setting("secondOrigin")) && screen.contains(label("ready"))).unwrap();
    term.checkpoint("public-task-fleet-initial");
    let began = Instant::now();
    publish(&second);
    term.wait_for(label("updated"), deadline).unwrap();
    let fleet_update_ms = began.elapsed().as_millis() as u64;
    term.checkpoint("public-task-fleet-update");

    term.leader("h");
    let status = |screen: &str, name| screen.lines().any(|line| line.contains(tool) && line.contains(label(name)));
    term.wait_until("same public task still running", deadline, |screen| status(screen, "running")).unwrap();
    term.send(b"\x1b[F");
    term.wait_for(label("stop"), deadline).unwrap();
    let began = Instant::now();
    term.leader("c");
    term.wait_until("same public task reached terminal status", deadline, |screen| status(screen, "exited")).unwrap();
    let stop_ms = began.elapsed().as_millis() as u64;
    term.checkpoint("public-task-terminal");
    term.leader("d");
    assert_eq!(term.exit_code(deadline), Some(0));
    drop(term);

    let mut term = terminal::Terminal::spawn(binary, &["--language", locale, "--root", &args[1]], root, &[], 32, 132);
    term.wait_until("same public terminal status reattached", deadline, |screen| status(screen, "exited")).unwrap();
    term.leader("W");
    term.wait_for(label("updated"), deadline).unwrap();
    term.checkpoint("public-task-fleet-reattached");
    term.leader("d");
    assert_eq!(term.exit_code(deadline), Some(0));
    println!("{}", json!({"firstOutputMs":first_output_ms,"fleetUpdateMs":fleet_update_ms,"stopMs":stop_ms}));
}
