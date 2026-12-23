//! ⏱️ Replays `🏠️workspace/🧫️fixtures/⏱️compile-cancellation-law.json` against the smallest staged
//! plugin component, in a process of its own, so its first preparation is genuinely cold.

use semio_framework_test_fixtures::fixture_text;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_repo_root, load_plugin_registry, resolve_plugin_wasm_path};
use semio_os_mcp_foundation::errors::GatewayErrorCode;
use semio_os_mcp_port::channel_port::{ActivationPhase, ActivationScope};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::compiled_components::{component_preparations_started, live_component_preparations, prepare_plugin_component};

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../🏠️workspace/🧪️tests/🧫️fixtures/⏱️compile-cancellation-law.json")).expect("compile-cancellation law fixture")
}

/// 🧩️ The smallest staged plugin component: the cheapest real preparation that still runs long enough
/// to be cancelled inside.
fn smallest_staged_component(repo_root: &Path) -> (String, Vec<u8>) {
    let registry = load_plugin_registry(repo_root).expect("generated plugin registry");
    let (plugin_id, path) = registry
        .iter()
        .filter_map(|entry| resolve_plugin_wasm_path(repo_root, entry).ok().map(|path| (entry.plugin_id.clone(), path)))
        .filter_map(|(plugin_id, path)| std::fs::metadata(&path).ok().map(|metadata| (metadata.len(), plugin_id, path)))
        .min_by_key(|(length, _, _)| *length)
        .map(|(_, plugin_id, path)| (plugin_id, path))
        .expect("at least one staged plugin component");
    (plugin_id, std::fs::read(path).expect("staged component bytes"))
}

/// 🧾️ One requester: whether it reached the preparation, when its cancel fired, when it was answered.
struct Requester {
    token: semio_framework_async::CancelToken,
    preparing: AtomicBool,
    cancelled_at: Mutex<Option<Instant>>,
    answered: Mutex<Option<(Result<(), GatewayErrorCode>, Instant)>>,
}

/// ⏳️ Whether `condition` holds within `limit`.
fn within(limit: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while !condition() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    true
}

#[test]
fn a_cancelled_compile_is_killed_when_its_last_requester_leaves_and_shared_by_the_rest() {
    let law = fixture();
    let ceiling = Duration::from_millis(law["cancelAnswerCeilingMs"].as_u64().unwrap());
    let repo_root = find_repo_root().expect("the preparation law needs the repo tree for a real component");
    let (plugin_id, bytes) = smallest_staged_component(&repo_root);
    eprintln!("preparation-law component `{plugin_id}`: {} bytes", bytes.len());
    let bytes = Arc::new(bytes);
    for row in law["cases"].as_array().unwrap() {
        let expected = row["expected"].as_str().unwrap();
        let cancelling: Vec<usize> = row["cancel"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as usize).collect();
        let requesters: Vec<Arc<Requester>> = (0..row["requesters"].as_u64().unwrap())
            .map(|_| Arc::new(Requester { token: semio_framework_async::CancelToken::root_now(), preparing: AtomicBool::new(false), cancelled_at: Mutex::new(None), answered: Mutex::new(None) }))
            .collect();
        let before = component_preparations_started();
        let threads: Vec<_> = requesters
            .iter()
            .map(|requester| {
                let requester = Arc::clone(requester);
                let bytes = Arc::clone(&bytes);
                let plugin_id = plugin_id.clone();
                std::thread::spawn(move || {
                    let observer = Arc::clone(&requester);
                    let scope = ActivationScope::new(requester.token.clone(), move |phase, _| {
                        if phase == ActivationPhase::CompilingComponent {
                            observer.preparing.store(true, Ordering::SeqCst);
                        }
                    });
                    let result = prepare_plugin_component(&plugin_id, &bytes, &scope).map_err(|error| error.code);
                    *requester.answered.lock().unwrap() = Some((result, Instant::now()));
                })
            })
            .collect();
        if expected != "WARM" {
            assert!(within(Duration::from_secs(120), || requesters.iter().all(|requester| requester.preparing.load(Ordering::SeqCst))), "{expected}: every requester hears the shared preparation");
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(live_component_preparations(), 1, "{expected}: one preparation is still running when the cancels land");
        }
        for index in &cancelling {
            *requesters[*index].cancelled_at.lock().unwrap() = Some(Instant::now());
            requesters[*index].token.cancel_now();
        }
        if expected == "ABORTED" {
            assert!(within(ceiling, || live_component_preparations() == 0), "{expected}: the preparation stops once its last requester left");
        }
        for thread in threads {
            thread.join().expect("requester thread");
        }
        let started = component_preparations_started() - before;
        for index in &cancelling {
            let (result, answered) = requesters[*index].answered.lock().unwrap().take().expect("answered");
            let waited = answered.duration_since(requesters[*index].cancelled_at.lock().unwrap().expect("cancel fired"));
            eprintln!("preparation-law {expected}: requester {index} cancelled, answered in {} µs", waited.as_micros());
            assert_eq!(result, Err(GatewayErrorCode::Cancelled), "{expected}: a cancelling requester answers CANCELLED");
            assert!(waited < ceiling, "{expected}: requester {index} was answered {waited:?} after its cancel");
        }
        let survivors: Vec<Result<(), GatewayErrorCode>> = (0..requesters.len()).filter(|index| !cancelling.contains(index)).map(|index| requesters[index].answered.lock().unwrap().take().expect("answered").0).collect();
        assert_eq!(live_component_preparations(), 0, "{expected}: no preparation outlives its requesters");
        assert!(survivors.iter().all(Result::is_ok), "{expected}: the remaining requesters receive the component: {survivors:?}");
        assert_eq!(started, u64::from(expected != "WARM"), "{expected}: concurrent requesters share one preparation and a prepared component needs none");
    }
}
