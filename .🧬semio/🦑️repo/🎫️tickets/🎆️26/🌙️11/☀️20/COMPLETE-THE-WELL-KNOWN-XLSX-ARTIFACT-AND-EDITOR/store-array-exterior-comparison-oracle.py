from pathlib import Path

from lxml import etree
from openpyxl.utils.cell import coordinate_to_tuple, get_column_letter

cases = Path(__file__).parent / "🗑️generated/store-array-exterior-comparison/cases.xml"

def all_content(element):
    if element.text is not None:
        yield element.text
    for child in element:
        yield child
        if child.tail is not None:
            yield child.tail

def header(node, override=None):
    if isinstance(node, str):
        return "text", node
    if isinstance(node, etree._Comment):
        return "comment", node.text
    if isinstance(node, etree._ProcessingInstruction):
        return "instruction", node.target, node.text
    attrs = list(node.attrib.items())
    if override is not None:
        for index, (name, _) in enumerate(attrs):
            if name == "r":
                attrs[index] = (name, override)
                break
        else:
            attrs.append(("r", override))
    return node.tag, node.prefix, tuple(attrs)

def raw(node, override=None):
    head = header(node, override)
    if not isinstance(node, etree._Element) or not isinstance(node.tag, str):
        return head
    return head, tuple(raw(child) for child in all_content(node))

def normalized(data, namespace):
    result = []
    row_number = 0
    for row in all_content(data):
        if not isinstance(row, etree._Element) or row.tag != f"{{{namespace}}}row":
            result.append(raw(row))
            continue
        row_number = int(row.get("r") or row_number + 1)
        if not 2 <= row_number <= 5:
            result.append(raw(row))
            continue
        retained = []
        column = 0
        for cell in all_content(row):
            if not isinstance(cell, etree._Element) or cell.tag != f"{{{namespace}}}c":
                retained.append(raw(cell))
                continue
            reference = cell.get("r")
            if reference is None:
                column += 1
            else:
                position, column = coordinate_to_tuple(reference)
                assert position == row_number
            if column != 2:
                retained.append(raw(cell, f"{get_column_letter(column)}{row_number}"))
        if retained or dict(row.attrib) != {"r": str(row_number)}:
            result.append((header(row), tuple(retained)))
    return header(data), tuple(result)

root = etree.parse(cases)
for case in root.getroot():
    namespace = case.get("namespace")
    left, right = tuple(case)
    equal = normalized(left[0], namespace) == normalized(right[0], namespace)
    assert equal == (case.get("equal") == "1"), case.get("name")
print(f"{len(root.getroot())} array exterior pairs agree with lxml and OpenPyXL")
