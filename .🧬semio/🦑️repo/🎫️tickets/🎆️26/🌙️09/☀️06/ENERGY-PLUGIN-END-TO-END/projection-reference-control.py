"""🔺️ Run an independently tiled concave gbXML window through pinned EnergyPlus."""
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory, mkdtemp
from contextlib import nullcontext

ticket = Path(__file__).resolve().parent
runtime, weather, fixture = (Path(argument).resolve() for argument in sys.argv[1:4])
shade_type = sys.argv[4] if len(sys.argv) > 4 else "Building"
control = sys.argv[5] if len(sys.argv) > 5 else "normal"
assert shade_type in ("Building", "Zone")
law = json.loads(fixture.read_text())
assert sha256(weather.read_bytes()).hexdigest() == "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f"
with nullcontext(Path(mkdtemp(prefix=f"projection-reference-{control}-", dir=ticket / "🗑️generated"))) as directory:
    output = Path(directory)
    reference = output / "reference"
    subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", str(ticket / "ventilation-runtime-oracle.py"), str(runtime), str(weather), str(reference)], timeout=45, check=True, stdout=subprocess.DEVNULL)
    model = json.loads((reference / "bestest-zero-fan/cube.epJSON").read_text())
    model.pop("ZoneVentilation:DesignFlowRate")
    model["Output:Variable"] = {
        label: {"key_value": "*", "variable_name": variable, "reporting_frequency": "Hourly"}
        for label, variable in [("Zone temperature", "Zone Mean Air Temperature"), ("Transmitted solar", "Surface Window Transmitted Solar Radiation Rate"), ("Sunlit fraction", "Surface Outside Face Sunlit Fraction"), ("Beam", "Surface Window Transmitted Beam Solar Radiation Rate"), ("Diffuse", "Surface Window Transmitted Diffuse Solar Radiation Rate"), ("Altitude", "Site Solar Altitude Angle"), ("Azimuth", "Site Solar Azimuth Angle"), ("DNI", "Site Direct Solar Radiation Rate per Area"), ("Incidence", "Surface Outside Face Beam Solar Incident Angle Cosine Value")]
    }
    frequency = sys.argv[7] if len(sys.argv) > 7 else "Timestep"
    model["Building"]["Ventilation oracle cube"]["solar_distribution"] = "FullInteriorAndExterior"
    model["RunPeriod"] = {"Summer day": {"begin_month": 7, "begin_day_of_month": 15, "end_month": 7, "end_day_of_month": 15}}
    algorithm = sys.argv[6] if len(sys.argv) > 6 else "SutherlandHodgman"
    model["ShadowCalculation"] = {"Aperture shades": {"shading_calculation_method": "PolygonClipping", "shading_calculation_update_frequency_method": frequency, "shading_calculation_update_frequency": 1, **({"polygon_clipping_algorithm": algorithm} if frequency == "Timestep" else {})}}
    model["BuildingSurface:Detailed"]["South"]["sun_exposure"] = "SunExposed"
    wall = model["BuildingSurface:Detailed"]["South"]["vertices"]
    model["BuildingSurface:Detailed"]["South"]["vertices"] = wall[3:] + wall[:3]
    model["WindowMaterial:SimpleGlazingSystem"] = {"Glazing": {"u_factor": 2.5, "solar_heat_gain_coefficient": 0.5}}
    model["Construction"]["Window assembly"] = {"outside_layer": "Glazing"}
    model["Output:Surfaces:List"] = {"Geometry": {"report_type": "DetailsWithVertices"}}
    vertices = [tuple(part * law["feetToMeters"] for part in point) for point in law["pointsFeet"]]
    triangles = ((0, 5, 6), (0, 6, 7), (1, 2, 3), (1, 3, 4), (0, 1, 4), (0, 4, 5))
    area_m2 = law["areaM2"]
    if control in ("rectangle", "compact", "screen", "transparent"):
        left, right = min(point[0] for point in vertices), max(point[0] for point in vertices)
        bottom, top = min(point[2] for point in vertices), max(point[2] for point in vertices)
        vertices = [(left, 0, bottom), (right, 0, bottom), (right, 0, top), (left, 0, top)]
        triangles = ((0, 1, 2, 3),)
        area_m2 = (right - left) * (top - bottom)
    windows = {}
    for index, triangle in enumerate(triangles, 1):
        ordered = [vertices[corner] for corner in triangle]
        first = min(range(len(ordered)), key=lambda corner: (-ordered[corner][2], ordered[corner][0]))
        ordered = ordered[first:] + ordered[:first]
        fields = {"surface_type": "Window", "construction_name": "Window assembly", "building_surface_name": "South", "number_of_vertices": len(ordered)}
        for corner, point in enumerate(ordered, 1):
            for axis, value in zip("xyz", point):
                fields[f"vertex_{corner}_{axis}_coordinate"] = value
        windows[f"Aperture part {index}"] = fields
    model["FenestrationSurface:Detailed"] = windows
    left, right = min(point[0] for point in vertices), max(point[0] for point in vertices)
    bottom, top = min(point[2] for point in vertices), max(point[2] for point in vertices)
    depth, offset = 2.0, 0.02
    roof = top + offset
    left_fin, right_fin = left - offset, right + offset
    shades = {
        "Aperture Overhang": [(left, 0, roof), (left, -depth, roof), (right, -depth, roof), (right, 0, roof)],
        "Aperture Left Fin": [(left_fin, 0, bottom), (left_fin, 0, top), (left_fin, -depth, top), (left_fin, -depth, bottom)],
        "Aperture Right Fin": [(right_fin, 0, bottom), (right_fin, 0, top), (right_fin, -depth, top), (right_fin, -depth, bottom)],
    }
    if control in ("screen", "transparent"):
        shades = {"Screen": [(-1, -0.5, 0), (4, -0.5, 0), (4, -0.5, 4), (-1, -0.5, 4)]}
    elif control == "reverse":
        shades = {name: points[::-1] for name, points in shades.items()}
    model["Schedule:Constant"] = {"Opaque shade": {"hourly_value": 1.0 if control == "transparent" else 0.0, "schedule_type_limits_name": "Off or on"}}
    projected = {
        name: {**({"base_surface_name": "South"} if shade_type == "Zone" else {}), "number_of_vertices": len(points), "transmittance_schedule_name": "Opaque shade", "vertices": [
            dict(zip(("vertex_x_coordinate", "vertex_y_coordinate", "vertex_z_coordinate"), point))
            for point in points
        ]}
        for name, points in shades.items()
    }

    def run(name, with_shades):
        folder = output / name
        folder.mkdir()
        path = folder / "concave.epJSON"
        if with_shades and control == "compact":
            geometry = {"Shading:Overhang:Projection": {"Aperture Overhang": {
                "window_or_door_name": "Aperture part 1", "height_above_window_or_door": offset,
                "tilt_angle_from_window_door": 90, "left_extension_from_window_door_width": 0,
                "right_extension_from_window_door_width": 0, "depth_as_fraction_of_window_door_height": depth / (top - bottom),
            }}}
        else:
            geometry = {f"Shading:{shade_type}:Detailed": projected} if with_shades else {}
        path.write_text(json.dumps({**model, **geometry}))
        result = subprocess.run([runtime, "-i", runtime.parent / "Energy+.idd", "-w", weather, "-d", folder, path], capture_output=True, text=True, timeout=45)
        diagnostics = (folder / "eplusout.err").read_text()
        assert result.returncode == 0 and "** Severe  **" not in diagnostics and ("** Warning **" not in diagnostics or (control == "transparent" and diagnostics.count("** Warning **") == 1 and "is always transparent" in diagnostics)), diagnostics
        with sqlite3.connect(folder / "eplusout.sql") as db:
            report = db.execute("""
                SELECT ReportDataDictionary.Name, ReportDataDictionary.KeyValue, Time.Hour, ReportData.Value
                FROM ReportData JOIN ReportDataDictionary USING (ReportDataDictionaryIndex)
                JOIN Time USING (TimeIndex) WHERE Time.Month = 7 AND Time.Day = 15
                AND COALESCE(Time.WarmupFlag, 0) = 0 ORDER BY Time.Hour
            """).fetchall()
        hourly = [(hour, value) for variable, key, hour, value in report if variable == "Zone Mean Air Temperature" and key == "ZONE"]
        assert [hour for hour, _ in hourly] == list(range(1, 25)) and all(math.isfinite(value) for _, value in hourly), hourly
        irradiance = [value for variable, key, _, value in report if variable == "Surface Window Transmitted Solar Radiation Rate" and key.startswith("APERTURE PART ")]
        assert len(irradiance) == 24 * len(triangles) and all(math.isfinite(value) and value >= 0 for value in irradiance), irradiance
        sunlit = [value for variable, key, _, value in report if variable == "Surface Outside Face Sunlit Fraction" and key.startswith("APERTURE PART ")]
        rows = list(csv.reader((folder / "eplusout.eio").read_text(errors="replace").splitlines()))
        header = next(row for row in rows if row and row[0] == "! <HeatTransfer Surface>")
        area = header.index("Area (Gross) {m2}")
        parts = [row for row in rows if len(row) > area and row[0] == "HeatTransfer Surface" and row[1].startswith("APERTURE PART ")]
        assert len(parts) == len(triangles) and all(row[-(3 * len(triangles[0]) + 1)].strip() == str(len(triangles[0])) for row in parts), parts
        measured = sum(float(row[area]) for row in parts)
        assert math.isclose(measured, area_m2, abs_tol=len(triangles) * 0.005), parts
        if with_shades:
            for shade, expected in ({"Aperture Overhang": shades["Aperture Overhang"]} if control == "compact" else shades).items():
                row = next(row for row in rows if row[0] == "Shading Surface" and row[1] == shade.upper())
                assert row[-13].strip() == "4", row
                emitted = [float(value) for value in row[-12:]]
                for axis in range(3):
                    actual = emitted[axis::3]
                    target = [point[axis] for point in expected]
                    assert math.isclose(min(actual), min(target), abs_tol=0.0051), row
                    assert math.isclose(max(actual), max(target), abs_tol=0.0051), row
        (folder / "matched.json").write_text(json.dumps(report))
        breakdown = {term: sum(v for var, key, _, v in report if term in var and key.startswith("APERTURE PART ")) for term in ["Beam Solar", "Diffuse Solar"]}
        angles = {variable: value for variable, _, hour, value in report if variable in {"Site Solar Altitude Angle", "Site Solar Azimuth Angle"} and hour == 12}
        return {"noonSun": angles, "breakdown": breakdown, "triangleCount": len(parts), "hourlyTemperatureValues": len(hourly), "areaM2WithRoundedParts": measured, "solarWh": sum(irradiance), "inputSha256": sha256(path.read_bytes()).hexdigest()}

    unshaded = run("open", False)
    shaded = run("shaded", True)
    def noon(folder, variable, key):
        rows = [value for name, row_key, hour, value in json.loads((output / folder / "matched.json").read_text()) if name == variable and row_key == key and hour == 12]
        assert len(rows) == 1, (folder, variable, key, rows)
        return rows[0]

    beam = "Surface Window Transmitted Beam Solar Radiation Rate"
    fraction = "Surface Outside Face Sunlit Fraction"
    incidence = "Surface Outside Face Beam Solar Incident Angle Cosine Value"
    dni = "Site Direct Solar Radiation Rate per Area"
    assert noon("open", dni, "Environment") > 0 and noon("open", incidence, "APERTURE PART 1") > 0
    for index in range(1, len(triangles) + 1):
        key = f"APERTURE PART {index}"
        open_beam, shaded_beam = noon("open", beam, key), noon("shaded", beam, key)
        assert noon("open", fraction, key) > 0.9 and open_beam > 0
        if control == "transparent":
            assert math.isclose(shaded_beam, open_beam, abs_tol=1e-8)
        elif control in ("screen", "compact", "normal"):
            assert shaded_beam < open_beam * 0.1, (key, open_beam, shaded_beam)
    print("reference comparison", json.dumps({"open": unshaded, "shaded": shaded, "output": str(output), "warningCount": 1 if control == "transparent" else 0, "severeCount": 0}))

