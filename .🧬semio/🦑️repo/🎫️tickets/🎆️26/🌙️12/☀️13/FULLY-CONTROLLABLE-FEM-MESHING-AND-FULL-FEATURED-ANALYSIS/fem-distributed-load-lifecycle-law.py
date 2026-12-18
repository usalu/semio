import json
import re
import sqlite3
import sys
from pathlib import Path


if len(sys.argv) < 2:
    raise SystemExit("Pass one or more mounted distributed-load reports.")

root = Path(__file__).parent
fixtures = {
    kind: json.loads((root / name).read_text(encoding="utf-8"))
    for kind, name in (
        ("member", "fem-member-load-lifecycle.json"),
        ("boundary", "fem-distributed-load-lifecycle.json"),
    )
}
db = sqlite3.connect(":memory:")
for table in ("expected", "observed"):
    db.execute(f"CREATE TABLE {table} (step INTEGER, stage TEXT, target TEXT, load_case TEXT, field TEXT, value REAL, PRIMARY KEY (step, field))")

for filename in sys.argv[1:]:
    path = Path(filename)
    report = json.loads(path.read_text(encoding="utf-8"))
    if not report["pass"] or re.fullmatch(r"[a-f0-9]{64}", report["wasmSha256"]) is None:
        raise SystemExit(f"Invalid report {path}")
    dimension, kind, route = report["dimension"], report["kind"], report["route"]
    fixture = fixtures[kind]
    model = fixture[dimension]
    start, retargeter = str(model["start"]), str(model["retarget"])
    stages = [
        ("created", start, "caseName", 1),
        ("edited", start, "caseName", 2),
        ("retargeted", retargeter, "caseName", 2),
        ("moved", retargeter, "newCase", 2),
        ("undo", retargeter, "caseName", 2),
        ("redo", retargeter, "newCase", 2),
        ("restored", retargeter, "newCase", 2),
    ]
    expected = [
        (index, stage, target, fixture[owner], field, values[value_index])
        for index, (stage, target, owner, value_index) in enumerate(stages)
        for field, values in model["fields"].items()
    ]
    observed = [
        (index, row["stage"], row["target"], row["caseName"], field, value)
        for index, row in enumerate(report["observations"])
        for field, value in row["values"].items()
    ]
    identities = {row["id"] for row in report["observations"]}
    if len(identities) != 1 or not all(identities):
        raise SystemExit(f"Unexpected retained load identity in {path}")
    for table, rows in (("expected", expected), ("observed", observed)):
        db.execute(f"DELETE FROM {table}")
        db.executemany(f"INSERT INTO {table} VALUES (?, ?, ?, ?, ?, ?)", rows)
    missing = db.execute("SELECT * FROM expected EXCEPT SELECT * FROM observed").fetchall()
    extra = db.execute("SELECT * FROM observed EXCEPT SELECT * FROM expected").fetchall()
    if missing or extra:
        raise SystemExit(f"{path} expected {missing}; observed {extra}")
    print(f"PASS {dimension} {kind} {route}: exact vector, target, case and identity through history")
