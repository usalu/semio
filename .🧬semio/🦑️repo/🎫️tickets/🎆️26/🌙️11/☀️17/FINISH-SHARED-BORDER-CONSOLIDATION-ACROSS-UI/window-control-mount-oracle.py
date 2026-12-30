"""🧮️ Compare native pane lifetimes with SQLite row identities."""
import json
from pathlib import Path
import subprocess
import sqlite3

elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
fixture = elements / "🏛️ShellHost/⌨️window-scope/🧪️tests/pane-mounts.json"
source = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧬️component/🦀️.rs"
api = source.read_text().split("#[derive(Default)]\npub struct WindowControlMounts", 1)[1].split("#[cfg(test)]", 1)[0]
events = json.loads(fixture.read_text())["events"]
steps = []
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE mounts (token INTEGER PRIMARY KEY AUTOINCREMENT, pane TEXT UNIQUE)")
    db.execute("CREATE TABLE issued (name TEXT PRIMARY KEY, token INTEGER NOT NULL)")
    for row in events:
        if "admit" in row:
            db.execute("INSERT OR IGNORE INTO mounts (pane) VALUES (:admit)", row)
            steps.append(f'mounts.admit({json.dumps(row["admit"])});')
        if "retire" in row:
            db.execute("DELETE FROM mounts WHERE pane = :retire", row)
            steps.append(f'mounts.retire({json.dumps(row["retire"])});')
        if "issue" in row:
            db.execute("INSERT INTO issued SELECT :issue, token FROM mounts WHERE pane = :window", row)
            steps.append(f'issued.insert({json.dumps(row["issue"])}, mounts.get({json.dumps(row["window"])}).unwrap().to_owned());')
        if "check" in row:
            result = db.execute("""
                SELECT EXISTS(SELECT 1 FROM issued JOIN mounts USING (token) WHERE name = :check AND pane = :window)
            """, row).fetchone()[0]
            assert bool(result) == row["accepted"], row
            steps.append(f'assert_eq!(mounts.accepts({json.dumps(row["window"])}, issued.get({json.dumps(row["check"])}).map(String::as_str)), {str(bool(result)).lower()});')

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "window-control-mounts.rs"
harness.write_text(
    "use std::collections::HashMap;\n#[derive(Default)]\npub struct WindowControlMounts" + api +
    "\nfn main() { let mut mounts = WindowControlMounts::default(); let mut issued = HashMap::new();\n" +
    "\n".join(steps) + "\n}"
)
executable = generated / "window-control-mounts-check"
subprocess.run(["rustc", "--edition=2024", "-o", str(executable), str(harness)], check=True)
subprocess.run([str(executable)], check=True)
print(f"{sum('check' in row for row in events)} native control decisions matched SQLite lifetime checks")
