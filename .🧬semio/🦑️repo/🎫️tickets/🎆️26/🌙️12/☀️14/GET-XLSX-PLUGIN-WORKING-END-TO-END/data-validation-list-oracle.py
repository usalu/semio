import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

fixture = json.loads(Path(__file__).with_name("data-validation-list-cases.json").read_text())
for case in fixture["cases"]:
    book = Workbook()
    rule = DataValidation(type="list", formula1=case["formula1"], allow_blank=case["allowBlank"], showErrorMessage=case["showError"], errorStyle=case["errorStyle"])
    book.active.add_data_validation(rule)
    rule.add(fixture["target"])
    book.active[fixture["target"]] = case["draft"]["value"]
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    sheet = load_workbook(data).active
    saved = sheet.data_validations.dataValidation[0]
    assert saved.type == "list" and saved.formula1 == case["formula1"], case["id"]
    assert saved.allowBlank == case["allowBlank"] and saved.showErrorMessage == case["showError"], case["id"]
    assert saved.errorStyle == case["errorStyle"] and fixture["target"] in saved, case["id"]
    assert sheet[fixture["target"]].value == case["draft"]["value"], case["id"]
print(f"{len(fixture['cases'])} list-rule and draft custody cases passed; openpyxl does not enforce validation")
