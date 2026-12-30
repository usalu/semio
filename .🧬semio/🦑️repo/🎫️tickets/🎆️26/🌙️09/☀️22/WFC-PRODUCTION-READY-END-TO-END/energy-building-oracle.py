from csv import DictReader
from decimal import Decimal as D
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📐️geometry/🧪️tests/placement.csv")
with fixture.open() as stream:
    for row in DictReader(stream):
        v = {key: D(value) for key, value in row.items()}
        centre = D(4) * (v["index"] + D("0.5")) / v["count"]
        width = v["area"] / v["height"]
        assert (centre - width / 2, centre + width / 2, v["sill"], v["sill"] + v["height"]) == tuple(v[key] for key in ("x0", "x1", "z0", "z1"))
print("three aperture fixtures match the Decimal bay oracle")
