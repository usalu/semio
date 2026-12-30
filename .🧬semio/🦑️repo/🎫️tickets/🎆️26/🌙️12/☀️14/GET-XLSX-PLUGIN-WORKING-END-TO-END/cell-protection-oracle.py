"""🔒 Author and independently inspect the protected worksheet fixture."""
import json
import sys
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Protection

fixture = json.loads((Path(__file__).parent / "cell-protection-fixture.json").read_text())
mode, path = sys.argv[1:]
if mode == "create":
    book = Workbook()
    sheet = book.active
    sheet.title = fixture["sheet"]
    sheet[fixture["locked"]["ref"]] = fixture["locked"]["value"]
    sheet[fixture["unlocked"]["ref"]] = fixture["unlocked"]["value"]
    sheet[fixture["unlocked"]["ref"]].protection = Protection(locked=False)
    sheet.protection.sheet = True
    book.save(path)
    book.close()
elif mode not in ("input", "export"):
    raise ValueError(mode)
book = load_workbook(path, data_only=False)
assert book.sheetnames == [fixture["sheet"]]
sheet = book[fixture["sheet"]]
locked, unlocked = sheet[fixture["locked"]["ref"]], sheet[fixture["unlocked"]["ref"]]
assert sheet.protection.sheet is True and locked.protection.locked is True and unlocked.protection.locked is False
assert locked.value == fixture["locked"]["value"]
assert unlocked.value == fixture["unlocked"]["edit" if mode == "export" else "value"]
book.close()
print(f"{mode}: worksheet protection, cell styles and values verified")
