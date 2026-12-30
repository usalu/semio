"""🔬️ Independent SQLite and list reference for persisted mutation replay and cancellation."""
import hashlib
import json
from pathlib import Path
import sqlite3

fixture = json.loads((Path(__file__).parent / "history-restore-vectors.json").read_text(encoding="utf-8"))

def digest(rows):
    encoded = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()

def changes(case):
    pages = [fixture["pages"]["baseline"].format(page=i) for i in range(1, case["pages"] + 1)]
    ops = []
    for ordinal, page in enumerate(case["order"], 1):
        after = fixture["pages"]["stamped"].format(page=page, ordinal=ordinal)
        ops.append({"page": page, "before": pages[page-1], "after": after})
        pages[page-1] = after
    return ops, pages

report = []
for case in fixture["cases"]:
    initial = [fixture["pages"]["baseline"].format(page=i) for i in range(1, case["pages"] + 1)]
    ops, expected = changes(case)
    con = sqlite3.connect(":memory:")
    con.execute("create table pages (id integer primary key, content text not null)")
    con.executemany("insert into pages values (?,?)", enumerate(initial, 1))
    for op in ops:
        cur = con.execute("update pages set content=? where id=? and content=?", (op["after"],op["page"],op["before"]))
        assert cur.rowcount == 1
    actual = [row[0] for row in con.execute("select content from pages order by id")]
    assert actual == expected
    for op in reversed(ops):
        cur = con.execute("update pages set content=? where id=? and content=?", (op["before"],op["page"],op["after"]))
        assert cur.rowcount == 1
    assert [row[0] for row in con.execute("select content from pages order by id")] == initial
    for cut in (0, 1, len(ops)//2, len(ops)-1):
        con.execute("begin") if not con.in_transaction else None
        con.execute("savepoint candidate")
        for op in ops[:cut]:
            con.execute("update pages set content=? where id=? and content=?", (op["after"],op["page"],op["before"]))
        con.execute("rollback to candidate")
        con.execute("release candidate")
        assert [row[0] for row in con.execute("select content from pages order by id")] == initial
    con.close()
    report.append({"case": case["id"], "pages": case["pages"], "operations": len(ops),
                   "initialSha256": digest(initial), "forwardSha256": digest(expected),
                   "undoSha256": digest(initial), "cancelCuts": [0,1,len(ops)//2,len(ops)-1]})
print(json.dumps(report, ensure_ascii=False, indent=2))
