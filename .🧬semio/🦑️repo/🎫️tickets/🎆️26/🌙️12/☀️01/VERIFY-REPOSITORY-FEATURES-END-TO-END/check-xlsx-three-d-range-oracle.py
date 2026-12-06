"""Check neutral 3-D references through OpenPyXL tokenization and Python aggregation."""
import io
import json
from pathlib import Path
import math
import statistics
import sys

repo = Path.cwd()
packages = next((repo / ".venv").glob("lib/python*/site-packages"), repo / ".venv/Lib/site-packages")
sys.path.insert(0, str(packages))
from openpyxl import Workbook, load_workbook
from openpyxl.formula.tokenizer import Tokenizer
from openpyxl.utils.cell import coordinate_to_tuple, range_boundaries

fixture = repo / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/📚️sheet-span.json"
operations = {"SUM": sum, "COUNT": len, "PRODUCT": math.prod, "AVERAGE": statistics.mean, "MIN": min, "MAX": max}
for case in json.loads(fixture.read_text(encoding="utf-8"))["cases"]:
    sheets = {sheet["name"]: sheet["cells"] for sheet in case["sheets"]}
    order = list(sheets)
    workbook = Workbook()
    workbook.remove(workbook.active)
    for name, cells in sheets.items():
        sheet = workbook.create_sheet(name)
        for address, value in cells.items():
            sheet[address] = value
    stream = io.BytesIO()
    workbook.save(stream)
    stream.seek(0)
    reopened = load_workbook(stream)
    assert reopened.sheetnames == order
    for target, expected in case["expected"].items():
        sheet, cell = target.rsplit("!", 1)
        formula = reopened[sheet][cell].value
        assert formula == sheets[sheet][cell]
        function, operand, trailing = Tokenizer(formula).items
        assert (function.type, operand.subtype, trailing.type) == ("FUNC", "RANGE", "FUNC")
        qualifier, _, reference = operand.value.rpartition("!")
        sheet_names = qualifier.strip("'").replace("''", "'").split(":") if qualifier else [sheet]
        keys = [name.casefold() for name in order]
        indices = [keys.index(name.casefold()) for name in sheet_names]
        assert len(indices) in (1, 2)
        start, end = min(indices), max(indices)
        left, top, right, bottom = range_boundaries(reference)
        values = []
        for source in order[start:end + 1]:
            for address, value in sheets[source].items():
                row, col = coordinate_to_tuple(address)
                if (left is None or left <= col <= right) and (top is None or top <= row <= bottom):
                    values.append(value)
        name = function.value.removesuffix("(")
        actual = len(values) if name == "COUNTA" else operations[name]([value for value in values if type(value) in (int, float)])
        assert actual == expected, (target, actual, expected)
        print(f"{target}: {actual}")
    reopened.close()
