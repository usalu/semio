# 🧮️ Independent SQLite evaluation of EN 1998-3 A.33 vectors.
import csv
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit/🧵️frp-cyclic-shear/📊️cases.tsv")
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
for row in rows:
    x = {k: float(v) for k, v in row.items()}
    actual = db.execute("select 0.5 * (2 * :thickness_mm / :width_mm) * :width_mm * :depth_mm * (:ultimate_mpa / :partial_factor)", x).fetchone()[0]
    assert abs(actual - x["contribution_n"]) < 1e-6, (row, actual)
print(f"SQLite verified {len(rows)} cyclic shear vectors")
