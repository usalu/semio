"""🌳️ Independent section-stack and SQLite preorder oracle for the neutral PSD topology vectors."""
import json
import sqlite3
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-topology.json").read_text())
model = json.loads((ticket / "psd-model-projection.json").read_text())
expected_group = next(case for case in model["cases"] if case["id"] == "group-order")
section_group = next(case for case in law["cases"] if case["id"] == "group-order")
assert [entry.split(":", 1)[1] for entry in section_group["canonical"][1:3]] == expected_group["children"]
for case in law["cases"]:
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE node(id INTEGER PRIMARY KEY, parent INTEGER, ordinal INTEGER, name TEXT)")
    stack = [None]
    counts = [0]
    events = []
    outcome = "ok"
    maximum = min(case.get("maximumDepth", 32), 32)
    if len(case["records"]) > case.get("maximumLayers", 8192):
        assert case["outcome"] == "limit" and not case["events"]
        db.close()
        continue
    for index, record in enumerate(case["records"]):
        if index == case.get("cancelAfter", -1):
            outcome = "cancelled"
            break
        section = record["section"]
        if record.get("hasGroup") or section not in (0, 1, 2, 3):
            outcome = "malformed"
            break
        if section == 3:
            if len(stack) - 1 >= maximum:
                outcome = "limit"
                break
            node = db.execute("INSERT INTO node(parent,ordinal,name) VALUES(?,?,NULL)", (stack[-1], counts[-1])).lastrowid
            counts[-1] += 1
            events.append(f"begin:{len(stack)-1}")
            stack.append(node)
            counts.append(0)
        elif section in (1, 2):
            if len(stack) == 1:
                outcome = "malformed"
                break
            node = stack.pop()
            counts.pop()
            db.execute("UPDATE node SET name=? WHERE id=?", (record["name"], node))
            events.append(f"end-{'open' if section == 1 else 'closed'}:{len(stack)-1}:{record['name']}")
        else:
            db.execute("INSERT INTO node(parent,ordinal,name) VALUES(?,?,?)", (stack[-1], counts[-1], record["name"]))
            counts[-1] += 1
            events.append(f"layer:{len(stack)-1}:{record['name']}")
    else:
        if len(stack) != 1:
            outcome = "malformed"
    assert outcome == case["outcome"] and events == case["events"], case["id"]
    if outcome == "ok":
        query = """WITH RECURSIVE tree(id,name,depth,path) AS (
          SELECT id,name,0,printf('%08d',ordinal) FROM node WHERE parent IS NULL
          UNION ALL SELECT n.id,n.name,t.depth+1,t.path||'.'||printf('%08d',n.ordinal)
          FROM node n JOIN tree t ON n.parent=t.id)
          SELECT depth,name FROM tree ORDER BY path"""
        actual = [f"{depth}:{name}" for depth, name in db.execute(query)]
        assert actual == case["canonical"], (case["id"], actual)
    db.close()
print(f"{len(law['cases'])} PSD topology vectors matched independent SQLite order")
