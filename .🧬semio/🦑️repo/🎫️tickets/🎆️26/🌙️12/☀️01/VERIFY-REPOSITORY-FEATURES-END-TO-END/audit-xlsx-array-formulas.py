"""🧮 Verify the neutral array witness with independent spreadsheet implementations."""

import io
import json
import re
import sys
from datetime import datetime
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).parent
GENERATED = ROOT / "🗑️generated"
sys.path.insert(0, str(GENERATED / "openpyxl"))
sys.path.insert(0, str(GENERATED / "calamine"))
sys.path.extend(str(path) for path in (Path.home() / ".cache/uv/archive-v0").glob("*") if (path / "xlsxwriter/__init__.py").is_file())
import openpyxl
import xlsxwriter
from python_calamine import CalamineWorkbook

FIXTURE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️array-formulas/🔣️.json")
publish = "--write-fixture" in sys.argv
fixture = json.loads(FIXTURE.read_text())
assert fixture["schema"] == "semio.xlsx.array-formula-contract/v1"
buffer = io.BytesIO()
book = xlsxwriter.Workbook(buffer, {"in_memory": True})
book.set_properties({"created": datetime(2020, 1, 1)})
sheet = book.add_worksheet(fixture["sheet"])
for address, value in fixture["input"].items():
    sheet.write_number(address, value)
for group in fixture["groups"]:
    sheet.write_array_formula(group["range"], "{" + "=" + group["formula"] + "}", None, group["cached"][group["anchor"]])
    for address, value in group["cached"].items():
        if address != group["anchor"]:
            sheet.write_number(address, value)
book.close()
with ZipFile(io.BytesIO(buffer.getvalue())) as archive:
    xml = archive.read("xl/worksheets/sheet1.xml").decode()
    generated_data = re.search(r"<sheetData>.*?</sheetData>", xml).group()
loaded = openpyxl.load_workbook(io.BytesIO(buffer.getvalue()), data_only=False)[fixture["sheet"]]
if publish:
    (FIXTURE.parent / "before.xlsx").write_bytes(buffer.getvalue())
for group in fixture["groups"]:
    array = loaded[group["anchor"]].value
    assert array.text == "=" + group["formula"]
    assert array.ref in (group["range"], group["range"] + ":" + group["range"])
    print("openpyxl", group["id"], array.ref, array.text)
for profile in fixture["profiles"]:
    baseline = GENERATED / f"schema-{profile}-pool.xlsx"
    target = GENERATED / f"array-formula-{profile}.xlsx"
    with ZipFile(baseline) as source, ZipFile(target, "w") as output:
        for info in source.infolist():
            content = source.read(info)
            if info.filename == "xl/worksheets/sheet1.xml":
                content, count = re.subn(rb"<sheetData>.*?</sheetData>", generated_data.encode(), content, flags=re.DOTALL)
                assert count == 1
            elif info.filename == "xl/workbook.xml":
                content, count = re.subn(rb'(<sheet\s+name=")[^"]+', rb'\g<1>Sheet1', content, count=1)
                assert count == 1
            output.writestr(info, content)
    independent = CalamineWorkbook.from_path(str(target))
    assert independent.sheet_names[0] == fixture["sheet"]
    cells = independent.get_sheet_by_index(0).to_python(skip_empty_area=False)
    for group in fixture["groups"]:
        for address, value in group["cached"].items():
            column, row = ord(address[0]) - ord("A"), int(address[1:]) - 1
            assert cells[row][column] == value, (profile, address, cells)
    print("calamine", profile, "cached array values match fixture")
    vacant = GENERATED / f"array-create-{profile}.xlsx"
    with ZipFile(target) as source, ZipFile(vacant, "w") as output:
        for info in source.infolist():
            content = source.read(info)
            if info.filename == "xl/worksheets/sheet1.xml":
                content, count = re.subn(rb'<c r="B[234]"[^>]*>.*?</c>', b'', content, flags=re.DOTALL)
                assert count == 3
            output.writestr(info, content)
    cells = CalamineWorkbook.from_path(str(vacant)).get_sheet_by_index(0).to_python(skip_empty_area=False)
    assert [row[1] for row in cells[1:4]] == ["", "", ""]

for case in fixture["cases"]:
    if case["id"] not in ("whole-clear", "whole-replace", "whole-scalar-replace"):
        continue
    output = io.BytesIO()
    book = xlsxwriter.Workbook(output, {"in_memory": True})
    book.set_properties({"created": datetime(2020, 1, 1)})
    sheet = book.add_worksheet(fixture["sheet"])
    for address, value in fixture["input"].items():
        sheet.write_number(address, value)
    single = fixture["groups"][1]
    sheet.write_array_formula(single["range"], "{=" + single["formula"] + "}", None, single["cached"][single["anchor"]])
    if case["id"] == "whole-replace":
        sheet.write_array_formula(case["target"], "{=" + case["formula"] + "}", None, case["expectedCached"]["B2"])
        for address in ("B3", "B4"):
            sheet.write_number(address, case["expectedCached"][address])
    elif case["id"] == "whole-scalar-replace":
        for address, value in case["expectedValues"].items():
            sheet.write_number(address, value)
    book.close()
    data = output.getvalue()
    if publish:
        (FIXTURE.parent / (case["id"] + ".xlsx")).write_bytes(data)
    formulas = openpyxl.load_workbook(io.BytesIO(data), data_only=False)[fixture["sheet"]].array_formulae
    assert ("B2" in formulas) == (case["id"] == "whole-replace")
    if case["id"] in ("whole-replace", "whole-scalar-replace"):
        cells = CalamineWorkbook.from_filelike(io.BytesIO(data)).get_sheet_by_index(0).to_python(skip_empty_area=False)
        for address, value in case.get("expectedCached", case.get("expectedValues")).items():
            assert cells[int(address[1:]) - 1][ord(address[0]) - ord("A")] == value
    print("independent target", case["id"], formulas)

if publish:
    with ZipFile(io.BytesIO(buffer.getvalue())) as source, ZipFile(FIXTURE.parent / "invalidated.xlsx", "w") as output:
        for info in source.infolist():
            content = source.read(info)
            if info.filename == "xl/worksheets/sheet1.xml":
                for address in ("B2", "B3", "B4"):
                    pattern = rb'(<c r="' + address.encode() + rb'"[^>]*>)(.*?)(</c>)'
                    content, count = re.subn(pattern, lambda match: match.group(1) + re.sub(rb'<v>.*?</v>', b'', match.group(2)) + match.group(3), content)
                    assert count == 1
            output.writestr(info, content)
    invalidated = openpyxl.load_workbook(FIXTURE.parent / "invalidated.xlsx", data_only=False)[fixture["sheet"]]
    assert invalidated.array_formulae["B2"] == "B2:B4"
    values = CalamineWorkbook.from_path(str(FIXTURE.parent / "invalidated.xlsx")).get_sheet_by_index(0).to_python(skip_empty_area=False)
    assert all(values[row][1] == "" for row in (1, 2, 3))
    print("independent target invalidated array caches")
