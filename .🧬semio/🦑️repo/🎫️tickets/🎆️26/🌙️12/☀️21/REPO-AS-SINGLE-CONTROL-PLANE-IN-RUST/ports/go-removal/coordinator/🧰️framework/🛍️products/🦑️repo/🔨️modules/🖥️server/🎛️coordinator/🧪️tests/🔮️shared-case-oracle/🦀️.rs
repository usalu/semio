//! 🔮️ The coordinator against the answers its Python oracle recorded for the appended log and the routes.

use super::*;

const EXPECTED: &str = include_str!("../🧫️fixtures/🔮️expected.json");
const VECTORS: &str = include_str!("../🧫️fixtures/📜️append-vectors.json");
const REQUESTS: &str = include_str!("../🧫️fixtures/🌐️http-route-contract/🌐️requests.json");

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("fixture")
}

fn input(value: &Value) -> EventInput {
    let text = |key: &str| value[key].as_str().expect("member").to_string();
    EventInput { stream: text("stream"), id: text("id"), generation: value["generation"].as_u64().expect("generation"), kind: text("type"), payload: value["payload"].clone() }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

#[test]
fn the_appended_log_is_the_oracles() {
    let dir = scratch("oracle-append");
    let store = EventStore::open(dir.join("coordinator.events"), StoreLimits::default()).expect("open");
    let inputs: Vec<EventInput> = parsed(VECTORS)["inputs"].as_array().expect("inputs").iter().map(input).collect();
    store.append(0, &inputs).expect("append");
    assert_eq!(std::fs::read_to_string(store.path()).expect("read"), parsed(EXPECTED)["append"]["log"].as_str().expect("log"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn every_route_answers_the_status_the_oracle_says() {
    let dir = scratch("oracle-routes");
    let server = Server::new(Config::default(), Repository::open(dir.join("routes.events")).expect("open"));
    let expected = parsed(EXPECTED);
    let requests = parsed(REQUESTS);
    for (request, answer) in requests["requests"].as_array().expect("requests").iter().zip(expected["routes"].as_array().expect("routes")) {
        let (path, query) = request["path"].as_str().expect("path").split_once('?').unwrap_or((request["path"].as_str().expect("path"), ""));
        let query = query.split('&').filter_map(|pair| pair.split_once('=')).map(|(key, value)| (key.to_string(), value.to_string())).collect();
        let body = request.get("body").map(|body| body.to_string().into_bytes()).unwrap_or_default();
        let response = server.handle(&Request { method: request["method"].as_str().expect("method").to_string(), path: path.to_string(), query, body, ..Request::default() });
        assert_eq!(u64::from(response.status), answer["status"].as_u64().expect("status"), "{}", answer["name"]);
    }
    std::fs::remove_dir_all(&dir).ok();
}
