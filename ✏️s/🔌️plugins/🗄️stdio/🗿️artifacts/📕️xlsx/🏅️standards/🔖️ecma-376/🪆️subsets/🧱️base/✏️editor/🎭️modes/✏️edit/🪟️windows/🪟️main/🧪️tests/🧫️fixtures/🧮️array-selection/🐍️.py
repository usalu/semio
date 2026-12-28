"""🐍️ Independent oracle of the `🔣️.json` array-selection fixture: openpyxl alone computes the A1 range each contiguous cell pick covers and the array command it authors.

Nothing here imports this repository's code. Run from anywhere:

  repo tools exec uv -- run --frozen --no-dev --group test python <this file>

or, with the repository's virtual environment, `.venv/bin/python <this file>`. Exit status 0 means every case agrees.
"""

import json
import sys
from pathlib import Path

from openpyxl.formula import Tokenizer
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
from openpyxl.worksheet.cell_range import CellRange
from openpyxl.worksheet.formula import ArrayFormula

FIXTURE = Path(__file__).resolve().parent / "🔣️.json"
PLACEHOLDER = {"en": "Array formula for {range} (e.g. =A2:A4*2)", "de": "Matrixformel für {range} (z. B. =A2:A4*2)"}


def bounded_range(sheet_id, selected):
    cells = set()
    for identifier in selected:
        sheet, coordinate = identifier.rsplit("!", 1)
        if sheet == sheet_id:
            letters, row = coordinate_from_string(coordinate)
            cells.add((row, column_index_from_string(letters)))
    if not cells:
        return None
    rows, columns = [row for row, _ in cells], [column for _, column in cells]
    region = CellRange(min_col=min(columns), min_row=min(rows), max_col=max(columns), max_row=max(rows))
    return region.coord if len(cells) <= 16_384 and region.size["rows"] * region.size["columns"] == len(cells) else None


def main():
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    failures = []
    for case in fixture["ranges"]:
        actual = bounded_range(fixture["sheetId"], case["selected"])
        if actual != case["expected"]:
            failures.append(f"{case['id']}: expected {case['expected']!r}, openpyxl bounds {actual!r}")
    for case in fixture["engagements"]:
        offered = case["tool"] == "arrayFormula"
        if case.get("engagement", offered) != offered:
            failures.append(f"{case['id']}: only the arrayFormula tool offers the engagement")
        if not offered:
            continue
        picked = bounded_range(fixture["sheetId"], case["selected"])
        if picked is None:
            if case["status"] is None or case["args"] is not None or case["placeholder"] is not None:
                failures.append(f"{case['id']}: no pick must show only a status")
            continue
        formula = case["formula"]
        if not Tokenizer(formula).items or not formula.startswith("="):
            failures.append(f"{case['id']}: {formula!r} is not a formula")
        array = ArrayFormula(ref=picked, text=formula)
        expected_args = {"sheetName": fixture["sheetName"], "range": array.ref, "value": array.text}
        if case["args"] != expected_args:
            failures.append(f"{case['id']}: args {case['args']!r} differ from {expected_args!r}")
        placeholder = PLACEHOLDER[case["locale"]].format(range=picked)
        if case["placeholder"] != placeholder:
            failures.append(f"{case['id']}: placeholder {case['placeholder']!r} differs from {placeholder!r}")
    for failure in failures:
        print(failure, file=sys.stderr)
    print(f"{len(fixture['ranges'])} ranges and {len(fixture['engagements'])} engagements checked, {len(failures)} disagree")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
