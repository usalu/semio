"""🎨 Verify inherited XLSX display styles from workbook metadata decoded by openpyxl."""
from decimal import Decimal
from io import BytesIO
import json
from pathlib import Path
import sys
from zipfile import ZipFile
from lxml import etree
from openpyxl import load_workbook

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
styles = b'<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="0.00"/></numFmts><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="164"/></cellXfs></styleSheet>'
namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
choices = []
for case in cases:
    dimensions = '<cols><col min="1" max="1" style="1"/></cols>' if case.get("columnStyle") else ""
    row = f' s="{case.get("rowIndex", 1)}" customFormat="{int(case.get("rowCustom", True))}"' if case.get("rowStyle") else ""
    cell = f' s="{case["explicitStyle"]}"' if "explicitStyle" in case else ""
    sheet = f'<worksheet xmlns="{namespace}">{dimensions}<sheetData><row r="1"{row}><c r="A1"{cell}><v>{case["value"]}</v></c></row></sheetData></worksheet>'.encode()
    binary = BytesIO()
    with ZipFile(sys.argv[2]) as original, ZipFile(binary, "w") as archive:
        for name in original.namelist():
            replacement = {"xl/styles.xml": styles, "xl/worksheets/sheet1.xml": sheet}.get(name)
            archive.writestr(name, original.read(name) if replacement is None else replacement)
    binary.seek(0)
    workbook = load_workbook(binary)
    visible = workbook.active
    tree = etree.fromstring(sheet)
    authored = tree.find(f".//{{{namespace}}}row")
    if authored[0].get("s") is not None:
        fmt = visible["A1"].number_format
    elif authored.get("customFormat") == "1":
        fmt = visible.row_dimensions[1].number_format
    elif "A" in visible.column_dimensions:
        fmt = visible.column_dimensions["A"].number_format
    else:
        fmt = "General"
    assert visible["A1"].value == case["value"]
    assert fmt in {"General", "0.00"}
    value = Decimal(str(visible["A1"].value))
    assert (f"{value:.2f}" if fmt == "0.00" else str(value)) == case["expected"], case
    choices.append(int(fmt == "0.00"))
print(json.dumps(choices))
