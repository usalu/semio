import base64
import json
import sqlite3
import sys
from pathlib import Path
cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
expected = "data:image/png;base64," + base64.b64encode(bytes(range(4))).decode("ascii")
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE images(href TEXT, width REAL, height REAL, painted INTEGER)")
    for case in cases:
        db.execute("DELETE FROM images")
        db.executemany("INSERT INTO images VALUES (:href, :width, :height, :painted)", case["images"])
        present, positive = db.execute("SELECT COUNT(*), SUM(width > 0 AND height > 0) FROM images WHERE painted AND href = ?", (expected,)).fetchone()
        assert (present == 1 and positive == 1) == case["accepted"], case["name"]
print(f"{len(cases)} independent exact SVG Original cases")
