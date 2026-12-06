"""🏷️ Prepare and inspect the named-range editor replay workbook."""
import argparse
import json
from pathlib import Path
from runpy import run_path
from xml.etree import ElementTree as XML
from zipfile import ZipFile

TICKET = Path(__file__).resolve().parent
FIXTURE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/🏷️defined-ranges.json")
HELPERS = run_path(str(TICKET / "xlsx-sheet-removal-browser-witness.py"))
PROFILES = HELPERS["PROFILES"]
BOOK = HELPERS["BOOK"]
RELS = HELPERS["RELATIONSHIPS"]


def fixture():
    """📋 Load the shared language-neutral calculation vector."""
    return json.loads(FIXTURE.read_text(encoding="utf-8"))["cases"][0]


def expected(state):
    """🔢 Return the independently checked caches before and after the edit."""
    values = dict(fixture()["expected"])
    if state == "after":
        values.update({"Summary!A1": 7, "Summary!A3": 7, "Summary!A7": 4, "Summary!A8": 7})
    return values


def prepare(profile, path):
    """🧩 Construct a profiled workbook with formula caches and scoped names."""
    data = fixture()
    caches = expected("before")
    rows = []
    for sheet in data["sheets"]:
        cells = []
        for address, value in sheet["cells"].items():
            if isinstance(value, str) and value.startswith("="):
                cells.append((address, caches[sheet["name"] + "!" + address], value[1:]))
            elif isinstance(value, (int, float)):
                cells.append((address, value, None))
        rows.append((sheet["name"], cells))
    HELPERS["prepare_workbook"](profile, path, rows)
    with ZipFile(path) as archive:
        parts = {entry.filename: archive.read(entry) for entry in archive.infolist()}
    sheet, office = ("{" + uri + "}" for uri in PROFILES[profile])
    book = XML.fromstring(parts[BOOK])
    names = XML.SubElement(book, sheet + "definedNames")
    for name in data["names"]:
        attributes = {"name": name["name"]}
        if "local_sheet" in name:
            attributes["localSheetId"] = str(name["local_sheet"])
        XML.SubElement(names, sheet + "definedName", attributes).text = name["expression"]
    parts[BOOK] = XML.tostring(book)
    rels = XML.fromstring(parts[RELS])
    first = book.find(sheet + "sheets")[0]
    part = HELPERS["part_of"](rels, first.get(office + "id"))
    worksheet = XML.fromstring(parts[part])
    row = XML.SubElement(worksheet.find(sheet + "sheetData"), sheet + "row", r="3")
    cell = XML.SubElement(row, sheet + "c", r="A3", t="inlineStr")
    XML.SubElement(XML.SubElement(cell, sheet + "is"), sheet + "t").text = "42"
    parts[part] = XML.tostring(worksheet)
    with ZipFile(path, "w") as archive:
        for name, content in parts.items():
            archive.writestr(name, content)


def check(profile, state, path):
    """🔍 Check names, scope, formula XML, edited input and all numeric caches."""
    data = fixture()
    sheet, office = ("{" + uri + "}" for uri in PROFILES[profile])
    with ZipFile(path) as archive:
        assert len(archive.namelist()) == len(set(archive.namelist()))
        book = XML.fromstring(archive.read(BOOK))
        assert book.tag == sheet + "workbook" and book.get("conformance") == profile
        tabs = book.findall(f"{sheet}sheets/{sheet}sheet")
        assert [tab.get("name") for tab in tabs] == [row["name"] for row in data["sheets"]]
        names = {(item.get("name"), item.get("localSheetId")): item.text for item in book.findall(f"{sheet}definedNames/{sheet}definedName")}
        wanted = {(item["name"], str(item["local_sheet"]) if "local_sheet" in item else None): item["expression"] for item in data["names"]}
        assert len(names) == len(data["names"]) and names == wanted, (names, wanted)
        rels = XML.fromstring(archive.read(RELS))
        for tab, row in zip(tabs, data["sheets"], strict=True):
            worksheet = XML.fromstring(archive.read(HELPERS["part_of"](rels, tab.get(office + "id"))))
            for address, value in row["cells"].items():
                cell = worksheet.find(f".//{sheet}c[@r='{address}']")
                assert cell is not None, (row["name"], address)
                key = row["name"] + "!" + address
                if isinstance(value, str) and value.startswith("="):
                    assert cell.findtext(sheet + "f") == value[1:], key
                    assert float(cell.findtext(sheet + "v")) == expected(state)[key], key
                elif isinstance(value, (int, float)):
                    number = 4 if state == "after" and key == "Inputs!A1" else value
                    assert float(cell.findtext(sheet + "v")) == number, key
                else:
                    assert cell.get("t") == "inlineStr" and cell.findtext(sheet + "is/" + sheet + "t") == value, key
    print(f"PASS {profile} {state}: names, scopes, formulas and independent caches")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("prepare", "check"))
    parser.add_argument("profile", choices=PROFILES)
    parser.add_argument("state", choices=("before", "after"))
    parser.add_argument("path", type=Path)
    args = parser.parse_args()
    if args.command == "prepare":
        assert args.state == "before"
        prepare(args.profile, args.path)
    else:
        check(args.profile, args.state, args.path)
