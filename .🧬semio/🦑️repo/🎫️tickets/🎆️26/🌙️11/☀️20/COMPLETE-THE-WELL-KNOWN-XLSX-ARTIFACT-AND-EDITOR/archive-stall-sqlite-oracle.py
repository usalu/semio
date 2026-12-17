import json, pathlib, sqlite3
fixture = pathlib.Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json")
data = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for row in data["cleanupGate"]:
    got = db.execute("select case when ? < 1 then \"starved\" else \"run\" end", (row["items"],)).fetchone()[0]
    assert got == row["expect"], row["id"]
for row in data["pollProgress"]:
    got = db.execute("select ? and (? or ?)", (row["paid"], row["archive"], row["replacement"])).fetchone()[0]
    assert bool(got) == row["reset"], row["id"]
turns = next(x for x in data["holds"] if x["id"] == "paid-replacement-progress-restarts-poll-wait")["turns"]
assert db.execute("select ? < ? and ? < ? and ?", (turns[0]["repeat"], 65, turns[2]["repeat"], 65, turns[1]["progress"])).fetchone()[0]
print("SQLite archive stall fixture: 7 cases passed")
