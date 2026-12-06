"""📘 Prepare and check the package witness for XLSX worksheet removal."""

import argparse
import json
import re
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
    return set_sheet_cells(parts, rels, identifier, sheet, [("A1", value, formula)])


def set_sheet_cells(parts, rels, identifier, sheet, cells):
    """📐 Write the witness cells in SpreadsheetML row and column order."""
    part = part_of(rels, identifier)
    worksheet = XML.fromstring(parts[part])
    data = worksheet.find(sheet + "sheetData")
    data.clear()
    rows = {}
    for address, value, formula in cells:
        column, row = re.fullmatch(r"([A-Z]+)([1-9][0-9]*)", address).groups()
        rows.setdefault(int(row), []).append((column, address, value, formula))
    for index, entries in sorted(rows.items()):
        row = XML.SubElement(data, sheet + "row", r=str(index))
        for _, address, value, formula in sorted(entries, key=lambda entry: (len(entry[0]), entry[0])):
            cell = XML.SubElement(row, sheet + "c", r=address)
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

def formula_fixture(case_id):
    """📑 Read the named neutral calculation vector."""
    fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/📚️sheet-span.json")
    return next(case for case in json.loads(fixture.read_bytes())["cases"] if case["id"] == case_id)


def span_fixture(case_id="local-sheet-span"):
    """📚 Use the requested cross-sheet calculation vector in the neutral fixture."""
    data = formula_fixture(case_id)
    sheets = data["sheets"][:5]
    return sheets, sheets[0]["cells"]["A1"], data["expected"]["Summary!A1"]


def move_fixture():
    """↕️ Select the first crossed-endpoint workbook vector."""
    fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/↕️sheet-span/🔣️.json")
    data = json.loads(fixture.read_bytes())
    return data["sheets"], data["cases"][0]


def prepare_span(profile, target, case_id):
    """🧩 Build a correctly profiled workbook with populated source tabs."""
    values, _, _ = span_fixture(case_id)
    rows = [(row["name"], [("A1", 0 if index == 0 else row["cells"]["A1"], None)]) for index, row in enumerate(values)]
    prepare_workbook(profile, target, rows)


def prepare_move(profile, target):
    """🔃 Populate the move fixture with its original formula and cache."""
    sheets, case = move_fixture()
    rows = [(row["name"], [("A1", row["value"], None)]) for row in sheets]
    prepare_workbook(profile, target, [*rows, ("Result", [("A1", case["before"], case["formula"])])])


def whole_fixture(case_id):
    """🔢 Move one neutral whole-range formula to a visible cell outside its inputs."""
    cell, reference = {"whole-column": ("Z9", "C1"), "whole-row": ("Z10", "C2")}[case_id]
    data = formula_fixture("unqualified-whole-ranges")
    home = data["sheets"][0]
    rows = []
    for sheet in data["sheets"]:
        cells = [(address, value, None) for address, value in sheet["cells"].items() if isinstance(value, (int, float))]
        rows.append((sheet["name"], cells))
    return rows, reference, home["cells"][cell], data["expected"][f"{home['name']}!{cell}"]


def prepare_whole(profile, target, case_id):
    """🧾 Seed the input cells and a visible numeric placeholder for the edit."""
    rows, reference, _, _ = whole_fixture(case_id)
    rows[0][1].append((reference, 0, None))
    prepare_workbook(profile, target, rows)


def prepare_workbook(profile, target, rows):
    """🏗️ Author the requested sheet inputs from the profiled package template."""
    sheet, office = (f"{{{uri}}}" for uri in PROFILES[profile])
    with ZipFile(GENERATED / f"schema-{profile}-pool.xlsx") as source:
        parts = {entry.filename: source.read(entry) for entry in source.infolist()}
    book = XML.fromstring(parts[BOOK])
    sheets = book.find(sheet + "sheets")
    rels = XML.fromstring(parts[RELATIONSHIPS])
    types = XML.fromstring(parts[TYPES])
    template = part_of(rels, sheets[1].get(office + "id"))
    content_type = next(entry for entry in types if entry.get("PartName") == "/" + template)
    rel_type = next(rel for rel in rels if rel.get("Id") == sheets[1].get(office + "id"))
    for number, (name, cells) in enumerate(rows, 1):
        if number <= len(sheets):
            entry = sheets[number - 1]
            identifier = entry.get(office + "id")
            entry.set("name", name)
        else:
            identifier = f"rIdSheetSpan{number}"
            part = f"xl/worksheets/sheet{number}.xml"
            assert part not in parts
            parts[part] = parts[template]
            XML.SubElement(sheets, sheet + "sheet", {"name": name, "sheetId": str(number), office + "id": identifier})
            XML.SubElement(rels, rel_type.tag, Id=identifier, Target="/" + part, Type=rel_type.get("Type"))
            XML.SubElement(types, content_type.tag, PartName="/" + part, ContentType=content_type.get("ContentType"))
        set_sheet_cells(parts, rels, identifier, sheet, cells)
    parts[BOOK] = XML.tostring(book)
    parts[RELATIONSHIPS] = XML.tostring(rels)
    parts[TYPES] = XML.tostring(types)
    with ZipFile(target, "x") as archive:
        for path, content in parts.items():
            archive.writestr(path, content)


def check_span(profile, state, path, case_id="local-sheet-span"):
    """🔢 Verify the exported formula and calculated cache independently of the editor."""
    values, formula, expected = span_fixture(case_id)
    sheet, office = (f"{{{uri}}}" for uri in PROFILES[profile])
    with ZipFile(path) as archive:
        records = archive.namelist()
        assert len(records) == len(set(records))
        book = XML.fromstring(archive.read(BOOK))
        assert book.tag == sheet + "workbook" and book.get("conformance") == profile
        tabs = book.findall(f"{sheet}sheets/{sheet}sheet")
        assert [node.get("name") for node in tabs] == [row["name"] for row in values]
        rels = XML.fromstring(archive.read(RELATIONSHIPS))
        for number, (tab, row) in enumerate(zip(tabs, values)):
            tab_source = part_of(rels, tab.get(office + "id"))
            worksheet = XML.fromstring(archive.read(tab_source))
            cell = worksheet.find(f".//{sheet}c[@r='A1']")
            assert cell is not None, row["name"]
            formula_value = formula[1:] if number == 0 and state == "after" else None
            value = row["cells"]["A1"] if number else 0
            if formula_value is not None:
                value = expected
            assert cell.findtext(sheet + "f") == formula_value, row["name"]
            assert float(cell.findtext(sheet + "v")) == value, row["name"]
    print(f"PASS {profile} {state}: 3-D formula, cache and worksheet inputs")


def check_move(profile, state, path):
    """🔍 Verify worksheet order, the moved formula and its stored numeric result."""
    inputs, case = move_fixture()
    names = [row["name"] for row in inputs] if state == "before" else case["order"]
    expected = {row["name"]: (None, row["value"]) for row in inputs}
    expected["Result"] = (case["formula"] if state == "before" else case["expected"], case[state])
    sheet, office = (f"{{{uri}}}" for uri in PROFILES[profile])
    with ZipFile(path) as archive:
        records = archive.namelist()
        assert len(records) == len(set(records))
        book = XML.fromstring(archive.read(BOOK))
        assert book.tag == sheet + "workbook" and book.get("conformance") == profile
        tabs = book.findall(f"{sheet}sheets/{sheet}sheet")
        assert [node.get("name") for node in tabs] == [*names, "Result"]
        rels = XML.fromstring(archive.read(RELATIONSHIPS))
        for tab in tabs:
            name = tab.get("name")
            worksheet = XML.fromstring(archive.read(part_of(rels, tab.get(office + "id"))))
            cell = worksheet.find(f".//{sheet}c[@r='A1']")
            assert cell is not None, name
            assert (cell.findtext(sheet + "f"), float(cell.findtext(sheet + "v"))) == expected[name], name
    print(f"PASS {profile} {state}: crossed endpoint, cache and worksheet order")


def check_whole(profile, state, path, case_id):
    """🔍 Check the local formula cache and all unchanged numeric input cells."""
    rows, reference, formula, expected = whole_fixture(case_id)
    result = (reference, expected, formula[1:]) if state == "after" else (reference, 0, None)
    rows[0][1].append(result)
    sheet, office = (f"{{{uri}}}" for uri in PROFILES[profile])
    with ZipFile(path) as archive:
        records = archive.namelist()
        assert len(records) == len(set(records))
        book = XML.fromstring(archive.read(BOOK))
        assert book.tag == sheet + "workbook" and book.get("conformance") == profile
        tabs = book.findall(f"{sheet}sheets/{sheet}sheet")
        assert [node.get("name") for node in tabs] == [name for name, _ in rows]
        rels = XML.fromstring(archive.read(RELATIONSHIPS))
        for tab, (name, expected_cells) in zip(tabs, rows):
            part = part_of(rels, tab.get(office + "id"))
            worksheet = XML.fromstring(archive.read(part))
            actual = {cell.get("r"): cell for cell in worksheet.findall(f".//{sheet}sheetData/{sheet}row/{sheet}c")}
            for address, value, expression in expected_cells:
                cell = actual[address]
                assert (cell.findtext(sheet + "f"), float(cell.findtext(sheet + "v"))) == (expression, value), (name, address)
    print(f"PASS {profile} {state}: {case_id} formula, cache and original input cells")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "check", "prepare-span", "check-span", "prepare-move", "check-move", "prepare-whole", "check-whole"])
    parser.add_argument("profile", choices=PROFILES)
    parser.add_argument("state", choices=["before", "after"])
    parser.add_argument("path", type=Path)
    parser.add_argument("--redo-baseline", type=Path)
    parser.add_argument("--span-case", default="local-sheet-span")
    parser.add_argument("--whole-case", choices=("whole-column", "whole-row"))
    args = parser.parse_args()
    if args.redo_baseline is not None and (args.command, args.state) not in {("check", "after"), ("check-move", "after")}:
        parser.error("--redo-baseline requires checking a saved sheet change")
    if args.command == "prepare-span":
        prepare_span(args.profile, args.path, args.span_case)
    elif args.command == "prepare-move":
        prepare_move(args.profile, args.path)
    elif args.command == "check-span":
        check_span(args.profile, args.state, args.path, args.span_case)
    elif args.command in {"prepare-whole", "check-whole"}:
        if args.whole_case is None:
            parser.error("--whole-case is required for a whole-range workbook")
        if args.command == "prepare-whole":
            prepare_whole(args.profile, args.path, args.whole_case)
        else:
            check_whole(args.profile, args.state, args.path, args.whole_case)
    else:
        {"prepare": prepare, "check": check, "check-move": check_move}[args.command](args.profile, args.state, args.path)
    if args.redo_baseline is not None:
        compare_redo(args.redo_baseline, args.path)
