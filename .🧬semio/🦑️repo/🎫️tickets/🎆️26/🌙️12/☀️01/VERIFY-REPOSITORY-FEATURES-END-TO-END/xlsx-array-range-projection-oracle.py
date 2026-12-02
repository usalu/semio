"""📐 Check the neutral range fixture against OpenPyXL."""
import json
from pathlib import Path
import sys

cache = Path.home() / ".cache/uv/archive-v0"
sys.path[:0] = [str(p) for p in cache.glob("*") if any((p / module / "__init__.py").is_file() for module in ("openpyxl", "et_xmlfile"))]
from openpyxl.utils.cell import range_boundaries

fixture = json.loads(Path(__file__).with_name("xlsx-array-range-projection-cases.json").read_text())
actual = []
for sheet in fixture["sheets"]:
    if sheet["occupied"]:
        for reference in sheet["ranges"]:
            first_col, first_row, last_col, last_row = range_boundaries(reference)
            actual.append([sheet["name"], first_row, first_col - 1, last_row, last_col - 1])
assert actual == fixture["expected"], (actual, fixture["expected"])
print(f"OpenPyXL matched {len(actual)} projected ranges")
