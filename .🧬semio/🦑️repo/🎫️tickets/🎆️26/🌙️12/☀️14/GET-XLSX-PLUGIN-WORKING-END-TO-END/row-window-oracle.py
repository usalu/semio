"""🧮 Compare indexed XLSX viewport fixtures to an independent XML walk."""
import json
import sys
from pathlib import Path
from lxml import etree

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for case in fixture["cases"]:
    namespace = "http://purl.oclc.org/ooxml/spreadsheetml/main" if case.get("strict") else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    def qualified(name):
        return f"{{{namespace}}}{name}"
    worksheet = etree.Element(qualified("worksheet"))
    data = etree.SubElement(worksheet, qualified("sheetData"))
    for run in case["rows"]:
        for _ in range(run.get("implicit", 1)):
            row = etree.SubElement(data, "{urn:fixture:foreign}row" if "foreign" in run else qualified("row"))
            if "row" in run or "foreign" in run:
                row.set("r", str(run.get("row", run.get("foreign"))))
            if not run.get("empty", False):
                bindings = {"local": namespace} if run.get("localCellPrefix") else None
                etree.SubElement(row, qualified("c"), nsmap=bindings)
    decoded = etree.fromstring(etree.tostring(worksheet))
    previous = 0
    selected = {}
    locally_bound = []
    offsets = set(case["coordinates"]) if "coordinates" in case else range(*case["window"])
    for index, row in enumerate(decoded.find(qualified("sheetData"))):
        if row.tag != qualified("row"):
            continue
        previous = int(row.get("r", previous + 1))
        if previous - 1 in offsets and row.find(qualified("c")) is not None:
            selected.setdefault(previous, index)
            cell = row.find(qualified("c"))
            if cell.nsmap != row.nsmap:
                locally_bound.append(previous)
    assert locally_bound == case.get("ownedScopes", []), case["name"]
    assert list(map(list, selected.items())) == case["expected"], case["name"]
print(f'{len(fixture["cases"])} independent lxml cases passed')
