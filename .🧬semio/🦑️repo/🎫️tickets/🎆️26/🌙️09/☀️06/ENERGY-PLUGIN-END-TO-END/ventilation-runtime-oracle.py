"""🌬️ Measure the neutral authored ventilation cases in pinned EnergyPlus on a one-day cube."""
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
runtime = Path(sys.argv[1]).resolve()
weather = Path(sys.argv[2]).resolve()
fixture = json.loads((ticket / "ventilation-authored-fixture.json").read_text())
assert sha256(weather.read_bytes()).hexdigest() == "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f"
version = subprocess.run([runtime, "--version"], check=True, capture_output=True, text=True, timeout=10)
assert re.search(r"^EnergyPlus,\s*Version\s+25\.2\.0(?:-[0-9a-f]{7,40})?\s*$", version.stdout + version.stderr, re.MULTILINE)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
if len(sys.argv) > 3:
    output = Path(sys.argv[3]).resolve()
    if not output.is_relative_to(generated.resolve()):
        raise ValueError("The reference output must stay under the ticket generated directory")
    output.mkdir()
else:
    output = Path(tempfile.mkdtemp(prefix="ventilation-cube-", dir=generated))

surfaces = {
    "Floor": ("Floor", [(0, 0, 0), (0, 3, 0), (3, 3, 0), (3, 0, 0)]),
    "Roof": ("Roof", [(0, 0, 3), (3, 0, 3), (3, 3, 3), (0, 3, 3)]),
    "South": ("Wall", [(0, 0, 0), (3, 0, 0), (3, 0, 3), (0, 0, 3)]),
    "East": ("Wall", [(3, 0, 0), (3, 3, 0), (3, 3, 3), (3, 0, 3)]),
    "North": ("Wall", [(3, 3, 0), (0, 3, 0), (0, 3, 3), (3, 3, 3)]),
    "West": ("Wall", [(0, 3, 0), (0, 0, 0), (0, 0, 3), (0, 3, 3)]),
}
surface_records = {}
for name, (kind, points) in surfaces.items():
    surface_records[name] = {
        "surface_type": kind,
        "construction_name": "Wall assembly",
        "zone_name": "Zone",
        "outside_boundary_condition": "Outdoors",
        "sun_exposure": "NoSun",
        "wind_exposure": "NoWind",
        "vertices": [
            dict(zip(("vertex_x_coordinate", "vertex_y_coordinate", "vertex_z_coordinate"), point))
            for point in points
        ],
    }

schedule = fixture["native"]["schedule"]
entries = [{"field": "Through: 12/31"}, {"field": "For: AllDays"}]
for ending_hour, value in enumerate(schedule, start=1):
    if ending_hour == len(schedule) or value != schedule[ending_hour]:
        entries.extend([{"field": f"Until: {ending_hour:02}:00"}, {"field": value}])

variables = (
    "Schedule Value",
    "Zone Ventilation Mass Flow Rate",
    "Zone Ventilation Fan Electricity Energy",
)
model = {
    "Version": {"Version 1": {"version_identifier": "25.2"}},
    "SimulationControl": {
        "Control": {
            "do_zone_sizing_calculation": "No",
            "do_system_sizing_calculation": "No",
            "do_plant_sizing_calculation": "No",
            "run_simulation_for_sizing_periods": "No",
            "run_simulation_for_weather_file_run_periods": "Yes",
        }
    },
    "Building": {"Ventilation oracle cube": {"terrain": "Suburbs"}},
    "Timestep": {"Steps": {"number_of_timesteps_per_hour": 4}},
    "RunPeriod": {
        "One cold day": {
            "begin_month": 1,
            "begin_day_of_month": 3,
            "end_month": 1,
            "end_day_of_month": 3,
        }
    },
    "GlobalGeometryRules": {
        "Rules": {
            "starting_vertex_position": "UpperLeftCorner",
            "vertex_entry_direction": "Counterclockwise",
            "coordinate_system": "World",
        }
    },
    "Zone": {"Zone": {}},
    "Material": {
        "Wall material": {
            "roughness": "MediumSmooth",
            "thickness": 0.2,
            "conductivity": 0.12,
            "density": 1000,
            "specific_heat": 800,
        }
    },
    "Construction": {"Wall assembly": {"outside_layer": "Wall material"}},
    "BuildingSurface:Detailed": surface_records,
    "ScheduleTypeLimits": {"Off or on": {"lower_limit_value": 0, "upper_limit_value": 1, "numeric_type": "Discrete"}},
    "Schedule:Compact": {"Schedule 7": {"schedule_type_limits_name": "Off or on", "data": entries}},
    "Output:SQLite": {"SQLite": {"option_type": "SimpleAndTabular"}},
    "Output:VariableDictionary": {"Variables": {"key_field": "IDF"}},
    "Output:Variable": {
        f"Variable {index}": {"key_value": "*", "variable_name": name, "reporting_frequency": "Hourly"}
        for index, name in enumerate(variables)
    },
}

def run_engine(arguments, directory):
    result = subprocess.run([runtime, "-i", runtime.parent / "Energy+.idd", *arguments],
                            capture_output=True, text=True, timeout=45)
    (directory / "process.log").write_text(result.stdout + result.stderr)
    if result.returncode:
        diagnostics = directory / "eplusout.err"
        raise AssertionError(diagnostics.read_text() if diagnostics.exists() else result.stderr)

def converter_roundtrip(case, directory, source):
    convert = directory / "roundtrip"
    convert.mkdir()
    run_engine(["--convert-only", "-d", convert, source], convert)
    idf = convert / (source.stem + ".idf")
    run_engine(["--convert-only", "-d", convert, idf], convert)
    roundtrip = json.loads((convert / source.name).read_text())
    actual = roundtrip["ZoneVentilation:DesignFlowRate"][fixture["canonicalName"]]
    for key, value in case["record"].items():
        assert actual[key] == value, (case["id"], key, actual[key], value)

def hourly_data(directory, name, key):
    query = """
    SELECT Time.Hour, ReportData.Value FROM ReportData
    JOIN ReportDataDictionary USING (ReportDataDictionaryIndex)
    JOIN Time USING (TimeIndex)
    WHERE ReportDataDictionary.Name = ? AND ReportDataDictionary.KeyValue = ?
    AND Time.Month = 1 AND Time.Day = 3 AND COALESCE(Time.WarmupFlag, 0) = 0 ORDER BY Time.TimeIndex
    """
    with sqlite3.connect(directory / "eplusout.sql") as db:
        return db.execute(query, (name, key)).fetchall()

case_ids = {"bestest-zero-fan", "nonzero-fan"}
cases = [case for case in fixture["cases"] if case["id"] in case_ids]
assert len(cases) == len(case_ids) and {case["id"] for case in cases} == case_ids
for case in cases:
    root = output / case["id"]
    root.mkdir()
    source = root / "cube.epJSON"
    source.write_text(json.dumps({**model, "ZoneVentilation:DesignFlowRate": {
        fixture["canonicalName"]: case["record"]
    }}, ensure_ascii=False))
    converter_roundtrip(case, root, source)
    run_engine(["-w", weather, "-d", root, source], root)
    actual_schedule = hourly_data(root, variables[0], "SCHEDULE 7")
    flow = hourly_data(root, variables[1], "ZONE")
    energy = hourly_data(root, variables[2], "ZONE")
    hours = list(range(1, 25))
    assert actual_schedule == list(zip(hours, schedule)), actual_schedule
    assert [hour for hour, _ in flow] == hours and [hour for hour, _ in energy] == hours, (flow, energy)
    for hour, mass_flow in flow:
        assert math.isfinite(mass_flow), (case["id"], hour, mass_flow)
        assert (mass_flow > 0 if schedule[hour - 1] else mass_flow == 0), (case["id"], hour, mass_flow)
    for hour, joules in energy:
        assert math.isclose(joules, 3600 * case["powerW"] * schedule[hour - 1], abs_tol=0.1), (case["id"], hour, joules)
    positive = [value for _, value in flow if value > 0]
    print(json.dumps({
        "case": case["id"],
        "sourceSha256": sha256(source.read_bytes()).hexdigest(),
        "hours": len(energy),
        "activeHours": sum(schedule),
        "minimumMassFlowKgS": min(positive),
        "maximumMassFlowKgS": max(positive),
        "fanKwh": sum(joules for _, joules in energy) / 3_600_000,
    }))
