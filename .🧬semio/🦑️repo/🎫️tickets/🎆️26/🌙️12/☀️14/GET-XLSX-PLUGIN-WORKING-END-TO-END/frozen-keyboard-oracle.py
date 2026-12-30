import json
from pathlib import Path

import jsonschema
from openpyxl.utils.cell import get_column_letter

root = Path(__file__).resolve().parents[7]
directory = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events"
schema = json.loads((directory / "frozen-keyboard.schema.json").read_text())
visible = {0, 30, 31}
for line in (directory / "frozen-keyboard.tsv").read_text().splitlines():
    key, row, column, ctrl, expected_row, expected_column, address = line.split("\t")
    row, column = int(row), int(column)
    if ctrl == "1" and key == "Home":
        target = (0, 0)
    elif key == "ArrowDown":
        target = (row + 1, column)
    elif key == "ArrowUp":
        target = (max(0, row - 1), column)
    elif key == "ArrowRight":
        target = (row, column + 1)
    else:
        raise AssertionError(key)
    if target[0] not in visible or target[1] not in visible:
        assert expected_row == expected_column == address == "-"
    else:
        jsonschema.validate({"row": target[0], "column": target[1]}, schema)
        assert target == (int(expected_row), int(expected_column))
        assert f"{get_column_letter(target[1] + 1)}{target[0] + 1}" == address
print("openpyxl and jsonschema verified frozen keyboard coordinates")
