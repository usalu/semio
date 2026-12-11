# 🧮️ Independent SQLite calculation of EN 1998-3 A.34 vectors.
import csv
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit/🧵️frp-confinement-demand/📊️cases.tsv")
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
for row in rows:
    x = {k: float(v) for k, v in row.items()}
    actual = db.execute("select 0.4 * (:target / :available) * (:target / :available) * (:mean_mpa / :confidence) * :concrete_strain * :concrete_strain / (:adopted_strain * sqrt(:adopted_strain))", x).fetchone()[0]
    assert abs(actual - x["pressure_mpa"]) < 1e-10, (row, actual)
print(f"SQLite verified {len(rows)} confinement demand vectors")
