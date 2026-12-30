import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

case = json.loads(Path(__file__).with_name("validation-entry-browser.json").read_text())
schema = json.loads(Path(__file__).with_name("validation-entry-browser.schema.json").read_text())
Draft202012Validator(schema).validate(case)
mode, path = sys.argv[1:]
assert mode in ("create", "input", "rejected", "list-rejected", "final"), mode
literal = case["list"]
unrelated = case["unrelatedList"]
stop = dict(type="list", showErrorMessage=True, errorStyle="stop", allowBlank=False)
rules = [
    case["rule"],
    dict(stop, sqref=literal["address"], formula1=json.dumps(",".join(literal["options"]))),
    dict(stop, sqref=unrelated["address"], formula1=unrelated["formula1"]),
]
for comparison in case["comparisons"]:
    bounds = {field: comparison[field] for field in ("formula1", "formula2") if field in comparison}
    rules.append(dict(type="whole", operator=comparison["operator"], sqref=comparison["address"],
                      allowBlank=False, showErrorMessage=True, errorStyle="stop", **bounds))
decimal = case["decimal"]
rules.append(dict(type="decimal", operator="between", sqref=decimal["address"], formula1=decimal["formula1"],
                  formula2=decimal["formula2"], allowBlank=False, showErrorMessage=True, errorStyle="stop"))
if mode == "create":
    book = Workbook()
    sheet = book.active
    sheet.title = case["sheet"]
    for rule in rules:
        sheet.add_data_validation(DataValidation(**rule))
    for address, value in case["cells"].items():
        sheet[address] = value
    book.save(path)
else:
    book = load_workbook(path)
    sheet = book[case["sheet"]]
    validations = sheet.data_validations.dataValidation
    actual = {frozenset(str(item.sqref).split()): item for item in validations}
    assert len(validations) == len(actual) == len(rules)
    for rule in rules:
        item = actual[frozenset(rule["sqref"].split())]
        for field in ("type", "operator", "formula1", "formula2", "showErrorMessage", "errorStyle", "allowBlank"):
            assert getattr(item, field) == rule.get(field), (field, rule, getattr(item, field))
    expected = dict(case["cells"])
    if mode in ("list-rejected", "final"):
        expected["A1"] = int(case["accepted"])
    if mode == "final":
        expected.update(B1=int(case["invalid"]), B2=int(case["invalid"]))
        expected[literal["address"]] = literal["accepted"]
        expected.update({rule["address"]: int(rule["accepted"]) for rule in case["comparisons"]})
        expected[decimal["address"]] = float(decimal["accepted"])
    values = {address: sheet[address].value for address in expected}
    assert values == expected, (mode, values, expected)
    print(f"{mode} workbook custody passed")
