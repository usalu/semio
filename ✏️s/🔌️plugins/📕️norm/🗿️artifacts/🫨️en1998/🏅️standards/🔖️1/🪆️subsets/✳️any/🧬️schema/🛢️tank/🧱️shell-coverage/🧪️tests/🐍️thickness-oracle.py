"""📏️ Smallest wall thickness of a tank shell course by root finding (scipy) on the buckling limits written in their textbook form. Usage: 🐍️thickness-oracle.py 📏️thickness.json; `--write` renews the results.
@see EN 1998-4:2006 Annex A.10.2 and A.10.3
"""
import json
import math
import sys

from scipy.optimize import brentq

QUALITY = {"normal": 1.0, "quality": 1.5, "very-high": 2.5}


def elastic(case, t):
    r, e, fy = case["radiusM"], case["modulusPa"], case["yieldPa"]
    classical = 0.6 * e * t / r
    amplitude = 0.06 / QUALITY[case["quality"]] * math.sqrt(r / t)
    ideal = (1 - 1.24 * amplitude * (math.sqrt(1 + 2 / (1.24 * amplitude)) - 1)) * classical
    slenderness = math.sqrt(fy / ideal)
    unpressurised = fy * (1 - slenderness**2 / 4) if slenderness <= math.sqrt(2) else ideal
    relative = case["pressurePa"] * r / t / classical
    assert 0 <= relative < 5
    return min(fy, classical * (0.19 + 0.81 * math.sqrt(1 - ((1 - relative / 5) * (1 - unpressurised / classical)) ** 2)))


def plastic(case, t):
    r, e, fy = case["radiusM"], case["modulusPa"], case["yieldPa"]
    slenderness = r / t / 400
    hoop = case["pressurePa"] * r / (t * fy)
    if hoop > 1:
        return 0.0
    return min(fy, 0.6 * e * t / r * (1 - hoop**2) * (1 - 1 / (1.12 + slenderness**1.15)) * (slenderness + fy / 250e6) / (slenderness + 1))


def least(case):
    limit = plastic if case["mode"] == "plastic" else elastic
    gap = lambda t: limit(case, t) - case["demandPa"]
    if gap(case["thicknessM"]) >= 0:
        return case["thicknessM"]
    thickest = 0.999 * case["radiusM"]
    return None if gap(thickest) < 0 else brentq(gap, case["thicknessM"], thickest, xtol=1e-15, rtol=1e-14)


path = sys.argv[1]
cases = json.load(open(path, encoding="utf-8"))
for case in cases:
    found = least(case)
    if "--write" in sys.argv:
        case["leastThicknessM"] = found
    else:
        expected = case["leastThicknessM"]
        assert (found is None) == (expected is None) and (found is None or math.isclose(found, expected, rel_tol=1e-10)), (case["id"], found, expected)
if "--write" in sys.argv:
    with open(path, "w", encoding="utf-8") as out:
        out.write("[\n" + ",\n".join("  " + json.dumps(case) for case in cases) + "\n]\n")
print(f"{len(cases)} cases")
