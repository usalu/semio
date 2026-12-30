"""🧪 Verify the retained case-fold table with Python's binary and text libraries."""
from hashlib import sha256
import json
from pathlib import Path
import re
import struct
import unicodedata

root = Path(__file__).parent
source = root / "🗑️generated" / "CaseFolding-16.0.0.txt"
record = root / "🗑️generated" / "case-fold-16.bin"
raw = record.read_bytes()
magic, version, rows = struct.unpack_from(">4s4sI", raw)
assert magic == b"SCF1" and version == bytes([16, 0, 0, 0])
actual = {point: "".join(chr(item) for item in mapping if item)
          for point, *mapping in struct.iter_unpack(">4I", raw[12:])}
expected = {
    int(point, 16): "".join(chr(int(item, 16)) for item in output.split())
    for point, output in re.findall(r"^([0-9A-F]+); [CF]; ([0-9A-F ]+);", source.read_text(), re.M)
}
assert actual == expected and len(actual) == rows
assert list(actual) == sorted(actual)
controls = json.loads((root / "pdf-unicode-fold-cases.json").read_text())
for value, result in controls:
    assert "".join(actual.get(ord(character), character) for character in value) == result
    assert value.casefold() == result, (unicodedata.unidata_version, value)
print(f"{rows} exact source mappings • {len(controls)} Python case-fold controls • {len(raw)} bytes • {sha256(raw).hexdigest()}")
