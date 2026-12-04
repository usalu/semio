//! 🧪️ Negotiates, refreshes and refuses roots against the shared JSON-RPC frames.
use super::*;

fn bind() -> ClientRoots {
    ClientRoots::new(|uris| uris.first().and_then(|uri| uri.strip_prefix("file://"))
        .map(PathBuf::from).ok_or_else(|| "no repository".into()))
}

fn exchange() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/root-exchange.json")).unwrap()
}

#[test]
fn roots_pin_a_selection_and_ignore_stale_responses() {
    let roots = bind();
    let context = Context::default();
    let wire = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&wire);
    let sink: Sink = Arc::new(move |payload| {
        output.lock().unwrap().push(serde_json::from_slice::<Value>(payload).unwrap());
        Ok(())
    });
    let fixture = exchange();
    assert!(!roots.request(&sink, false, || {}).unwrap());
    roots.initialized(true);
    assert!(roots.request(&sink, false, || {}).unwrap());
    assert_eq!(wire.lock().unwrap()[0], fixture["request"]);
    assert!(!roots.request(&sink, false, || {}).unwrap());
    assert!(!roots.receive(fixture["ordinary"].to_string().as_bytes(), 32));
    assert!(roots.receive(fixture["selected"].to_string().as_bytes(), 32));
    assert_eq!(roots.root(&context).unwrap(), PathBuf::from("/workspace-a"));
    let mut revoked = false;
    assert!(roots.request(&sink, true, || { revoked = true; }).unwrap());
    assert!(revoked);
    assert!(roots.receive(fixture["stale"].to_string().as_bytes(), 32));
    assert!(roots.receive(fixture["changed"].to_string().as_bytes(), 32));
    assert_eq!(roots.root(&context).unwrap_err().message, ROOT_CHANGED);
    assert!(roots.request(&sink, true, || {}).unwrap());
    assert!(roots.receive(fixture["restored"].to_string().as_bytes(), 32));
    assert_eq!(roots.root(&context).unwrap(), PathBuf::from("/workspace-a"));
}

#[test]
fn missing_capability_refusal_and_eof_never_open_a_workspace() {
    let context = Context::default();
    let sink: Sink = Arc::new(|_| Ok(()));
    let roots = bind();
    roots.initialized(false);
    assert!(!roots.request(&sink, false, || {}).unwrap());
    assert_eq!(roots.root(&context).unwrap_err().message, NO_ROOTS);
    let roots = bind();
    roots.initialized(true);
    assert!(roots.request(&sink, false, || {}).unwrap());
    assert!(roots.receive(exchange()["unavailable"].to_string().as_bytes(), 32));
    assert_eq!(roots.root(&context).unwrap_err().message, INVALID_REPLY);
    assert!(roots.request(&sink, true, || {}).unwrap());
    if let Binding::Pending { expires, .. } = &mut roots.lock().binding {
        *expires = Instant::now();
    }
    assert_eq!(roots.root(&context).unwrap_err().message, TIMED_OUT);
    roots.close();
    assert_eq!(roots.root(&context).unwrap_err().message, INVALID_REPLY);
}
