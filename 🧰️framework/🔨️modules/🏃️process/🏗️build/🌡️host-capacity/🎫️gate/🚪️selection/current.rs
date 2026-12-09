//! 🔁️ A waiter decides with the decision code that is current: it keeps the code it loaded while the version on disk is the one it loaded (or cannot be read) and otherwise asks a fresh process that loads the code on disk now, with the whole queue as data, so it keeps its place and age. Twin of `hostDecisionStanceV1` and `evaluateCurrentHostCapacityV1` of the TypeScript gate; both are compared with the vectors of the Python oracle.
//! @see ../../🧪️tests/🔁️current-decision/🐍️oracle/🐍️.py

use serde_json::{json, Value};
use std::{io::{Read, Write}, path::Path, process::{Command, Stdio}, time::{Duration, Instant}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance { Keep, Fresh }

/// 🔁️ Whether the loaded code keeps deciding (`Keep`) or a fresh process does (`Fresh`).
pub fn stance(loaded: &str, current: Option<&str>) -> Stance {
    match current { Some(version) if version != loaded => Stance::Fresh, _ => Stance::Keep }
}

/// 🔁️ The current decision code: the version this process loaded, the version on disk now, and the fresh evaluation of the code on disk (`None` when it cannot answer).
pub struct Current {
    pub loaded: String,
    pub version: Box<dyn Fn() -> Option<String> + Send + Sync>,
    pub fresh: Box<dyn Fn(&Value) -> Option<Value> + Send + Sync>,
}

/// 🔁️ The inputs of one evaluation as data: the policy, the host sample, the ledger, the queue with the arrival time of every waiter and the clock.
pub fn inputs(policy: &Value, host: &Value, ledger: &[Value], waiters: &[Value], now: f64) -> Value {
    json!({"policy": policy, "host": host, "ledger": ledger, "waiters": waiters, "nowMs": now})
}

/// 🔁️ Evaluates with the current code: `local` while its version is the one on disk, otherwise the fresh process, and `local` again when the fresh process cannot answer (never worse than before).
pub fn evaluate(current: Option<&Current>, input: &dyn Fn() -> Value, local: &dyn Fn() -> Option<Value>) -> Option<Value> {
    let Some(current) = current else { return local() };
    if stance(&current.loaded, (current.version)().as_deref()) == Stance::Keep { return local(); }
    (current.fresh)(&input()).or_else(local)
}

/// 🔁️ A fresh process: `program args…` receives the inputs as JSON on its standard input and answers `{"evaluation": …}` on its standard output within `limit`; every failure answers `None`.
pub fn process(program: &Path, args: &[String], limit: Duration) -> Box<dyn Fn(&Value) -> Option<Value> + Send + Sync> {
    let (program, args) = (program.to_path_buf(), args.to_vec());
    Box::new(move |input| {
        let mut child = Command::new(&program).args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let mut stdin = child.stdin.take()?;
        let body = serde_json::to_vec(input).ok()?;
        let writer = std::thread::spawn(move || { let _ = stdin.write_all(&body); });
        let mut stdout = child.stdout.take()?;
        let reader = std::thread::spawn(move || { let mut text = String::new(); let _ = stdout.read_to_string(&mut text); text });
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().ok()? { break status; }
            if started.elapsed() >= limit { let _ = child.kill(); let _ = child.wait(); return None; }
            std::thread::sleep(Duration::from_millis(2));
        };
        let _ = writer.join();
        let text = reader.join().ok()?;
        if !status.success() { return None; }
        serde_json::from_str::<Value>(&text).ok()?.get("evaluation").cloned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex};

    fn vectors() -> Value { serde_json::from_str(include_str!("../../🧪️tests/🔁️current-decision/🧫️fixtures/🔣️.json")).expect("current decision vectors") }

    #[test]
    fn the_stance_equals_the_python_oracle_on_every_pair_of_versions() {
        let document = vectors();
        let rows = document["stances"].as_array().unwrap();
        assert_eq!(rows.len(), 30);
        for row in rows {
            let expected = if row["expect"] == "fresh" { Stance::Fresh } else { Stance::Keep };
            assert_eq!(stance(row["loaded"].as_str().unwrap(), row["current"].as_str()), expected, "{row}");
        }
    }

    fn waiters() -> Vec<Value> { vec![json!({"request": {"id": "first"}, "arrivedAtMs": 1000}), json!({"request": {"id": "mine"}, "arrivedAtMs": 2000})] }

    #[test]
    fn a_waiter_whose_decision_code_changes_mid_wait_adopts_the_new_verdict_at_its_next_poll_for_the_same_place_and_age() {
        let disk = Arc::new(Mutex::new("v1".to_string()));
        let asked = Arc::new(AtomicUsize::new(0));
        let seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(vec![]));
        let current = {
            let (disk, asked, seen) = (disk.clone(), asked.clone(), seen.clone());
            Current { loaded: "v1".into(), version: Box::new(move || Some(disk.lock().unwrap().clone())), fresh: Box::new(move |input| {
                asked.fetch_add(1, Ordering::SeqCst);
                seen.lock().unwrap().push(input["waiters"].clone());
                Some(json!({"decisions": input["waiters"].as_array().unwrap().iter().map(|row| json!({"id": row["request"]["id"], "verdict": "admit", "reservedMegabytes": row["arrivedAtMs"]})).collect::<Vec<_>>()}))
            }) }
        };
        let queue = waiters();
        let input = || inputs(&json!({}), &json!({}), &[], &queue, 5000.0);
        let stale = || Some(json!({"decisions": [{"id": "first", "verdict": "wait"}, {"id": "mine", "verdict": "wait"}]}));
        let first = evaluate(Some(&current), &input, &stale).unwrap();
        assert_eq!(first["decisions"][1]["verdict"], "wait");
        assert_eq!(asked.load(Ordering::SeqCst), 0);
        *disk.lock().unwrap() = "v2".into();
        let second = evaluate(Some(&current), &input, &stale).unwrap();
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        assert_eq!(second["decisions"][1]["verdict"], "admit");
        assert_eq!(second["decisions"][0]["reservedMegabytes"], 1000);
        assert_eq!(second["decisions"][1]["reservedMegabytes"], 2000);
        assert_eq!(seen.lock().unwrap()[0], json!(queue));
    }

    #[test]
    fn a_fresh_process_that_cannot_answer_leaves_the_waiter_with_its_own_verdict_and_no_current_code_means_local() {
        let broken = Current { loaded: "v1".into(), version: Box::new(|| Some("v2".into())), fresh: Box::new(|_| None) };
        let local = || Some(json!({"decisions": []}));
        assert_eq!(evaluate(Some(&broken), &|| json!({}), &local), local());
        assert_eq!(evaluate(None, &|| unreachable!(), &local), local());
        let unreadable = Current { loaded: "v1".into(), version: Box::new(|| None), fresh: Box::new(|_| panic!("never asked")) };
        assert_eq!(evaluate(Some(&unreadable), &|| json!({}), &local), local());
    }

    #[cfg(unix)]
    #[test]
    fn the_fresh_process_receives_the_queue_on_its_standard_input_and_a_failure_or_a_timeout_answers_nothing() {
        let script = r#"python3 -c 'import json,sys;d=json.load(sys.stdin);print(json.dumps({"evaluation":{"seen":d["waiters"]}}))'"#;
        let fresh = process(Path::new("/bin/sh"), &["-c".into(), script.into()], Duration::from_secs(20));
        let queue = waiters();
        let answer = fresh(&inputs(&json!({}), &json!({}), &[], &queue, 1.0)).expect("the process answers");
        assert_eq!(answer["seen"], json!(queue));
        assert!(process(Path::new("/bin/sh"), &["-c".into(), "exit 3".into()], Duration::from_secs(5))(&json!({})).is_none());
        assert!(process(Path::new("/bin/sh"), &["-c".into(), "sleep 5".into()], Duration::from_millis(50))(&json!({})).is_none());
        assert!(process(Path::new("/nonexistent/program"), &[], Duration::from_secs(1))(&json!({})).is_none());
    }
}
