"""🎯 Generates sparse range-hit laws using openpyxl's independent cell-range model."""
import json
from pathlib import Path
from openpyxl.worksheet.cell_range import CellRange

keys = [(0, 1, 0), (0, 2, 1), (0, 3, 2), (0, 9, 25), (1, 1, 1), (1, 3, 2), (2, 2, 1)]
cases = []
for first, last, address in [(0, 1, "B2:C3"), (0, 2, "A1:XFD1048576"), (1, 1, "B1:B1"), (2, 2, "Z99:AA100")]:
    r = CellRange(address)
    hits = [list(k) for k in keys if first <= k[0] <= last and r.min_row <= k[1] <= r.max_row and r.min_col <= k[2] + 1 <= r.max_col]
    cases.append({"first_sheet": first, "last_sheet": last, "range": address, "bounds": [r.min_row, r.max_row, r.min_col - 1, r.max_col - 1], "hits": hits})
lines = []
for case in cases:
    bounds = [case["first_sheet"], case["last_sheet"], *case["bounds"]]
    lines.append(",".join(map(str, bounds)) + "|" + ";".join(",".join(map(str, k)) for k in case["hits"]))
fixture = Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "range-hit-law.txt"
assert fixture.read_text() == "\n".join(lines) + "\n"
print("openpyxl reference cases:", len(cases))
