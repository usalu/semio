from pathlib import Path
import json
import jsonschema
from openpyxl.utils.cell import get_column_letter, range_boundaries

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/frozen-pointer-range.tsv"
schema = json.loads(fixture.with_name("frozen-pointer-range.schema.json").read_text())
visible = {0, 30, 31}
for line in fixture.read_text().splitlines():
    name, r1, c1, r2, c2, expected = line.split("\t")
    r1, c1, r2, c2 = map(int, (r1, c1, r2, c2))
    jsonschema.validate({"first": [r1, c1], "last": [r2, c2], "admitted": expected == "true"}, schema)
    address = f"{get_column_letter(min(c1, c2) + 1)}{min(r1, r2) + 1}:{get_column_letter(max(c1, c2) + 1)}{max(r1, r2) + 1}"
    left, top, right, bottom = range_boundaries(address)
    admitted = all(row - 1 in visible for row in range(top, bottom + 1)) and all(column - 1 in visible for column in range(left, right + 1))
    assert admitted == (expected == "true"), name
print("openpyxl verified materialized frozen pointer rectangles")
