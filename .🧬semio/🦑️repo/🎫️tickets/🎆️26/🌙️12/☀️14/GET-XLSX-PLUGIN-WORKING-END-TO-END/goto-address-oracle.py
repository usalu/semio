"""📍 Check the worksheet-local Go To contract with openpyxl."""
import json
import re
import sys
from pathlib import Path
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
from openpyxl.utils.exceptions import CellCoordinatesException

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
def coordinate(value):
    text = value.strip()
    if len(text) > 32 or not re.fullmatch(r"\$?[A-Za-z]+\$?[0-9]+", text):
        return None
    try:
        column, row = coordinate_from_string(text)
        col = column_index_from_string(column)
    except (ValueError, CellCoordinatesException):
        return None
    return [row, col - 1] if 1 <= row <= 1048576 and 1 <= col <= 16384 else None
for case in fixture["valid"]:
    assert coordinate(case["input"]) == case["target"], case
for case in fixture["invalid"]:
    assert coordinate(case) is None, case
print(f'{len(fixture["valid"])} openpyxl addresses and {len(fixture["invalid"])} refusals passed')

publication = fixture["publication"]
assert coordinate(publication["address"]) == [publication["row"], publication["column"]]
assert publication["scope"] == f'{publication["sheet"]}!{publication["address"]}'
print("openpyxl cell coordinates agree with the publication scope")
