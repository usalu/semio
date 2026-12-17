"""Independently verify the worksheet child replacement and untouched sibling from the shared TSV."""

import csv
import sys
from pathlib import Path

from lxml import etree


def main(table):
    with table.open(encoding="utf-8", newline="") as stream:
        cases = list(csv.DictReader(stream, delimiter="\t"))
    for case in cases:
        worksheet = etree.Element("worksheet")
        etree.SubElement(worksheet, "sheetPr")
        etree.SubElement(worksheet, "dimension", ref="A1:B9")
        original = etree.SubElement(worksheet, "sheetData")
        etree.SubElement(original, "row", r="1").text = case["before"]
        adjacent = etree.SubElement(worksheet, "extLst", name=case["adjacent"])
        adjacent.text = case["adjacent"]
        preserved = etree.tostring(adjacent)
        post = etree.Element("sheetData")
        etree.SubElement(post, "row", r="1").text = case["after"]
        worksheet.replace(original, post)
        parsed = etree.fromstring(etree.tostring(worksheet))
        assert parsed[2][0].text == case["after"]
        assert etree.tostring(parsed[3]) == preserved
        assert original[0].text == case["before"]
        assert case["part"].startswith("xl/worksheets/")
    print(f"lxml verified {len(cases)} worksheet XML replacement fixtures")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
