"""📘 Prepare and check the package witness for XLSX worksheet removal."""

import argparse
import json
from pathlib import Path
from posixpath import normpath
from xml.etree import ElementTree as XML
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
GENERATED = ROOT / "🗑️generated"
FIXTURE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")
PROFILES = {
    "strict": ("http://purl.oclc.org/ooxml/spreadsheetml/main", "http://purl.oclc.org/ooxml/officeDocument/relationships"),
    "transitional": ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://schemas.openxmlformats.org/officeDocument/2006/relationships"),
}
BOOK = "xl/workbook.xml"
RELATIONSHIPS = "xl/_rels/workbook.xml.rels"
TYPES = "[Content_Types].xml"

def read_fixture():
    """📋 Reuse the neutral native workbook scenario."""
    data = json.loads(FIXTURE.read_bytes())
    workbook = data["sheetScopedRemovalWorkbook"]
    return workbook, data["sheetScopedRemovals"][workbook["formulaCase"]]

def prepare(profile, state, target):
    """🧩 Author before and after schema controls from the profile's known package."""
    values, formula = read_fixture()
    sheet, office = (f"{{{uri}}}" for uri in PROFILES[profile])
    with ZipFile(GENERATED / f"schema-{profile}-pool.xlsx") as source:
        parts = {entry.filename: source.read(entry) for entry in source.infolist()}
    book = XML.fromstring(parts[BOOK])
    sheets = book.find(sheet + "sheets")
    old, remaining = sheets
    old.set("name", values["inputName"])
    remaining.set("name", values["remainingName"])
    names = XML.SubElement(book, sheet + "definedNames")
    XML.SubElement(names, sheet + "definedName", name=values["localName"]).text = str(values["globalValue"])
    if state == "before":
        XML.SubElement(names, sheet + "definedName", name=values["localName"], localSheetId="0").text = f"{values['inputName']}!$A$1"
    else:
        sheets.remove(old)
    rels = XML.fromstring(parts[RELATIONSHIPS])
    old_part = set_sheet_cell(parts, rels, old.get(office + "id"), sheet, value=values["inputValue"])
    result_part = set_sheet_cell(parts, rels, remaining.get(office + "id"), sheet,
                                 formula=formula["formula" if state == "before" else "expected"],
                                 value=values["cachedBefore"] if state == "before" else None)
    if state == "after":
        rels.remove(next(rel for rel in rels if rel.get("Id") == old.get(office + "id")))
        types = XML.fromstring(parts[TYPES])
        types.remove(next(entry for entry in types if entry.get("PartName") == "/" + old_part))
        parts[TYPES] = XML.tostring(types)
        del parts[old_part]
    assert result_part in parts
    for element in book.iter():
        if element.text is not None and not element.text.strip():
            element.text = None
        if element.tail is not None and not element.tail.strip():
            element.tail = None
    parts[BOOK] = XML.tostring(book)
    parts[RELATIONSHIPS] = XML.tostring(rels)
    with ZipFile(target, "x") as archive:
        for path, content in parts.items():
            archive.writestr(path, content)

def part_of(rels, identifier):
    """🔗 Resolve an internal worksheet target against the workbook directory."""
    target = next(rel.get("Target") for rel in rels if rel.get("Id") == identifier)
    return normpath(target[1:] if target.startswith("/") else "xl/" + target)

def set_sheet_cell(parts, rels, identifier, sheet, *, value, formula=None):
    """🧮 Write the known workbook cell and optional formula cache."""
    part = part_of(rels, identifier)
    worksheet = XML.fromstring(parts[part])
    data = worksheet.find(sheet + "sheetData")
    data.clear()
    row = XML.SubElement(data, sheet + "row", r="1")
    cell = XML.SubElement(row, sheet + "c", r="A1")
    if formula is not None:
        XML.SubElement(cell, sheet + "f").text = formula
    if value is not None:
        XML.SubElement(cell, sheet + "v").text = str(value)
    parts[part] = XML.tostring(worksheet)
    return part

def check(profile, state, path):
    """🔍 Check worksheet relationships, name scopes, formula and cache."""
    values, formula = read_fixture()
    sheet_uri, office_uri = PROFILES[profile]
    sheet, office = f"{{{sheet_uri}}}", f"{{{office_uri}}}"
    expected_sheets = [values["inputName"], values["remainingName"]] if state == "before" else [values["remainingName"]]
    with ZipFile(path) as archive:
        records = archive.namelist()
        assert len(records) == len(set(records)), "duplicate package entry"
        book = XML.fromstring(archive.read(BOOK))
        assert book.tag == sheet + "workbook"
        assert book.get("conformance") == profile
        sheets = book.findall(f"{sheet}sheets/{sheet}sheet")
        assert [node.get("name") for node in sheets] == expected_sheets
        rels = XML.fromstring(archive.read(RELATIONSHIPS))
        sheet_rels = [rel for rel in rels if rel.get("Type") == office_uri + "/worksheet"]
        ids = [node.get(office + "id") for node in sheets]
        assert sorted(rel.get("Id") for rel in sheet_rels) == sorted(ids)
        targets = [part_of(sheet_rels, identifier) for identifier in ids]
        types = XML.fromstring(archive.read(TYPES))
        worksheet_parts = sorted(entry.get("PartName") for entry in types if entry.get("ContentType", "").endswith(".worksheet+xml"))
        assert worksheet_parts == sorted("/" + target for target in targets)
        name_elements = book.findall(f"{sheet}definedNames/{sheet}definedName")
        assert all(node.get("name") == values["localName"] for node in name_elements)
        names = {node.get("localSheetId"): node.text for node in name_elements}
        assert len(names) == len(name_elements)
        expected_names = {None: str(values["globalValue"])}
        if state == "before":
            expected_names["0"] = f"{values['inputName']}!$A$1"
        assert names == expected_names
        if state == "before":
            old = XML.fromstring(archive.read(targets[0]))
            assert float(old.findtext(f".//{sheet}c[@r='A1']/{sheet}v")) == values["inputValue"]
        worksheet = XML.fromstring(archive.read(targets[-1]))
        cell = worksheet.find(f".//{sheet}c[@r='A1']")
        assert cell.findtext(sheet + "f") == formula["formula" if state == "before" else "expected"]
        value = cell.findtext(sheet + "v")
        if state == "before":
            assert value is not None and float(value) == values["cachedBefore"]
        else:
            assert value is None or value == "" or (cell.get("t") == "e" and value == "#REF!")
    print(f"PASS {profile} {state}: worksheet relationships, scoped names, formula and cache")

def compare_redo(baseline, path):
    """🔁 Compare workbook payloads independently of ZIP entry metadata."""
    with ZipFile(baseline) as removed, ZipFile(path) as redone:
        names = removed.namelist()
        assert len(names) == len(set(names)) and sorted(names) == sorted(redone.namelist())
        for name in names:
            assert removed.read(name) == redone.read(name), f"redo changed {name}"

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "check"])
    parser.add_argument("profile", choices=PROFILES)
    parser.add_argument("state", choices=["before", "after"])
    parser.add_argument("path", type=Path)
    parser.add_argument("--redo-baseline", type=Path)
    args = parser.parse_args()
    if args.redo_baseline is not None and (args.command, args.state) != ("check", "after"):
        parser.error("--redo-baseline requires checking a saved removal")
    (prepare if args.command == "prepare" else check)(args.profile, args.state, args.path)
    if args.redo_baseline is not None:
        compare_redo(args.redo_baseline, args.path)
