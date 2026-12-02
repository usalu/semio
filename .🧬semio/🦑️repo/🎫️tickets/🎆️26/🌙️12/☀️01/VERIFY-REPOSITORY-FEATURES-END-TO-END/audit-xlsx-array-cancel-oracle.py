"""🔍 Check mounted array cancellation using Calamine and the exposed workbook XML."""

import argparse
from io import BytesIO
import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
sys.path[:0] = [str(generated / "calamine"), str(generated / "openpyxl")]
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula
from python_calamine import CalamineWorkbook

case = json.loads((ticket / "xlsx-array-cancel-case.json").read_text(encoding="utf-8"))
names = [f"Sheet {index}" for index in range(case["sheetCount"])]
namespaces = {
    "strict": "http://purl.oclc.org/ooxml/spreadsheetml/main",
    "transitional": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
}
office_rels = {
    "strict": "http://purl.oclc.org/ooxml/officeDocument/relationships/",
    "transitional": "http://schemas.openxmlformats.org/officeDocument/2006/relationships/",
}


def observe(content, profile):
    """📚 Read all logical cell values and detect declarations even without cached values."""
    book = CalamineWorkbook.from_filelike(BytesIO(content))
    assert book.sheet_names == names, book.sheet_names
    cells = {
        (name, row, column): value
        for name in names
        for row, values in enumerate(book.get_sheet_by_name(name).to_python(skip_empty_area=False))
        for column, value in enumerate(values)
        if value != ""
    }
    namespace = "{" + namespaces[profile] + "}"
    other = "{" + namespaces["strict" if profile == "transitional" else "transitional"] + "}"
    formulas, sheets = [], 0
    with ZipFile(BytesIO(content)) as archive:
        assert len(set(archive.namelist())) == len(archive.namelist())
        assert ET.fromstring(archive.read("xl/workbook.xml")).tag == namespace + "workbook"
        for path in archive.namelist():
            if not path.endswith(".xml"):
                continue
            root = ET.fromstring(archive.read(path))
            assert root.tag != other + "worksheet", path
            if root.tag == namespace + "worksheet":
                sheets += 1
                formulas.extend((path, node.attrib, node.text) for node in root.iter(namespace + "f"))
    assert sheets == len(names), sheets
    return cells, formulas


def check(before, after, profile, followup=None):
    """🧾 Prove a blank fixture stayed blank and the optional scalar was the only later change."""
    assert observe(before, profile) == ({}, []), "The original fixture is not blank"
    assert observe(after, profile) == ({}, []), "Cancellation changed the fixture"
    if followup is not None:
        cells, formulas = observe(followup, profile)
        write = case["followup"]
        expected = {(case["targetSheet"], write["row"] - 1, write["column"]): write["value"]}
        assert cells == expected and not formulas, (cells, formulas)
        assert type(next(iter(cells.values()))) in (int, float), cells


def encoded(book, profile):
    """📦 Create independent reader controls in each SpreadsheetML namespace."""
    original = BytesIO()
    book.save(original)
    if profile == "transitional":
        return original.getvalue()
    strict = BytesIO()
    with ZipFile(original) as source, ZipFile(strict, "w") as archive:
        for path in source.namelist():
            content = source.read(path)
            if path.endswith((".xml", ".rels")):
                for vocab in (namespaces, office_rels):
                    content = content.replace(vocab["transitional"].encode(), vocab["strict"].encode())
            archive.writestr(path, content)
    return strict.getvalue()


def self_check(profile):
    """🧪 Exercise both cancellation refusals and the independent post-cancel write."""
    book = Workbook()
    book.remove(book.active)
    for name in names:
        book.create_sheet(name)
    before = encoded(book, profile)
    target = book[case["targetSheet"]]
    anchor = case["range"].split(":")[0]
    target[anchor] = ArrayFormula(case["range"], case["formula"])
    array = encoded(book, profile)
    assert observe(array, profile)[1][0][1].get("ref") == case["range"]
    target[anchor] = None
    book.worksheets[0]["A1"] = "stray edit"
    stray = encoded(book, profile)
    del book.worksheets[0]["A1"]
    write = case["followup"]
    target.cell(row=write["row"], column=write["column"] + 1, value=write["value"])
    check(before, before, profile, encoded(book, profile))
    for after in (array, stray):
        try:
            check(before, after, profile)
        except AssertionError:
            continue
        raise AssertionError("Canceled-array oracle accepted a workbook mutation")
    target.cell(row=write["row"], column=write["column"] + 1).value = None
    target.cell(row=write["row"] + 1, column=write["column"] + 1, value=write["value"])
    try:
        check(before, before, profile, encoded(book, profile))
    except AssertionError:
        pass
    else:
        raise AssertionError("Canceled-array oracle accepted an off-by-one follow-up write")
    print(profile, "passed blank, uncached-array, stray-edit, and follow-up coordinate controls")


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--profile", choices=namespaces, default="transitional")
parser.add_argument("--followup", type=Path)
parser.add_argument("packages", nargs="*", type=Path)
options = parser.parse_args()
if len(options.packages) == 2:
    check(*(path.read_bytes() for path in options.packages), options.profile,
          options.followup.read_bytes() if options.followup else None)
elif not options.packages and options.followup is None:
    for profile in namespaces:
        self_check(profile)
else:
    parser.error("Supply both the before and after workbook paths")
