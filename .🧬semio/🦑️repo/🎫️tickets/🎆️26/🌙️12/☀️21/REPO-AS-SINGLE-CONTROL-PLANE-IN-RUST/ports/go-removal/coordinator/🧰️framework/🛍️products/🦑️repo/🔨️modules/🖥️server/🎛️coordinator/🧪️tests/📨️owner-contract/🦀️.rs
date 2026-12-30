//! 📨️ The coordinator's records and requests against its owner schema and the owner's accepted values.

use super::*;

const SCHEMA: &str = include_str!("../../🧬️schema/🔣️.json");
const CASES: &str = include_str!("../🧫️fixtures/📨️rest-cases.json");

#[test]
fn every_record_writes_only_declared_members_and_every_required_one() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    for (export, record) in [("Ticket", Ticket::default().to_value()), ("Warning", Warning::default().to_value())] {
        let declared = schema["$defs"][export]["properties"].as_object().expect("properties");
        let written = record.as_object().expect("record");
        assert!(written.keys().all(|key| declared.contains_key(key)), "{export}: {written:?}");
        for required in schema["$defs"][export]["required"].as_array().into_iter().flatten() {
            assert!(written.contains_key(required.as_str().expect("name")), "{export} lacks {required}");
        }
    }
}

#[test]
fn every_accepted_owner_request_is_read_by_its_route() {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-contract-{}", new_id()));
    let server = Server::new(Config::default(), Repository::open(dir.join("contract.events")).expect("open"));
    let cases: Value = serde_json::from_str(CASES).expect("cases");
    let mut read = 0;
    for case in cases["accepted"].as_array().expect("accepted") {
        let path = match case["export"].as_str() {
            Some("TicketOpenRequest") => "/ticket/open",
            Some("TicketCloseRequest") => "/ticket/close",
            Some("TicketReopenRequest") => "/ticket/reopen",
            Some("EventPublishRequest") => "/events",
            _ => continue,
        };
        let status = server.handle(&Request { method: "POST".to_string(), path: path.to_string(), body: case["value"].to_string().into_bytes(), ..Request::default() }).status;
        assert!(status == 200 || status == 404, "{path} answered {status} to {}", case["value"]);
        read += 1;
    }
    assert!(read > 0);
    std::fs::remove_dir_all(&dir).ok();
}
