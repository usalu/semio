"""Check the conservative single-cell subset with openpyxl and JSON Schema."""
import json
import re
from pathlib import Path
import jsonschema
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/🧪️tests/🔬️unit")
cases = json.loads((root / "named-cell.json").read_text())
jsonschema.validate(cases, json.loads((root / "named-cell.schema.json").read_text()))
pattern = re.compile(r"^=?(?:'((?:[^']|'')+)'|([A-Za-z_][A-Za-z0-9_.]*))!\$([A-Za-z]{1,3})\$([1-9][0-9]{0,6})$")
for case in cases:
    m = pattern.fullmatch(case["expr"])
    result = None
    if m:
        sheet = m.group(1).replace("''", "'") if m.group(1) is not None else m.group(2)
        col, row = coordinate_from_string(m.group(3).upper() + m.group(4))
        number = column_index_from_string(col)
        if sheet == case["sheet"] and not any(x in sheet for x in "[]:") and number <= 16384 and row <= 1048576:
            result = [row, number - 1]
    assert result == case["target"], case
print(f"validated {len(cases)} exact-sheet literal cases")
