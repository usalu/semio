from pathlib import Path

from lxml import etree
from openpyxl.utils.cell import coordinate_to_tuple

source = Path(__file__).parent / "🗑️generated/store-array-exterior-selection/worksheet.xml"
transitional = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"

def content(node):
    if node.text is not None:
        yield node.text
    for child in node:
        yield child
        if child.tail is not None:
            yield child.tail

def events(data, ns):
    row_number = 0
    for index, row in enumerate(content(data)):
        if not isinstance(row, etree._Element) or row.tag != f"{{{ns}}}row":
            yield ("raw", index)
            continue
        row_number = int(row.get("r") or row_number + 1)
        if not 2 <= row_number <= 5:
            yield ("raw", index)
            continue
        outside = []
        column = 0
        for child_index, child in enumerate(content(row)):
            if not isinstance(child, etree._Element) or child.tag != f"{{{ns}}}c":
                outside.append(("cell", index, child_index, None))
                continue
            reference = child.get("r")
            if reference is None:
                column += 1
            else:
                height, column = coordinate_to_tuple(reference)
                assert height == row_number
            if column != 2:
                outside.append(("cell", index, child_index, (row_number, column - 1)))
        if outside or dict(row.attrib) != {"r": str(row_number)}:
            yield ("start", index)
            yield from outside
            yield ("end",)

expected = [
    ("raw", 0), ("raw", 2), ("start", 3),
    ("cell", 3, 0, (3, 0)), ("cell", 3, 2, None),
    ("cell", 3, 3, (3, 2)), ("end",), ("start", 4), ("end",),
    ("start", 5), ("cell", 5, 1, None), ("end",), ("raw", 6),
]
for ns in (transitional, strict):
    root = etree.fromstring(source.read_text().replace(transitional, ns).encode())
    assert list(events(root[0], ns)) == expected
print("Strict and Transitional exterior events match with lxml and OpenPyXL")
