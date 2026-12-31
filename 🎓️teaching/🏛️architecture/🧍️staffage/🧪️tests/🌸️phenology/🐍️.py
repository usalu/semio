"""🌸️ Independent oracle of the phenology case: numpy degree-day sums, scipy spline weather with its own numpy run of calendar and verdicts, shapely point in polygon and python-jsonschema over every habitat file.

Run `.venv/bin/python 🐍️.py [--write]` from any folder; the repo test runner imports `adapter()`.
"""
import json
import sys
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7
from scipy.interpolate import CubicSpline, PchipInterpolator
from shapely.geometry import Point, Polygon

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🌸️phenology" / "🔣️.json"
STATIONS = ROOT / "🧫️fixtures" / "🌍️climate" / "🔣️.json"
MONTHS = np.array([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])
KNOTS = np.r_[0, np.cumsum(MONTHS)]
NORMAL = {"anomalyK": 0, "rainShare": 1, "irrigated": False, "shelter": "open"}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def series(spec):
    day = np.arange(365)
    return spec["mean"] - spec["amplitude"] * np.cos(2 * np.pi * (day - (spec["coldestDay"] - 1)) / 365)


def chill(mean):
    mean = np.asarray(mean, dtype=float)
    return np.select([(mean >= 0) & (mean <= 9), (mean >= -2) & (mean <= 12.5)], [1.0, 0.5], 0.0)


def chill_days(low, high):
    """Chill days of days given by their minimum and maximum: the mean weight of 24 hours on a sine curve, warmest at 15 h."""
    low, high = np.atleast_1d(np.asarray(low, dtype=float)), np.atleast_1d(np.asarray(high, dtype=float))
    hours = (low + high)[:, None] / 2 + np.cos((np.arange(24) - 15) * np.pi / 12) * (high - low)[:, None] / 2
    return chill(hours).mean(axis=1)


def degree_days(fixture):
    spec = fixture["series"]
    mean = series(spec["meanC"])
    week = np.array([np.take(mean, range(d - 6, d + 1), mode="wrap").mean() for d in range(365)])
    dormant = next(d for d in range(180, 545) if week[d % 365] < spec["dormantBelowC"]) % 365
    sums = np.cumsum(np.maximum(0, np.roll(mean, -dormant) - spec["baseC"]))
    flush = (dormant + int(np.argmax(sums >= spec["sumK"]))) % 365
    return {"dormant": dormant + 1, "flush": flush + 1, "warmthK": round(float(np.maximum(0, mean - 5).sum()), 6), "chillDays": float(chill(mean).sum()), "chillWeights": chill(fixture["chillTemperaturesC"]).tolist(), "chillOfRanges": np.round(chill_days(*np.transpose(fixture["chillRangesC"])), 6).tolist()}


def rings(fixture):
    return [[Polygon(case["ring"]).contains(Point(point)) for point in case["points"]] for case in fixture["rings"]]


def habitats():
    main, habitat = read(ROOT / "🧬️schema" / "🔣️.json"), read(ROOT / "🧬️schema" / "🌱️habitat" / "🔣️.json")
    registry = Registry().with_resource("semio.staffage/v2", Resource.from_contents(main, default_specification=DRAFT7))
    validator = Draft7Validator(habitat, registry=registry)
    documents = [{"$schema": "-", "version": "semio.staffage-habitat/v1", "habitat": read(FIXTURE)["habitat"]}]
    documents += [read(path) for path in sorted((ROOT / "🗂️catalog" / "🌳️vegetation").glob("*/🌱️habitat/🔣️.json"))]
    return [document["habitat"]["asset"] for document in documents if not validator.is_valid(document)]


def spans(ids):
    cuts = np.flatnonzero(ids[1:] != ids[:-1]) + 1
    out = [[str(ids[a]), int(a) + 1, int(b)] for a, b in zip(np.r_[0, cuts], np.r_[cuts, 365])]
    if len(out) > 1 and out[0][0] == out[-1][0]:
        out[0][1] = out.pop()[1]
    return out


def seasonless(case):
    """Years of the made-up calendars: a chain of fixed durations repeats every P days and is shown in whole cycles, a calendar that waits shows one stage."""
    ids = np.array([stage for stage, _ in case["calendar"]])
    if case["rule"] in ("steady", "rest", "kept"):
        shown = {"steady": case["steady"], "rest": ids[0], "kept": ids[1]}[case["rule"]]
        return spans(np.full(365, shown))
    ends = np.cumsum(case["durations"])
    period, day, first = int(ends[-1]), np.arange(365), 730
    if period == 365:
        position = (first + day) % period
    else:
        cycles = max(1, round(365 / period))
        anchor = int(np.ceil(first / period)) * period - first
        position = (((day - anchor) * cycles) % 365) * period // 365
    shown = ids[np.searchsorted(ends, position, side="right")]
    if case["rule"] == "frost":
        shown = np.where(series(case["weather"]) < 0, ids[0], shown)
    return spans(shown)


def curve(means):
    """Daily values of monthly means: differences of scipy's periodic cubic spline through the cumulative departures from the yearly mean."""
    means = np.asarray(means, dtype=float)
    mean = float(means @ MONTHS) / 365
    total = np.r_[0, np.cumsum((means - mean) * MONTHS)]
    total[-1] = 0
    return np.diff(CubicSpline(KNOTS, total, bc_type="periodic")(np.arange(366))) + mean


def amounts(sums):
    """Daily amounts of monthly sums: differences of scipy's monotone cubic through the cumulative sum of three years, the middle one taken."""
    sums = np.asarray(sums, dtype=float)
    knots = np.r_[0, np.cumsum(np.tile(MONTHS, 3))]
    total = PchipInterpolator(knots, np.r_[0, np.cumsum(np.tile(sums, 3))])
    return np.maximum(0, np.diff(total(np.arange(365, 731))))


def weather_year(normals, weather):
    mean = (curve(normals["minC"]) + curve(normals["maxC"])) / 2 + weather["anomalyK"]
    low = curve(normals["minC"]) + weather["anomalyK"]
    high = curve(normals["maxC"]) + weather["anomalyK"]
    rain = amounts(normals["precipitationMm"]) * weather["rainShare"]
    soil = np.full(365, 100.0) if weather["irrigated"] or weather["shelter"] != "open" else rain
    if weather["shelter"] == "room":
        mean = 19 + 3 * np.clip(mean / 30, 0, 1)
        low, high, rain = mean - 1, mean + 1, np.zeros(365)
    if weather["shelter"] == "greenhouse":
        mean, low, high, rain = np.maximum(5, mean + 4), np.maximum(5, low), np.maximum(5, high + 4), np.zeros(365)
    return {"mean": mean, "min": low, "max": high, "rain": rain, "soil": soil}


def day_hours(latitude):
    g = 2 * np.pi / 365 * np.arange(365)
    tilt = 0.006918 - 0.399912 * np.cos(g) + 0.070257 * np.sin(g) - 0.006758 * np.cos(2 * g) + 0.000907 * np.sin(2 * g) - 0.002697 * np.cos(3 * g) + 0.00148 * np.sin(3 * g)
    phi = np.radians(latitude)
    return 2 * np.degrees(np.arccos(np.clip(np.cos(np.radians(90.833)) / (np.cos(phi) * np.cos(tilt)) - np.tan(phi) * np.tan(tilt), -1, 1))) / 15


def window(values, length):
    return np.array([np.take(values, range(d - length + 1, d + 1), mode="wrap").sum() for d in range(365)])


def calendar_run(calendar, steady, year, latitude):
    """The calendar over four years: the stages of the third year, or the stage it is stuck in with the trigger that holds least often."""
    days = 4 * 365
    mean = np.tile(year["mean"], 4)
    chilled = np.tile(chill_days(year["min"], year["max"]), 4)
    hours, month, week = day_hours(latitude), window(year["soil"], 30), window(year["mean"], 7) / 7
    order = [stage["id"] for stage in calendar]
    entered = dict.fromkeys(order, 0)

    def holds(trigger, i):
        kind, d = trigger["kind"], i % 365
        if kind == "warmth":
            return np.maximum(0, mean[entered[trigger["since"]] : i + 1] - trigger["baseC"]).sum() >= trigger["sumK"]
        if kind == "chill":
            return chilled[entered[trigger["since"]] : i + 1].sum() >= trigger["days"]
        if kind == "after":
            return i - entered[trigger["since"]] >= trigger["days"]
        if kind == "rain":
            return month[d] >= trigger["mm"]
        if kind == "drought":
            return month[d] < trigger["mm"]
        value, limit = (hours[d], trigger["hours"]) if kind == "day-length" else (week[d], trigger["valueC"])
        if trigger["when"] == "above":
            return value > limit
        return value < limit and (kind != "day-length" or value <= hours[(d - 30) % 365])

    current, shown = 0, []
    for i in range(days):
        if i - entered[order[current]] >= 5:
            following = calendar[(current + 1) % len(order)]
            latest = following.get("latest") or []
            if all(holds(t, i) for t in following["all"]) or (latest and all(holds(t, i) for t in latest)):
                current = (current + 1) % len(order)
                entered[order[current]] = i
        shown.append(order[current])
    third = np.array(shown[730:1095])
    last = str(third[-1])
    if set(shown[729:1095]) == {last}:
        following = calendar[(order.index(last) + 1) % len(order)]
        trigger = min(following["all"], key=lambda t: sum(holds(t, i) for i in range(730, 1095)))
        winter = trigger["kind"] in ("chill", "cold", "drought") or trigger.get("when") == "below"
        return spans(np.full(365, steady if winter else last)), [last, trigger["kind"]]
    third = np.where(year["mean"] < 0, order[0], third)
    return spans(third), None


def stations():
    return {station["id"]: station for station in read(STATIONS)["stations"]}


def calendar(fixture):
    habitat, known = fixture["habitat"], stations()

    def run(plant, station, **weather):
        return calendar_run(plant["calendar"], plant["steady"], weather_year(known[station]["normals"], NORMAL | weather), known[station]["at"][1])

    stage = habitat["calendar"][0]
    seasons = habitat | {"calendar": [stage | {"id": "wet", "all": [{"kind": "rain", "mm": 40}]}, stage | {"id": "dry", "all": [{"kind": "drought", "mm": 20}]}]}
    tropics = run(habitat, fixture["stuck"]["station"])
    return {
        "north": run(habitat, "frankfurt-am-main")[0],
        "south": run(habitat, "sydney", anomalyK=-9)[0],
        "tropics": [tropics[0], tropics[1]],
        "wild": run(seasons, "cairo")[1],
        "kept": [run(seasons, "cairo", **kept)[1] for kept in ({"irrigated": True}, {"shelter": "room"}, {"shelter": "greenhouse"})],
    }


def suitability(fixture):
    habitat, known = fixture["habitat"], stations()
    climate = habitat["climate"]
    out = []
    for vector in fixture["verdicts"]:
        station, weather = known[vector["station"]], vector["weather"]
        year = weather_year(station["normals"], weather)
        shelter = weather["shelter"]
        monthly = np.add.reduceat(year["mean"], KNOTS[:-1]) / MONTHS
        outside = station["normals"]["extremeMinC"] + weather["anomalyK"]
        extreme = year["min"].min() if shelter == "room" else max(5, outside) if shelter == "greenhouse" else outside
        dry = climate["precipitationMm"][0] * min(1, max(0.5, (year["mean"].mean() + 10) / 20))
        wet = climate["precipitationMm"][1]
        limits = [
            ("hardiness", climate["hardinessC"] - extreme, 3, True),
            ("chill", climate["chillDays"] - chill_days(year["min"], year["max"]).sum(), 0.2 * climate["chillDays"], False),
            ("winter-warm", monthly.min() - climate["coldestMonthC"], 1, False),
            ("warmth", climate["warmthK"] - np.maximum(0, year["mean"] - 5).sum(), 0.15 * climate["warmthK"], True),
            ("summer-cool", climate["warmestMonthC"][0] - monthly.max(), 2, True),
            ("summer-hot", monthly.max() - climate["warmestMonthC"][1], 2, False),
            ("rain-low", dry - year["soil"].sum(), 0.25 * dry, False),
            ("rain-high", year["rain"].sum() - wet if shelter == "open" else -1, 0.25 * wet, False),
            ("indoor", 1 if shelter == "room" and not habitat["indoor"] else -1, 0, False),
        ]
        broken = [(code, excess, band, cold) for code, excess, band, cold in limits if excess > 0]
        beyond = [cold for _, excess, band, cold in broken if excess > band]
        small = habitat["site"]["spacingM"] <= 3 and any(code == "hardiness" for code, *_ in broken)
        if not broken:
            place = Point(station["at"])
            native = shelter == "open" and any(region["kind"] == "native" and Polygon(region["ring"]).contains(place) for region in habitat["regions"])
            verdict = "native" if native else "thrives"
        elif not beyond:
            verdict = "marginal"
        else:
            verdict = "sheltered-only" if shelter == "open" and all(beyond) and (habitat["indoor"] or small) else "unsuitable"
        out.append({"id": vector["id"], "verdict": verdict, "codes": [code for code, *_ in broken]})
    return out


def compute(fixture):
    return {"degreeDays": degree_days(fixture), "rings": rings(fixture), "seasonless": {case["id"]: seasonless(case) for case in fixture["seasonless"]["cases"]}, "calendar": calendar(fixture)}


def adapter():
    from semio_repo_test import Adapter, Outcome

    fixture = read(FIXTURE)
    return Adapter("python").oracle("degree-days", lambda ctx: Outcome(degree_days(fixture))).oracle("regions", lambda ctx: Outcome(rings(fixture))).oracle("calendar", lambda ctx: Outcome(calendar(fixture))).oracle("suitability", lambda ctx: Outcome(suitability(fixture))).oracle("seasonless", lambda ctx: Outcome({case["id"]: seasonless(case) for case in fixture["seasonless"]["cases"]})).oracle("habitat-documents", lambda ctx: Outcome({"invalid": habitats()}))


if __name__ == "__main__":
    fixture = read(FIXTURE)
    computed = compute(fixture)
    invalid = habitats()
    assert not invalid, invalid
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        assert computed == fixture["expected"]
        assert suitability(fixture) == [{key: vector[key] for key in ("id", "verdict", "codes")} for vector in fixture["verdicts"]]
    print(json.dumps(computed))
