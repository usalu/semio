"""🔬 Run an independent EnergyPlus 25.2 central-air component balance fixture."""

import argparse
import json
import math
import re
import sqlite3
import subprocess
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRAGMENT = HERE / "central-air-ep252.idfpart"
TEMPERATURE_LIMITS = "ScheduleTypeLimits,Central Supply Temperature Limits,12,36,Continuous,Temperature;"


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def load_rows(database):
    query = """
        SELECT t.TimeIndex, upper(d.KeyValue), upper(d.Name), r.Value
        FROM ReportData r
        JOIN ReportDataDictionary d ON d.ReportDataDictionaryIndex = r.ReportDataDictionaryIndex
        JOIN Time t ON t.TimeIndex = r.TimeIndex
        WHERE t.WarmupFlag = 0 AND t.IntervalType = -1
    """
    rows = {}
    with sqlite3.connect(database) as db:
        for index, key, name, value in db.execute(query):
            row = rows.setdefault(index, {})
            identity = (key, name)
            require(identity not in row, f"duplicate series at {index}: {identity}")
            row[identity] = value
    require(rows, "no non-warmup detailed HVAC samples")
    return rows


def value(row, key, name):
    identity = (key.upper(), name.upper())
    require(identity in row, f"missing detailed series {identity}")
    answer = row[identity]
    require(isinstance(answer, (int, float)) and math.isfinite(answer), f"nonfinite detailed series {identity}")
    return answer


def near(actual, expected, absolute, relative, label):
    tolerance = max(absolute, relative * max(abs(actual), abs(expected)))
    require(abs(actual - expected) <= tolerance, f"{label}: {actual} vs {expected}, tolerance {tolerance}")


def check_on(rows, draw_through=False):
    active = 0
    heated = 0
    for row in rows.values():
        power = value(row, "Central Fan", "Fan Electricity Rate")
        heat = value(row, "Central Heater", "Heating Coil Heating Rate")
        electric = value(row, "Central Heater", "Heating Coil Electricity Rate")
        flow = value(row, "Central Supply Inlet", "System Node Mass Flow Rate")
        volume = value(row, "Central Supply Inlet", "System Node Standard Density Volume Flow Rate")
        if flow < 0.01:
            continue
        active += 1
        for node in ("Central Fan Outlet", "Central Coil Outlet", "Central Zone Inlet"):
            near(value(row, node, "System Node Mass Flow Rate"), flow, 0.0001, 0.01, "mass continuity")
        near(volume, 0.5, 0.001, 0.01, "design standard volumetric flow")
        near(power, volume * 300 / 0.6, 2.0, 0.02, "fan electrical power")
        supply_in = value(row, "Central Supply Inlet", "System Node Enthalpy")
        fan_out = value(row, "Central Fan Outlet", "System Node Enthalpy")
        coil_out = value(row, "Central Coil Outlet", "System Node Enthalpy")
        fan_in, coil_in = (coil_out, supply_in) if draw_through else (supply_in, fan_out)
        near(flow * (fan_out - fan_in), power, 3.0, 0.03, "all fan power into airstream")
        near(flow * (coil_out - coil_in), heat, 5.0, 0.03, "coil air enthalpy balance")
        near(electric, heat, 5.0, 0.01, "unity efficiency coil")
        require(-1.0 <= heat <= 100001.0, f"coil outside capacity: {heat}")
        if heat > 10.0 and heat < 99900.0:
            heated += 1
            setpoint = value(row, "Central Coil Outlet", "System Node Setpoint Temperature")
            outlet = value(row, "Central Coil Outlet", "System Node Temperature")
            near(outlet, setpoint, 0.1, 0.0, "unsaturated coil setpoint tracking")
            if draw_through:
                supply_setpoint = value(row, "Central Fan Outlet", "System Node Setpoint Temperature")
                supply_outlet = value(row, "Central Fan Outlet", "System Node Temperature")
                near(supply_setpoint, 32.0, 0.01, 0.0, "scheduled supply setpoint")
                near(setpoint, supply_setpoint - (supply_outlet - outlet), 0.1, 0.0, "fan heat adjustment")
                near(supply_outlet, supply_setpoint, 0.1, 0.0, "draw-through supply setpoint tracking")
            else:
                near(setpoint, 32.0, 0.01, 0.0, "scheduled setpoint")
    require(active > 0, "no active flow: loop may be disconnected or unavailable")
    require(heated > 0, "no unsaturated heating sample")
    return active, heated


def check_off(rows):
    for row in rows.values():
        for key, name in (("Central Fan", "Fan Electricity Rate"), ("Central Heater", "Heating Coil Heating Rate"), ("Central Heater", "Heating Coil Electricity Rate"), ("Central Zone Inlet", "System Node Mass Flow Rate")):
            near(value(row, key, name), 0.0, 0.01, 0.0, "off " + name)


def inputs(source, fragment):
    """🧩 Assemble the paired inputs from the owned design-day fixture."""
    require(re.search(r"(?im)^\s*Version\s*,\s*25\.2\s*;", source), "base must be EnergyPlus 25.2")
    require(re.search(r"(?im)^\s*Zone\s*,\s*ZONE ONE\s*,", source), "expected authorized zone missing")
    require(not re.search(r"(?im)^\s*(?:AirLoopHVAC|ZoneHVAC:EquipmentConnections|Output:SQLite)\s*,", source), "base already contains incompatible objects")
    source, count = re.subn(r"(?ims)^\s*SimulationControl\s*,.*?;", "\nSimulationControl,No,No,No,Yes,No,No,1;", source)
    require(count == 1, "expected exactly one SimulationControl")
    require(fragment.count("@RUN@") == 1, "invalid run switch placeholder")
    return {label: source + "\n" + fragment.replace("@RUN@", switch) for label, switch in (("on", "1"), ("off", "0"))}


def fan_after_coil(fragment):
    """🌬️ Move the fan downstream and compensate for its temperature rise."""
    for before, after in (
        ("SetpointManager:Scheduled,Central Supply Setpoint,Temperature,Central Supply Temperature,Central Coil Outlet;",
         "SetpointManager:Scheduled,Central Supply Setpoint,Temperature,Central Supply Temperature,Central Fan Outlet;\n"
         "SetpointManager:MixedAir,Central Fan Heat Adjustment,Temperature,Central Fan Outlet,Central Coil Outlet,Central Fan Outlet,Central Coil Outlet;"),
        ("Central Demand Inlet,Central Coil Outlet,1.0;", "Central Demand Inlet,Central Fan Outlet,1.0;"),
        ("Branch,Central Main Branch,,Fan:ConstantVolume,Central Fan,Central Supply Inlet,Central Fan Outlet,Coil:Heating:Electric,Central Heater,Central Fan Outlet,Central Coil Outlet;",
         "Branch,Central Main Branch,,Coil:Heating:Electric,Central Heater,Central Supply Inlet,Central Coil Outlet,Fan:ConstantVolume,Central Fan,Central Coil Outlet,Central Fan Outlet;"),
        ("0.6,300,0.5,0.9,1.0,Central Supply Inlet,Central Fan Outlet;", "0.6,300,0.5,0.9,1.0,Central Coil Outlet,Central Fan Outlet;"),
        ("1.0,100000,Central Fan Outlet,Central Coil Outlet,Central Coil Outlet;", "1.0,100000,Central Supply Inlet,Central Coil Outlet,Central Coil Outlet;"),
    ):
        require(fragment.count(before) == 1, f"unexpected input object: {before}")
        fragment = fragment.replace(before, after)
    return fragment + "\nOutput:Variable,Central Fan Outlet,System Node Setpoint Temperature,Detailed;\n"


def change_atmosphere(source, elevation, pressure):
    """🏔️ Change only the owned fixture's site elevation and design weather pressure."""
    source, elevations = re.subn(r"(?m)^([ \t]*)1829\.00(;[ \t]*!- Elevation \{m\})", rf"\g<1>{elevation}\2", source)
    source, pressures = re.subn(r"(?m)^([ \t]*)81198\.(,[ \t]*!- Barometric Pressure \{Pa\})", rf"\g<1>{pressure}\2", source)
    require(elevations == 1 and pressures == 2, "unexpected site or design day pressure fields")
    return source


def check_standard_density(rows, elevation, design_pressure):
    """⚖️ Check airflow against standard site density while checking weather pressure separately."""
    standard_pressure = 101325 * (1 - 2.25577e-5 * elevation) ** 5.2559
    observed_densities = []
    for row in rows.values():
        flow = value(row, "Central Supply Inlet", "System Node Mass Flow Rate")
        if flow < 0.01:
            continue
        volume = value(row, "Central Supply Inlet", "System Node Standard Density Volume Flow Rate")
        pressure = value(row, "Central Supply Inlet", "System Node Pressure")
        near(pressure, design_pressure, 0.01, 0.0, "design weather pressure")
        density = flow / volume
        near(density, standard_pressure / (287.055 * 293.15), 0.0003, 0.0, "site standard density")
        observed_densities.append(density)
    require(observed_densities, "no active samples for the air-density comparison")
    require(max(observed_densities) - min(observed_densities) < 1e-10, "standard density changed during one run")
    return observed_densities[0], standard_pressure


def bounded_setpoint(fragment):
    """🌡️ Attach the model's in-range temperature bounds to the referenced schedule."""
    schedule = "Schedule:Constant,Central Supply Temperature,Central Any Number,32;"
    require(fragment.count(schedule) == 1, "unexpected supply setpoint schedule")
    return fragment.replace(schedule, TEMPERATURE_LIMITS + "\n"
        "Schedule:Constant,Central Supply Temperature,Central Supply Temperature Limits,32;")


def check_converted_bounds(executable, idf):
    """🔗 Confirm the real converter retains the bounds and the setpoint reference."""
    folder = idf.parent / "conversion"
    folder.mkdir()
    result = subprocess.run([str(executable), "--convert-only", "--output-directory", str(folder), str(idf)], cwd=folder, capture_output=True, text=True)
    require(result.returncode == 0, f"bounded fixture conversion failed: {result.stderr}")
    model = json.loads((folder / "case.epJSON").read_text(encoding="utf-8"))
    manager = model["SetpointManager:Scheduled"]["Central Supply Setpoint"]
    schedule = model["Schedule:Constant"][manager["schedule_name"]]
    limits = model["ScheduleTypeLimits"][schedule["schedule_type_limits_name"]]
    require(schedule["hourly_value"] == 32, "converted supply setpoint changed")
    require(limits["lower_limit_value"] == 12 and limits["upper_limit_value"] == 36, "converted supply bounds changed")
    require(limits["numeric_type"] == "Continuous" and limits["unit_type"] == "Temperature", "converted supply limits lost their type")


def check_out_of_bounds(executable, source, output):
    """📛 Require the simulator to refuse a constant outside the authored limits."""
    require(source.count(TEMPERATURE_LIMITS) == 1, "expected exactly one bounded setpoint schedule")
    output.mkdir()
    idf = output / "case.idf"
    idf.write_text(source.replace(TEMPERATURE_LIMITS, TEMPERATURE_LIMITS.replace(",36,", ",30,")), encoding="utf-8")
    run = subprocess.run([str(executable), "--output-directory", str(output), str(idf)], cwd=output, capture_output=True, text=True)
    error = (output / "eplusout.err").read_text(encoding="utf-8")
    require(run.returncode != 0 and "ProcessScheduleInput: Schedule = CENTRAL SUPPLY TEMPERATURE" in error
        and "schedule contains values that are < 12 and/or > 30" in error, f"out-of-range setpoint not refused as expected: {error}")
    print("Out-of-range setpoint refused: 32 °C exceeds the authored 30 °C maximum")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--energyplus", type=Path, required=True)
    parser.add_argument("--base-idf", type=Path, required=True)
    parser.add_argument("--draw-through", action="store_true")
    parser.add_argument("--density-matrix", action="store_true")
    parser.add_argument("--bounded-setpoint", action="store_true")
    args = parser.parse_args()
    executable = args.energyplus.resolve(strict=True)
    version = subprocess.run([str(executable), "--version"], capture_output=True, text=True, check=True)
    require("25.2.0" in version.stdout + version.stderr, "EnergyPlus 25.2.0 required")
    fragment = FRAGMENT.read_text(encoding="utf-8")
    source = args.base_idf.read_text(encoding="utf-8")
    if args.draw_through:
        fragment = fan_after_coil(fragment)
    if args.bounded_setpoint:
        fragment = bounded_setpoint(fragment)
    cases = inputs(source, fragment)
    atmospheres = {"on": (1829, 81198)}
    if args.density_matrix:
        atmospheres.update({"lower-site": (1550, 81198), "weather-pressure": (1829, 84000)})
        for label in ("lower-site", "weather-pressure"):
            cases[label] = inputs(change_atmosphere(source, *atmospheres[label]), fragment)["on"]
    output = HERE / "🗑️generated" / ("central-air-ep252-" + uuid.uuid4().hex[:12])
    output.mkdir(parents=True, exist_ok=False)
    densities = {}
    for label, case in cases.items():
        folder = output / label
        folder.mkdir()
        idf = folder / "case.idf"
        idf.write_text(case, encoding="utf-8")
        run = subprocess.run([str(executable), "--output-directory", str(folder), str(idf)], cwd=folder, capture_output=True, text=True)
        errors = (folder / "eplusout.err").read_text(encoding="utf-8", errors="replace") if (folder / "eplusout.err").exists() else ""
        require(run.returncode == 0 and not re.search(r"\*\*\s*(?:Severe|Fatal)\s*\*\*", errors, re.I), f"{label} EnergyPlus failed: {folder}\n{run.stderr}\n{errors}")
        database = folder / "eplusout.sql"
        require(database.is_file(), f"missing SQLite output: {folder}")
        rows = load_rows(database)
        if label == "off":
            check_off(rows)
            print(f"off: {len(rows)} samples")
        else:
            active, heated = check_on(rows, args.draw_through)
            densities[label] = check_standard_density(rows, *atmospheres[label])
            print(f"{label}: {active} flowing samples, {heated} unsaturated heating samples, {densities[label][0]:.12f} kg/m³")
        if args.bounded_setpoint and label == "on":
            check_converted_bounds(executable, idf)
            print("Converted bounds preserved: 12–36 °C, scheduled supply setpoint 32 °C")
    if args.density_matrix:
        base_density, base_pressure = densities["on"]
        lower_density, lower_pressure = densities["lower-site"]
        near(densities["weather-pressure"][0], base_density, 1e-10, 0.0, "weather pressure must not change standard density")
        near(lower_density / base_density, lower_pressure / base_pressure, 1e-10, 0.0, "elevation must change standard density")
    if args.bounded_setpoint:
        check_out_of_bounds(executable, cases["on"], output / "out-of-range")
    print(f"EnergyPlus fixture passed; generated evidence: {output}")


if __name__ == "__main__":
    main()
