import csv
import json
from pathlib import Path
import re
import sys

from openpyxl import load_workbook


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
warnings = fixture["commercial"]


def spreadsheet_text(value):
    return re.sub(r"_[xX]([0-9A-Fa-f]{4})_", lambda match: chr(int(match.group(1), 16)), value)

with (folder / "commercial.csv").open(encoding="utf-8", newline="") as handle:
    reader = csv.DictReader(handle)
    columns = reader.fieldnames
    records = list(reader)
    commercial = [record for record in records if record["kind"] == "commercial"]
assert [record["title"] for record in commercial] == [f"Commercial warning: {note}" for note in warnings]
with (folder / "commercial-edited.csv").open("w", encoding="utf-8-sig", newline="") as handle:
    writer = csv.DictWriter(handle, fieldnames=columns, delimiter=";", quoting=csv.QUOTE_ALL)
    writer.writeheader()
    writer.writerows(reversed(commercial))
    writer.writerows(record for record in records if record["kind"] != "commercial")

workbook = load_workbook(folder / "commercial.xlsx")
project = workbook["Project"]
assert [spreadsheet_text(project.cell(i, 2).value) for i in range(12, 12 + len(warnings))] == warnings
assert all(project.cell(i, 2).data_type == "s" for i in range(12, 12 + len(warnings)))
assert project["B9"].data_type == "f"
project["B12"] = fixture["edited"]
workbook.save(folder / "commercial-edited.xlsx")
project["B13"] = "=1+1"
workbook.save(folder / "commercial-formula.xlsx")

long_project = load_workbook(folder / "commercial-long.xlsx")["Project"]
assert long_project["A13"].value == "Commercial warning 1.2"
assert long_project["B12"].value == fixture["long"]["fill"] * fixture["long"]["count"]
assert spreadsheet_text(long_project["B13"].value).startswith("😀 second cell\r\n")
