"""🎨 Independently inspect the transitional fidelity input, not application output."""
import io
import json
import pathlib
import zipfile
from openpyxl import load_workbook

root = pathlib.Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
fixture = json.loads((base / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧬️canonical-xml-save/🔣️.json").read_text())
law = json.loads((base / "🧪️tests/🔬️base-io-laws/fidelity.json").read_text())
case = next(row for row in fixture["cases"] if row["id"] == "transitional-default")
data = io.BytesIO()
with zipfile.ZipFile(data, "w") as archive:
    for part in case["parts"]:
        text = part["text"]
        if part["path"] == case["sheetPath"]:
            text = text.replace(law["columnBefore"], law["columnAfter"]).replace(law["cellBefore"], law["cellAfter"])
            text = text.replace('</sheetData>', '<row r="2"><c r="A2"><v>4.5</v></c></row></sheetData>')
        if part["path"] == "custom/styles.xml":
            text = text.replace('<cellXfs count="2">', '<cellXfs count="3">').replace('</cellXfs>', '<xf numFmtId="2" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/></cellXfs>')
        archive.writestr(part["path"], text)
        if part["path"] == "custom/styles.xml":
            archive.writestr("xl/styles.xml", text)
    for part in case["binaryParts"]:
        archive.writestr(part["path"], bytes(part["bytes"]))
data.seek(0)
book = load_workbook(data)
sheet = book["Data"]
assert sheet.row_dimensions[1].style_id == law["rowStyle"]
assert sheet.column_dimensions["A"].style == law["columnStyle"]
assert sheet["A1"].style_id == law["explicitStyle"]
assert sheet.row_dimensions[1].font.bold
assert not sheet["A1"].font.bold
assert sheet.column_dimensions["A"].number_format == law["columnFormat"]
assert sheet[law["columnCell"]].value == law["columnValue"]
assert sheet.freeze_panes == law["pane"]
assert law["merge"] in {str(item) for item in sheet.merged_cells.ranges}
print("transitional input: inherited styles, font, pane and merge verified")
