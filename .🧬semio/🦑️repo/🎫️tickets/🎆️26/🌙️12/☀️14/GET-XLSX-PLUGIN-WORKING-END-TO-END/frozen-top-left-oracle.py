import json
from pathlib import Path

import jsonschema
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
from openpyxl.utils.exceptions import CellCoordinatesException

root = Path(__file__).resolve().parents[7]
directory = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane"
schema = json.loads((directory / "top-left.schema.json").read_text())
for line in (directory / "top-left-fixture.tsv").read_text().splitlines():
    reference, expected_row, expected_column = line.split("\t")
    try:
        letters, row = coordinate_from_string(reference)
        result = {"row": row - 1, "column": column_index_from_string(letters) - 1}
        jsonschema.validate(result, schema)
    except (ValueError, CellCoordinatesException, jsonschema.ValidationError):
        assert expected_row == "-", reference
    else:
        assert expected_row != "-" and result == {"row": int(expected_row), "column": int(expected_column)}, reference
print("openpyxl and jsonschema verified top-left coordinate fixtures")
