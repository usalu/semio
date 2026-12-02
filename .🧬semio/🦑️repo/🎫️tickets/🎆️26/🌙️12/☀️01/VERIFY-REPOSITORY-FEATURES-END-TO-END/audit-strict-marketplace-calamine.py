"""🔎 Read the repaired Strict marketplace workbook through Calamine and compare its stored oracle."""

import json
from pathlib import Path
import re
import sys

from python_calamine import CalamineWorkbook


def coordinates(reference):
    """📍 Convert a worksheet address into zero-based row and column indices."""
    letters, row = re.fullmatch(r"([A-Z]+)([1-9][0-9]*)", reference).groups()
    column = 0
    for character in letters:
        column = column * 26 + ord(character) - ord("A") + 1
    return int(row) - 1, column - 1


workbook_path, oracle_path = map(Path, sys.argv[1:])
oracle = json.loads(oracle_path.read_bytes())
assert oracle["strict"] is True
workbook = CalamineWorkbook.from_path(workbook_path)
assert workbook.sheet_names == oracle["sheetNames"]
checked = 0
for name in workbook.sheet_names:
    rows = workbook.get_sheet_by_name(name).to_python(skip_empty_area=False)
    expected_cells = {coordinates(reference): cell for reference, cell in oracle["sheets"][name]["cells"].items()}
    for (row, column), cell in expected_cells.items():
        actual = rows[row][column] if row < len(rows) and column < len(rows[row]) else ""
        assert actual == cell["value"], (name, row + 1, column + 1)
        assert (type(actual) in {int, float}) if cell["type"] == "n" else isinstance(actual, str)
        checked += 1
    nonempty = {(r, c) for r, row in enumerate(rows) for c, value in enumerate(row) if value != ""}
    expected_nonempty = {position for position, cell in expected_cells.items() if cell["value"] != ""}
    assert nonempty == expected_nonempty, name
assert checked == 630
print(f"Calamine matched both sheets and all {checked} stored cell values and types")
