"""📏️ Measure ordinary and concave envelope surface areas with EnergyPlus."""
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
runtime, weather = (Path(arg).resolve() for arg in sys.argv[1:3])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
output = Path(tempfile.mkdtemp(prefix="concave-", dir=generated))
reference = output / "ref"
subprocess.run(["repo", "tools", "exec", "--light", "python", "--", str(ticket / "ventilation-runtime-oracle.py"),
                str(runtime), str(weather), str(reference)], timeout=45, check=True)
base = (reference / "bestest-zero-fan/cube.epJSON").read_bytes()
assert sha256(base).hexdigest() == "65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96"
fixture = json.loads((ticket / "concave-solver.fixture.json").read_text())
height = fixture["heightM"]
axes = ["vertex_x_coordinate", "vertex_y_coordinate", "vertex_z_coordinate"]
temperatures = {}

for case in fixture["cases"]:
    model = json.loads(base)
    for key in ["ZoneVentilation:DesignFlowRate", "Schedule:Compact", "ScheduleTypeLimits", "Output:Variable"]:
        del model[key]
    model["Building"]["Ventilation oracle cube"]["solar_distribution"] = "FullExterior"
    prototypes = model["BuildingSurface:Detailed"]
    ring = case["ringM"]
    if case.get("rotateAndTranslate"):
        ring = [(40 + 0.6*x - 0.8*y, -20 + 0.8*x + 0.6*y) for x, y in ring]
    records = {
        "Roof": ("Roof", [(x, y, height) for x, y in ring]),
        "Floor": ("Floor", [(x, y, 0) for x, y in reversed(ring)]),
    }
    for i, ((x0, y0), (x1, y1)) in enumerate(zip(ring, ring[1:] + ring[:1]), 1):
        records[f"Wall {i}"] = ("South", [(x0, y0, 0), (x1, y1, 0), (x1, y1, height), (x0, y0, height)])
    model["BuildingSurface:Detailed"] = {
        name: {**prototypes[template], "vertices": [dict(zip(axes, point)) for point in points]}
        for name, (template, points) in records.items()
    }
    model["Output:Surfaces:List"] = {"Geometry": {"report_type": "DetailsWithVertices"}}
    model["Output:Variable"] = {"Room temperature": {"key_value": "*", "variable_name": "Zone Mean Air Temperature", "reporting_frequency": "Hourly"}}
    run = output / case["id"]
    run.mkdir()
    source = run / "room.epJSON"
    source.write_text(json.dumps(model))
    result = subprocess.run([runtime, "-i", runtime.parent / "Energy+.idd", "-w", weather, "-d", run, source],
                            capture_output=True, text=True, timeout=30)
    (run / "process.log").write_text(result.stdout + result.stderr)
    error = run / "eplusout.err"
    diagnostics = error.read_text() if error.exists() else result.stderr
    assert result.returncode == 0 and "** Severe  **" not in diagnostics and "** Warning **" not in diagnostics, diagnostics
    eio = (run / "eplusout.eio").read_bytes()
    rows = list(csv.reader(eio.decode(errors="replace").splitlines()))
    header = next(row for row in rows if row and row[0] == "! <HeatTransfer Surface>")
    area = header.index("Area (Gross) {m2}")
    measured = {row[1]: float(row[area]) for row in rows if len(row) > area and row[0] == "HeatTransfer Surface" and row[1] in {"ROOF", "FLOOR"}}
    assert measured == {"ROOF": case["areaM2"], "FLOOR": case["areaM2"]}, measured
    zone_header = next(row for row in rows if row and row[0] == "! <Zone Information>")
    zone = next(row for row in rows if row and row[0].strip() == "Zone Information" and row[1].strip() == "ZONE")
    volume = float(zone[zone_header.index("Volume {m3}")])
    assert volume == case["areaM2"] * height, volume
    with sqlite3.connect(run / "eplusout.sql") as db:
        series = db.execute("""
            SELECT Time.Hour, ReportData.Value FROM ReportData
            JOIN ReportDataDictionary USING (ReportDataDictionaryIndex)
            JOIN Time USING (TimeIndex)
            WHERE Name = 'Zone Mean Air Temperature' AND KeyValue = 'ZONE'
            AND Time.Month = 1 AND Time.Day = 3 AND COALESCE(Time.WarmupFlag, 0) = 0
            ORDER BY Time.TimeIndex
        """).fetchall()
    assert [hour for hour, _ in series] == list(range(1, 25)), series
    readings = [value for _, value in series]
    assert all(map(math.isfinite, readings)), readings
    temperatures[case["id"]] = readings
    print(json.dumps({"case": case["id"], "areaM2": measured, "volumeM3": volume, "hours": len(readings),
                      "minC": min(readings), "maxC": max(readings),
                      "model": sha256(source.read_bytes()).hexdigest(), "eio": sha256(eio).hexdigest(),
                      "warnings": 0, "severe": 0}))
maximum_change = max(abs(first - second) for first, second in zip(temperatures["concave"], temperatures["shifted-concave"]))
assert maximum_change <= fixture["maximumRigidTemperatureDifferenceC"], maximum_change
print(json.dumps({"rigidTemperatureDifferenceC": maximum_change, "output": str(output)}))
