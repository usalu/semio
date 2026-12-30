"""🧪 Add a sync-off scenario to the unapplied native daemon regression patch."""

import difflib
import hashlib
from pathlib import Path
import runpy

ticket = Path(__file__).parent
fixture = runpy.run_path(str(ticket / 'hold-native-boot-check.py'))
source = fixture['source']
before = source.read_bytes()
test = r'''

/// ⏸️ Observes the latch without changing an explicitly paused replica.
#[test]
fn held_sync_off_daemon_latches_without_enabling_sync_or_publishing() {
    let _serial = crate::tests::serial();
    for name in ENTRY_VARIABLES { std::env::remove_var(name); }
    let root = scratch("hold-sync-off");
    let store = root.join("store");
    let worktree = root.join("b");
    fs::create_dir(&store).unwrap();
    identity(&worktree, &store, "b", "fedcba9876543210fedcba9876543210").unwrap();
    let cache = worktree.join(".cache").join("f");
    let sync = cache.join("sync.json");
    let hold = cache.join("publication-hold.json");
    let latch = cache.join("publication-hold-fence.json");
    let off = r#"{"version":1,"enabled":false}"#;
    fs::write(&sync, off).unwrap();
    fs::write(&hold, r#"{"version":1,"held":true}"#).unwrap();
    fs::write(worktree.join("private.txt"), "not published\n").unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let target = worktree.clone();
    let peer = store.clone();
    let runner = thread::spawn(move || run(
        &Options { worktree: target, store: Some(peer), handover: false, walk_seconds: Some(1), exit_after_walk: false, sealed_only: false },
        &|| flag.load(Ordering::Relaxed), &mut |_| {},
    ));
    let deadline = Instant::now() + Duration::from_secs(60);
    while !latch.exists() && Instant::now() < deadline { thread::sleep(Duration::from_millis(50)); }
    stop.store(true, Ordering::Relaxed);
    let joined = join_within(runner, STOP_LIMIT, "the paused held daemon stopping");
    joined.unwrap().unwrap();
    assert_eq!(fs::read_to_string(&sync).unwrap(), off);
    assert_eq!(fs::read_to_string(&latch).unwrap(), r#"{"version":1,"held":true}"#);
    source_journal_is_empty(&store).unwrap();
    assert_eq!(fs::read_to_string(worktree.join("private.txt")).unwrap(), "not published\n");
    fs::remove_dir_all(&root).unwrap();
}
'''
after = before.decode().rstrip('\n') + fixture['test'] + test
if source.read_bytes() != before:
    raise RuntimeError('source changed during capture')
patch = ''.join(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(source), tofile='b/' + str(source)))
output = ticket / '🗑️generated/native-owner-turn-tests.patch'
output.write_text(patch)
print('input sha256', hashlib.sha256(before).hexdigest())
print('patch sha256', hashlib.sha256(patch.encode()).hexdigest())
