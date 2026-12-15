"""🖋️ Writes the pens `joins.ts` found into the text of a candidate: `python3 apply_pens.py <candidate json> < pens.jsonl` sets `penMm` of each named shape in the three views of its scale."""
import json
import sys

import edit
from parts import pen

doc = edit.Doc(sys.argv[1])
for line in sys.stdin:
    if line.strip().startswith("{"):
        item = json.loads(line)
        pen(doc, item["scale"], item["id"], item["penMm"])
doc.write(sys.argv[1])
print(f"{len(doc.log)} pen edit(s)")
