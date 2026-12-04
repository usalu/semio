"""🔎 Independently compare workbook namespaces and logical cell contents after a browser edit."""
import argparse
import hashlib
from pathlib import Path
import sys
import xml.etree.ElementTree as ET
import zipfile

CLASSES = {
    "strict": ("http://purl.oclc.org/ooxml/spreadsheetml/main", "http://purl.oclc.org/ooxml/officeDocument/relationships/"),
    "transitional": ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"),
}
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--profile", choices=CLASSES, default="strict")
parser.add_argument("--escaped-text", action="store_true")
parser.add_argument("--escaped-shared-text", action="store_true")
parser.add_argument("--phonetic", action="store_true")
parser.add_argument("--clear-shared-formula-master", action="store_true")
parser.add_argument("--restored-shared-formula-master", action="store_true")
parser.add_argument("--restored-shared-text", action="store_true")
parser.add_argument("--before-undo", type=Path)
parser.add_argument("before")
parser.add_argument("after")
parser.add_argument("expected", nargs="?", default="  XLSX round trip  ")
options = parser.parse_args()
SHEET, OFFICE_REL = CLASSES[options.profile]
OTHER = tuple(uri.encode() for key, pair in CLASSES.items() if key != options.profile for uri in pair)
PKG_REL = "http://schemas.openxmlformats.org/package/2006/relationships"
NS = {"s": SHEET}

def assert_same_workbook_parts(before, after):
    """📦 Compare unpacked part names and bytes independently of ZIP metadata."""
    with zipfile.ZipFile(before) as cleared, zipfile.ZipFile(after) as redone:
        left, right = cleared.namelist(), redone.namelist()
        names = set(left)
        assert len(names) == len(left) and len(set(right)) == len(right), "duplicate workbook part"
        assert names == set(right), "redo changed the workbook part inventory"
        for name in sorted(names):
            assert cleared.read(name) == redone.read(name), f"redo changed workbook part {name}"
        print("PASS", len(names), "redo parts match the original edit")

def base_text(node):
    return "".join("".join(part.itertext()) for child in node for part in ([child] if child.tag == f"{{{SHEET}}}t" else child.findall("s:t", NS) if child.tag == f"{{{SHEET}}}r" else []))

def worksheet_cells(sheet):
    """📍 Resolve explicit and inferred XML cell coordinates in row order."""
    row_number = 0
    for row in sheet.findall("s:sheetData/s:row", NS):
        row_number = int(row.get("r", row_number + 1))
        column = 0
        for cell in row.findall("s:c", NS):
            address = cell.get("r")
            if address is not None:
                column = 0
                for letter in address.rstrip("0123456789"):
                    column = 26 * column + ord(letter) - ord("A") + 1
            else:
                column += 1
                letters, number = [], column
                while number:
                    number, digit = divmod(number - 1, 26)
                    letters.append(chr(ord("A") + digit))
                address = "".join(reversed(letters)) + str(row_number)
            yield address, cell

def inspect(path):
    with open(path, "rb") as f:
        print("sha256", path, hashlib.sha256(f.read()).hexdigest())
    with zipfile.ZipFile(path) as z:
        for name in z.namelist():
            if name.endswith((".xml", ".rels")):
                data = z.read(name)
                ET.fromstring(data)
                assert not any(uri in data for uri in OTHER), name
        workbook = ET.fromstring(z.read("xl/workbook.xml"))
        assert workbook.tag == f"{{{SHEET}}}workbook"
        assert workbook.get("conformance") == options.profile
        names = [e.get("name") for e in workbook.findall(".//s:sheet", NS)]
        for part in ("_rels/.rels", "xl/_rels/workbook.xml.rels"):
            rels = ET.fromstring(z.read(part))
            assert rels.tag == f"{{{PKG_REL}}}Relationships"
            types = [e.get("Type", "") for e in rels]
            assert any(t.startswith(OFFICE_REL) for t in types), (part, types)
            print("relationships", part, types)
        strings = []
        if "xl/sharedStrings.xml" in z.namelist():
            strings = [base_text(si) if options.phonetic else "".join(si.itertext()) for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall("s:si", NS)]
        sheets = {}
        for part in sorted(n for n in z.namelist() if n.startswith("xl/worksheets/sheet") and n.endswith(".xml")):
            sheet = ET.fromstring(z.read(part))
            assert sheet.tag == f"{{{SHEET}}}worksheet", part
            cells = {}
            for address, cell in worksheet_cells(sheet):
                t = cell.get("t", "n")
                value = cell.findtext("s:v", default="", namespaces=NS)
                if t == "s": value = strings[int(value)]
                elif t == "inlineStr": value = base_text(cell.find("s:is", NS)) if options.phonetic else "".join(cell.find("s:is", NS).itertext())
                formula = cell.findtext("s:f", default=None, namespaces=NS)
                assert address not in cells, (part, address)
                cells[address] = ("text" if t in ("s", "inlineStr", "str") else t, value, formula)
            sheets[part] = cells
        return names, sheets

before_names, before = inspect(options.before)
after_names, after = inspect(options.after)
expected = options.expected
assert before_names == after_names
assert before.keys() == after.keys()
first = sorted(before)[0]
if options.before_undo is not None:
    assert_same_workbook_parts(options.before_undo, options.after)
if options.restored_shared_text:
    assert before == after, "undo changed the workbook's cells"
    with zipfile.ZipFile(options.before) as source, zipfile.ZipFile(options.after) as saved:
        for part in before:
            original = dict(worksheet_cells(ET.fromstring(source.read(part))))
            restored = dict(worksheet_cells(ET.fromstring(saved.read(part))))
            for address, cell in original.items():
                target = part == first and address == "E1"
                if target:
                    assert cell.get("t") == "s" and cell.find("s:v", NS) is not None
                detail = "the physical shared-string cell" if target else "an unrelated physical worksheet cell"
                assert ET.tostring(cell) == ET.tostring(restored[address]), f"undo changed {detail} at {part} {address}"
        assert source.read("xl/sharedStrings.xml") == saved.read("xl/sharedStrings.xml"), "undo changed the shared-string table"
    print("PASS", before_names, "undo restored the exact shared-string cell and left the string table unchanged")
    raise SystemExit(0)
if options.restored_shared_formula_master:
    assert before == after, "undo changed the workbook's cells"
    with zipfile.ZipFile(options.before) as source, zipfile.ZipFile(options.after) as saved:
        original = dict(worksheet_cells(ET.fromstring(source.read(first))))
        restored = dict(worksheet_cells(ET.fromstring(saved.read(first))))
        for address, attrs in (("A1", {"t": "shared", "ref": "A1:B1", "si": "0"}), ("B1", {"t": "shared", "si": "0"})):
            left = original.get(address)
            right = restored.get(address)
            assert left is not None and right is not None
            formula = left.find("s:f", NS)
            assert formula is not None and formula.attrib == attrs, address
            assert ET.tostring(left) == ET.tostring(right), f"undo changed the exact shared formula cell at {address}"
    sys.path.insert(0, str(Path(__file__).resolve().parent / "🗑️generated" / "calamine"))
    from python_calamine import CalamineWorkbook
    left = CalamineWorkbook.from_path(options.before)
    right = CalamineWorkbook.from_path(options.after)
    assert left.sheet_names == right.sheet_names == before_names
    for index in range(len(before_names)):
        assert left.get_sheet_by_index(index).to_python(skip_empty_area=False) == right.get_sheet_by_index(index).to_python(skip_empty_area=False)
    print("PASS", before_names, "undo restored both exact shared formula cells and all logical values")
    raise SystemExit(0)
if options.clear_shared_formula_master:
    assert before[first]["A1"][2] == "C1+1" and "A1" not in after[first], "shared master was not removed"
    assert before[first]["B1"][2] == "" and after[first]["B1"][2] == "D1+1", "dependent formula did not expand"
    assert before[first]["B1"][:2] == after[first]["B1"][:2], "dependent cached value changed"
    for sheet in before:
        excluded = {"A1", "B1"} if sheet == first else set()
        assert {k: v for k, v in before[sheet].items() if k not in excluded} == {k: v for k, v in after[sheet].items() if k not in excluded}, sheet
    with zipfile.ZipFile(options.before) as source, zipfile.ZipFile(options.after) as saved:
        original = dict(worksheet_cells(ET.fromstring(source.read(first))))
        master = original["A1"].find("s:f", NS)
        dependent = original["B1"].find("s:f", NS)
        materialized = ET.fromstring(saved.read(first)).find(".//s:c[@r='B1']/s:f", NS)
        assert master is not None and master.attrib == {"t": "shared", "ref": "A1:B1", "si": "0"}
        assert dependent is not None and dependent.attrib == {"t": "shared", "si": "0"}
        assert materialized is not None and not any(key in materialized.attrib for key in ("t", "si", "ref"))
    sys.path.insert(0, str(Path(__file__).resolve().parent / "🗑️generated" / "calamine"))
    from python_calamine import CalamineWorkbook
    left = CalamineWorkbook.from_path(options.before)
    right = CalamineWorkbook.from_path(options.after)
    assert left.sheet_names == right.sheet_names == before_names
    for index, name in enumerate(left.sheet_names):
        a = left.get_sheet_by_index(index).to_python(skip_empty_area=False)
        b = right.get_sheet_by_index(index).to_python(skip_empty_area=False)
        if index == 0:
            assert a[0][:2] == [6.0, 7.0] and b[0][:2] == ["", 7.0]
            a[0][0] = b[0][0]
        assert a == b, name
    print("PASS", before_names, "cleared A1, materialized B1 and unchanged remaining cells")
    raise SystemExit(0)
target = "E1" if options.escaped_shared_text else "A1"
escaped = options.escaped_text or options.escaped_shared_text
initial = "  Pool  " if options.escaped_shared_text else "東京" if options.phonetic else "_x005F_x0041_" if escaped else "ID"
assert before[first][target][1] == initial
assert after[first][target][1] == ("Tokyo" if options.phonetic else "  _x005F_x000D_  " if escaped else expected)
changed = []
for sheet in before:
    assert before[sheet].keys() == after[sheet].keys(), sheet
    for cell in before[sheet]:
        if (sheet, cell) != (first, target) and before[sheet][cell] != after[sheet].get(cell): changed.append((sheet, cell, before[sheet][cell], after[sheet].get(cell)))
assert not changed, changed[:20]
if escaped or options.phonetic:
    with zipfile.ZipFile(options.before) as source, zipfile.ZipFile(options.after) as saved:
        if options.phonetic:
            assert "ながさき".encode() in source.read("xl/sharedStrings.xml") and "ながさき".encode() in saved.read("xl/sharedStrings.xml")
            left_annotation = ET.fromstring(source.read("xl/sharedStrings.xml")).find("s:si/s:rPh", NS)
            right_annotation = ET.fromstring(saved.read("xl/sharedStrings.xml")).find("s:si/s:rPh", NS)
            assert left_annotation is not None and right_annotation is not None
            assert left_annotation.attrib == right_annotation.attrib == {"sb": "0", "eb": "2"}
            assert left_annotation.findtext("s:t", namespaces=NS) == right_annotation.findtext("s:t", namespaces=NS) == "ながさき"
            assert before[first]["E1"][1] == after[first]["E1"][1] == "長崎"
        else:
            sheet_xml = saved.read(first)
            assert b">  _x005F_x000D_  </" in sheet_xml
            text = ET.fromstring(sheet_xml).find(f".//s:c[@r='{target}']/s:is/s:t", NS)
            assert text is not None
            assert text.get("{http://www.w3.org/XML/1998/namespace}space") is None, "xml:space is not allowed in this SpreadsheetML schema"
            assert text.text == "  _x005F_x000D_  "
            assert text.text.replace("_x005F_", "_") == "  _x000D_  "
            original_table = source.read("xl/sharedStrings.xml")
            saved_table = saved.read("xl/sharedStrings.xml")
            if options.escaped_shared_text:
                original_cell = ET.fromstring(source.read(first)).find(".//s:c[@r='E1']", NS)
                assert original_cell is not None and original_cell.get("t") == "s"
                assert original_table == saved_table, "editing a shared-string cell changed the original string table"
            else:
                retained = b"First<![CDATA[_x000D_]]>Second"
                assert retained in original_table, "input shared string has no CDATA witness"
                assert retained in saved_table, "save changed untouched shared-string CDATA"
            if options.profile == "transitional":
                sys.path.insert(0, str(Path(__file__).resolve().parent / "🗑️generated" / "openpyxl"))
                from openpyxl import load_workbook
                reference = load_workbook(options.after)
                try:
                    assert reference[after_names[0]][target].value == text.text
                finally:
                    reference.close()
    sys.path.insert(0, str(Path(__file__).resolve().parent / "🗑️generated" / "calamine"))

    from python_calamine import CalamineWorkbook
    left = CalamineWorkbook.from_path(options.before)
    right = CalamineWorkbook.from_path(options.after)
    assert left.sheet_names == right.sheet_names == before_names
    for index, name in enumerate(left.sheet_names):
        a = left.get_sheet_by_index(index).to_python()
        b = right.get_sheet_by_index(index).to_python()
        if index == 0:
            column = 4 if options.escaped_shared_text else 0
            assert a[0][column].strip(" ") == ("Pool" if options.escaped_shared_text else "東京" if options.phonetic else "_x0041_")
            if options.phonetic:
                assert b[0][column] == "Tokyo"
            else:
                assert b[0][column].strip(" ") == "_x000D_"

            if not options.escaped_shared_text:
                assert a[0][4] == b[0][4] == ("長崎" if options.phonetic else "First\rSecond")
            a[0][column] = b[0][column]
        assert a == b, name
print("PASS", before_names, target, "raw and logical expectations; unchanged cells", sum(map(len, before.values())) - 1)
