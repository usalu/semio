//! 🧪️ Verifies offline native runtime publication, validation, cancellation and peer convergence.
use super::*;
use serde_json::json;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = root.join(format!("runtime-{:016x}", RandomState::new().hash_one(std::process::id())));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn offline_copy_requires_the_shared_receipt_and_settles_without_staging_leftovers() {
    let scratch = Scratch::new();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let archive = fixture["pinnedArchive"].as_str().unwrap();
    let executable = if cfg!(windows) { "bun.exe" } else { "bun" };
    for (index, row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let workspace = scratch.0.join(format!("set-{index}"));
        let source = workspace.join("tools");
        let target = workspace.join("user");
        fs::create_dir_all(&source).unwrap();
        let image = source.join(executable);
        let payload = row["payload"].as_str().unwrap();
        fs::write(&image, payload).unwrap();
        let authored = json!({"archive":row["archive"],"executable":row["executable"],"bytes":row["bytes"]});
        fs::write(source.join(RECEIPT), authored.to_string()).unwrap();
        let mut observations = 0;
        let result = adopt(&source, &target, executable, archive, 1 << 20, || {
            observations += 1;
            row["expected"] == "cancelled" && observations > 2
        });
        match row["expected"].as_str().unwrap() {
            "published" => {
                let published = result.unwrap();
                assert_eq!(fs::read_to_string(&published).unwrap(), payload);
                assert_eq!(fs::read_to_string(target.join(RECEIPT)).unwrap(), authored.to_string());
                let established = fs::metadata(&published).unwrap().modified().unwrap();
                assert_eq!(adopt(&source, &target, executable, archive, 1 << 20, || false).unwrap(), published);
                assert_eq!(fs::metadata(&published).unwrap().modified().unwrap(), established);
            }
            "cancelled" => {
                assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
                assert!(!target.exists());
            }
            _ => {
                assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData, "{}", row["name"]);
                assert!(!target.exists());
            }
        }
        assert_eq!(fs::read_to_string(&image).unwrap(), payload);
        assert!(fs::read_dir(workspace).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".prepare-")));
    }
}

#[test]
fn peers_publish_only_one_verified_runtime() {
    let scratch = Scratch::new();
    let executable = if cfg!(windows) { "bun.exe" } else { "bun" };
    let source = scratch.0.join("tools");
    let target = scratch.0.join("user");
    fs::create_dir(&source).unwrap();
    let payload = vec![b'x'; 1 << 20];
    fs::write(source.join(executable), &payload).unwrap();
    let archive = "a".repeat(64);
    let digest = semio_framework_hash::sha256_hex(&payload);
    fs::write(source.join(RECEIPT), json!({"archive":archive,"executable":digest,"bytes":payload.len()}).to_string()).unwrap();
    std::thread::scope(|scope| {
        let peers = (0..4).map(|_| scope.spawn(|| adopt(&source, &target, executable, &archive, 2 << 20, || false))).collect::<Vec<_>>();
        for peer in peers { assert_eq!(peer.join().unwrap().unwrap(), target.join(executable)); }
    });
    assert_eq!(fs::read(target.join(executable)).unwrap(), payload);
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 2);
}

#[test]
fn adopts_and_launches_the_pinned_runtime_when_available() {
    let Some(source) = std::env::var_os("SEMIO_COLD_RUNTIME").map(PathBuf::from) else { return; };
    let scratch = Scratch::new();
    let directory = source.parent().unwrap();
    let name = source.file_name().unwrap().to_str().unwrap();
    let raw: Value = serde_json::from_slice(&fs::read(directory.join(RECEIPT)).unwrap()).unwrap();
    let archive = raw["archive"].as_str().unwrap();
    let target = scratch.0.join("user");
    let output = adopt(directory, &target, name, archive, 256 << 20, || false).unwrap();
    let version = |program| std::process::Command::new(program).arg("--version").output().unwrap();
    let original = version(source);
    let copied = version(output);
    assert!(copied.status.success());
    assert_eq!(copied.stdout, original.stdout);
    assert!(!copied.stdout.is_empty());
}
