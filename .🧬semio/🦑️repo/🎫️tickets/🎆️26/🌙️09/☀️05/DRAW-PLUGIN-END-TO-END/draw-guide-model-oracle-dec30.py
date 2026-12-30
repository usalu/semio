"""📏️ Check proposed guide command cases against an independent SQLite model."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("draw-guide-model-cases-dec30.json").read_text())["cases"]
for case in cases:
    connection = sqlite3.connect(":memory:")
    connection.execute("create table guides (id text primary key, axis text, position real, locked integer)")
    connection.executemany("insert into guides values (:id, :axis, :position, :locked)", case["before"])
    op = case["operation"]
    current = connection.execute("select axis, position, locked from guides where id = ?", (op["id"],)).fetchone()
    if op["kind"] == "create":
        connection.execute("insert into guides values (:id, :axis, :position, :locked)", op)
        outcome = "applied"
    elif current[2]:
        outcome = "locked"
    elif op["kind"] == "delete":
        connection.execute("delete from guides where id = ?", (op["id"],))
        outcome = "applied"
    elif abs(op["position"]) > 10_000_000:
        outcome = "invalid"
    elif current[:2] == (op["axis"], op["position"]):
        outcome = "unchanged"
    else:
        connection.execute("update guides set axis = :axis, position = :position where id = :id", op)
        outcome = "applied"
    rows = [dict(id=id, axis=axis, position=position, locked=bool(locked)) for id, axis, position, locked in connection.execute("select id, axis, position, locked from guides order by id")]
    assert (outcome, rows) == (case["outcome"], case["after"]), case["name"]
    connection.close()
print(f"{len(cases)} proposed guide cases agree with SQLite")
