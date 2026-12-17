use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = parent.join(format!("mesh-reach-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn records_produce_the_sorted_local_projection() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let scratch = Scratch::new();
    let store = scratch.0.join("store");
    let mesh = scratch.0.join("mesh");
    fs::create_dir(&mesh).unwrap();
    fs::write(mesh.join(launcher()), "").unwrap();
    fs::write(mesh.join("origin.json"), json!({"originId": fixture["self"], "storeRoot": store}).to_string()).unwrap();
    for (name, value) in fixture["files"].as_object().unwrap() {
        let path = store.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value.to_string()).unwrap();
    }
    let rows = read(&mesh, fixture["now"].as_i64().unwrap()).unwrap();
    assert_eq!(json!(rows), fixture["rows"]);
    assert_eq!(render(&rows, "en")[0], "Reach matrix of this machine: 5 origins.");
    assert_eq!(render(&rows, "de")[0], "Erreichbarkeitsmatrix dieser Maschine: 5 Origins.");
}

#[test]
fn a_missing_registration_or_oversized_record_has_no_projection() {
    let scratch = Scratch::new();
    assert_eq!(directory(|key| (key == "SEMIO_FLEET_MESH_DIR").then(|| scratch.0.display().to_string())), Some(scratch.0.clone()));
    assert!(matches!(read(&scratch.0, 0), Err(Fault::Unprovisioned)));
    let record = scratch.0.join("record.json");
    fs::File::create(&record).unwrap().set_len(policy()["reachRead"]["maximumFileBytes"].as_u64().unwrap() + 1).unwrap();
    assert!(matches!(read_json(&record), Err(Fault::Unavailable)));
}
