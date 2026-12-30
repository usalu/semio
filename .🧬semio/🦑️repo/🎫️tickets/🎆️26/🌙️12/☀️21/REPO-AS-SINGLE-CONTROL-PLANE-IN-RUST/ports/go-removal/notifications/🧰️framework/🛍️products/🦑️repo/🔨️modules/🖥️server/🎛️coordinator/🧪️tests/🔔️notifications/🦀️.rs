//! 🔔️ Contributor tracking and delivery against a local webhook: what arrives, and what is refused by name.

use super::*;
use std::net::TcpListener;
use std::time::Instant;

const CASES: &str = include_str!("../🧫️fixtures/🔔️notifications.json");
const SECRET: &str = "secret-token";

fn server(webhook: &str) -> (Server, PathBuf) {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-notify-{}", new_id()));
    let repository = Repository::open(dir.join("coordinator.events")).expect("open");
    (Server::new(Config { discord_webhook: webhook.to_string(), ..Config::default() }, repository), dir)
}

fn publish(server: &Server, kind: &str, payload: Value) {
    let body = serde_json::json!({ "kind": kind, "source": "repo-cli", "payload": payload }).to_string().into_bytes();
    assert_eq!(server.handle(&Request { method: "POST".to_string(), path: "/events".to_string(), body, ..Request::default() }).status, 200);
}

fn warnings(server: &Server) -> String {
    String::from_utf8(server.handle(&Request { method: "GET".to_string(), path: "/warnings".to_string(), ..Request::default() }).body).expect("text")
}

fn awaited(server: &Server, code: &str) -> String {
    let started = Instant::now();
    loop {
        let found = warnings(server);
        if found.contains(&format!("notification:{code}")) {
            return found;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "{code} never refused: {found}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn webhook(status: u16, count: usize) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
    let address = format!("http://{}/{SECRET}", listener.local_addr().expect("address"));
    let served = std::thread::spawn(move || {
        (0..count)
            .map(|_| {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut request = Vec::new();
                let mut chunk = [0; 1024];
                while !String::from_utf8_lossy(&request).ends_with("\"}") {
                    let read = stream.read(&mut chunk).expect("request");
                    assert!(read > 0);
                    request.extend_from_slice(&chunk[..read]);
                }
                write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").expect("answer");
                String::from_utf8_lossy(&request).into_owned()
            })
            .collect()
    });
    (address, served)
}

#[test]
fn each_event_tells_who_worked_on_what() {
    let cases: Value = serde_json::from_str(CASES).expect("cases");
    for case in cases["work"].as_array().expect("work") {
        let told = work_of(case["kind"].as_str().expect("kind"), &case["payload"]).map(|(author, item, id)| serde_json::json!([author, item, id]));
        assert_eq!(told.unwrap_or(Value::Null), case["work"], "{case}");
    }
}

#[test]
fn a_second_contributor_is_announced_and_a_checkpoint_releases_the_work() {
    let (address, served) = webhook(204, 3);
    let (server, dir) = server(&address);
    publish(&server, "todo.change.ended", serde_json::json!({ "id": "t-1", "author": "ada" }));
    publish(&server, "todo.change.ended", serde_json::json!({ "id": "t-1", "author": "bob" }));
    let sent = served.join().expect("served");
    assert!(sent[2].contains("bob → todo:t-1 (ada)"), "{sent:?}");
    assert_eq!(server.repository.project_contributors_on_item("todo", "t-1"), ["ada", "bob"]);
    server.repository.record_contributor_work("ada", "file", "a.rs").expect("work");
    publish(&server, "checkpoint.ended", serde_json::json!({ "author": "ada", "files_changed": ["a.rs"] }));
    assert!(server.repository.project_contributors_on_item("file", "a.rs").is_empty());
    server.repository.record_contributor_work("ada", "file", "a.rs").expect("work again");
    assert_eq!(server.repository.project_contributors_on_item("file", "a.rs"), ["ada"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_notification_that_cannot_be_sent_is_refused_by_name_without_the_address() {
    let gone = TcpListener::bind(("127.0.0.1", 0)).expect("port").local_addr().expect("address");
    let (refusing, served) = webhook(500, 1);
    let plain = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
    let not_secure = format!("https://{}/{SECRET}", plain.local_addr().expect("address"));
    std::thread::spawn(move || drop(plain.accept()));
    for (address, code) in [(String::new(), "notConfigured"), (format!("ftp://host/{SECRET}"), "unsupportedAddress"), (format!("http://{gone}/{SECRET}"), "unreachable"), (refusing, "rejected"), (not_secure, "insecure")] {
        let (server, dir) = server(&address);
        publish(&server, "todo.change.ended", serde_json::json!({ "id": "t-1", "author": "ada" }));
        let found = awaited(&server, code);
        assert!(!found.contains(SECRET), "{found}");
        assert!(!format!("{server:?}").contains(SECRET));
        std::fs::remove_dir_all(&dir).ok();
    }
    served.join().expect("served");
}
