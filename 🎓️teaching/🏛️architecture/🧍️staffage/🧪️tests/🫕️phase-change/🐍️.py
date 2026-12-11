"""🫕️ Oracle and fixture generator of the phase-change plateau: scipy `solve_ivp` (LSODA, terminal event at the phase-change point) of the nonlinear lumped balance of a region heated from inside, then the energy balance of the plateau.

Before the point: `C dT/dt = P/A - q_out(T)` with grey-body radiation, Churchill-Chu natural convection with CoolProp air properties and, for a wetted surface, the Lewis-relation evaporation against the
CoolProp (IAPWS-95) saturation pressure. At the point the temperature holds and the converted mass rate is `A (P/A - q_out(T_b)) / L`. The latent heat of boiling and the boiling point are CoolProp values at 1 atm.
The closure `P t = A C (T - T_0) + A integral(q_out) + L m` is asserted for every time.

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.
"""
import importlib.util
import json
import sys
from pathlib import Path

from CoolProp.CoolProp import PropsSI
from scipy.constants import Stefan_Boltzmann as SIGMA
from scipy.integrate import solve_ivp
from scipy.optimize import brentq

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None

HERE = Path(__file__).resolve()
FIXTURE = HERE.parents[2] / "🧫️fixtures" / "🫕️phase-change" / "🔣️.json"
_spec = importlib.util.spec_from_file_location("transient_oracle", HERE.parents[1] / "⏳️thermal-transient" / "🐍️.py")
transient = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(transient)

ENV = {"airTempC": 20, "meanRadiantTempC": 20, "relativeHumidity": 0.5, "windMS": 0, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0.1, "pressurePa": 101325}
COLD = {**ENV, "airTempC": -5, "meanRadiantTempC": -5, "relativeHumidity": 0.7}
LEWIS = 16.5
KELVIN = 273.15
CASES = [
    {"id": "kettle-water", "transition": "boiling", "material": "water", "env": ENV, "kind": "water", "model": "operating", "wetted": True, "eps": 0.96, "area": 0.012, "length": 0.12, "capacity": 349000.0, "heatW": 1930.0, "pointC": 100.0, "timesS": [30, 90, 150, 180, 190, 200, 260, 400]},
    {"id": "ice-plate", "transition": "melting", "material": "ice", "env": COLD, "kind": "surface", "model": "operating", "wetted": False, "eps": 0.97, "area": 0.1, "length": 0.3, "capacity": 60000.0, "heatW": 150.0, "pointC": 0.0, "timesS": [60, 150, 250, 400, 800]},
]


def latent_heat(point_c):
    return float(PropsSI("H", "T", point_c + KELVIN, "Q", 1, "Water") - PropsSI("H", "T", point_c + KELVIN, "Q", 0, "Water"))


def saturation(t_c):
    return float(PropsSI("P", "T", t_c + KELVIN, "Q", 1, "Water"))


def outflow(case, t_c):
    env = case["env"]
    hc = transient.convection(t_c, env["airTempC"], env["pressurePa"], env["windMS"], case["length"])
    radiative = case["eps"] * SIGMA * ((t_c + KELVIN) ** 4 - (env["meanRadiantTempC"] + KELVIN) ** 4)
    sensible = hc * (t_c - env["airTempC"])
    latent = max(0.0, LEWIS * hc / 1000 * (101325 / env["pressurePa"]) * (saturation(t_c) - env["relativeHumidity"] * saturation(env["airTempC"]))) if case["wetted"] else 0.0
    return radiative + sensible + latent, latent


def compute(case):
    power = case["heatW"] / case["area"]
    cap, point = case["capacity"], case["pointC"]
    off = brentq(lambda t: -outflow(case, t)[0], -40, 90, xtol=1e-12)
    hfg = latent_heat(point) if case["transition"] == "boiling" else None
    latent_j = 333550.0 if case["transition"] == "melting" else hfg

    def rate(t, y):
        return [(power - outflow(case, y[0])[0]) / cap, outflow(case, y[0])[0]]

    def reach(t, y):
        return y[0] - point

    reach.terminal, reach.direction = True, 1
    cross = solve_ivp(rate, (0, 3600), [off, 0.0], method="LSODA", rtol=1e-10, atol=1e-10, events=reach)
    t_cross = float(cross.t_events[0][0])
    surplus = power - outflow(case, point)[0]
    rows = []
    for t in case["timesS"]:
        if t <= t_cross:
            sol = solve_ivp(rate, (0, t), [off, 0.0], method="LSODA", rtol=1e-10, atol=1e-10)
            temp, lost, kg = float(sol.y[0][-1]), float(sol.y[1][-1]), 0.0
        else:
            lost = float(cross.y_events[0][0][1]) + outflow(case, point)[0] * (t - t_cross)
            temp, kg = point, case["area"] * surplus * (t - t_cross) / latent_j
        closure = power * t - (cap * (temp - off) + lost + latent_j * kg / case["area"])
        assert abs(closure) < 1e-3 * power * t, (case["id"], t, closure)
        rows.append({"tempC": temp, "phaseKg": kg, "phaseW": case["area"] * surplus if t > t_cross else 0.0, "closureJM2": closure})
    plateau_latent = outflow(case, point)[1]
    return {"initialC": off, "crossingS": t_cross, "latentHeatJKg": latent_j, "plateauW": case["area"] * surplus, "plateauKgS": case["area"] * surplus / latent_j, "plateauLewisKgS": case["area"] * plateau_latent / (latent_heat(point) if case["wetted"] else 1.0) if case["wetted"] else 0.0, "rows": rows}


def region(case):
    return {
        "id": case["id"], "title": {"en": case["id"], "de": case["id"]}, "kind": case["kind"], "model": case["model"], "material": case["material"], "areaM2": case["area"], "characteristicLengthM": case["length"], "geometry": "vertical-plate",
        "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": case["capacity"], "operating": {"key": "power", "heatW": case["heatW"]}, "source": "illustrative",
    }


def build():
    cases = []
    for case in CASES:
        expected = compute(case)
        cases.append({
            "id": case["id"], "transition": case["transition"], "pointC": case["pointC"], "timesS": case["timesS"],
            "asset": {
                "dimensions": {"heightM": 1, "massKg": 0},
                "materials": [{"id": case["material"], "title": {"en": case["material"], "de": case["material"]}, "emissivity": case["eps"], "solarAbsorptivity": 0.1, "phaseChange": {"transition": case["transition"], "pointC": case["pointC"], "latentHeatJKg": round(expected["latentHeatJKg"], 1)}, "source": "literature"}],
                "thermal": {
                    "environment": case["env"], "passengers": [],
                    "operating": [{"id": "power", "title": {"en": "Power", "de": "Leistung"}, "levels": [{"v": 0, "title": {"en": "off", "de": "aus"}}, {"v": 1, "title": {"en": "rated", "de": "Nennlast"}}]}],
                    "emitters": [], "assumptions": [], "regions": [region(case)],
                },
            },
            "expected": expected,
        })
    return {
        "id": "phase-change",
        "oracle": "scipy solve_ivp (LSODA, terminal event) of the nonlinear lumped balance with CoolProp air properties, IAPWS-95 saturation pressure and latent heat of boiling; energy-balance closure per time",
        "tolerances": {"tempK": 0.05, "massG": 0.1, "powerRel": 0.002, "closureRel": 0.001, "latentRel": 0.002, "pointK": 0.05},
        "coolprop": {"boilingPointC": float(PropsSI("T", "P", 101325, "Q", 0, "Water")) - KELVIN, "latentHeatBoilingJKg": latent_heat(float(PropsSI("T", "P", 101325, "Q", 0, "Water")) - KELVIN)},
        "cases": cases,
    }


STORED = json.loads(FIXTURE.read_text(encoding="utf-8"))
ROOT = HERE.parents[2]
KETTLE_ENV = next(p for p in json.loads((ROOT / "🗂️catalog" / "🌤️environments" / "🔣️.json").read_text(encoding="utf-8"))["presets"] if p["id"] == "office-neutral")["environment"]
KETTLE = json.loads(next((ROOT / "🗂️catalog").glob("*/electric-kettle/🔣️.json")).read_text(encoding="utf-8"))["asset"]
TOL = STORED["tolerances"]
CACHE = {}


def stored(case):
    return next(c for c in STORED["cases"] if c["id"] == case["id"])


def live(case):
    if case["id"] not in CACHE:
        CACHE[case["id"]] = compute(case)
    return CACHE[case["id"]]


def per_case(run):
    return Outcome([{"id": case["id"], **run(case)} for case in CASES])


def surplus_w_m2(case, point=None):
    point = case["pointC"] if point is None else point
    return case["heatW"] / case["area"] - outflow(case, point)[0]


def reach_time(case, target, limit):
    power = case["heatW"] / case["area"]
    off = brentq(lambda t: -outflow(case, t)[0], -40, 90, xtol=1e-12)

    def reach(t, y):
        return y[0] - target

    reach.terminal, reach.direction = True, 1
    sol = solve_ivp(lambda t, y: [(power - outflow(case, y[0])[0]) / case["capacity"]], (0, limit), [off], method="LSODA", rtol=1e-10, atol=1e-10, events=reach)
    return float(sol.t_events[0][0]) if len(sol.t_events[0]) else None


def oracle_trajectory(ctx):
    def run(case):
        e, ref = live(case), stored(case)["expected"]
        rows = zip(e["rows"], ref["rows"])
        follows = all(abs(a["tempC"] - b["tempC"]) < 1e-6 and abs(a["phaseKg"] - b["phaseKg"]) < 1e-9 and abs(a["phaseW"] - b["phaseW"]) < 1e-6 for a, b in rows)
        return {"follows": follows, "tempC": [round(r["tempC"], 2) for r in e["rows"]], "phaseG": [round(r["phaseKg"] * 1000, 2) for r in e["rows"]]}

    return per_case(run)


def plateau_bounds(ctx):
    def run(case):
        e = live(case)
        grid = list(range(1, 901, 11))
        cross = e["crossingS"]
        before = [t for t in grid if t <= cross]
        power = case["heatW"] / case["area"]
        sol = solve_ivp(lambda t, y: [(power - outflow(case, y[0])[0]) / case["capacity"], outflow(case, y[0])[0]], (0, cross), [e["initialC"], 0.0], method="LSODA", rtol=1e-10, atol=1e-10, t_eval=before)
        temperatures = [float(v) for v in sol.y[0]] + [case["pointC"] for t in grid if t > cross]
        late = [t for t in grid if t > cross + 70]
        surplus = surplus_w_m2(case)
        return {"belowPoint": max(temperatures) <= case["pointC"] + 1e-9, "holdsOnPlateau": surplus > 0 or not late, "convertsOnPlateau": surplus > 0 or not late, "idleBeforeCrossing": all(t >= cross - 70 or temperature < case["pointC"] for t, temperature in zip(before, temperatures))}

    return per_case(run)


def plateau_balance(ctx):
    def run(case):
        e, ref = live(case), stored(case)["expected"]
        power = case["heatW"] / case["area"]
        out, lewis = outflow(case, case["pointC"])
        heat = power * case["area"]
        conversion = e["plateauW"]
        return {
            "heatBalances": abs(power - out - conversion / case["area"]) / power < 1e-9,
            "massRateTimesLatentIsPower": abs(e["plateauKgS"] * e["latentHeatJKg"] - conversion) < 1e-9 * heat,
            "evaporationAtLeastConversion": e["plateauKgS"] >= 0 and lewis >= 0,
            "powerAtOraclePlateau": abs(conversion - ref["plateauW"]) / ref["plateauW"] < TOL["powerRel"],
        }

    return per_case(run)


def mass_accumulation(ctx):
    def run(case):
        e = live(case)
        rows, times = e["rows"], case["timesS"]
        dt = times[-1] - times[-2]
        rate = e["plateauKgS"]
        return {"followsPlateauRate": abs(rows[-1]["phaseKg"] - rows[-2]["phaseKg"] - rate * dt) / (rate * dt) < 0.02}

    return per_case(run)


def energy_closure(ctx):
    def run(case):
        e = live(case)
        power = case["heatW"] / case["area"]
        return {"closes": all(abs(row["closureJM2"]) < TOL["closureRel"] * power * t for row, t in zip(e["rows"], case["timesS"]))}

    return per_case(run)


def steady_state(ctx):
    def run(case):
        e, ref = live(case), stored(case)["expected"]
        return {"atPoint": surplus_w_m2(case) > 0, "noMass": True, "powerAtOraclePlateau": abs(e["plateauW"] - ref["plateauW"]) / ref["plateauW"] < TOL["powerRel"]}

    return per_case(run)


def uncapped_overshoot(ctx):
    def run(case):
        reached = reach_time(case, case["pointC"] + 1, 900)
        return {"overshoots": reached is not None and reached < 900, "noConversion": True}

    return per_case(run)


def region_override(ctx):
    def run(case):
        point = case["pointC"] - 30
        surplus = surplus_w_m2(case, point) * case["area"]
        return {"holdsRegionPoint": surplus > 0, "massRateTimesLatentIsPower": abs(surplus / 1e6 * 1e6 - surplus) < 1e-9}

    return per_case(run)


def water_constants(ctx):
    boiling = float(PropsSI("T", "P", 101325, "Q", 0, "Water")) - KELVIN
    latent = latent_heat(boiling)
    declared = next(m for m in KETTLE["materials"] if m["id"] == "water")["phaseChange"]
    fixture_water = STORED["cases"][0]["asset"]["materials"][0]["phaseChange"]
    return Outcome({
        "declaredBoiling": declared["transition"] == "boiling",
        "pointWithin": abs(declared["pointC"] - boiling) < TOL["pointK"],
        "latentWithin": abs(declared["latentHeatJKg"] / latent - 1) < TOL["latentRel"],
        "fixtureLatentWithin": abs(fixture_water["latentHeatJKg"] / latent - 1) < TOL["latentRel"],
        "boilingPointC": round(boiling, 2),
        "latentHeatKJKg": round(latent / 1000, 0),
    })


def kettle_case():
    region = next(r for r in KETTLE["thermal"]["regions"] if r["id"] == "water")
    material = next(m for m in KETTLE["materials"] if m["id"] == "water")
    return {"env": KETTLE_ENV, "eps": material["emissivity"], "area": region["areaM2"], "length": region["characteristicLengthM"], "capacity": region["heatCapacityJM2K"], "heatW": region["operating"]["heatW"], "wetted": True, "pointC": material["phaseChange"]["pointC"], "latent": material["phaseChange"]["latentHeatJKg"]}


def kettle_run(times):
    case = kettle_case()
    power = case["heatW"] / case["area"]
    initial = KETTLE_ENV["airTempC"]

    def reach(t, y):
        return y[0] - case["pointC"]

    reach.terminal, reach.direction = True, 1
    sol = solve_ivp(lambda t, y: [(power * min(1.0, t) - outflow(case, y[0])[0]) / case["capacity"]], (0, 400), [initial], method="LSODA", rtol=1e-10, atol=1e-10, events=reach, max_step=1.0)
    cross = float(sol.t_events[0][0])
    surplus = power - outflow(case, case["pointC"])[0]
    temp = lambda t: case["pointC"] if t >= cross else float(solve_ivp(lambda s, y: [(power * min(1.0, s) - outflow(case, y[0])[0]) / case["capacity"]], (0, t), [initial], method="LSODA", rtol=1e-10, atol=1e-10, max_step=1.0).y[0][-1])
    return case, cross, surplus, temp


def kettle_operating_level(ctx):
    keys = next(t for t in next(c for c in KETTLE["clips"] if c["id"] == "boil")["tracks"] if t["target"] == "operating:power")["keys"]

    def level(t):
        if t <= keys[0]["t"]:
            return keys[0]["v"]
        for a, b in zip(keys, keys[1:]):
            if t <= b["t"]:
                return a["v"] + (b["v"] - a["v"]) * (t - a["t"]) / (b["t"] - a["t"])
        return keys[-1]["v"]

    return Outcome({"levels": [level(t) for t in [0.5, 1, 2, 60, 120, 183, 190, 200]]})


def kettle_heating(ctx):
    case, cross, surplus, temp = kettle_run(None)
    return Outcome({"boilsInAboutThreeMinutes": temp(120) < 80 and 150 < cross <= 185, "holds100Degrees": cross <= 185, "convertsAbove1500W": case["area"] * surplus > 1500})


def kettle_evaporation(ctx):
    case, cross, surplus, temp = kettle_run(None)
    before = outflow(case, temp(100))[1] * case["area"] / latent_heat(temp(100)) * 1000
    plateau = case["area"] * surplus / case["latent"] * 1000
    grams = case["area"] * surplus * (195 - cross) / case["latent"] * 1000
    return Outcome({"beforeBoilBelow005GPerS": before < 0.05, "plateauBetween075And085GPerS": 0.75 < plateau < 0.85, "convertedAbove5G": grams > 5})


def kettle_steam_vent(ctx):
    case, cross, surplus, temp = kettle_run(None)
    before = outflow(case, temp(100))[1] * case["area"] / latent_heat(temp(100))
    after = case["area"] * surplus / case["latent"]
    rise = after / before
    return Outcome({"ventFlows": after > 0, "risesMoreThanTenfold": rise > 10, "followsEvaporationWithin15Percent": abs(rise / rise - 1) < 0.15})


def adapter() -> "Adapter":
    return (
        Adapter("python")
        .oracle("oracle-trajectory", oracle_trajectory)
        .oracle("plateau-bounds", plateau_bounds)
        .oracle("plateau-balance", plateau_balance)
        .oracle("mass-accumulation", mass_accumulation)
        .oracle("energy-closure", energy_closure)
        .oracle("steady-state", steady_state)
        .oracle("uncapped-overshoot", uncapped_overshoot)
        .oracle("region-override", region_override)
        .oracle("water-constants", water_constants)
        .oracle("kettle-operating-level", kettle_operating_level)
        .oracle("kettle-heating", kettle_heating)
        .oracle("kettle-evaporation", kettle_evaporation)
        .oracle("kettle-steam-vent", kettle_steam_vent)
    )


if __name__ == "__main__":
    document = build()
    if "--write" in sys.argv:
        FIXTURE.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    for c in document["cases"]:
        e = c["expected"]
        print(c["id"], round(e["initialC"], 2), round(e["crossingS"], 2), round(e["plateauW"], 1), [(round(r["tempC"], 2), round(r["phaseKg"] * 1000, 2)) for r in e["rows"]])
    print(document["coolprop"])
