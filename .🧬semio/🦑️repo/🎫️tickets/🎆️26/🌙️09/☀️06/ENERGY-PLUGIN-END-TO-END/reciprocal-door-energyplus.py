"""🚪️ Exercise reciprocal triangulated opaque doors in the pinned EnergyPlus runtime."""

import csv
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory

runtime, weather, fixture = (Path(arg).resolve() for arg in sys.argv[1:4])
ticket = Path(__file__).parent.resolve()
assert sha256(weather.read_bytes()).hexdigest() == "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f"
law = json.loads(fixture.read_text())
coordinates = {"x": "vertex_x_coordinate", "y": "vertex_y_coordinate", "z": "vertex_z_coordinate"}

def opening(points, host, partner):
    fields = {
        "surface_type": "Door", "construction_name": "Wall assembly", "number_of_vertices": 3,
        "building_surface_name": host, "outside_boundary_condition_object": partner,
    }
    for index, point in enumerate(points, 1):
        for axis, value in zip(coordinates, point):
            fields[f"vertex_{index}_{axis}_coordinate"] = value
    return fields

with TemporaryDirectory(prefix="reciprocal-doors-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    seed = work / "seed"
    subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", str(ticket / "ventilation-runtime-oracle.py"), str(runtime), str(weather), str(seed)], timeout=45, check=True, stdout=subprocess.DEVNULL)
    model = json.loads((seed / "bestest-zero-fan" / "cube.epJSON").read_text())
    model.pop("ZoneVentilation:DesignFlowRate")
    model["Zone"]["Adjacent"] = {}
    surfaces = model["BuildingSurface:Detailed"]
    for name, existing in list(surfaces.items()):
        reflected = deepcopy(existing)
        reflected["zone_name"] = "Adjacent"
        reflected["vertices"].reverse()
        for vertex in reflected["vertices"]:
            vertex[coordinates["y"]] *= -1
        surfaces[f"{name} adjacent"] = reflected
    for name, partner in [("South", "South adjacent"), ("South adjacent", "South")]:
        wall = surfaces[name]
        wall.update({"outside_boundary_condition": "Surface", "outside_boundary_condition_object": partner, "sun_exposure": "NoSun", "wind_exposure": "NoWind"})
        points = wall["vertices"]
        start = min(range(4), key=lambda index: (-points[index][coordinates["z"]], points[index][coordinates["x"]] * (1 if name == "South" else -1)))
        wall["vertices"] = points[start:] + points[:start]
    points = [tuple(value * law["feetToMeters"] for value in point) for point in law["pointsFeet"]]
    triangles = ((0, 5, 6), (0, 6, 7), (1, 2, 3), (1, 3, 4), (0, 1, 4), (0, 4, 5))
    doors = {}
    for number, indices in enumerate(triangles, 1):
        left = f"Passage Triangle {number}"
        right = f"{left} (other side)"
        ring = [points[index] for index in indices]
        doors[left] = opening(ring, "South", right)
        doors[right] = opening(ring[::-1], "South adjacent", left)
    model["FenestrationSurface:Detailed"] = doors
    model["Output:Variable"] = {"Door zone temperatures": {"key_value": "*", "variable_name": "Zone Mean Air Temperature", "reporting_frequency": "Hourly"}}
    model["Output:Surfaces:List"] = {"Geometry": {"report_type": "DetailsWithVertices"}}
    candidate = work / "doors.epJSON"
    candidate.write_text(json.dumps(model))
    result = work / "out"
    process = subprocess.run([str(runtime), "-w", str(weather), "-d", str(result), str(candidate)], capture_output=True, text=True, timeout=30)
    errors = (result / "eplusout.err").read_text()
    assert process.returncode == 0 and "** Severe" not in errors and "**  Fatal" not in errors, errors
    rows = list(csv.reader((result / "eplusout.eio").read_text().splitlines(), skipinitialspace=True))
    header = next(row for row in rows if row and row[0] == "! <HeatTransfer Surface>")
    area = header.index("Area (Gross) {m2}")
    reported = {row[1]: float(row[area]) for row in rows if len(row) > area and row[0] == "HeatTransfer Surface" and row[1].startswith("PASSAGE TRIANGLE ")}
    assert len(reported) == 12, reported
    for name, value in reported.items():
        if not name.endswith(" (OTHER SIDE)"):
            assert value == reported[name + " (OTHER SIDE)"], reported
    side_area = sum(value for name, value in reported.items() if not name.endswith(" (OTHER SIDE)"))
    assert abs(side_area - law["areaM2"]) <= len(triangles) * .005, (side_area, law["areaM2"])
    with sqlite3.connect(result / "eplusout.sql") as db:
        hourly = db.execute("SELECT COUNT(*) FROM ReportData JOIN ReportDataDictionary USING (ReportDataDictionaryIndex) WHERE Name='Zone Mean Air Temperature' AND ReportingFrequency='Hourly'").fetchone()[0]
    assert hourly == 48, hourly
    print(json.dumps({"reciprocalDoorObjects": len(reported), "oneSideAreaM2": side_area, "hourlyZoneTemperatures": hourly, "warningCount": errors.count("** Warning")}))
