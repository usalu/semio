"""🧪 Produce an add-only native daemon regression patch without touching live source."""

import difflib
import hashlib
from pathlib import Path
import sys

source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🧪️tests/🦀️.rs")
test = r'''

/// 🧱 Check only published source journal output; heartbeat and other control records are separate.
fn source_journal_is_empty(store: &Path) -> Result<(), String> {
    let origin = store.join("v1").join("origins").join("b");
    match fs::symlink_metadata(origin.join("head.json")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect the held origin head: {error}")),
        Ok(_) => return Err("the held origin acquired a published head".to_owned()),
    }
    let segments = match fs::read_dir(origin.join("segments")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot inspect held origin segments: {error}")),
        Ok(segments) => segments,
    };
    for segment in segments {
        let entry = segment.map_err(|error| error.to_string())?;
        if entry.metadata().map_err(|error| error.to_string())?.len() != 0 {
            return Err("the held origin wrote source journal bytes".to_owned());
        }
    }
    Ok(())
}

/// ⏱️ Require visible inbound progress before accepting an empty outbound journal.
fn wait_for_held_inbound(
    path: &Path,
    expected: &str,
    marker: &Path,
    store: &Path,
    deadline: Instant,
) -> Result<(), String> {
    loop {
        source_journal_is_empty(store)?;
        let completed = matches!(fs::symlink_metadata(marker), Err(error) if error.kind() == std::io::ErrorKind::NotFound);
        if fs::read_to_string(path).is_ok_and(|text| text == expected) && completed {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("held replica did not receive and finish rebaseline".to_owned());
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// 🔁 Drive the actual native daemon twice over one persisted held worktree.
#[test]
fn held_daemon_finishes_rebaseline_and_follows_after_restart_without_source_events() {
    let _serial = crate::tests::serial();
    for name in ENTRY_VARIABLES {
        std::env::remove_var(name);
    }
    let root = scratch("publication-hold");
    let store = root.join("store");
    let first = root.join("a");
    let second = root.join("b");
    fs::create_dir(&store).unwrap();
    identity(&first, &store, "a", "0123456789abcdef0123456789abcdef").unwrap();
    identity(&second, &store, "b", "fedcba9876543210fedcba9876543210").unwrap();
    let local = second.join("should-stay-local.txt");
    fs::write(&local, "retained local bytes\n").unwrap();
    let cache = second.join(".cache").join("f");
    let hold = cache.join("publication-hold.json");
    let fence = cache.join("publication-hold-fence.json");
    let hold_text = r#"{"version":1,"held":true}"#;
    fs::write(&hold, hold_text).unwrap();
    let marker = cache.join("boot").join("rebaseline.json");
    fs::create_dir(marker.parent().unwrap()).unwrap();
    fs::write(&marker, "{}").unwrap();

    let start = |worktree: PathBuf, flag: Arc<AtomicBool>| {
        let store = store.clone();
        thread::spawn(move || {
            run(
                &Options {
                    worktree, store: Some(store), handover: false,
                    walk_seconds: Some(1), exit_after_walk: false, sealed_only: false,
                },
                &|| flag.load(Ordering::Relaxed),
                &mut |_| {},
            )
        })
    };
    let stop_left = Arc::new(AtomicBool::new(false));
    let stop_right = Arc::new(AtomicBool::new(false));
    let left = start(first.clone(), stop_left.clone());
    let mut right = Some(start(second.clone(), stop_right.clone()));
    let observed = (|| {
        let deadline = Instant::now() + Duration::from_secs(60);
        fs::write(first.join("peer-one.txt"), "peer before restart\n").map_err(|error| error.to_string())?;
        wait_for_held_inbound(&second.join("peer-one.txt"), "peer before restart\n", &marker, &store, deadline)?;
        stop_right.store(true, Ordering::Relaxed);
        join_within(right.take().unwrap(), STOP_LIMIT, "the held daemon stopping")?
            .map_err(|error| format!("held daemon failed: {error}"))?;

        if fs::read_to_string(&hold).map_err(|error| error.to_string())? != hold_text {
            return Err("publication hold did not survive shutdown".to_owned());
        }
        let latched = fs::read(&fence).map_err(|error| format!("missing durable latch: {error}"))?;
        let record: Value = serde_json::from_slice(&latched).map_err(|error| error.to_string())?;
        if record["version"] != 1 || record["held"] != true || record.as_object().map(|value| value.len()) != Some(2) {
            return Err("invalid durable publication latch".to_owned());
        }
        fs::remove_file(&hold).map_err(|error| error.to_string())?;
        stop_right.store(false, Ordering::Relaxed);
        right = Some(start(second.clone(), stop_right.clone()));
        fs::write(first.join("peer-two.txt"), "peer after restart\n").map_err(|error| error.to_string())?;
        wait_for_held_inbound(
            &second.join("peer-two.txt"), "peer after restart\n", &marker, &store,
            Instant::now() + Duration::from_secs(60),
        )?;
        if fs::read(&fence).map_err(|error| error.to_string())? != latched {
            return Err("restart changed or cleared the durable publication latch".to_owned());
        }
        Ok::<(), String>(())
    })();
    stop_left.store(true, Ordering::Relaxed);
    stop_right.store(true, Ordering::Relaxed);
    let left_result = join_within(left, STOP_LIMIT, "the peer daemon stopping");
    let right_result = right.map(|handle| join_within(handle, STOP_LIMIT, "the restarted daemon stopping"));
    observed.unwrap_or_else(|error| panic!("{error}; scratch retained at {}", root.display()));
    left_result.unwrap().unwrap();
    right_result.unwrap().unwrap().unwrap();
    source_journal_is_empty(&store).unwrap();
    assert_eq!(fs::read_to_string(&local).unwrap(), "retained local bytes\n");
    assert!(!hold.exists());
    fs::remove_dir_all(&root).unwrap();
}
'''


def main(output):
    """📦 Retain a reproducible candidate diff without changing the source."""
    raw = source.read_bytes()
    before = raw.decode()
    if "fn held_daemon_finishes_rebaseline_and_follows_after_restart_without_source_events" in before:
        raise ValueError("the hold regression already exists")
    after = before.rstrip("\n") + test
    if source.read_bytes() != raw:
        raise ValueError("native test source changed during capture")
    patch = "".join(difflib.unified_diff(
        before.splitlines(keepends=True), after.splitlines(keepends=True),
        fromfile=f"a/{source.as_posix()}", tofile=f"b/{source.as_posix()}",
    ))
    with Path(output).open("x", encoding="utf-8", newline="") as stream:
        stream.write(patch)
    print("base_sha256", hashlib.sha256(raw).hexdigest())
    print("patch_sha256", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1])
