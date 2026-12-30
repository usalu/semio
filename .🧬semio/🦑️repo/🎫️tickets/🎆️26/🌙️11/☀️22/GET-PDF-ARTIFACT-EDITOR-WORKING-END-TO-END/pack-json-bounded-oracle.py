import json
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
rows = json.loads(path.read_text(encoding="utf-8"))
checked = 0
for row in rows:
    if row["expected"] is None:
        continue
    compact = json.dumps(row["payload"], ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    assert len(compact) == row["expected"]
    assert (len(compact) <= row["maximum"]) == (row["expected"] <= row["maximum"])
    checked += 1
assert checked == 4
print(checked)
