"""Independent implementation of the hot water, plant and zone unit admission rules (hvac-schema-steps.md 2.1-2.3).

Writes the fixture read by the model crate's `hvac-references` tests. Run: python3 -I <this file> from the repo root.
"""

import copy
import json
import math
import pathlib

FIXTURE = pathlib.Path("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model/🔗️hvac-references/🧪️tests/🧫️fixtures/🔣️.json")


def finite(*values):
    return all(math.isfinite(v) for v in values)


def curve(values):
    return finite(*values) and any(values)


def zone_design(value):
    (kind, body), = value["design"].items()
    efficiency = body["efficiency"]
    possible = efficiency >= 1 if body["source"] == "HeatPump" else 0 < efficiency <= 1
    if kind == "Baseboard":
        admissible = possible and body["source"] != "HeatPump"
    else:
        heating = possible if body["heating"] else body["source"] == "Electricity" and efficiency == 0
        cooling = body["cooling_cop"] > 0 and 0 < body["sensible_heat_ratio"] <= 1 if body["cooling"] else body["cooling_cop"] == 0 == body["sensible_heat_ratio"]
        flow = body["fan_flow_m3_s"]
        air = flow > 0 and 0 < body["fan_efficiency"] <= 1 and 0 <= body["outdoor_air_m3_s"] <= flow and body["fan_pressure_pa"] >= 0
        admissible = heating and cooling and air
    if not admissible:
        return "zone-equipment-design"
    fits = "Baseboard" if value["equipmentType"] in ("Baseboard", "Radiant", "Erv") else "ForcedAir"
    return None if kind == fits else "zone-equipment-design-label"


def shw(v):
    if not v["storage_volume_m3"] > 0:
        return "shw-volume"
    if v["ua_w_per_k"] < 0:
        return "shw-loss-coefficient"
    if v["source"] == "HeatPump":
        if v["efficiency"] < 1:
            return "shw-cop"
    elif not 0 < v["efficiency"] <= 1:
        return "shw-efficiency"
    if not v["heater_capacity_w"] > 0:
        return "shw-capacity"
    if not 0 < v["setpoint_c"] < 100:
        return "shw-setpoint"
    if not 0 <= v["mains_temperature_c"] < v["setpoint_c"]:
        return "shw-mains-temperature"
    return "shw-peak-draw" if v["peak_draw_l_s"] < 0 else None


def plant_equipment(v):
    (kind, body), = v["design"].items()
    if kind == "Boiler":
        ok = body["nominal_capacity_w"] > 0 and 0 < body["nominal_efficiency"] <= 1.1 and 0 <= body["min_part_load_ratio"] <= 1 and curve(body["efficiency_curve"])
    else:
        r = body["rating"]
        ok = (r["reference_capacity_w"] > 0 and r["reference_cop"] > 0 and 0 <= r["min_part_load_ratio"] <= r["min_unload_ratio"] <= 1
              and r["source_temperature_min_c"] < r["source_temperature_max_c"]
              and all(curve(r[k]) for k in ("capacity_curve", "eir_temperature_curve", "eir_part_load_curve")))
    return None if ok else "plant-equipment-design"


CONTEXT = {
    "plantLoops": [
        {"id": 60, "name": "Hot water", "loop_type": "Heating", "supply_temperature_c": 55, "return_temperature_c": 45, "design_flow_kg_s": 2, "equipment_ids": [61]},
        {"id": 62, "name": "Chilled water", "loop_type": "Cooling", "supply_temperature_c": 7, "return_temperature_c": 12, "design_flow_kg_s": 2, "equipment_ids": []},
    ],
    "zoneEquipment": [{"id": 31, "zone_id": 1, "equipment_type": "FanCoil", "priority": 1, "heating_capacity_w": 2000, "cooling_capacity_w": 2000,
                       "design": {"ForcedAir": {"heating": True, "source": "Electricity", "efficiency": 1, "cooling": False, "cooling_cop": 0, "sensible_heat_ratio": 0,
                                                "fan_flow_m3_s": 0.1, "fan_pressure_pa": 100, "fan_efficiency": 0.5, "outdoor_air_m3_s": 0, "continuous_fan": False}}}],
    "plantEquipment": [],
}


def loop_pump(v):
    if v["loop_id"] not in [l["id"] for l in CONTEXT["plantLoops"]]:
        return "loop-pump-loop"
    return None if v["head_pa"] > 0 and 0.1 <= v["total_efficiency"] <= 1 and curve(v["part_load_curve"]) else "loop-pump-design"


def plant_connection(v):
    if v["equipment_id"] not in [u["id"] for u in CONTEXT["zoneEquipment"]]:
        return "plant-connection-unit"
    if v["heating_loop_id"] is None and v["cooling_loop_id"] is None:
        return "plant-connection-empty"
    kinds = {l["id"]: l["loop_type"] for l in CONTEXT["plantLoops"]}
    for key, kind in (("heating_loop_id", "Heating"), ("cooling_loop_id", "Cooling")):
        if v[key] is not None and kinds.get(v[key]) != kind:
            return "plant-connection-loop"
    return None


def plant_loop(v):
    if not v["design_flow_kg_s"] > 0:
        return "plant-loop-flow"
    delta = v["supply_temperature_c"] - v["return_temperature_c"]
    ordered = {"Heating": delta > 0, "Cooling": delta < 0, "Condenser": True}[v["loop_type"]]
    return None if ordered else "plant-loop-temperatures"


CHECKS = {"zone-design": zone_design, "shw": shw, "plant-equipment": plant_equipment, "loop-pump": loop_pump, "plant-connection": plant_connection, "plant-loop": plant_loop}
CASES = []


def case(check, name, base, **changes):
    value = copy.deepcopy(base)
    for path, replacement in changes.items():
        target = value
        *parents, leaf = path.split("__")
        for parent in parents:
            target = target[parent]
        target[leaf] = replacement
    CASES.append({"name": name, "check": check, "value": value, "expected": CHECKS[check](value)})


BASEBOARD = {"equipmentType": "Baseboard", "design": {"Baseboard": {"source": "Electricity", "efficiency": 1}}}
UNIT = {"equipmentType": "FanCoil", "design": CONTEXT["zoneEquipment"][0]["design"]}
case("zone-design", "electric baseboard", BASEBOARD)
case("zone-design", "radiant takes a baseboard design", BASEBOARD, equipmentType="Radiant")
case("zone-design", "fan coil refuses a baseboard design", BASEBOARD, equipmentType="FanCoil")
case("zone-design", "heat pump baseboard", BASEBOARD, design__Baseboard__source="HeatPump", design__Baseboard__efficiency=3)
case("zone-design", "fan coil", UNIT)
case("zone-design", "baseboard refuses a forced air design", UNIT, equipmentType="Baseboard")
case("zone-design", "outdoor air above the fan flow", UNIT, design__ForcedAir__outdoor_air_m3_s=0.2)
case("zone-design", "cooling without a coefficient of performance", UNIT, design__ForcedAir__cooling=True)

TANK = {"id": 70, "heater_capacity_w": 4500, "storage_volume_m3": 0.3, "setpoint_c": 60, "schedule_id": 1, "ua_w_per_k": 2,
        "source": "Electricity", "efficiency": 1, "mains_temperature_c": 10, "ambient_temperature_c": 20, "peak_draw_l_s": 0.1}
case("shw", "electric tank", TANK)
for name, changes in [("empty tank", {"storage_volume_m3": 0}), ("negative loss", {"ua_w_per_k": -1}), ("efficiency above one", {"efficiency": 1.2}),
                      ("heat pump below one", {"source": "HeatPump", "efficiency": 0.9}), ("heat pump", {"source": "HeatPump", "efficiency": 3}),
                      ("no capacity", {"heater_capacity_w": 0}), ("boiling setpoint", {"setpoint_c": 100}), ("mains at setpoint", {"mains_temperature_c": 60}),
                      ("negative draw", {"peak_draw_l_s": -0.1})]:
    case("shw", name, TANK, **changes)

BOILER = {"id": 61, "name": "Boiler", "design": {"Boiler": {"fuel": "NaturalGas", "nominal_capacity_w": 20000, "nominal_efficiency": 0.9, "min_part_load_ratio": 0.1, "efficiency_curve": [1, 0, 0, 0]}}}
RATING = {"reference_capacity_w": 40000, "reference_cop": 3, "capacity_curve": [1, 0, 0, 0, 0, 0], "eir_temperature_curve": [1, 0, 0, 0, 0, 0],
          "eir_part_load_curve": [0, 1, 0], "min_part_load_ratio": 0.1, "min_unload_ratio": 0.2, "source_temperature_min_c": 5, "source_temperature_max_c": 40}
CHILLER = {"id": 63, "name": "Chiller", "design": {"Chiller": {"rating": RATING}}}
case("plant-equipment", "gas boiler", BOILER)
case("plant-equipment", "condensing efficiency above 1.1", BOILER, design__Boiler__nominal_efficiency=1.2)
case("plant-equipment", "empty boiler curve", BOILER, design__Boiler__efficiency_curve=[0, 0, 0, 0])
case("plant-equipment", "chiller", CHILLER)
case("plant-equipment", "unload below minimum part load", CHILLER, design__Chiller__rating__min_unload_ratio=0.05)
case("plant-equipment", "inverted source range", CHILLER, design__Chiller__rating__source_temperature_max_c=0)

PUMP = {"loop_id": 60, "head_pa": 100000, "total_efficiency": 0.6, "part_load_curve": [0, 1, 0, 0]}
case("loop-pump", "pump", PUMP)
case("loop-pump", "unknown loop", PUMP, loop_id=99)
case("loop-pump", "no head", PUMP, head_pa=0)
case("loop-pump", "efficiency below a tenth", PUMP, total_efficiency=0.05)

CONNECTION = {"equipment_id": 31, "heating_loop_id": 60, "cooling_loop_id": 62}
case("plant-connection", "both sides", CONNECTION)
case("plant-connection", "unknown unit", CONNECTION, equipment_id=99)
case("plant-connection", "no loop", CONNECTION, heating_loop_id=None, cooling_loop_id=None)
case("plant-connection", "heating coil on the chilled loop", CONNECTION, heating_loop_id=62)

LOOP = CONTEXT["plantLoops"][0]
case("plant-loop", "heating loop", LOOP)
case("plant-loop", "no flow", LOOP, design_flow_kg_s=0)
case("plant-loop", "heating loop colder than its return", LOOP, supply_temperature_c=40)
case("plant-loop", "cooling loop", CONTEXT["plantLoops"][1])

FIXTURE.write_text(json.dumps({"context": CONTEXT, "cases": CASES}, indent=2) + "\n", encoding="utf-8")
print(len(CASES), "cases;", sum(c["expected"] is None for c in CASES), "admitted")
