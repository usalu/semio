"""🧪 Compare fixed custody accounting against SQLite and emit the actual pool."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/📮️plugin-call/🔒️recovery.rs").read_text()
pool = source[source.index("const CAPACITY:"):source.index("struct ParkedQuery")]
rows = json.loads((ticket / "query-recovery-custody.json").read_text()); db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select 8-?-?", (row["reserved"], row["parked"])).fetchone()[0]
    assert actual == row["available"]
program = '''use std::sync::{Mutex,OnceLock,atomic::{AtomicU8,Ordering}};
POOL
fn main(){
 let pool=Pool::new();let mut permits=Vec::new();assert_eq!(pool.counts(),(0,0));
 for _ in 0..CAPACITY{permits.push(pool.reserve().unwrap())}assert!(pool.reserve().is_none());assert_eq!(pool.counts(),(8,0));
 let first=permits.pop().unwrap();assert!(first.park(42u64).is_ok());assert_eq!(pool.counts(),(7,1));assert!(pool.reserve().is_none());
 drop(permits);assert_eq!(pool.counts(),(0,1));let mut more=Vec::new();for _ in 0..7{more.push(pool.reserve().unwrap())}assert!(pool.reserve().is_none());drop(more);assert_eq!(pool.counts(),(0,1));
 let concurrent=Pool::new();let successes=std::thread::scope(|scope|{let handles:Vec<_>=(0..CAPACITY*2).map(|value|{let pool=&concurrent;scope.spawn(move||match pool.reserve(){Some(permit)=>permit.park(value).is_ok(),None=>false})}).collect();handles.into_iter().map(|handle|handle.join().unwrap()).filter(|success|*success).count()});assert_eq!(successes,CAPACITY);assert_eq!(concurrent.counts(),(0,CAPACITY));
 println!("actual fixed custody reserve, full, park, release and concurrency passed");
}
'''.replace("POOL",pool)
generated = ticket / "🗑️generated"; generated.mkdir(exist_ok=True)
(generated / "query-recovery-custody.rs").write_text(program)
print("SQLite oracle passed; emitted actual custody pool")
