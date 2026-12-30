"""Check scoped navigation witnesses with openpyxl and JSON Schema."""
from io import BytesIO
import json
from pathlib import Path
from sys import argv
from openpyxl import Workbook, load_workbook
from openpyxl.formula import Tokenizer
from openpyxl.utils.cell import range_boundaries, quote_sheetname, get_column_letter
from openpyxl.worksheet.cell_range import CellRange
from openpyxl.workbook.defined_name import DefinedName
from jsonschema import Draft202012Validator

ticket = Path(__file__).parent
fixture_path = Path(argv[1]) if len(argv) > 1 else ticket / "defined-name-navigation.json"
schema_path = Path(argv[2]) if len(argv) > 2 else ticket / "defined-name-navigation.schema.json"
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
schema = json.loads(schema_path.read_text(encoding="utf-8"))
reference_schema_path = Path(argv[3]) if len(argv) > 3 else ticket / "defined-name-reference.schema.json"
reference_schema = json.loads(reference_schema_path.read_text(encoding="utf-8"))
Draft202012Validator.check_schema(reference_schema)
reference_validator = Draft202012Validator(reference_schema)
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(fixture)
book = Workbook()
book.active.title = fixture["sheets"][0]["name"]
for sheet in fixture["sheets"][1:]:
    book.create_sheet(sheet["name"])
for index, sheet in enumerate(fixture["sheets"]):
    book.worksheets[index].sheet_state = "hidden" if sheet["hidden"] else "visible"
layout = fixture["layout"]
worksheet = book[layout["sheet"]]
for row in layout["hiddenRows"]: worksheet.row_dimensions[row].hidden = True
for column in layout["hiddenColumns"]: worksheet.column_dimensions[column].hidden = True
for area in layout["merges"]: worksheet.merge_cells(area)
for case in fixture["cases"]:
    scope = case["scope"]
    owner = book.defined_names if scope is None else book.worksheets[scope].defined_names
    owner.add(DefinedName(case["name"], attr_text=case["expression"], hidden=case.get("hidden", False)))
buf = BytesIO()
book.save(buf)
buf.seek(0)
loaded = load_workbook(buf)
assert loaded.sheetnames == [sheet["name"] for sheet in fixture["sheets"]]
for case in fixture["cases"]:
    scope = case["scope"]
    owner = loaded.defined_names if scope is None else loaded.worksheets[scope].defined_names
    item = owner[case["name"]]
    assert item.localSheetId == scope and item.attr_text == case["expression"] and bool(item.hidden) == case.get("hidden", False)
    expected_type = {"range": "RANGE", "error": "ERROR", "function": "FUNC"}[case["kind"]]
    assert item.type == expected_type, (case["name"], item.type)
    tokens = Tokenizer("=" + case["expression"]).items
    assert tokens
    destinations = list(item.destinations)
    if case["projection"] == "literal":
        assert len(destinations) == 1
        literal_sheet, literal_reference = destinations[0]
        left, top, right, bottom = range_boundaries(literal_reference)
        assert literal_sheet.replace("''", "'") == case["literalSheet"]
        assert [top, left, bottom, right] == case["literalBounds"]
        reference_validator.validate({"sheetName": case["literalSheet"], "firstRow": top, "firstColumn": left - 1, "lastRow": bottom, "lastColumn": right - 1})
        assert top <= bottom and left <= right and (bottom-top+1)*(right-left+1) <= fixture["maxCells"]
    if case["status"] == "navigate":
        assert len(destinations) == 1
        sheet, reference = destinations[0]
        sheet = sheet.replace("''", "'")
        assert sheet == case["sheet"] and sheet in loaded.sheetnames
        assert loaded[sheet].sheet_state == "visible"
        assert quote_sheetname(sheet) + "!" + reference == case["expression"]
        left, top, right, bottom = range_boundaries(reference)
        assert [top, left, bottom, right] == case.get("sourceBounds", case["bounds"])
        if case.get("mergedAnchor"):
            containing = [area for area in loaded[sheet].merged_cells.ranges if left >= area.min_col and right <= area.max_col and top >= area.min_row and bottom <= area.max_row]
            assert len(containing) == 1
            area = containing[0]
            assert case["bounds"] == [area.min_row, area.min_col, area.min_row, area.min_col]
        target_top, target_left, target_bottom, target_right = case["bounds"]
        assert (target_right-target_left+1)*(target_bottom-target_top+1) == case["cells"] <= fixture["maxCells"]
    else:
        reason = case["reason"]
        if reason == "multiple-areas": assert len(destinations) > 1
        elif reason == "formula": assert any(token.type == "FUNC" for token in tokens) and not destinations
        elif reason == "broken": assert any(token.subtype == "ERROR" and token.value == "#REF!" for token in tokens) and not destinations
        else:
            assert len(destinations) == 1, (reason, destinations)
            sheet, reference = destinations[0]
            sheet = sheet.replace("''", "'")
            if reason == "relative": assert not all(part.startswith("$") and "$" in part[1:] for part in reference.split(":"))
            elif reason == "external": assert "[" in sheet and "]" in sheet
            elif reason == "multiple-sheets": assert ":" in sheet
            elif reason == "missing-sheet": assert sheet not in loaded.sheetnames
            elif reason == "hidden-sheet": assert loaded[sheet].sheet_state == "hidden"
            elif reason == "reversed":
                left, top, right, bottom = range_boundaries(reference)
                assert left > right or top > bottom
            elif reason == "whole-row":
                left, top, right, bottom = range_boundaries(reference)
                assert left is None and right is None and top == bottom
            elif reason == "hidden-cell":
                left, top, right, bottom = range_boundaries(reference)
                assert any(loaded[sheet].row_dimensions[index].hidden for index in range(top,bottom+1)) or any(loaded[sheet].column_dimensions[get_column_letter(index)].hidden for index in range(left,right+1))
            elif reason == "merged-range":
                assert any(not CellRange(reference).isdisjoint(area) for area in loaded[sheet].merged_cells.ranges)
            elif reason == "over-budget":
                left, top, right, bottom = range_boundaries(reference)
                assert (right-left+1)*(bottom-top+1) > fixture["maxCells"]
            else: raise AssertionError(reason)
assert [case["scope"] for case in fixture["cases"] if case["name"] == "SharedScope"] == [None, 1]
print(len(fixture["cases"]), "scoped reference witnesses preserved; supported destinations and refusal evidence checked")
