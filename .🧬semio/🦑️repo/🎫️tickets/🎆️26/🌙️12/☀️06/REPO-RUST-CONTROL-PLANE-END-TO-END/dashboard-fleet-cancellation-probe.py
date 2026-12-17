"""📊️ Exercise the live dashboard Fleet pump with archive-linked store types and an in-memory client transport."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
root = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
source = root / "🌀️daemon/📊️fleet/🦀️.rs"
fixture = root / "🧪️tests/🧫️fixtures/🌀️control-plane/fleet-cancellation.json"
compiler, sdk, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])

def archive(crate, fingerprint=None):
    rows = sorted(path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + (fingerprint or path.parent.parent.name)))
    assert len(rows) == 1, (crate, fingerprint, rows)
    return rows[0]

daemon = archive("semio_framework_repo_dashboard_daemon")
receipt = json.loads(daemon.with_suffix(".rmeta.semio-deps").read_text())
assert receipt["version"] == 1
identities = {stem.rpartition("-")[0]: (stem.rpartition("-")[2], svh) for stem, svh in receipt["dependencies"]}
libraries = {}
for alias, crate in (("dashboard_fleet", "semio_framework_repo_dashboard_fleet"),
                     ("machine_state", "semio_framework_process_machine_state"), ("serde_json", "serde_json")):
    fingerprint, svh = identities[crate]
    library = archive(crate, fingerprint)
    assert json.loads(library.with_suffix(".rmeta.semio-deps").read_text())["svh"] == svh
    libraries[alias] = library

cases = json.loads(fixture.read_text())
assert cases["version"] == 1
with sqlite3.connect(":memory:") as db:
    for row in cases["cases"]:
        actual = db.execute("""
            with state(cancelled, event, due, overdue, saved) as (values(:cancelled,:event,:due,:overdue,:saved))
            select (case when cancelled then event != 'complete' and due and overdue
                         else event != 'none' or due and (overdue or saved) end),
                   event != 'complete' or cancelled and due,
                   event = 'complete' and not cancelled,
                   cancelled and event = 'complete' and due from state
        """, {"saved": False, **row}).fetchone()
        assert actual == tuple(row.get(field, False) for field in ("receives", "pending", "reader", "fresh")), (row["name"], actual)
print(f"SQLite independently checked {len(cases['cases'])} fleet watch transitions.", flush=True)

harness = f"""
#![allow(dead_code)]
#[path = {json.dumps(str(source), ensure_ascii=False)}]
mod fleet;
mod ipc {{
    pub fn now_ms() -> u64 {{ 100000 }}
    pub enum ServerMsg {{ Fleet {{ snapshot: Box<dashboard_fleet::Snapshot> }} }}
}}
mod transport {{
    #[derive(Clone)]
    pub struct Waker;
    impl Waker {{ pub fn wake(&self) {{}} }}
    pub struct Poller;
    impl Poller {{
        pub fn new() -> std::io::Result<Self> {{ Ok(Self) }}
        pub fn waker(&self) -> Waker {{ Waker }}
    }}
    pub struct Stream;
    impl Stream {{ pub fn pair() -> std::io::Result<(Self, Self)> {{ Ok((Self, Self)) }} }}
}}
mod clients {{
    use super::{{fleet::Watch, ipc::ServerMsg, transport::Stream}};
    pub struct Client {{ pub environment: Option<Vec<(String,String)>>, pub fleet: Option<Watch> }}
    impl Client {{
        pub fn new(_:u64,_:Stream) -> Self {{ Self {{ environment:None, fleet:None }} }}
        pub fn tell(&mut self, _: &ServerMsg) {{}}
    }}
}}
"""

with tempfile.TemporaryDirectory(prefix="fleet-cancel-", dir=ticket / "🗑️generated") as directory:
    scratch = Path(directory)
    source_file, executable = scratch / "harness.rs", scratch / "check"
    source_file.write_text(harness)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    links = [f"--extern={alias}={file}" for alias, library in libraries.items() for file in (library, library.with_suffix(".rmeta"))]
    search = ["-Ldependency=" + str(folder) for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch)}
    subprocess.run([compiler, "--edition=2021", "--test", source_file, "-o", executable, *links, *search,
                    "-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker="+str(target_lib.parent/"bin/rust-lld")],
                   env=env, check=True)
    subprocess.run([executable], env=env, check=True)
