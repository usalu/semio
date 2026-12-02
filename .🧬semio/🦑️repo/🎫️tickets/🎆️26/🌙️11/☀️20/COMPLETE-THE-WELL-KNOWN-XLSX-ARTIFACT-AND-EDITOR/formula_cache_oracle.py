from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json
import sys
import xml.etree.ElementTree as ET

import formulas
from openpyxl import Workbook, load_workbook
from openpyxl.workbook.defined_name import DefinedName


def main(destination):
    destination.mkdir(parents=True, exist_ok=True)
    workbook = Workbook()
    workbook.calculation.fullCalcOnLoad = False
    sheet = workbook.active
    sheet.title = "Data"
    for cell, value in {"A1": 1, "A2": 3, "A3": 8, "B1": "=MEDIAN(A1:A3)", "B2": "=B1+1", "C1": "=Source+1", "D1": "=1/0", "E1": 10, "F1": "=MissingName+1", "F2": "=IFERROR(F1,5)"}.items():
        sheet[cell] = value
    workbook.defined_names.add(DefinedName("Source", attr_text="Data!$A$2"))
    caches = {"B1": "3", "B2": "4", "C1": "4", "D1": "#DIV/0!", "F1": "#NAME?", "F2": "5"}
    path = destination / "📊️workbook.xlsx"
    original = BytesIO()
    workbook.save(original)
    with ZipFile(original) as source, ZipFile(path, "w") as target:
        for entry in source.infolist():
            data = source.read(entry.filename)
            if entry.filename == "xl/worksheets/sheet1.xml":
                root = ET.fromstring(data)
                namespace = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
                for cell in root.iter(namespace + "c"):
                    if cell.get("r") in caches:
                        value = cell.find(namespace + "v")
                        value.text = caches[cell.get("r")]
                        if cell.get("r") in ("D1", "F1"):
                            cell.set("t", "e")
                data = ET.tostring(root, encoding="utf-8", xml_declaration=True)
            target.writestr(entry, data)
    formulas_view = load_workbook(path, data_only=False)
    values_view = load_workbook(path, data_only=True)
    assert formulas_view["Data"]["B1"].value == "=MEDIAN(A1:A3)"
    assert formulas_view.calculation.fullCalcOnLoad is False
    assert formulas_view.defined_names["Source"].attr_text == "Data!$A$2"
    assert {key: values_view["Data"][key].value for key in caches} == {"B1": 3, "B2": 4, "C1": 4, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5}
    assert float(formulas.Parser().ast("=MEDIAN(1,3,8)")[1].compile()()) == 3
    expected = {"unrelated_edit": {"E1": 11, "B1": 3, "B2": 4, "C1": 4, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5}, "dependency_edit": {"A2": 5, "B1": None, "B2": None, "C1": 6, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5}}
    (destination / "🔣️.json").write_text(json.dumps(expected, indent=2) + "\n")


def verify(directory):
    cases = {
        "unrelated_edit": {"E1": 11, "B1": 3, "B2": 4, "C1": 4, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5},
        "dependency_edit": {"A2": 5, "B1": None, "B2": None, "C1": 6, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5},
        "manual": {"A2": 5, "B1": None, "B2": None, "C1": 6, "D1": "#DIV/0!", "F1": "#NAME?", "F2": 5},
    }
    for case, expected in cases.items():
        path = directory / (case + ".xlsx")
        values = load_workbook(path, data_only=True)
        expressions = load_workbook(path, data_only=False)
        assert {key: values["Data"][key].value for key in expected} == expected, case
        assert expressions["Data"]["B1"].value == "=MEDIAN(A1:A3)"
        assert expressions["Data"]["C1"].value == "=Source+1"
        assert expressions.defined_names["Source"].attr_text == "Data!$A$2"
        if case == "dependency_edit":
            assert expressions.calculation.fullCalcOnLoad is True
        if case == "unrelated_edit":
            assert expressions.calculation.fullCalcOnLoad is False
        if case == "manual":
            assert expressions.calculation.calcMode == "manual"
            with ZipFile(path) as package:
                root = ET.fromstring(package.read("xl/workbook.xml"))
                properties = root.find("{http://schemas.openxmlformats.org/spreadsheetml/2006/main}calcPr")
                assert properties is not None and properties.get("fullCalcOnLoad") is None
    print("openpyxl verified unrelated_edit, dependency_edit, and manual")


if __name__ == "__main__":
    if sys.argv[1] == "verify":
        verify(Path(sys.argv[2]))
    else:
        main(Path(sys.argv[1]))
