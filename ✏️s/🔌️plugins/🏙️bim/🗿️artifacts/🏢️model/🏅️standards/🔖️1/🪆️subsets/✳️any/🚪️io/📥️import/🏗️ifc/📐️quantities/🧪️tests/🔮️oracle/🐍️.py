"""🔮️ Derives the quantities of the fixture wall from its dimensions with the standard library alone and compares them with the file text and the expected report."""

import json
import pathlib
import re

fixture = json.loads((pathlib.Path(__file__).parents[2] / "🧫️fixtures" / "🔣️.json").read_text("utf-8"))
values = {name: float(value) for name, value in re.findall(r"IFCQUANTITY(?:LENGTH|AREA|VOLUME)\('(\w+)',\$,\$,([\d.]+),", fixture["text"])}
length, height, thickness, opening = 4.0, 3.0, 0.25, 1.0 * 2.0
derived = {"Length": length, "Height": height, "GrossSideArea": length * height, "NetVolume": (length * height - opening) * thickness}
for name, value in derived.items():
    assert abs(values[name] - value) <= 1e-3 * max(value, 1.0), (name, values[name], value)
for row in fixture["expected"]:
    assert row["file"] == values[row["quantity"]] and abs(row["file"] - row["computed"]) > 1e-3 * row["computed"], row
print("ok (standard library)")
