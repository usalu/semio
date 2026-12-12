import json, math, os

OUT = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️fixtures/🧮️rule-cases/🔣️.json"

def text(en, de): return {"en": en, "de": de}

def param(pid, value, unit="length", lo=0.0, hi=10.0, step=0.001):
    return {"id": pid, "label": text(pid.title(), pid.title() + " (de)"), "value": float(value), "unit": unit, "min": float(lo), "max": float(hi), "step": float(step)}

def stock(q): return {"operand": "stock", "quantity": q}
def par(pid): return {"operand": "parameter", "id": pid}
def const(v): return {"operand": "constant", "value": float(v)}
PLACE = {"operand": "placement", "quantity": "edgeDistance"}

def rule(rid, left, cmp, right, factor=1.0, margin=0.0, severity="error"):
    return {"id": rid, "left": left, "comparison": cmp, "right": right, "factor": factor, "margin": margin, "severity": severity,
            "message": text(f"{rid} violated", f"{rid} verletzt")}

def capability(parameters, rules, recipe=None, duration=(20.0, 600.0)):
    return {"id": "cap", "label": text("Cap", "Fähigkeit"), "description": text("d", "d"), "iconId": "scissors",
            "recipe": recipe or {"recipe": "sphereCut", "radius": parameters[0]["id"] if parameters else "none"},
            "parameters": parameters, "rules": rules,
            "duration": {"setupSeconds": duration[0], "secondsPerCubicMeter": duration[1]}}

def edge(extent, pos): return min(extent[0] / 2 - abs(pos[0]), extent[1] / 2 - abs(pos[1]))

def fmt(value, unit):
    def trim(v, d):
        t = f"{v:.{d}f}"
        return t.rstrip("0").rstrip(".") if "." in t else t
    return {"length": lambda: f"{value * 1000:.0f}mm", "angle": lambda: f"{math.degrees(value):.0f}°", "ratio": lambda: trim(value, 2),
            "count": lambda: f"{value:.0f}", "duration": lambda: trim(value, 1) + "s"}[unit]()

def quantity(extent, q):
    w, d, h = extent
    return {"width": w, "depth": d, "height": h, "maxDimension": max(w, d, h), "minDimension": min(w, d, h)}[q]

def evaluate(cap, extent, position):
    params = {p["id"]: p for p in cap["parameters"]}
    placement = None if position is None else edge(extent, position)
    def value(op):
        k = op["operand"]
        if k == "stock": return ("ok", quantity(extent, op["quantity"]))
        if k == "parameter": return ("ok", params[op["id"]]["value"]) if op["id"] in params else ("missing", None)
        if k == "placement": return ("skip", None) if placement is None else ("ok", placement)
        return ("ok", op["value"])
    def unit(op):
        k = op["operand"]
        if k in ("stock", "placement"): return "length"
        if k == "parameter": return params[op["id"]]["unit"] if op["id"] in params else None
        return None
    out = []
    for r in cap["rules"]:
        (ls, lv), (rs, rv) = value(r["left"]), value(r["right"])
        if "skip" in (ls, rs): continue
        u = unit(r["left"]) or unit(r["right"]) or "ratio"
        if "missing" in (ls, rs):
            out.append({"ruleId": r["id"], "severity": "error", "passed": False, "actual": 0.0, "required": 0.0, "comparison": r["comparison"], "unit": u})
            continue
        if r["comparison"] == "atLeast":
            req = r["factor"] * rv + r["margin"]; ok = lv >= req
        else:
            req = r["factor"] * rv - r["margin"]; ok = lv <= req
        out.append({"ruleId": r["id"], "severity": r["severity"], "passed": ok, "actual": lv, "required": req, "comparison": r["comparison"], "unit": u})
    return out

def reason(outcomes, cap, locale):
    msgs = {r["id"]: r["message"][locale] for r in cap["rules"]}
    needs, have = ("needs", "have") if locale == "en" else ("benötigt", "vorhanden")
    parts = []
    for o in outcomes:
        if o["passed"]: continue
        sign = "≥" if o["comparison"] == "atLeast" else "≤"
        parts.append(f"{msgs[o['ruleId']]} ({needs} {sign} {fmt(o['required'], o['unit'])}, {have} {fmt(o['actual'], o['unit'])})")
    return "; ".join(parts)

def case(name, cap, extent, position=None):
    outcomes = evaluate(cap, extent, position)
    return {"name": name, "stock": {"width": extent[0], "depth": extent[1], "height": extent[2]},
            "position": position, "capability": cap, "expected": outcomes,
            "blocks": any((not o["passed"]) and o["severity"] == "error" for o in outcomes),
            "reasonEn": reason(outcomes, cap, "en"), "reasonDe": reason(outcomes, cap, "de")}

cases = []
base = [param("minDepth", 0.04), param("maxHeight", 0.1), param("reach", 0.1), param("pad", 0.1), param("turns", 3, "count", 0, 10, 1), param("angle", 0.5235987755982988, "angle", 0, 3.2, 0.01), param("pitch", 1.5, "ratio", 0, 5, 0.01), param("wait", 2.5, "duration", 0, 60, 0.1)]
E = [0.5, 0.4, 0.1]
cases.append(case("atLeast passes", capability(base, [rule("r", stock("height"), "atLeast", par("minDepth"))]), [0.5, 0.4, 0.05]))
cases.append(case("atLeast fails", capability(base, [rule("r", stock("height"), "atLeast", par("minDepth"))]), [0.5, 0.4, 0.03]))
cases.append(case("atMost passes", capability(base, [rule("r", stock("height"), "atMost", par("maxHeight"))]), [0.5, 0.4, 0.08]))
cases.append(case("atMost fails", capability(base, [rule("r", stock("height"), "atMost", par("maxHeight"))]), [0.5, 0.4, 0.12]))
cases.append(case("factor atMost passes", capability(base, [rule("r", stock("width"), "atMost", par("reach"), 2.0)]), [0.19, 0.4, 0.1]))
cases.append(case("factor atMost fails", capability(base, [rule("r", stock("width"), "atMost", par("reach"), 2.0)]), [0.21, 0.4, 0.1]))
cases.append(case("margin atLeast fails", capability(base, [rule("r", stock("width"), "atLeast", par("reach"), 1.0, 0.02)]), [0.11, 0.4, 0.1]))
cases.append(case("margin atLeast passes", capability(base, [rule("r", stock("width"), "atLeast", par("reach"), 1.0, 0.02)]), [0.13, 0.4, 0.1]))
cases.append(case("margin atMost fails", capability(base, [rule("r", stock("height"), "atMost", par("maxHeight"), 1.0, 0.02)]), [0.5, 0.4, 0.09]))
cases.append(case("margin atMost passes", capability(base, [rule("r", stock("height"), "atMost", par("maxHeight"), 1.0, 0.02)]), [0.5, 0.4, 0.07]))
cases.append(case("warning failure does not block", capability(base, [rule("w", stock("height"), "atMost", par("maxHeight"), 1.0, 0.0, "warning")]), [0.5, 0.4, 0.2]))
cases.append(case("error and warning together block", capability(base, [rule("w", stock("height"), "atMost", par("maxHeight"), 1.0, 0.0, "warning"), rule("e", stock("width"), "atMost", par("reach"))]), [0.5, 0.4, 0.2]))
cases.append(case("all rules ANDed pass", capability(base, [rule("a", stock("height"), "atLeast", par("minDepth")), rule("b", stock("height"), "atMost", par("maxHeight"))]), [0.5, 0.4, 0.06]))
cases.append(case("maxDimension quantity", capability(base, [rule("r", stock("maxDimension"), "atMost", par("reach"), 10.0)]), [0.5, 0.4, 0.1]))
cases.append(case("minDimension quantity", capability(base, [rule("r", stock("minDimension"), "atLeast", par("minDepth"))]), [0.5, 0.4, 0.03]))
pr = [rule("edge", PLACE, "atLeast", const(0.05), 1.0, 0.0, "warning")]
cases.append(case("placement rule omitted without placement", capability(base, pr), [0.5, 0.5, 0.1]))
cases.append(case("placement rule passes near centre", capability(base, pr), [0.5, 0.5, 0.1], [0.1, 0.05, 0.0]))
cases.append(case("placement rule fails outside the stock", capability(base, pr), [0.5, 0.5, 0.1], [0.4, 0.0, 0.0]))
cases.append(case("placement error rule blocks near the edge", capability(base, [rule("edge", PLACE, "atLeast", par("pad"), 1.0, 0.0)]), [0.5, 0.5, 0.1], [0.2, 0.0, 0.0]))
cases.append(case("unknown right parameter is a failed error", capability(base, [rule("r", stock("height"), "atMost", par("nope"), 1.0, 0.0, "warning")]), [0.5, 0.4, 0.1]))
cases.append(case("unknown left parameter is a failed error", capability(base, [rule("r", par("nope"), "atMost", const(1.0))]), [0.5, 0.4, 0.1]))
cases.append(case("constant against parameter", capability(base, [rule("r", const(0.2), "atLeast", par("reach"), 1.0, 0.05)]), [0.5, 0.4, 0.1]))
cases.append(case("count unit formats as integer", capability(base, [rule("r", const(2.0), "atLeast", par("turns"))]), [0.5, 0.4, 0.1]))
cases.append(case("angle unit formats in degrees", capability(base, [rule("r", const(0.1), "atLeast", par("angle"))]), [0.5, 0.4, 0.1]))
cases.append(case("ratio unit formats plain", capability(base, [rule("r", const(1.0), "atLeast", par("pitch"))]), [0.5, 0.4, 0.1]))
cases.append(case("duration unit formats in seconds", capability(base, [rule("r", const(1.0), "atLeast", par("wait"))]), [0.5, 0.4, 0.1]))
cases.append(case("no rules yields nothing", capability(base, []), E))

def range_case(name, parameters):
    cap = capability(parameters, [])
    out = []
    for p in parameters:
        v = p["value"]
        if v < p["min"]: out.append({"ruleId": p["id"], "comparison": "atLeast", "actual": v, "required": p["min"], "unit": p["unit"]})
        elif v > p["max"]: out.append({"ruleId": p["id"], "comparison": "atMost", "actual": v, "required": p["max"], "unit": p["unit"]})
    return {"name": name, "capability": cap, "expected": out}

ranges = [
    range_case("all in range", [param("a", 0.5, "length", 0.1, 1.0, 0.1), param("b", 3, "count", 1, 5, 1)]),
    range_case("below min", [param("a", 0.05, "length", 0.1, 1.0, 0.1)]),
    range_case("above max", [param("a", 1.5, "length", 0.1, 1.0, 0.1)]),
    range_case("boundaries are in range", [param("lo", 0.1, "length", 0.1, 1.0, 0.1), param("hi", 1.0, "length", 0.1, 1.0, 0.1)]),
    range_case("two out of three", [param("a", 0.05, "length", 0.1, 1.0, 0.1), param("b", 0.5, "ratio", 0.0, 1.0, 0.1), param("c", 2.0, "angle", 0.0, 1.0, 0.1)]),
]

edges = [{"extent": e, "position": p, "expected": edge(e, p)} for e, p in [
    ([1.0, 1.0, 0.1], [0.0, 0.0, 0.0]), ([1.0, 0.6, 0.1], [0.1, 0.0, 0.0]), ([1.0, 0.6, 0.1], [-0.4, 0.2, 0.05]),
    ([0.5, 0.5, 0.1], [0.4, 0.0, 0.0]), ([0.5, 0.5, 0.1], [0.0, -0.3, 0.0]), ([2.0, 0.2, 0.3], [0.5, 0.05, 0.0])]]

def volume_case(recipe, params, volume):
    cap = capability([param(k, v) for k, v in params.items()], [], recipe, (12.0, 300.0))
    return {"recipe": recipe["recipe"], "capability": cap, "volume": volume, "seconds": 12.0 + 300.0 * volume}

pi = math.pi
volumes = [
    volume_case({"recipe": "discCut", "diameter": "d", "kerf": "k"}, {"d": 0.2, "k": 0.004}, pi * 0.1 ** 2 * 0.004),
    volume_case({"recipe": "bladeCut", "kerf": "k", "length": "l", "depth": "p"}, {"k": 0.003, "l": 0.5, "p": 0.1}, 0.003 * 0.5 * 0.1),
    volume_case({"recipe": "pocketCut", "diameter": "d", "depth": "p"}, {"d": 0.05, "p": 0.02}, 0.05 * 0.05 * 0.02),
    volume_case({"recipe": "slotCut", "width": "w", "length": "l", "depth": "p"}, {"w": 0.01, "l": 0.3, "p": 0.04}, 0.01 * 0.3 * 0.04),
    volume_case({"recipe": "sphereCut", "radius": "r"}, {"r": 0.05}, 4 / 3 * pi * 0.05 ** 3),
    volume_case({"recipe": "boreDrill", "radius": "r", "depth": "p"}, {"r": 0.01, "p": 0.08}, pi * 0.01 ** 2 * 0.08),
    volume_case({"recipe": "cylinderAttach", "radius": "r", "length": "l"}, {"r": 0.02, "l": 0.15}, pi * 0.02 ** 2 * 0.15),
    volume_case({"recipe": "boxAttach", "width": "w", "depth": "d", "height": "h"}, {"w": 0.1, "d": 0.2, "h": 0.3}, 0.1 * 0.2 * 0.3),
    volume_case({"recipe": "sphereAttach", "radius": "r"}, {"r": 0.03}, 4 / 3 * pi * 0.03 ** 3),
]

os.makedirs(os.path.dirname(OUT), exist_ok=True)
with open(OUT, "w") as f:
    json.dump({"evaluate": cases, "ranges": ranges, "edgeDistance": edges, "toolVolume": volumes}, f, ensure_ascii=False, indent=1)
    f.write("\n")
print(len(cases), len(ranges), len(edges), len(volumes))
