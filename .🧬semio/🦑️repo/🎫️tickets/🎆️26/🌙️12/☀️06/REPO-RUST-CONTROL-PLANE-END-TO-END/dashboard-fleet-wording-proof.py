"""📊 Check the exact Fleet diagnosis branch and authored setup labels with an isolated Rust probe."""
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
terminal = dashboard / "🖥️terminal"
fixture = terminal / "🧪️tests/🔬️unit/📊️fleet/🩺️worker-observation.json"
catalogue = (terminal / "🌐️labels/🦀️.rs").read_text()
view = (terminal / "👁️fleet-view/🦀️.rs").read_text()
start = view.index("        let health = match snapshot.store")
branch = view[start:view.index("\n        lines.push(Line::plain(health.fill", start)]
label = {}
for key in ("fleet_worker_health", "fleet_worker_health_saved", "fleet_col_ready", "fleet_col_beat", "fleet_total_ready"):
    label[key] = re.search(rf'^\s*{key}: "([^"]+)", "([^"]+)";$', catalogue, re.M).groups()
cases = json.loads(fixture.read_text())["cases"]
states = {"available":"Available","saved_refreshing":"SavedRefreshing","saved_unavailable":"SavedUnavailable","partial":"Partial"}
rust = lambda value: json.dumps(value, ensure_ascii=False)
rows = []
with sqlite3.connect(":memory:") as oracle:
    for case in cases:
        saved = bool(oracle.execute("select ? in ('saved_refreshing','saved_unavailable')",(case["store"],)).fetchone()[0])
        assert saved == case["saved"]
        for index, language in enumerate(("en", "de")):
            current, historical = (label[key][index] for key in ("fleet_worker_health", "fleet_worker_health_saved"))
            state = ("ready","bereit")[index]
            rows.append(f'(StoreState::{states[case["store"]]}, {rust(current)}, {rust(historical)}, {rust(state)}, {rust(case["strings"][language])})')
    for index, language in enumerate(("en", "de")):
        golden = (dashboard / f"🧪️tests/🧫️fixtures/📊️fleet/overview-{language}.txt").read_text().splitlines()
        ready = label["fleet_col_ready"][index]
        beat = label["fleet_col_beat"][index]
        total = label["fleet_total_ready"][index].replace("{ready}","1").replace("{total}","3")
        assert len(ready) <= 26 and len(beat) <= 10
        assert golden[2][11:48] == f"{ready:<26} {beat:<10}"
        assert golden[3][11:37] == f"{total:<26}"

harness = f"""
#[derive(Clone, Copy)]
enum StoreState {{ Available, SavedRefreshing, SavedUnavailable, Partial }}
struct Snapshot {{ store: StoreState }}
struct Labels {{ fleet_worker_health: &'static str, fleet_worker_health_saved: &'static str }}

#[test]
fn observed_health_matches_exact_bilingual_vectors() {{
    let rows = [{','.join(rows)}];
    for (store, current, historical, state, expected) in rows {{
        let text = Labels {{ fleet_worker_health: current, fleet_worker_health_saved: historical }};
        let snapshot = Snapshot {{ store }};
        {branch}
        assert_eq!(health.replace("{{state}}", state).replace("{{attempts}}", "2"), expected);
    }}
}}
"""
with tempfile.TemporaryDirectory(prefix="fleet-wording-", dir=ticket / "🗑️generated") as work:
    private = Path(work)
    exe = private / ("probe.exe" if os.name == "nt" else "probe")
    environment = {**os.environ,"TMPDIR":work,"TMP":work,"TEMP":work}
    compiler = Path(sys.argv[1]).resolve(strict=True)
    subprocess.run([compiler,"--test","--edition=2021","-o",exe,"-"],input=harness,text=True,env=environment,check=True)
    subprocess.run([exe],env=environment,check=True)
print("8 exact bilingual diagnosis vectors, 4 SQLite policy rows and 2 overview label alignments.")
