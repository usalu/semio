"""✂️ Checks clear-intent coordinates and blank/style behavior with openpyxl."""
import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string

fixture=Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "clear-intent-law.json"
for case in json.loads(fixture.read_text())["cases"]:
    coordinates=[tuple(key) for key in case["coordinates"]]
    valid=(not case.get("restore",False) and bool(coordinates) and len(coordinates)<=4096 and all(1<=r<=1048576 and 0<=c<=16383 for r,c in coordinates) and all(a<b for a,b in zip(coordinates,coordinates[1:])))
    assert valid==case["accepted_intent"]
    assert ([list(key) for key in coordinates] if valid else []) == case["issued"]
    if "cells" not in case:
        continue
    book=Workbook(); sheet=book.active
    for entry in case["cells"]:
        col,row=coordinate_from_string(entry["ref"])
        assert [row,column_index_from_string(col)-1] in case["coordinates"]
        cell=sheet[entry["ref"]];cell.value=entry["value"]
        if entry["styled"]: cell.font=Font(bold=True)
        cell.value=None
    stream=io.BytesIO();book.save(stream);stream.seek(0);result=load_workbook(stream).active
    for entry in case["cells"]:
        cell=result[entry["ref"]];assert cell.value is None
        if entry["styled"]: assert cell.font.bold
print("openpyxl clear intent cases: 5")
