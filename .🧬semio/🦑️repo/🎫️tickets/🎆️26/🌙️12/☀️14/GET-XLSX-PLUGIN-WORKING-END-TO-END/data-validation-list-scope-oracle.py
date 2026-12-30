import io
import json
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

fixture = json.loads(Path(__file__).with_name("data-validation-list-scope-cases.json").read_text())
for case in fixture["cases"]:
    book = Workbook()
    sheet = book.active
    if case.get("invalidMarkup"):
        node = ET.Element("dataValidation", {"sqref": case["rules"][0]["scope"]})
        ET.SubElement(node, "unknown")
        node = ET.fromstring(ET.tostring(node))
        assert node.attrib["sqref"] == case["rules"][0]["scope"] and node[0].tag == "unknown"
        continue
    if case.get("invalidScope"):
        try:
            DataValidation(type="list", formula1=case["rules"][0]["formula"]).add(case["rules"][0]["scope"])
        except (ValueError, TypeError):
            continue
        raise AssertionError("independent range parser accepted malformed scope")
    for item in case["rules"]:
        rule = DataValidation(type=item["type"], formula1=item["formula"], formula2=item["formula2"], allow_blank=item["allow"], showErrorMessage=item["show"], errorStyle=item["style"])
        sheet.add_data_validation(rule)
        for scope in item["scope"].split():
            rule.add(scope)
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    with zipfile.ZipFile(data) as package:
        root = ET.fromstring(package.read("xl/worksheets/sheet1.xml"))
    raw = root.findall(".//{http://schemas.openxmlformats.org/spreadsheetml/2006/main}dataValidation")
    assert len(raw) == len(case["rules"]), case["id"]
    for node, item in zip(raw, case["rules"]):
        if item["show"] is None:
            assert "showErrorMessage" not in node.attrib, case["id"]
    data.seek(0)
    saved = load_workbook(data).active.data_validations.dataValidation
    assert len(saved) == len(case["rules"]), case["id"]
    for rule, item in zip(saved, case["rules"]):
        assert rule.formula1 == item["formula"] and rule.formula2 == item["formula2"] and rule.showErrorMessage == (item["show"] if item["show"] is not None else False), case["id"]
        assert (case["target"] in rule) == (case["target"] in DataValidation(sqref=item["scope"])), case["id"]
print(f"{len(fixture['cases'])} scope/source custody cases passed; openpyxl does not enforce validation")
