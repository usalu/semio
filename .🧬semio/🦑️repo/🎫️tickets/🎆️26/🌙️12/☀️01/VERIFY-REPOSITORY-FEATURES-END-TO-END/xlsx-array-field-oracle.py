"""🧪 Independent neutral fixture oracle for array field syntax and precedence."""
from pathlib import Path
import re
import sys
import unittest

CELL = re.compile(r"\$?([A-Za-z]+)\$?([0-9]+)\Z")

def address(text):
    m = CELL.fullmatch(text)
    if m is None:
        return None
    col = 0
    for letter in m.group(1).upper():
        col = col * 26 + ord(letter) - ord("A") + 1
    row = int(m.group(2))
    if not (1 <= col <= 16384 and 1 <= row <= 1048576):
        return None
    return row, col - 1

def evaluate(range_text, value):
    parts = range_text.strip().split(":")
    if len(parts) not in (1, 2):
        return "RANGE", ""
    first = address(parts[0])
    last = address(parts[-1])
    if first is None or last is None or first[0] > last[0] or first[1] > last[1]:
        return "RANGE", ""
    if not value.startswith("=") or not value[1:].strip():
        return "FORMULA", ""
    return ",".join(map(str, (*first, *last))), value[1:]

class Cases(unittest.TestCase):
    def test_fixture(self):
        path = Path(__file__).with_name("xlsx-array-field-cases.tsv")
        for row in path.read_text().splitlines():
            range_text, value, bounds, formula = row.split("\t")
            with self.subTest(range=range_text, value=value):
                self.assertEqual(evaluate(range_text, value), (bounds, formula))

    def test_openpyxl_valid_ranges(self):
        sys.path.insert(0, str(Path(__file__).with_name("🗑️generated") / "openpyxl"))
        from openpyxl.utils.cell import range_boundaries
        path = Path(__file__).with_name("xlsx-array-field-cases.tsv")
        for row in path.read_text().splitlines():
            range_text, value, bounds, formula = row.split("\t")
            if bounds in ("RANGE", "FORMULA"):
                continue
            first_col, first_row, last_col, last_row = range_boundaries(range_text.strip())
            actual = ",".join(map(str, (first_row, first_col - 1, last_row, last_col - 1)))
            with self.subTest(range=range_text):
                self.assertEqual(actual, bounds)

if __name__ == "__main__": unittest.main()
