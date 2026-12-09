//! 🧪️ The attach primitive against its schema and its TypeScript twin: the probe verdict, the refusal of ASIF while wedged, the hdiutil fallback and the commands.
use semio_framework_native_image_attach::{attach, command, ensure_markers, forget, Attempt, Markers};
use std::{cell::RefCell, sync::Mutex, time::Duration};

static SERIAL: Mutex<()> = Mutex::new(());

fn script(wedged: bool, calls: &RefCell<Vec<String>>) -> impl Fn(&str, &[String], Duration) -> Attempt + '_ {
    move |program, args, _| {
        calls.borrow_mut().push(format!("{program} {}", args.join(" ")));
        if args.iter().any(|arg| arg == "--help") { return if wedged { Attempt::TimedOut } else { Attempt::Done(String::new()) }; }
        Attempt::Done(String::new())
    }
}

#[test]
fn a_healthy_daemon_attaches_with_diskutil() {
    let _guard = SERIAL.lock().unwrap(); forget();
    let calls = RefCell::new(Vec::new()); let run = script(false, &calls);
    assert_eq!(attach(&run, "/m", "/i.dmg", Duration::from_secs(90)), Ok(()));
    assert_eq!(calls.borrow().last().unwrap(), "/usr/sbin/diskutil image attach --nobrowse --mountOptions owners --mountPoint /m /i.dmg");
}

#[test]
fn a_wedged_daemon_attaches_udrw_with_hdiutil_and_refuses_asif() {
    let _guard = SERIAL.lock().unwrap(); forget();
    let calls = RefCell::new(Vec::new()); let run = script(true, &calls);
    assert_eq!(attach(&run, "/m", "/i.dmg", Duration::from_secs(90)), Ok(()));
    assert_eq!(calls.borrow().last().unwrap(), "/usr/bin/hdiutil attach -nobrowse -owners on -mountpoint /m /i.dmg");
    let refused = attach(&run, "/m", "/i.asif", Duration::from_secs(90)).unwrap_err();
    assert!(refused.contains("nativeBuild.storagekit-wedged") && refused.contains("sudo killall storagekitd"));
    assert_eq!(calls.borrow().len(), 2, "the verdict is remembered, no second probe");
}

#[test]
fn the_commands_equal_the_typescript_ones() {
    assert_eq!(command("/m", "/i.dmg", true).1, ["attach", "-nobrowse", "-owners", "on", "-mountpoint", "/m", "/i.dmg"]);
}

fn scratch(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("semio-markers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_declared_markers_are_created_at_a_volume_root_idempotently() {
    let root = scratch("ensure");
    let declared = vec![".fseventsd/no_log".to_owned(), ".metadata_never_index".to_owned()];
    assert_eq!(ensure_markers(&root), Markers { created: declared.clone(), present: Vec::new(), failed: Vec::new() });
    assert_eq!(ensure_markers(&root), Markers { created: Vec::new(), present: declared.clone(), failed: Vec::new() });
    for marker in &declared { let meta = std::fs::symlink_metadata(root.join(marker)).unwrap(); assert!(meta.is_file() && meta.len() == 0, "{marker}"); }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_missing_root_and_a_foreign_entry_are_reported_by_code() {
    let root = scratch("foreign");
    assert_eq!(ensure_markers(&root.join("absent")).failed.iter().map(|row| row.1.as_str()).collect::<Vec<_>>(), ["ENOENT"]);
    let blocked = root.join("blocked");
    std::fs::create_dir_all(blocked.join(".metadata_never_index")).unwrap();
    let result = ensure_markers(&blocked);
    assert_eq!(result.created, [".fseventsd/no_log"]);
    assert_eq!(result.failed, [(".metadata_never_index".to_owned(), "EEXIST".to_owned())]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_successful_attach_ensures_the_markers_at_the_mount_and_a_failed_one_does_not() {
    let _guard = SERIAL.lock().unwrap(); forget();
    let (ok, refused) = (scratch("attached"), scratch("refused"));
    let calls = RefCell::new(Vec::new()); let run = script(false, &calls);
    assert_eq!(attach(&run, ok.to_str().unwrap(), "/i.dmg", Duration::from_secs(90)), Ok(()));
    assert!(ok.join(".fseventsd/no_log").is_file() && ok.join(".metadata_never_index").is_file());
    let failing = |program: &str, args: &[String], _: Duration| if args.iter().any(|arg| arg == "--help") || program.is_empty() { Attempt::Done(String::new()) } else { Attempt::Failed("Failed to mount".to_owned()) };
    assert!(attach(&failing, refused.to_str().unwrap(), "/i.dmg", Duration::from_secs(90)).is_err());
    assert!(!refused.join(".metadata_never_index").exists());
    for path in [ok, refused] { std::fs::remove_dir_all(path).unwrap(); }
}
