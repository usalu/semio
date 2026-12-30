"""🧪 Round-trip neutral direct-entry validation cases through an in-memory openpyxl workbook.

The library does not enforce Excel's validation UI. This probe independently
checks OOXML metadata and target membership, then applies the authored simple
literal comparison model to the values read back from the workbook.
"""
import json
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

fixture = json.loads(Path(__file__).with_name("data-validation-stop-cases.json").read_text())
main = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
for case in fixture["cases"]:
    rule = dict(fixture["rule"])
    for key in ("allowBlank", "showErrorMessage", "errorStyle"):
        if key in case:
            rule[key] = case[key]

    book = Workbook()
    sheet = book.active
    validation = DataValidation(
        type=rule["type"], operator=rule["operator"],
        formula1=rule["formula1"], formula2=rule["formula2"],
        allowBlank=rule["allowBlank"], showErrorMessage=rule["showErrorMessage"],
        errorStyle=rule["errorStyle"],
    )
    sheet.add_data_validation(validation)
    for address in rule["ranges"]:
        validation.add(address)
    sheet[case["target"]] = case["draft"]
    output = BytesIO()
    book.save(output)
    payload = output.getvalue()

    with ZipFile(BytesIO(payload)) as archive:
        root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
        xml = root.find(f"{main}dataValidations/{main}dataValidation")
        assert xml is not None, case["id"]
        assert xml.get("type") == "whole" and xml.get("operator") == "between", case["id"]
        assert xml.find(f"{main}formula1").text == rule["formula1"], case["id"]
        assert xml.find(f"{main}formula2").text == rule["formula2"], case["id"]
        assert xml.get("showErrorMessage") == ({None: None, False: "0", True: "1"}[rule["showErrorMessage"]]), case["id"]
        assert xml.get("errorStyle") == rule["errorStyle"], case["id"]

    loaded = load_workbook(BytesIO(payload))
    actual = loaded.active
    saved = actual.data_validations.dataValidation[0]
    assert set(map(str, saved.sqref.ranges)) == set(rule["ranges"]), case["id"]
    assert saved.allowBlank == rule["allowBlank"], case["id"]
    assert actual[case["target"]].value == case["draft"], case["id"]
    in_range = case["target"] in saved.sqref
    value = actual[case["target"]].value
    if not in_range:
        outcome = "not-applicable"
    elif value is None and rule["allowBlank"]:
        outcome = "accept"
    elif isinstance(value, (int, float)) and not isinstance(value, bool) and float(value).is_integer() and int(rule["formula1"]) <= value <= int(rule["formula2"]):
        outcome = "accept"
    elif not rule["showErrorMessage"]:
        outcome = "no-alert"
    elif rule["errorStyle"] == "warning":
        outcome = "warning"
    else:
        outcome = "reject"
    assert outcome == case["expected"], (case["id"], outcome, case["expected"])
    loaded.close()
    book.close()

print(f"openpyxl rule custody and neutral literal model passed: {len(fixture['cases'])} cases")
