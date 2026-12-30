"""📊 Verify worksheet-backed chart case against openpyxl without evaluating formulas."""
import json
from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET
from pathlib import Path
from openpyxl import load_workbook
from openpyxl.formula import Tokenizer
from openpyxl.utils.cell import range_to_tuple

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures")
case = json.loads((base / "chart-worksheet-cases.json").read_text())
book = load_workbook(base / "chart-uncached.xlsx", data_only=False)
sheet = book[case["sheet"]]
assert sheet._charts[0].series[0].val.numRef.f == case["reference"]
name, (left, top, right, bottom) = range_to_tuple(case["reference"])
assert name == sheet.title
assert [sheet.cell(row, left).value for row in range(top, bottom + 1)] == case["values"]
for row in case["cases"]:
    try:
        tokens = Tokenizer("=" + row["reference"]).items
        if len(tokens) != 1 or tokens[0].subtype != "RANGE": raise ValueError("not a direct range")
        name, (left, top, right, bottom) = range_to_tuple(row["reference"])
        expected_sheet = row.get("sheet", sheet.title)
        book.create_sheet(expected_sheet) if expected_sheet != sheet.title and expected_sheet not in book else None
        accepted = name == expected_sheet and (left == right or top == bottom) and max(right - left + 1, bottom - top + 1) <= 16
    except (ValueError, TypeError):
        accepted = False
    assert accepted == row["accepted"], row["id"]
ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
for row in case["fallbacks"]:
    with ZipFile(base / "chart-uncached.xlsx") as source:
        target_bytes = BytesIO()
        with ZipFile(target_bytes, "w", ZIP_DEFLATED) as target:
            for entry in source.infolist():
                data = source.read(entry.filename)
                if entry.filename == "xl/worksheets/sheet1.xml":
                    xml = ET.fromstring(data)
                    row2 = xml.find(f"{ns}sheetData/{ns}row[@r='2']")
                    row2.clear()
                    row2.set("r", "2")
                    if row.get("hidden"): row2.set("hidden", "1")
                    wrapper = ET.fromstring(f'<row xmlns="{ns[1:-1]}">{row["row2"]}</row>')
                    row2.extend(list(wrapper))
                    duplicate = len(row2.findall(f"{ns}c")) != 1
                    data = ET.tostring(xml)
                target.writestr(entry, data)
    loaded = load_workbook(BytesIO(target_bytes.getvalue()), data_only=False)[case["sheet"]]
    cell = loaded["A2"]
    eligible = not duplicate and not loaded.row_dimensions[2].hidden and cell.data_type == "n" and isinstance(cell.value, (int, float))
    assert not eligible, row["id"]
from lxml import etree
for row in case["workCases"]:
    root = etree.Element("worksheet", nsmap={"p": "x" * row["namespaceBytes"]})
    for _ in range(row["cells"]): etree.SubElement(root, "c")
    nodes = list(root.iter())
    inherited_bytes = sum(len(prefix or "") + len(uri) + 64 for prefix, uri in root.nsmap.items())
    assert (len(nodes) * inherited_bytes <= 262144) == row["accepted"], row["id"]
print("openpyxl worksheet chart reference oracle passed")
