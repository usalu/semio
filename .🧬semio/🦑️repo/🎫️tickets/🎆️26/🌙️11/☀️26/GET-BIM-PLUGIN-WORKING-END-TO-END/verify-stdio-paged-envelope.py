from hashlib import sha256
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "house-ifc4-paged-exchange-extent-with-text-delta"
vectors_hash = "a3908ef7ac3b5a41c9202dff87178f30a12fecd1e88e3a0877e9c926a7cc45c1"
raw = (stage / "objects" / vectors_hash).read_bytes()
assert sha256(raw).hexdigest() == vectors_hash
fixture = json.loads(raw)["cases"][0]
data = (" " * fixture["padding"] + fixture["source"]).encode()
start = data.index(b"'A;B'")
assert start == 4094 and start < 4096 < start + len(b"'A;B'")
model = ifcopenshell.file.from_string(data.decode())
assert model.schema == "IFC4"
assert [row.id() for row in model] == [1, 2]
assert len(list(model)) == fixture["rows"]
assert model.by_id(1).Coordinates == (0.0, -2.0, 3.0)
assert model.by_id(2).Name == "A;B"
assert model.by_id(2).NominalValue.wrappedValue == "O'Brien"
print(json.dumps({"schema": model.schema, "rowIds": [1, 2], "quotedDelimiterStartsAt": start}))
