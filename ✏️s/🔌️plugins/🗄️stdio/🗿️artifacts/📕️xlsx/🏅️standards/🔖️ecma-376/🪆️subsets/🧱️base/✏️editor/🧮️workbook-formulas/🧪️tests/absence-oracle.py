from io import BytesIO
import json
from pathlib import Path
import sqlite3
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula

cases = json.loads((Path(__file__).parent / "absence-cases.json").read_text())
db = sqlite3.connect(":memory:")
keys = ("issuer", "lease", "snapshot", "generation", "revision", "worksheet", "path")
for case in cases["cases"]:
    bound = [json.dumps(case["bound"][key], sort_keys=True) for key in keys]
    current = [json.dumps(case["current"][key], sort_keys=True) for key in keys]
    same = db.execute("select " + " and ".join("? = ?" for _ in keys), [v for pair in zip(bound, current) for v in pair]).fetchone()[0]
    root = ET.fromstring(case["cellXml"])
    assert root.tag == "{" + case["namespace"] + "}c", case["id"]
    present = any(node.tag == "{" + case["namespace"] + "}f" for node in root)
    actual = ("refused" if not same or not case["settled"] else
              "pending" if case["cancelled"] or not case["funded"] or not case["scanComplete"] else
              "present" if present else "absent")
    assert actual == case["expected"], case["id"]

for case in cases["retirementCases"]:
    allowed = db.execute("select ? = ? and ?", (case["issuer"], case["retirementIssuer"], case["retirementActive"])).fetchone()[0]
    actual = "refused" if not allowed else "returned" if case["funded"] else "pending"
    assert actual == case["expected"], case["id"]

for line in (Path(__file__).parent / "formula-shapes.tsv").read_text().splitlines():
    profile, shape, expected = line.split("\t")
    namespace = "http://purl.oclc.org/ooxml/spreadsheetml/main" if profile == "strict" else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    content = {"value": "<v/>", "empty-formula": "<f/>", "foreign-formula": "<x:f/>", "nested-formula": "<ext><f/></ext>"}[shape]
    cell = ET.fromstring(f'<c xmlns="{namespace}" xmlns:x="urn:foreign">{content}</c>')
    assert ("present" if any(node.tag == "{" + namespace + "}f" for node in cell) else "absent") == expected

book = Workbook()
book.active["A1"] = ArrayFormula(ref="A1", text="=1+2")
output = BytesIO()
book.save(output)
with ZipFile(output) as archive:
    root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    formula = root.find(".//s:c[@r='A1']/s:f", ns)
    assert formula is not None and formula.attrib == {"t": "array", "ref": "A1"} and formula.text == "1+2"
    assert root.find(".//s:c[@r='B1']/s:f", ns) is None
print(f"{len(cases['cases'])} observations, {len(cases['retirementCases'])} retirement cases and openpyxl XML passed")
