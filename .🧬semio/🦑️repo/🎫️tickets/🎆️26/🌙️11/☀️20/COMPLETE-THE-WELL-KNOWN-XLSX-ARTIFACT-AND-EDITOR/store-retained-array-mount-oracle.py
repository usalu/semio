from copy import deepcopy
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json

from lxml import etree
from openpyxl import Workbook, load_workbook

fixture = Path(__file__).parent / "🗑️generated/store-retained-array-mount-law/retained-array-store.json"
case = json.loads(fixture.read_text())
namespaces = {
    "transitional": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "strict": "http://purl.oclc.org/ooxml/spreadsheetml/main",
}

def check_workbook(xml, expected):
    original = BytesIO()
    workbook = Workbook()
    workbook.active.title = "Sheet 0"
    workbook.save(original)
    replaced = BytesIO()
    with ZipFile(original) as source, ZipFile(replaced, "w") as target:
        for name in source.namelist():
            target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else source.read(name))
    workbook = load_workbook(replaced, data_only=True)
    sheet = workbook["Sheet 0"]
    assert tuple(sheet[address].value for address in ("F1", "B2", "B3", "B4")) == expected
    workbook.close()

for profile in case["profiles"]:
    namespace = namespaces[profile]
    before = etree.fromstring(case["worksheet"].replace("{namespace}", namespace).encode())
    after = deepcopy(before)
    xml = lambda name: f"{{{namespace}}}{name}"
    data = after.find(xml("sheetData"))
    old_data = before.find(xml("sheetData"))
    first = data.find(f".//{xml('c')}[@r='B2']")
    assert first.find(xml("f")).get("ref") == "B2:B4"
    first.remove(first.find(xml("f")))
    first.find(xml("v")).text = str(case["replacement"][0])
    row = data.find(f"{xml('row')}[@r='3']")
    assert row.find(f"{xml('c')}[@r='B3']") is None
    new_cell = etree.SubElement(row, xml("c"), r="B3")
    etree.SubElement(new_cell, xml("v")).text = str(case["replacement"][1])
    last = data.find(f".//{xml('c')}[@r='B4']")
    last.remove(last.find(xml("v")))
    assert last.attrib == {"r": "B4", "s": "0"} and len(last) == 0
    for address in ("F1", "A2", "A3", "A4"):
        path = f".//{xml('c')}[@r='{address}']"
        assert etree.tostring(data.find(path)) == etree.tostring(old_data.find(path))
    for neighbor in ("sheetFormatPr", "pageMargins"):
        assert etree.tostring(after.find(xml(neighbor))) == etree.tostring(before.find(xml(neighbor)))
    if profile == "transitional":
        check_workbook(etree.tostring(before), (7, 2, None, 6))
        check_workbook(etree.tostring(after), (7, *case["replacement"], None))
    after.replace(data, deepcopy(old_data))
    assert etree.tostring(after) == etree.tostring(before)
    print(f"{profile}: independent XML replacement and exact restoration passed")
print("OpenPyXL independently decoded both Transitional workbook states")
