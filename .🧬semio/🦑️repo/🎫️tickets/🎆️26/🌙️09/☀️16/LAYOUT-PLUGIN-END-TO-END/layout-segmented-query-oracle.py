"""🔬️ Independent byte oracle for segmented native original queries."""
import json
from pathlib import Path
import struct
import sys

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
observed = dict(line.split(" ", 1) for line in sys.stdin if " " in line)
for row in rows:
    document = row["doc"].encode("utf-8")
    link = row["link"].encode("utf-8")
    lengths = (len(document), len(link), row["pack"], row["spr"])
    valid = 1 <= lengths[0] <= 256 and 1 <= lengths[1] <= 256 and all(lengths[2:])
    actual = observed[row["name"]].strip()
    assert valid == row["expected"], row["name"]
    assert actual == (str(20 + sum(lengths)) if valid else "rejected"), row["name"]
    if row["name"] == "short-layout":
        payload = struct.pack(">4s4I", b"SQO1", *lengths) + document + link + b"#" * row["pack"] + b"A" * row["spr"]
        kind = b"layout.original-query"
        expected = struct.pack("<4sB3xQQQQ", b"SJS1", 1, 89, len(kind), len(payload), 0) + kind + payload
        actual = bytes.fromhex(observed["wire"].strip())
        assert actual == expected
print("Python struct matched the direct native Job bytes and all query extents.")
