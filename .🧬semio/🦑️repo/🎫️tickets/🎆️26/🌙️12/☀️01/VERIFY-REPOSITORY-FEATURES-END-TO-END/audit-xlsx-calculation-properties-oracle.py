import json
from pathlib import Path
from xml.etree import ElementTree as ET
from openpyxl.workbook.properties import CalcProperties

NS = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
cases = json.loads(Path(__file__).with_name("xlsx-calculation-properties-cases.json").read_text())
for case in cases:
    root = ET.Element(f"{{{NS}}}workbook")
    for child in case["children"]:
        ET.SubElement(root, f"{{{NS}}}{child}", case.get("old", {}) if child == "calcPr" else {})
    before = ET.tostring(root)
    matches = [i for i, child in enumerate(root) if child.tag == f"{{{NS}}}calcPr"]
    old = ET.tostring(root[matches[0]]) if matches else None
    authored = case["node"]
    if authored is not None:
        CalcProperties(**authored)
    action = case["action"]
    if action == "insert":
        root.insert(case["index"], ET.Element(f"{{{NS}}}calcPr", authored))
    elif action == "replace":
        root[case["index"]] = ET.Element(f"{{{NS}}}calcPr", authored)
    elif action == "remove":
        del root[case["index"]]
    if action != "none":
        if authored is not None:
            del root[case["index"]]
        if old is not None:
            root.insert(case["index"], ET.fromstring(old))
    assert ET.tostring(root) == before, case["name"]
print(f"{len(cases)} independent workbook calculation-property inverse cases passed")
