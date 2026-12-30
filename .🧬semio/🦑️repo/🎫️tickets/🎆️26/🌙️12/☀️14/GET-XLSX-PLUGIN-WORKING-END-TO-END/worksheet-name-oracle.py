import json
from pathlib import Path

import jsonschema
from openpyxl import Workbook

root = Path(__file__).resolve().parents[7]
directory = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name"
schema = json.loads((directory / "names.schema.json").read_text())

def select(names, stem):
    workbook = Workbook()
    workbook.remove(workbook.active)
    for name in names:
        assert workbook.create_sheet(name).title == name
    occupied = {name.lower() for name in workbook.sheetnames}
    suffix = len(workbook.sheetnames) + 1
    while f"{stem}{suffix}".lower() in occupied:
        suffix += 1
    return f"{stem}{suffix}"

for line in (directory / "names.tsv").read_text().splitlines():
    name, locale, raw, expected = line.split("\t")
    names = [] if raw == "-" else raw.split("|")
    jsonschema.validate({"locale": locale, "names": names, "selected": expected}, schema)
    assert select(names, "Sheet" if locale == "en" else "Tabelle") == expected, name
assert select([f"Sheet{number}" for number in range(1025, 2049)], "Sheet") == "Sheet2049"
assert select(["Sheet1"], "Sheet") == "Sheet2"
assert select(["Sheet1", "Sheet3"], "Sheet") == "Sheet4"
print("openpyxl and jsonschema verified localized sheet names and full collision page")
