"""Check scoped name cases with lxml, Unicode lowercase and openpyxl coordinates."""
import json
import re
from pathlib import Path
import jsonschema
from lxml import etree
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/🧪️tests/🔬️unit")
cases = json.loads((root / "named-source.json").read_text())
jsonschema.validate(cases, json.loads((root / "named-source.schema.json").read_text()))
pattern = re.compile(r"^=?(?:'((?:[^']|'')+)'|([A-Za-z_][A-Za-z0-9_.]*))!\$([A-Za-z]{1,3})\$([1-9][0-9]{0,6})$")
for case in cases:
    entries = etree.fromstring(("<names>" + case["children"] + "</names>").encode())
    status, target = "unsupported", None
    if case["query"].isascii() and 0 < len(case["query"].encode()) <= 255:
        local = [e for e in entries if e.get("name").lower() == case["query"].lower() and e.get("localSheetId") == str(case["ordinal"])]
        global_names = [e for e in entries if e.get("name").lower() == case["query"].lower() and e.get("localSheetId") is None]
        chosen = local if local else global_names
        if len(chosen) > 1: status = "invalid"
        elif not chosen: status = "missing"
        else:
            match = pattern.fullmatch(chosen[0].text or "")
            if match:
                sheet = match.group(1).replace("''", "'") if match.group(1) is not None else match.group(2)
                col, row = coordinate_from_string(match.group(3).upper() + match.group(4))
                number = column_index_from_string(col)
                if sheet == case["sheet"] and not any(x in sheet for x in "[]:") and number <= 16384 and row <= 1048576:
                    status, target = "cell", [row, number - 1]
    assert (status, target) == (case["status"], case["target"]), case
print(f"validated {len(cases)} scoped-name cases")
