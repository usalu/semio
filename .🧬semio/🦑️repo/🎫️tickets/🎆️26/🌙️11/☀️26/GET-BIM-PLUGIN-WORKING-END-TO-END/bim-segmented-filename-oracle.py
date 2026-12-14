from pathlib import Path
import json
import re
import sys

model = json.loads(Path(sys.argv[1]).read_text())
for row in model["cases"]:
    name = row.get("name", "") + row.get("repeat", "") * row.get("count", 0) + row.get("tail", "")
    tokens = re.findall(r"[^\W_]+", name, flags=re.UNICODE)
    stem = "-".join(tokens) or "model"
    byte_count = len((stem + row["suffix"] + row["mime"] + row.get("encoding", "")).encode("utf-8"))
    assert (byte_count <= row.get("limit", model["metadata_bytes"])) == row.get("fits", True), row["id"]
    if "stem" in row:
        assert stem == row["stem"], row["id"]
print(f"{len(model['cases'])} segmented-download filename vectors passed")
