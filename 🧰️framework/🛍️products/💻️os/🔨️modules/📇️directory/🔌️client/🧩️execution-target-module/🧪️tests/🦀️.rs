use super::*;

fn run<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    loop { if let std::task::Poll::Ready(result) = future.as_mut().poll(&mut context) { return result; } }
}

#[test]
fn exact_staging_rejects_tampering_and_reuses_verified_content() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let field = |key: &str| fixture[key].as_str().unwrap();
    let root = std::env::temp_dir().join(format!("semio-roster-stage-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let store = ExecutionTargetModuleStore::new(&root);
    let cancel = semio_framework_async::CancelToken::root_now();
    let component = field("component").as_bytes();
    let descriptor = field("descriptor").as_bytes();
    let component_sha = field("componentSha256");
    let descriptor_sha = field("descriptorSha256");
    assert!(run(store.admit_exact_files(&cancel, component_sha, b"tampered", descriptor_sha, descriptor, |_| {})).is_err());
    assert!(run(store.admit_exact_files(&cancel, component_sha, component, descriptor_sha, b"tampered", |_| {})).is_err());
    assert!(!root.exists());
    let files = run(store.admit_exact_files(&cancel, component_sha, component, descriptor_sha, descriptor, |_| {})).unwrap();
    assert_eq!(std::fs::read(&files.component).unwrap(), component);
    assert_eq!(std::fs::read(&files.descriptor).unwrap(), descriptor);
    assert_eq!(run(store.admit_exact_files(&cancel, component_sha, component, descriptor_sha, descriptor, |_| {})).unwrap(), files);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn cancellation_stops_chunked_work_before_publication() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let component = fixture["component"].as_str().unwrap().repeat(fixture["componentRepeat"].as_u64().unwrap() as usize);
    let component_sha = fixture["repeatedComponentSha256"].as_str().unwrap();
    let descriptor = fixture["descriptor"].as_str().unwrap().as_bytes();
    let descriptor_sha = fixture["descriptorSha256"].as_str().unwrap();
    for case in fixture["cancellation"].as_array().unwrap() {
        let phase = case["phase"].as_str().unwrap();
        let after = case["after"].as_u64().unwrap();
        let root = std::env::temp_dir().join(format!("semio-roster-cancel-{}-{}-{phase}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let store = ExecutionTargetModuleStore::new(&root);
        let cancel = semio_framework_async::CancelToken::root_now();
        let mut events = Vec::new();
        let result = run(store.admit_exact_files(&cancel, component_sha, component.as_bytes(), descriptor_sha, descriptor, |step| {
            events.push(step);
            match step {
                ExactFileProgress::Verifying { completed, .. } if phase == "verify" && completed >= after => cancel.cancel_now(),
                ExactFileProgress::Writing { completed, .. } if phase == "write" && completed >= after => cancel.cancel_now(),
                _ => {}
            }
        }));
        assert_eq!(result.is_ok(), case["publication"].as_bool().unwrap(), "{phase}");
        assert_eq!(store.component_path(component_sha).exists(), case["publication"].as_bool().unwrap(), "{phase}");
        assert!(!events.is_empty(), "{phase} observes progress");
        if phase == "none" { assert!(events.len() > 2, "successful work reports multiple chunks"); }
        if !case["publication"].as_bool().unwrap() && root.exists() {
            for directory in std::fs::read_dir(&root).unwrap().flatten() {
                assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0, "{phase} leaves no staged file");
            }
        }
        if root.exists() { std::fs::remove_dir_all(root).unwrap(); }
    }
}
