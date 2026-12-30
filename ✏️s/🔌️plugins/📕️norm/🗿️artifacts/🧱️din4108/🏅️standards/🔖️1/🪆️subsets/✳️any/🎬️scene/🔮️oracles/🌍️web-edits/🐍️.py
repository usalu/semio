"""🌍️ Independent oracle of the edits a visitor of the DIN 4108 web page makes: thermal resistance and U-value by exact fractions (EN ISO 6946), the mould factor of a surface at 80 % humidity (DIN 4108-2), the solar input value S, the thermal-bridge surcharge, and the winter condensate as the lower convex hull of the saturation pressures over the equivalent air layer thickness (DIN 4108-3 Annex A), not the plane iteration of the code.
Usage: 🐍️.py <demo document as JSON> with {"edits": [{"id", "path", "before", "after", "rows": [{"id", "before": {"computed", "limit"}, "after": {…}}]}]} on stdin. Every row of every edit is recalculated before and after; prints {"ok": bool, "checks": n, "failures": […]}."""

import copy
import json
import math
import re
import sys
from fractions import Fraction

INWARD = {"wall": "0.13", "roof": "0.10", "floor": "0.17"}
TABLE_3 = {"wall": "1.20", "roof": "1.20", "floor": "0.90"}
SUMMER_FIRST = {("heavy", "moderate"): 0.113, ("heavy", "none"): 0.074}
DELTA_0 = 2e-10
PERIOD = 90 * 24 * 3600


def exact(value):
    return Fraction(repr(value)) if isinstance(value, float) else Fraction(value)


def layers_resistance(element):
    return sum((exact(layer["thicknessM"]) / exact(layer["lambda"]) for layer in element["layers"]), Fraction(0))


def outward(element):
    return Fraction("0.04") if element["adjacent"] == "exterior" else Fraction(0)


def u_value(element):
    return 1 / (Fraction(INWARD[element["kind"]]) + layers_resistance(element) + outward(element))


def saturation(theta):
    return 610.5 * math.exp(17.269 * theta / (237.3 + theta)) if theta >= 0 else 610.5 * math.exp(21.875 * theta / (265.5 + theta))


def condensation(element):
    """🌧️ The worse of the stack as entered and with an s_d of almost 0 or of 0.1 m in every inner layer below 0.1 m."""
    layers, stacks = element["layers"], [element]
    if any(layer["mu"] * layer["thicknessM"] < 0.1 for layer in layers[1:-1]):
        for sd in (1e-6, 0.1):
            inner = [{**layer, "mu": sd / layer["thicknessM"]} if layer["mu"] * layer["thicknessM"] < 0.1 else layer for layer in layers[1:-1]]
            stacks.append({**element, "layers": [layers[0], *inner, layers[-1]]})
    balances = [balance(stack) for stack in stacks]
    mass = max(entry[0] for entry in balances)
    return max(balances, key=lambda entry: entry[0] / entry[1] if entry[1] else 0.0) if mass > 0 else (0.0, 0.0)


def balance(element):
    total = Fraction("0.25") + layers_resistance(element) + Fraction("0.04")
    passed, depth = Fraction("0.25"), 0.0
    points = [(0.0, 1168.0)]
    for index, layer in enumerate(element["layers"]):
        passed += exact(layer["thicknessM"]) / exact(layer["lambda"])
        thickness = layer["mu"] * layer["thicknessM"]
        last = index + 1 == len(element["layers"])
        depth += max(thickness, 0.1) if last else thickness
        points.append((depth, 321.0 if last else saturation(20.0 - 25.0 * float(passed / total))))
    hull = []
    for point in points:
        while len(hull) > 1 and (hull[-1][1] - hull[-2][1]) * (point[0] - hull[-2][0]) >= (point[1] - hull[-2][1]) * (hull[-1][0] - hull[-2][0]):
            hull.pop()
        hull.append(point)
    slopes = [(a[1] - b[1]) / (b[0] - a[0]) for a, b in zip(hull, hull[1:])]
    mass = DELTA_0 * PERIOD * sum(before - after for before, after in zip(slopes, slopes[1:]))
    if len(hull) != 3:
        return mass, 0.0
    plane = hull[1][0]
    return mass, DELTA_0 * PERIOD * (1700.0 - 1200.0) * (1 / plane + 1 / (depth - plane))


def mould_minimum(document):
    ln = math.log(document["rhInt"] * saturation(document["tIntC"]) / 0.8 / 610.5)
    surface = 237.3 * ln / (17.269 - ln)
    return max(0.7, round((surface + 5.0) / (document["tIntC"] + 5.0) * 100.0) / 100.0)


def row(document, check):
    family, _, subject = check.rpartition(".")
    element = next((item for item in document["elements"] if item["id"] == subject), None)
    zone = next((item for item in document["zones"] if item["id"] == subject), None)
    if family == "din4108-2.table3":
        return float(layers_resistance(element)), float(TABLE_3[element["kind"]])
    if family == "din4108-2.mass":
        return float(sum(exact(layer["thicknessM"]) * exact(layer["density"]) for layer in element["layers"])), 0.0
    if family == "din4108-2.frsi":
        inward = Fraction("0.25")
        return float(1 - inward / (inward + layers_resistance(element) + outward(element))), mould_minimum(document)
    if family == "din4108-2.zone-ht":
        own = [item for item in document["elements"] if item["zoneId"] == subject]
        demand = lambda item: exact(item["areaM2"]) / (Fraction(INWARD[item["kind"]]) + Fraction(TABLE_3[item["kind"]]) + outward(item))
        return float(sum(exact(item["areaM2"]) * u_value(item) for item in own)), float(sum(demand(item) for item in own))
    if family == "din4108-2.summer":
        gains = sum(window["areaM2"] * window["gValue"] * window["shadingFc"] for window in zone["windows"])
        assert all(window["inclinationDeg"] > 60 and window["orientation"] in {"E", "SE", "S", "SW", "W"} and window["gValue"] > 0.4 for window in zone["windows"])
        area = sum(window["areaM2"] for window in zone["windows"])
        return gains / zone["floorAreaM2"], SUMMER_FIRST[zone["heaviness"], zone["nightVentilation"]] + 0.060 - 0.231 * area / zone["floorAreaM2"]
    if family == "din4108-3.glaser":
        mass = condensation(element)[0]
        foams_wools_foils = any(layer["materialId"] in {"mineral_wool", "eps", "xps", "pe_foil"} for layer in element["layers"])
        return mass, 0.5 if mass > 0 and foams_wools_foils else 1.0
    if family == "din4108-3.drying":
        return condensation(element) if condensation(element)[0] > 0 else (0.0, 0.0)
    surcharge = sum(exact(bridge["psi"]) * exact(bridge["lengthM"]) for bridge in document["thermalBridges"]) / sum(exact(item["areaM2"]) for item in document["elements"])
    if check == "din4108-bb2.delta-u":
        return float(surcharge), 0.05
    if family == "din4108-6.u-prime":
        return float(u_value(element) + surcharge), float(1 / (Fraction(INWARD[element["kind"]]) + Fraction(TABLE_3[element["kind"]]) + outward(element)))
    raise KeyError(check)


def entered(document, path, value):
    document = copy.deepcopy(document)
    *way, field = path.split(".")
    target = document
    for step in way:
        name, wanted = re.fullmatch(r"(\w+)\[id=([\w-]+)\]", step).groups()
        target = next(item for item in target[name] if item["id"] == wanted)
    before, target[field] = target[field], value
    return document, before


def main():
    with open(sys.argv[1], encoding="utf-8") as file:
        demo = json.load(file)
    checks, failures = 0, []
    for edit in json.load(sys.stdin)["edits"]:
        after, before = entered(demo, edit["path"], edit["after"])
        if before != edit["before"]:
            failures.append(f"{edit['id']}: the demo holds {before}, not {edit['before']}")
        for expected in edit["rows"]:
            for state, document in (("before", demo), ("after", after)):
                computed, limit = row(document, expected["id"])
                for name, value in (("computed", computed), ("limit", limit)):
                    checks += 1
                    if abs(value - expected[state][name]) > 0.5e-3 + 1e-9:
                        failures.append(f"{edit['id']}: {expected['id']} {state}: {name} {value} against {expected[state][name]}")
    print(json.dumps({"ok": not failures, "checks": checks, "failures": failures}))


main()
