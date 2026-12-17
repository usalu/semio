"""🧮 Independently check FRP cyclic-shear evidence with SQLite arithmetic."""
import csv
import sqlite3
import sys

connection = sqlite3.connect(":memory:")
with open(sys.argv[1], newline="", encoding="utf-8") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    values = [float(row[key]) for key in ("width_mm", "height_mm", "depth_mm", "length_mm", "thickness_mm", "strength_mpa", "factor", "base_n", "degradation", "gamma_el", "demand_n")]
    width, height, depth, length, thickness, strength, factor, base, degradation, gamma, demand = values
    valid = row["basis"] == "confirmed" and bool(row["source"].strip()) and row["assessment"] == row["case_assessment"] and all(value > 0 for value in (width, height, depth, length, thickness, strength, factor, gamma, demand)) and depth <= height and length >= height and 0 <= degradation <= 1
    if valid:
        total, status = connection.execute("select ? + ? * (0.5 * (2 * ? / ?) * ? * ? * (? / ?)) / ?, case when ? <= ? + ? * (0.5 * (2 * ? / ?) * ? * ? * (? / ?)) / ? then 'pass' else 'fail' end", (base, degradation, thickness, width, width, depth, strength, factor, gamma, demand, base, degradation, thickness, width, width, depth, strength, factor, gamma)).fetchone()
        assert abs(total - float(row["expected_total_n"])) < 1e-6, row["case"]
    else:
        status = "unverified"
    assert status == row["expected_status"], row["case"]
    print(row["case"], status)
