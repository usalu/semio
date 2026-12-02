"""Generates the xlsx move-sheet fixtures with openpyxl as the third-party oracle.

`↕️move-sheet-applied` is the grid pair of the oracle table (before/after written by openpyxl). `↕️sheet-reorder` holds the cases the native reducer is judged against: openpyxl builds the
workbook (defined names scoped to a sheet, an active sheet), moves a sheet with `Workbook.move_sheet` and saves; the expectation (sheet order, each defined name's scope, the active sheet) is
read back from the saved AFTER package by openpyxl itself. openpyxl stores the active tab as a bare index, so it does not follow a moved sheet; the expected active sheet is therefore the one the BEFORE package had (Excel keeps the same sheet active).

Usage: .venv/bin/python -I claude-xlsx-move-oracle.py <fixtures-directory>
"""
import io, json, sys, zipfile
from pathlib import Path
import openpyxl
from openpyxl.workbook.defined_name import DefinedName

ROOT = Path(sys.argv[1])


def build(names, cells, scoped, active):
    wb = openpyxl.Workbook()
    wb.remove(wb.active)
    for name in names:
        ws = wb.create_sheet(name)
        ws["A1"] = cells.get(name, name)
    for sheet, ref in scoped:
        wb[sheet].defined_names[f"scoped_{sheet}"] = DefinedName(f"scoped_{sheet}", attr_text=f"'{sheet}'!$A$1")
    wb.defined_names["global_all"] = DefinedName("global_all", attr_text=f"'{names[0]}'!$A$1")
    wb.active = wb.sheetnames.index(active)
    return wb


def save(wb):
    buffer = io.BytesIO()
    wb.save(buffer)
    return buffer.getvalue()


def read_back(package):
    wb = openpyxl.load_workbook(io.BytesIO(package))
    with zipfile.ZipFile(io.BytesIO(package)) as archive:
        workbook_xml = archive.read("xl/workbook.xml").decode()
    return {
        "sheets": wb.sheetnames,
        "active": wb.active.title,
        "scoped": {ws.title: sorted(ws.defined_names.keys()) for ws in wb.worksheets if ws.defined_names},
        "global": sorted(wb.defined_names.keys()),
        "values": {ws.title: ws["A1"].value for ws in wb.worksheets},
        "workbookXml": workbook_xml,
    }


CASES = [
    ("first-to-last", ["Alpha", "Beta", "Gamma"], "Alpha", 2, "Beta"),
    ("last-to-first", ["Alpha", "Beta", "Gamma"], "Gamma", 0, "Alpha"),
    ("middle-to-first-active-follows-its-sheet", ["Alpha", "Beta", "Gamma"], "Beta", 0, "Beta"),
    ("adjacent-swap-active-stays-on-its-sheet", ["Alpha", "Beta", "Gamma", "Delta"], "Beta", 2, "Delta"),
    ("same-position-is-a-no-op", ["Alpha", "Beta", "Gamma"], "Beta", 1, "Gamma"),
]

pair_before = build(["Sheet1", "Sheet2", "Sheet3"], {"Sheet1": "one", "Sheet2": "two", "Sheet3": "three"}, [], "Sheet1")
pair_after = build(["Sheet1", "Sheet2", "Sheet3"], {"Sheet1": "one", "Sheet2": "two", "Sheet3": "three"}, [], "Sheet1")
pair_after.move_sheet("Sheet1", offset=2)
(ROOT / "↕️move-sheet-applied" / "⬅️before.xlsx").write_bytes(save(pair_before))
(ROOT / "↕️move-sheet-applied" / "➡️after.xlsx").write_bytes(save(pair_after))

index = []
for cid, names, moved, position, active in CASES:
    before = build(names, {}, [(n, "A1") for n in names], active)
    after = build(names, {}, [(n, "A1") for n in names], active)
    after.move_sheet(moved, offset=position - after.sheetnames.index(moved))
    directory = ROOT / "↕️sheet-reorder" / cid
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "⬅️before.xlsx").write_bytes(save(before))
    (directory / "➡️after.xlsx").write_bytes(save(after))
    observed = read_back((directory / "➡️after.xlsx").read_bytes())
    observed_before = read_back((directory / "⬅️before.xlsx").read_bytes())
    index.append({"id": cid, "move": {"name": moved, "index": position}, "before": {k: observed_before[k] for k in ("sheets", "active", "scoped", "global")}, "expected": {**{k: observed[k] for k in ("sheets", "scoped", "global", "values")}, "active": observed_before["active"]}})
(ROOT / "↕️sheet-reorder" / "🔣️.json").write_text(json.dumps({"schema": "semio.xlsx.sheet-reorder/v1", "oracle": f"openpyxl@{openpyxl.__version__}", "cases": index}, indent=2, ensure_ascii=False) + "\n")
print(json.dumps(index, indent=1, ensure_ascii=False)[:3000])
