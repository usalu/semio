from pathlib import Path
import hashlib
import json
import re
import sqlite3

inventory = json.loads(Path(__file__).with_name("retained-library-test-inventory.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table sources (mode text, path text, kind text, bytes integer)")
for mode, result in inventory["results"].items():
    for item in result["files"]:
        data = Path(item["path"]).read_bytes()
        assert len(data) == item["bytes"]
        assert hashlib.sha256(data).hexdigest() == item["sha256"]
        if item["laws"]:
            actual = re.findall(r"#\[test\]\s*(?:#\[[^\]]+\]\s*)*(?:pub(?:\([^)]*\))?\s+)?fn\s+(\w+)", data.decode())
            assert actual == item["laws"]
        db.execute("insert into sources values (?,?,?,?)", (mode, item["path"], item["kind"], item["bytes"]))
    total, count = db.execute("select sum(bytes),count(*) from sources where mode=? and kind != 'embedded'", (mode,)).fetchone()
    assert (total,count) == (result["counts"]["bytes"],result["counts"]["files"])
assert sum(len(row["laws"]) for row in inventory["results"]["test"]["files"]) == 38
print("inventory matches source identities and 38 named test functions")
