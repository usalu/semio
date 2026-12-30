"""🔒 Author or independently inspect the locked workbook used by the browser journey."""
import json
import sys
from pathlib import Path
from openpyxl import Workbook, load_workbook

fixture = json.loads((Path(__file__).parent / "worksheet-lifecycle-journey.json").read_text())
mode, path = sys.argv[1:]
if mode == "create":
    book = Workbook()
    book.remove(book.active)
    for sheet in fixture["initial"]:
        ws = book.create_sheet(sheet["name"])
        for cell in sheet["cells"]:
            ws[cell["ref"]] = cell["value"]
    book.security.lockStructure = True
    book.save(path)
    book.close()
elif mode != "check":
    raise ValueError(mode)
book = load_workbook(path, data_only=False)
assert book.security.lockStructure is True, "workbook structure lock missing"
assert book.sheetnames == fixture["orders"]["initial"], book.sheetnames
for sheet in fixture["initial"]:
    for cell in sheet["cells"]:
        assert book[sheet["name"]][cell["ref"]].value == cell["value"]
book.close()
print(f"{mode}: locked structure, sheet order and cells verified")
