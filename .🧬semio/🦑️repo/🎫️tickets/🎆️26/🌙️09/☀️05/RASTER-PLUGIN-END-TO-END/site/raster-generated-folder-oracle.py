"""📐 Compare generated-store publication outcomes with SQLite's state predicates."""
from pathlib import Path
import json
import sqlite3

fixture = json.loads(Path(__file__).with_name("raster-generated-folder.json").read_text())
with sqlite3.connect(":memory:") as db:
    for case in fixture["cases"]:
        actual = db.execute(
            "SELECT ? = 'none' AND (? IN ('exact', 'renamed') OR (? = 'none' AND ? = 'exact')), "
            "? = 'none' AND ? = 'none'",
            (case["change"], case["existing"], case["existing"], case["ack"], case["change"], case["existing"]),
        ).fetchone()
        assert actual == (case["published"], case["writes"]), case
print(f'{len(fixture["cases"])} generated folder cases agree with SQLite')
