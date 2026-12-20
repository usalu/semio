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

pub(super) struct Source { pub(super) path: PathBuf, pub(super) frontend: String }

impl Source {
    pub(super) fn new(root: &Path, name: &str, frontend: &str) -> Self {
        let platform = Platform::host();
        let directory = root.join(name);
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(platform.filename());
        let front = binary(platform, frontend);
        fs::write(&path, &front).unwrap();
        Self { path, frontend: sha256_hex(&front) }
    }

    pub(super) fn input(&self) -> InstallSource<'_> {
        InstallSource { frontend: &self.path, frontend_digest: &self.frontend, release_digest: None, mode: "prototype" }
    }
}

fn matches(source: &Source, pair: &Generation) -> bool {
    pair.frontend_digest == source.frontend
}

fn verified(pair: &Generation) {
    assert_eq!(sha256_hex(&fs::read(&pair.frontend).unwrap()), pair.frontend_digest);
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
        assert_eq!(generation(platform, &frontend), row["generation"].as_str().unwrap());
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
        "binary":{"name":Platform::host().filename(),"sha256":source.frontend,"bytes":fs::metadata(&source.path).unwrap().len()}})).unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn identical_executable_releases_keep_separate_receipts_after_canonical_overwrite() {
    let root = root("release");
    let platform = Platform::host();
    let store = Store::open(&root.path, platform).unwrap();
    let source = Source::new(&root.path, "staging", "identical executable");
    let path = source.path.with_file_name(release_filename());
    let first_bytes = release_receipt(&source, "a");
    let second_bytes = release_receipt(&source, "b");
    let first_digest = sha256_hex(&first_bytes);
    let second_digest = sha256_hex(&second_bytes);
    let input = |receipt| InstallSource { mode: "release", release_digest: receipt, ..source.input() };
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
    let source = Source::new(&root.path, "stage", "native");
    let prototype = store.publish(source.input(), |_| Ok(())).unwrap();
    let bytes = release_receipt(&source, "a");
    fs::write(source.path.with_file_name(release_filename()), &bytes).unwrap();
    let digest = sha256_hex(&bytes);
    let release = store.publish(InstallSource { mode: "release", release_digest: Some(&digest), ..source.input() }, |_| Ok(())).unwrap();
    for row in fixture()["activationModes"].as_array().unwrap() {
        let generation = if row["receipt"] == true { &release } else { &prototype };
        fs::write(root.path.join(name("pointer")), json!({"version":1,"generation":generation.id,"source":generation.source,"mode":row["mode"]}).to_string()).unwrap();
        assert_eq!(store.active().is_ok(), row["executable"] == true, "{row}");
    }
}

#[test]
fn publication_from_an_empty_store_creates_the_first_generation() {
    let root = root("empty");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let source = Source::new(&root.path, "staging", "first frontend");
    assert!(!root.path.join(name("pointer")).exists());
    assert!(!root.path.join(name("directory")).exists());
    let first = store.publish(source.input(), |_| Ok(())).unwrap();
    assert_eq!(store.active().unwrap(), Some(first.clone()));
    verified(&first);
}

#[test]
fn publication_cleanup_preserves_unreadable_activation_and_selected_generation() {
    let rows: Value = serde_json::from_str(include_str!("cleanup-safety.json")).unwrap();
    for row in rows["cases"].as_array().unwrap() {
        let root = root("protected");
        let store = Store::open(&root.path, Platform::host()).unwrap();
        let source = Source::new(&root.path, "selected", "selected frontend");
        let pointer = root.path.join(name("pointer"));
        let selected = match row["pointer"].as_str().unwrap() {
            "valid" => Some(store.publish(source.input(), |_| Ok(())).unwrap()),
            "malformed" => { fs::write(&pointer, b"unmanaged").unwrap(); None },
            "missing" => { fs::write(&pointer, json!({"version":1,"generation":"f".repeat(64),"source":source.path,"mode":"prototype"}).to_string()).unwrap(); None },
            _ => None,
        };
        let previous_pointer = fs::read(&pointer).ok();
        let selected_path = selected.as_ref().map(|value| root.path.join(name("directory")).join(&value.id));
        if row["selectedReceipt"] == "malformed" { fs::write(selected_path.as_ref().unwrap().join(name("receipt")), b"invalid").unwrap(); }
        let orphan = root.path.join(name("directory")).join("e".repeat(64));
        fs::create_dir_all(&orphan).unwrap();
        fs::write(orphan.join("record"), b"unmanaged").unwrap();
        if row["dispatcher"] == true { fs::write(root.path.join(name("nativeDispatch")), json!({"version":1,"generation":"e".repeat(64),"digest":"d".repeat(64)}).to_string()).unwrap(); }
        let result = store.discard_unreadable();
        assert_eq!(result.is_ok(), row["cleanup"] == "ok", "{row}");
        assert_eq!(orphan.exists(), row["orphanKept"] == true, "{row}");
        assert_eq!(fs::read(&pointer).ok(), previous_pointer, "{row}");
        if let Some(selected) = selected_path { assert!(selected.join(Platform::host().filename()).exists(), "{row}"); }
    }
}

#[test]
fn a_held_generation_refuses_replacement_after_integrity_failure() {
    for row in fixture()["heldReplacements"].as_array().unwrap() {
        let scratch = root("held-replacement");
        let store = Store::open(&scratch.path, Platform::host()).unwrap();
        let source = Source::new(&scratch.path, "stage", "installed frontend");
        let installed = store.publish(source.input(), |_| Ok(())).unwrap();
        let _hold = (row["held"] == true).then(|| store.hold(&installed.id).unwrap());
        fs::write(&installed.frontend, b"damaged").unwrap();
        let _publication = store.lock(&mut |_| Ok(())).unwrap();
        match store.stage(source.input(), &mut |_| Ok(())) {
            Err(error) => {
                assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
                assert_eq!(row["result"], "busy");
                assert_eq!(fs::read(&installed.frontend).unwrap(), b"damaged");
            }
            Ok(replaced) => {
                assert_eq!(row["result"], "replaced");
                assert_eq!(replaced.id, installed.id);
                verified(&replaced);
            }
        }
    }
}

#[test]
fn cancelling_activation_and_retrying_an_existing_pair_is_idempotent() {
    let root = root("cancel");
    let store = Store::open(&root.path, Platform::host()).unwrap();
    let old = Source::new(&root.path, "old", "old frontend");
    let new = Source::new(&root.path, "new", "new frontend");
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
    };
    let stop = std::env::var("SEMIO_INSTALL_TEST_STOP").unwrap_or_default();
    let store = Store::open(Path::new(&root), Platform::host()).unwrap();
    store.publish(source.input(), |step| {
        if stop == "activating" && step == Progress::Activating {
            fs::write(Path::new(&root).join("ready"), b"ready")?;
            loop { std::thread::park_timeout(Duration::from_secs(1)); }
        }
        Ok(())
    }).unwrap();
}

fn child(root: &Path, source: &Source, stop: &str) -> Child {
    Command::new(std::env::current_exe().unwrap()).args(["installer_child_process", "--nocapture"])
        .env("SEMIO_INSTALL_TEST_ROOT", root).env("SEMIO_INSTALL_TEST_SOURCE", &source.path)
        .env("SEMIO_INSTALL_TEST_FRONTEND", &source.frontend)
        .env("SEMIO_INSTALL_TEST_STOP", stop).stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().unwrap()
}

#[test]
fn killed_installers_leave_the_previous_generation_readable_and_retryable() {
    for row in fixture()["interruptions"].as_array().unwrap() {
        let root = root("crash");
        let store = Store::open(&root.path, Platform::host()).unwrap();
        let old = Source::new(&root.path, "old", "old frontend");
        let new = Source::new(&root.path, "new", "new frontend");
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
    let old = Source::new(&root.path, "old", "old frontend");
    let a = Source::new(&root.path, "a", "new frontend A");
    let b = Source::new(&root.path, "b", "new frontend B");
    let pinned = store.publish(old.input(), |_| Ok(())).unwrap();
    let _open_old_frontend = File::open(&pinned.frontend).unwrap();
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

fn receipt_vectors() -> Value { serde_json::from_str(include_str!("receipt-state.json")).unwrap() }

fn mutated_receipt(source: &Source, mutation: &str) -> Option<Vec<u8>> {
    let bytes = release_receipt(source, "a");
    let mut row: Value = serde_json::from_slice(&bytes).unwrap();
    match mutation {
        "remove" => return None,
        "truncate" => return Some(bytes[..bytes.len() / 2].to_vec()),
        "invalid-utf8" => return Some(vec![b'{', 0xff, 0xfe, b'}']),
        "add-key" => { row["unexpected"] = json!(true); }
        "drop-key" => { row.as_object_mut().unwrap().remove("toolchainIdentity"); }
        _ => {}
    }
    let mut out = serde_json::to_vec(&row).unwrap();
    out.push(b'\n');
    Some(out)
}

#[test]
fn a_receipt_refusal_names_the_file_and_its_state_in_both_languages() {
    for row in receipt_vectors()["states"].as_array().unwrap() {
        let root = root("receipt-state");
        let source = Source::new(&root.path, "stage", "native");
        let path = source.path.with_file_name(release_filename());
        let bytes = mutated_receipt(&source, row["mutation"].as_str().unwrap());
        if let Some(bytes) = &bytes { fs::write(&path, bytes).unwrap(); }
        let digest = if row["digest"] == "other" { "0".repeat(64) } else { bytes.as_deref().map(sha256_hex).unwrap_or_else(|| "0".repeat(64)) };
        let size = fs::metadata(&source.path).unwrap().len();
        let result = release_evidence(&path, Platform::host(), &source.frontend, size, &digest);
        if row["english"] == "" { assert!(result.is_ok(), "{row}"); continue; }
        let error = result.err().unwrap_or_else(|| panic!("{row}"));
        let text = error.to_string();
        assert_eq!(unreadable(&error), true, "{row}");
        assert!(text.contains(&path.display().to_string()), "{text}");
        assert!(text.contains(row["english"].as_str().unwrap()), "{text}");
        assert!(text.contains(row["german"].as_str().unwrap()), "{text}");
    }
}

#[test]
fn a_damaged_receipt_of_the_active_generation_is_replaced_by_the_next_publication() {
    for mutation in receipt_vectors()["recoveries"].as_array().unwrap() {
        let root = root("receipt-recovery");
        let store = Store::open(&root.path, Platform::host()).unwrap();
        let old = Source::new(&root.path, "old", "old native");
        let bytes = release_receipt(&old, "a");
        fs::write(old.path.with_file_name(release_filename()), &bytes).unwrap();
        let digest = sha256_hex(&bytes);
        let installed = store.publish(InstallSource { mode: "release", release_digest: Some(&digest), ..old.input() }, |_| Ok(())).unwrap();
        let retained = installed.frontend.with_file_name(release_filename());
        match mutation.as_str().unwrap() {
            "remove" => fs::remove_file(&retained).unwrap(),
            "truncate" => fs::write(&retained, &bytes[..bytes.len() / 2]).unwrap(),
            _ => fs::write(&retained, release_receipt(&old, "b")).unwrap(),
        }
        assert!(store.active().is_err(), "{mutation}");
        let next = Source::new(&root.path, "next", "next native");
        let next_bytes = release_receipt(&next, "c");
        fs::write(next.path.with_file_name(release_filename()), &next_bytes).unwrap();
        let next_digest = sha256_hex(&next_bytes);
        let published = store.publish(InstallSource { mode: "release", release_digest: Some(&next_digest), ..next.input() }, |_| Ok(())).unwrap();
        assert_eq!(store.active().unwrap(), Some(published), "{mutation}");
    }
}
