"""🧪 Verify detached Unicode 16 record independently against its pinned source."""
import hashlib
import json
from pathlib import Path
import re
import struct
import unicodedata

ticket = Path(__file__).parent
root = Path("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/🔠️case-fold")
source = (ticket / "🗑️generated" / "CaseFolding-16.0.0.txt").read_bytes()
raw = (root / "🔣️.bin").read_bytes()
provenance = json.loads((root / "🔣️provenance.json").read_text())
assert hashlib.sha256(source).hexdigest() == provenance["sourceSha256"]
assert hashlib.sha256(raw).hexdigest() == provenance["tableSha256"]
license_bytes = (root / provenance["license"]["path"]).read_bytes()
assert len(license_bytes) == provenance["license"]["bytes"] and hashlib.sha256(license_bytes).hexdigest() == provenance["license"]["sha256"]
magic, version, rows = struct.unpack_from(">4s4sI", raw)
assert (magic, version, len(raw), rows) == (b"SCF1", bytes([16,0,0,0]), provenance["tableBytes"], provenance["rows"])
actual = {cp: ''.join(chr(value) for value in mapped if value) for cp, *mapped in struct.iter_unpack(">4I", raw[12:])}
expected = {int(cp, 16): ''.join(chr(int(value, 16)) for value in mapped.split()) for cp, mapped in re.findall(r"^([0-9A-F]+); [CF]; ([0-9A-F ]+);", source.decode(), re.M)}
assert actual == expected and list(actual) == sorted(actual) and len(actual) == rows
for text, folded in json.loads((root / "🧪️tests" / "🔣️.json").read_text()):
    assert ''.join(actual.get(ord(ch), ch) for ch in text) == folded
    assert text.casefold() == folded, (unicodedata.unidata_version, text)
print(f"{rows} Unicode 16 records, {len(raw)} bytes, Python {unicodedata.unidata_version} controls passed")
