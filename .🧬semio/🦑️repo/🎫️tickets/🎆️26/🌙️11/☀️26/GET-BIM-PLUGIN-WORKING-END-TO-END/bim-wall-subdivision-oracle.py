import json
import math
import sys
from pathlib import Path

from shapely import __version__, get_coordinates, line_interpolate_point
from shapely.geometry import LineString


fixture = json.loads(Path(sys.argv[1]).read_text())
case = next(row for row in fixture["walls"] if "uniform_scales" in row)
axis = case["axis"]
chord = math.dist(axis["start"], axis["end"])
bulge = axis["bulge"]
sweep = 4 * math.atan(abs(bulge))
radius = chord * (1 + bulge * bulge) / (4 * abs(bulge))
maximum_radius = radius + case["right"]
tolerance = case["tolerance"]
angular_limit = 4 * math.asin(math.sqrt(tolerance / (2 * maximum_radius)))
expected_cells = math.ceil(sweep / angular_limit)


def chord_error(curve_radius, cells):
    points = [(curve_radius * math.cos(sweep * index / cells), curve_radius * math.sin(sweep * index / cells)) for index in range(cells + 1)]
    segments = [LineString((a, b)) for a, b in zip(points[:-1], points[1:], strict=True)]
    return max(curve_radius - math.hypot(*p) for p in get_coordinates(line_interpolate_point(segments, 0.5, normalized=True)))


for scale in case["uniform_scales"]:
    scaled_tolerance = tolerance * scale
    scaled_radius = maximum_radius * scale
    current_cells = math.ceil(case["axis_length"] * scale * sweep / angular_limit)
    old_error = chord_error(scaled_radius, current_cells)
    expected_error = chord_error(scaled_radius, expected_cells)
    assert 0 < expected_error <= scaled_tolerance
    assert chord_error(scaled_radius, expected_cells - 1) > scaled_tolerance
    print(f"GEOS {__version__}, scale {scale}: expected {expected_cells} cells, sagitta {expected_error:.12g}, tolerance {scaled_tolerance:g}; old {current_cells} cells, sagitta {old_error:.12g}")
    if case["axis_length"] * scale < 1:
        assert old_error > scaled_tolerance
