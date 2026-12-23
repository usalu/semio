"""🧮️ Reference answer of `replica-memory-rows-fixture.json`. Usage: python3 -I replica-memory-rows-oracle.py <fixture.json>"""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
rule = fixture["drop"]

def dropped(path, register, manifest, queued):
    return path.startswith(rule["prefix"]) and register == manifest == rule["operation"] and not queued

for case in fixture["cases"]:
    assert dropped(case["path"], case["register"], case["manifest"], case["queued"]) == case["dropped"], case

churn = fixture["churn"]
rows = {f"src/{n}.rs": "put" for n in range(churn["sources"])}
bounded = dict(rows)
for turn in range(churn["rounds"]):
    for n in range(churn["objects"]):
        path = f".git/objects/{turn:04x}/{n:04x}"
        rows[path] = bounded[path] = "delete"
    bounded = {path: op for path, op in bounded.items() if not dropped(path, op, op, False)}
assert len(rows) == fixture["expected"]["rowsWithoutDrop"], len(rows)
assert len(bounded) == fixture["expected"]["rowsWithDrop"], len(bounded)
print("ok", len(rows), "->", len(bounded))
