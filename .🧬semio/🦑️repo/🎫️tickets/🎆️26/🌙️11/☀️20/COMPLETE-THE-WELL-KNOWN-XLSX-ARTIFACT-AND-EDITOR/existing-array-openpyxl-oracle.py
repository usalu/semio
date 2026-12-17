"""📐 Verify sparse existing-array coverage with OpenPyXL cell ranges."""
import csv
from pathlib import Path
import sys
from openpyxl.utils.cell import get_column_letter
from openpyxl.worksheet.cell_range import CellRange


def address(row, col):
    return f"{get_column_letter(col + 1)}{row}"


def integer_list(text):
    return tuple(map(int, text.split(",")))


def cell_range(bounds):
    top, left, bottom, right = bounds
    return CellRange(f"{address(top, left)}:{address(bottom, right)}")


with Path(sys.argv[1]).open(newline="", encoding="utf-8") as source:
    cases = list(csv.DictReader(source, delimiter="\t"))
for case in cases:
    group = cell_range(integer_list(case["group"]))
    top, left, _, _ = integer_list(case["placement"])
    incoming = [cell_range(tuple(n + 1 if i % 2 == 0 else n for i, n in enumerate(integer_list(span))))
                for span in case["incoming"].split(";") if span]
    authors = sum(
        address(top + row, left + col) in group and all(address(row + 1, col) not in span for span in incoming)
        for row, width in enumerate(integer_list(case["rows"]))
        for col in range(width)
    )
    area = (group.max_row - group.min_row + 1) * (group.max_col - group.min_col + 1)
    outcome = "singleton" if area == 1 else "untouched" if authors == 0 else "full" if authors == area else "partial"
    assert (authors, outcome) == (int(case["authors"]), case["expected"]), case
print(f"OpenPyXL independently verified {len(cases)} existing-array classifications")
