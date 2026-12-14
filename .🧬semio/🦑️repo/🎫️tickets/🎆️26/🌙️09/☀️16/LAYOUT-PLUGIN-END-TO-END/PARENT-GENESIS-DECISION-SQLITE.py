import copy
import json
import pathlib
import sqlite3

fixture = json.loads((pathlib.Path(__file__).parent / "PARENT-GENESIS-DECISION-PROPOSAL-CASES.json").read_text())
for case in fixture["replay"]:
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE decisions (scope TEXT, operation TEXT, body TEXT NOT NULL, PRIMARY KEY(scope, operation)); CREATE TABLE parent_edges (scope TEXT, operation TEXT, body TEXT NOT NULL, PRIMARY KEY(scope, operation)); CREATE TABLE children (scope TEXT, operation TEXT, body TEXT NOT NULL, PRIMARY KEY(scope, operation));")
    results = []
    for step in case["steps"]:
        decision = copy.deepcopy(fixture["base"])
        if step == "changedTransaction": decision["parent"]["transaction"] = "dHgtMg=="
        if step == "changedGenesis": decision["child"]["pack"] = "b3RoZXI="
        if step == "foreignActor": decision["actor"] = "actor-2"
        if step == "foreignSession": decision["session"] = "session-2"
        if step == "mismatchedEdge": decision["parent"]["edge"]["child"] = "foreign"
        if step == "staleCheckpoint": decision["parent"]["checkpoint"] = "c" * 64
        body = json.dumps(decision, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        key = (decision["scope"], decision["operation"])
        existing = db.execute("SELECT body FROM decisions WHERE scope=? AND operation=?", key).fetchone()
        if existing:
            results.append("same" if existing[0] == body else "conflict")
            continue
        if step == "cancelBefore":
            results.append("cancelled")
            continue
        edge, child = decision["parent"]["edge"], decision["child"]
        if decision["parent"]["checkpoint"] != fixture["base"]["parent"]["checkpoint"] or any(edge[k] != child[k] for k in ("child", "artifact", "dialect")):
            results.append("refused")
            continue
        db.execute("BEGIN")
        db.execute("INSERT INTO decisions VALUES (?, ?, ?)", (*key, body))
        db.execute("INSERT INTO parent_edges VALUES (?, ?, ?)", (*key, json.dumps(edge, sort_keys=True)))
        db.execute("INSERT INTO children VALUES (?, ?, ?)", (*key, json.dumps(child, sort_keys=True)))
        if step == "failBeforeCommit":
            db.rollback()
            results.append("aborted")
        else:
            db.commit()
            results.append("unknown" if step == "unknownAfterCommit" else "committed")
    counts = [db.execute("SELECT count(*) FROM " + table).fetchone()[0] for table in ("decisions", "parent_edges", "children")]
    assert results == case["expected"], (case["id"], results)
    assert counts == [case["visible"]] * 3, (case["id"], counts)
    db.close()
print("SQLite: %d proposal replay cases passed" % len(fixture["replay"]))
