"""🌱️ Independent NumPy accumulated-heat comparison for house phenology."""
import json
from pathlib import Path
import numpy as np
from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🌱️house-phenology" / "🔣️.json"

def shifts(ctx):
    cases = json.loads(FIXTURE.read_text(encoding="utf-8"))["shift"]
    result = []
    for case in cases:
        start = case["start"]
        target = np.maximum(0, np.full(365, case["normalC"]) - 5).cumsum()[start - 1]
        if target <= 0:
            result.append(0)
            continue
        warmth = np.maximum(0, np.full(365, case["actualC"]) - 5).cumsum()
        days = np.arange(max(1, start - 28), min(365, start + 28) + 1)
        nearest = min(days, key=lambda day: (abs(warmth[day - 1] - target), abs(day - start), day))
        result.append(int(nearest - start))
    return Outcome(result)

def states(ctx):
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    plants = json.loads((ROOT / "🔨️modules" / "🗂️catalog" / "🏠️house" / "🌍️context" / "🔣️.json").read_text(encoding="utf-8"))
    lengths = np.array([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])
    starts = np.r_[1, 1 + np.cumsum(lengths)[:-1]]
    def quantize(value):
        return float(np.floor(np.clip(value, 0, 1) * 4 + .5) / 4)
    def blend(a, b, amount):
        first = np.array([int(a[i:i + 2], 16) for i in (1, 3, 5)])
        second = np.array([int(b[i:i + 2], 16) for i in (1, 3, 5)])
        return "#" + "".join(f"{int(value):02x}" for value in np.floor(first * (1 - amount) + second * amount + .5))
    result = []
    for case in fixture["states"]:
        plant = plants[case["site"]]["garden"]["plants"][case["slot"]]
        day = case["day"]
        first, last = min(plant["bloomMonths"]), max(plant["bloomMonths"])
        start, end = int(starts[first - 1]), int(starts[last - 1] + lengths[last - 1] - 1)
        relative = day - 365 if start - 45 < 1 and day > 320 else day
        rise = quantize((relative - (start - 45)) / 30)
        bulb = plant.get("foliageCycle") == "spring-bulb"
        fade = quantize((relative - (end + 42 if bulb else 280)) / (28 if bulb else 42))
        leaf = quantize(rise * (1 - fade))
        foliage = 1 if plant["habit"] == "evergreen" else quantize(.25 + .75 * leaf) if plant["habit"] == "grass" or (plant["habit"] == "forb" and not bulb) else leaf
        flower = 0 if day < start or day > end else quantize(min((day - start + 1) / 14, (end - day + 1) / 14))
        color = plant["summerColor"] if plant["habit"] == "evergreen" else blend(blend(blend(plant["winterColor"], plant["summerColor"], rise), plant["autumnColor"], quantize(fade * 2)), plant["winterColor"], quantize((fade - .5) * 2))
        result.append({"color": color, "foliage": foliage, "flowering": flower > 0, "flowerProgress": flower})
    return Outcome(result)

def adapter() -> Adapter:
    return Adapter("python").oracle("house-phenology-shift", shifts).oracle("house-phenology-states", states)
