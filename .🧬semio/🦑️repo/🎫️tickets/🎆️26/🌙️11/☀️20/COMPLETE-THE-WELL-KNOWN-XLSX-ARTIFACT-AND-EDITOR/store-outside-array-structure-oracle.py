from pathlib import Path

from lxml import etree
from openpyxl.utils.cell import get_column_letter

cases = Path(__file__).parent / "🗑️generated/store-outside-array-structure/coordinates.tsv"
for line in cases.read_text().splitlines():
    row, col, expected = line.split("\t")
    coordinate = f"{get_column_letter(int(col))}{int(row)}"
    assert coordinate == expected
    implicit = etree.fromstring(b'<c s="0"><v>row</v></c>')
    explicit = etree.fromstring(f'<c s="0" r="{expected}"><v>row</v></c>'.encode())
    reordered = etree.fromstring(f'<c r="{expected}" s="0"><v>row</v></c>'.encode())
    implicit.set("r", coordinate)
    assert etree.tostring(implicit) == etree.tostring(explicit)
    assert etree.tostring(implicit) != etree.tostring(reordered)
print("Six canonical positions and source-ordered attributes passed in OpenPyXL and lxml")
