import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("retained-first-party-exports.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    manifest = json.loads(pathlib.Path(row["manifest"]).read_text())
    actual = db.execute("select value from json_each(?) where key = ?", (json.dumps(manifest["exports"]), row["subpath"])).fetchone()
    assert actual and actual[0] == row["expected"] and (pathlib.Path(row["manifest"]).parent / actual[0]).is_file(), row
print(f"{len(rows)} first-party export identities passed")
