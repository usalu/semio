use super::*;
use serde_json::json;

#[test]
fn abandonment_follows_the_neutral_owner_and_heartbeat_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/♻️reclaim.json")).unwrap();
    for row in rows(&vectors) {
        let runner = row["runner"].as_u64();
        let actual = abandoned(row["pid"].as_u64(), runner, number(&row["directoryAgeMilliseconds"]), number(&row["heartbeatAgeMilliseconds"]), |candidate| if Some(candidate) == runner { row["runnerAlive"] == true } else { row["alive"] == true });
        assert_eq!(json!(actual), row["abandoned"]);
    }
}

#[test]
fn a_dead_sandbox_releases_while_a_live_sandbox_keeps_the_session_home() {
    let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let now = super::super::now();
    let home = output.join(format!("sandbox-reclaim-{}-{now}", std::process::id()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(home.clone());
    let owner = text(&PROTOCOL["layout"]["owner"]);
    let dead = home.join("aaaaaaaa");
    let live = home.join("bbbbbbbb");
    fs::create_dir_all(&dead).unwrap();
    fs::create_dir_all(&live).unwrap();
    fs::write(dead.join(owner), json!({"pid":u32::MAX}).to_string()).unwrap();
    fs::write(live.join(owner), json!({"pid":std::process::id()}).to_string()).unwrap();
    let env = |name: &str| (name == "SEMIO_TEST_ARTIFACT_DIR").then(|| output.to_string_lossy().into_owned());
    assert_eq!(count(&home), Some(2));
    assert_eq!(reclaim(&std::env::current_dir().unwrap(), &home, now, &env), (1, 1));
    assert!(!dead.exists());
    assert!(live.exists());
    assert_eq!(reclaim(&std::env::current_dir().unwrap(), &home, now + 4_000_000, &env), (2, 0));
    assert!(!home.exists());
}
