"""⏱️ Independently evaluate finite-turn scheduling vectors with SQLite."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("poll-batching-vectors.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE turn (fuel INTEGER, retained INTEGER, stopped INTEGER)")
for case in fixture["cases"]:
    db.execute("DELETE FROM turn")
    db.execute("INSERT INTO turn VALUES (?, 0, 0)", (case["fuel"],))
    actual = []
    last_clock = case.get("startUs")
    for step in case["steps"]:
        fuel, retained, stopped = db.execute("SELECT * FROM turn").fetchone()
        if stopped:
            raise AssertionError(f"{case['id']}: extra work after stop")
        if step.get("terminal"):
            result = "terminal"
        elif step.get("cancel"):
            result = "cancel"
        elif step.get("yield") or step["fuel"] == 0:
            result = "yield"
        elif "budgetUs" in case and (last_clock is None or step.get("nowUs") is None or step["nowUs"] < last_clock):
            result = "return"
        elif "budgetUs" in case and step["nowUs"] - case["startUs"] >= case["budgetUs"]:
            result = "yield"
        elif step["retained"] != retained or step["fuel"] < fuel:
            result = "continue"
        else:
            result = "return"
        db.execute("UPDATE turn SET fuel=?, retained=?, stopped=?", (step["fuel"], step["retained"], result != "continue"))
        if "budgetUs" in case and step.get("nowUs") is not None:
            last_clock = step["nowUs"]
        actual.append(result)
    if actual != case["expected"]:
        raise AssertionError(f"{case['id']}: {actual!r} != {case['expected']!r}")
    print(f"{case['id']}: ok")
