//! 🚪️ Owns publication of the stable native entry and dispatch to the active generation.

use super::*;
use std::ffi::OsString;

struct Layout { root: PathBuf, executable: PathBuf, bootstrap: Option<PathBuf> }

fn parts(key: &str) -> PathBuf {
    policy()[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect()
}

fn layout() -> io::Result<Layout> {
    let platform = Platform::host();
    let home = std::env::home_dir().filter(|path| path.is_absolute()).ok_or_else(|| refused("Absolute user home required"))?;
    if platform == Platform::Windows {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|path| path.is_absolute())
            .ok_or_else(|| refused("Absolute LOCALAPPDATA required"))?;
        let root = local.join(parts("windowsDirectory"));
        let executable = root.join(policy()["windowsPublicDirectory"].as_str().unwrap()).join(platform.filename(true));
        return Ok(Layout { root, executable, bootstrap: None });
    }
    let root = home.join(parts("unixReceiptDirectory"));
    let executable = home.join(parts("unixDirectory")).join(platform.filename(true));
    let bootstrap = std::env::var_os("XDG_DATA_HOME").filter(|path| !path.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share")).join("semio/launcher/bin/repo");
    Ok(Layout { root, executable, bootstrap: Some(bootstrap) })
}

fn installed_root(executable: &Path) -> Option<PathBuf> {
    let platform = Platform::host();
    let file = executable.file_name()?;
    if !same_path(Path::new(file), Path::new(&platform.filename(true))) { return None; }
    let directory = executable.parent()?;
    if platform == Platform::Windows {
        let public = Path::new(policy()["windowsPublicDirectory"].as_str().unwrap());
        if !same_path(Path::new(directory.file_name()?), public) { return None; }
        let root = directory.parent()?;
        let suffix = parts("windowsDirectory");
        let volume = root.ancestors().nth(suffix.components().count())?;
        return same_path(root, &volume.join(suffix)).then(|| root.to_path_buf());
    }
    let suffix = parts("unixDirectory");
    let home = directory.ancestors().nth(suffix.components().count())?;
    (directory == home.join(suffix)).then(|| home.join(parts("unixReceiptDirectory")))
}

fn make_directory(path: &Path) -> io::Result<()> {
    match directory(path) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    if let Some(parent) = path.parent() { make_directory(parent)?; }
    match fs::create_dir(path) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => directory(path),
        outcome => outcome,
    }
}

#[cfg(not(windows))]
fn same_path(left: &Path, right: &Path) -> bool {
    left.as_os_str() == right.as_os_str()
}

#[cfg(windows)]
use super::windows_path::same_executable as same_path;

fn dispatcher(store: &Store, key: &str) -> io::Result<Option<(String, String)>> {
    match read_record(&store.root.join(name(key))) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        other => {
            let record = other?;
            if !validate_keys(&record, "Dispatch") { return Err(refused("Managed dispatcher record required")); }
            let field = |key| record[key].as_str().filter(|value| digest(value)).map(str::to_owned)
                .ok_or_else(|| refused("Managed dispatcher digest required"));
            Ok(Some((field("generation")?, field("digest")?)))
        }
    }
}

fn digest_matches(file: &Path, platform: Platform, expected: &str) -> bool {
    inspect_binary(file, None, platform, expected, &mut |_| Ok(())).is_ok()
}

fn legacy_dispatch(layout: &Layout, platform: Platform, source: &InstallSource<'_>) -> io::Result<bool> {
    let actual = match fs::symlink_metadata(&layout.executable) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        other => other?,
    };
    if actual.is_symlink() {
        let approved = layout.bootstrap.as_deref().and_then(|path| path.canonicalize().ok());
        if approved.is_some() && layout.executable.canonicalize().ok() == approved { return Ok(true); }
        return Err(refused("Native installation refuses an executable owned by another installer"));
    }
    if !actual.is_file() || !ordinary(&actual) { return Err(refused("Native installation refuses a non-file destination")); }
    if digest_matches(&layout.executable, platform, source.frontend_digest) { return Ok(true); }
    let old = layout.root.join(policy()["receiptFile"].as_str().unwrap());
    let correct = read_record(&old).ok().is_some_and(|receipt| {
        receipt["version"] == 1 && receipt["platform"] == platform.text()
            && receipt["executable"].as_str().is_some_and(|path| same_path(Path::new(path), &layout.executable))
            && receipt["digest"].as_str().is_some_and(|expected| digest(expected) && digest_matches(&layout.executable, platform, expected))
    });
    if correct { Ok(true) } else { Err(refused("Native installation refuses an executable owned by another installer")) }
}

fn write_dispatch(store: &Store, key: &str, id: &str, digest: &str) -> io::Result<()> {
    let target = store.root.join(name(key));
    let replace = dispatcher(store, key)?.is_some();
    let random = RandomState::new().hash_one(std::process::id());
    let staged = store.root.join(format!("dispatch-{random:016x}"));
    let file = create_file(&staged, false)?;
    let _cleanup = Scratch { path: staged.clone(), directory: false };
    write_record_file(file, &json!({"version":1,"generation":id,"digest":digest}))?;
    rename::publish(&staged, &target, replace)?;
    sync_dir(&store.root)
}

fn install(layout: &Layout, source: InstallSource<'_>, persist_path: bool, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
    let platform = Platform::host();
    if !path_bound(&layout.root) || !path_bound(&layout.executable.with_extension("stage-0000000000000000")) {
        return Err(refused("Installation exceeds path bound"));
    }
    make_directory(&layout.root)?;
    let directory = layout.executable.parent().ok_or_else(|| refused("Installation directory required"))?;
    make_directory(directory)?;
    let store = Store::open(&layout.root, platform)?;
    let _lock = store.lock(check)?;
    #[cfg(unix)]
    let profiles = if persist_path {
        let home = directory.ancestors().nth(parts("unixDirectory").components().count()).ok_or_else(||refused("User shell profile home required"))?;
        Some(profiles::prepare(home,directory,check)?)
    } else {None};
    #[cfg(windows)]
    if persist_path {
        check(Progress::Profiles)?;
        super::windows_path::validate(&layout.root,directory)?;
    }
    install_generation(layout,&store,directory,source,check)?;
    #[cfg(unix)]
    if let Some(profiles) = profiles { profiles.publish(check)?; }
    #[cfg(windows)]
    if persist_path {
        check(Progress::Profiles)?;
        super::windows_path::persist(&layout.root,directory)?;
    }
    Ok(())
}

fn install_generation(layout: &Layout, store: &Store, directory: &Path, source: InstallSource<'_>, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
    let platform = store.platform;
    let prior = store.selected()?;
    let mut marker = dispatcher(&store, "nativeDispatch")?;
    if let Some((id, digest)) = dispatcher(&store, "pendingDispatch")? {
        let pending = store.pair(&id, source.frontend.to_path_buf(), "release".into())?;
        if pending.release_digest.is_none() || pending.frontend_digest != digest { return Err(refused("Managed pending dispatcher required")); }
        if digest_matches(&layout.executable, platform, &digest) {
            write_dispatch(&store, "nativeDispatch", &id, &digest)?;
            marker = Some((id, digest));
        }
        fs::remove_file(store.root.join(name("pendingDispatch")))?;
        sync_dir(&store.root)?;
    }
    let installed = marker.as_ref().is_some_and(|(_, digest)| digest_matches(&layout.executable, platform, digest));
    let replace = if installed {
        true
    } else {
        dispatcher(&store, "dispatch")?.as_ref().is_some_and(|(_, digest)| digest_matches(&layout.executable, platform, digest))
            || legacy_dispatch(layout, platform, &source)?
    };
    let next = store.stage(source, check)?;
    let random = RandomState::new().hash_one(std::process::id());
    let (binary, expected, promotes) = if let Some((id, digest)) = marker {
        let first = store.pair(&id, next.source.clone(), next.mode.clone())?;
        if first.frontend_digest != digest || first.backend.is_some() {
            return Err(refused("Dispatcher differs from its stored native generation"));
        }
        if next.release_digest.is_some() && first.release_digest.is_none() {
            write_dispatch(&store, "pendingDispatch", &next.id, &next.frontend_digest)?;
            (next.frontend.clone(), next.frontend_digest.clone(), true)
        } else {
            (first.frontend, digest, false)
        }
    } else {
        write_dispatch(&store, "nativeDispatch", &next.id, &next.frontend_digest)?;
        (next.frontend.clone(), next.frontend_digest.clone(), false)
    };
    if installed && !promotes { return store.activate(&next, prior.as_ref(), check); }
    if prior.is_none() { store.activate(&next, None, check)?; }
    let staged = directory.join(format!(".repo-stage-{random:016x}"));
    let file = create_file(&staged, true)?;
    let _cleanup = Scratch { path: staged.clone(), directory: false };
    inspect_binary(&binary, Some(file), platform, &expected, &mut |bytes| check(Progress::Frontend(bytes)))?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        check(Progress::Activating)?;
        match rename::publish(&staged, &layout.executable, replace) {
            Ok(()) => break,
            Err(error) if cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32 | 33)) && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(error),
        }
    }
    sync_dir(directory)?;
    if promotes {
        check(Progress::Activating)?;
        write_dispatch(&store, "nativeDispatch", &next.id, &next.frontend_digest)?;
        fs::remove_file(store.root.join(name("pendingDispatch")))?;
        sync_dir(&store.root)?;
    }
    if let Some(prior) = &prior { store.activate(&next, Some(prior), check)?; }
    Ok(())
}

fn deadline() -> io::Result<Option<Instant>> {
    let error = || refused("Original installer invocation required");
    let raw = std::env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").map_err(|_| error())?;
    if raw.len() > 1 << 20 { return Err(error()); }
    let wire: Value = serde_json::from_str(&raw).map_err(|_| error())?;
    let policy = &wire["policy"];
    if wire["version"] != 1 || policy["version"] != 1 || !wire["capabilities"].is_object()
        || !policy["owner"].as_str().is_some_and(|owner| !owner.is_empty()) { return Err(error()); }
    let maximum = policy["maximumElapsedMilliseconds"].as_u64().ok_or_else(error)?;
    if wire.get("deadlineEpochMilliseconds").is_some_and(Value::is_null) && maximum == 0 { return Ok(None); }
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| error())?.as_millis() as u64;
    let deadline = wire["deadlineEpochMilliseconds"].as_u64().ok_or_else(error)?;
    let remaining = deadline.checked_sub(wall).filter(|remaining| *remaining > 0 && *remaining <= maximum).ok_or_else(error)?;
    Instant::now().checked_add(Duration::from_millis(remaining)).map(Some).ok_or_else(error)
}

/// 📦️ Publishes the running build artifact from the owned install entry.
pub fn publish_invocation(args: &[OsString]) -> Option<io::Result<()>> {
    if !args.first().and_then(|value| value.to_str()).is_some_and(|flag| flag.starts_with("--semio-publish-") && flag == name("publishFlag")) { return None; }
    Some((|| {
        let (args, persist_path) = match args.split_last() {
            Some((flag,rest)) if flag == name("userPathFlag") => (rest, true),
            _ => (args, false),
        };
        let (frontend, mode, release) = match args {
            [_, frontend, mode] if mode == "prototype" => (frontend, mode, None),
            [_, frontend, mode, receipt] if mode == "release" => (frontend, mode, Some(receipt)),
            _ => return Err(refused("Exact installation inputs required")),
        };
        let text = |value: &OsString| value.to_str().map(str::to_owned).ok_or_else(|| refused("Unicode installation inputs required"));
        let source = std::env::current_exe()?.canonicalize()?;
        let deadline = deadline()?;
        let release = release.map(text).transpose()?;
        install(&layout()?, InstallSource { frontend: &source, frontend_digest: &text(frontend)?, backend_digest: None, release_digest: release.as_deref(), mode: &text(mode)? }, persist_path, &mut |_| {
            if deadline.is_some_and(|end| Instant::now() >= end) {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Original installer invocation expired"));
            }
            Ok(())
        })
    })())
}

/// 🚀️ Returns the immutable frontend for a stable installed invocation.
pub fn dispatch_installed() -> io::Result<Option<PathBuf>> {
    let current = std::env::current_exe()?;
    let Some(root) = installed_root(&current) else { return Ok(None); };
    let store = match Store::open(&root, Platform::host()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    if dispatcher(&store, "nativeDispatch")?.is_none() && dispatcher(&store, "dispatch")?.is_none() { return Ok(None); }
    store.active()?.map(|selected| Some(selected.frontend)).ok_or_else(|| refused("Managed repository installation must have an active generation"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::{release_receipt, root, Source};

    #[test]
    fn installation_paths_follow_platform_spelling() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/paths.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let left = Path::new(row["left"].as_str().unwrap());
            let right = Path::new(row["right"].as_str().unwrap());
            assert_eq!(same_path(left, right), row[if cfg!(windows) { "windows" } else { "unix" }], "{row}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn distinct_opaque_path_bytes_remain_distinct() {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        assert!(!same_path(Path::new(OsStr::from_bytes(b"repo\xff")), Path::new(OsStr::from_bytes(b"repo\xfe"))));
    }

    #[cfg(windows)]
    #[test]
    fn distinct_opaque_path_units_remain_distinct() {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt};
        let path = |unit| OsString::from_wide(&[b'x' as u16, unit]);
        assert!(!same_path(Path::new(&path(0xd800)), Path::new(&path(0xd801))));
    }

    #[test]
    fn interrupted_dispatcher_upgrade_keeps_the_old_activation_and_recovers() {
        let scratch = root("promotion");
        let platform = Platform::host();
        let old = Source::new(&scratch.path, "prototype", "original dispatcher", "unused");
        let next = Source::new(&scratch.path, "release", "new dispatcher", "unused");
        let bytes = release_receipt(&next, "a");
        let release = sha256_hex(&bytes);
        fs::write(next.path.with_file_name(release_filename()), bytes).unwrap();
        let layout = Layout { root: scratch.path.join("store"), executable: scratch.path.join("bin").join(platform.filename(true)), bootstrap: None };
        let input = || InstallSource { backend_digest: None, mode: "release", release_digest: Some(&release), ..next.input() };
        install(&layout, InstallSource { backend_digest: None, ..old.input() }, false, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let original = store.active().unwrap().unwrap();
        for stopped in [1, 2] {
            let mut steps = 0;
            let error = install(&layout, input(), false, &mut |stage| {
                if stage == Progress::Activating { steps += 1; }
                if steps == stopped { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
                Ok(())
            }).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Interrupted);
            let expected = if stopped == 1 { &old.frontend } else { &next.frontend };
            assert!(digest_matches(&layout.executable, platform, expected));
            assert_eq!(store.active().unwrap(), Some(original.clone()));
            assert_eq!(dispatcher(&store, "pendingDispatch").unwrap().unwrap().1, next.frontend);
            assert_eq!(dispatcher(&store, "nativeDispatch").unwrap().unwrap().1, old.frontend);
        }
        install(&layout, input(), false, &mut |_| Ok(())).unwrap();
        let active = store.active().unwrap().unwrap();
        assert_eq!(active.release_digest.as_deref(), Some(release.as_str()));
        assert_eq!(dispatcher(&store, "nativeDispatch").unwrap().unwrap().0, active.id);
        assert!(dispatcher(&store, "pendingDispatch").unwrap().is_none());
    }
}
