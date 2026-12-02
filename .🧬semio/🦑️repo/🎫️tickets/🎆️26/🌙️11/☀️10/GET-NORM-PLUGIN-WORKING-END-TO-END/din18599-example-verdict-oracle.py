import json
import runpy
import shlex
import sys
from copy import deepcopy
from math import prod
from pathlib import Path

import numpy as np


def records(dsl, key):
    """📄️ Read one tabular record group from the example DSL."""
    for row in dsl.split(f"\n{key} ", 1)[1].split("\n}\n", 1)[0].splitlines()[1:]:
        yield shlex.split(row)


def verdict(path, monthly_balance):
    """🏠️ Recalculate the example's primary energy with the independent NumPy monthly balance."""
    dsl = path.read_text(encoding="utf-8")
    values = dict(cell.split("=", 1) for cell in dsl.splitlines()[1].split())
    assert values["building-category"] == "residential"
    assert values["method"] == "detailed-monthly"
    assert values["energy-carrier"] == "biomass" and dsl.count("energy-carrier=biomass") == 2
    assert values["renewables"] == "pv-area-m2=0"
    assert float(values["solar-thermal-kwh-a"]) == 0
    zones = [
        {"id": key, "usageProfile": usage.upper() if usage == "wfh" else usage.capitalize(), "areaM2": float(area),
         "volumeM3": float(volume), "thetaIHeatC": float(heat), "thetaICoolC": float(cool), "internalGainsWM2": float(gains),
         "thermalMassClass": mass.capitalize()}
        for key, _, _, usage, area, volume, heat, cool, _, gains, _, mass, _ in records(dsl, "zones")
    ]
    elements = [
        {"zoneId": zone, "kind": kind, "areaM2": float(area), "uValueWM2k": float(u), "orientationDeg": float(orientation),
         "tiltDeg": float(tilt), "gValue": float(g) if kind in {"window", "door"} else 0, "fc": float(fc), "adjacency": adjacency.capitalize()}
        for _, _, _, kind, zone, area, u, orientation, tilt, g, fc, adjacency in records(dsl, "elements")
    ]
    doc = {"buildingCategory": "Residential", "method": "DetailedMonthly", "useClass": "Residential",
           "deltaUWbWM2k": float(values["delta-u-wb-w-m2k"]), "heatedVolumeM3": float(values["heated-volume-m3"]),
           "ventilation": {"airflowM3H": float(values["ventilation"].split("=")[1]), "heatRecoveryEta": float(values["heat-recovery-eta"])},
           "climate": {"thetaEC": list(map(float, values["climate"].split("=")[1].split(","))), "gHWM2": list(map(float, values["g-h-w-m2"].split(",")))},
           "elements": elements, "zones": zones}
    reference = deepcopy(doc)
    reference["deltaUWbWM2k"] = 0.05
    for element in reference["elements"]:
        element["uValueWM2k"] = {"wall": 0.28, "roof": 0.20, "floor": 0.35, "window": 1.3, "door": 1.8}[element["kind"]]
        if element["kind"] == "window":
            element["gValue"], element["fc"] = 0.60, 1
    heating, reference_heating = [sum(np.sum(zone["qH"]) for zone in monthly_balance(case)) for case in (doc, reference)]
    area = float(values["net-floor-area-m2"])
    water = area * max(8.5, 16.5 - 0.05 * area) + float(values["storage-loss-kwh-a"]) + float(values["distribution-loss-kwh-a"])
    fan_hours = np.average([5000 if zone["usageProfile"] == "WFH" else 2500 for zone in zones], weights=[zone["volumeM3"] for zone in zones])
    fan = 1.8 * float(values["fan-power-w"]) * fan_hours / 1000
    efficiency = prod(float(values[key]) for key in ("distribution-efficiency", "storage-efficiency", "transfer-efficiency")) * float(values["heating"].split("=")[1])
    actual = 0.93 * 0.2 * (heating + water) / efficiency + fan
    limit = float(values["geg-qp-factor"]) * (0.93 * (1.1 * reference_heating + 0.2 * water) / (0.95**3 * 0.98) + fan)
    assert actual < limit, (path, actual, limit)
    return {"primary_kwh": round(actual, 3), "limit_kwh": round(limit, 3)}


root = Path(sys.argv[1])
monthly_balance = runpy.run_path(root / "🎬️scene/🔮️oracles/🐍️.py")["months"]
examples = ("✅️compliant-detached", "🏢️compliant-two-zone")
print(json.dumps({example: verdict(root / "🖼️assets" / example / "🗣️.dsl.semio", monthly_balance) for example in examples}))
