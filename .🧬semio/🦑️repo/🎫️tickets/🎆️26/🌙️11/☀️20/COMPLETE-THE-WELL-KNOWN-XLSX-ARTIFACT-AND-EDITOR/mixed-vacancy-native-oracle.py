"""🧮 Verify mixed packet geometry and independent formula relocation."""
import json
import sqlite3
from pathlib import Path
from openpyxl.formula.translate import Translator

case = json.loads(Path(__file__).with_name("mixed-vacancy-native-fixture.json").read_text())
packet = case["packet"]
col, row, _ = case["placement"]["position"]
connection = sqlite3.connect(":memory:")
connection.execute("create table original (cell text primary key)")
connection.executemany("insert into original values (?)", [(c["cell"],) for c in case["initial"]])
connection.execute("create table expected (cell text primary key, occupied integer)")
for r, values in enumerate(packet["cells"]):
    for c, value in enumerate(values):
        source = f"{chr(65 + packet['column'] + c)}{packet['row'] + r}"
        target = f"{chr(65 + col + c)}{row + r}"
        occupied = connection.execute("select exists(select 1 from original where cell=?)", (target,)).fetchone()[0]
        connection.execute("insert into expected values (?,?)", (target, occupied))
        if isinstance(value, dict):
            expected = next(x for x in case["expected"]["after"] if x["cell"] == target)
            assert Translator("=" + value["formula"], origin=source).translate_formula(target) == "=" + expected["expression"]
for occupied, key in [(1, "occupiedBefore"), (0, "vacantBefore")]:
    got = [x[0] for x in connection.execute("select cell from expected where occupied=? order by cell", (occupied,))]
    assert got == sorted(case["expected"][key])
print("mixed vacancy geometry and formula oracle passed")
