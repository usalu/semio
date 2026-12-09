use super::*;

fn host(pairs: &[(&str, &str)], live: &Path) -> Host { Host { env: pairs.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())).collect(), cwd: live.to_path_buf(), source: live.to_path_buf(), temporary: std::env::temp_dir() } }

fn checkout(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-capability-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join(".cache/b/h64-negative")).unwrap();
    std::fs::create_dir_all(path.join(".git")).unwrap();
    std::fs::canonicalize(path).unwrap()
}

#[test]
fn a_test_runner_is_recognised_from_its_environment_only() {
    let at = Path::new("/");
    for pairs in [&[("NODE_ENV", "test")][..], &[("SEMIO_TEST_SANDBOX", "/x")], &[("SEMIO_ISOLATED_BUILD_TEST", "a")]] { assert!(under_test_runner(&host(pairs, at)), "{pairs:?}"); }
    assert!(!under_test_runner(&host(&[], at)) && !under_test_runner(&host(&[("NODE_ENV", "production")], at)) && !under_test_runner(&host(&[("SEMIO_TEST_SANDBOX", "")], at)));
}

#[test]
fn a_test_runner_call_against_the_live_checkout_is_refused_whatever_the_operation() {
    let live = checkout("live");
    let partition = live.join(".cache/b/h64-negative");
    for operation in ["retire", "delete", "compact", "reborn", "detach"] {
        let refusal = issue(&partition, operation, &host(&[("NODE_ENV", "test")], &live)).unwrap_err();
        assert_eq!((refusal.reason, refusal.operation.as_str()), ("live", operation));
    }
    assert_eq!(issue(&live.join(".cache/b/d"), "retire", &host(&[("NODE_ENV", "test")], &live)).unwrap_err().reason, "live");
    assert_eq!(issue(Path::new("/Users/Shared/semio-store/v1/origins/x"), "retire", &host(&[("NODE_ENV", "test")], &live)).unwrap_err().reason, "live");
    let _ = std::fs::remove_dir_all(live);
}

#[test]
fn an_existing_directory_outside_the_sandbox_is_refused_and_a_sandbox_one_is_issued() {
    let sandbox = checkout("sandbox");
    let image = sandbox.join(".cache/b/d");
    std::fs::create_dir_all(&image).unwrap();
    let elsewhere = Path::new("/");
    let issued = issue(&image, "retire", &host(&[("NODE_ENV", "test")], elsewhere)).unwrap();
    assert_eq!((issued.kind, issued.root.clone()), (Kind::Sandbox, sandbox.clone()));
    assert_eq!(issue(&image, "retire", &host(&[("SEMIO_TEST_SANDBOX", &sandbox.to_string_lossy())], elsewhere)).unwrap().kind, Kind::Sandbox);
    assert_eq!(issue(Path::new("/usr"), "delete", &host(&[("NODE_ENV", "test")], elsewhere)).unwrap_err().reason, "outside");
    assert_eq!(issue(&sandbox.join("absent"), "retire", &host(&[("NODE_ENV", "test")], elsewhere)).unwrap().kind, Kind::Unmaterialized);
    let _ = std::fs::remove_dir_all(sandbox);
}

#[test]
fn outside_a_test_runner_every_root_is_admitted() {
    let live = checkout("production");
    assert_eq!(issue(&live.join(".cache/b/h64-negative"), "retire", &host(&[], &live)).unwrap().kind, Kind::Production);
    let _ = std::fs::remove_dir_all(live);
}
