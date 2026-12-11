"""💧️ Independent oracle of the vapour pressure case: IAPWS-95 saturation pressure and humid-air humidity ratio from CoolProp, the deviation of the Buck (1996) Magnus form against them.

The saturation pressures are cross-checked against psychrolib (ASHRAE Handbook, Hyland-Wexler) within 0.3 %.

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.
"""
import json
import math
import sys
from pathlib import Path

from CoolProp.CoolProp import PropsSI
from CoolProp.HumidAirProp import HAPropsSI
import psychrolib

from semio_repo_test import Adapter, Outcome

psychrolib.SetUnitSystem(psychrolib.SI)

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "💧️vapour-pressure" / "🔣️.json"


def compute(fixture):
    h = fixture["humidity"]
    saturation = [{"tempC": t, "pascal": PropsSI("P", "T", t + 273.15, "Q", 0, "Water")} for t in fixture["temperaturesC"]]
    specific = []
    for t in h["temperaturesC"]:
        w = HAPropsSI("W", "T", t + 273.15, "P", h["pressurePa"], "R", h["relativeHumidity"])
        specific.append({"tempC": t, "specificHumidity": w / (1 + w), "vapourPressurePa": h["relativeHumidity"] * PropsSI("P", "T", t + 273.15, "Q", 0, "Water")})
    for row in saturation:
        assert abs(psychrolib.GetSatVapPres(row["tempC"]) / row["pascal"] - 1) < 0.003, row
    return {"saturation": saturation, "specific": specific}


def buck(t):
    return 611.21 * math.exp((18.678 - t / 234.5) * (t / (257.14 + t)))


def deviation(value):
    return round(value, 6) + 0.0


def saturation_iapws(ctx):
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    rows = []
    for t in fixture["temperaturesC"]:
        reference = PropsSI("P", "T", t + 273.15, "Q", 0, "Water")
        assert abs(psychrolib.GetSatVapPres(t) / reference - 1) < 0.003, t
        rows.append({"tempC": t, "deviation": deviation(buck(t) / reference - 1), "within": abs(buck(t) / reference - 1) < fixture["tolerances"]["relative"]})
    return Outcome(rows)


def monotonic(ctx):
    values = [buck(-20 + 0.5 * k) for k in range(161)]
    return Outcome({"rising": all(b > a for a, b in zip([0.0] + values, values)), "samples": len(values)})


def humidity_conversion(ctx):
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    h = fixture["humidity"]
    rows = []
    for t in h["temperaturesC"]:
        w = HAPropsSI("W", "T", t + 273.15, "P", h["pressurePa"], "R", h["relativeHumidity"])
        pv_ref = h["relativeHumidity"] * PropsSI("P", "T", t + 273.15, "Q", 0, "Water")
        pv = h["relativeHumidity"] * buck(t)
        q = 0.622 * pv / (h["pressurePa"] - 0.378 * pv)
        rows.append({"tempC": t, "vapourDeviation": deviation(pv / pv_ref - 1), "humidityDeviation": deviation(q / (w / (1 + w)) - 1)})
    return Outcome(rows)


def adapter() -> Adapter:
    return Adapter("python").oracle("saturation-iapws", saturation_iapws).oracle("monotonic", monotonic).oracle("humidity-conversion", humidity_conversion)


if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    computed = compute(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        for a, b in zip(computed["saturation"], fixture["expected"]["saturation"]):
            assert abs(a["pascal"] - b["pascal"]) <= 1e-9 * a["pascal"], a
    print(json.dumps(computed))
