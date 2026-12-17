from pathlib import Path
import json
import sqlite3

fixture = json.loads(Path(__file__).with_name("retained-download-paid-fixture.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("create table receipt (payload blob not null, filename text not null, mime text not null)")
db.execute("insert into receipt values (?, ?, ?)", (fixture["payload"].encode(), fixture["filename"], fixture["mime"]))
row = db.execute("select length(payload), length(cast(filename as blob)) + length(cast(mime as blob)), hex(payload) from receipt").fetchone()
assert row == (fixture["expectedPayloadBytes"], fixture["expectedMetadataBytes"], "61636B2D666978747572650A"), row
assert 0 < row[0] <= fixture["pageBytes"]
print("sqlite receipt: 12 payload bytes, 21 metadata bytes, one 4096-byte page")
