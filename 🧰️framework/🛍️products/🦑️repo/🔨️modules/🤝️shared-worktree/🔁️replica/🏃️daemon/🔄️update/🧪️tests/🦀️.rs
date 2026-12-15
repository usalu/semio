//! 🧪️ The updater makes the binary of admitted code ready from the store, refuses a binary whose self-check fails, waits when nothing is offered and never blocks the caller.

use super::*;
use semio_framework_replica_supervisor::code as sealed;
use std::{fs, path::Path, time::{Instant, SystemTime, UNIX_EPOCH}};

const DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn scratch(label: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("update-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    path
}

fn program(path: &Path, body: &str) { fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap(); }

fn offer(store: &Path, body: &str) {
    let (root, source) = (scratch("root"), scratch("src").join("new"));
    program(&source, body);
    sealed::seal(&root, "m", DIGEST, &[(native::snapshot_name(&native::target()), source)], 1).unwrap();
    sealed::publish(&root, store, DIGEST, "origin").unwrap();
}

fn settle(updater: &mut Updater, digest: &str) -> Check {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let answer = updater.check(digest);
        if !matches!(&answer, Check::Failed { reason, again: true } if reason == "the native code is being prepared") || Instant::now() >= end { return answer; }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn an_offered_binary_that_boots_replaces_the_installed_one() {
    let (entry, store, worktree) = (scratch("entry"), scratch("store"), scratch("worktree"));
    fs::create_dir_all(native::directory(&entry)).unwrap();
    program(&native::binary(&entry), "echo old");
    offer(&store, "echo '{\"ok\":true}'");
    let mut updater = Updater::new(entry.clone(), worktree, store);
    assert!(matches!(updater.check(DIGEST), Check::Failed { again: true, .. }));
    assert!(matches!(settle(&mut updater, DIGEST), Check::Passed));
    assert_eq!(native::installed_digest(&entry).as_deref(), Some(DIGEST));
    assert!(fs::read_to_string(native::binary(&entry)).unwrap().contains("\"ok\":true"));
    assert!(matches!(updater.check(DIGEST), Check::Passed));
}

#[test]
fn an_offered_binary_that_fails_its_self_check_is_refused_and_the_old_one_stays() {
    let (entry, store, worktree) = (scratch("entry"), scratch("store"), scratch("worktree"));
    fs::create_dir_all(native::directory(&entry)).unwrap();
    program(&native::binary(&entry), "echo old");
    offer(&store, "echo '{\"ok\":false,\"error\":\"broken\"}'; exit 1");
    let mut updater = Updater::new(entry.clone(), worktree, store);
    match settle(&mut updater, DIGEST) { Check::Failed { reason, again: false } => assert!(reason.contains("broken"), "{reason}"), other => panic!("{:?}", matches!(other, Check::Passed)) }
    assert_eq!(fs::read_to_string(native::binary(&entry)).unwrap(), "#!/bin/sh\necho old\n");
    assert_eq!(native::installed_digest(&entry), None);
}

#[test]
fn nothing_offered_and_no_toolchain_waits_and_a_toolchain_builds_the_binary() {
    let (entry, store, worktree) = (scratch("entry"), scratch("store"), scratch("worktree"));
    fs::create_dir_all(native::directory(&entry)).unwrap();
    let mut updater = Updater::new(entry.clone(), worktree.clone(), store.clone());
    match settle(&mut updater, DIGEST) { Check::Failed { reason, again: true } => assert!(reason.contains("does not build"), "{reason}"), _ => panic!("expected a wait") }
    let build = serde_json::json!({"command": ["sh", "-c", "echo '#!/bin/sh' > built.sh && echo \"echo '{\\\"ok\\\":true}'\" >> built.sh && chmod +x built.sh && test -f Cargo.toml"], "output": "built.sh"});
    fs::write(native::directory(&entry).join("build.json"), build.to_string()).unwrap();
    for (path, text) in [("Cargo.toml", "[workspace]"), ("🧰️framework/a/🦀️.rs", "fn a(){}")] {
        let target = path.split('/').fold(worktree.clone(), |base, part| base.join(part));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    let digest_now = native_digest(&worktree).unwrap();
    let mut builder = Updater::new(entry.clone(), worktree, store);
    let built = settle(&mut builder, &digest_now);
    assert!(matches!(built, Check::Passed), "{:?}", match &built { Check::Failed { reason, .. } => reason.clone(), _ => String::new() });
    assert_eq!(native::installed_digest(&entry).as_deref(), Some(digest_now.as_str()));
}

#[test]
fn a_build_runs_on_the_pinned_sources_and_an_edit_of_the_worktree_during_it_cannot_reach_it() {
    let (entry, worktree) = (scratch("entry"), scratch("worktree"));
    fs::create_dir_all(native::directory(&entry)).unwrap();
    for (path, text) in [("Cargo.toml", "[workspace]"), ("🧰️framework/a/🦀️.rs", "fn a(){}"), ("🧰️framework/a/🟦️.ts", "export {}")] {
        let target = path.split('/').fold(worktree.clone(), |base, part| base.join(part));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    let wanted = native_digest(&worktree).unwrap();
    let source = pin(&entry, &worktree, &wanted).unwrap();
    assert!(!source.join("🧰️framework").join("a").join("🟦️.ts").exists());
    fs::write(worktree.join("🧰️framework").join("a").join("🦀️.rs"), "fn a(){2}").unwrap();
    assert_eq!(native_digest(&source).unwrap(), wanted);
    assert!(pin(&entry, &worktree, &wanted).is_err());
    let next = native_digest(&worktree).unwrap();
    pin(&entry, &worktree, &next).unwrap();
    fs::remove_file(worktree.join("🧰️framework").join("a").join("🦀️.rs")).unwrap();
    let last = native_digest(&worktree).unwrap();
    pin(&entry, &worktree, &last).unwrap();
    assert!(!source.join("🧰️framework").join("a").join("🦀️.rs").exists());
}

#[test]
fn the_pinned_tree_keeps_the_companion_crates_the_workspace_members_name_so_its_lock_can_be_refreshed() {
    let (entry, worktree) = (scratch("entry"), scratch("worktree"));
    fs::create_dir_all(native::directory(&entry)).unwrap();
    for (path, text) in [("Cargo.toml", "[workspace]\nmembers = [\n    \"🧰️framework/a/📦️packages/🦀️rust\",\n    \"🧰️framework/a/🧪️tests/🌱️companion/📦️packages/🦀️rust\",\n]\n"), ("🧰️framework/a/📦️packages/🦀️rust/Cargo.toml", "[package]"), ("🧰️framework/a/🧪️tests/🌱️companion/📦️packages/🦀️rust/Cargo.toml", "[lib]\npath = \"../../🦀️.rs\""), ("🧰️framework/a/🧪️tests/🌱️companion/🦀️.rs", "fn t(){}")] {
        let target = path.split('/').fold(worktree.clone(), |base, part| base.join(part));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    let wanted = native_digest(&worktree).unwrap();
    let source = pin(&entry, &worktree, &wanted).unwrap();
    assert!(source.join("🧰️framework/a/🧪️tests/🌱️companion/📦️packages/🦀️rust/Cargo.toml").is_file(), "the manifest of the companion member is pinned");
    assert!(source.join("🧰️framework/a/🧪️tests/🌱️companion/🦀️.rs").is_file(), "its library file is pinned");
    assert_eq!(native_digest(&source).unwrap(), wanted, "the digest stays that of the sources");
}
