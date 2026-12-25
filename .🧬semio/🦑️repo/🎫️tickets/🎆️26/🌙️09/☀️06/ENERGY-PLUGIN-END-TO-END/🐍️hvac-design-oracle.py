"""🐍️ Independent zone equipment oracle: a steady sensible-heat balance on the unit, stdlib only, run with `python3 -I`.

Writes hvac-design-cases.json beside itself and checks the existing zone_hvac fixture against the same balance.
Shared conventions: RHO_AIR_REF and CP_DRY_AIR of ⚖️units; all fan power heats the air stream; fan, coils and outdoor air
cycle together with one run fraction and no part-load penalty; constant efficiency and COP; sensible heat only;
heating is served before cooling. A unit runs in a mode only if running it moves heat the wanted way."""

import json
import math
import pathlib

RHO_AIR_REF, CP_DRY_AIR = 1.2, 1006.0
FIELDS = ("delivered_heating_w", "delivered_cooling_w", "part_load_ratio", "heating_coil_w", "cooling_coil_sensible_w",
          "outdoor_air_loss_w", "fan_w", "electric_heating_w", "compressor_w", "gas_w")
CARRIER = {"Electricity": "electric_heating_w", "NaturalGas": "gas_w", "HeatPump": "compressor_w"}


def run_fraction(load, net):
    return min(load / net, 1.0) if load > 0.0 and net > 0.0 else 0.0


def solve(design, heating_capacity, cooling_capacity, request):
    efficiency, cop, shr, flow, pressure, fan_efficiency, outdoor_air = design["numbers"]
    out = dict.fromkeys(FIELDS, 0.0)
    heating, cooling = design["sections"]
    heating_load, cooling_load = request["heating_load_w"], request["cooling_load_w"]
    if design["tag"] == "Baseboard":
        fraction = run_fraction(heating_load, heating_capacity)
        out["part_load_ratio"] = fraction
        out["delivered_heating_w"] = out["heating_coil_w"] = fraction * heating_capacity
        out[CARRIER[design["source"]]] = out["heating_coil_w"] / efficiency
        return out
    fan = flow * pressure / fan_efficiency
    vent = outdoor_air * RHO_AIR_REF * CP_DRY_AIR * (request["zone_temperature_c"] - request["outdoor_temperature_c"])
    coil = heating_capacity if heating else 0.0
    total = cooling_capacity if cooling else 0.0
    warm = coil + fan - vent
    cold = total * shr - fan + vent
    if fraction := run_fraction(heating_load, warm):
        out.update(delivered_heating_w=fraction * warm, heating_coil_w=fraction * coil)
        if heating:
            out[CARRIER[design["source"]]] = fraction * coil / efficiency
    elif fraction := run_fraction(cooling_load, cold):
        out.update(delivered_cooling_w=fraction * cold, cooling_coil_sensible_w=fraction * total * shr)
        if cooling:
            out["compressor_w"] = fraction * total / cop
    out.update(part_load_ratio=fraction, fan_w=fraction * fan, outdoor_air_loss_w=fraction * vent)
    return out


def case(name, tag, source, sections, numbers, heating_capacity, cooling_capacity, zone, outdoor, heating_load, cooling_load):
    design = {"tag": tag, "source": source, "sections": sections, "numbers": numbers}
    request = {"zone_temperature_c": zone, "outdoor_temperature_c": outdoor, "heating_load_w": heating_load, "cooling_load_w": cooling_load}
    return {"name": name, "design": design, "heatingCapacityW": heating_capacity, "coolingCapacityW": cooling_capacity,
            "request": request, "expected": solve(design, heating_capacity, cooling_capacity, request)}


def baseboard(name, source, efficiency, capacity, zone, outdoor, load):
    return case(name, "Baseboard", source, [False, False], [efficiency] + [0.0] * 6, capacity, 0.0, zone, outdoor, load, 0.0)


FAN_COIL = [0.9, 3.5, 0.75, 0.25, 150.0, 0.5, 0.0]
PTAC = [1.0, 3.0, 0.7, 0.2, 300.0, 0.6, 0.03]
PUMP = [3.2, 3.4, 0.75, 0.3, 250.0, 0.6, 0.04]
VENTILATOR = [0.0, 0.0, 0.0, 0.1, 200.0, 0.5, 0.1]

CASES = [
    baseboard("electric baseboard", "Electricity", 0.97, 2000.0, 18.0, -5.0, 1200.0),
    baseboard("gas baseboard at capacity", "NaturalGas", 0.8, 2500.0, 17.0, -12.0, 4000.0),
    case("gas unit heater", "ForcedAir", "NaturalGas", [True, False], [0.8, 0.0, 0.0, 0.4, 250.0, 0.55, 0.0], 8000.0, 0.0, 19.0, 0.0, 3000.0, 0.0),
    case("fan coil heating", "ForcedAir", "NaturalGas", [True, True], FAN_COIL, 3000.0, 3500.0, 21.0, -2.0, 1800.0, 0.0),
    case("fan coil cooling", "ForcedAir", "NaturalGas", [True, True], FAN_COIL, 3000.0, 3500.0, 25.0, 31.0, 0.0, 1500.0),
    case("packaged terminal air conditioner", "ForcedAir", "Electricity", [True, True], PTAC, 2500.0, 3000.0, 26.0, 33.0, 0.0, 1600.0),
    case("heat pump heating", "ForcedAir", "HeatPump", [True, True], PUMP, 4000.0, 4500.0, 20.0, -5.0, 2200.0, 0.0),
    case("heat pump cooling", "ForcedAir", "HeatPump", [True, True], PUMP, 4000.0, 4500.0, 26.0, 30.0, 0.0, 2400.0),
    case("ventilator free cooling", "ForcedAir", "Electricity", [False, False], VENTILATOR, 0.0, 0.0, 26.0, 16.0, 0.0, 600.0),
    case("ventilator cannot heat from cold outdoor air", "ForcedAir", "Electricity", [False, False], VENTILATOR, 0.0, 0.0, 20.0, -5.0, 800.0, 0.0),
]


def converted(equipment):
    (tag, unit), = equipment.items()
    heater = unit.get("heater")
    (kind, data), = heater["source"].items() if heater else (("Electric", {}),)
    source = {"Electric": "Electricity", "Gas": "NaturalGas", "HeatPump": "HeatPump"}[kind]
    efficiency = data.get("efficiency", data.get("cop", 0.0))
    cooler = unit.get("cooler")
    if tag == "Baseboard":
        numbers = [efficiency] + [0.0] * 6
    else:
        fan = unit["fan"]
        numbers = [efficiency, cooler["cop"] if cooler else 0.0, cooler["sensible_heat_ratio"] if cooler else 0.0,
                   fan["flow_m3_s"], fan["pressure_rise_pa"], fan["total_efficiency"], unit["outdoor_air_m3_s"]]
    sections = [tag == "ForcedAir" and heater is not None, cooler is not None]
    return ({"tag": tag, "source": source, "sections": sections, "numbers": numbers},
            heater["capacity_w"] if heater else 0.0, cooler["capacity_w"] if cooler else 0.0)


def main():
    here = pathlib.Path(__file__).resolve()
    (here.parent / "hvac-design-cases.json").write_text(json.dumps({"cases": CASES}, indent=1) + "\n", encoding="utf-8")
    root = next(parent for parent in here.parents if (parent / "✏️s").is_dir())
    fixture = next(root.glob("✏️s/🔌️plugins/*energy/🔨️modules/*simulation/*engine/*zone_hvac/🧪️tests/🧫️fixtures/*.json"))
    mismatches = 0
    existing = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
    for row in existing:
        got = solve(*converted(row["equipment"]), row["request"])
        for field in FIELDS:
            if not math.isclose(got[field], row["expected"][field], rel_tol=1e-12, abs_tol=1e-9):
                mismatches += 1
                print(f"MISMATCH {row['name']}.{field}: fixture {row['expected'][field]} oracle {got[field]}")
    print(f"wrote {len(CASES)} cases; checked {len(existing)} existing cases, {mismatches} mismatches")
    for row in CASES:
        print(row["name"], {key: round(value, 2) for key, value in row["expected"].items() if value})


main()
