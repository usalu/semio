"""🐍️ Independent oracle of the central single-duct air system, stdlib only, run with `python3 -I`.

Writes the JSON fixture of the kernel's air loop tests. Return, mixed and supply air are balanced as enthalpy
streams relative to 0 °C dry air, and the heat recovery share and damper position are found by bisection rather
than by the closed forms of the implementation. EnergyPlus Engineering Reference: "Setpoint Managers",
"Outdoor Air Controller", "Air-to-Air Sensible and Latent Effectiveness Heat Exchanger", "Fan System Model"."""

import copy
import json
import pathlib

RHO, CP = 1.2, 1006.0
ROOT = pathlib.Path(__file__).resolve().parents[7]
ENGINE = ROOT / "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine"
TARGET = ENGINE / "🌰️kernel/🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json"
BASE = ENGINE / "🌰️kernel/🧾️coverage/🧪️tests/🧫️fixtures/🔣️.json"


def bisect(value, goal):
    low, high = 0.0, 1.0
    rising = value(1.0) > value(0.0)
    for _ in range(100):
        middle = 0.5 * (low + high)
        low, high = (middle, high) if (value(middle) < goal) == rising else (low, middle)
    return 0.5 * (low + high)


def enthalpy(temperature, humidity):
    return CP * temperature + humidity * (2501000.0 + 1860.0 * temperature)


def setpoint(design, manager, inputs):
    low, high = design["minimum_supply_temperature_c"], design["maximum_supply_temperature_c"]
    if manager == "Scheduled":
        return inputs["scheduled_setpoint_c"]
    if isinstance(manager, dict):
        reset = manager["OutdoorAirReset"]
        x0, x1 = reset["low_outdoor_c"], reset["high_outdoor_c"]
        x = min(max(inputs["outdoor_temperature_c"], x0), x1)
        return (reset["low_setpoint_c"] * (x1 - x) + reset["high_setpoint_c"] * (x - x0)) / (x1 - x0)
    warmest = manager == "WarmestZone"
    wanted = []
    for terminal, zone in zip(design["terminals"], inputs["zones"]):
        goal = zone["cooling_setpoint_c" if warmest else "heating_setpoint_c"]
        if goal is None:
            continue
        load = zone["delivered_w"] + zone["conductance_w_k"] * (goal - zone["temperature_c"])
        if (load < 0.0) if warmest else (load > 0.0):
            wanted.append(goal + load / (terminal["supply_flow_m3_s"] * RHO * CP))
    return max(low, min(wanted + [high])) if warmest else min(high, max(wanted + [low]))


def coil(spec, load):
    heat = min(max(load, 0.0), spec["capacity_w"])
    bought = heat / spec["efficiency"]
    gas = spec["source"] == "NaturalGas"
    return heat, 0.0 if gas else bought, bought if gas else 0.0


def central(design, manager, inputs):
    goal = setpoint(design, manager, inputs)
    flows = [t["supply_flow_m3_s"] * z["multiplier"] for t, z in zip(design["terminals"], inputs["zones"])]
    flow = sum(flows)
    bought = {"fan_w": 0.0, "heating_electric_w": 0.0, "heating_gas_w": 0.0, "cooling_electric_w": 0.0}
    out = {"setpoint_c": goal, "supply_temperature_c": 0.0, "mixed_air_temperature_c": 0.0, "outdoor_air_fraction": 0.0,
           "heat_recovery_w": 0.0, "heating_coil_w": 0.0, "cooling_coil_total_w": 0.0, "cooling_coil_sensible_w": 0.0,
           "purchases": bought,
           "zones": [{"zone_id": z["zone_id"], "mass_flow_kg_s": 0.0, "conductance_w_k": 0.0, "source_w": 0.0} for z in inputs["zones"]]}
    if not inputs["available"]:
        return out
    back = sum(f * z["temperature_c"] for f, z in zip(flows, inputs["zones"])) / flow
    wet = sum(f * z["humidity_ratio"] for f, z in zip(flows, inputs["zones"])) / flow
    mass = flow * RHO
    bought["fan_w"] = flow * design["fan_pressure_pa"] / design["fan_efficiency"]
    rise = bought["fan_w"] / (mass * CP)
    target = goal - rise
    least = min(inputs["minimum_outdoor_flow_m3_s"] / flow, 1.0)
    outdoor = inputs["outdoor_temperature_c"]
    effectiveness = (design["heat_recovery_effectiveness"] or 0.0) if least > 0.0 else 0.0

    def mixed(damper, recovery):
        inlet = outdoor + recovery * effectiveness * (back - outdoor)
        return (damper * mass * CP * inlet + (1.0 - damper) * mass * CP * back) / (mass * CP)

    damper, recovery = least, 1.0
    if mixed(least, 1.0) > target and outdoor < back:
        if least > 0.0 and mixed(least, 0.0) <= target:
            recovery = bisect(lambda r: mixed(least, r), target)
        else:
            recovery = 0.0
            economizer = design["economizer"]
            if economizer == "DifferentialDryBulb":
                allowed = True
            elif economizer == "DifferentialEnthalpy":
                allowed = enthalpy(outdoor, inputs["outdoor_humidity_ratio"]) < enthalpy(back, wet)
            else:
                allowed = economizer is not None and outdoor < economizer["FixedDryBulb"]["lockout_c"]
            if allowed:
                if mixed(1.0, 0.0) >= target:
                    damper = 1.0
                elif mixed(least, 0.0) > target:
                    damper = least + (1.0 - least) * bisect(lambda s: mixed(least + (1.0 - least) * s, 0.0), target)
    air = mixed(damper, recovery)
    out["mixed_air_temperature_c"] = air
    out["outdoor_air_fraction"] = damper
    out["heat_recovery_w"] = damper * mass * CP * recovery * effectiveness * (back - outdoor)
    leaving = air
    if design["heating"] and target > air:
        heat, electric, gas = coil(design["heating"], mass * CP * (target - air))
        leaving += heat / (mass * CP)
        out["heating_coil_w"] = heat
        bought["heating_electric_w"], bought["heating_gas_w"] = electric, gas
    elif design["cooling"] and target < air:
        cooling = design["cooling"]
        sensible = min(mass * CP * (air - target), cooling["capacity_w"] * cooling["sensible_heat_ratio"])
        leaving -= sensible / (mass * CP)
        out["cooling_coil_sensible_w"] = sensible
        out["cooling_coil_total_w"] = sensible / cooling["sensible_heat_ratio"]
        bought["cooling_electric_w"] = sensible / cooling["sensible_heat_ratio"] / cooling["cop"]
    out["supply_temperature_c"] = leaving + rise
    for terminal, zone in zip(design["terminals"], out["zones"]):
        zone["mass_flow_kg_s"] = terminal["supply_flow_m3_s"] * RHO
        zone["conductance_w_k"] = zone["mass_flow_kg_s"] * CP
        zone["source_w"] = zone["conductance_w_k"] * out["supply_temperature_c"]
    return out


def zone(identifier, multiplier, temperature, delivered=0.0, conductance=0.0, humidity=0.008):
    return {"zone_id": identifier, "multiplier": multiplier, "temperature_c": temperature, "humidity_ratio": humidity,
            "delivered_w": delivered, "conductance_w_k": conductance, "heating_setpoint_c": 20.0, "cooling_setpoint_c": 26.0}


DESIGN = {
    "id": 90, "air_loop_id": 70, "availability_schedule_id": 1, "setpoint_manager_id": 80,
    "minimum_supply_temperature_c": 13.0, "maximum_supply_temperature_c": 35.0,
    "fan_pressure_pa": 600.0, "fan_efficiency": 0.6,
    "heating": {"source": "NaturalGas", "efficiency": 0.9, "capacity_w": 20000.0},
    "cooling": {"capacity_w": 15000.0, "cop": 3.2, "sensible_heat_ratio": 0.75},
    "economizer": "DifferentialDryBulb", "heat_recovery_effectiveness": 0.7,
    "terminals": [{"zone_id": 1, "supply_flow_m3_s": 0.2, "reheat": {"source": "Electricity", "efficiency": 1.0, "capacity_w": 1500.0}},
                  {"zone_id": 2, "supply_flow_m3_s": 0.3, "reheat": None}],
}


def inputs(outdoor, zones, available=True, scheduled=16.0, least=0.14, humidity=0.004):
    return {"available": available, "outdoor_temperature_c": outdoor, "outdoor_humidity_ratio": humidity,
            "pressure_pa": 101325.0, "scheduled_setpoint_c": scheduled, "minimum_outdoor_flow_m3_s": least, "zones": zones}


def step(name, manager, data, **changes):
    design = {**copy.deepcopy(DESIGN), **changes}
    return {"name": name, "design": design, "manager": manager, "input": data, "expected": central(design, manager, data)}


WARM = [zone(1, 2, 24.0), zone(2, 1, 23.0)]
RESET = {"OutdoorAirReset": {"low_outdoor_c": -10.0, "high_outdoor_c": 20.0, "low_setpoint_c": 30.0, "high_setpoint_c": 14.0}}

STEPS = [
    step("winter heating behind full recovery", "Scheduled", inputs(-10.0, WARM, scheduled=30.0)),
    step("mild day bypasses recovery", "Scheduled", inputs(5.0, WARM, scheduled=21.0)),
    step("economizer modulates", "Scheduled", inputs(8.0, WARM)),
    step("economizer fully open leaves the coil a rest", "Scheduled", inputs(18.0, WARM)),
    step("summer precooling and limited coil", "Scheduled", inputs(34.0, WARM, scheduled=12.0), cooling={"capacity_w": 4000.0, "cop": 3.0, "sensible_heat_ratio": 0.8}),
    step("humid outdoor air keeps the damper shut", "Scheduled", inputs(20.0, WARM, humidity=0.015), economizer="DifferentialEnthalpy"),
    step("lockout keeps the damper shut", "Scheduled", inputs(15.0, WARM), economizer={"FixedDryBulb": {"lockout_c": 12.0}}),
    step("outdoor reset on a recirculating heat pump", RESET, inputs(2.0, WARM, least=0.0), economizer=None, heat_recovery_effectiveness=None,
         heating={"source": "HeatPump", "efficiency": 3.0, "capacity_w": 5000.0}),
    step("warmest zone", "WarmestZone", inputs(30.0, [zone(1, 2, 26.0, -900.0, 80.0), zone(2, 1, 25.0, -100.0, 120.0)])),
    step("warmest zone without cooling demand", "WarmestZone", inputs(10.0, [zone(1, 2, 22.0), zone(2, 1, 21.0)])),
    step("coldest zone", "ColdestZone", inputs(-5.0, [zone(1, 2, 20.0, 1200.0, 90.0), zone(2, 1, 19.0, 0.0, 150.0)])),
    step("off", "Scheduled", inputs(0.0, WARM, available=False)),
]


def reheat(index, supply_temperature, remaining):
    terminal = DESIGN["terminals"][index]
    mass = terminal["supply_flow_m3_s"] * RHO
    heat, electric, gas = coil(terminal["reheat"], remaining) if terminal["reheat"] else (0.0, 0.0, 0.0)
    supply = {"zone_id": terminal["zone_id"], "mass_flow_kg_s": mass, "conductance_w_k": mass * CP, "source_w": mass * CP * supply_temperature}
    return {"terminal": terminal, "supply": supply, "supply_temperature_c": supply_temperature, "remaining_heating_w": remaining,
            "heat_w": heat, "heating_electric_w": electric, "heating_gas_w": gas}


def model():
    base = json.loads(BASE.read_text(encoding="utf-8"))["model"]
    office, store = base["zones"][0], base["zones"][1]
    base["zones"] = [office, store]
    base["air_loops"] = [
        {"id": 70, "name": "Central", "supply_node_id": 1, "return_node_id": 2, "design_supply_air_flow_m3_s": 0.7, "terminal_zone_ids": [1, 2]},
        {"id": 71, "name": "Bare", "supply_node_id": 3, "return_node_id": 4, "design_supply_air_flow_m3_s": 0.1, "terminal_zone_ids": [2]},
    ]
    base["outdoor_air_systems"] = [{"id": 75, "air_loop_id": 70, "min_oa_flow_m3_s": 0.14, "economizer_enabled": True},
                                   {"id": 76, "air_loop_id": 71, "min_oa_flow_m3_s": 0.05, "economizer_enabled": False}]
    base["setpoint_managers"] = [{"id": 80, "name": "Supply", "kind": "Scheduled", "schedule_id": 1},
                                 {"id": 81, "name": "Unused", "kind": "WarmestZone", "schedule_id": None}]
    return base


REFUSALS = [
    ("air_loop_id", 99, "air-design-loop"),
    ("setpoint_manager_id", 99, "air-design-setpoint-manager"),
    ("minimum_supply_temperature_c", 40.0, "air-design-temperature-limits"),
    ("fan_efficiency", 0.0, "air-design-fan"),
    ("cooling", {"capacity_w": 15000.0, "cop": 3.2, "sensible_heat_ratio": 1.2}, "air-design-coil"),
    ("terminals", DESIGN["terminals"][:1], "air-design-terminals"),
    ("terminals", [DESIGN["terminals"][0], {**DESIGN["terminals"][1], "supply_flow_m3_s": 0.4}], "air-design-flow"),
    ("economizer", None, "air-design-economizer"),
    ("heat_recovery_effectiveness", 1.0, "air-design-heat-recovery"),
]

FINDINGS = [
    ("air-loop", "air_loops", "Ignored", ["Bare"]),
    ("outdoor-air-system", "outdoor_air_systems", "Ignored", ["#76"]),
    ("setpoint-manager", "setpoint_managers", "Ignored", ["Unused"]),
    ("air-loop-sensible", "air_loops", "Approximated", ["Central"]),
    ("air-loop-cooling-constant", "air_system_designs", "Approximated", ["Central"]),
    ("air-loop-heat-recovery", "air_system_designs", "Approximated", ["Central"]),
]

FIXTURE = {
    "steps": STEPS,
    "reheats": [reheat(0, 16.0, 700.0), reheat(0, 16.0, 4000.0), reheat(0, 16.0, 0.0), reheat(1, 16.0, 700.0)],
    "model": model(),
    "designs": [DESIGN],
    "refusals": [{"field": f, "value": v, "code": c} for f, v, c in REFUSALS],
    "findings": [{"code": c, "collection": n, "level": l, "entities": e} for c, n, l, e in FINDINGS],
}

TARGET.write_text(json.dumps(FIXTURE, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
for case in STEPS:
    e = case["expected"]
    print(f'{case["name"]}: setpoint {e["setpoint_c"]:.2f} mixed {e["mixed_air_temperature_c"]:.2f} supply {e["supply_temperature_c"]:.2f} '
          f'oa {e["outdoor_air_fraction"]:.3f} recovery {e["heat_recovery_w"]:.0f} heat {e["heating_coil_w"]:.0f} cool {e["cooling_coil_sensible_w"]:.0f}')
