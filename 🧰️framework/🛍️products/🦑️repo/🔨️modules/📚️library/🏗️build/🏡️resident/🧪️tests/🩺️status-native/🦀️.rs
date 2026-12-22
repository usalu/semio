//! 🧪️ Checks the native graph host status route, machine roots and bounded frame transport.

use super::*;
use std::io::BufReader;

const CASES: &str = include_str!("🔣️.json");

#[test]
fn native_status_matches_neutral_route_and_endpoint_vectors() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for row in cases["arguments"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        let found = match arguments(&args) { Some(true) => "json", Some(false) => "text", None => "owner" };
        assert_eq!(found, row["route"]);
    }
    let platform = if cfg!(windows) { "windows" } else { "posix" };
    for row in cases["endpoints"].as_array().unwrap().iter().filter(|row| row["platform"] == platform) {
        let declaration = row["declared"].as_str().unwrap();
        let env = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| declaration.to_owned());
        let runtime = identity::runtime(cases["implementation"].as_str().unwrap(), Path::new(row["root"].as_str().unwrap()), &env).unwrap();
        assert!(runtime.endpoint.to_string_lossy().contains(row["tag"].as_str().unwrap()), "{row}");
    }
}

#[test]
fn status_reader_accepts_only_complete_bounded_status_frames() {
    let interrupt = Interrupt::listen().unwrap();
    let cutoff = || Instant::now() + Duration::from_secs(2);
    let input = br#"{"t":"welcome"}
{"t":"service-status","id":9}
{"t":"service-status","id":1,"pid":1235}
"#;
    let reply = read_reply(BufReader::with_capacity(2, input.as_slice()), cutoff(), &interrupt, StatusReply::MatchingRequest).unwrap().unwrap();
    assert_eq!(reply["pid"], 1235);
    let first = read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt, StatusReply::First).unwrap().unwrap();
    assert_eq!(first["id"], 9);
    assert!(read_reply(BufReader::new(b"[]\n".as_slice()), cutoff(), &interrupt, StatusReply::First).unwrap().is_none());
    let input = br#"{"t":"service-status","id":1}"#;
    assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt, StatusReply::MatchingRequest).unwrap().is_none());
    let input = vec![b' '; host_policy()["maximumFrameBytes"].as_u64().unwrap() as usize + 1];
    assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt, StatusReply::MatchingRequest).unwrap().is_none());
    assert_eq!(read_reply(BufReader::new(b"".as_slice()), Instant::now(), &interrupt, StatusReply::MatchingRequest).unwrap_err().kind(), io::ErrorKind::TimedOut);
}

#[test]
fn missing_host_status_keeps_machine_output_structured() {
    let expected: Value = serde_json::from_str(include_str!("missing.json")).unwrap();
    let revision = expected["implementation"].as_str().unwrap();
    assert_eq!(unavailable(revision, &[]), expected);
    let sibling = json!({"pid":42,"implementation":"other","busy":3,"stopping":false,"endpoint":"unpublished"});
    let result = unavailable(revision, &[sibling]);
    assert_eq!(result["otherServices"], json!([{"pid":42,"implementation":"other","busy":3,"stopping":false}]));
    for flag in ["--json", "--output=json"] {
        assert_eq!(arguments(&["service","host","status",flag].map(str::to_owned)),Some(true));
    }
}
