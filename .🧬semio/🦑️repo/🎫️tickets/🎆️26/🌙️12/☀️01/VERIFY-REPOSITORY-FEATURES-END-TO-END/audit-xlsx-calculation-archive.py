"""🧾 Check calcPr deltas and exact inverse across independent XLSX archives."""
import io
import json
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile

from openpyxl import Workbook, load_workbook

NS = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
WORKBOOK = "xl/workbook.xml"
CALC = f"{{{NS}}}calcPr"
EXTENSIONS = f"{{{NS}}}extLst"

def members(data):
    with ZipFile(io.BytesIO(data)) as archive:
        return {name: archive.read(name) for name in archive.namelist()}

def saved(parts):
    data = io.BytesIO()
    with ZipFile(data, "w", ZIP_DEFLATED) as archive:
        for name, value in parts.items():
            archive.writestr(name, value)
    return data.getvalue()

def materialize(parts, root, expected, full_calculation=None):
    candidate = dict(parts)
    candidate[WORKBOOK] = ET.tostring(root, encoding="utf-8")
    data = saved(candidate)
    decoded = load_workbook(io.BytesIO(data))
    try:
        assert decoded.active["A1"].value == "workbook sentinel"
        assert decoded.active["B1"].value == 7
        assert (decoded.calculation.calcMode if decoded.calculation is not None else None) == expected
        if full_calculation is not None:
            assert decoded.calculation.fullCalcOnLoad is full_calculation
    finally:
        decoded.close()
    assert {name: value for name, value in members(data).items() if name != WORKBOOK} == {
        name: value for name, value in parts.items() if name != WORKBOOK
    }
    return candidate[WORKBOOK]

original = Workbook()
original.active["A1"] = "workbook sentinel"
original.active["B1"] = 7
stream = io.BytesIO()
original.save(stream)
original.close()
parts = members(stream.getvalue())
cases = json.loads(Path(__file__).with_name("xlsx-calculation-properties-cases.json").read_text())
for case in cases:
    ET.register_namespace(case.get("prefix", ""), NS)
    root = ET.fromstring(parts[WORKBOOK])
    for child in list(root):
        if child.tag in {CALC, EXTENSIONS}:
            root.remove(child)
    if "old" in case:
        root.append(ET.Element(CALC, case["old"]))
    if "extLst" in case["children"]:
        root.append(ET.Element(EXTENSIONS))
    old = root.find(CALC)
    original_mode = case.get("old", {}).get("calcMode")
    authored = case["node"] or {}
    expected = authored.get("calcMode")
    full_calculation = authored["fullCalcOnLoad"] in ("1", "true") if "fullCalcOnLoad" in authored else None
    before = materialize(parts, root, original_mode)
    position = None if old is None else list(root).index(old)
    if case["action"] == "insert":
        extensions = root.find(EXTENSIONS)
        position_after = len(root) if extensions is None else list(root).index(extensions)
        root.insert(position_after, ET.Element(CALC, case["node"]))
    elif case["action"] in {"replace", "remove"}:
        root.remove(old)
        if case["node"] is not None:
            root.insert(position, ET.Element(CALC, case["node"]))
    after = materialize(parts, root, expected, full_calculation)
    if "prefix" in case:
        assert f'<{case["prefix"]}:calcPr'.encode() in after
    assert (after == before) == (case["action"] == "none"), case["name"]
    extensions = root.find(EXTENSIONS)
    candidate = root.find(CALC)
    if extensions is not None and candidate is not None:
        assert list(root).index(candidate) < list(root).index(extensions)
    if case["action"] != "none":
        if candidate is not None:
            root.remove(candidate)
        if old is not None:
            root.insert(position, old)
    assert materialize(parts, root, original_mode) == before, case["name"]
print(f"{len(cases)} independent XLSX archive edits and exact inverse round trips passed")
