from pathlib import Path
import json, sqlite3, struct
root = Path.cwd()
p = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json"
row = next(row for row in json.loads(p.read_text())["requests"] if row["action"] == "begin-copy")
key = row["key"]; document = row["document"].encode(); schema = row["schema"].encode(); digest = bytes.fromhex(row["sha256"])
wire = b"SEMIOL1I" + struct.pack("<IQQQBI", key["instance"], key["activation"], key["lifetime"], key["sequence"], 6, row["extent"]) + digest + struct.pack("<HH", len(document), len(schema)) + document + schema
actual = bytes.fromhex(row["wireHex"]); assert wire == actual
db = sqlite3.connect(":memory:"); db.execute("create table observed (bytes blob, tag integer, document text, schema text)"); db.execute("insert into observed values (?, ?, ?, ?)", (actual, 6, row["document"], row["schema"]))
assert db.execute("select hex(bytes), hex(substr(bytes, 37, 1)), document, schema from observed").fetchone() == (wire.hex().upper(), "06", "donor-1", "stdio.pdf.1.7")
print("independent struct and SQLite match the neutral BeginCopy wire, tag and selected donor/schema")
