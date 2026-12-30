import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

fixture = json.loads(Path(__file__).with_name("data-validation-entry-cases.json").read_text())
cases, rule = fixture["cases"], fixture["rule"]
for case in cases:
    book = Workbook()
    validation = DataValidation(type=rule["type"], operator=rule["operator"], formula1=rule["lower"], formula2=rule["upper"], allow_blank=rule["allowBlank"], showErrorMessage=rule["showErrorMessage"], errorStyle=rule["errorStyle"])
    book.active.add_data_validation(validation)
    validation.add(rule["sqref"])
    book.active["A1"] = case["value"]
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    sheet = load_workbook(data).active
    cell = sheet["A1"]
    stored_rule = sheet.data_validations.dataValidation[0]
    assert stored_rule.type == rule["type"] and stored_rule.operator == rule["operator"]
    assert stored_rule.formula1 == rule["lower"] and stored_rule.formula2 == rule["upper"]
    assert cell.coordinate in stored_rule and stored_rule.allowBlank and stored_rule.showErrorMessage
    assert stored_rule.errorStyle == rule["errorStyle"]
    assert cell.value == case["value"], case
    assert cell.data_type == ("s" if case["type"] == "text" else "n"), case
print(f"{len(cases)} typed-value XLSX custody cases passed")
