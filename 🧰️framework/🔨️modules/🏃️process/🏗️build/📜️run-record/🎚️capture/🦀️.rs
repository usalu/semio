//! 🎚️ Projects observed run stream custody into the ordinary record.

use serde_json::{json, Value};
#[cfg(unix)]
use std::os::fd::AsRawFd as Pipe;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle as Pipe;

#[derive(Clone, Copy)]
pub(super) enum Loss { Limit, Write }

impl Loss {
    fn reason(self) -> &'static str {
        match self { Self::Limit => "limit", Self::Write => "write-error" }
    }
}

pub(super) fn stream(route: &str, end: Option<&str>, loss: Option<Loss>) -> Value {
    let (completeness, reason) = match (route, end, loss) {
        ("inherited", _, _) => ("partial", Some("inherited")),
        ("process-writer", _, _) => ("partial", Some("child-bypass")),
        ("supervisor-pipe", _, Some(loss)) => ("partial", Some(loss.reason())),
        ("supervisor-pipe", Some("eof"), _) => ("complete", None),
        ("supervisor-pipe", Some("relay-error"), _) => ("partial", end),
        ("supervisor-pipe", Some(_), _) => ("unknown", end),
        ("supervisor-pipe", None, _) => ("pending", None),
        _ => ("unknown", None),
    };
    let mut row = json!({"route": route, "completeness": completeness});
    if let Some(reason) = reason { row["reason"] = json!(reason); }
    row
}

pub(super) fn settle_pending(record: &mut Value, reason: &str) {
    if let Some(capture) = record.get_mut("capture") {
        for name in ["stdout", "stderr"] {
            if capture[name]["completeness"] == "pending" {
                capture[name] = stream("supervisor-pipe", Some(reason), None);
            }
        }
    }
}

pub(super) fn relay(
    pipe: impl Pipe + std::io::Read, sink: impl std::io::Write,
    exited: &std::sync::atomic::AtomicBool, mut copy: impl FnMut(&[u8]) -> Option<Loss>,
) -> (&'static str, Option<Loss>) {
    use super::tee::RelayEnd;
    let mut loss = None;
    let end = match super::tee::relay_end(pipe, sink, exited, |bytes| { loss = loss.or(copy(bytes)); }) {
        Ok(RelayEnd::Eof) => "eof",
        Ok(RelayEnd::OwnerExit) => "drain-boundary",
        Err(_) => "relay-error",
    };
    (end, loss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_capture_observations_follow_the_neutral_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/capture.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            for name in ["stdout", "stderr"] {
                let input = &case[name];
                let loss = input["loss"].as_str().map(|value| match value {
                    "limit" => Loss::Limit,
                    "write-error" => Loss::Write,
                    other => panic!("unexpected loss {other}"),
                });
                assert_eq!(
                    stream(input["route"].as_str().unwrap(), input["end"].as_str(), loss),
                    case["expected"][name], "{} {name}", case["name"]
                );
            }
        }
    }
}
