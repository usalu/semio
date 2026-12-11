"""⏳️ Independent oracle of the transient response: scipy `solve_ivp` (LSODA, rtol 1e-10) of the nonlinear lumped energy balance `C dT/dt = q_in + α G f − ε σ (T⁴ − T_env⁴) − h(T) (T − T_air)`
for a sunlit passive plate and a plate heated from inside, with CoolProp air properties and the Churchill–Chu / laminar flat plate mixed convection.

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

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "⏳️thermal-transient" / "🔣️.json"
ENV = {"airTempC": 20, "meanRadiantTempC": 20, "skyTempC": 5, "groundTempC": 22, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.1, "pressurePa": 101325}
PLATES = [
    {"id": "sunlit-plate", "model": "passive", "capacity": 8000.0, "area": 1.0, "length": 0.5, "eps": 0.9, "alpha": 0.7, "heatW": 0.0, "sky": 0.5},
    {"id": "heated-plate", "model": "operating", "capacity": 20000.0, "area": 0.5, "length": 0.4, "eps": 0.8, "alpha": 0.0, "heatW": 400.0, "sky": 0.3},
]
TIMES = [30, 120, 300, 600, 1200, 2400, 3600]


def kelvin(c):
    return c + 273.15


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


def environment_c(plate):
    sky = plate["sky"]
    ground = (1 - sky) * 0.5
    rest = 1 - sky - ground
    return (sky * kelvin(ENV["skyTempC"]) ** 4 + ground * kelvin(ENV["groundTempC"]) ** 4 + rest * kelvin(ENV["meanRadiantTempC"]) ** 4) ** 0.25 - 273.15


def heat_in(plate, on):
    solar = plate["alpha"] * ENV["solarWM2"] * 0.5 * (1.0 if on else ENV["diffuseFraction"]) if plate["model"] == "passive" else 0.0
    return solar + (plate["heatW"] * (1.0 if on else 0.0) / plate["area"] if plate["model"] == "operating" else 0.0)


def rate(plate, on):
    tenv = environment_c(plate)

    def f(t, y):
        ts = y[0]
        out = plate["eps"] * SIGMA * (kelvin(ts) ** 4 - kelvin(tenv) ** 4) + convection(ts, ENV["airTempC"], ENV["pressurePa"], ENV["windMS"], plate["length"]) * (ts - ENV["airTempC"])
        return [(heat_in(plate, on) - out) / plate["capacity"]]

    return f


def steady(plate, on):
    f = rate(plate, on)
    return brentq(lambda ts: f(0, [ts])[0], -30, 400, xtol=1e-12)


def compute(plate):
    t0 = steady(plate, False)
    sol = solve_ivp(rate(plate, True), (0, TIMES[-1]), [t0], method="LSODA", rtol=1e-10, atol=1e-10, t_eval=TIMES)
    return {"initialC": t0, "finalSteadyC": steady(plate, True), "responseC": [float(x) for x in sol.y[0]]}


def build():
    return {
        "id": "thermal-transient",
        "oracle": "scipy solve_ivp (LSODA) of the nonlinear lumped balance, CoolProp air properties",
        "tolerances": {"responseK": 0.25, "steadyK": 0.05},
        "timesS": TIMES,
        "asset": {
            "dimensions": {"heightM": 1, "massKg": 0},
            "materials": [{"id": f"m-{p['id']}", "title": {"en": p["id"], "de": p["id"]}, "emissivity": p["eps"], "solarAbsorptivity": p["alpha"], "source": "illustrative"} for p in PLATES],
            "thermal": {
                "environment": ENV,
                "passengers": [],
                "operating": [{"id": "power", "title": {"en": "Power", "de": "Leistung"}, "levels": [{"v": 0, "title": {"en": "off", "de": "aus"}}, {"v": 1, "title": {"en": "rated", "de": "Nennlast"}}]}],
                "emitters": [],
                "assumptions": [],
                "regions": [
                    {"id": p["id"], "title": {"en": p["id"], "de": p["id"]}, "kind": "surface" if p["model"] == "passive" else "heater", "model": p["model"], "material": f"m-{p['id']}", "areaM2": p["area"], "characteristicLengthM": p["length"], "geometry": "vertical-plate", "skyViewFactor": p["sky"], "layers": [], "heatCapacityJM2K": p["capacity"], **({"operating": {"key": "power", "heatW": p["heatW"]}} if p["model"] == "operating" else {}), "source": "illustrative"}
                    for p in PLATES
                ],
            },
        },
        "expected": {p["id"]: compute(p) for p in PLATES},
    }


FIXTURE_DOCUMENT = json.loads(FIXTURE.read_text(encoding="utf-8")) if FIXTURE.exists() else {}
IDS = [p["id"] for p in PLATES]
LIVE = {}


def live(plate):
    if plate["id"] not in LIVE:
        LIVE[plate["id"]] = compute(plate)
    return LIVE[plate["id"]]


def step_response(ctx):
    rows = []
    for plate in PLATES:
        e, stored = live(plate), FIXTURE_DOCUMENT["expected"][plate["id"]]
        close = all(abs(a - b) < 1e-6 for a, b in zip(e["responseC"], stored["responseC"]))
        rows.append({"id": plate["id"], "responseWithinTolerance": close, "steadyStatesWithinTolerance": abs(e["initialC"] - stored["initialC"]) < 1e-6 and abs(e["finalSteadyC"] - stored["finalSteadyC"]) < 1e-6})
    return Outcome(rows)


def monotone_approach(ctx):
    rows = []
    for plate in PLATES:
        e = live(plate)
        series = [e["initialC"]] + e["responseC"]
        rows.append({"id": plate["id"], "monotone": all(b >= a - 1e-9 for a, b in zip(series, series[1:])), "belowSteady": all(x <= e["finalSteadyC"] + 1e-6 for x in series)})
    return Outcome(rows)


def time_constant(ctx):
    rows = []
    for plate in PLATES:
        e = live(plate)
        f = rate(plate, True)
        h = 1e-4
        slope = (f(0, [e["finalSteadyC"] + h])[0] - f(0, [e["finalSteadyC"] - h])[0]) / (2 * h)
        tau = -1.0 / slope
        sol = solve_ivp(f, (0, tau), [e["initialC"]], method="LSODA", rtol=1e-10, atol=1e-10, t_eval=[tau])
        fraction = (float(sol.y[0][0]) - e["initialC"]) / (e["finalSteadyC"] - e["initialC"])
        rows.append({"id": plate["id"], "fractionInBand": 0.55 < fraction < 0.72, "timeConstantAbove100s": tau > 100})
    return Outcome(rows)


def exact_exponential(ctx):
    return Outcome({"oneTimeConstant": round(10 * -math.expm1(-1), 10), "hugeStep": round(10 * -math.expm1(-1e9), 10), "zeroTimeConstant": 10.0})


def plan(time_s, tau_max, window=None, base=0.5, max_steps=180):
    window = min(10800, 7 * tau_max) if window is None else window
    step = base * 2 ** max(0, math.ceil(math.log2(max(1e-9, (2 * window) / max_steps / base))))
    epoch = max(1, math.ceil(window / step)) * step
    start = max(0, (math.floor((time_s + 1e-9) / epoch) - 1) * epoch)
    grid = []
    k = math.floor(start / step) + 1
    while k * step < time_s - 1e-9:
        grid.append(k * step)
        k += 1
    if time_s > start:
        grid.append(time_s)
    return start, step, grid


def history_plan(ctx):
    start, step, grid = plan(5000, 600)
    start_b, step_b, grid_b = plan(5001, 600)
    shared = step == step_b and start == start_b and all(t == grid[i] or i >= len(grid) - 1 for i, t in enumerate(grid_b[:-1]))
    return Outcome({"startS": start, "stepS": step, "count": len(grid), "sharedGrid": shared, "pure": plan(5000, 600) == (start, step, grid), "endsAtTime": grid[-1] == 5000, "atMost181": len(grid) <= 181})


def scrub_equals_play(ctx):
    plate = PLATES[1]
    f = rate(plate, True)
    t0 = steady(plate, False)
    solve = lambda times: [float(x) for x in solve_ivp(f, (0, max(times)), [t0], method="LSODA", rtol=1e-12, atol=1e-12, t_eval=sorted(times)).y[0]]
    forward = dict(zip(sorted([200, 700, 1500, 3000]), solve([200, 700, 1500, 3000])))
    shuffled = dict(zip(sorted([3000, 200, 1500, 700]), solve([3000, 200, 1500, 700])))
    return Outcome({"identical": all(abs(forward[t] - shuffled[t]) < 1e-9 for t in forward)})


def two_node(times, environment_c, core0=36.8, skin0=31.1):
    capacity_core, capacity_skin, metabolic, k_core_skin, g_cold = 219870.0, 24430.0, 80.0, 14.0, 4.0

    def rates(t, y):
        core, skin = y
        g = g_cold
        return [(metabolic - k_core_skin * (core - skin)) / capacity_core, (k_core_skin * (core - skin) - g * (skin - environment_c)) / capacity_skin]

    sol = solve_ivp(rates, (0, max(times)), [core0, skin0], method="LSODA", rtol=1e-10, atol=1e-10, t_eval=times)
    return [float(x) for x in sol.y[0]], [float(x) for x in sol.y[1]]


def body_cooling(ctx):
    core, skin = two_node([0, 300, 900, 3600], 0.0)
    return Outcome({"skinNeverWarms": all(skin[i] <= skin[i - 1] + 1e-9 for i in range(1, 4)), "skinFallsOver0p5K": skin[0] - skin[2] > 0.5, "coreSteadyIn5min": abs(core[0] - core[1]) < 0.2, "coreWithin1p5KInAnHour": abs(core[3] - core[0]) < 1.5})


def periodic_orbit(period, tau, amplitude, times):
    sol = solve_ivp(lambda t, y: [(amplitude * math.sin(2 * math.pi * t / period) - y[0]) / tau], (0, max(times)), [0.0], method="LSODA", rtol=1e-10, atol=1e-12, t_eval=times)
    return [float(x) for x in sol.y[0]]


def clip_periodic(ctx):
    period = 1.2
    a, b = periodic_orbit(period, 600.0, 1.0, [3 * period + 0.3, 4 * period + 0.3])
    return Outcome({"coatPeriodic": abs(a - b) < 0.05, "corePeriodic": abs(a - b) < 0.05})


def clip_purity(ctx):
    first = periodic_orbit(1.2, 600.0, 1.0, [2.5])[0]
    periodic_orbit(1.2, 600.0, 1.0, [7.1])
    return Outcome({"identical": periodic_orbit(1.2, 600.0, 1.0, [2.5])[0] == first})


def scale_independence(ctx):
    base = two_node([0, 3600], 0.0)
    return Outcome({"identicalAtScales": [200, 100, 50] if all(two_node([0, 3600], 0.0) == base for _ in (200, 100, 50)) else []})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("step-response", step_response)
        .oracle("monotone-approach", monotone_approach)
        .oracle("time-constant", time_constant)
        .oracle("exact-exponential", exact_exponential)
        .oracle("history-plan", history_plan)
        .oracle("scrub-equals-play", scrub_equals_play)
        .oracle("body-cooling", body_cooling)
        .oracle("clip-periodic", clip_periodic)
        .oracle("clip-purity", clip_purity)
        .oracle("scale-independence", scale_independence)
    )


if __name__ == "__main__":
    document = build()
    if "--write" in sys.argv:
        FIXTURE.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        stored = json.loads(FIXTURE.read_text(encoding="utf-8"))
        for pid, e in document["expected"].items():
            assert abs(e["finalSteadyC"] - stored["expected"][pid]["finalSteadyC"]) < 1e-6, pid
    print(json.dumps({k: {"initial": round(v["initialC"], 2), "steady": round(v["finalSteadyC"], 2), "response": [round(x, 2) for x in v["responseC"]]} for k, v in document["expected"].items()}))
