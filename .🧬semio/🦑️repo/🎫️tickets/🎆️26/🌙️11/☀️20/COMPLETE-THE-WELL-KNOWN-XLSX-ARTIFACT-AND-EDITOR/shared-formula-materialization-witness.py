#!/usr/bin/env python3
"""Build a reference materialized shared-formula workbook from the committed shared pair."""
from pathlib import Path
import runpy
import sys
import zipfile


fixture = Path(sys.argv[1])
source = fixture / "📊️workbook.xlsx"
destination = fixture / "materialized.xlsx"
part = "xl/worksheets/sheet1.xml"
updates = (
    (b'<c r="C1"><f t="shared" ref="C1:D1" si="1">A1+Other!$A$1</f></c>', b'<c r="C1"><v>42</v></c>'),
    (b'<c r="D1"><f t="shared" si="1"/></c>', b'<c r="D1"><f>B1+Other!$A$1</f></c>'),
)
with zipfile.ZipFile(source) as workbook:
    worksheet = workbook.read(part)
    for old, new in updates:
        assert worksheet.count(old) == 1
        worksheet = worksheet.replace(old, new)
    with zipfile.ZipFile(destination, "w") as materialized:
        for record in workbook.infolist():
            materialized.writestr(record, worksheet if record.filename == part else workbook.read(record.filename))

tools = runpy.run_path(str(Path(__file__).with_name("claude-xlsx-address-revision.py")))
root = tools["parse"](worksheet)
for path in ([0, 0, 1], [0, 0, 2]):
    digest = 0xcbf29ce484222325
    node = root
    for ordinal in path:
        digest = tools["hash_node"](digest, node, False)
        for sibling in node["c"]:
            digest = tools["hash_node"](digest, sibling, False)
        digest = tools["hb"](digest, ordinal.to_bytes(8, "little"))
        node = node["c"][ordinal]
    print(f"{path} {tools['hash_node'](digest, node, True):016x}")

if "--fixture-only" not in sys.argv:
    from openpyxl import load_workbook

    for path, anchor in ((source, "=A1+Other!$A$1"), (destination, 42)):
        workbook = load_workbook(path)
        try:
            assert workbook["Sheet1"]["C1"].value == anchor
            assert workbook["Sheet1"]["D1"].value == "=B1+Other!$A$1"
        finally:
            workbook.close()
