import json
import os
import sqlite3
import subprocess
import sys
from pathlib import Path


owner, fixture, generated = (Path(value).resolve() for value in sys.argv[1:4])
cases = json.loads(fixture.read_text(encoding="utf-8"))
database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE events (step INTEGER, type TEXT, page INTEGER, last INTEGER)")
database.executemany("INSERT INTO events VALUES (?, ?, ?, ?)", [(number, *event[:3]) for number, event in enumerate(cases, 1)])
actual = database.execute("""
WITH RECURSIVE states(step, status, prefix) AS (
    VALUES (0, 'pending', 0)
    UNION ALL
    SELECT event.step,
        CASE WHEN event.type = 'invalidate' THEN 'invalid'
             WHEN previous.status = 'pending' AND previous.prefix = event.page AND event.last THEN 'sealed'
             ELSE previous.status END,
        previous.prefix + CASE WHEN event.type = 'ack' AND previous.status = 'pending'
                               AND previous.prefix = event.page THEN 1 ELSE 0 END
    FROM events AS event JOIN states AS previous ON previous.step = event.step - 1
)
SELECT present.status != previous.status OR present.prefix != previous.prefix, present.status, present.prefix
FROM states AS present JOIN states AS previous ON previous.step = present.step - 1
ORDER BY present.step
""").fetchall()
assert actual == [tuple(case[3:]) for case in cases]

harness = generated / "mesh-preview-progress-oracle.rs"
binary = generated / ("mesh-preview-progress-oracle.exe" if os.name == "nt" else "mesh-preview-progress-oracle")
rust_cases = []
for event, page, last, accepted, status, next_page in cases:
    rust_cases.append(f'    ("{event}", {page}, {str(last).lower()}, {str(accepted).lower()}, Status::{status.title()} {{ next_page: {next_page} }}),')
harness.write_text(
    f"#[path = {json.dumps(str(owner), ensure_ascii=False)}] mod progress;\n"
    "use progress::PreparedMeshPreviewStatus as Status;\n"
    "const CASES: &[(&str, u32, bool, bool, Status)] = &[\n"
    + "\n".join(rust_cases)
    + "\n];\n"
    + "fn main() {\n"
    + "    let progress = progress::PreviewProgress::default();\n"
    + "    for &(event, page, final_page, accepted, status) in CASES {\n"
    + '        let actual = if event == "ack" { progress.acknowledge(page, final_page) } else { progress.invalidate() };\n'
    + "        assert_eq!(actual, accepted);\n"
    + "        assert_eq!(progress.status(), status);\n"
    + "    }\n"
    + "}\n",
    encoding="utf-8",
)
subprocess.run([sys.argv[4], "--edition=2024", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"SQLite and actual Rust matched all {len(cases)} preview transitions.")
