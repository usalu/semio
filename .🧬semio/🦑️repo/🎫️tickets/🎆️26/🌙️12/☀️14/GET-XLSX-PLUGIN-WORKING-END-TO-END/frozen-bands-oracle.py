import io
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

import jsonschema
from openpyxl import Workbook, load_workbook

root = Path(__file__).resolve().parents[7]
directory = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook"
fixture = json.loads((directory / "bands-fixture.json").read_text())
schema = json.loads((directory / "bands.schema.json").read_text())
for key in ("rows", "columns"):
    jsonschema.validate(fixture[key], schema)

source = io.BytesIO()
Workbook().save(source)
def load_sheet(xml):
    result = io.BytesIO()
    with ZipFile(source) as src, ZipFile(result, "w", ZIP_DEFLATED) as dst:
        for item in src.infolist():
            data = xml.encode() if item.filename == "xl/worksheets/sheet1.xml" else src.read(item.filename)
            dst.writestr(item, data)
    return load_workbook(io.BytesIO(result.getvalue()), data_only=True).active

sheet = load_sheet(fixture["worksheetXml"])
assert sheet.freeze_panes == "B2"
assert sheet["AG32"].value is None
sparse = load_sheet(fixture["sparseWorksheetXml"])
assert sparse.freeze_panes == "I9" and sparse.max_row == 1 and sparse.max_column == 1
scrolled = load_sheet(fixture["scrolledWorksheetXml"])
assert scrolled.sheet_view.pane.topLeftCell == "AE31"
assert (scrolled.sheet_view.pane.ySplit, scrolled.sheet_view.pane.xSplit) == (1, 1)
assert scrolled["AE31"].value == 5

def indices(axis):
    return [*range(axis["fixedEnd"]), *range(axis["scrollStart"], axis["scrollEnd"])]

actual = [[row + 1, col, sheet.cell(row + 1, col + 1).value] for row in indices(fixture["rows"]) for col in indices(fixture["columns"])]
assert actual == fixture["cells"], (actual, fixture["cells"])
assert len(actual) == fixture["maxCells"]
case = (directory / "bands-fixture.tsv").read_text().splitlines()[0].split("\t")
assert list(map(int, case[:7])) == [fixture["rows"]["fixedEnd"], fixture["rows"]["scrollStart"], fixture["rows"]["scrollEnd"], fixture["columns"]["fixedEnd"], fixture["columns"]["scrollStart"], fixture["columns"]["scrollEnd"], fixture["maxCells"]]
assert list(map(int, case[8].split(","))) == indices(fixture["rows"])
assert list(map(int, case[9].split(","))) == indices(fixture["columns"])
print("openpyxl and jsonschema verified nine absolute fixed/scroll cells")
