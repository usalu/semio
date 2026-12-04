//! 🧪️ Exercises installer processes against isolated generation stores.

use super::*;
use std::process::{Child, Command, Stdio};

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

pub(super) fn root(name: &str) -> Scratch {
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let random = RandomState::new().hash_one(std::process::id());
    let path = parent.join(format!("it-{name}-{random:08x}"));
    fs::create_dir_all(&path).unwrap();
    Scratch { path: path.canonicalize().unwrap(), directory: true }
}

fn binary(platform: Platform, content: &str) -> Vec<u8> {
    let mut bytes = match platform {
        Platform::Darwin => vec![0xcf, 0xfa, 0xed, 0xfe],
        Platform::Linux => b"\x7fELF".to_vec(),
        Platform::Windows => b"MZ\0\0".to_vec(),
    };
    bytes.extend_from_slice(content.as_bytes());
    bytes
}

pub(super) struct Source { pub(super) path: PathBuf, pub(super) frontend: String, backend: String }

impl Source {
    pub(super) fn new(root: &Path, name: &str, frontend: &str, backend: &str) -> Self {
        let platform = Platform::host();
        let directory = root.join(name);
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(platform.filename(true));
        let front = binary(platform, frontend);
        let back = binary(platform, backend);
        fs::write(&path, &front).unwrap();
        fs::write(directory.join(platform.filename(false)), &back).unwrap();
        Self { path, frontend: sha256_hex(&front), backend: sha256_hex(&back) }
    }

    pub(super) fn input(&self) -> InstallSource<'_> {
        InstallSource { frontend: &self.path, frontend_digest: &self.frontend, backend_digest: Some(&self.backend), release_digest: None, mode: "prototype" }
    }
}

fn matches(source: &Source, pair: &Generation) -> bool {
    pair.frontend_digest == source.frontend && pair.backend.as_ref().is_some_and(|(_, digest)| digest == &source.backend)
}

fn verified(pair: &Generation) {
    assert_eq!(sha256_hex(&fs::read(&pair.frontend).unwrap()), pair.frontend_digest);
    if let Some((backend, digest)) = &pair.backend {
        assert_eq!(&sha256_hex(&fs::read(backend).unwrap()), digest);
        assert_eq!(pair.frontend.parent(), backend.parent());
    }
}

#[test]
fn generation_identity_matches_neutral_vectors() {
    for row in fixture()["identities"].as_array().unwrap() {
        let platform = match row["platform"].as_str().unwrap() {
            "darwin" => Platform::Darwin,
            "linux" => Platform::Linux,
            _ => Platform::Windows,
        };
        let frontend = row["frontend"].as_str().unwrap().repeat(64);
        let backend = row["backend"].as_str().map(|value| value.repeat(64));
        assert_eq!(generation(platform, &frontend, backend.as_deref()), row["generation"].as_str().unwrap());
    }
}

#[test]
fn release_generation_receipt_names_match_the_shared_fixture() {
    for row in fixture()["releaseIdentities"].as_array().unwrap() {
        let platform = match row["platform"].as_str().unwrap() {
            "darwin" => Platform::Darwin, "linux" => Platform::Linux, _ => Platform::Windows,
        };
        let binary = row["binary"].as_str().unwrap().repeat(64);
        let receipt = row["receipt"].as_str().unwrap().repeat(64);
        assert_eq!(release_generation(platform, &binary, &receipt), row["generation"]);
    }
}

pub(super) fn release_receipt(source: &Source, marker: &str) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(&json!({"version":1,"source":marker.repeat(64),"lock":"2".repeat(64),
        "configuration":"3".repeat(64),"toolchain":"4".repeat(64),"toolchainIdentity":"5".repeat(64),
        "recipe":"6".repeat(64),"plan":"7".repeat(64),"observation":"8".repeat(64),
        "binary":{"name":Platform::host().filename(true),"sha256":source.frontend,"bytes":fs::metadata(&source.path).unwrap().len()}})).unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn identical_executable_releases_keep_separate_receipts_after_canonical_overwrite() {
    let root = root("release");
    let platform = Platform::host();
    let store = Store::open(&root.path, platform).unwrap();
    let source = Source::new(&root.path, "staging", "identical executable", "unused");
    let path = source.path.with_file_name(release_filename());
    let first_bytes = release_receipt(&source, "a");
    let second_bytes = release_receipt(&source, "b");
    let first_digest = sha256_hex(&first_bytes);
    let second_digest = sha256_hex(&second_bytes);
    let input = |receipt| InstallSource { mode: "release", backend_digest: None, release_digest: receipt, ..source.input() };
    assert!(store.publish(input(None), |_| Ok(())).is_err());
    fs::write(&path, &first_bytes).unwrap();
    assert!(store.publish(input(Some(&second_digest)), |_| Ok(())).is_err());
    let first = store.publish(input(Some(&first_digest)), |_| Ok(())).unwrap();
    fs::write(&path, &second_bytes).unwrap();
    let second = store.publish(input(Some(&second_digest)), |_| Ok(())).unwrap();
    fs::remove_file(path).unwrap();
    assert_ne!(first.id, second.id);
    assert_eq!(first.frontend_digest, second.frontend_digest);
    assert_eq!(fs::read(first.frontend.with_file_name(release_filename())).unwrap(), first_bytes);
    assert_eq!(fs::read(second.frontend.with_file_name(release_filename())).unwrap(), second_bytes);
    assert_eq!(store.active().unwrap(), Some(second.clone()));
    assert_eq!(store.pair(&first.id, first.source.clone(), first.mode.clone()).unwrap(), first);
    fs::write(second.frontend.with_file_name(release_filename()), first_bytes).unwrap();
    assert!(store.active().is_err());
}

#[test]
fn the_selected_mode_agrees_with_the_archived_receipt() {
    let root = root("mode");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let source = Source::new(&root.path, "stage", "native", "unused");
    let prototype = store.publish(InstallSource { backend_digest: None, ..source.input() }, |_| Ok(())).unwrap();
    let bytes = release_receipt(&source, "a");
    fs::write(source.path.with_file_name(release_filename()), &bytes).unwrap();
    let digest = sha256_hex(&bytes);
    let release = store.publish(InstallSource { mode: "release", release_digest: Some(&digest), backend_digest: None, ..source.input() }, |_| Ok(())).unwrap();
    for row in fixture()["activationModes"].as_array().unwrap() {
        let generation = if row["receipt"] == true { &release } else { &prototype };
        fs::write(root.path.join(name("pointer")), json!({"version":1,"generation":generation.id,"source":generation.source,"mode":row["mode"]}).to_string()).unwrap();
        assert_eq!(store.active().is_ok(), row["executable"] == true, "{row}");
    }
}

#[test]
fn native_generation_publishes_without_a_backend_and_rejects_a_foreign_one() {
    let root = root("single");
    let platform = Platform::host();
    let source = Source::new(&root.path, "new", "frontend", "unused backend");
    fs::remove_file(source.path.with_file_name(platform.filename(false))).unwrap();
    let installation = root.path.join("install");
    fs::create_dir(&installation).unwrap();
    let store = Store::open(&installation, platform).unwrap();
    let candidate = store.publish(InstallSource { backend_digest: None, ..source.input() }, |_| Ok(())).unwrap();
    assert!(candidate.backend.is_none());
    assert_eq!(store.active().unwrap(), Some(candidate.clone()));
    let backend = candidate.frontend.with_file_name(platform.filename(false));
    assert!(!backend.exists());
    fs::write(backend, b"unbound sibling").unwrap();
    assert!(store.active().unwrap_err().to_string().contains("Unexpected backend"));
}

#[test]
fn a_foreign_activation_or_generation_is_never_replaced() {
    let root = root("foreign");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let source = Source::new(&root.path, "new", "frontend", "backend");
    let pointer = root.path.join(name("pointer"));
    fs::write(&pointer, b"unmanaged").unwrap();
    assert!(store.publish(source.input(), |_| Ok(())).is_err());
    assert_eq!(fs::read(&pointer).unwrap(), b"unmanaged");
    fs::remove_file(pointer).unwrap();
    let id = generation(Platform::host(), &source.frontend, Some(&source.backend));
    let foreign = root.path.join(name("directory")).join(id);
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("record"), b"unmanaged").unwrap();
    assert!(store.publish(source.input(), |_| Ok(())).is_err());
    assert_eq!(fs::read(foreign.join("record")).unwrap(), b"unmanaged");
    assert!(store.active().unwrap().is_none());
}

#[test]
fn cancelling_activation_and_retrying_an_existing_pair_is_idempotent() {
    let root = root("cancel");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let old = Source::new(&root.path, "old", "same frontend", "old backend");
    let new = Source::new(&root.path, "new", "same frontend", "new backend");
    let pinned = store.publish(old.input(), |_| Ok(())).unwrap();
    let pointer = root.path.join(name("pointer"));
    let before = fs::metadata(&pointer).unwrap().modified().unwrap();
    assert_eq!(store.publish(old.input(), |step| {
        assert_ne!(step, Progress::Activating);
        Ok(())
    }).unwrap(), pinned);
    assert_eq!(fs::metadata(&pointer).unwrap().modified().unwrap(), before);
    let error = store.publish(new.input(), |step| {
        if step == Progress::Activating { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
        Ok(())
    }).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Interrupted);
    assert_eq!(store.active().unwrap(), Some(pinned.clone()));
    assert!(matches(&new, &store.publish(new.input(), |_| Ok(())).unwrap()));
    verified(&pinned);
}

#[test]
fn installer_child_process() {
    let Some(root) = std::env::var_os("SEMIO_INSTALL_TEST_ROOT") else { return };
    let source = Source {
        path: PathBuf::from(std::env::var_os("SEMIO_INSTALL_TEST_SOURCE").unwrap()),
        frontend: std::env::var("SEMIO_INSTALL_TEST_FRONTEND").unwrap(),
        backend: std::env::var("SEMIO_INSTALL_TEST_BACKEND").unwrap(),
    };
    let stop = std::env::var("SEMIO_INSTALL_TEST_STOP").unwrap_or_default();
    let store = Store::open(Path::new(&root), Platform::host()).unwrap();
    store.publish(source.input(), |step| {
        if (stop == "backend" && matches!(step, Progress::Backend(_))) || (stop == "activating" && step == Progress::Activating) {
            fs::write(Path::new(&root).join("ready"), b"ready")?;
            loop { std::thread::park_timeout(Duration::from_secs(1)); }
        }
        Ok(())
    }).unwrap();
}

fn child(root: &Path, source: &Source, stop: &str) -> Child {
    Command::new(std::env::current_exe().unwrap()).args(["installer_child_process", "--nocapture"])
        .env("SEMIO_INSTALL_TEST_ROOT", root).env("SEMIO_INSTALL_TEST_SOURCE", &source.path)
        .env("SEMIO_INSTALL_TEST_FRONTEND", &source.frontend).env("SEMIO_INSTALL_TEST_BACKEND", &source.backend)
        .env("SEMIO_INSTALL_TEST_STOP", stop).stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().unwrap()
}

#[test]
fn killed_installers_leave_the_previous_generation_readable_and_retryable() {
    for row in fixture()["interruptions"].as_array().unwrap() {
        let root = root("crash");
        let store = Store::open(&root.path, Platform::host()).unwrap();
        let old = Source::new(&root.path, "old", "same frontend", "old backend");
        let new = Source::new(&root.path, "new", "same frontend", "new backend");
        let before = store.publish(old.input(), |_| Ok(())).unwrap();
        let mut process = child(&root.path, &new, row["phase"].as_str().unwrap());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !root.path.join("ready").exists() {
            if process.try_wait().unwrap().is_some() || Instant::now() >= deadline {
                let _ = process.kill();
                let _ = process.wait();
                panic!("publisher did not reach the interruption phase");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        process.kill().unwrap();
        process.wait().unwrap();
        let old_selected = store.active().unwrap().unwrap();
        assert!(matches(if row["active"] == "old" { &old } else { &new }, &old_selected));
        verified(&old_selected);
        let mut retry = child(&root.path, &new, "");
        assert!(retry.wait().unwrap().success());
        let selected = store.active().unwrap().unwrap();
        assert!(matches(if row["retry"] == "new" { &new } else { &old }, &selected));
        assert_ne!(before.id, selected.id);
        verified(&before);
        verified(&selected);
    }
}

#[test]
fn concurrent_installers_and_a_reader_only_observe_complete_pairs() {
    let root = root("race");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let old = Source::new(&root.path, "old", "old frontend", "old backend");
    let a = Source::new(&root.path, "a", "new frontend", "backend A");
    let b = Source::new(&root.path, "b", "new frontend", "backend B");
    let pinned = store.publish(old.input(), |_| Ok(())).unwrap();
    let _open_old_backend = File::open(&pinned.backend.as_ref().unwrap().0).unwrap();
    let mut first = child(&root.path, &a, "");
    let mut second = child(&root.path, &b, "");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let selected = store.active().unwrap().unwrap();
        assert!([&old, &a, &b].into_iter().any(|source| matches(source, &selected)));
        verified(&selected);
        let left = first.try_wait().unwrap();
        let right = second.try_wait().unwrap();
        if let (Some(left), Some(right)) = (left, right) { assert!(left.success() && right.success()); break; }
        if Instant::now() >= deadline {
            let _ = first.kill();
            let _ = second.kill();
            let _ = first.wait();
            let _ = second.wait();
            panic!("publishers did not finish");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let selected = store.active().unwrap().unwrap();
    assert!(matches(&a, &selected) || matches(&b, &selected));
    verified(&pinned);
    verified(&selected);
}
