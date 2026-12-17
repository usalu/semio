//! 🧪️ Checks the Python ZIP oracle, verification failures and a cold published runtime.
use super::*;
use semio_framework_repo_cli_launcher_context as version;
use std::{collections::hash_map::RandomState, hash::BuildHasher};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = root.join(format!("fleet-{:016x}", RandomState::new().hash_one(std::process::id())));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn stored_archive_matches_python_zip_and_sha_oracle() {
    let scratch = Scratch::new();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let archive: Vec<u8> = fixture["archiveHex"].as_str().unwrap().as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
    let hash = fixture["archiveSha256"].as_str().unwrap();
    let store = scratch.0.join("s");
    let blob = store.join("v1/fleet/fetch").join(&hash[..2]).join(hash);
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    fs::write(&blob, &archive).unwrap();

    let mut pin = ArchivePin { archive: hash.into(), bytes: archive.len() as u64,
        member: fixture["member"].as_str().unwrap().into(), maximum: 1024 };
    let read = |pin: &ArchivePin| read_verified(&blob, pin).and_then(|source| decode(&source, pin));
    let output = read(&pin).unwrap();
    assert_eq!(output, fixture["payload"].as_str().unwrap().as_bytes());
    assert_eq!(sha256_hex(&output), fixture["payloadSha256"]);
    pin.maximum = 1;
    assert!(read(&pin).is_err());
    pin.maximum = 1024;
    pin.archive = "0".repeat(64);
    assert!(read(&pin).is_err());
    pin.archive = hash.into();
    pin.bytes += 1;
    assert!(read(&pin).is_err());

    #[cfg(unix)]
    {
        let user = scratch.0.join("user");
        let runtime = ArchiveRuntime {
            archive_name: "bun-fixture.zip", archive_bytes: archive.len() as u64,
            member: "{stem}/{executable}", maximum_bytes: 1024,
            version: fixture["version"].as_str().unwrap(), probe: vec!["--version"],
        };
        let stores = Installation { directory: &user, executable: "bun", digest: hash };
        let interrupted = acquire(&store, &stores, "bun", &runtime, || true, || {}).unwrap_err();
        assert_eq!(interrupted.kind(), io::ErrorKind::Interrupted);
        assert!(!user.exists());
        let installed = acquire(&store, &stores, "bun", &runtime, || false, || {}).unwrap();
        assert_eq!(fs::read(installed).unwrap(), output);
        let receipt = super::super::receipt(&user, hash).unwrap();
        assert_eq!(receipt.digest, fixture["payloadSha256"]);
        assert!(fs::read_dir(&scratch.0).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".prepare-")));
    }
}

#[test]
fn provisions_the_real_pinned_fleet_archive_when_requested() {
    if std::env::var("SEMIO_REAL_FLEET_RUNTIME").as_deref() != Ok("1") { return; }
    let scratch = Scratch::new();
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).unwrap();
    let root = version::paired_root(&start).unwrap().unwrap();
    let registry = version::registry(root).unwrap();
    let name = registry["selected"].as_str().unwrap();
    let runtime = &registry["runtimes"][name];
    let mut stores = version::runtime_stores(root, &registry["cache"], name, runtime, &env).unwrap();
    stores.user = scratch.0.join("user");
    let store = store(root, &env).expect("configured fleet store");
    let pin = Installation { directory: &stores.user, executable: stores.executable, digest: stores.archive };
    let archive = ArchiveRuntime {
        archive_name: stores.distribution["archive"].as_str().unwrap(),
        archive_bytes: stores.distribution["bytes"].as_u64().unwrap(),
        member: runtime["download"]["member"].as_str().unwrap(),
        maximum_bytes: runtime["download"]["maximumExtractedBytes"].as_u64().unwrap(),
        version: runtime["version"].as_str().unwrap(),
        probe: runtime["probe"]["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect(),
    };
    let installed = acquire(&store, &pin, name, &archive, || false, || {}).unwrap();
    let version = Command::new(installed).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(String::from_utf8(version.stdout).unwrap().trim(), runtime["version"]);
}

#[test]
fn the_verified_seed_is_an_idempotent_fleet_source() {
    let scratch = Scratch::new();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let bytes: Vec<u8> = fixture["archiveHex"].as_str().unwrap().as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
    let hash = fixture["archiveSha256"].as_str().unwrap();
    let path = scratch.0.join("v1/fleet/fetch").join(&hash[..2]).join(hash);
    let archive = Arc::new(bytes);
    seed(&scratch.0, hash, Arc::clone(&archive), &mut || false);
    assert_eq!(&fs::read(&path).unwrap(), archive.as_ref());
    let original = path.metadata().unwrap().modified().unwrap();
    seed(&scratch.0, hash, archive, &mut || false);
    assert_eq!(path.metadata().unwrap().modified().unwrap(), original);
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}
