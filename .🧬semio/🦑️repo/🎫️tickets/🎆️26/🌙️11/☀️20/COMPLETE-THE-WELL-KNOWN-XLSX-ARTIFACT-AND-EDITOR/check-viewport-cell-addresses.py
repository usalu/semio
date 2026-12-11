"""🔭️ Checks the worksheet viewport fixture using Openpyxl's coordinate parser."""

import json
import sys
from pathlib import Path
from xml.etree import ElementTree

from openpyxl.utils.cell import column_index_from_string, coordinate_from_string


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
workbook = ElementTree.fromstring(fixture["worksheetXml"])
namespace = workbook.tag.rsplit("}", 1)[0] + "}"
sheet_data = workbook.find(namespace + "sheetData")
sheet_index = list(workbook).index(sheet_data)
rows = range(*fixture["rows"])
columns = range(*fixture["columns"])
cells = {}
row = 0
for row_index, element in enumerate(sheet_data):
    if element.tag != namespace + "row":
        continue
    row = int(element.get("r", row + 1))
    if row - 1 not in rows:
        continue
    column = -1
    for cell_index, cell in enumerate(element):
        if cell.tag != namespace + "c":
            continue
        reference = cell.get("r")
        if reference is None:
            column += 1
        else:
            letter, referenced_row = coordinate_from_string(reference)
            assert row == referenced_row
            column = column_index_from_string(letter) - 1
        if column in columns:
            style = cell.get("s", "0")
            cells.setdefault((row, column), ([sheet_index, row_index, cell_index], int(style) if style.isdecimal() else None))

actual = [{"row": row, "column": column, "path": path, "style": style} for (row, column), (path, style) in sorted(cells.items())]
assert actual == fixture["cells"], (actual, fixture["cells"])
duplicate_row, duplicate_column, first_value = fixture["firstDuplicate"]
(_, row_index, cell_index), _ = cells[duplicate_row, duplicate_column]
first = sheet_data[row_index][cell_index]
first_index = int(first.find(namespace + "v").text)
assert first.get("t") == "s" and fixture["sharedStrings"][first_index] == first_value
print(f"Openpyxl matched {len(actual)} visible worksheet cell addresses.")