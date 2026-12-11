"""☁️ Independent oracle of the condensation layer: mixes saturated-ish exhaled air with ambient air by dry-air mass fraction using CoolProp humid-air enthalpy and humidity ratio, and finds the supersaturated mixture state (temperature, liquid water) by brentq on CoolProp's saturated humid air plus liquid-water enthalpy.

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.
"""
import json
import sys
from pathlib import Path

from CoolProp.CoolProp import HAPropsSI, PropsSI
from scipy.optimize import brentq

from semio_repo_test import Adapter, Outcome

from semio_repo_test import Adapter, Outcome

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "☁️condensation" / "🔣️.json"
K = 273.15


def liquid_h(t_k):
    return PropsSI("H", "T", t_k, "Q", 0, "Water") - PropsSI("H", "T", K + 0.01, "Q", 0, "Water")


def mix(fixture, ambient, f):
    p = fixture["pressurePa"]
    ex, am = fixture["exhaled"], ambient
    w_e = HAPropsSI("W", "T", ex["tempC"] + K, "P", p, "R", ex["relativeHumidity"])
    h_e = HAPropsSI("H", "T", ex["tempC"] + K, "P", p, "W", w_e)
    w_a = HAPropsSI("W", "T", am["tempC"] + K, "P", p, "R", am["relativeHumidity"])
    h_a = HAPropsSI("H", "T", am["tempC"] + K, "P", p, "W", w_a)
    wt = f * w_e + (1 - f) * w_a
    h = f * h_e + (1 - f) * h_a
    t_u = HAPropsSI("T", "H", h, "P", p, "W", wt)
    w_sat_u = HAPropsSI("W", "T", t_u, "P", p, "R", 1.0)
    rh_u = 2.0 if wt > w_sat_u else HAPropsSI("R", "T", t_u, "P", p, "W", wt)
    if rh_u <= 1:
        return {"tempC": t_u - K, "liquid": 0.0, "relativeHumidity": rh_u, "saturated": False}
    def residual(t):
        w_s = HAPropsSI("W", "T", t, "P", p, "R", 1.0)
        return HAPropsSI("H", "T", t, "P", p, "W", w_s) + (wt - w_s) * liquid_h(t) - h
    t_dew = HAPropsSI("T", "P", float(p), "W", float(wt), "R", 1.0)
    t = brentq(residual, t_u - 1e-6, t_dew + 1e-6, xtol=1e-12)
    w_s = HAPropsSI("W", "T", t, "P", p, "R", 1.0)
    return {"tempC": t - K, "liquid": wt - w_s, "relativeHumidity": 1.0, "saturated": True}


def compute(fixture):
    p = fixture["pressurePa"]
    out = {"mixing": [], "saturation": [], "ambient": []}
    for ambient in fixture["ambients"]:
        for f in fixture["fractions"]:
            out["mixing"].append({"ambientTempC": ambient["tempC"], "ambientRelativeHumidity": ambient["relativeHumidity"], "fraction": f, **mix(fixture, ambient, f)})
        w_a = HAPropsSI("W", "T", ambient["tempC"] + K, "P", p, "R", ambient["relativeHumidity"])
        out["ambient"].append({"tempC": ambient["tempC"], "humidityRatio": w_a, "enthalpy": HAPropsSI("H", "T", ambient["tempC"] + K, "P", p, "W", w_a)})
    for t in (0.5, 5, 10, 20, 34, 40):
        out["saturation"].append({"tempC": t, "humidityRatio": HAPropsSI("W", "T", t + K, "P", p, "R", 1.0), "enthalpy": HAPropsSI("H", "T", t + K, "P", p, "R", 1.0)})
    return out


def stored():
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def key(row):
    return f"{row['ambientTempC']:g}/{row['fraction']:g}"


def live_mixing(fixture):
    return [{"ambientTempC": a["tempC"], "ambientRelativeHumidity": a["relativeHumidity"], "fraction": f, **mix(fixture, a, f)} for a in fixture["ambients"] for f in fixture["fractions"]]


def saturation_humidity_ratio(ctx):
    fixture = stored()
    p = fixture["pressurePa"]
    return Outcome([{"tempC": s["tempC"], "withinTolerance": abs(HAPropsSI("W", "T", s["tempC"] + K, "P", p, "R", 1.0) / s["humidityRatio"] - 1) < 1e-9} for s in fixture["expected"]["saturation"]])


def saturated_enthalpy(ctx):
    fixture = stored()
    p = fixture["pressurePa"]
    return Outcome([{"tempC": s["tempC"], "withinTolerance": abs(HAPropsSI("H", "T", s["tempC"] + K, "P", p, "R", 1.0) - s["enthalpy"]) < 1e-3} for s in fixture["expected"]["saturation"]])


def mixing_line(ctx):
    fixture = stored()
    rows = live_mixing(fixture)
    reference = {key(r): r for r in fixture["expected"]["mixing"]}
    return Outcome({"rows": [{"mixture": key(r), "saturated": r["liquid"] > 0, "withinTolerance": abs(r["tempC"] - reference[key(r)]["tempC"]) < 1e-6 and abs(r["liquid"] - reference[key(r)]["liquid"]) < 1e-9} for r in rows], "moreThanTenCondense": sum(1 for r in rows if r["saturated"]) > 10})


def conservation(ctx):
    fixture = stored()
    p = fixture["pressurePa"]
    out = []
    for r in live_mixing(fixture):
        ex, am = fixture["exhaled"], {"tempC": r["ambientTempC"], "relativeHumidity": r["ambientRelativeHumidity"]}
        f = r["fraction"]
        w_e = HAPropsSI("W", "T", ex["tempC"] + K, "P", p, "R", ex["relativeHumidity"])
        w_a = HAPropsSI("W", "T", am["tempC"] + K, "P", p, "R", am["relativeHumidity"])
        h_e = HAPropsSI("H", "T", ex["tempC"] + K, "P", p, "W", w_e)
        h_a = HAPropsSI("H", "T", am["tempC"] + K, "P", p, "W", w_a)
        wt, h = f * w_e + (1 - f) * w_a, f * h_e + (1 - f) * h_a
        t = r["tempC"] + K
        w_s = HAPropsSI("W", "T", t, "P", p, "R", 1.0) if r["saturated"] else wt
        h_back = HAPropsSI("H", "T", t, "P", p, "W", w_s) + ((wt - w_s) * liquid_h(t) if r["saturated"] else 0.0)
        out.append({"mixture": key(r), "waterConserved": (wt - w_s > 0) if r["saturated"] else abs(HAPropsSI("W", "T", t, "P", p, "H", h) - wt) < 1e-9, "enthalpyConserved": abs(h_back - h) < 1e-3})
    return Outcome(out)


def cold_and_warm(ctx):
    fixture = stored()
    rows = {key(r): r for r in live_mixing(fixture)}
    return Outcome({"coldCondenses": rows["0/0.3"]["liquid"] > 0, "warmDry": rows["20/0.05"]["liquid"] == 0})


def adapter() -> Adapter:
    return Adapter("python").oracle("saturation-humidity-ratio", saturation_humidity_ratio).oracle("saturated-enthalpy", saturated_enthalpy).oracle("mixing-line", mixing_line).oracle("conservation", conservation).oracle("cold-and-warm", cold_and_warm)


def stored():
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def saturation_humidity_ratio(ctx):
    fx = stored()
    p = fx["pressurePa"]
    return Outcome({"states": len(fx["expected"]["saturation"]), "withinTolerance": all(abs(HAPropsSI("W", "T", s["tempC"] + K, "P", p, "R", 1.0) / s["humidityRatio"] - 1) < 1e-9 for s in fx["expected"]["saturation"])})


def saturation_enthalpy(ctx):
    fx = stored()
    p = fx["pressurePa"]
    return Outcome({"states": len(fx["expected"]["saturation"]), "withinTolerance": all(abs(HAPropsSI("H", "T", s["tempC"] + K, "P", p, "R", 1.0) - s["enthalpy"]) < 1e-6 for s in fx["expected"]["saturation"])})


def live_rows(fx):
    ambients = {(a["tempC"]): a for a in fx["ambients"]}
    return [(row, mix(fx, ambients[row["ambientTempC"]], row["fraction"])) for row in fx["expected"]["mixing"]]


def mixing_line(ctx):
    fx = stored()
    rows = live_rows(fx)
    return Outcome({
        "rows": len(rows),
        "withinTolerance": all(abs(live["tempC"] - row["tempC"]) < 1e-6 and abs(live["liquid"] - row["liquid"]) < 1e-9 for row, live in rows),
        "flagsAgree": all(live["saturated"] == row["saturated"] for row, live in rows),
        "manyCondense": sum(1 for _, live in rows if live["saturated"]) > 10,
    })


def conservation(ctx):
    fx = stored()
    p = fx["pressurePa"]
    water, energy = True, True
    for row, live in live_rows(fx):
        ex, am = fx["exhaled"], next(a for a in fx["ambients"] if a["tempC"] == row["ambientTempC"])
        f = row["fraction"]
        w_e = HAPropsSI("W", "T", ex["tempC"] + K, "P", p, "R", ex["relativeHumidity"])
        w_a = HAPropsSI("W", "T", am["tempC"] + K, "P", p, "R", am["relativeHumidity"])
        h_e = HAPropsSI("H", "T", ex["tempC"] + K, "P", p, "W", w_e)
        h_a = HAPropsSI("H", "T", am["tempC"] + K, "P", p, "W", w_a)
        wt, h = f * w_e + (1 - f) * w_a, f * h_e + (1 - f) * h_a
        t = live["tempC"] + K
        w_s = HAPropsSI("W", "T", t, "P", p, "R", 1.0) if live["saturated"] else wt
        water = water and abs(w_s + live["liquid"] - wt) < 1e-9
        energy = energy and abs(HAPropsSI("H", "T", t, "P", p, "W", w_s) + live["liquid"] * liquid_h(t) - h) < 1e-3
    return Outcome({"rows": len(fx["expected"]["mixing"]), "waterConserved": water, "enthalpyConserved": energy})


def cold_and_warm(ctx):
    fx = stored()
    def liquid(temp, fraction):
        return mix(fx, next(a for a in fx["ambients"] if a["tempC"] == temp), fraction)["liquid"]
    return Outcome({"coldCondenses": liquid(0, 0.3) > 0, "warmDry": liquid(20, 0.05) == 0})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("saturation-humidity-ratio", saturation_humidity_ratio)
        .oracle("saturation-enthalpy", saturation_enthalpy)
        .oracle("mixing-line", mixing_line)
        .oracle("conservation", conservation)
        .oracle("cold-and-warm", cold_and_warm)
    )


if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    computed = compute(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        assert all(abs(a["liquid"] - b["liquid"]) < 1e-9 for a, b in zip(computed["mixing"], fixture["expected"]["mixing"])), "drift"
    for row in computed["mixing"]:
        print("condensation:", row["ambientTempC"], row["fraction"], round(row["tempC"], 3), round(row["liquid"] * 1000, 4))
