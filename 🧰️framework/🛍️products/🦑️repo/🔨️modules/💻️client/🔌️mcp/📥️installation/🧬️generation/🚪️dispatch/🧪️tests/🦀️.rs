//! 🧪️ Exercises attested dispatcher publication in private native installations.

use super::*;
use super::super::tests::{release_receipt, root, Source};

fn release_with_dispatcher(source: &Source, dispatcher: &Source) -> (PathBuf, String) {
    let contract = release_policy()["dispatcherStem"].as_str().unwrap();
    let name = if Platform::host() == Platform::Windows { format!("{contract}.exe") } else { contract.into() };
    let path = source.path.with_file_name(&name);
    let bytes = fs::copy(&dispatcher.path, &path).unwrap();
    let mut receipt: Value = serde_json::from_slice(&release_receipt(source, "a")).unwrap();
    receipt["dispatcher"] = json!({"name":name,"sha256":dispatcher.frontend,"bytes":bytes});
    let text = receipt.to_string() + "\n";
    fs::write(source.path.with_file_name(release_filename()), &text).unwrap();
    (path, sha256_hex(text.as_bytes()))
}

fn private_layout(root: &Path) -> Layout {
    Layout { root: root.join("s"), executable: root.join("b").join(Platform::host().filename()), bootstrap: None }
}

#[test]
fn signed_receipt_bytes_bind_the_dispatcher_before_publication() {
    let scratch = root("att");
    let frontend = Source::new(&scratch.path, "f", "frontend");
    let dispatcher = Source::new(&scratch.path, "d", "dispatcher");
    let (path, release) = release_with_dispatcher(&frontend, &dispatcher);
    let layout = private_layout(&scratch.path);
    let input = || InstallSource { release_digest: Some(&release), mode: "release", ..frontend.input() };
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert!(install(&layout, input(), false, &mut |_| Ok(())).is_err());
    let mut tampered = bytes.clone();
    *tampered.last_mut().unwrap() ^= 1;
    fs::write(&path, tampered).unwrap();
    assert!(install(&layout, input(), false, &mut |_| Ok(())).is_err());
    assert!(!layout.executable.exists());
    assert!(!layout.root.join(name("pointer")).exists());
    assert!(!layout.root.join(name("directory")).exists());
    fs::write(&path, &bytes).unwrap();
    install(&layout, input(), false, &mut |_| Ok(())).unwrap();
    let store = Store::open(&layout.root, Platform::host()).unwrap();
    let selected = store.active().unwrap().unwrap();
    assert_eq!(fs::read(&layout.executable).unwrap(), bytes);
    assert_eq!(fs::read(selected.frontend.with_file_name(path.file_name().unwrap())).unwrap(), bytes);
    assert_eq!(selected.frontend_digest, frontend.frontend);
    assert_eq!(super::dispatcher(&store, "nativeDispatch").unwrap(), Some((selected.id, dispatcher.frontend)));
}

#[test]
fn separate_dispatcher_promotion_recovers_around_atomic_replacement() {
    let scratch = root("cr");
    let first = Source::new(&scratch.path, "o", "old executable");
    let next = Source::new(&scratch.path, "n", "next frontend");
    let thin = Source::new(&scratch.path, "d", "separate dispatcher");
    let (_, release) = release_with_dispatcher(&next, &thin);
    let layout = private_layout(&scratch.path);
    let input = || InstallSource { release_digest: Some(&release), mode: "release", ..next.input() };
    install(&layout, first.input(), false, &mut |_| Ok(())).unwrap();
    let platform = Platform::host();
    let store = Store::open(&layout.root, platform).unwrap();
    let old = store.active().unwrap().unwrap();
    for stop in 1..=2 {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "dispatch::attestation_tests::separate_dispatcher_crash_worker"])
            .env("SEMIO_TEST_DISPATCH_CRASH_ROOT", &scratch.path)
            .env("SEMIO_TEST_DISPATCH_CRASH_EDGE", stop.to_string())
            .status().unwrap();
        assert_eq!(child.code(), Some(86));
        let expected = if stop == 1 { &first.frontend } else { &thin.frontend };
        assert!(digest_matches(&layout.executable, platform, expected));
        assert_eq!(store.active().unwrap(), Some(old.clone()));
        assert_eq!(dispatcher(&store, "pendingDispatch").unwrap().unwrap().1, thin.frontend);
        assert_eq!(dispatcher(&store, "nativeDispatch").unwrap().unwrap().1, first.frontend);
    }
    install(&layout, input(), false, &mut |_| Ok(())).unwrap();
    let selected = store.active().unwrap().unwrap();
    assert_eq!(selected.frontend_digest, next.frontend);
    assert_eq!(dispatcher(&store, "nativeDispatch").unwrap(), Some((selected.id, thin.frontend)));
    assert!(dispatcher(&store, "pendingDispatch").unwrap().is_none());
}

#[test]
fn separate_dispatcher_crash_worker() {
    let Some(base) = std::env::var_os("SEMIO_TEST_DISPATCH_CRASH_ROOT").map(PathBuf::from) else { return };
    let stop: usize = std::env::var("SEMIO_TEST_DISPATCH_CRASH_EDGE").unwrap().parse().unwrap();
    let frontend = base.join("n").join(Platform::host().filename());
    let digest = |file: &Path| sha256_hex(&fs::read(file).unwrap());
    let input = InstallSource { frontend: &frontend, frontend_digest: &digest(&frontend),
        release_digest: Some(&digest(&frontend.with_file_name(release_filename()))), mode: "release" };
    let mut activations = 0;
    install(&private_layout(&base), input, false, &mut |stage| {
        if stage == Progress::Activating {
            activations += 1;
            if activations == stop { std::process::exit(86); }
        }
        Ok(())
    }).unwrap();
    panic!("dispatcher crash fixture did not reach its publication edge");
}
