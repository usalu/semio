"""📏️ Independent big-endian standard-library oracle for neutral PSD/PSB row-count vectors."""
import json
import struct
from pathlib import Path

law = json.loads((Path(__file__).parent / "psd-row-counts.json").read_text())
for case in law["cases"]:
    width = {1: 2, 2: 4}[case["fileVersion"]]
    data = bytes(case["table"])
    extent = width * case["rows"]
    if len(data) < extent:
        outcome, total = "truncated-table", None
    elif len(data) > extent:
        outcome, total = "malformed-table", None
    else:
        counts = [item[0] for item in struct.iter_unpack(">H" if width == 2 else ">I", data)]
        if any(count * 64 < case["rowBytes"] for count in counts):
            outcome, total = "short-row", None
        elif sum(counts) > case["available"]:
            outcome, total = "truncated-data", None
        else:
            outcome, total = "ok", sum(counts)
    assert outcome == case["expect"], (case["id"], outcome)
    if total is not None:
        assert total == case["total"], (case["id"], total)
print(f"{len(law['cases'])} PSD/PSB row-table vectors matched struct oracle")
