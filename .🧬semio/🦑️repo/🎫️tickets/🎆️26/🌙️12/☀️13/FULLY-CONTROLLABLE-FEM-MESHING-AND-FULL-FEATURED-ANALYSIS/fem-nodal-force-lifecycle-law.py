import json
import re
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(__file__).with_name("fem-nodal-force-lifecycle.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE expected (
    step INTEGER PRIMARY KEY,
    stage TEXT NOT NULL,
    owner TEXT NOT NULL,
    node TEXT NOT NULL,
    dof TEXT NOT NULL,
    force REAL NOT NULL
);
CREATE TABLE observed (
    step INTEGER PRIMARY KEY,
    stage TEXT NOT NULL,
    owner TEXT NOT NULL,
    node TEXT NOT NULL,
    dof TEXT NOT NULL,
    force REAL NOT NULL
);
""")
if len(sys.argv) < 2:
    raise SystemExit("Pass one or more mounted nodal-force reports.")

lanes = set()
for filename in sys.argv[1:]:
    path = Path(filename)
    report = json.loads(path.read_text(encoding="utf-8"))
    dimension, route = report["dimension"], report["route"]
    if not report["pass"] or re.fullmatch(r"[a-f0-9]{64}", report["wasmSha256"]) is None or (dimension, route) in lanes:
        raise SystemExit(f"Invalid or duplicate mounted report {path}")
    lanes.add((dimension, route))
    model = fixture[dimension]
    source, destination = fixture["source"], fixture["destination"]
    owner = model["node"]
    next_owner = model["newNode"]
    dof, next_dof = model["dof"], fixture["dofAfter"]
    initial = model["force"] if route == "existing" else fixture["createdForce"]
    force = model["editedForce"]
    rows = [
        ("initial nodal force", source, owner, dof, initial),
        ("edited exact force", source, owner, dof, force),
        ("changed the force direction", source, owner, next_dof, force),
        ("retargeted the force to another node", source, next_owner, next_dof, force),
        ("moved the force without losing selection", destination, next_owner, next_dof, force),
        ("Undo restored the source case and selection", source, next_owner, next_dof, force),
        ("Redo restored the destination case and selection", destination, next_owner, next_dof, force),
        ("Undo restored the force identity and all authored fields", destination, next_owner, next_dof, force),
    ]
    actual = [
        (row["stage"], cells["owner"], cells["node"].split()[0], cells["dof"], float(cells["force"]))
        for row in report["observations"] for cells in [row["actual"]]
    ]
    identities = {row["actual"]["id"] for row in report["observations"]}
    if len(identities) != 1 or not all(identities) or ((model["id"] in identities) != (route == "existing")):
        raise SystemExit(f"Unexpected force identity in {path}")
    if route == "inspector" and "cancelled the Inspector draft without creating a load" not in report["steps"]:
        raise SystemExit(f"Missing draft cancellation in {path}")
    counts = report["sourceLoadCounts"]
    expected_delta = {"existing": [], "command": [1], "inspector": [0, 1]}[route]
    expected_count = 0 if route == "existing" else len(expected_delta) + 1
    if len(counts) != expected_count or any(count < 0 for count in counts) or [count - counts[0] for count in counts[1:]] != expected_delta:
        raise SystemExit(f"Unexpected load case counts in {path}: {counts}")
    if "deleted the force" not in report["steps"]:
        raise SystemExit(f"Missing deletion in {path}")
    db.execute("DELETE FROM expected")
    db.execute("DELETE FROM observed")
    db.executemany("INSERT INTO expected VALUES (?, ?, ?, ?, ?, ?)", [(i, *row) for i, row in enumerate(rows)])
    db.executemany("INSERT INTO observed VALUES (?, ?, ?, ?, ?, ?)", [(i, *row) for i, row in enumerate(actual)])
    missing = db.execute("SELECT * FROM expected EXCEPT SELECT * FROM observed").fetchall()
    extra = db.execute("SELECT * FROM observed EXCEPT SELECT * FROM expected").fetchall()
    if missing or extra:
        raise SystemExit(f"{path} expected {missing}; observed {extra}")
    print(f"PASS {dimension} {route}: exact force, direction, node, case, and identity through history")
