import json, sqlite3, subprocess, sys

rows = json.load(open(sys.argv[1], encoding="utf-8"))
output = subprocess.check_output([sys.argv[2], "--nocapture"], text=True)
lifecycle = json.load(open(sys.argv[3], encoding="utf-8"))
seen = {}
phases = {}
for line in output.splitlines():
    if "LIFECYCLE|" in line:
        _, phase, storage, delivery = line[line.index("LIFECYCLE|"):].split("|")
        phases[phase] = (storage == "true", delivery == "true")
    if "CUSTODY|" not in line:
        continue
    _, plugin, instance, app, window, live = line[line.index("CUSTODY|"):].split("|")
    seen[(plugin, int(instance), app, window)] = live == "true"
connection = sqlite3.connect(":memory:")
assert len(seen) == len(rows)
for row in rows:
    key = row["plugin"], row["instance"], row["app"], row["window"]
    expected = bool(connection.execute("SELECT NOT (? = ? AND ? = ? AND ? = ?)", (row["plugin"], "plugin-a", row["instance"], 7, row["app"], "editor")).fetchone()[0])
    assert seen[key] == row["live"] == expected, key
assert len(phases) == len(lifecycle)
for row in lifecycle:
    expected = connection.execute("SELECT ? != 'storage', ? = 'none'", (row["replaceBefore"], row["replaceBefore"])).fetchone()
    assert phases[row["replaceBefore"]] == (row["storage"], row["delivery"]) == tuple(map(bool, expected))
print(f"{len(rows)} programs and {len(lifecycle)} lifecycle cases matched SQLite and JSON")
