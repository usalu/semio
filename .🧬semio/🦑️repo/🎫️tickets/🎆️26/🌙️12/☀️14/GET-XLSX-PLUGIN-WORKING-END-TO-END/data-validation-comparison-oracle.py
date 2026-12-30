"""🧪 Check comparison cases with SQLite and independent openpyxl XML custody."""
import io
import json
import math
import re
import sqlite3
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

cases = json.loads((Path(__file__).parent / "data-validation-comparison-cases.json").read_text())["cases"]
conn = sqlite3.connect(":memory:")
operators = {"equal": "=", "notEqual": "!=", "lessThan": "<", "lessThanOrEqual": "<=", "greaterThan": ">", "greaterThanOrEqual": ">="}
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
for case in cases:
    wb = Workbook()
    sheet = wb.active
    rule = DataValidation(type="whole", operator=case["operator"], formula1=case["formula1"], formula2=case["formula2"], allow_blank=case["allowBlank"], showErrorMessage=case["show"], errorStyle=case["style"])
    sheet.add_data_validation(rule)
    rule.add("A1:A3")
    rule.add("C2:C4")
    data = io.BytesIO()
    wb.save(data)
    data.seek(0)
    with zipfile.ZipFile(data) as archive:
        xml = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    element = xml.find("s:dataValidations/s:dataValidation", ns)
    assert element is not None, case["id"]
    assert element.get("operator") == case["operator"] and set(element.get("sqref").split()) == {"A1:A3", "C2:C4"}, case["id"]
    assert element.findtext("s:formula1", namespaces=ns) == case["formula1"], case["id"]
    assert element.findtext("s:formula2", namespaces=ns) == case["formula2"], case["id"]
    assert element.get("showErrorMessage") == (None if case["show"] is None else str(int(case["show"]))), case["id"]
    data.seek(0)
    restored = list(load_workbook(data).active.data_validations.dataValidation)[0]
    assert restored.operator == case["operator"] and restored.formula1 == case["formula1"] and restored.formula2 == (None if case["formula2"] == "" else case["formula2"]), case["id"]
    one, two, op, draft = case["formula1"], case["formula2"], case["operator"], case["draft"]
    literal = lambda x: isinstance(x, str) and len(x) <= 20 and re.fullmatch(r"[+-]?[0-9]+", x) is not None and abs(int(x)) <= 9007199254740991
    if not literal(one) or (op == "notBetween" and (not literal(two) or int(one) > int(two))) or (op != "notBetween" and two is not None):
        actual = "indeterminate"
    elif draft is None:
        valid = case["allowBlank"]
        actual = "accept" if valid else ("no-alert" if case["show"] is not True else ("warning" if case["style"] == "warning" else "reject"))
    elif isinstance(draft, str) or not math.isfinite(draft):
        actual = "indeterminate"
    else:
        if draft % 1:
            valid = False
        elif op == "notBetween":
            valid = bool(conn.execute("select ? < ? or ? > ?", (draft, int(one), draft, int(two))).fetchone()[0])
        else:
            valid = bool(conn.execute("select ? " + operators[op] + " ?", (draft, int(one))).fetchone()[0])
        actual = "accept" if valid else ("no-alert" if case["show"] is not True else ("warning" if case["style"] == "warning" else "reject"))
    assert actual == case["expected"], (case["id"], actual, case["expected"])
print(f"{len(cases)} cases: SQLite comparison and openpyxl/XML custody passed; Excel validation execution not tested")
