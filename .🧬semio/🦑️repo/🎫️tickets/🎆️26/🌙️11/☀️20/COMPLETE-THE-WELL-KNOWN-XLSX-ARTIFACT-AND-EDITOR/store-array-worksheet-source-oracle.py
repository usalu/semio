"""Verify the worksheet subtree and namespace with independent package and XML readers."""

import csv
import io
import sys
import zipfile
from pathlib import Path

from lxml import etree
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula


def main(case_file):
    with case_file.open(encoding="utf-8", newline="") as stream:
        cases = list(csv.DictReader(stream, delimiter="\t"))
    workbook = Workbook()
    sheet = workbook.active
    sheet["A1"] = ArrayFormula("A1:B1", "=COLUMN(A1:B1)")
    sheet["B1"] = 2
    sheet["X8"] = "untouched"
    package = io.BytesIO()
    workbook.save(package)
    workbook.close()
    with zipfile.ZipFile(package) as archive:
        transitional_bytes = archive.read("xl/worksheets/sheet1.xml")
    transitional_namespace = etree.QName(etree.fromstring(transitional_bytes)).namespace

    for case in cases:
        namespace = case["namespace"]
        xml = transitional_bytes.replace(transitional_namespace.encode(), namespace.encode())
        root = etree.fromstring(xml)
        index, data = next((index, child) for index, child in enumerate(root) if etree.QName(child).localname == "sheetData")
        assert etree.QName(root).namespace == etree.QName(data).namespace == namespace
        assert index == int(case["sheet_data_child"])
        formula = data.find(f"{{{namespace}}}row/{{{namespace}}}c/{{{namespace}}}f")
        assert formula.get("t") == "array" and formula.get("ref") == "A1:B1"
        assert data.xpath("./m:row/m:c[@r='X8']//m:t/text()", namespaces={"m": namespace}) == ["untouched"]
    print(f"openpyxl and lxml verified {len(cases)} sheet-data source fixtures")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
