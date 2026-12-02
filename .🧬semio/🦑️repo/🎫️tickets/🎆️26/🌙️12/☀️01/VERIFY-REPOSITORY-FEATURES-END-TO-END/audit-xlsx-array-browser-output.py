"""🧮 Independently check an array-formula browser save against its fixture."""

import argparse
import sys
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).parent / "🗑️generated" / "calamine"))
from python_calamine import CalamineWorkbook

NAMESPACES = {
    "strict": "http://purl.oclc.org/ooxml/spreadsheetml/main",
    "transitional": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
}


def inspect(path, profile):
    """🔎 Read the actual worksheet, calculation settings and independent values."""
    ns = "{" + NAMESPACES[profile] + "}"
    with ZipFile(path) as book:
        sheet = ET.fromstring(book.read("xl/worksheets/sheet1.xml"))
        workbook = ET.fromstring(book.read("xl/workbook.xml"))
    assert sheet.tag == ns + "worksheet" and workbook.tag == ns + "workbook", "wrong profile namespace"
    cells = {}
    for cell in sheet.iter(ns + "c"):
        address = cell.attrib["r"]
        assert address not in cells, f"duplicate {address}"
        cells[address] = cell
    calc = workbook.find(ns + "calcPr")
    values = CalamineWorkbook.from_path(str(path)).get_sheet_by_index(0).to_python(skip_empty_area=False)
    return ns, cells, calc, values


def signature(element):
    """🧾 Compare element content independent of XML prefix and attribute order."""
    return element.tag, tuple(sorted(element.attrib.items())), element.text or "", tuple(signature(child) for child in element)


def verify(profile, before, saved, formula, cache_policy, creation=False):
    """✅ Require an intact formula group and coherent cached calculation state."""
    ns, original, _, original_values = inspect(before, profile)
    _, result, calc, values = inspect(saved, profile)
    target = {"B2", "B3", "B4"}
    assert target <= result.keys(), "missing saved member of the array"
    assert original.keys() - target == result.keys() - target, "changed cell inventory outside the array"
    for address in original.keys() - target:
        assert signature(original[address]) == signature(result[address]), f"changed untouched {address}"
    witnesses = [(result, formula)]
    if creation:
        assert target.isdisjoint(original), "creation range was occupied"
    else:
        witnesses.append((original, "A2:A4*2"))
    for cells, expression in witnesses:
        f = cells["B2"].find(ns + "f")
        assert f is not None and f.attrib == {"t": "array", "ref": "B2:B4"} and f.text == expression, "incorrect array anchor"
        assert all(cells[address].find(ns + "f") is None for address in ("B3", "B4")), "unexpected dependent formula"
    def cached(cells):
        return [None if (v := cells[address].find(ns + "v")) is None or v.text is None else v.text for address in ("B2", "B3", "B4")]
    if not creation:
        assert cached(original) == ["2", "4", "6"], "incorrect input caches"
    after = cached(result)
    if after == [None, None, None]:
        assert cache_policy != "recalculated", "supported array was left uncalculated"
        assert calc is not None and calc.get("fullCalcOnLoad") in ("1", "true"), "missing fullCalcOnLoad"
        expected = ["", "", ""]
    else:
        assert cache_policy != "invalidated", "unsupported array retained calculated values"
        assert after == ["3", "6", "9"], f"mixed or stale caches: {after}"
        expected = [3, 6, 9]
    for row, item in enumerate((1, 2, 3), 1):
        assert original_values[row][0] == values[row][0] == item, "Calamine input mismatch"
        assert original_values[row][1] == ("" if creation else item * 2) and values[row][1] == expected[row - 1], "Calamine array cache mismatch"
    assert original_values[1][3] == values[1][3] == 3, "Calamine singleton cache mismatch"
    print(f"{profile}: array formula, untouched cells, and {'invalidated' if after[0] is None else 'recalculated'} caches verified")


def verify_clipboard(profile, before, saved):
    """📋 Check source preservation and the relocated native array with independently read values."""
    ns, original, _, _ = inspect(before, profile)
    _, result, _, values = inspect(saved, profile)
    new_cells = {f"{column}{row}" for column in ("A", "B") for row in (6, 7, 8)}
    assert new_cells.isdisjoint(original)
    assert result.keys() == original.keys() | new_cells
    for address, cell in original.items():
        assert signature(cell) == signature(result[address]), f"changed source cell {address}"
    formula = result["B6"].find(ns + "f")
    assert formula is not None and formula.attrib == {"t": "array", "ref": "B6:B8"} and formula.text == "A6:A8*2"
    for row in (7, 8):
        assert result[f"B{row}"].find(ns + "f") is None
    assert [row[:2] for row in values[5:8]] == [[4, 8], [5, 10], [6, 12]]
    print(f"{profile}: clipboard range, relocated formula, source cells and cached values verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", choices=NAMESPACES, required=True)
    parser.add_argument("--formula", default="A2:A4*3")
    parser.add_argument("--cache-policy", choices=["either", "recalculated", "invalidated"], default="either")
    parser.add_argument("--creation", action="store_true")
    parser.add_argument("--clipboard", action="store_true")
    parser.add_argument("before", type=Path)
    parser.add_argument("saved", type=Path)
    args = parser.parse_args()
    if args.clipboard:
        verify_clipboard(args.profile, args.before, args.saved)
    else:
        verify(args.profile, args.before, args.saved, args.formula, args.cache_policy, args.creation)
