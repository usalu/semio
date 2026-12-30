import json
from pathlib import Path
import sqlite3
from openpyxl import Workbook
from openpyxl.utils.exceptions import CellCoordinatesException
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string, get_column_letter

law = json.loads(Path(__file__).with_name("xlsx-navigation.fixture.json").read_text())

def address(text):
    try:
        column, row = coordinate_from_string(text)
        column = column_index_from_string(column) - 1
        if not (1 <= row <= 1048576 and 0 <= column <= 16383):
            return None
        return row, column
    except (ValueError, TypeError, CellCoordinatesException):
        return None

for case in law["coordinates"]:
    found = address(case["input"])
    expected = None if case["row"] is None else (case["row"], case["column"])
    assert found == expected, (case, found)

book = Workbook()
sheet = book.active
for cell in law["cells"]:
    sheet[cell["address"]] = cell["value"]
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE cells(row INTEGER, col INTEGER, value TEXT, PRIMARY KEY(row,col))")
for (row, column), cell in sheet._cells.items():
    db.execute("INSERT INTO cells VALUES(?,?,?)", (row, column - 1, cell.value))
rows = db.execute("SELECT row,col,value FROM cells ORDER BY row,col").fetchall()
assert len(rows) == len(law["cells"])
found = []
turns = []
for offset in range(0, len(rows), law["turnLimit"]):
    batch = rows[offset:offset + law["turnLimit"]]
    turns.append(len(batch))
    found.extend(f"{get_column_letter(column + 1)}{row}" for row, column, value in batch if law["query"] in value)
assert all(0 < turn <= law["turnLimit"] for turn in turns)
assert found == law["matches"], (found, law["matches"])
for case in law["next"]:
    start = address(case["start"]) if case["start"] is not None else (0, -1)
    selected = db.execute("SELECT row,col FROM cells WHERE instr(value, ?) > 0 ORDER BY CASE WHEN row > ? OR (row = ? AND col > ?) THEN 0 ELSE 1 END,row,col LIMIT 1", (law["query"], start[0], start[0], start[1])).fetchone()
    assert f"{get_column_letter(selected[1] + 1)}{selected[0]}" == case["expected"]
go = law["goTo"]
assert address(go["address"]) == (go["row"], go["column"])
assert go["id"] == f"{law["sheetId"]}!{get_column_letter(go["column"] + 1)}{go["row"]}"
assert go["domain"] == "cells"
assert all(go[key] == 0 for key in ("artifactMutations", "configMutations", "draftMutations"))
print(json.dumps({"coordinateCases": len(law["coordinates"]), "sparseCells": len(rows), "turns": turns, "matches": found, "goTo": go["id"]}))
