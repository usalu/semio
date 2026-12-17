"""🧪 Independent NumPy reference for the EN 1998-3 end-lap fixture."""
import csv
from pathlib import Path
import numpy as np

with Path(__file__).with_name("frp-end-lap.tsv").open(encoding="utf-8") as source:
    for row in csv.DictReader(source, delimiter="\t"):
        v = {key: float(value) for key, value in row.items()}
        minimum = v["db_mm"] * v["fy_mpa"] / ((1.05 + 14.5 * (4 / v["bars"]) * v["kappa"]) * np.sqrt(v["fc_mpa"]))
        np.testing.assert_allclose([minimum, np.minimum(1, v["lap_mm"] / minimum)], [v["minimum_mm"], v["reduction"]], rtol=1e-12)
