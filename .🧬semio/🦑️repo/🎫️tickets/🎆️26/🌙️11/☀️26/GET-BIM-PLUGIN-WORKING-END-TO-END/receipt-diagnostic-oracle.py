import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("receipt-diagnostic-fixture.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
for case in cases:
    row = db.execute("select case when ? >= ? and ? >= ? - ? then ? - (? - ?) end", (case["after"],case["before"],case["whole"],case["after"],case["before"],case["whole"],case["after"],case["before"])).fetchone()[0]
    assert (row is not None) == case["valid"]
    if row is not None:
        assert row == case["remaining"]
print(f"SQLite receipt arithmetic: {len(cases)} cases passed")
