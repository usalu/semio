"""Check both directions of the post-worksheet shared-string digest using lxml."""

import csv
import runpy
import sys
from pathlib import Path

from lxml import etree

helpers = runpy.run_path(str(Path(__file__).with_name("store-array-post-revision-oracle.py")))
header, word, subtree = (helpers[key] for key in ("header", "word", "subtree"))


def shared_text(value):
    node = etree.Element("si")
    etree.SubElement(node, "t").text = value
    return node


def sheet_data(index):
    node = etree.Element("sheetData")
    if index == "-":
        etree.SubElement(node, "row", r="1").text = "47"
    else:
        node.set("t", "s")
        etree.SubElement(node, "v").text = index
    return node


def revision(before, after):
    namespace = "urn:fixture"
    root = etree.Element(f"{{{namespace}}}worksheet", nsmap={None: namespace})
    etree.SubElement(root, "ext")
    root.append(sheet_data(before))
    replacement = sheet_data(after)
    root.replace(root[1], replacement)
    stream = header(root, root=True) + header(root[0]) + header(root[1]) + word(1) + subtree(replacement)
    if after != "-":
        stream += subtree(shared_text(["before 雪", "after Δ"][int(after)]))
    value = helpers["OFFSET"]
    for byte in stream:
        value = ((value ^ byte) * helpers["PRIME"]) & helpers["MASK"]
    return f"{value:016x}"


def main(table, update):
    with table.open(encoding="utf-8", newline="") as stream:
        reader = csv.DictReader(stream, delimiter="\t")
        headers = reader.fieldnames
        cases = list(reader)
    for case in cases:
        digest = revision(case["before"], case["after"])
        if update:
            case["digest"] = digest
        else:
            assert digest == case["digest"], case
    if update:
        with table.open("w", encoding="utf-8", newline="") as stream:
            writer = csv.DictWriter(stream, headers, delimiter="\t", lineterminator="\n")
            writer.writeheader()
            writer.writerows(cases)
    print(f"lxml verified {len(cases)} post-replacement shared-string revision cases")


if __name__ == "__main__":
    main(Path(sys.argv[1]), "--write" in sys.argv[2:])
