//! 🚪️ Owns publication of the stable native entry and dispatch to the active generation.

use super::*;
use std::ffi::OsString;

#[path = "🏁️command/🦀️.rs"]
mod command;

#[path = "identity.rs"]
mod identity;

use identity::{Promotion, promotion};

pub use command::{InstalledDispatch, InstalledInvocation};

struct Layout { root: PathBuf, executable: PathBuf, bootstrap: Option<PathBuf> }

fn parts(key: &str) -> PathBuf {
    layout_policy()[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect()
}

fn layout() -> io::Result<Layout> {
    let platform = Platform::host();
    let home = std::env::home_dir().filter(|path| path.is_absolute()).ok_or_else(|| refused("Absolute user home required"))?;
    if platform == Platform::Windows {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|path| path.is_absolute())
            .ok_or_else(|| refused("Absolute LOCALAPPDATA required"))?;
        let root = local.join(parts("windowsDirectory"));
        let executable = root.join(layout_policy()["windowsPublicDirectory"].as_str().unwrap()).join(platform.filename());
        return Ok(Layout { root, executable, bootstrap: None });
    }
    let root = home.join(parts("unixReceiptDirectory"));
    let executable = home.join(parts("unixDirectory")).join(platform.filename());
    let bootstrap = std::env::var_os("XDG_DATA_HOME").filter(|path| !path.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share")).join("semio/launcher/bin/repo");
    Ok(Layout { root, executable, bootstrap: Some(bootstrap) })
}

fn installed_root(executable: &Path) -> Option<PathBuf> {
    let platform = Platform::host();
    let file = executable.file_name()?;
    if !same_path(Path::new(file), Path::new(&platform.filename())) { return None; }
    let directory = executable.parent()?;
    if platform == Platform::Windows {
        let public = Path::new(layout_policy()["windowsPublicDirectory"].as_str().unwrap());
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

/// 🔎️ Whether the physical platform executable carries every identity marker within the declared size, read in bounded chunks; the markers name the installers of this repository (`launcherSeed`, `nativeCommand` in the installation schema).
fn carries(file: &Path, platform: Platform, markers: &[&[u8]], maximum: u64) -> bool {
    let Ok(mut opened) = open_path(file, false) else { return false };
    let keep = markers.iter().map(|marker| marker.len()).max().unwrap_or(1) - 1;
    let mut found = vec![false; markers.len()];
    let (mut window, mut chunk, mut total) = (Vec::new(), vec![0u8; 1 << 20], 0u64);
    loop {
        let Ok(read) = opened.read(&mut chunk) else { return false };
        if read == 0 { return markers.is_empty() || found.iter().all(|seen| *seen); }
        if total == 0 && !platform.binary(&chunk[..read]) { return false; }
        total += read as u64;
        if total > maximum { return false; }
        window.extend_from_slice(&chunk[..read]);
        for (seen, marker) in found.iter_mut().zip(markers) { *seen = *seen || window.windows(marker.len()).any(|part| part == *marker); }
        if found.iter().all(|seen| *seen) { return true; }
        window.drain(..window.len().saturating_sub(keep));
    }
}

fn identity(file: &Path, platform: Platform, key: &str) -> bool {
    let rule = &policy()[key];
    let markers: Vec<&[u8]> = match &rule["markers"] {
        Value::Array(list) => list.iter().map(|marker| marker.as_str().unwrap().as_bytes()).collect(),
        _ => vec![rule["marker"].as_str().unwrap().as_bytes()],
    };
    carries(file, platform, &markers, rule["maximumBytes"].as_u64().unwrap())
}

/// 🌱️ Whether the physical file is a launcher seed, wherever it was installed.
fn launcher_seed(file: &Path, platform: Platform) -> bool { identity(file, platform, "launcherSeed") }

/// 🪪️ Whether the physical file is a native command of this repository, a build of an earlier or later checkout whose ownership record is missing, stale or from another generation.
fn native_command(file: &Path, platform: Platform) -> bool { identity(file, platform, "nativeCommand") }

const FOREIGN: &str = "Native installation refuses an executable owned by another installer: it is neither a launcher seed nor a native command of this repository / Die native Installation verweigert eine Datei eines anderen Installationsprogramms: sie ist weder ein Starter-Seed noch ein nativer Befehl dieses Repositorys";

fn owned_entry(layout: &Layout, platform: Platform, source: &InstallSource<'_>) -> io::Result<bool> {
    let actual = match fs::symlink_metadata(&layout.executable) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        other => other?,
    };
    if actual.is_symlink() {
        let approved = layout.bootstrap.as_deref().and_then(|path| path.canonicalize().ok());
        if approved.is_some() && layout.executable.canonicalize().ok() == approved { return Ok(true); }
        return Err(refused(FOREIGN));
    }
    if !actual.is_file() || !ordinary(&actual) { return Err(refused("Native installation refuses a non-file destination")); }
    if digest_matches(&layout.executable, platform, source.frontend_digest)
        || launcher_seed(&layout.executable, platform)
        || native_command(&layout.executable, platform) { return Ok(true); }
    Err(refused(FOREIGN))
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

fn install(layout: &Layout, source: InstallSource<'_>, persist_path: bool, machine: Option<&dyn Fn(&Path) -> bool>, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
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
    install_generation(layout,&store,directory,source,machine,check)?;
    forget_unreadable_dispatch(&store)?;
    super::retirement::after_install(&store);
    #[cfg(unix)]
    if let Some(profiles) = profiles { profiles.publish(check)?; }
    #[cfg(windows)]
    if persist_path {
        check(Progress::Profiles)?;
        super::windows_path::persist(&layout.root,directory)?;
    }
    Ok(())
}

/// 🩹️ Drops a record whose generation was collected so the next install recreates it instead of failing with a missing file.
fn forget(store: &Store, key: &str) -> io::Result<()> {
    match fs::remove_file(store.root.join(name(key))) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }?;
    sync_dir(&store.root)
}

/// 🩹️ Drops the record of the first published dispatcher (`dispatch`) once the install replaced the native dispatcher and the generation it names cannot be read by this contract (an earlier installer wrote it with a backend digest): nothing can run from it and it would keep that generation referenced and the record stale for ever.
fn forget_unreadable_dispatch(store: &Store) -> io::Result<()> {
    let Some((id, _)) = dispatcher(store, "dispatch")? else { return Ok(()) };
    match store.pair(&id, PathBuf::new(), "release".into()) {
        Err(error) if unreadable(&error) => forget(store, "dispatch"),
        _ => Ok(()),
    }
}

fn install_generation(layout: &Layout, store: &Store, directory: &Path, source: InstallSource<'_>, machine: Option<&dyn Fn(&Path) -> bool>, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
    let platform = store.platform;
    let prior = store.selected_or_replaceable()?;
    let mut marker = dispatcher(&store, "nativeDispatch")?;
    let mut owned = false;
    if let Some((id, digest)) = marker.clone() {
        match store.pair(&id, source.frontend.to_path_buf(), source.mode.into()) {
            Err(error) if unreadable(&error) => {
                owned = digest_matches(&layout.executable, platform, &digest);
                marker = None;
            }
            Err(error) => return Err(error),
            Ok(_) => {}
        }
    }
    if let Some((id, _)) = dispatcher(&store, "pendingDispatch")? {
        match store.pair(&id, source.frontend.to_path_buf(), "release".into()) {
            Err(error) if unreadable(&error) => forget(&store, "pendingDispatch")?,
            Err(error) => return Err(error),
            Ok(_) => {}
        }
    }
    if let Some((id, digest)) = dispatcher(&store, "pendingDispatch")? {
        let pending = store.pair(&id, source.frontend.to_path_buf(), "release".into())?;
        if pending.release_digest.is_none() || pending.dispatch_digest() != digest { return Err(refused("Managed pending dispatcher required")); }
        if digest_matches(&layout.executable, platform, &digest) && machine.is_none_or(|check| check(&layout.executable)) {
            write_dispatch(&store, "nativeDispatch", &id, &digest)?;
            marker = Some((id, digest));
        }
        fs::remove_file(store.root.join(name("pendingDispatch")))?;
        sync_dir(&store.root)?;
    }
    let installed = marker.as_ref().is_some_and(|(_, digest)| digest_matches(&layout.executable, platform, digest));
    let replace = if installed || owned {
        true
    } else {
        dispatcher(&store, "dispatch")?.as_ref().is_some_and(|(_, digest)| digest_matches(&layout.executable, platform, digest))
            || owned_entry(layout, platform, &source)?
    };
    let next = store.stage(source, check)?;
    if let Some(signature) = machine {
        let dispatcher = next.dispatch_binary();
        if !signature(&next.frontend) || dispatcher != next.frontend && !signature(&dispatcher) {
            return Err(refused("Native release does not satisfy the machine signing requirement / Das native Release erfüllt die Signaturanforderung dieses Rechners nicht"));
        }
    }
    let prior = store.selected_or_replaceable()?;
    let random = RandomState::new().hash_one(std::process::id());
    let (binary, expected, decision) = if let Some((id, digest)) = marker {
        let first = store.pair(&id, next.source.clone(), next.mode.clone())?;
        if first.dispatch_digest() != digest {
            return Err(refused("Dispatcher differs from its stored native generation"));
        }
        let decision = if first.release_digest.is_some() && next.release_digest.is_some() && first.dispatch_digest() != next.dispatch_digest() {
            Promotion::Replace
        } else {
            promotion(first.release_digest.is_some(), next.release_digest.is_some(), |incoming| {
                let Some(signature) = machine else { return false; };
                if incoming { return true; }
                let candidate = if installed { layout.executable.clone() } else { first.dispatch_binary() };
                signature(&candidate)
            })
        };
        if decision != Promotion::Keep {
            write_dispatch(&store, "pendingDispatch", &next.id, next.dispatch_digest())?;
            (next.dispatch_binary(), next.dispatch_digest().to_owned(), decision)
        } else {
            (first.dispatch_binary(), digest, decision)
        }
    } else {
        write_dispatch(&store, "nativeDispatch", &next.id, next.dispatch_digest())?;
        (next.dispatch_binary(), next.dispatch_digest().to_owned(), Promotion::Keep)
    };
    if installed && decision == Promotion::Keep { return store.activate(&next, prior.as_ref(), check); }
    if prior.is_none() { store.activate(&next, None, check)?; }
    let staged = directory.join(format!(".repo-stage-{random:016x}"));
    let file = create_file(&staged, true)?;
    let _cleanup = Scratch { path: staged.clone(), directory: false };
    inspect_binary(&binary, Some(file), platform, &expected, &mut |bytes| check(Progress::Frontend(bytes)))?;
    if machine.is_some_and(|signature| !signature(&staged)) {
        return Err(refused("Staged dispatcher does not satisfy the machine signing requirement / Der vorbereitete Starter erfüllt die Signaturanforderung dieses Rechners nicht"));
    }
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
    if decision != Promotion::Keep {
        check(Progress::Activating)?;
        write_dispatch(&store, "nativeDispatch", &next.id, next.dispatch_digest())?;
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
            [_, frontend, mode, receipt] if mode == "release" => (frontend, mode, Some(receipt)),
            _ => return Err(refused("Exact release installation inputs required; a prototype build is never published / Exakte Release-Installationseingaben erforderlich; ein Prototyp-Build wird nie veröffentlicht")),
        };
        let text = |value: &OsString| value.to_str().map(str::to_owned).ok_or_else(|| refused("Unicode installation inputs required"));
        let source = std::env::current_exe()?.canonicalize()?;
        let deadline = deadline()?;
        let release = release.map(text).transpose()?;
        let machine = identity::for_publication()?;
        let verify = |path: &Path| machine.as_ref().is_some_and(|signature| signature.matches(path));
        let machine = machine.as_ref().map(|_| &verify as &dyn Fn(&Path) -> bool);
        install(&layout()?, InstallSource { frontend: &source, frontend_digest: &text(frontend)?, release_digest: release.as_deref(), mode: &text(mode)? }, persist_path, machine, &mut |_| {
            if deadline.is_some_and(|end| Instant::now() >= end) {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Original installer invocation expired"));
            }
            Ok(())
        })
    })())
}

/// 🚪️ The stable installed entry (`repo` on the user's path) when it exists as a file: the native owner the MCP server dispatches native-owned operations through; nothing when no entry is installed.
pub fn installed_entry() -> Option<PathBuf> {
    layout().ok().map(|layout| layout.executable).filter(|path| path.is_file())
}

/// 🗂️ The root directory of the user installation, where machine-wide installer state (the single-flight lock of a stale caller's reinstall) lives.
pub fn installation_root() -> Option<PathBuf> { layout().ok().map(|layout| layout.root) }

/// 🧭️ The generation the user installation currently activates (its identifier and immutable frontend), or nothing when none is installed or the record cannot be read; any process may ask, whichever generation it runs from.
pub fn active_installation() -> Option<(String, PathBuf)> {
    let store = Store::open(&layout().ok()?.root, Platform::host()).ok()?;
    store.active().ok().flatten().map(|selected| (selected.id, selected.frontend))
}

/// 🚀️ Returns the immutable frontend for a stable installed invocation.
pub fn dispatch_installed(executable: &Path) -> io::Result<Option<PathBuf>> {
    InstalledDispatch::for_executable(executable.to_path_buf()).map(|plan| plan.map(|plan| plan.frontend().to_path_buf()))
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
    fn a_launcher_seed_at_the_public_entry_is_taken_over_wherever_it_was_installed() {
        let scratch = root("seed-takeover");
        let platform = Platform::host();
        let marker = policy()["launcherSeed"]["marker"].as_str().unwrap();
        let seed = Source::new(&scratch.path, "seed", &format!("repo launcher 1.1.0 (contract 1){marker}/runtime"));
        let foreign = Source::new(&scratch.path, "foreign", "another installer's executable");
        let next = Source::new(&scratch.path, "next", "native frontend");
        let layout = Layout { root: scratch.path.join("store"), executable: scratch.path.join("bin").join(platform.filename()), bootstrap: None };
        fs::create_dir(scratch.path.join("bin")).unwrap();
        let input = || next.input();
        fs::copy(&foreign.path, &layout.executable).unwrap();
        assert!(owned_entry(&layout, platform, &input()).unwrap_err().to_string().contains("another installer"));
        assert!(install(&layout, input(), false, None, &mut |_| Ok(())).is_err());
        assert!(digest_matches(&layout.executable, platform, &foreign.frontend));
        fs::copy(&seed.path, &layout.executable).unwrap();
        assert!(owned_entry(&layout, platform, &input()).unwrap());
        install(&layout, input(), false, None, &mut |_| Ok(())).unwrap();
        assert!(digest_matches(&layout.executable, platform, &next.frontend));
        assert!(!launcher_seed(&layout.executable, platform));
    }

    fn layout_in(scratch: &Path) -> Layout {
        let layout = Layout { root: scratch.join("store"), executable: scratch.join("bin").join(Platform::host().filename()), bootstrap: None };
        fs::create_dir_all(layout.executable.parent().unwrap()).unwrap();
        layout
    }

    #[test]
    fn an_earlier_native_command_without_an_ownership_record_is_adopted_and_replaced() {
        let scratch = root("native-adoption");
        let platform = Platform::host();
        let earlier = Source::new(&scratch.path, "earlier", "repo launcher 1.0.0 (contract 0) native");
        let next = Source::new(&scratch.path, "next", "native frontend");
        let layout = layout_in(&scratch.path);
        fs::copy(&earlier.path, &layout.executable).unwrap();
        assert!(!digest_matches(&layout.executable, platform, &next.frontend));
        assert!(owned_entry(&layout, platform, &next.input()).unwrap());
        install(&layout, next.input(), false, None, &mut |_| Ok(())).unwrap();
        assert!(digest_matches(&layout.executable, platform, &next.frontend));
        assert_eq!(Store::open(&layout.root, platform).unwrap().active().unwrap().unwrap().frontend_digest, next.frontend);
    }

    #[test]
    fn an_earlier_native_command_with_a_stale_record_is_adopted_and_replaced() {
        let scratch = root("native-stale-record");
        let platform = Platform::host();
        let recorded = Source::new(&scratch.path, "recorded", "recorded dispatcher");
        let earlier = Source::new(&scratch.path, "earlier", "repo launcher 1.0.0 (contract 0) native");
        let next = Source::new(&scratch.path, "next", "native frontend");
        let layout = layout_in(&scratch.path);
        install(&layout, recorded.input(), false, None, &mut |_| Ok(())).unwrap();
        fs::copy(&earlier.path, &layout.executable).unwrap();
        install(&layout, next.input(), false, None, &mut |_| Ok(())).unwrap();
        assert!(digest_matches(&layout.executable, platform, &recorded.frontend));
        assert_eq!(Store::open(&layout.root, platform).unwrap().active().unwrap().unwrap().frontend_digest, next.frontend);
    }

    #[test]
    fn a_foreign_executable_stays_refused_with_a_bilingual_reason() {
        let scratch = root("foreign-refusal");
        let foreign = Source::new(&scratch.path, "foreign", "repo launcher without the contract marker");
        let next = Source::new(&scratch.path, "next", "native frontend");
        let layout = layout_in(&scratch.path);
        fs::copy(&foreign.path, &layout.executable).unwrap();
        let message = install(&layout, next.input(), false, None, &mut |_| Ok(())).unwrap_err().to_string();
        assert!(message.contains("another installer") && message.contains("anderen Installationsprogramms"), "{message}");
        assert!(digest_matches(&layout.executable, Platform::host(), &foreign.frontend));
    }

    #[test]
    fn an_install_heals_unreadable_generations_and_dead_staging_instead_of_refusing() {
        let scratch = root("healed-generations");
        let platform = Platform::host();
        let next = Source::new(&scratch.path, "next", "native frontend");
        let layout = layout_in(&scratch.path);
        install(&layout, next.input(), false, None, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let held = store.active().unwrap().unwrap();
        let generations = layout.root.join(name("directory"));
        let dead = generations.join("stage-5420c84dcc4e640b");
        fs::create_dir(&dead).unwrap();
        fs::write(dead.join(platform.filename()), b"truncated").unwrap();
        for damage in [fs::write(generations.join(&held.id).join(name("receipt")), b"{\"version\":1}"), fs::write(&held.frontend, b"truncated")] {
            damage.unwrap();
            install(&layout, next.input(), false, None, &mut |_| Ok(())).unwrap();
            assert_eq!(store.active().unwrap().unwrap().frontend_digest, next.frontend);
            assert!(!dead.exists());
            verified_frontend(&store.active().unwrap().unwrap());
        }
    }

    fn verified_frontend(held: &Generation) {
        assert_eq!(sha256_hex(&fs::read(&held.frontend).unwrap()), held.frontend_digest);
    }

    #[test]
    fn concurrent_installs_never_leave_the_active_generation_missing() {
        let scratch = root("concurrent-generations");
        let platform = Platform::host();
        let layout = std::sync::Arc::new(layout_in(&scratch.path));
        let sources: Vec<_> = (0..4).map(|index| std::sync::Arc::new(Source::new(&scratch.path, &format!("next{index}"), &format!("native frontend {index}")))).collect();
        let workers: Vec<_> = sources.iter().cloned().map(|source| {
            let layout = layout.clone();
            std::thread::spawn(move || for _ in 0..3 {
                install(&layout, source.input(), false, None, &mut |_| Ok(())).unwrap();
                let store = Store::open(&layout.root, platform).unwrap();
                let held = store.active().unwrap().unwrap();
                assert!(held.frontend.is_file());
            })
        }).collect();
        for worker in workers { worker.join().unwrap(); }
        let store = Store::open(&layout.root, platform).unwrap();
        let held = store.active().unwrap().unwrap();
        assert!(held.frontend.is_file() && sources.iter().any(|source| source.frontend == held.frontend_digest));
    }

    #[test]
    fn interrupted_dispatcher_upgrade_keeps_the_old_activation_and_recovers() {
        let scratch = root("promotion");
        let platform = Platform::host();
        let old = Source::new(&scratch.path, "prototype", "original dispatcher");
        let next = Source::new(&scratch.path, "release", "new dispatcher");
        let bytes = release_receipt(&next, "a");
        let release = sha256_hex(&bytes);
        fs::write(next.path.with_file_name(release_filename()), bytes).unwrap();
        let layout = Layout { root: scratch.path.join("store"), executable: scratch.path.join("bin").join(platform.filename()), bootstrap: None };
        let input = || InstallSource { mode: "release", release_digest: Some(&release), ..next.input() };
        install(&layout, old.input(), false, None, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let original = store.active().unwrap().unwrap();
        for stopped in [1, 2] {
            let mut steps = 0;
            let error = install(&layout, input(), false, None, &mut |stage| {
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
        install(&layout, input(), false, None, &mut |_| Ok(())).unwrap();
        let active = store.active().unwrap().unwrap();
        assert_eq!(active.release_digest.as_deref(), Some(release.as_str()));
        assert_eq!(dispatcher(&store, "nativeDispatch").unwrap().unwrap().0, active.id);
        assert!(dispatcher(&store, "pendingDispatch").unwrap().is_none());
    }

    #[test]
    fn signed_publication_refuses_before_activation_and_then_replaces_an_unapproved_public_entry() {
        let scratch = root("signed-dispatch");
        let platform = Platform::host();
        let old = Source::new(&scratch.path, "old", "unapproved release dispatcher");
        let new = Source::new(&scratch.path, "new", "approved release dispatcher");
        let seal = |source: &Source, label: &str| {
            let bytes = release_receipt(source, label);
            fs::write(source.path.with_file_name(release_filename()), &bytes).unwrap();
            sha256_hex(&bytes)
        };
        let old_receipt = seal(&old, "a");
        let new_receipt = seal(&new, "b");
        let old_input = || InstallSource { mode: "release", release_digest: Some(&old_receipt), ..old.input() };
        let new_input = || InstallSource { mode: "release", release_digest: Some(&new_receipt), ..new.input() };
        let layout = layout_in(&scratch.path);
        install(&layout, old_input(), false, None, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let original = store.active().unwrap().unwrap();
        let verify = |file: &Path| digest_matches(file, platform, &new.frontend);
        let refuse_staged = |file: &Path| !file.file_name().unwrap().to_string_lossy().starts_with(".repo-stage-") && verify(file);

        assert!(install(&layout, new_input(), false, Some(&|_| false), &mut |_| Ok(())).is_err());
        assert_eq!(store.active().unwrap(), Some(original.clone()));
        assert!(dispatcher(&store, "pendingDispatch").unwrap().is_none());

        assert!(install(&layout, new_input(), false, Some(&refuse_staged), &mut |_| Ok(())).is_err());
        assert_eq!(store.active().unwrap(), Some(original));
        assert!(digest_matches(&layout.executable, platform, &old.frontend));

        install(&layout, new_input(), false, Some(&verify), &mut |_| Ok(())).unwrap();
        assert!(verify(&layout.executable));
        assert_eq!(store.active().unwrap().unwrap().frontend_digest, new.frontend);
        assert!(dispatcher(&store, "pendingDispatch").unwrap().is_none());
    }

    #[test]
    fn a_new_release_replaces_an_older_release_dispatcher() {
        let case: Value = serde_json::from_str(include_str!("🧪️tests/dispatcher-upgrade.json")).unwrap();
        let scratch = root("dispatch");
        let platform = Platform::host();
        let old = Source::new(&scratch.path, "old", case["old"].as_str().unwrap());
        let new = Source::new(&scratch.path, "new", case["frontend"].as_str().unwrap());
        let separate = Source::new(&scratch.path, "separate", case["dispatcher"].as_str().unwrap());
        let old_bytes = release_receipt(&old, "a");
        let old_digest = sha256_hex(&old_bytes);
        fs::write(old.path.with_file_name(release_filename()), old_bytes).unwrap();
        let mut receipt: Value = serde_json::from_slice(&release_receipt(&new, "b")).unwrap();
        let stem = release_policy()["dispatcherStem"].as_str().unwrap();
        let filename = if platform == Platform::Windows { format!("{stem}.exe") } else { stem.to_owned() };
        fs::copy(&separate.path, new.path.with_file_name(&filename)).unwrap();
        receipt["dispatcher"] = json!({"name":filename,"sha256":separate.frontend,"bytes":fs::metadata(&separate.path).unwrap().len()});
        let bytes = serde_json::to_vec(&receipt).unwrap();
        let digest = sha256_hex(&bytes);
        fs::write(new.path.with_file_name(release_filename()), bytes).unwrap();
        let layout = layout_in(&scratch.path);
        install(&layout, InstallSource { mode: "release", release_digest: Some(&old_digest), ..old.input() }, false, None, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let original = store.active().unwrap().unwrap();
        let input = || InstallSource { mode: "release", release_digest: Some(&digest), ..new.input() };
        assert!(install(&layout, input(), false, Some(&|_| false), &mut |_| Ok(())).is_err());
        assert_eq!(store.active().unwrap(), Some(original.clone()));
        assert!(digest_matches(&layout.executable, platform, &old.frontend));
        for stopped in [1, 2] {
            let mut steps = 0;
            let error = install(&layout, input(), false, Some(&|_| true), &mut |stage| {
                if stage == Progress::Activating { steps += 1; }
                if steps == stopped { Err(io::Error::from(io::ErrorKind::Interrupted)) } else { Ok(()) }
            }).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Interrupted);
            assert_eq!(store.active().unwrap(), Some(original.clone()));
            let expected = if stopped == 1 { &old.frontend } else { &separate.frontend };
            assert!(digest_matches(&layout.executable, platform, expected));
        }
        install(&layout, input(), false, Some(&|_| true), &mut |_| Ok(())).unwrap();
        assert_eq!(case["expect"], "separate");
        assert!(digest_matches(&layout.executable, platform, &separate.frontend));
        assert_eq!(Store::open(&layout.root, platform).unwrap().active().unwrap().unwrap().frontend_digest, new.frontend);
    }

    #[test]
    fn an_install_recreates_generations_a_collection_removed() {
        let scratch = root("collected-generation");
        let platform = Platform::host();
        let source = Source::new(&scratch.path, "native", "native frontend");
        let layout = Layout { root: scratch.path.join("store"), executable: scratch.path.join("bin").join(platform.filename()), bootstrap: None };
        let input = || source.input();
        install(&layout, input(), false, None, &mut |_| Ok(())).unwrap();
        let store = Store::open(&layout.root, platform).unwrap();
        let before = store.active().unwrap().unwrap();
        fs::remove_dir_all(layout.root.join(name("directory"))).unwrap();
        assert!(store.active().is_err());
        install(&layout, input(), false, None, &mut |_| Ok(())).unwrap();
        assert_eq!(store.active().unwrap(), Some(before));
        assert!(digest_matches(&layout.executable, platform, &source.frontend));
    }

    #[test]
    fn an_install_over_an_old_format_running_generation_replaces_it_and_never_deletes_what_runs() {
        let scratch = root("backend-store");
        let platform = Platform::host();
        let fixture: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🩹️backend-store.json")).unwrap();
        let store_root = scratch.path.join("store");
        for (path, record) in fixture["records"].as_object().unwrap() {
            let target = store_root.join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, record.to_string()).unwrap();
        }
        for (directory, names) in fixture["placeholders"].as_object().unwrap() {
            for file in names.as_array().unwrap() { fs::write(store_root.join(directory).join(file.as_str().unwrap()), b"placeholder").unwrap(); }
        }
        for file in fixture["empty"].as_array().unwrap() { fs::write(store_root.join(file.as_str().unwrap()), b"").unwrap(); }
        let store = Store::open(&store_root, platform).unwrap();
        assert!(store.selected().is_err());
        let source = Source::new(&scratch.path, "native", "native frontend");
        let layout = Layout { root: store_root.clone(), executable: scratch.path.join("bin").join(platform.filename()), bootstrap: None };
        let installed = Source::new(&scratch.path, "installed", "installed dispatcher");
        fs::create_dir_all(layout.executable.parent().unwrap()).unwrap();
        fs::copy(&installed.path, &layout.executable).unwrap();
        fs::write(store_root.join("dispatch-native.json"), json!({"version":1,"generation":"75b7d4513f9de20d75e268c261316558ebff63a25314bd31ccc3b27e900a644e","digest":installed.frontend}).to_string()).unwrap();
        install(&layout, source.input(), false, None, &mut |_| Ok(())).unwrap();
        for record in ["current.json", "dispatch.json", "dispatch-native.json"] {
            let held = store_root.join(record).exists().then(|| fs::read_to_string(store_root.join(record)).unwrap());
            assert!(held.is_none_or(|text| !fixture["records"][record].as_object().is_some_and(|old| text.contains(old["generation"].as_str().unwrap()))), "{record}");
        }
        assert!(!store_root.join("installed.json").exists());
        let running = "841f37a5fb552321d975f2b948012f2df2889d3a5cb61d101d88cd9afc1c7df9";
        let held = store_root.join(name("directory")).join(running);
        assert!(held.join("repo").exists() && held.join(name("receipt")).exists(), "the old-format running generation must stay runnable");
        assert_ne!(serde_json::from_str::<Value>(&fs::read_to_string(store_root.join(name("pointer"))).unwrap()).unwrap()["generation"], running);
        let active = store.active().unwrap().unwrap();
        assert_eq!(active.frontend_digest, source.frontend);
        assert!(digest_matches(&layout.executable, platform, &source.frontend));
    }

}
