import json, sqlite3, sys
rows = json.load(open(sys.argv[1], encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
for row in rows:
    expected = db.execute("SELECT ? = 'current' AND ? = 'correct' AND ? = 'correct'", (row["identity"], row["group"], row["door"])).fetchone()[0] == 1
    assert expected == row["accepted"], row
print(f"SQLite oracle: {len(rows)} vectors passed")
