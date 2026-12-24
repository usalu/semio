"""🐍️ Independent reference for the zone equipment fixture: EnergyPlus cycling-fan part-load algebra with air density 1.2 kg/m3 and specific heat 1006 J/(kg K). Run with no arguments to rewrite the fixture beside this file."""

import json
import pathlib

RHO, CP = 1.2, 1006.0
KEYS = ["delivered_heating_w", "delivered_cooling_w", "part_load_ratio", "heating_coil_w", "cooling_coil_sensible_w", "outdoor_air_loss_w", "fan_w", "electric_heating_w", "compressor_w", "gas_w"]


def baseboard(unit, request):
    out = dict.fromkeys(KEYS, 0.0)
    heater = unit["heater"]
    coil = min(max(request["heating_load_w"], 0.0), heater["capacity_w"])
    out.update(delivered_heating_w=coil, heating_coil_w=coil, part_load_ratio=coil / heater["capacity_w"])
    consume(heater, coil, out)
    return out


def consume(heater, coil, out):
    (kind, data), = heater["source"].items()
    key = {"Electric": "electric_heating_w", "Gas": "gas_w", "HeatPump": "compressor_w"}[kind]
    out[key] = coil / data.get("efficiency", data.get("cop"))


def forced_air(unit, request):
    out = dict.fromkeys(KEYS, 0.0)
    fan = unit["fan"]
    fan_w = fan["flow_m3_s"] * fan["pressure_rise_pa"] / fan["total_efficiency"]
    vent = min(unit["outdoor_air_m3_s"], fan["flow_m3_s"]) * RHO * CP * (request["zone_temperature_c"] - request["outdoor_temperature_c"])
    if unit["heater"] and request["heating_load_w"] > 0:
        capacity = unit["heater"]["capacity_w"]
        net = capacity + fan_w - vent
        ratio = min(request["heating_load_w"] / net, 1.0)
        out.update(delivered_heating_w=ratio * net, part_load_ratio=ratio, heating_coil_w=ratio * capacity, outdoor_air_loss_w=ratio * vent, fan_w=ratio * fan_w)
        consume(unit["heater"], ratio * capacity, out)
    elif unit["cooler"] and request["cooling_load_w"] > 0:
        cooler = unit["cooler"]
        sensible = cooler["capacity_w"] * cooler["sensible_heat_ratio"]
        net = sensible - fan_w + vent
        ratio = min(request["cooling_load_w"] / net, 1.0)
        out.update(delivered_cooling_w=ratio * net, part_load_ratio=ratio, cooling_coil_sensible_w=ratio * sensible, outdoor_air_loss_w=ratio * vent, fan_w=ratio * fan_w, compressor_w=ratio * cooler["capacity_w"] / cooler["cop"])
    return out


def request(zone, outdoor, heating, cooling):
    return {"zone_temperature_c": zone, "outdoor_temperature_c": outdoor, "heating_load_w": heating, "cooling_load_w": cooling}


def forced(heater, cooler, outdoor_air):
    return {"heater": heater, "cooler": cooler, "fan": {"flow_m3_s": 0.2, "pressure_rise_pa": 300.0, "total_efficiency": 0.6}, "outdoor_air_m3_s": outdoor_air}


electric = {"capacity_w": 2000.0, "source": {"Electric": {"efficiency": 0.97}}}
gas = {"capacity_w": 3000.0, "source": {"Gas": {"efficiency": 0.8}}}
pump = {"capacity_w": 3000.0, "source": {"HeatPump": {"cop": 3.2}}}
dx = {"capacity_w": 4000.0, "cop": 3.0, "sensible_heat_ratio": 0.75}
cases = [
    ("electric baseboard part load", "Baseboard", {"heater": electric}, request(18.0, -5.0, 1200.0, 0.0)),
    ("electric baseboard at capacity", "Baseboard", {"heater": electric}, request(15.0, -15.0, 5000.0, 0.0)),
    ("gas unit heater", "ForcedAir", forced(gas, None, 0.0), request(19.0, 0.0, 1500.0, 0.0)),
    ("heat pump unit with outdoor air", "ForcedAir", forced(pump, dx, 0.05), request(20.0, -5.0, 1500.0, 0.0)),
    ("packaged cooling with outdoor air", "ForcedAir", forced(electric, dx, 0.05), request(26.0, 32.0, 0.0, 1800.0)),
    ("cooling at capacity with cool outdoor air", "ForcedAir", forced(None, dx, 0.05), request(26.0, 18.0, 0.0, 9000.0)),
]
rows = [{"name": name, "equipment": {kind: unit}, "request": asked, "expected": (baseboard if kind == "Baseboard" else forced_air)(unit, asked)} for name, kind, unit, asked in cases]
pathlib.Path(__file__).with_name("🔣️.json").write_text(json.dumps({"cases": rows}, indent=1) + "\n", encoding="utf-8")
