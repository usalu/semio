//! 🛑️ Exposes cooperative shutdown of a physically held native serve generation.

use super::{display_seconds, journal::{self, Phase, Record}, message, native_supervisor, print_json, result, version, POLICY};
use serde::Serialize;
use std::{fs, io, path::Path, time::{Duration, Instant}};

#[derive(Serialize)]
struct Pending<'a> {
    stop: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    record: Option<&'a Record>,
}

fn exit(kind: &str) -> i32 {
    POLICY["exit"][kind].as_i64().expect("serve exit policy") as i32
}

fn pending(record: Option<&Record>, stop: &'static str, seconds: f64, name: &str, json: bool, language: &str) -> io::Result<i32> {
    if json { print_json(&Pending { stop, record })?; }
    else {
        let choice = format!("stop.{stop}");
        result(&message(language, &choice, &[("name", name), ("seconds", &display_seconds(seconds))]))?;
    }
    Ok(exit(if stop == "timeout" { "timeout" } else { "failed" }))
}

pub(super) fn try_run(directory: &Path, name: &str, seconds: f64, json: bool, language: &str) -> Option<io::Result<i32>> {
    let record = journal::read(directory, 0, |_| true);
    if let Some(record) = record.as_ref().filter(|record| record.exited() && matches!(record.phase(), Phase::Stopped | Phase::Failed)) {
        return Some((|| {
            if json { print_json(record)?; }
            else { result(&message(language, "stop.already", &[("name", name), ("phase", super::phase_name(record.phase()))]))?; }
            Ok(exit("ready"))
        })());
    }
    let marker = directory.join(super::policy_text("stopCustodyFile"));
    if let Err(error) = fs::symlink_metadata(marker) {
        if error.kind() == io::ErrorKind::NotFound {
            if record.is_none() && !directory.exists() { return Some(super::unknown(name, language)); }
            return None;
        }
    }
    Some((|| {
        let Some(cancelled) = version::observe_cancellation() else {
            return pending(record.as_ref(), "unproven", seconds, name, json, language);
        };
        let start = Instant::now();
        let held = match native_supervisor::request_stop(directory, &cancelled) {
            Ok(held) => held,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(exit("interrupted")),
            Err(_) => return pending(record.as_ref(), "unproven", seconds, name, json, language),
        };
        let poll = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve poll interval"));
        let mut current = record;
        loop {
            if cancelled() { return Ok(exit("interrupted")); }
            current = match held() {
                Ok(record) => Some(record),
                Err(_) => return pending(current.as_ref(), "unproven", seconds, name, json, language),
            };
            let record = current.as_ref().expect("held serve record");
            match record.phase() {
                Phase::Stopped | Phase::Failed if record.exited() => {
                    if json { print_json(record)?; }
                    else { result(&message(language, "stop.done", &[("name", name)]))?; }
                    return Ok(exit("ready"));
                }
                _ => {}
            }
            let remaining = seconds - start.elapsed().as_secs_f64();
            if remaining <= 0.0 {
                return pending(Some(record), "timeout", seconds, name, json, language);
            }
            std::thread::sleep(Duration::from_secs_f64(remaining.min(poll.as_secs_f64())));
        }
    })())
}
