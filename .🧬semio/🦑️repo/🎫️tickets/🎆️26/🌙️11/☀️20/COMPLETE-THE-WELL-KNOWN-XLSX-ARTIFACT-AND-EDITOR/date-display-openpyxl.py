import json
from pathlib import Path

from openpyxl.styles.numbers import BUILTIN_FORMATS
from openpyxl.utils.datetime import MAC_EPOCH, WINDOWS_EPOCH, from_excel


ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
fixture = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format/📅️date-display.json"
cells = json.loads(fixture.read_text())["cells"]
assert BUILTIN_FORMATS[14] == "mm-dd-yy"
assert BUILTIN_FORMATS[22] == "m/d/yy h:mm"

checked = 0
for cell in cells:
    system, serial = cell["system"], cell["value"]
    epoch = WINDOWS_EPOCH if system == 1900 else MAC_EPOCH
    if system == 1900 and serial == 60:
        continue
    civil = epoch if system == 1904 and serial == 0 else from_excel(serial, epoch)
    year = civil.year % 100
    if cell["format"] == 14:
        actual = f"{civil.month:02}-{civil.day:02}-{year:02}"
    else:
        actual = f"{civil.month}/{civil.day}/{year:02} {civil.hour}:{civil.minute:02}"
    assert actual == cell["display"], (cell, actual)
    checked += 1
print(f"Openpyxl matched {checked} real calendar dates.")
