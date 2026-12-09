"""🧮️ Independent oracle of the native storage journal charge: replays the language-agnostic cases in an in-memory SQLite ledger and prints, per case name, [used bytes, refused]. It shares no code with the TypeScript or Rust implementation."""
import json, sqlite3, sys

fixture = json.load(open(sys.argv[1]))
answers = {}
for case in fixture["cases"]:
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE allocations(id TEXT PRIMARY KEY, bytes INTEGER NOT NULL, phase TEXT NOT NULL)")
    refused = False
    for event in case["events"]:
        used = db.execute("SELECT COALESCE(SUM(bytes),0) FROM allocations").fetchone()[0]
        if event["type"] == "reserved":
            if used + event["allocation"]["bytes"] > fixture["capacity"]:
                refused = True
                break
            db.execute("INSERT INTO allocations VALUES(?,?,'reserved')", (event["allocation"]["id"], event["allocation"]["bytes"]))
        elif event["type"] == "retired":
            db.execute("DELETE FROM allocations WHERE id=?", (event["id"],))
        else:
            db.execute("UPDATE allocations SET phase=? WHERE id=?", (event["type"], event["id"]))
    answers[case["name"]] = [db.execute("SELECT COALESCE(SUM(bytes),0) FROM allocations").fetchone()[0], refused]
print(json.dumps(answers, sort_keys=True))
