"""🧮 Check geometry-only clipboard routes with openpyxl range membership."""
import csv
import json
from pathlib import Path
import sys
from openpyxl.utils.cell import get_column_letter
from openpyxl.worksheet.cell_range import CellRange


def address(row, column):
    return f"{get_column_letter(column + 1)}{row + 1}"


with Path(sys.argv[1]).open(newline="", encoding="utf-8") as source:
    cases = list(csv.DictReader(source, delimiter="\t"))
for case in cases:
    packet = json.loads(case["packet"])
    arrays = [
        CellRange(f"{address(group['top'], group['left'])}:{address(group['bottom'], group['right'])}")
        for group in packet["arrays"]
    ]
    routes = [
        f"{row},{column},{int(any(address(row, column) in group for group in arrays))}"
        for row, values in enumerate(packet["cells"])
        for column, _ in enumerate(values)
    ]
    assert ";".join(routes) == case["expected"], case["case"]
print(f"openpyxl agreed on occupied packet coordinates in {len(cases)} preview cases")
