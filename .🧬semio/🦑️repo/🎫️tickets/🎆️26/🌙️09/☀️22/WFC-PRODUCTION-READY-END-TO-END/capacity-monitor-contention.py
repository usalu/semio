from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tomllib

root = Path(__file__).parent
rows = json.loads((root / "capacity-monitor-contention.json").read_text())
with sqlite3.connect(":memory:") as db:
    independent = db.execute("""
        SELECT CASE
            WHEN value ->> 0 = 'invalid' THEN 'invalid'
            WHEN value ->> 1 >= 40 THEN 'timed-out'
            ELSE 'live'
        END FROM json_each(?) ORDER BY CAST(key AS INTEGER)
    """, (json.dumps(rows),)).fetchall()
assert independent == [(row[2],) for row in rows]
owner = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs").read_text()
start = owner.index("    fn apply(&self, pulse: &mut Pulse")
end = owner.index("\n}\n\nimpl HeldAdmission", start)
fixtures = ",".join(f'("{event}",{elapsed},"{outcome}")' for event, elapsed, outcome in rows)
rust = """use std::{io, time::{Duration, Instant}};
struct Pulse { lost: Option<io::Error>, released: bool, next: Instant, checked: Instant, revision: u64, heartbeat: Instant, readings: Option<Vec<(u64,u64)>>, preempted: bool }
struct Policy { poll: Duration, custody_lost: Duration }
struct Reservation;
struct Checked { revision: u64, released: bool, reading: Option<(u64,u64)>, preempted: bool, reservation: Reservation }
struct Receipt(Option<io::ErrorKind>);
impl Receipt {
    fn check(&self, _: &Policy, _: (), _: bool, _: u64, _: &dyn Fn() -> bool) -> io::Result<Option<Checked>> {
        self.0.map_or(Ok(None), |kind| Err(kind.into()))
    }
}
struct Runtime<'a> { receipt: Receipt, policy: &'a Policy, observe: (), stop: fn() -> Option<()> }
impl Runtime<'_> {
APPLY
}
fn main() {
    for (event, elapsed, expected) in [FIXTURES] {
        let now = Instant::now();
        let error = match event { "contended" => Some(io::ErrorKind::WouldBlock), "invalid" => Some(io::ErrorKind::InvalidData), _ => None };
        let mut pulse = Pulse { lost: None, released: false, next: now, checked: now, revision: 1, heartbeat: now, readings: None, preempted: false };
        let policy = Policy { poll: Duration::from_millis(5), custody_lost: Duration::from_millis(40) };
        let runtime = Runtime { receipt: Receipt(error), policy: &policy, observe: (), stop: || None };
        assert!(runtime.apply(&mut pulse, now + Duration::from_millis(elapsed), false).is_none());
        assert_eq!(pulse.checked, now);
        assert_eq!(pulse.next, now + Duration::from_millis(elapsed + 5));
        let actual = match pulse.lost.map(|error| error.kind()) {
            None => "live", Some(io::ErrorKind::TimedOut) => "timed-out", Some(io::ErrorKind::InvalidData) => "invalid", _ => "unexpected-failure",
        };
        assert_eq!(actual, expected, "{event} at {elapsed}ms");
    }
}
""".replace("APPLY", owner[start:end]).replace("FIXTURES", fixtures)
out = root / "🗑️generated"
source = out / "capacity-monitor-contention.rs"
executable = out / ("capacity-monitor-contention.exe" if os.name == "nt" else "capacity-monitor-contention")
source.write_text(rust)
repo = os.environ.get("SEMIO_REPO_BIN", "repo")
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
subprocess.run([repo, "capacity", "run", "--memory=256", "--", "rustup", "run", channel, "rustc", "--edition=2021", source, "-o", executable], check=True)
subprocess.run([executable], check=True)
print(f"{len(rows)} exact custody-monitor outcomes agree with SQLite")
