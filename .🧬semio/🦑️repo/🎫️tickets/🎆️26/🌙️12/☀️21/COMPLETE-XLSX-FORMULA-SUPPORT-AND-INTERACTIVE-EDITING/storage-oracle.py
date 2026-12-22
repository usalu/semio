"""Check SpreadsheetML function storage against an independent workbook writer."""
import sys
from io import BytesIO
import json
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile
from xlsxwriter import Workbook

cases = [case for case in json.loads(Path(sys.argv[1]).read_text()) if case["oracle"]]
output = BytesIO()
with Workbook(output, {"in_memory": True, "use_future_functions": True}) as workbook:
    sheet = workbook.add_worksheet()
    for row, case in enumerate(cases):
        sheet.write_dynamic_array_formula(row, 0, row, 0, "=" + case["editor"])
with ZipFile(output) as package:
    xml = ElementTree.fromstring(package.read("xl/worksheets/sheet1.xml"))
    outputs = [node.text for node in xml.findall(".//{*}f")]
assert outputs == [case["stored"] for case in cases], (outputs, cases)
print(f"Verified {len(cases)} function spellings with XlsxWriter")
