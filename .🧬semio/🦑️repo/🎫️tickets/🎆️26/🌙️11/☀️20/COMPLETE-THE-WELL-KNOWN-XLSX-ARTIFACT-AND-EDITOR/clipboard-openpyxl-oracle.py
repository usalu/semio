import csv, io, json, sys
from openpyxl import load_workbook
from openpyxl.formula.translate import Translator

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
failures = []

for case in fixture["tabSeparated"]:
    rows = list(csv.reader(io.StringIO(case["text"], newline=""), delimiter="\t", quotechar='"'))
    if rows != case["rows"]:
        failures.append(f"tsv {case['id']}: {rows!r} != {case['rows']!r}")

for case in fixture["shift"]:
    translated = Translator(case["formula"], origin=case["from"]).translate_formula(case["to"])
    if translated != case["expected"]:
        failures.append(f"shift {case['id']}: {translated!r} != {case['expected']!r}")

paste = fixture["paste"]
formulas = load_workbook(sys.argv[2])["Sheet1"]
values = load_workbook(sys.argv[2], data_only=True)["Sheet1"]
for address, expected in paste["cells"].items():
    kind = expected["type"]
    if kind == "f":
        if formulas[address].value != "=" + expected["formula"] or values[address].value != expected["cached"]:
            failures.append(f"{address}: {formulas[address].value!r}/{values[address].value!r}")
    elif values[address].value != expected["value"]:
        failures.append(f"{address}: {values[address].value!r} != {expected['value']!r}")

print("openpyxl oracle:", "FAIL " + "; ".join(failures) if failures else "ok")
sys.exit(1 if failures else 0)
