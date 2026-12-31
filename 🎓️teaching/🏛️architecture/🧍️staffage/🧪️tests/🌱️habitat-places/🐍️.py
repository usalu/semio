"""🧮️ Independent oracle of the habitat places case: the daily climate from scipy (see the daily climate case), yearly figures with numpy, native regions with shapely.

Run `.venv/bin/python 🐍️.py` from any folder; the repo test runner imports `adapter()`.
"""
import importlib.util
import json
from pathlib import Path

import numpy as np
from shapely.geometry import Point, Polygon

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "🗂️catalog"
MONTHS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def daily_curves():
    spec = importlib.util.spec_from_file_location("daily_climate_oracle", ROOT / "🧪️tests" / "🌦️daily-climate" / "🐍️.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def figures(normals, curves):
    low, high, rain = curves.curve(normals["minC"]), curves.curve(normals["maxC"]), curves.amounts(normals["precipitationMm"])
    rain = np.maximum(rain, 0)
    mean = (low + high) / 2
    monthly = [part.mean() for part in np.split(mean, np.cumsum(MONTHS)[:-1])]
    hours = mean[:, None] + np.cos((np.arange(24) - 15) * np.pi / 12) * (high - low)[:, None] / 2
    chill = np.select([(hours >= 0) & (hours <= 9), (hours >= -2) & (hours <= 12.5)], [1.0, 0.5], 0.0).mean(axis=1)
    return {"chill": chill.sum(), "warmth": np.maximum(0, mean - 5).sum(), "warmest": max(monthly), "coldest": min(monthly), "mean": mean.mean(), "rain": rain.sum()}


def verdict(habitat, station, irrigated, facts):
    climate = habitat["climate"]
    soil = 36500 if irrigated else facts["rain"]
    dry, wet = climate["precipitationMm"]
    dry *= min(1, max(0.5, (facts["mean"] + 10) / 20))
    cold_low, warm_high = climate["warmestMonthC"]
    extreme = station["normals"]["extremeMinC"]
    checks = [
        (climate["hardinessC"] - extreme, 3, True),
        (climate["chillDays"] - facts["chill"], 0.2 * climate["chillDays"], False),
        (facts["coldest"] - climate["coldestMonthC"], 1, False),
        (climate["warmthK"] - facts["warmth"], 0.15 * climate["warmthK"], True),
        (cold_low - facts["warmest"], 2, True),
        (facts["warmest"] - warm_high, 2, False),
        (dry - soil, 0.25 * dry, False),
        (facts["rain"] - wet, 0.25 * wet, False),
    ]
    violated = [(index, over > band, cold) for index, (over, band, cold) in enumerate(checks) if over > 1e-9]
    if not violated:
        point = Point(station["at"])
        native = any(region["kind"] == "native" and Polygon(region["ring"]).contains(point) for region in habitat["regions"])
        return "native" if native else "thrives"
    beyond = [(index, cold) for index, out, cold in violated if out]
    if not beyond:
        return "marginal"
    hardiness = any(index == 0 for index, _, _ in violated)
    shelterable = all(cold for _, cold in beyond) and (habitat["indoor"] or (habitat["site"]["spacingM"] <= 3 and hardiness))
    return "sheltered-only" if shelterable else "unsuitable"


def places():
    curves = daily_curves()
    fixture = read(ROOT / "🧫️fixtures" / "🌱️habitat-places" / "🔣️.json")
    stations = {station["id"]: station for station in read(CATALOG / "🌍️climate" / "🔣️.json")["stations"]}
    facts, habitats, out = {}, {}, []
    for row in fixture["rows"]:
        station = stations[row["station"]]
        if row["station"] not in facts:
            facts[row["station"]] = figures(station["normals"], curves)
        if row["plant"] not in habitats:
            habitats[row["plant"]] = read(CATALOG / "🌳️vegetation" / row["plant"] / "🌱️habitat" / "🔣️.json")["habitat"]
        out.append({"plant": row["plant"], "station": row["station"], "verdict": verdict(habitats[row["plant"]], station, row["irrigated"], facts[row["station"]])})
    wrong = [judged for judged, row in zip(out, fixture["rows"]) if judged["verdict"] not in fixture["verdicts"][row["expect"]]]
    return fixture, out, wrong


def coverage(fixture):
    plants = sorted(path.name for path in (CATALOG / "🌳️vegetation").iterdir() if path.is_dir())
    out = []
    for plant in plants:
        rows = [row for row in fixture["rows"] if row["plant"] == plant]
        fails = sum(row["expect"] == "fails" for row in rows)
        out.append({"plant": plant, "grows": len(rows) - fails, "fails": fails})
    return out


def adapter():
    from semio_repo_test import Adapter, Outcome

    fixture, judged, _ = places()
    return Adapter("python").oracle("places", lambda ctx: Outcome(judged)).oracle("coverage", lambda ctx: Outcome(coverage(fixture)))


if __name__ == "__main__":
    fixture, judged, wrong = places()
    assert not wrong, wrong
    assert all(entry["grows"] >= 4 and entry["fails"] >= 3 for entry in coverage(fixture))
    print(f"{len(judged)} places agree")
