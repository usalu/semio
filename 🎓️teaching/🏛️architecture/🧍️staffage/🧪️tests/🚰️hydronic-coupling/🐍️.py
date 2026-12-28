"""🚰️ Oracle of the water-bearing regions: scipy `solve_ivp` (LSODA) of the nonlinear lumped balances with CoolProp air properties and the Churchill-Chu natural convection of the transient oracle.

- `hydronic` plate: `C dT/dt = (T_water - T)/R - q_out(T)` with the circuit water interpolated from the supply/return rows at the plate's place along the flow; the surface never passes beyond the supply. A heating circuit gives heat (positive), a chilled one (flow colder than return) takes it (negative).
- `coupled` wall: water node `C_w dT_w/dt = P/A_w - q_out_w(T_w) - (A_s/A_w) k (T_w - T_s)` with the boiling cap at 100 degC, wall node `C_s dT_s/dt = k (T_w - T_s) - q_out_s(T_s)`, `k = f / (R_layer + R_film)`.

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.
"""
import json
import math
import sys
from pathlib import Path

from CoolProp.CoolProp import PropsSI
from scipy.constants import Stefan_Boltzmann as SIGMA, g as GRAVITY
from scipy.integrate import solve_ivp
from scipy.optimize import brentq

from semio_repo_test import Adapter, Outcome

HERE = Path(__file__).resolve()
ROOT = HERE.parents[2]
FIXTURE = HERE.parents[2] / "🧫️fixtures" / "🚰️hydronic-coupling" / "🔣️.json"

K = 273.15
ENV = {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0.1, "pressurePa": 101325}
ROWS = [{"v": 0.515, "supplyTempC": 55, "returnTempC": 45}, {"v": 0.748, "supplyTempC": 65, "returnTempC": 55}, {"v": 1, "supplyTempC": 75, "returnTempC": 65}]
CHILLED = [{"v": 0.5, "supplyTempC": 10, "returnTempC": 14}, {"v": 1, "supplyTempC": 7, "returnTempC": 12}]
PLATE = {"area": 0.2, "length": 0.6, "eps": 0.9, "capacity": 22000.0, "film": 0.003}
PLATE_CASES = [("upper-rated", 1.0, 1 / 6), ("lower-rated", 1.0, 5 / 6), ("middle-comfort", 0.748, 0.5), ("middle-night", 0.515, 0.5), ("middle-quarter", 0.25, 0.5)]
CHILLED_CASES = [("chilled-rated", 1.0, 0.5), ("chilled-inlet", 1.0, 1 / 6), ("chilled-outlet", 1.0, 5 / 6), ("chilled-part", 0.75, 0.5), ("chilled-quarter", 0.25, 0.5)]
CASES = [(*case, "heating", ROWS) for case in PLATE_CASES] + [(*case, "cooling", CHILLED) for case in CHILLED_CASES]
PLATE_TIMES = [30, 120, 300, 900]
COUPLED = {
    "water": {"area": 0.012, "length": 0.12, "eps": 0.96, "capacity": 348800.0, "heatW": 1955.0},
    "wall": {"area": 0.11, "length": 0.19, "eps": 0.3, "capacity": 3500.0, "layer": 4e-05, "film": 0.0025, "wet": 0.6},
    "timesS": [60, 120, 180, 190, 200, 240, 300],
    "pointC": 100.0,
}


def convection(ts, ta, p, speed, length):
    tf = (ts + ta) / 2 + 273.15
    k, mu, rho, pr, cp = (PropsSI(x, "T", tf, "P", p, "Air") for x in ("L", "V", "D", "Prandtl", "C"))
    nu, alpha = mu / rho, k / (rho * cp)
    ra = GRAVITY * abs(ts - ta) * length**3 / (tf * nu * alpha)
    psi = (1 + (0.492 / pr) ** (9 / 16)) ** (8 / 27)
    natural = 0.0 if ra <= 0 else (0.825 + 0.387 * ra ** (1 / 6) / psi) ** 2 * k / length
    re = speed * length / nu
    forced = 0.0 if re <= 0 else (0.664 * math.sqrt(re) if re < 5e5 else 0.037 * re**0.8 - 871) * pr ** (1 / 3) * k / length
    return (natural**3 + forced**3) ** (1 / 3)


def out(ts, length, eps):
    hc = convection(ts, ENV["airTempC"], ENV["pressurePa"], ENV["windMS"], length)
    return eps * SIGMA * ((ts + K) ** 4 - (ENV["meanRadiantTempC"] + K) ** 4) + hc * (ts - ENV["airTempC"])


def circuit(level, position, rows):
    v = max(0.0, level)
    air = ENV["airTempC"]
    if v < rows[0]["v"]:
        w = v / rows[0]["v"]
        supply, back = air + (rows[0]["supplyTempC"] - air) * w, air + (rows[0]["returnTempC"] - air) * w
    elif v >= rows[-1]["v"]:
        supply, back = rows[-1]["supplyTempC"], rows[-1]["returnTempC"]
    else:
        k = next(i for i in range(len(rows) - 1) if rows[i]["v"] <= v < rows[i + 1]["v"])
        lo, hi = rows[k], rows[k + 1]
        w = (v - lo["v"]) / (hi["v"] - lo["v"])
        supply = lo["supplyTempC"] + (hi["supplyTempC"] - lo["supplyTempC"]) * w
        back = lo["returnTempC"] + (hi["returnTempC"] - lo["returnTempC"]) * w
    return supply - (supply - back) * position, supply


def plate_case(name, level, position, key, rows):
    water, supply = circuit(level, position, rows)
    air = ENV["airTempC"]
    side = 1 if water > air else -1
    rate = lambda t, y: [((water - y[0]) / PLATE["film"] - out(y[0], PLATE["length"], PLATE["eps"])) / PLATE["capacity"]]
    steady = brentq(lambda ts: rate(0, [ts])[0], air - 5 * side, water + side, xtol=1e-12)
    sol = solve_ivp(rate, (0, PLATE_TIMES[-1]), [air], method="LSODA", rtol=1e-10, atol=1e-10, t_eval=PLATE_TIMES)
    assert side * air < side * steady < side * water <= side * supply
    return {"id": name, "level": level, "flowPosition": position, "waterC": water, "supplyC": supply, "steadyC": steady, "heatW": (water - steady) / PLATE["film"] * PLATE["area"], "responseC": [float(x) for x in sol.y[0]]}


def coupled_case():
    w, s, p = COUPLED["water"], COUPLED["wall"], COUPLED["pointC"]
    k = s["wet"] / (s["layer"] + s["film"])
    ratio = s["area"] / w["area"]

    def rate(t, y):
        tw, ts = y
        draw = k * (tw - ts)
        dtw = (w["heatW"] / w["area"] - out(tw, w["length"], w["eps"]) - ratio * draw) / w["capacity"]
        dts = (draw - out(ts, s["length"], s["eps"])) / s["capacity"]
        return [dtw, dts]

    def reach(t, y):
        return y[0] - p

    reach.terminal, reach.direction = True, 1
    air = ENV["airTempC"]
    first = solve_ivp(rate, (0, 3000), [air, air], method="LSODA", rtol=1e-10, atol=1e-10, events=reach)
    t_cross = float(first.t_events[0][0])
    y_cross = first.y_events[0][0]
    hold = lambda t, y: [(k * (p - y[0]) - out(y[0], s["length"], s["eps"])) / s["capacity"]]
    rows = []
    for t in COUPLED["timesS"]:
        if t <= t_cross:
            tw, ts = solve_ivp(rate, (0, t), [air, air], method="LSODA", rtol=1e-10, atol=1e-10).y[:, -1]
        else:
            ts = solve_ivp(hold, (t_cross, t), [y_cross[1]], method="LSODA", rtol=1e-10, atol=1e-10).y[0][-1]
            tw = p
        rows.append({"waterC": float(tw), "wallC": float(ts)})
    wall_steady = brentq(lambda ts: hold(0, [ts])[0], air, p, xtol=1e-12)
    surplus = w["heatW"] - w["area"] * out(p, w["length"], w["eps"]) - s["area"] * k * (p - wall_steady)
    return {"crossingS": t_cross, "wallSteadyC": wall_steady, "plateauW": surplus, "rows": rows}


def material(mid, eps, phase=None):
    m = {"id": mid, "title": {"en": mid, "de": mid}, "emissivity": eps, "solarAbsorptivity": 0.1, "source": "literature"}
    if phase:
        m["phaseChange"] = phase
    return m


def region(rid, kind, model, mat, spec, **extra):
    return {"id": rid, "title": {"en": rid, "de": rid}, "kind": kind, "model": model, "material": mat, "areaM2": spec["area"], "characteristicLengthM": spec["length"], "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": extra.pop("layers", []), "heatCapacityJM2K": spec["capacity"], "source": "illustrative", **extra}


def asset(regions, materials, key):
    return {
        "dimensions": {"heightM": 1, "massKg": 0},
        "materials": materials,
        "thermal": {"environment": ENV, "passengers": [], "operating": [{"id": key, "title": {"en": key, "de": key}, "levels": [{"v": 0, "title": {"en": "off", "de": "aus"}}, {"v": 1, "title": {"en": "rated", "de": "Nennlast"}}]}], "emitters": [], "assumptions": [], "regions": regions},
    }


def build():
    plates = []
    for name, level, position, key, rows in CASES:
        plate = plate_case(name, level, position, key, rows)
        plate["asset"] = asset([region("plate", "heater", "hydronic", "steel", PLATE, hydronic={"key": key, "rows": rows, "flowPosition": position, "filmM2KW": PLATE["film"]})], [material("steel", PLATE["eps"])], key)
        plates.append(plate)
    w, s = COUPLED["water"], COUPLED["wall"]
    layer = [{"id": "skin", "title": {"en": "skin", "de": "skin"}, "kind": "metal", "material": "wall", "resistanceM2KW": s["layer"], "source": "illustrative"}]
    wet = {"transition": "boiling", "pointC": COUPLED["pointC"], "latentHeatJKg": 2256470.0}
    coupled = asset(
        [region("water", "heater", "operating", "water", w, operating={"key": "power", "heatW": w["heatW"]}), region("wall", "surface", "coupled", "wall", s, layers=layer, coupled={"region": "water", "wetFraction": s["wet"], "filmM2KW": s["film"]})],
        [material("water", w["eps"], wet), material("wall", s["eps"])],
        "power",
    )
    return {
        "id": "hydronic-coupling",
        "oracle": "scipy solve_ivp (LSODA) of the nonlinear lumped balances of a circuit-heated plate and a water-coupled wall, CoolProp air properties",
        "tolerances": {"plateK": 0.05, "waterK": 0.6, "wallK": 0.6, "steadyK": 0.05, "plateauRel": 0.03, "crossingS": 6, "wetGapK": 6},
        "plateTimesS": PLATE_TIMES,
        "plates": plates,
        "coupled": {"timesS": COUPLED["timesS"], "pointC": COUPLED["pointC"], "wetFraction": s["wet"], "asset": coupled, "expected": coupled_case()},
    }


def stored():
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def plate_raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript"))


def live_plates():
    return {case[0]: plate_case(*case) for case in CASES}


def plate_circuit_water(ctx):
    ours, live = plate_raw(ctx), live_plates()
    return Outcome({name: abs(ours[name]["water"] - live[name]["waterC"]) < 5e-10 for name in live})


def plate_response(ctx):
    ours, live, tol = plate_raw(ctx), live_plates(), stored()["tolerances"]
    return Outcome({name: all(abs(a - b) < tol["plateK"] for a, b in zip(ours[name]["response"], live[name]["responseC"])) for name in live})


def plate_steady(ctx):
    ours, live, tol = plate_raw(ctx), live_plates(), stored()["tolerances"]
    claims = {}
    for name, case in live.items():
        side = 1 if case["waterC"] > ENV["airTempC"] else -1
        row = ours[name]
        claims[name] = {
            "steadyOk": abs(row["steady"] - case["steadyC"]) < tol["steadyK"],
            "heatOk": abs(row["heatW"] - case["heatW"]) < tol["steadyK"] / PLATE["film"] * PLATE["area"],
            "heatSign": int(math.copysign(1, row["heatW"])),
            "shortOfWater": side * row["steady"] < side * case["waterC"],
            "shortOfSupply": side * row["steady"] <= side * case["supplyC"],
            "neverBeyondSupply": all(side * t <= side * case["supplyC"] for t in row["response"]),
        }
    return Outcome(claims)


def live_coupled():
    return coupled_case()


def coupled_rows(ctx):
    ours, live, tol = plate_raw(ctx), live_coupled(), stored()["tolerances"]
    return Outcome([{"timeS": t, "waterOk": abs(row["water"] - exp["waterC"]) < tol["waterK"], "wallOk": abs(row["wall"] - exp["wallC"]) < tol["wallK"]} for t, row, exp in zip(COUPLED["timesS"], ours["rows"], live["rows"])])


def coupled_plateau(ctx):
    ours, live, tol = plate_raw(ctx), live_coupled(), stored()["tolerances"]
    return Outcome({"waterAtPoint": ours["water"] == COUPLED["pointC"], "wallWithinGap": COUPLED["pointC"] - ours["wall"] < tol["wetGapK"], "steadyOk": abs(ours["wallSteady"] - live["wallSteadyC"]) < tol["steadyK"]})


def coupled_conversion(ctx):
    ours, live, tol = plate_raw(ctx), live_coupled(), stored()["tolerances"]
    return Outcome({"conversionOk": abs(ours["phaseChangeW"] - live["plateauW"]) / live["plateauW"] < tol["plateauRel"]})


def wall_below_water(ctx):
    return Outcome({"holds": all(wall <= water + 1e-9 for water, wall in plate_raw(ctx))})


def radiator_supply():
    path = ROOT / "🗂️catalog/🧱️components/panel-radiator/🔣️.json"
    regions = json.loads(path.read_text(encoding="utf-8"))["asset"]["thermal"]["regions"]
    return max(row["supplyTempC"] for region in regions for row in (region.get("hydronic") or {}).get("rows", []))


def radiator_below_supply(ctx):
    supply = radiator_supply()
    ours = plate_raw(ctx)
    return Outcome({pose: all(f["surface"] <= supply and f["steady"] <= supply for f in regions.values()) for pose, regions in ours.items()})


def radiator_output(ctx):
    ours = plate_raw(ctx)
    return Outcome({"upperWarmerThanMid": ours["upper"] > ours["mid"], "midWarmerThanLower": ours["mid"] > ours["lower"], "upperBelow75": ours["upper"] < 75, "watts": 1050 < ours["watts"] < 1300})


def vessels(ctx):
    tol = stored()["tolerances"]
    return Outcome({name: {"waterAtBoiling": v["water"] == 100, "wallBelowWater": 0 < 100 - v["wall"] < tol["wetGapK"]} for name, v in plate_raw(ctx).items()})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("plate-circuit-water", plate_circuit_water)
        .oracle("plate-response", plate_response)
        .oracle("plate-steady", plate_steady)
        .oracle("coupled-rows", coupled_rows)
        .oracle("coupled-plateau", coupled_plateau)
        .oracle("coupled-conversion", coupled_conversion)
        .oracle("wall-below-water", wall_below_water)
        .oracle("radiator-below-supply", radiator_below_supply)
        .oracle("radiator-output", radiator_output)
        .oracle("vessels", vessels)
    )


if __name__ == "__main__":
    document = build()
    if "--write" in sys.argv:
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    for p in document["plates"]:
        print(p["id"], round(p["waterC"], 2), round(p["steadyC"], 2), [round(x, 2) for x in p["responseC"]])
    e = document["coupled"]["expected"]
    print("coupled", round(e["crossingS"], 1), round(e["wallSteadyC"], 2), round(e["plateauW"], 1), [(round(r["waterC"], 2), round(r["wallC"], 2)) for r in e["rows"]])
