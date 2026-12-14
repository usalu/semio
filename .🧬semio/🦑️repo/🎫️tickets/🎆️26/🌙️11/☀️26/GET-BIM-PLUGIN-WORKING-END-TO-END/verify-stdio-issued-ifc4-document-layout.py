from hashlib import sha256
import json
from pathlib import Path
import re

import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
for capture in vectors["captures"]:
    artifact = ticket / capture["path"]
    raw = artifact.read_bytes()
    assert sha256(raw).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(artifact))
    assert source.schema == "IFC4"

    header, data = raw.split(b"\nDATA;\n", maxsplit=1)
    records = re.findall(rb"^([A-Z_]+)\(", header, re.MULTILINE)
    assert records == [b"FILE_DESCRIPTION", b"FILE_NAME", b"FILE_SCHEMA"]
    names = ("file_description", "file_name", "file_schema")
    extents = [len(getattr(source.header, name)) for name in names]
    assert extents == [2, 7, 1]

    ordered_ids = [int(value) for value in re.findall(rb"^#(\d+)\s*=", data, re.MULTILINE)]
    parser_ids = [entity.id() for entity in source]
    assert ordered_ids == sorted(set(ordered_ids)) == sorted(parser_ids)
    print(json.dumps({"capture": capture["path"], "rows": len(ordered_ids), "header": extents, "first": ordered_ids[0], "last": ordered_ids[-1]}))
