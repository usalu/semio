"""🔎 Independently verify whether worksheet arrays are pairwise disjoint."""
import csv
from itertools import combinations
from pathlib import Path
import sys
from openpyxl.worksheet.cell_range import CellRange

with Path(sys.argv[1]).open(newline="", encoding="utf-8") as file:
    cases = list(csv.DictReader(file, delimiter="\t"))
for case in cases:
    spans = []
    for fields in case["bounds"].split(";"):
        top, left, bottom, right = map(int, fields.split(","))
        spans.append(CellRange(min_row=top, min_col=left + 1, max_row=bottom, max_col=right + 1))
    independent = len(spans) if all(first.isdisjoint(second) for first, second in combinations(spans, 2)) else 0
    assert independent == int(case["visible"]), case
print(f"OpenPyXL independently verified {len(cases)} complete-inventory cases")
