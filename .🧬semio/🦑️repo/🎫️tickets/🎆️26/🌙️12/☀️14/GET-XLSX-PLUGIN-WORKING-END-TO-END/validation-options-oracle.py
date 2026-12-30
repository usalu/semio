"""🧪 Check bounded literal choices and independent openpyxl formula custody."""
import io, json, re
from pathlib import Path
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook
from openpyxl.worksheet.datavalidation import DataValidation
cases = json.loads((Path(__file__).parent / "validation-options-cases.json").read_text())["cases"]
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
for case in cases:
    formula = case["formula"]
    values = formula[1:-1].split(",") if len(formula.encode()) <= 255 and formula.startswith('"') and formula.endswith('"') else None
    if values is not None and (len(values) > 32 or any(not re.fullmatch(r"[A-Za-z0-9_-]{1,32}", value) for value in values)):
        values = None
    assert values == case["options"], case["id"]
    book = Workbook()
    rule = DataValidation(type="list", formula1=formula)
    book.active.add_data_validation(rule)
    rule.add("A1")
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    with ZipFile(data) as archive:
        root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    assert root.findtext("s:dataValidations/s:dataValidation/s:formula1", namespaces=ns) == formula, case["id"]
print(f"{len(cases)} bounded option cases and openpyxl XML formula custody passed; Excel evaluation not tested")
