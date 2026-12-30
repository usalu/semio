"""💡 Verify authored hourly lighting against EnergyPlus 25.2 and SQLite."""

import argparse
import json
import math
import re
import sqlite3
import subprocess
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent


def simulate(executable, source, output, label, vector, watts):
    """📆 Check every hour and each daily total for both design environments."""
    schedule = vector["schedule"]
    if len(schedule) != 24 or any(not 0 <= value <= 1 for value in schedule):
        raise ValueError(f"{label}: requires 24 lighting fractions")
    day = "Schedule:Day:Hourly,Lighting day,Lighting fraction," + ",".join(map(str, schedule)) + ";"
    week = "Schedule:Week:Daily,Lighting week," + ",".join(["Lighting day"] * 12) + ";"
    fixture = "\n".join((
        "ScheduleTypeLimits,Lighting fraction,0,1,Continuous;",
        day,
        week,
        "Schedule:Year,Lighting year,Lighting fraction,Lighting week,1,1,12,31;",
        f"Lights,Oracle lighting,ZONE ONE,Lighting year,LightingLevel,{watts},,,0,0.4,0.2,1;",
        "Output:Variable,Oracle lighting,Lights Electricity Rate,Hourly;",
        "Output:Variable,Oracle lighting,Lights Electricity Energy,Hourly;",
        "Output:SQLite,SimpleAndTabular;",
    ))
    output.mkdir()
    idf = output / "case.idf"
    idf.write_text(source + "\n" + fixture, encoding="utf-8")
    result = subprocess.run([executable, "--output-directory", str(output), str(idf)], cwd=output, capture_output=True, text=True)
    err = (output / "eplusout.err").read_text(encoding="utf-8")
    if result.returncode or re.search(r"\*\*\s*(Severe|Fatal)\s*\*\*", err, re.I):
        raise RuntimeError(f"{label}: {result.stderr}\n{err}")
    with sqlite3.connect(output / "eplusout.sql") as db:
        rows = db.execute("""
            SELECT t.EnvironmentPeriodIndex, t.Hour, upper(d.Name), r.Value
            FROM ReportData r
            JOIN ReportDataDictionary d ON d.ReportDataDictionaryIndex = r.ReportDataDictionaryIndex
            JOIN Time t ON t.TimeIndex = r.TimeIndex
            WHERE t.WarmupFlag IS NOT 1 AND t.IntervalType = 1 AND upper(d.KeyValue) = 'ORACLE LIGHTING'
            ORDER BY t.EnvironmentPeriodIndex, t.Hour, d.Name
        """).fetchall()
    environments = sorted({row[0] for row in rows})
    if len(environments) != 2 or len(rows) != 96:
        raise AssertionError(f"{label}: expected two full design days, found {len(rows)} values across {environments}")
    for period in environments:
        readings = {(hour, name): value for owner, hour, name, value in rows if owner == period}
        for hour, fraction in enumerate(schedule, 1):
            for name, scale in (("LIGHTS ELECTRICITY RATE", 1), ("LIGHTS ELECTRICITY ENERGY", 3600)):
                expected = watts * fraction * scale
                if not math.isclose(readings[hour, name], expected, rel_tol=1e-10, abs_tol=1e-7):
                    raise AssertionError(f"{label} hour {hour} {name} differs from {expected}")
        total = sum(readings[hour, "LIGHTS ELECTRICITY ENERGY"] for hour in range(1, 25)) / 3_600_000
        if not math.isclose(total, vector["oneDayKwh"], rel_tol=1e-10):
            raise AssertionError(f"{label}: daily energy was {total} kWh")
    print(f"{label}: 48 hourly rates and energies, {vector['oneDayKwh']} kWh per design day")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--energyplus", type=Path, required=True)
    parser.add_argument("--base-idf", type=Path, required=True)
    args = parser.parse_args()
    executable = str(args.energyplus.resolve(strict=True))
    version = subprocess.run([executable, "--version"], capture_output=True, text=True, check=True)
    if "25.2.0" not in version.stdout + version.stderr:
        raise RuntimeError("EnergyPlus 25.2.0 required")
    source = args.base_idf.read_text(encoding="utf-8")
    if re.search(r"(?im)^\s*(?:Lights|Output:SQLite)\s*,", source):
        raise ValueError("unexpected Lights or SQLite output in base fixture")
    source, changed = re.subn(r"(?ims)^\s*SimulationControl\s*,.*?;", "\nSimulationControl,No,No,No,Yes,No,No,1;", source)
    if changed != 1:
        raise ValueError("expected one SimulationControl")
    vectors = json.loads((HERE / "schedule-lighting-oracle.json").read_text(encoding="utf-8"))
    output = HERE / "🗑️generated" / ("schedule-lighting-" + uuid.uuid4().hex[:12])
    output.mkdir(parents=True)
    for label in ("full", "edited", "hourEdit"):
        simulate(executable, source, output / label, label, vectors[label], vectors["installedWatts"])
    print(f"Generated EnergyPlus reports: {output}")


if __name__ == "__main__":
    main()
