import json, sqlite3, sys
rows = json.load(open(sys.argv[1], encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
for row in rows:
    admitted = db.execute("select ? and ? and ?", (row["source"], row["tests"], row.get("ownership", True))).fetchone()[0] == 1
    assert admitted == row["admit"], row
print(f"SQLite oracle: {len(rows)} ownership cases passed")
