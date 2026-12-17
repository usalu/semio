"""Verify the whole sheet-data inverse against an independent workbook reopen."""

import copy
import csv
import io
import sys
import zipfile
from pathlib import Path

from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font
from openpyxl.worksheet.formula import ArrayFormula


def zip_with_sheet(package, path, replacement):
    result = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(package)) as source, zipfile.ZipFile(result, "w") as archive:
        for member in source.infolist():
            archive.writestr(member, replacement if member.filename == path else source.read(member.filename))
    result.seek(0)
    return result


def semantic_xml(node):
    if isinstance(node, etree._Comment):
        return ("comment", node.text, node.tail)
    return (node.tag, tuple(sorted(node.attrib.items())), node.text, node.tail, tuple(map(semantic_xml, node)))


def main(table):
    with table.open(encoding="utf-8", newline="") as stream:
        case = next(csv.DictReader(stream, delimiter="\t"))
    workbook = Workbook()
    sheet = workbook.active
    sheet[case["anchor"]] = ArrayFormula(case["group"], "=COLUMN(A1:B1)")
    sheet[case["anchor"]].font = Font(bold=True)
    sheet[case["adjacent"]] = case["text"]
    original = io.BytesIO()
    workbook.save(original)
    workbook.close()
    part = "xl/worksheets/sheet1.xml"
    data_tag = f"{{{case['namespace']}}}sheetData"
    with zipfile.ZipFile(original) as archive:
        root = etree.fromstring(archive.read(part))
    before = root.find(data_tag)
    before.set("{urn:fixture}extension", case["extension"])
    before.insert(0, etree.Comment(case["comment"]))
    preserved = copy.deepcopy(before)
    original_data = semantic_xml(before)
    forward = copy.deepcopy(before)
    anchor = forward.xpath("./s:row/s:c[@r=$anchor]", namespaces={"s": case["namespace"]}, anchor=case["anchor"])[0]
    formula = anchor.find(f"{{{case['namespace']}}}f")
    anchor.remove(formula)
    anchor.find(f"{{{case['namespace']}}}v").text = case["replacement"]
    root.replace(before, forward)
    assert semantic_xml(preserved) == original_data

    after = load_workbook(zip_with_sheet(original.getvalue(), part, etree.tostring(root)))
    assert after.active[case["anchor"]].value == int(case["replacement"])
    assert after.active[case["anchor"]].font.bold
    assert after.active[case["adjacent"]].value == case["text"]
    after.close()

    root.replace(forward, preserved)
    assert semantic_xml(root.find(data_tag)) == original_data
    restored = load_workbook(zip_with_sheet(original.getvalue(), part, etree.tostring(root)))
    assert restored.active.array_formulae[case["anchor"]] == case["group"]
    assert restored.active[case["anchor"]].font.bold
    assert restored.active[case["adjacent"]].value == case["text"]
    restored.close()
    print("lxml and openpyxl verified whole sheet-data preservation and independent reopen")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
