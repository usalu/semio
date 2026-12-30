"""Validate displayed-sheet witnesses using openpyxl and lxml."""
import json
from pathlib import Path
from zipfile import ZipFile
import openpyxl
from lxml import etree

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🧪️tests/🧫️fixtures")
cases = json.loads((root / "active-tab.json").read_text())
for case in cases:
    name = {"hidden": "active-hidden.xlsx", "out-of-range": "active-out-of-range.xlsx"}.get(case.get("file"), "active-tab.xlsx")
    path = root / name
    wb = openpyxl.load_workbook(path)
    with ZipFile(path) as archive:
        doc = etree.fromstring(archive.read("xl/workbook.xml"))
    sheets = doc.xpath("//*[local-name()='sheets']/*[local-name()='sheet']")
    ids = [next(value for key, value in sheet.attrib.items() if key.endswith('}id')) for sheet in sheets]
    assert [sheet.get('name') for sheet in sheets] == wb.sheetnames
    pin = case.get("pin")
    nav = case.get("navigator")
    chosen = ids.index(pin) if pin in ids else ids.index(nav) if nav in ids else None
    if chosen is None:
        views = doc.xpath("//*[local-name()='bookViews']/*[local-name()='workbookView']")
        try: active = int(views[0].get('activeTab', '0')) if views else 0
        except ValueError: active = 0
        visible = [sheet.sheet_state == 'visible' for sheet in wb.worksheets]
        chosen = active if 0 <= active < len(visible) and visible[active] else next((i for i, item in enumerate(visible) if item), 0)
    assert wb.sheetnames[chosen] == case['expected'], case['name']
print(f"validated {len(cases)} displayed-sheet cases")
