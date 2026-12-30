"""🔎️ Checks worksheet search fixtures with SQLite substring and equality."""
import json
from pathlib import Path
import sqlite3
import sys

root = Path(sys.argv[1])
matches = json.loads((root / "matches.json").read_text())
engagement = json.loads((root / "engagement.json").read_text())

with sqlite3.connect(":memory:") as db:
    db.create_function("unicode_scalar_lower", 1, lambda text: "".join(char.lower() for char in text))
    search = """with input(query, text, sensitive, entire) as (values (?, ?, ?, ?)),
    normalized as (
      select case when sensitive then query else unicode_scalar_lower(query) end as q,
             case when sensitive then text else unicode_scalar_lower(text) end as t,
             entire from input
    )
    select case when entire then t = q else instr(t, q) > 0 end from normalized"""
    for case in matches:
        params = (case["query"], "".join(case["parts"]), case["matchCase"], case["wholeCell"])
        assert db.execute(search, params).fetchone()[0] == case["expected"], case
    placeholders = db.execute("select printf('Find in %s', ?), printf('In %s suchen', ?)", (engagement["sheetName"],) * 2).fetchone()
    assert placeholders == (engagement["en"], engagement["de"])
    print(f"{len(matches)} fragmented match vectors and both localized worksheet labels agree")
