from io import BytesIO
import json
from pathlib import Path
import sqlite3
import sys
from zipfile import ZIP_DEFLATED, ZipFile
import xml.etree.ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent / "🗑️generated/xlsx-oracle-deps"))
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/array-transaction.json")
cases = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(id text, anchor text, revision text, cache_count integer, expected integer)")
db.executemany("insert into cases values (:id, :anchor, :revision, :cacheCount, :accepted)", cases["cases"])
for name, actual, expected in db.execute("select id, anchor = 'array' and revision = 'successor' and cache_count = 1, expected from cases"):
    assert actual == expected, name

book = Workbook()
sheet = book.active
sheet["A2"] = cases["cache"]
sheet["B2"] = ArrayFormula(ref="B2", text="=" + cases["formula"])
source = BytesIO()
book.save(source)
source.seek(0)
output = BytesIO()
with ZipFile(source) as incoming, ZipFile(output, "w", ZIP_DEFLATED) as outgoing:
    for item in incoming.infolist():
        data = incoming.read(item.filename)
        if item.filename == "xl/worksheets/sheet1.xml":
            root = ET.fromstring(data)
            ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
            cell = root.find(".//s:c[@r='B2']", ns)
            assert cell.find("s:f", ns).attrib == {"t": "array", "ref": "B2"}
            cell.find("s:v", ns).text = str(cases["cache"])
            data = ET.tostring(root, encoding="utf-8")
        outgoing.writestr(item, data)
output.seek(0)
formula = load_workbook(output, data_only=False).active["B2"].value
assert isinstance(formula, ArrayFormula) and formula.ref == "B2" and formula.text == "=" + cases["formula"]
output.seek(0)
assert load_workbook(output, data_only=True).active["B2"].value == cases["cache"]
print(f"{len(cases['cases'])} SQLite cases and openpyxl array/cache round trip passed")
