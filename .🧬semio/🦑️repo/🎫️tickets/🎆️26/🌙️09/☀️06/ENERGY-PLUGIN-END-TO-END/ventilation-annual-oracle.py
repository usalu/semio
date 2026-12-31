"""🗓️ Check annual schedule and fan purchases on the pinned independent EnergyPlus enclosure."""
from hashlib import sha256
import json
import math
import re
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
runtime, weather = (Path(arg).resolve() for arg in sys.argv[1:3])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
output = Path(tempfile.mkdtemp(prefix="vent-year-", dir=generated))
reference = output / "ref"
subprocess.run(["repo", "tools", "exec", "--light", "python", "--", str(ticket / "ventilation-runtime-oracle.py"),
                str(runtime), str(weather), str(reference)], timeout=45, check=True)

fixture = json.loads((ticket / "ventilation-authored-fixture.json").read_text())
schedule = fixture["native"]["schedule"]
year = schedule * 365
variables = ("Schedule Value", "Zone Ventilation Mass Flow Rate", "Zone Ventilation Fan Electricity Energy")
days = {"begin_month": 1, "begin_day_of_month": 1, "end_month": 12, "end_day_of_month": 31,
        "use_weather_file_daylight_saving_period": "No"}

def annual_series(db, name, key):
    return [value for (value,) in db.execute("""
        SELECT ReportData.Value FROM ReportData
        JOIN ReportDataDictionary USING (ReportDataDictionaryIndex)
        JOIN Time USING (TimeIndex)
        WHERE ReportDataDictionary.Name = ? AND ReportDataDictionary.KeyValue = ?
        AND COALESCE(Time.WarmupFlag, 0) = 0 ORDER BY Time.TimeIndex
    """, (name, key))]

warning_categories = {}
for mode, digest in [
    ("bestest-zero-fan", "65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96"),
    ("nonzero-fan", "bcf8439da020fbef56750a043ef97402388eb1e29af87dab64ae61d3790a0fed"),
]:
    reference_bytes = (reference / mode / "cube.epJSON").read_bytes()
    assert sha256(reference_bytes).hexdigest() == digest
    authored = next(row for row in fixture["cases"] if row["id"] == mode)
    model = json.loads(reference_bytes)
    model["RunPeriod"] = {"A calendar year": days}
    model["Output:Variable"]["Zone temperature"] = {"key_value": "*", "variable_name": "Zone Mean Air Temperature", "reporting_frequency": "Hourly"}
    current = output / mode
    current.mkdir()
    source = current / "year.epJSON"
    source.write_text(json.dumps(model, ensure_ascii=False))
    run = subprocess.run([runtime, "-i", runtime.parent / "Energy+.idd", "-w", weather, "-d", current, source],
                         capture_output=True, text=True, timeout=45)
    (current / "process.log").write_text(run.stdout + run.stderr)
    diagnostics = (current / "eplusout.err").read_text()
    assert run.returncode == 0 and "** Severe  **" not in diagnostics, diagnostics
    summary = re.search(r"Completed Successfully-- (\d+) Warning; 0 Severe Errors", diagnostics)
    assert summary, diagnostics
    warnings = int(summary.group(1))
    categories = set(re.findall(r"^\s*\*\* Warning \*\* (.*)$", diagnostics, re.MULTILINE))
    expected_categories = {
        "Temperature out of range [-100. to 200.] (PsyPsatFnTemp)",
        "WetBulb not converged after 101 iterations(PsyTwbFnTdbWPb)",
    }
    assert categories <= expected_categories, diagnostics
    warning_categories[mode] = (warnings, categories)
    with sqlite3.connect(current / "eplusout.sql") as db:
        actual_hours = annual_series(db, variables[0], "SCHEDULE 7")
        mass = annual_series(db, variables[1], "ZONE")
        joules = annual_series(db, variables[2], "ZONE")
        temperature = annual_series(db, "Zone Mean Air Temperature", "ZONE")
    assert len(actual_hours) == len(mass) == len(joules) == len(temperature) == 8760
    assert all(map(math.isfinite, temperature)) and all(map(math.isfinite, mass))
    assert actual_hours == year
    assert all(value > 0 if active else value == 0 for value, active in zip(mass, year))
    expected = sum(year) * authored["powerW"] * 3600
    assert all(math.isclose(value, active * authored["powerW"] * 3600, abs_tol=0.1) for value, active in zip(joules, year))
    assert math.isclose(math.fsum(joules), expected, abs_tol=0.5)
    positive = [value for value in mass if value > 0]
    print(json.dumps({"case": mode, "model": sha256(source.read_bytes()).hexdigest(), "hours": len(actual_hours),
                      "activeHours": sum(year), "fanKwh": math.fsum(joules) / 3_600_000,
                      "minimumMassFlowKgS": min(positive), "maximumMassFlowKgS": max(positive),
                      "minimumZoneC": min(temperature), "maximumZoneC": max(temperature), "warnings": warnings, "warningCategories": sorted(categories), "severe": 0}))
assert warning_categories["bestest-zero-fan"] == warning_categories["nonzero-fan"], warning_categories
print("output", output)
