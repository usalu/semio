"""🧪 Exercise semantic shared-formula restoration on workbook worksheet fixtures."""

from copy import deepcopy
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
GENERATED = ROOT / "🗑️generated"
sys.path.insert(0, str(GENERATED / "openpyxl"))
from openpyxl.formula.translate import Translator
from openpyxl.utils.cell import rows_from_range


def digest(root):
    return sha256(ET.tostring(root)).hexdigest()


def cells(root):
    result = {}
    for row in root.findall(".//{*}row"):
        column = 0
        for cell in row.findall("{*}c"):
            address = cell.get("r")
            if address:
                letters = "".join(c for c in address if c.isalpha())
                column = 0
                for c in letters:
                    column = column * 26 + ord(c) - 64
            else:
                column += 1
                n, letters = column, ""
                while n:
                    n, rem = divmod(n - 1, 26)
                    letters = chr(65 + rem) + letters
                address = letters + row.get("r")
            assert address not in result
            result[address] = (row, cell)
    return result


def edit(root, mode, anchor_address="A1"):
    root = deepcopy(root)
    lookup = cells(root)
    row, master = lookup[anchor_address]
    formula = master.find("{*}f")
    assert formula.get("t") == "shared" and formula.get("ref")
    si = formula.get("si")
    followers = []
    for address, (_, cell) in lookup.items():
        f = cell.find("{*}f")
        if address != anchor_address and f is not None and f.get("t") == "shared" and f.get("si") == si:
            assert not f.text
            for key in ("t", "si", "ref"):
                f.attrib.pop(key, None)
            f.text = Translator("=" + formula.text, origin=anchor_address).translate_formula(address)[1:]
            followers.append(address)
    assert followers
    if mode == "set":
        master.clear()
        master.set("r", anchor_address)
        ET.SubElement(master, master.tag.replace("}c", "}v")).text = "42"
    else:
        children = list(row)
        idx = children.index(master)
        if idx + 1 < len(children) and children[idx + 1].tag.endswith("}c") and children[idx + 1].get("r") is None:
            successor = children[idx + 1]
            successor.set("r", next(address for address, (_, cell) in lookup.items() if cell is successor))
        row.remove(master)
        if len(row) == 0:
            root.find("{*}sheetData").remove(row)
    return root


@dataclass
class Payload:
    sheet: str
    post_revision: str
    mode: str
    anchor_address: str
    anchor: ET.Element
    row_attributes: dict
    row_index: int
    row_tail: str | None
    row_text: str | None
    cell_index: int
    followers: list
    implicit_successor: tuple | None


def capture(original, sheet, mode, anchor_address="A1"):
    lookup = cells(original)
    row, master = lookup[anchor_address]
    f = master.find("{*}f")
    followers = []
    for address, (_, cell) in lookup.items():
        follower = cell.find("{*}f")
        if address != anchor_address and follower is not None and follower.get("t") == "shared" and follower.get("si") == f.get("si"):
            followers.append((sheet, address, deepcopy(cell)))
    children = list(row)
    idx = children.index(master)
    implicit = None
    if mode == "remove" and idx + 1 < len(children) and children[idx + 1].tag.endswith("}c") and children[idx + 1].get("r") is None:
        successor = children[idx + 1]
        address = next(address for address, (_, cell) in lookup.items() if cell is successor)
        implicit = (address, deepcopy(successor))
    post = edit(original, mode, anchor_address)
    return post, Payload(sheet, digest(post), mode, anchor_address, deepcopy(master), dict(row.attrib), list(original.find("{*}sheetData")).index(row), row.tail, row.text, idx, followers, implicit)


def restore(post, sheet, payload):
    if sheet != payload.sheet or digest(post) != payload.post_revision:
        raise ValueError("worksheet or revision mismatch")
    if payload.mode not in ("set", "remove") or not payload.followers:
        raise ValueError("invalid restoration")
    staged = deepcopy(post)
    data = staged.find("{*}sheetData")
    rows = [r for r in data.findall("{*}row") if r.get("r") == payload.row_attributes.get("r")]
    if len(rows) > 1:
        raise ValueError("ambiguous row")
    if rows:
        row = rows[0]
    else:
        if payload.mode != "remove":
            raise ValueError("missing row")
        row = ET.Element(data.tag.replace("}sheetData", "}row"), payload.row_attributes)
        row.text = payload.row_text
        row.tail = payload.row_tail
        data.insert(payload.row_index, row)
    lookup = cells(staged)
    if payload.mode == "set":
        existing_row, existing = lookup[payload.anchor_address]
        if existing_row is not row:
            raise ValueError("wrong anchor")
        row.remove(existing)
    elif payload.anchor_address in lookup:
        raise ValueError("anchor occupied")
    row.insert(payload.cell_index, deepcopy(payload.anchor))
    master_formula = payload.anchor.find("{*}f")
    if master_formula is None or master_formula.get("t") != "shared" or not master_formula.get("ref"):
        raise ValueError("invalid group anchor")
    expected = {address for row in rows_from_range(master_formula.get("ref")) for address in row}
    expected.remove(payload.anchor_address)
    seen = set()
    for follower_sheet, address, original in payload.followers:
        f = original.find("{*}f")
        if follower_sheet != sheet or address not in expected or address in seen or f is None or f.get("t") != "shared" or f.get("si") != master_formula.get("si") or f.text:
            raise ValueError("invalid follower authority")
        seen.add(address)
        follower_row, current = cells(staged)[address]
        if original.get("r") not in (None, address):
            raise ValueError("follower location mismatch")
        index = list(follower_row).index(current)
        follower_row.remove(current)
        follower_row.insert(index, deepcopy(original))
    if seen != expected:
        raise ValueError("incomplete group")
    if payload.implicit_successor:
        address, original = payload.implicit_successor
        follower_row, current = cells(staged)[address]
        if ET.tostring(current) != ET.tostring(original):
            raise ValueError("implicit successor mismatch")
    if ET.tostring(edit(staged, payload.mode, payload.anchor_address)) != ET.tostring(post):

        raise ValueError("semantic redo mismatch")
    return staged


def make_shape(source, shape):
    root = deepcopy(source)
    data = root.find("{*}sheetData")
    row = data.find("{*}row")
    a, b = list(row)[:2]
    if shape == "shifted-row":
        for child in list(row)[1:]:
            row.remove(child)
        a.find("{*}f").set("ref", "A1:A2")
        b.set("r", "A2")
        row2 = ET.Element(row.tag, {"r": "2"})
        row2.append(b)
        data.append(row2)
    elif shape == "implicit-cell":
        b.attrib.pop("r")
    return root


def rejected(fn):
    try:
        fn()
    except (ValueError, KeyError, AssertionError):
        return
    raise AssertionError("forgery accepted")


def main():
    for profile in ("strict", "transitional"):
        with ZipFile(GENERATED / f"schema-{profile}-shared-formula.xlsx") as package:
            source = ET.fromstring(package.read("xl/worksheets/sheet1.xml"))
        for shape in ("same-row", "shifted-row", "implicit-cell"):
            original = make_shape(source, shape)
            for mode in ("set", "remove"):
                post, payload = capture(original, "sheet1", mode)
                restored = restore(post, "sheet1", payload)
                assert ET.tostring(restored) == ET.tostring(original), (profile, shape, mode, "undo")
                assert ET.tostring(edit(restored, mode)) == ET.tostring(post), (profile, shape, mode, "redo")
                wrong_sheet = deepcopy(payload)
                _, address, node = wrong_sheet.followers[0]
                wrong_sheet.followers[0] = ("sheet2", address, node)
                rejected(lambda: restore(post, "sheet1", wrong_sheet))
                wrong_group = deepcopy(payload)
                wrong_group.followers[0][2].find("{*}f").set("si", "999")
                rejected(lambda: restore(post, "sheet1", wrong_group))
                changed = deepcopy(post)
                cells(changed)[next(a for a in cells(changed) if a != "A1")][1].set("s", "9")
                rejected(lambda: restore(changed, "sheet1", payload))
                altered = deepcopy(post)
                follower_address = payload.followers[0][1]
                cells(altered)[follower_address][1].find("{*}f").text = "999"
                refreshed = deepcopy(payload)
                refreshed.post_revision = digest(altered)
                rejected(lambda: restore(altered, "sheet1", refreshed))
                print(profile, shape, mode, "exact undo/redo; four forgeries rejected")


def check_three_followers():
    fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")
    with ZipFile(fixture) as package:
        original = ET.fromstring(package.read("xl/worksheets/sheet1.xml"))
    original_cells = cells(original)
    for mode in ("set", "remove"):
        post, payload = capture(original, "sheet1", mode, "B2")
        assert [address for _, address, _ in payload.followers] == ["B3", "B4", "B5"]
        post_cells = cells(post)
        for address, expected in (("B3", "A3*2+$A$1"), ("B4", "A4*2+$A$1"), ("B5", "A5*2+$A$1")):
            assert post_cells[address][1].find("{*}f").text == expected
        for address in ("C1", "D1", "F1"):
            assert ET.tostring(post_cells[address][1]) == ET.tostring(original_cells[address][1])
        restored = restore(post, "sheet1", payload)
        assert ET.tostring(restored) == ET.tostring(original)
        assert ET.tostring(edit(restored, mode, "B2")) == ET.tostring(post)
        omitted = deepcopy(payload)
        omitted.followers.pop()
        rejected(lambda: restore(post, "sheet1", omitted))
        duplicate = deepcopy(payload)
        duplicate.followers.append(duplicate.followers[0])
        rejected(lambda: restore(post, "sheet1", duplicate))
        print("tracked workbook", mode, "exact three-follower undo/redo; omission and duplicate rejected")


if __name__ == "__main__":
    main()
    check_three_followers()

