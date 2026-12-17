"""🪟️ Replayable third-party check of the physical worksheet index law of `s.stdio.xlsx@ecma-376/🧱️base`.

`🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/physical.json` describes a worksheet whose rows and cells omit, repeat and reorder their `r` attributes. The sheet XML is
rebuilt from the fixture rows and read twice by `openpyxl`: once by its `WorkSheetParser`, whose implicit row and column addressing yields every physical cell in document order,
and once through `openpyxl.load_workbook` on a package whose first worksheet part is replaced by that XML. The first physical cell at each coordinate and each viewport window are
re-derived from openpyxl's reading and compared with the committed `firstPhysical` and `windows`. `identity.json` is checked against the logical rule that a candidate is visible
only when it is complete, not cancelled and equal in snapshot owner, revision, generation and worksheet part. Nothing here imports this repository's index.

  /Users/ueli/Documents/semio/.venv/bin/python <this file> verify
"""

import io
import json
import sys
import zipfile
from pathlib import Path

import openpyxl
from openpyxl.worksheet._reader import WorkSheetParser

ARTIFACT = Path(__file__).resolve().parents[2]
TESTS = ARTIFACT / "🏅️standards" / "🔖️ecma-376" / "🪆️subsets" / "🧱️base" / "🧬️schema" / "💡️inferences" / "🪟️viewport-index" / "🧪️tests"
NAMESPACE = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"


def sheet_xml(rows: list[dict]) -> bytes:
    body = ""
    for row in rows:
        cells = "".join(f'<c r="{cell["r"]}"/>' if "r" in cell else "<c/>" for cell in row["cells"])
        body += f'<row r="{row["r"]}">{cells}</row>' if "r" in row else f"<row>{cells}</row>"
    return f'<worksheet xmlns="{NAMESPACE}"><sheetData>{body}</sheetData></worksheet>'.encode()


def physical_cells(xml: bytes) -> list[tuple[int, int, list[int]]]:
    found = []
    for position, (_, cells) in enumerate(WorkSheetParser(io.BytesIO(xml), {}).parse()):
        found += [(cell["row"], cell["column"], [0, position, index]) for index, cell in enumerate(cells)]
    return found


def first_physical(cells: list[tuple[int, int, list[int]]]) -> list[dict]:
    first = {}
    for row, col, path in cells:
        first.setdefault((row, col), path)
    return [{"row": row, "col": col, "path": path} for (row, col), path in sorted(first.items())]


def replace_sheet(package: bytes, xml: bytes) -> bytes:
    buffer = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(package)) as source, zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as target:
        for info in source.infolist():
            target.writestr(info.filename, xml if info.filename == "xl/worksheets/sheet1.xml" else source.read(info.filename))
    return buffer.getvalue()


def visible(case: dict) -> bool:
    return case["complete"] and not case["cancelled"] and not case["identity"]


def verify() -> None:
    law = json.loads((TESTS / "physical.json").read_text(encoding="utf-8"))
    xml = sheet_xml(law["rows"])
    derived = first_physical(physical_cells(xml))
    assert derived == law["firstPhysical"], f"openpyxl reads {derived!r}"
    print(f"[viewport-index] openpyxl parser reproduces {len(derived)} first physical cells")
    base = io.BytesIO()
    openpyxl.Workbook().save(base)
    loaded = openpyxl.load_workbook(io.BytesIO(replace_sheet(base.getvalue(), xml)))
    sheet = loaded.worksheets[0]
    assert sorted(sheet._cells) == sorted((cell["row"], cell["col"]) for cell in law["firstPhysical"]), "openpyxl workbook cells differ"
    print("[viewport-index] openpyxl.load_workbook reads the same coordinate set")
    for window in law["windows"]:
        (first_row, last_row), (first_col, last_col) = window["rows"], window["cols"]
        found = [[cell["row"], cell["col"]] for cell in derived if first_row <= cell["row"] <= last_row and first_col <= cell["col"] <= last_col]
        assert found == window["expected"], f"window {window['rows']}x{window['cols']}: {found!r}"
    print(f"[viewport-index] {len(law['windows'])} windows re-derived")
    identity = json.loads((TESTS / "identity.json").read_text(encoding="utf-8"))
    for case in identity["cases"]:
        assert visible(case) == case["visible"], case["name"]
    print(f"[viewport-index] {len(identity['cases'])} identity cases re-derived")
    print("the physical index law replays")


if __name__ == "__main__":
    if sys.argv[1:] != ["verify"]:
        raise SystemExit(__doc__)
    verify()
