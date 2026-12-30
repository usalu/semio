import json
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
fixture = json.loads((base / "🧪️tests/🧫️fixtures/🧬️dynamic-array-metadata.json").read_text())
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "d": "http://schemas.microsoft.com/office/spreadsheetml/2017/dynamicarray"}
for case in fixture["cases"]:
    root = ET.fromstring(case["metadataXml"])
    types = root.findall("s:metadataTypes/s:metadataType", ns)
    future = {node.attrib["name"]: node for node in root.findall("s:futureMetadata", ns)}
    actual = []
    for index, book in enumerate(root.findall("s:cellMetadata/s:bk", ns), 1):
        for record in book.findall("s:rc", ns):
            name = types[int(record.attrib["t"]) - 1].attrib["name"]
            blocks = future[name].findall("s:bk", ns)
            block = blocks[int(record.attrib["v"])]
            properties = block.find(".//d:dynamicArrayProperties", ns)
            if name == "XLDAPR" and properties is not None and properties.attrib.get("fDynamic") in ("1", "true"):
                actual.append(index)
    assert actual == case["dynamicIndices"], (case["id"], actual)
book = Workbook()
book.active["A1"] = ArrayFormula(ref="A1:A3", text="=B1:B3*2")
buffer = BytesIO()
book.save(buffer)
with ZipFile(buffer) as archive:
    root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    cell = next(c for c in root.findall(".//s:c", ns) if c.attrib.get("r") == "A1")
    assert cell is not None and "cm" not in cell.attrib
    assert cell.find("s:f", ns).attrib == {"t": "array", "ref": "A1:A3"}
print("independent XML metadata and legacy array checks passed")
