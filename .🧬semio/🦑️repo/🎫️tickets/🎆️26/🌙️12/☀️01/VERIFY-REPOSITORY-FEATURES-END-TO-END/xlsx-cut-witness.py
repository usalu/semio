"""✂️ Prepare and independently inspect occupied-cell cut and paste witnesses."""
import argparse
import json
from pathlib import Path
from runpy import run_path
from zipfile import ZipFile
from xml.etree import ElementTree as ET
import sys

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "🗑️generated" / "calamine"))
from python_calamine import CalamineWorkbook

witness = run_path(str(ROOT / "xlsx-sheet-removal-browser-witness.py"))
cases = {case["id"]: case for case in json.loads((ROOT / "xlsx-cut-cases.json").read_text())["cases"]}

def prepare(profile, case, path):
    """🧩 Build a profiled input using the existing package fixture machinery."""
    a, b = case["source"]
    x, y = case["destination"]
    cells = [("A1", case["sentinel"], None), ("B1", a, None), ("B2", b, None), ("B3", case["sum"], "SUM(B1:B2)"), ("D1", x, None), ("D2", y, None)]
    witness["prepare_workbook"](profile, path, [("Sheet1", cells), ("Sheet2", [])])

def check(profile, case, state, path):
    """🔎 Check formula and caches in XML and values through Calamine."""
    ns = "{" + witness["PROFILES"][profile][0] + "}"
    with ZipFile(path) as book:
        names = book.namelist()
        assert len(names) == len(set(names))
        sheet = ET.fromstring(book.read("xl/worksheets/sheet1.xml"))
    assert sheet.tag == ns + "worksheet"
    cells = {c.attrib["r"]: c for c in sheet.iter(ns + "c")}
    assert len(cells) == len(list(sheet.iter(ns + "c")))
    formula = cells["B3"].find(ns + "f")
    assert formula is not None and formula.text == "SUM(B1:B2)"
    def cache(address):
        cell = cells.get(address)
        value = None if cell is None else cell.findtext(ns + "v")
        return None if value in (None, "") else float(value)
    source = case["source"] if state == "before" else [None, None]
    destination = case["source"] if state == "after" else case["destination"]
    expected = {"A1":case["sentinel"], "B1":source[0], "B2":source[1], "B3":case["sum"] if state == "before" else 0, "D1":destination[0], "D2":destination[1]}
    for address, value in expected.items():
        assert cache(address) == value, (address, cache(address), value)
    values = CalamineWorkbook.from_path(str(path)).get_sheet_by_index(0).to_python(skip_empty_area=False)
    for address, value in expected.items():
        row, column = int(address[1:])-1, ord(address[0])-65
        actual = values[row][column]
        assert actual == ("" if value is None else value), (address, actual, value)
    print(f"PASS {profile} {case['id']} {state}: XML formula and independent cached values")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["prepare", "check"])
    parser.add_argument("profile", choices=witness["PROFILES"])
    parser.add_argument("case", choices=cases)
    parser.add_argument("state", choices=["before", "cut", "after"])
    parser.add_argument("path", type=Path)
    args = parser.parse_args()
    if args.action == "prepare": prepare(args.profile, cases[args.case], args.path)
    else: check(args.profile, cases[args.case], args.state, args.path)
