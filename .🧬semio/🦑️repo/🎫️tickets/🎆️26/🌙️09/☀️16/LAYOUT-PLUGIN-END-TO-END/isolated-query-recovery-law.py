import json
from pathlib import Path
import queue
import subprocess

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/📮️plugin-call")
law = json.loads((root / "🔒️recovery-test.json").read_text())
capacity = law["capacity"]
admitted = law["admitted"]
first_parked = law["firstParked"]
reserved = law["afterRelease"]["reserved"]
parked = law["afterRelease"]["parked"]
admitted_after_release = law["admittedAfterRelease"]
oracle = queue.Queue(capacity)
for _ in range(admitted):
    oracle.put_nowait(0)
assert oracle.full()
for _ in range(admitted - first_parked):
    oracle.get_nowait()
assert oracle.qsize() == parked and reserved == 0
for _ in range(admitted_after_release):
    oracle.put_nowait(0)
assert oracle.full()

source = (root / "🔒️recovery.rs").read_text()
pool = source[source.index("const CAPACITY"):source.index("struct ParkedQuery")]
concurrent = source[source.index(" #[test]\n fn concurrent_reservations"):source.rindex("\n}")]
neutral_test = f"""
#[test]
fn accepts_neutral_recovery_law() {{
    assert_eq!(CAPACITY, {capacity});
    let pool = Pool::new();
    let mut permits: Vec<_> = (0..{admitted}).map(|_| pool.reserve().unwrap()).collect();
    assert!(pool.reserve().is_none());
    for _ in 0..{first_parked} {{
        drop(permits.pop());
        assert!(pool.reserve().unwrap().park(71u64).is_ok());
    }}
    assert!(pool.reserve().is_none());
    drop(permits);
    assert_eq!(pool.counts(), ({reserved}, {parked}));
    let permits: Vec<_> = (0..{admitted_after_release}).map(|_| pool.reserve().unwrap()).collect();
    assert!(pool.reserve().is_none());
    drop(permits);
    assert_eq!(pool.counts(), ({reserved}, {parked}));
}}
"""
program = "use std::sync::{Mutex, OnceLock, atomic::{AtomicU8, Ordering}};\n" + pool + neutral_test + concurrent
executable = Path(__file__).parent / "🗑️generated" / "isolated-query-recovery-law"
subprocess.run(
    ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--test", "-", "-o", str(executable)],
    input=program, text=True, check=True,
)
subprocess.run(["repo", "capacity", "run", "--memory=256", "--", str(executable)], check=True)
print("Independent Python queue oracle passed")
