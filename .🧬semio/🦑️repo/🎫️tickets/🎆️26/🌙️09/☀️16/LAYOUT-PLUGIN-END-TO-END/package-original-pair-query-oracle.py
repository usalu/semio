"""🧪 Check the original-pair ownership fixture with an independent SQLite query."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).parent.joinpath(*[".."] * 7)
fixture = json.loads((root / "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🧪️tests/🔬️unit/🔣️original-pair-query.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("create table originals(document text, link text, address blob, primary key(document, link))")
    db.execute("insert into originals values (?, ?, ?)", (fixture["document"], fixture["link"], bytes.fromhex(fixture["address"])))
    for case in fixture["cases"]:
        actual = db.execute(
            "select case when ? = 0 or ? <> ? then 'refused' when exists(select 1 from originals where document = ? and link = ? and length(address) = 32) then 'available' else 'absent' end",
            (case.get("maximumPairBytes", 1), case["document"], fixture["document"], case["document"], case["link"]),
        ).fetchone()[0]
        assert actual == case["expected"], case["id"]
print(f"{len(fixture['cases'])} exact pair query outcomes matched SQLite")
