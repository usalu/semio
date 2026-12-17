"""🧪️ Independently checks the neutral paste and sparse XML batches."""
import csv
import json
from pathlib import Path
import xml.etree.ElementTree as ET

from openpyxl import Workbook, load_workbook


def paste_cases(workspace, generated):
    """📝️ Writes the neutral clipboard rectangles with OpenPyXL and reloads them."""
    base = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
    fixture = json.loads((base / "✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/🔣️.json").read_text())
    for name, top, left in [("vacantCellBatch", 2, 3), ("mixedCellBatch", 1, 2), ("occupiedTypedBatch", 1, 1)]:
        case = fixture[name]
        workbook = Workbook()
        sheet = workbook.active
        sheet["A1"] = "Name"
        for row, value in [(1, 10), (2, 20), (3, "=SUM(B1:B2)")]:
            sheet.cell(row, 2, value)
        for row, fields in enumerate(csv.reader(case["input"].splitlines(), delimiter="\t"), top):
            for col, field in enumerate(fields, left):
                value = {"TRUE": True, "FALSE": False}.get(field, int(field) if field.isdecimal() else field)
                sheet.cell(row, col, value)
        path = generated / f"{name}.xlsx"
        workbook.save(path)
        written = load_workbook(path)
        sheet = written.active
        actual = [[sheet.cell(r, c).value for c in range(left, left + len(expected))]
                  for r, expected in enumerate(case["values"], top)]
        assert actual == case["values"], (name, actual)
        if "sum" in case:
            assert sheet["B3"].value == "=SUM(B1:B2)"
            assert sum(v for v in (sheet["B1"].value, sheet["B2"].value) if type(v) in (int, float)) == case["sum"]


def xml_patch(workspace):
    """🌿️ Applies the neutral child edits with Python's XML tree."""
    base = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
    fixture = json.loads((base / "🧬️schema/🧬️mutations/🧪️tests/🔬️unit/sparse-xml-children.json").read_text())
    tree = ET.Element("row")
    for value in fixture["base"]:
        ET.SubElement(tree, "value").text = value
    for index, value in fixture["modify"]:
        tree[index].text = value
    for index in sorted(fixture["remove"], reverse=True):
        del tree[index]
    for index, value in sorted(fixture["insert"]):
        child = ET.Element("value")
        child.text = value
        tree.insert(index, child)
    assert [child.text for child in tree] == fixture["expected"]


def main():
    """📦️ Runs the XLSX and XML reference implementations on the same fixtures."""
    ticket = Path(__file__).resolve().parent
    workspace = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
    generated = ticket / "🗑️generated" / "vacant-paste-oracle"
    generated.mkdir(parents=True, exist_ok=True)
    paste_cases(workspace, generated)
    xml_patch(workspace)
    print("The OpenPyXL paste cases and the ElementTree child patch match")


if __name__ == "__main__":
    main()
