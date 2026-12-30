"""📐️ Compare EnergyPlus projection vertices on an independently authored one-day cube."""
from copy import deepcopy
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
runtime = Path(sys.argv[1]).resolve()
weather = Path(sys.argv[2]).resolve()
assert sha256(weather.read_bytes()).hexdigest() == "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f"
version = subprocess.run([runtime, "--version"], capture_output=True, text=True, timeout=10, check=True)
assert re.search(r"EnergyPlus,\s*Version\s+25\.2\.0(?:-[0-9a-f]{7,40})?", version.stdout + version.stderr)
output = Path(tempfile.mkdtemp(prefix="shading-vertices-", dir=generated))
reference = output / "reference"
subprocess.run(["repo", "tools", "exec", "--light", "python", "--", str(ticket / "ventilation-runtime-oracle.py"),
                str(runtime), str(weather), str(reference)], timeout=45, check=True)
source = reference / "bestest-zero-fan/cube.epJSON"
assert sha256(source.read_bytes()).hexdigest() == "65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96"
model = json.loads(source.read_text())
model.pop("ZoneVentilation:DesignFlowRate", None)
model.pop("Schedule:Compact", None)
model.pop("ScheduleTypeLimits", None)
model.pop("Output:Variable", None)
model["Output:Variable"] = {"Zone temperature": {"key_value": "*", "variable_name": "Zone Mean Air Temperature", "reporting_frequency": "Hourly"}}
for surface in model["BuildingSurface:Detailed"].values():
    for vertex in surface["vertices"]:
        for key in vertex:
            vertex[key] *= 2
model["Building"]["Ventilation oracle cube"]["solar_distribution"] = "FullExterior"
model["WindowMaterial:SimpleGlazingSystem"] = {"Glazing": {"u_factor": 2.5, "solar_heat_gain_coefficient": 0.5}}
model["Construction"]["Window assembly"] = {"outside_layer": "Glazing"}

def window(host, points):
    fields = {"surface_type": "Window", "construction_name": "Window assembly", "building_surface_name": host}
    for index, point in enumerate(points, 1):
        for axis, value in zip("xyz", point):
            fields[f"vertex_{index}_{axis}_coordinate"] = value
    return fields

model["FenestrationSurface:Detailed"] = {
    "Overhang Window": window("South", [(1, 0, 4), (1, 0, 1), (3, 0, 1), (3, 0, 4)]),
    "Fin Window": window("East", [(6, 1, 3), (6, 1, 1), (6, 4, 1), (6, 4, 3)]),
}
model["Output:Surfaces:List"] = {"Geometry": {"report_type": "DetailsWithVertices"}}
fixture = json.loads((ticket / "overhang-parity.fixture.json").read_text())
fin = json.loads((ticket / "bestest-fin-geometry.fixture.json").read_text())["cases"][0]
assert fixture["window"]["authoredHeight"] == 2 and fixture["window"]["depth"] == 1
assert fin["width"] == 3 and fin["depth"] == 1
def simulate(run, name):
    directory = output / name
    directory.mkdir()
    path = directory / "cube.epJSON"
    path.write_text(json.dumps(run))
    proc = subprocess.run([runtime, "-i", runtime.parent / "Energy+.idd", "-w", weather, "-d", directory, path], capture_output=True, text=True, timeout=45)
    (directory / "process.log").write_text(proc.stdout + proc.stderr)
    error = directory / "eplusout.err"
    if proc.returncode:
        raise AssertionError(error.read_text() if error.exists() else proc.stderr)
    diagnostics = error.read_text()
    assert "** Severe  **" not in diagnostics and "** Warning **" not in diagnostics, diagnostics
    eio = (directory / "eplusout.eio").read_text(errors="replace")
    rows = list(csv.reader(eio.splitlines()))
    return path, rows

for name, fraction in [("current", 1 / 2), ("corrected", 1 / 3)]:
    run = deepcopy(model)
    run["Shading:Overhang:Projection"] = {"Oracle Overhang": {
        "window_or_door_name": "Overhang Window", "height_above_window_or_door": 0,
        "tilt_angle_from_window_door": 90, "left_extension_from_window_door_width": 0,
        "right_extension_from_window_door_width": 0, "depth_as_fraction_of_window_door_height": fraction,
    }}
    side = {"extension_from_window_door": 0, "distance_above_top_of_window": 0,
            "distance_below_bottom_of_window": 0, "tilt_angle_from_window_door": 90,
            "depth_as_fraction_of_window_door_width": fraction}
    run["Shading:Fin:Projection"] = {"Oracle Fins": {"window_or_door_name": "Fin Window", **{f"{side_name}_{key}": value for side_name in ["left", "right"] for key, value in side.items()}}}
    path, rows = simulate(run, name)
    def vertices(kind, surface_name):
        found = [row for row in rows if len(row) >= 15 and row[0].strip().lower() == kind.lower() and row[1].strip().lower() == surface_name.lower()]
        assert len(found) == 1, (kind, surface_name, len(found))
        row = found[0]
        assert row[-13].strip() == "4", row
        values = [float(value) for value in row[-12:]]
        return [values[index:index + 3] for index in range(0, 12, 3)]
    def extent(points, axis):
        values = [point[axis] for point in points]
        return min(values), max(values)
    def exact(actual, expected):
        assert all(math.isclose(a, b, abs_tol=0.0051) for a, b in zip(actual, expected)), (actual, expected)
    overhang = vertices("Shading Surface", "ORACLE OVERHANG")
    left = vertices("Shading Surface", "ORACLE FINS Left")
    right = vertices("Shading Surface", "ORACLE FINS Right")
    expected_depth = 3 * fraction
    exact(extent(overhang, 0), (1, 3)); exact(extent(overhang, 1), (-expected_depth, 0)); exact(extent(overhang, 2), (4, 4))
    for points, position in [(left, 1), (right, 4)]:
        exact(extent(points, 0), (6, 6 + expected_depth)); exact(extent(points, 1), (position, position)); exact(extent(points, 2), (1, 3))
    for window_name, expected in [("OVERHANG WINDOW", ((1, 3), (0, 0), (1, 4))), ("FIN WINDOW", ((6, 6), (1, 4), (1, 3)))]:
        points = vertices("HeatTransfer Surface", window_name)
        for axis in range(3): exact(extent(points, axis), expected[axis])
    actual_depths = [extent(overhang, 1)[1] - extent(overhang, 1)[0], extent(left, 0)[1] - extent(left, 0)[0], extent(right, 0)[1] - extent(right, 0)[0]]
    exact(actual_depths, (expected_depth, expected_depth, expected_depth))
    print(json.dumps({"case": name, "inputSha256": sha256(path.read_bytes()).hexdigest(), "fraction": fraction,
                      "overhangVertices": overhang, "leftFinVertices": left, "rightFinVertices": right,
                      "measuredDepthM": actual_depths, "eioSha256": sha256((path.parent / "eplusout.eio").read_bytes()).hexdigest(), "warnings": 0, "severe": 0}))
area_case = next(row for row in json.loads((ticket / "aperture-area-safe.fixture.json").read_text()) if row["name"] == "skewed")
skewed = deepcopy(model)
skewed["FenestrationSurface:Detailed"] = {
    "Skewed East Window": window("East", [(6, y, z) for _, y, z in area_case["points"]])
}
path, rows = simulate(skewed, "skewed")
header = next(row for row in rows if row and row[0] == "! <HeatTransfer Surface>")
surface = next(row for row in rows if len(row) > 2 and row[0] == "HeatTransfer Surface" and row[1] == "SKEWED EAST WINDOW")
area = float(surface[header.index("Area (Gross) {m2}")])
assert math.isclose(area, area_case["area"], abs_tol=0.0051), surface
print(json.dumps({"case": "skewed-aperture-area", "measuredAreaM2": area, "inputSha256": sha256(path.read_bytes()).hexdigest()}))
print("output", output)
