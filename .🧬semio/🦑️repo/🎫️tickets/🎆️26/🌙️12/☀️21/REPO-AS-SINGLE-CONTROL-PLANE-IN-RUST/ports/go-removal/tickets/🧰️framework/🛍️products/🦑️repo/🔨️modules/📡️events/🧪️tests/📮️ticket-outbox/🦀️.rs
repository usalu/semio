//! 📮️ The ticket outbox against its cases and against a coordinator that is away, refuses and takes.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;

const CASES: &str = include_str!("../🧫️fixtures/📮️ticket-outbox.json");

fn cases() -> serde_json::Value {
    serde_json::from_str(CASES).expect("cases")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-outbox-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

fn coordinator(statuses: Vec<u16>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
    let address = format!("http://{}", listener.local_addr().expect("address"));
    let served = std::thread::spawn(move || {
        statuses
            .into_iter()
            .map(|status| {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut request = Vec::new();
                let mut chunk = [0; 1024];
                while !String::from_utf8_lossy(&request).ends_with('}') {
                    let read = stream.read(&mut chunk).expect("request");
                    assert!(read > 0);
                    request.extend_from_slice(&chunk[..read]);
                }
                write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").expect("answer");
                String::from_utf8_lossy(&request).lines().next().unwrap_or_default().to_string()
            })
            .collect()
    });
    (address, served)
}

#[test]
fn each_lifecycle_event_stands_for_its_request() {
    for case in cases()["commands"].as_array().expect("commands") {
        let request = ticket_request(case["kind"].as_str().expect("kind"), &case["payload"]);
        match case["path"].as_str() {
            Some(path) => assert_eq!(request, Some((path, case["body"].clone()))),
            None => assert_eq!(request, None),
        }
    }
    for answer in cases()["answers"].as_array().expect("answers") {
        assert_eq!(is_kept(answer["status"].as_u64().expect("status") as u16), answer["kept"].as_bool().expect("kept"), "{answer}");
    }
}

#[test]
fn commands_wait_for_a_coordinator_and_arrive_in_order() {
    let folder = scratch("order");
    queue(&folder, "/ticket/open", &serde_json::json!({ "ticket_id": "T-1" })).expect("open");
    queue(&folder, "/ticket/close", &serde_json::json!({ "ticket_id": "T-1" })).expect("close");
    let away = TcpListener::bind(("127.0.0.1", 0)).expect("port").local_addr().expect("address");
    assert_eq!(flush(&folder, &format!("http://{away}")), 2);
    let (refusing, served) = coordinator(vec![500]);
    assert_eq!(flush(&folder, &refusing), 2);
    served.join().expect("served");
    let (taking, served) = coordinator(vec![200, 404]);
    assert_eq!(flush(&folder, &taking), 0);
    assert_eq!(served.join().expect("served"), ["POST /ticket/open HTTP/1.1", "POST /ticket/close HTTP/1.1"]);
    let refused = std::fs::read_dir(folder.join("refused")).expect("set aside").flatten().map(|entry| std::fs::read_to_string(entry.path()).expect("command")).collect::<Vec<_>>();
    assert_eq!(refused.len(), 1);
    assert!(refused[0].contains("/ticket/close"), "{refused:?}");
    std::fs::remove_dir_all(&folder).ok();
}
