"""🐍️ Zone forced-air unit rules on top of 🐍️hvac-design-oracle.py, stdlib only, run with `python3 -I`.

Writes hvac-zone-unit-cases.json beside itself in the zone_hvac fixture format and checks every earlier case against the new rules.
A unit with a cycling fan (supply air fan operating mode 0) runs fan, coil and outdoor air with one run fraction, and only if that
moves heat the wanted way, with or without a coil. A unit with a continuous fan runs fan and outdoor air for the whole timestep and
only the coil part-loads, between the coil-off and full-load sensible rate. Delivered heat and cooling are the sign split of
coil heat - sensible cooling + run * (fan - outdoor air load)."""

import json
import math
import pathlib

HERE = pathlib.Path(__file__).resolve()
BASE = {"__file__": str(HERE.with_name("🐍️hvac-design-oracle.py")), "__name__": "design_oracle"}
exec(compile(pathlib.Path(BASE["__file__"]).read_text(encoding="utf-8").removesuffix("main()\n"), BASE["__file__"], "exec"), BASE)
FIELDS, RHO, CP, run_fraction = BASE["FIELDS"], BASE["RHO_AIR_REF"], BASE["CP_DRY_AIR"], BASE["run_fraction"]


def consume(heater, coil, out):
    if heater:
        (kind, data), = heater["source"].items()
        key = {"Electric": "electric_heating_w", "Gas": "gas_w", "HeatPump": "compressor_w"}[kind]
        out[key] += coil / data.get("efficiency", data.get("cop"))


def solve(equipment, request):
    (tag, unit), = equipment.items()
    out = dict.fromkeys(FIELDS, 0.0)
    heater, heating_load, cooling_load = unit.get("heater"), request["heating_load_w"], request["cooling_load_w"]
    capacity = heater["capacity_w"] if heater else 0.0
    if tag == "Baseboard":
        fraction = run_fraction(heating_load, capacity)
        out.update(part_load_ratio=fraction, heating_coil_w=fraction * capacity, delivered_heating_w=fraction * capacity)
        consume(heater, fraction * capacity, out)
        return out
    cooler, fan, continuous = unit.get("cooler"), unit["fan"], unit.get("continuous_fan", False)
    total = cooler["capacity_w"] if cooler else 0.0
    sensible = total * cooler["sensible_heat_ratio"] if cooler else 0.0
    fan_w = fan["flow_m3_s"] * fan["pressure_rise_pa"] / fan["total_efficiency"]
    vent = min(unit["outdoor_air_m3_s"], fan["flow_m3_s"]) * RHO * CP * (request["zone_temperature_c"] - request["outdoor_temperature_c"])
    idle = fan_w - vent
    if continuous:
        heating = run_fraction(heating_load - idle, capacity) if heating_load > 0.0 else 0.0
        cooling = run_fraction(cooling_load + idle, sensible) if cooling_load > 0.0 and heating_load <= 0.0 else 0.0
        run = 1.0
    else:
        heating = run_fraction(heating_load, capacity + idle)
        cooling = 0.0 if heating else run_fraction(cooling_load, sensible - idle)
        run = heating + cooling
    net = heating * capacity - cooling * sensible + run * idle
    out.update(delivered_heating_w=max(net, 0.0), delivered_cooling_w=max(-net, 0.0), part_load_ratio=heating + cooling,
               heating_coil_w=heating * capacity, cooling_coil_sensible_w=cooling * sensible, outdoor_air_loss_w=run * vent, fan_w=run * fan_w)
    consume(heater, heating * capacity, out)
    if cooler:
        out["compressor_w"] += cooling * total / cooler["cop"]
    return out


def heater(capacity, kind, key, value):
    return {"capacity_w": capacity, "source": {kind: {key: value}}}


def cooler(capacity, cop, shr):
    return {"capacity_w": capacity, "cop": cop, "sensible_heat_ratio": shr}


GAS = heater(3000.0, "Gas", "efficiency", 0.8)
PUMP = heater(3000.0, "HeatPump", "cop", 3.2)
DX = cooler(4000.0, 3.0, 0.75)


def case(name, heat, cool, outdoor_air, continuous, zone, outdoor, heating_load, cooling_load):
    equipment = {"ForcedAir": {"heater": heat, "cooler": cool, "fan": {"flow_m3_s": 0.2, "pressure_rise_pa": 300.0, "total_efficiency": 0.6},
                               "outdoor_air_m3_s": outdoor_air, "continuous_fan": continuous}}
    request = {"zone_temperature_c": zone, "outdoor_temperature_c": outdoor, "heating_load_w": heating_load, "cooling_load_w": cooling_load}
    return {"name": name, "equipment": equipment, "request": request, "expected": solve(equipment, request)}


CASES = [
    case("cycling ventilator cools with colder outdoor air", None, None, 0.1, False, 26.0, 16.0, 0.0, 600.0),
    case("cycling ventilator heats with warmer outdoor air", None, None, 0.1, False, 20.0, 28.0, 500.0, 0.0),
    case("cycling ventilator stays off under warmer outdoor air", None, None, 0.1, False, 26.0, 30.0, 0.0, 600.0),
    case("cycling unit without load brings no outdoor air", GAS, DX, 0.05, False, 22.0, 5.0, 0.0, 0.0),
    case("continuous unit without load ventilates cold air", GAS, DX, 0.05, True, 22.0, 5.0, 0.0, 0.0),
    case("continuous ventilator without load ventilates warm air", None, None, 0.1, True, 22.0, 30.0, 0.0, 0.0),
    case("continuous unit heats the load and the outdoor air", GAS, DX, 0.05, True, 20.0, -5.0, 800.0, 0.0),
    case("continuous heat pump at capacity still loses to outdoor air", PUMP, DX, 0.2, True, 20.0, -20.0, 500.0, 0.0),
    case("continuous unit keeps the coil off when warm air covers heating", GAS, None, 0.1, True, 20.0, 30.0, 400.0, 0.0),
    case("continuous unit free cools without the compressor", None, DX, 0.1, True, 26.0, 14.0, 0.0, 900.0),
    case("continuous unit tops up cooling with the compressor", None, DX, 0.05, True, 26.0, 18.0, 0.0, 1800.0),
    case("continuous unit cools warm outdoor air and the load", GAS, DX, 0.05, True, 26.0, 32.0, 0.0, 1800.0),
    case("cooling COP below one half is used as stated", None, cooler(4000.0, 0.4, 0.75), 0.0, False, 26.0, 30.0, 0.0, 1500.0),
]


def differs(expected, got):
    return [field for field in FIELDS if not math.isclose(got[field], expected[field], rel_tol=1e-12, abs_tol=1e-9)]


def main():
    HERE.with_name("hvac-zone-unit-cases.json").write_text(json.dumps({"cases": CASES}, indent=1) + "\n", encoding="utf-8")
    for row in CASES:
        out = row["expected"]
        unit = row["equipment"]["ForcedAir"]
        balance = out["heating_coil_w"] - out["cooling_coil_sensible_w"] + out["fan_w"] - out["outdoor_air_loss_w"]
        assert math.isclose(out["delivered_heating_w"] - out["delivered_cooling_w"], balance, abs_tol=1e-9), row["name"]
        assert unit["continuous_fan"] or out["delivered_heating_w"] <= row["request"]["heating_load_w"] + 1e-9, row["name"]
    root = next(parent for parent in HERE.parents if (parent / "✏️s").is_dir())
    fixture = next(root.glob("✏️s/🔌️plugins/*energy/🔨️modules/*simulation/*engine/*zone_hvac/🧪️tests/🧫️fixtures/*.json"))
    existing = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
    changed = [(row["name"], differs(row["expected"], solve(row["equipment"], row["request"]))) for row in existing]
    for row in BASE["CASES"]:
        numbers, design = row["design"]["numbers"], row["design"]
        source = {"Electricity": "Electric", "NaturalGas": "Gas", "HeatPump": "HeatPump"}[design["source"]]
        heat = heater(row["heatingCapacityW"], source, "cop" if source == "HeatPump" else "efficiency", numbers[0])
        if design["tag"] == "Baseboard":
            equipment = {"Baseboard": {"heater": heat}}
        else:
            equipment = {"ForcedAir": {"heater": heat if design["sections"][0] else None,
                                       "cooler": cooler(row["coolingCapacityW"], numbers[1], numbers[2]) if design["sections"][1] else None,
                                       "fan": dict(zip(("flow_m3_s", "pressure_rise_pa", "total_efficiency"), numbers[3:6])), "outdoor_air_m3_s": numbers[6]}}
        changed.append((row["name"], differs(row["expected"], solve(equipment, row["request"]))))
    mismatches = [entry for entry in changed if entry[1]]
    print(f"wrote {len(CASES)} cases; rechecked {len(changed)} earlier cases, {len(mismatches)} changed {mismatches}")
    for row in CASES:
        print(row["name"], {key: round(value, 3) for key, value in row["expected"].items() if value})


main()
