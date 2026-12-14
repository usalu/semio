from hashlib import sha256
import json
from pathlib import Path
import re

import ifcopenshell

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "house-ifc4-paged-exchange-extent-with-text-delta"
vectors_hash = "a3908ef7ac3b5a41c9202dff87178f30a12fecd1e88e3a0877e9c926a7cc45c1"
raw = (stage / "objects" / vectors_hash).read_bytes()
assert sha256(raw).hexdigest() == vectors_hash
fixture = json.loads(raw)["cases"][0]
source = (" " * fixture["padding"] + fixture["source"]).encode()
model = ifcopenshell.file.from_string(source.decode())

def arguments(items):
    yield len(items)
    for value in items:
        if isinstance(value, tuple):
            yield from arguments(value)
        elif isinstance(value, ifcopenshell.entity_instance) and value.id() == 0:
            yield from arguments(tuple(value))

semantic = []
for name in ("file_description", "file_name", "file_schema"):
    semantic.extend(arguments(tuple(getattr(model.header, name))))
for entity in model:
    semantic.extend(arguments(tuple(entity)))

tokens = re.compile(rb"/\*.*?\*/|'(?:''|[^'])*'|\"[^\"]*\"|\S", re.DOTALL)
opened = []
extents = []
for match in tokens.finditer(source):
    token = match.group()
    if token.startswith(b"/*"):
        continue
    if token == b"(":
        if opened:
            opened[-1][2] = True
        opened.append([len(extents), 0, False])
        extents.append([match.start(), None, None])
    elif token == b")":
        index, separators, seen = opened.pop()
        extents[index][1:] = [match.start(), separators + 1 if seen else 0]
    elif opened:
        if token == b",":
            opened[-1][1] += 1
        else:
            opened[-1][2] = True
assert not opened
assert [count for _, _, count in extents] == semantic
assert semantic == [2, 1, 7, 0, 0, 1, 1, 1, 3, 4, 1]
assert [item[0] for item in extents] == sorted(item[0] for item in extents)
assert any(start < 4096 < end for start, end, _ in extents)
print(json.dumps({"inputSha256": sha256(source).hexdigest(), "extents": extents, "rowIds": [row.id() for row in model]}))
