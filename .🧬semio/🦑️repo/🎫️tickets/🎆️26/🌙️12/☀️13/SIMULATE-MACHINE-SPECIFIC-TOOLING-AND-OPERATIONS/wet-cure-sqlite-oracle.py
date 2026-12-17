import json
import sqlite3
import struct
import sys
from pathlib import Path


fixture = json.loads(Path(__file__).with_name("wet-cure-language-fixture.json").read_text(encoding="utf-8"))
database = sqlite3.connect(":memory:")
database.execute("PRAGMA foreign_keys = ON")
database.executescript(Path(sys.argv[1]).read_text(encoding="utf-8"))


def binary_words(values):
    return tuple(word for value in values for word in (struct.unpack(">q", struct.pack(">d", value))[0], "finite"))


measure = fixture["measure"]
recipe = fixture["recipe"]
database.execute("INSERT INTO process3_document VALUES (1, 'stock', 'Concrete')")
database.execute("INSERT INTO process3_stock_payload VALUES (1, 1, 'stock', 'Concrete', ?)", (fixture["material"],))
database.execute("INSERT INTO process3_machine VALUES (1, 1, 0, 'curingSystem', 'Curing System', 'Nachbehandlung', '', '', 'layers', 'concrete')")
database.execute(
    "INSERT INTO process3_capability VALUES (1, 1, 0, 'wetCure', 'Wet Cure', 'Feuchthalten', '', '', 'layers', ?, 0, 0, ?, ?, ?, ?)",
    (recipe["recipe"], *binary_words((0, 0))),
)
database.execute(
    "INSERT INTO process3_recipe_wet_cure VALUES (1, 1, ?, ?, ?)",
    tuple(recipe[name] for name in ("duration", "width", "depth")),
)
database.execute("INSERT INTO process3_step VALUES (1, 1, 0, 'cure-1', 'Wet Cure', 'stock', 1)")
database.execute("INSERT INTO process3_measure VALUES (1, 1, ?)", (measure["measure"],))
values = tuple(measure[name] for name in ("durationSeconds", "blanketWidth", "blanketDepth"))
database.execute(
    "INSERT INTO process3_measure_wet_cure VALUES (1, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    (*values, *binary_words(values)),
)
pose = measure["pose"]
transform = (*pose["position"], *pose["axis"], pose["angle"])
database.execute(
    "INSERT INTO process3_measure_pose VALUES (1, 1, " + ", ".join(["?"] * 21) + ")",
    (*transform, *binary_words(transform)),
)
stored = database.execute(
    """SELECT stock.material, step.input, measure.variant, details.duration_seconds,
              details.blanket_width, details.blanket_depth, details.duration_seconds_ieee754_bits,
              details.blanket_width_ieee754_bits, details.blanket_depth_ieee754_bits, pose.position_z
       FROM process3_stock_payload AS stock
       JOIN process3_step AS step ON step.document_id = stock.document_id
       JOIN process3_measure AS measure ON measure.step_id = step.id
       JOIN process3_measure_wet_cure AS details ON details.measure_id = measure.id
       JOIN process3_measure_pose AS pose ON pose.measure_id = measure.id"""
).fetchone()
assert stored == (fixture["material"], "stock", measure["measure"], *values, *binary_words(values)[::2], transform[2])
assert database.execute(
    """SELECT capability.recipe_variant, cure.duration, cure.width, cure.depth
       FROM process3_recipe_wet_cure AS cure JOIN process3_capability AS capability ON capability.id = cure.capability_id"""
).fetchone() == tuple(recipe[name] for name in ("recipe", "duration", "width", "depth"))
assert database.execute("PRAGMA foreign_key_check").fetchall() == []
print("SQLite preserved the concrete material, wet-cure recipe and positioned step")
