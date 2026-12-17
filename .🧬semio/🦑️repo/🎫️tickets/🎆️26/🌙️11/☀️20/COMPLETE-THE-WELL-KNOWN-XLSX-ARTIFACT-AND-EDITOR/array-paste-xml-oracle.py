"""📐 Verify sparse paste targets against array refs read from SpreadsheetML."""
import csv
from pathlib import Path
import sys
from lxml import etree
from openpyxl.utils.cell import get_column_letter, range_boundaries


def coordinate(row, column):
    return f"{get_column_letter(column + 1)}{row}"


def points(field):
    return [tuple(map(int, point.split(","))) for point in field.split(";") if point]


def verify_case(case, namespace):
    def tag(local):
        return f"{{{namespace}}}{local}"

    sheet = etree.Element(tag("worksheet"), nsmap={None: namespace})
    data = etree.SubElement(sheet, tag("sheetData"))
    for first_row, first_col, last_row, last_col in points(case["arrays"]):
        row = etree.SubElement(data, tag("row"), r=str(first_row))
        cell = etree.SubElement(row, tag("c"), r=coordinate(first_row, first_col))
        span = f"{coordinate(first_row, first_col)}:{coordinate(last_row, last_col)}"
        etree.SubElement(cell, tag("f"), t="array", ref=span).text = "1"
    if case["case"] == "numeric-follower":
        row_num, column = points(case["targets"])[0]
        row = etree.SubElement(data, tag("row"), r=str(row_num))
        cell = etree.SubElement(row, tag("c"), r=coordinate(row_num, column))
        etree.SubElement(cell, tag("v")).text = "1"
    parsed = etree.fromstring(etree.tostring(sheet))
    spans = [range_boundaries(node.get("ref")) for node in parsed.findall(f".//{tag('f')}")]
    covered = any(
        top <= row <= bottom and left <= col + 1 <= right
        for row, col in points(case["targets"])
        for left, top, right, bottom in spans
    )
    assert case["result"] == ("group" if covered else "clear"), case


with Path(sys.argv[1]).open(newline="", encoding="utf-8") as source:
    cases = list(csv.DictReader(source, delimiter="\t"))
for namespace in (
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "http://purl.oclc.org/ooxml/spreadsheetml/main",
):
    for case in cases:
        verify_case(case, namespace)
print(f"lxml and openpyxl agreed on {2 * len(cases)} SpreadsheetML array cases")
