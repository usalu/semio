//! ⚖️ The shared refresh cases against the native refresh, on a scratch checkout, a scratch store and a server on this machine.
use super::*;
use std::io::Read;
use std::net::TcpListener;

fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let port = listener.local_addr().expect("address").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let _ = stream.read(&mut [0u8; 2048]);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    port
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value { Value::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()) }

fn changed(value: &Value, key: &str, next: Value) -> Value {
    let mut fields = value.as_object().expect("object").clone();
    fields.insert(key.to_owned(), next);
    Value::Object(fields)
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
    std::fs::write(path, text).expect("file");
}

#[test]
fn a_refresh_ends_as_the_shared_cases_say() {
    let fixture = parse(include_bytes!("🔣️cases.json")).expect("cases");
    let up = serve();
    let down = TcpListener::bind("127.0.0.1:0").expect("listener").local_addr().expect("address").port();
    for (index, case) in fixture["cases"].as_array().expect("cases").iter().enumerate() {
        let name = case["name"].as_str().expect("name");
        let root = std::env::temp_dir().join(format!("fleet-facts-{}-{index}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let port = if case["server"].as_str() == Some("up") { up } else { down };
        let endpoint = format!("http://127.0.0.1:{port}");
        let now = now_milliseconds();
        let facts = |generation: u64| {
            let publisher = changed(&fixture["facts"]["publisher"], "port", u64::from(port).into());
            changed(&changed(&fixture["facts"], "publisher", publisher), "generation", generation.into())
        };
        let store = root.join("store");
        write(&root.join(".cache/f/machine.json"), &json::to_string(&object([("storeRoot", store.to_string_lossy().into_owned().into())])));
        write(&root.join(".cache/f/last-good.json"), &json::to_string(&object([("lab-server/cache", endpoint.clone().into())])));
        std::fs::create_dir_all(store.join("v1/fleet")).expect("store");
        if let Some(ago) = case["local"]["checkedAgoMs"].as_u64() {
            write(&root.join(".cache/f/cache-facts.json"), &json::to_string(&object([
                ("version", 1u64.into()), ("fetchedAtMs", (now - ago).into()), ("checkedAtMs", (now - ago).into()), ("selectedEndpoint", endpoint.clone().into()),
                ("candidates", Value::Array(vec![endpoint.clone().into()])), ("selectedExecution", Value::Null), ("facts", facts(case["local"]["generation"].as_u64().expect("generation"))),
            ])));
        }
        if case["store"].as_str() == Some("invalid") { write(&store.join("v1/fleet/cache.json"), "{\"version\":2}"); }
        if let Some(generation) = case["store"].as_u64() { write(&store.join("v1/fleet/cache.json"), &json::to_string(&facts(generation))); }
        let request = Request { root: root.clone(), environment: Arc::new(BTreeMap::from([("SEMIO_FLEET_DISCOVERY".to_owned(), "off".to_owned())])), force: case["force"].as_bool() == Some(true) };
        let outcome = refresh(&request, &|| false);
        let copy = outcome.copy.as_ref();
        let expected = &case["expect"];
        assert_eq!(Some(outcome.state.name()), expected["state"].as_str(), "{name}: {:?}", outcome.fault);
        assert_eq!(copy.map(LocalCopy::generation), expected["generation"].as_u64(), "{name}");
        assert_eq!(copy.and_then(LocalCopy::selected_endpoint) == Some(endpoint.as_str()), expected["selected"].as_bool() == Some(true), "{name}");
        assert_eq!(copy.map_or(0, |copy| copy.value()["candidates"].as_array().map_or(0, Vec::len)) as u64, expected["candidates"].as_u64().unwrap_or(0), "{name}");
        let fetched = copy.map(|copy| if copy.value()["fetchedAtMs"].as_u64().is_some_and(|at| at >= now) { "now" } else { "kept" });
        assert_eq!(fetched, expected["fetched"].as_str(), "{name}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn a_waiting_caller_is_answered_within_its_bound_or_when_it_cancels() {
    let root = std::env::temp_dir().join(format!("fleet-facts-bound-{}", std::process::id()));
    let request = Request { root, environment: Arc::default(), force: true };
    assert_eq!(refresh_within(request.clone(), Duration::from_secs(5), &|| false).fault, Some(Fault::NoStoreRoot));
    assert_eq!(refresh_within(request, Duration::from_secs(5), &|| true).fault, Some(Fault::Cancelled));
}
