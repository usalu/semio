"""📐 Verify a persisted worksheet's lower-right addressed cell using openpyxl."""
from io import BytesIO
import json
from pathlib import Path
import sys

from openpyxl import Workbook, load_workbook
from openpyxl.utils.cell import coordinate_to_tuple

fixture = json.loads(Path(sys.argv[1]).read_text())
for case in fixture:
    workbook = Workbook()
    for entry in case["cells"]:
        cell = workbook.active[entry["ref"]]
        if "formula" in entry:
            cell.value = "=" + entry["formula"]
        elif entry.get("style"):
            cell.number_format = "0.00"
        else:
            cell.value = entry["value"]
    saved = BytesIO()
    workbook.save(saved)
    saved.seek(0)
    worksheet = load_workbook(saved).active
    destination = worksheet.calculate_dimension().split(":")[-1]
    assert destination == case["end"], (case["name"], destination)
    assert [axis - 1 for axis in coordinate_to_tuple(destination)] == case["point"]
print(f"{len(fixture)} saved worksheet dimensions agree with openpyxl")
