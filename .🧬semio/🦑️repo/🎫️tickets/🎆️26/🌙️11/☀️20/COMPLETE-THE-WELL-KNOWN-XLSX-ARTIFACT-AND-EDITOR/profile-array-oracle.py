import json
from pathlib import Path
import subprocess
import sys

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json")
cases = json.loads(fixture.read_text())
large = "--workload" in sys.argv
case = cases["mountedProfiles"]
if large:
    workload = cases["cancelWorkload"]
    first = workload["firstRow"]
    last = first + workload["rows"] - 1
    column = workload["resultColumn"]
    multiplier = workload["multiplier"]
    inputs = list(range(1, workload["rows"] + 1))
    case = dict(case, sheet=workload["sheet"], firstRow=first, inputs=inputs,
                formula=f"A{first}:A{last}*{multiplier}", range=f"{column}{first}:{column}{last}",
                caches=[value * multiplier for value in inputs])
work = Path(__file__).parent / "🗑️generated" / ("cancel-array-oracle" if large else "profile-array-oracle")
source, output = work / "in", work / "out"
source.mkdir(parents=True, exist_ok=True)
output.mkdir(parents=True, exist_ok=True)
book = Workbook()
book.active["C2"], book.active["C3"] = case["otherInputs"]
book.active["A1"] = "=" + case["otherFormula"]
sheet = book.create_sheet(case["sheet"])
for row, value in enumerate(case["inputs"], case.get("firstRow", 1)):
    sheet.cell(row, 1, value)
sheet["C4"] = case["neighbor"]
sheet[case["range"].split(":")[0]] = ArrayFormula(case["range"], "=" + case["formula"])
file = source / "profile.xlsx"
book.save(file)
subprocess.run(["soffice", "-env:UserInstallation=" + (work / "profile").resolve().as_uri(),
                "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(file)], check=True)
export = output / file.name
values = load_workbook(export, data_only=True)
formatted = load_workbook(export)[case["sheet"]]
assert values.worksheets[0]["A1"].value == case["otherCache"]
assert [cell.value for row in values[case["sheet"]][case["range"]] for cell in row] == case["caches"]
assert values[case["sheet"]]["C4"].value == case["neighbor"]
anchor = formatted[case["range"].split(":")[0]].value
assert isinstance(anchor, ArrayFormula) and anchor.ref == case["range"] and anchor.text == "=" + case["formula"]
print("LibreOffice and OpenPyxl match the profile array values and metadata")
