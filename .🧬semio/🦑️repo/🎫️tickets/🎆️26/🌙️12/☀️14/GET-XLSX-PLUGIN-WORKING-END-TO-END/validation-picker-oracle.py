"""🧪 Verify picker fixture's authored SpreadsheetML flag custody with openpyxl."""
import io
import json
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

cases = json.loads((Path(__file__).parent / "validation-picker-cases.json").read_text())["cases"]
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
count = 0
for case in cases:
    flag = case["showDropDown"]
    if isinstance(flag, str):
        continue
    book = Workbook()
    rule = DataValidation(type="list", formula1=case["formula"], showDropDown=flag)
    book.active.add_data_validation(rule)
    rule.add("A1")
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    with ZipFile(data) as archive:
        root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    element = root.find("s:dataValidations/s:dataValidation", ns)
    assert element.get("showDropDown") == (None if flag is None else str(int(flag))), case["id"]
    assert element.findtext("s:formula1", namespaces=ns) == case["formula"], case["id"]
    data.seek(0)
    restored = list(load_workbook(data).active.data_validations.dataValidation)[0]
    assert restored.showDropDown == (False if flag is None else flag) and restored.formula1 == case["formula"], case["id"]
    count += 1
print(f"{count} openpyxl authored flag/formula round trips passed; UI behavior not evaluated")
