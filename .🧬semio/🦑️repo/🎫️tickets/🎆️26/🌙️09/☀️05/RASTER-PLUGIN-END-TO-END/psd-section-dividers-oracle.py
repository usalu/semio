"""🧮️ Independent struct/SQLite oracle for the codec's neutral section-divider vectors."""
import sqlite3
import struct
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/section-dividers.txt"
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE evidence(ordinal INTEGER, section INTEGER, blend BLOB)")
count = 0
for line in fixture.read_text().splitlines():
    name, spec, expected_section, expected_blend, expected_conflict, *version = line.split("|")
    assert not version or version == ["2"]
    db.execute("DELETE FROM evidence")
    for ordinal, item in enumerate(spec.split(",")):
        key, section, blend, signature = item.split(":")
        payload = struct.pack(">I", int(section)) + (signature.encode() + bytes.fromhex(blend) if blend != "-" else b"")
        encoded = b"8BIM" + key.encode() + struct.pack(">I", len(payload)) + payload
        sig, tag, length = struct.unpack_from(">4s4sI", encoded)
        assert sig == b"8BIM" and tag in (b"lsct", b"lsdk") and length == len(payload)
        value, = struct.unpack_from(">I", encoded, 12)
        blend_value = encoded[20:24] if length >= 12 and encoded[16:20] == b"8BIM" else None
        db.execute("INSERT INTO evidence VALUES(?,?,?)", (ordinal, value, blend_value))
    last_section, = db.execute("SELECT section FROM evidence ORDER BY ordinal DESC LIMIT 1").fetchone()
    last_blend = db.execute("SELECT blend FROM evidence WHERE blend IS NOT NULL ORDER BY ordinal DESC LIMIT 1").fetchone()
    last_blend = last_blend[0] if last_blend else b"norm"
    conflict = db.execute("SELECT (COUNT(DISTINCT section)>1 OR COUNT(DISTINCT blend)>1) FROM evidence").fetchone()[0]
    assert (last_section, last_blend.hex(), conflict) == (int(expected_section), expected_blend, int(expected_conflict)), name
    count += 1
db.close()
print(f"{count} divider vectors matched independent struct/SQLite precedence and conflict")
