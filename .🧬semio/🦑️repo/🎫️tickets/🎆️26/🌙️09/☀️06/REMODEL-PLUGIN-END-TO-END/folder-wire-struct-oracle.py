from pathlib import Path
import json, struct
root = Path(__file__).resolve().parents[7]
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json"
rows = json.loads(source.read_text())["requests"]
for row in rows:
    key, action = row["key"], row["action"]
    out = b"SEMIOL1I" + struct.pack("<IQQQB", key["instance"], int(key["activation"]), int(key["lifetime"]), int(key["sequence"]), {"begin": 1, "begin-copy": 6, "page": 2, "finish": 3, "publish": 4, "cancel": 5}[action])
    if action in ("begin", "begin-copy"):
        document, schema = row.get("document", "d").encode(), row.get("schema", "s").encode()
        out += struct.pack("<I", row.get("extent", 6)) + bytes.fromhex(row.get("sha256", "00" * 32)) + struct.pack("<HH", len(document), len(schema)) + document + schema
    elif action == "page":
        out += struct.pack("<I", row["offset"]) + (bytes.fromhex(row["bytes"]) if row.get("bytes") else bytes(row["length"]))
    assert out.hex() == row["wireHex"], row["name"]
print(f"{len(rows)} request vectors matched Python struct")
