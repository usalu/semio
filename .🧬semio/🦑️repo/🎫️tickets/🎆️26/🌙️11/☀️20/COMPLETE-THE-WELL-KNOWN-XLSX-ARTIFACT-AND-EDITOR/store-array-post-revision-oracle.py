"""Verify the worksheet revision byte stream over an independently materialized XML patch."""

import csv
import sys
from pathlib import Path

from lxml import etree

OFFSET = 0xCBF29CE484222325
PRIME = 0x100000001B3
MASK = (1 << 64) - 1


def word(value):
    return value.to_bytes(8, "little")


def field(value):
    payload = value.encode("utf-8")
    return word(len(payload)) + payload


def child_nodes(node):
    if node.text:
        yield node.text
    for child in node:
        yield child
        if child.tail:
            yield child.tail


def local(node):
    return etree.QName(node).localname


def header(node, root=False):
    if isinstance(node, str):
        return field(node)
    if isinstance(node, etree._Comment):
        return field(node.text)
    attrs = list(node.attrib.items())
    if root:
        attrs.insert(0, ("xmlns", node.nsmap[None]))
    return b"\x00" + field(local(node)) + word(len(attrs)) + b"".join(
        field(name) + field(value) for name, value in attrs
    ) + word(len(list(child_nodes(node))))


def subtree(node):
    prefix = header(node)
    if isinstance(node, (str, etree._Comment)):
        return prefix
    return prefix + b"".join(map(subtree, child_nodes(node)))


def revision(case):
    namespace = case["namespace"]

    def append(parent, tag, **attrs):
        return etree.SubElement(parent, f"{{{namespace}}}{tag}", **attrs)

    root = etree.Element(f"{{{namespace}}}worksheet", nsmap={None: namespace})
    append(root, "sheetPr", summaryBelow="0")
    append(root, "dimension", ref="A1:B9")
    original = append(root, "sheetData", case="before")
    old_row = append(original, "row", r="1")
    append(append(old_row, "c", r="A1", s="4"), "v").text = case["before"]
    original.append(etree.Comment("preserve 雪"))
    outside = append(root, "extLst", test=case["sibling"])
    append(outside, "ext").text = case["sibling"]
    replacement = etree.Element(f"{{{namespace}}}sheetData", case="after")
    new_row = append(replacement, "row", r="1")
    append(append(new_row, "c", r="A1", s="4"), "v").text = case["replacement"]
    replacement.append(etree.Comment("preserve 雪"))
    root.replace(original, replacement)
    assert root[2] is replacement and root[3] is outside

    stream = case["prefix"].encode() + header(root, root=True)
    stream += b"".join(map(header, child_nodes(root))) + word(2) + subtree(replacement)
    value = OFFSET
    for byte in stream:
        value = ((value ^ byte) * PRIME) & MASK
    return f"{value:016x}"


def main(table, update):
    with table.open(encoding="utf-8", newline="") as stream:
        reader = csv.DictReader(stream, delimiter="\t")
        headers = reader.fieldnames
        cases = list(reader)
    for case in cases:
        actual = revision(case)
        if update:
            case["digest"] = actual
        else:
            assert actual == case["digest"], case
    if update:
        with table.open("w", encoding="utf-8", newline="") as stream:
            writer = csv.DictWriter(stream, headers, delimiter="\t", lineterminator="\n")
            writer.writeheader()
            writer.writerows(cases)
    print(f"lxml and an independent revision stream verified {len(cases)} materialized replacements")


if __name__ == "__main__":
    main(Path(sys.argv[1]), "--write" in sys.argv[2:])
