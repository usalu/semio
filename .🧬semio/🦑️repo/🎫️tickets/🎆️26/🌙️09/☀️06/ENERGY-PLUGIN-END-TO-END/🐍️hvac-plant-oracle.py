"""🐍️ Independent hydronic plant oracle, stdlib only, run with `python3 -I`. Writes the kernel's plant fixture.

EnergyPlus Engineering Reference: sequential load distribution; "Boilers" (fuel = load / (nominal efficiency x
efficiency curve)); "Electric Chiller Model Based on Condenser Entering Temperature" and the EIR plant loop heat
pump (available capacity = reference x CapFT; power = available / COP x EIRFT x EIRFPLR x cycling ratio);
"Pumps" (variable speed, full-load power fraction cubic in the flow ratio)."""

import json
import pathlib

RHO_WATER, RHO_AIR, CP_AIR = 998.0, 1.2, 1006.0
ENGINE = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine"
FIXTURE = pathlib.Path(__file__).resolve().parents[7] / ENGINE / "🌰️kernel/💧️hydronic-plant/🧪️tests/🧫️fixtures/🔣️.json"


def cp_water(t):
    return 4217.0 - 1.2 * t + 0.003 * t * t


def poly(c, x):
    return sum(a * x**i for i, a in enumerate(c))


def biquad(c, x, y):
    return c[0] + c[1] * x + c[2] * x**2 + c[3] * y + c[4] * y**2 + c[5] * x * y


def kind(unit):
    ((name, body),) = unit["design"].items()
    return name, body


def source(rating, outdoor):
    return min(max(outdoor, rating["source_temperature_min_c"]), rating["source_temperature_max_c"])


def available(unit, leaving, outdoor):
    name, body = kind(unit)
    if name == "Boiler":
        return body["nominal_capacity_w"]
    rating = body["rating"]
    return max(rating["reference_capacity_w"] * biquad(rating["capacity_curve"], leaving, source(rating, outdoor)), 0.0)


def purchased(unit, load, capacity, leaving, outdoor):
    name, body = kind(unit)
    plr = load / capacity
    if name == "Boiler":
        return load / (body["nominal_efficiency"] * poly(body["efficiency_curve"], max(plr, body["min_part_load_ratio"])))
    r = body["rating"]
    cycling = plr / r["min_part_load_ratio"] if plr < r["min_part_load_ratio"] else 1.0
    eir = biquad(r["eir_temperature_curve"], leaving, source(r, outdoor)) * poly(r["eir_part_load_curve"], max(plr, r["min_unload_ratio"]))
    return capacity / r["reference_cop"] * eir * cycling


def solve(case):
    config, pump, outdoor, load = case["config"], case["pump"], case["outdoor_c"], case["load_w"]
    leaving = config["supply_temperature_c"]
    lift = cp_water(leaving) * abs(leaving - config["return_temperature_c"])
    capacity = min(sum(available(u, leaving, outdoor) for u in case["equipment"]), config["design_flow_kg_s"] * lift)
    remaining, units = min(load, capacity), []
    for unit in case["equipment"]:
        full = available(unit, leaving, outdoor)
        share = min(remaining, full)
        if share > 0.0:
            units.append([share, share / full, purchased(unit, share, full, leaving, outdoor)])
            remaining -= share
    served = sum(u[0] for u in units)
    flow = served / lift
    design = config["design_flow_kg_s"]
    full_power = design / RHO_WATER * pump["head_pa"] / pump["total_efficiency"]
    pump_w = full_power * max(poly(pump["part_load_curve"], flow / design), 0.0) if served > 0.0 else 0.0
    return {"capacity_w": capacity, "served_w": served, "unmet_w": load - served, "mass_flow_kg_s": flow, "pump_w": pump_w, "units": units}


def coil(case):
    flow, pressure, efficiency = case["fan"]
    fan = flow * pressure / efficiency
    request = case["request"]
    vent = case["outdoor_air_m3_s"] * RHO_AIR * CP_AIR * (request["zone_temperature_c"] - request["outdoor_temperature_c"])
    if request["heating_load_w"] > 0.0:
        cap = min(case["heating_capacity_w"], case["heating_available_w"])
        net = cap + fan - vent
        ratio = min(request["heating_load_w"] / net, 1.0) if net > 0.0 else 0.0
        return [ratio * cap, 0.0, ratio * max(net, 0.0), 0.0]
    cap = min(case["cooling_capacity_w"], case["cooling_available_w"])
    net = cap * case["sensible_heat_ratio"] - fan + vent
    ratio = min(request["cooling_load_w"] / net, 1.0) if net > 0.0 else 0.0
    return [0.0, ratio * cap, 0.0, ratio * max(net, 0.0)]


def loop(ident, name, loop_type, supply, ret, flow, ids):
    return {"id": ident, "name": name, "loop_type": loop_type, "supply_temperature_c": supply, "return_temperature_c": ret, "design_flow_kg_s": flow, "equipment_ids": ids}


def boiler(ident, fuel, capacity, efficiency, minimum, curve):
    return {"id": ident, "name": f"Boiler {ident}", "design": {"Boiler": {"fuel": fuel, "nominal_capacity_w": capacity, "nominal_efficiency": efficiency, "min_part_load_ratio": minimum, "efficiency_curve": curve}}}


def compressor(ident, name, capacity, cop, cap_ft, eir_ft, eir_plr, limits):
    rating = {"reference_capacity_w": capacity, "reference_cop": cop, "capacity_curve": cap_ft, "eir_temperature_curve": eir_ft, "eir_part_load_curve": eir_plr,
              "min_part_load_ratio": 0.1, "min_unload_ratio": 0.2, "source_temperature_min_c": limits[0], "source_temperature_max_c": limits[1]}
    return {"id": ident, "name": f"{name} {ident}", "design": {name: {"rating": rating}}}


def pump(loop_id):
    return {"loop_id": loop_id, "head_pa": 179352.0, "total_efficiency": 0.63, "part_load_curve": [0.0, 0.5726, -0.301, 0.7347]}


GAS = boiler(11, "NaturalGas", 30000.0, 0.89, 0.2, [0.83888, 0.34, -0.23, 0.05])
OIL = boiler(12, "OtherFuel", 20000.0, 0.82, 0.0, [1.0, 0.0, 0.0, 0.0])
CHILLER = compressor(21, "Chiller", 40000.0, 3.2,
                     [0.257896, 0.0389016, -0.00021708, 0.0468684, -0.00094284, -0.00034344],
                     [0.933884, -0.058212, 0.00450036, 0.00243, 0.000486, -0.001215],
                     [0.222903, 0.313387, 0.46371], [12.0, 40.0])
PUMP_HEAT = compressor(31, "HeatPump", 25000.0, 3.4,
                       [0.81, -0.0035, 0.0, 0.027, 0.00012, -0.0001],
                       [0.62, 0.0115, 0.00005, -0.019, 0.0005, -0.00025],
                       [0.12, 0.67, 0.21], [-15.0, 18.0])
HEATING = loop(1, "Heating", "Heating", 60.0, 45.0, 1.2, [11, 12])
LOW = loop(2, "Low temperature", "Heating", 45.0, 38.0, 1.5, [31, 11])
COOLING = loop(3, "Cooling", "Cooling", 7.0, 12.0, 2.5, [21])
NARROW = loop(4, "Flow limited", "Heating", 60.0, 55.0, 0.5, [11, 12])


def loop_case(name, config, units, outdoor, load):
    case = {"name": name, "config": config, "pump": pump(config["id"]), "equipment": units, "outdoor_c": outdoor, "load_w": load}
    return {**case, "expected": solve(case)}


def coil_case(name, heating, cooling, outdoor, heat_left, cool_left):
    case = {"name": name, "heating_capacity_w": 5000.0, "cooling_capacity_w": 6000.0, "sensible_heat_ratio": 0.75, "fan": [0.3, 150.0, 0.6], "outdoor_air_m3_s": 0.05,
            "request": {"zone_temperature_c": 21.0, "outdoor_temperature_c": outdoor, "heating_load_w": heating, "cooling_load_w": cooling},
            "heating_available_w": heat_left, "cooling_available_w": cool_left}
    return {**case, "expected": coil(case)}


fixture = {
    "loops": [
        loop_case("boiler part load", HEATING, [GAS, OIL], -5.0, 18000.0),
        loop_case("boiler below minimum part load", HEATING, [GAS, OIL], 8.0, 3000.0),
        loop_case("two boilers in sequence", HEATING, [GAS, OIL], -10.0, 42000.0),
        loop_case("equipment short of load", HEATING, [GAS, OIL], -15.0, 65000.0),
        loop_case("design flow short of load", NARROW, [GAS, OIL], -5.0, 20000.0),
        loop_case("no load", HEATING, [GAS, OIL], 12.0, 0.0),
        loop_case("chiller full load", COOLING, [CHILLER], 35.0, 60000.0),
        loop_case("chiller part load", COOLING, [CHILLER], 29.0, 18000.0),
        loop_case("chiller false loading", COOLING, [CHILLER], 24.0, 6000.0),
        loop_case("chiller cycling", COOLING, [CHILLER], 5.0, 2000.0),
        loop_case("heat pump with boiler backup", LOW, [PUMP_HEAT, GAS], -7.0, 35000.0),
        loop_case("heat pump below source limit", LOW, [PUMP_HEAT, GAS], -25.0, 9000.0),
    ],
    "coils": [
        coil_case("heating from loop", 2500.0, 0.0, -5.0, 100000.0, None),
        coil_case("heating loop exhausted in part", 4000.0, 0.0, -5.0, 1500.0, None),
        coil_case("cooling from loop", 0.0, 2000.0, 30.0, None, 100000.0),
        coil_case("cooling loop exhausted in part", 0.0, 5000.0, 30.0, None, 2400.0),
    ],
    "findings": {
        "loops": [HEATING, loop(5, "Tower", "Condenser", 30.0, 35.0, 1.0, []), loop(6, "Empty", "Cooling", 7.0, 12.0, 1.0, [])],
        "equipment": [GAS, OIL, CHILLER],
        "pumps": [pump(1), pump(6)],
        "connections": [{"equipment_id": 99, "heating_loop_id": 1, "cooling_loop_id": None}],
        "expected": [["plant-loop-simplified", ["Heating"]], ["plant-loop-condenser", ["Tower"]], ["plant-loop-inoperable", ["Empty"]], ["plant-equipment-unused", ["Chiller 21"]], ["plant-connection-invalid", ["#99"]]],
    },
}
FIXTURE.write_text(json.dumps(fixture, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
for case in fixture["loops"]:
    e = case["expected"]
    print(case["name"], round(e["served_w"]), round(e["unmet_w"]), round(e["pump_w"], 1), [[round(u[0]), round(u[1], 3), round(u[2])] for u in e["units"]])
for case in fixture["coils"]:
    print(case["name"], [round(v, 1) for v in case["expected"]])
