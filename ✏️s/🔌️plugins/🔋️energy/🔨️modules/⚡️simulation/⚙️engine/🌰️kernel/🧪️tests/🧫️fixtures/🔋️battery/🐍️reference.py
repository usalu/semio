"""🐍️ Independent reference for the battery dispatch fixture: greedy self-consumption with a round-trip efficiency split evenly between charging and discharging, batteries served in list order, hourly steps. Run with no arguments to rewrite the fixture beside this file."""

import json
import math
import pathlib

MULTIPLIER = 3
BATTERIES = [
    {"capacityKwh": 4.0, "maxChargeW": 1500.0, "maxDischargeW": 1000.0, "roundTripEfficiency": 0.81},
    {"capacityKwh": 1.0, "maxChargeW": 2000.0, "maxDischargeW": 2000.0, "roundTripEfficiency": 1.0},
]
HOURS = [(300.0, 100.0, 0.0), (100.0, 0.0, 6000.0), (100.0, 0.0, 6000.0), (100.0, 0.0, 6000.0), (0.0, 0.0, 800.0), (400.0, 200.0, 0.0), (900.0, 0.0, 0.0), (900.0, 0.0, 0.0), (900.0, 0.0, 0.0), (900.0, 0.0, 0.0), (900.0, 500.0, 0.0), (0.0, 0.0, 0.0)]

energy_wh = [0.5 * battery["capacityKwh"] * 1000.0 for battery in BATTERIES]
rows = []
for zone_w, facility_w, generation_w in HOURS:
    net = MULTIPLIER * zone_w + facility_w - generation_w
    charge = discharge = 0.0
    for index, battery in enumerate(BATTERIES):
        one_way = math.sqrt(battery["roundTripEfficiency"])
        capacity = battery["capacityKwh"] * 1000.0
        if net < 0.0:
            power = min(-net, battery["maxChargeW"], (capacity - energy_wh[index]) / one_way)
            energy_wh[index] += power * one_way
            charge += power
            net += power
        elif net > 0.0:
            power = min(net, battery["maxDischargeW"], energy_wh[index] * one_way)
            energy_wh[index] -= power / one_way
            discharge += power
            net -= power
    soc = [energy / (battery["capacityKwh"] * 1000.0) for energy, battery in zip(energy_wh, BATTERIES)]
    rows.append({"zoneElectricityW": zone_w, "facilityElectricityW": facility_w, "generationW": generation_w, "chargeW": charge, "dischargeW": discharge, "importW": max(net, 0.0), "exportW": max(-net, 0.0), "soc": soc})

pathlib.Path(__file__).with_name("🔣️.json").write_text(json.dumps({"zoneMultiplier": MULTIPLIER, "batteries": BATTERIES, "hours": rows}, indent=1) + "\n", encoding="utf-8")
