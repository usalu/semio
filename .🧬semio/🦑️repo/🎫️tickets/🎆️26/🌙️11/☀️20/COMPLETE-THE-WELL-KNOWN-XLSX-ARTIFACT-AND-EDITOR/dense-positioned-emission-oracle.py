"""Check authored positions using an independently generated XLSX workbook."""

import csv
import io
import sys
from pathlib import Path

from openpyxl import Workbook, load_workbook
from openpyxl.utils.cell import range_boundaries
from openpyxl.worksheet.formula import ArrayFormula


def main(case_file):
    with case_file.open(encoding="utf-8", newline="") as stream:
        cases = list(csv.DictReader(stream, delimiter="\t"))
    workbook = Workbook()
    sheet = workbook.active
    for case in cases:
        reference = case["reference"]
        if case["kind"] == "array":
            anchor = reference.split(":")[0]
            sheet[anchor] = ArrayFormula(reference, "=COLUMN(A1:B1)")
        else:
            sheet[reference] = 47

    package = io.BytesIO()
    workbook.save(package)
    workbook.close()
    package.seek(0)
    reopened = load_workbook(package)
    sheet = reopened.active
    for case in cases:
        reference = case["reference"]
        if case["kind"] == "array":
            anchor = reference.split(":")[0]
            assert sheet.array_formulae[anchor] == reference
            left, top, right, bottom = range_boundaries(sheet.array_formulae[anchor])
        else:
            cell = sheet[reference]
            assert cell.value == 47
            left = right = cell.column
            top = bottom = cell.row
        expected = tuple(int(case[key]) for key in ("first_row", "first_column", "last_row", "last_column"))
        assert (top, left - 1, bottom, right - 1) == expected
    reopened.close()
    print(f"openpyxl verified {len(cases)} authored position fixtures")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
