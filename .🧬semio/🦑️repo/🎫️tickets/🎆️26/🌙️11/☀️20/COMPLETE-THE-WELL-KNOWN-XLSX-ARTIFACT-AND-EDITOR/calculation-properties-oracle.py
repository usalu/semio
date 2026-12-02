import json
import sys
from pathlib import Path
from xml.etree import ElementTree

from openpyxl.workbook.properties import CalcProperties


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
workbooks = Path(sys.argv[2])
for case in fixture:
    ns = {"s": case.get("namespace", "http://schemas.openxmlformats.org/spreadsheetml/2006/main")}
    root = ElementTree.parse(workbooks / (case["id"] + ".xml")).getroot()
    nodes = root.findall("s:calcPr", ns)
    assert len(nodes) == 1, case["id"]
    assert list(root).index(nodes[0]) < list(root).index(root.find("s:extLst", ns)), case["id"]
    actual = CalcProperties.from_tree(nodes[0])
    expected = CalcProperties.from_tree(ElementTree.Element("calcPr", case["result"]))
    assert actual == expected, case["id"]
print(f"{len(fixture)} workbook calculation properties matched openpyxl")
