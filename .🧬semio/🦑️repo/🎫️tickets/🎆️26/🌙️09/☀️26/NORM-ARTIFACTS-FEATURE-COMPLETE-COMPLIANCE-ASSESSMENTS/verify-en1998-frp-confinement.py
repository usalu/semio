# 🧮️ Independent SQLite calculation of the published confinement vectors.
import csv
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit/🧵️frp-confinement/📊️cases.tsv")
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
for row in rows:
    x = {k: (v if k == "shape" else float(v)) for k, v in row.items()}
    actual = db.execute("""with c as (select case when :shape = 'circle' then :diameter_mm else max(:width_mm, :height_mm) end d),
    p as (select d, 2 * :modulus_mpa * :adopted_strain * :thickness_mm / d * case when :shape = 'circle' then 1 else 2 * :radius_mm / d end pressure from c)
    select pressure * (1 - :clear_gap_mm / (2 * d)) * (1 - :clear_gap_mm / (2 * d)) from p""", x).fetchone()[0]
    assert abs(actual - x["pressure_mpa"]) < 1e-10, (row, actual)
print(f"SQLite verified {len(rows)} confinement vectors")
