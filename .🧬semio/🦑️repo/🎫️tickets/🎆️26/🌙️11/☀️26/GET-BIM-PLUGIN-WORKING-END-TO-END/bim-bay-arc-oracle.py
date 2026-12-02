#!/usr/bin/env python3
"""🌀 Check the captured Family bay's ideal arc against closed form and GEOS."""
import json
import math
from pathlib import Path
import shapely
from shapely.geometry import Polygon

fixture = json.loads(Path(__file__).with_name("bim-bay-arc-fixture.json").read_text())
snapshot = json.loads(Path(fixture["source"]).read_text())
wall = snapshot["walls"][fixture["wall"]]
arc = wall["axis"]["Arc"]
assert [arc["start"]["x"], arc["start"]["y"]] == fixture["axis"]["start"]
assert [arc["end"]["x"], arc["end"]["y"]] == fixture["axis"]["end"]
assert arc["bulge"] == fixture["axis"]["bulge"] and wall["location"] == "Center"
thickness = math.fsum(layer["thickness"] for layer in snapshot["wall_types"][wall["wall_type"]]["layers"])
height = snapshot["storeys"][wall["storey"]]["height"]
assert math.isclose(thickness, fixture["thickness"], abs_tol=1e-12) and height == fixture["height"]
windows = sorted((o["offset"], snapshot["window_types"][o["kind"]["Window"]["window_type"]]) for o in snapshot["openings"].values() if o["host"] == fixture["wall"])
assert [o for o, _ in windows] == fixture["opening_offsets"]
assert all(w["width"] == fixture["opening_width"] and w["height"] == fixture["opening_height"] for _, w in windows)
a, z = fixture["axis"]["start"], fixture["axis"]["end"]
sweep = 4 * math.atan(fixture["axis"]["bulge"])
radius = math.dist(a, z) / (2 * math.sin(abs(sweep) / 2))
length = radius * abs(sweep)
area = length * thickness
gross = area * height
net = (length * height - sum(w["width"] * w["height"] for _, w in windows)) * thickness
outer = radius + thickness / 2
step = 2 * math.acos(1 - fixture["sagitta_tolerance_m"] / outer)
segments = math.ceil(abs(sweep) / step)
values = {"radius_m": radius, "sweep_radians": sweep, "axis_length_m": length, "ideal_unjoined_footprint_m2": area, "ideal_unjoined_gross_volume_m3": gross, "ideal_unjoined_net_volume_m3": net, "outer_radius_equal_chord_min_segments": segments}
for key, actual in values.items():
    assert math.isclose(actual, fixture["expected"][key], rel_tol=0, abs_tol=fixture["comparison"]["analytic_abs"]), (key, actual)
n = fixture["reference_chords"]
inner = radius - thickness / 2
ring = [(r * math.cos(sweep * i / n), r * math.sin(sweep * i / n)) for r, steps in ((outer, range(n + 1)), (inner, range(n, -1, -1))) for i in steps]
shape = Polygon(ring)
assert shape.is_valid and abs(shape.area - area) <= fixture["comparison"]["sampled_area_abs"]
assert outer * (1 - math.cos(abs(sweep) / (2 * segments))) <= fixture["sagitta_tolerance_m"]
assert outer * (1 - math.cos(abs(sweep) / (2 * (segments - 1)))) > fixture["sagitta_tolerance_m"]
print(json.dumps({"analytic": values, "shapely": shapely.__version__, "sampled_area_m2": shape.area, "area_error_m2": abs(shape.area - area)}, indent=2))
