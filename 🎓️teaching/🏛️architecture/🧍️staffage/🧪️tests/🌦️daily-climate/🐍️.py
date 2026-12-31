"""🌦️ Independent oracle of the daily climate case: scipy's periodic cubic spline and PCHIP through the cumulative monthly values.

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
from scipy.spatial.distance import cdist

HERE = Path(__file__).resolve()
FIXTURES = HERE.parents[2] / "🧫️fixtures"
FIXTURE = FIXTURES / "🌦️daily-climate" / "🔣️.json"
STATIONS = FIXTURES / "🌍️climate" / "🔣️.json"
DAYS = np.array([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])
KNOTS = np.concatenate([[0], np.cumsum(DAYS)])


def curve(means):
    means = np.asarray(means, dtype=float)
    mean = (means * DAYS).sum() / 365
    y = np.concatenate([[0], np.cumsum((means - mean) * DAYS)])
    y[-1] = 0
    return np.diff(CubicSpline(KNOTS, y, bc_type="periodic")(np.arange(366))) + mean


def amounts(sums):
    sums = np.asarray(sums, dtype=float)
    total = sums.sum()
    knots = np.concatenate([KNOTS[:-1] - 365, KNOTS, KNOTS[1:] + 365])
    base = np.concatenate([[0], np.cumsum(sums)])
    y = np.concatenate([base[:-1] - total, base, base[1:] + total])
    return np.diff(PchipInterpolator(knots, y)(np.arange(366)))


def compute(fixture):
    stations = {s["id"]: s for s in json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]}
    pick = np.array(fixture["sampleDays"]) - 1
    out = {}
    for name in fixture["stations"]:
        normals = stations[name]["normals"]
        low, high, rain = curve(normals["minC"]), curve(normals["maxC"]), amounts(normals["precipitationMm"])
        out[name] = {
            "minC": [round(float(v), 9) for v in low[pick]],
            "maxC": [round(float(v), 9) for v in high[pick]],
            "rainMm": [round(float(v), 9) for v in rain[pick]],
        }
    return {"curves": out}


def monthly(fixture):
    stations = {s["id"]: s for s in json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]}
    return {name: {key: stations[name]["normals"][key] for key in ("minC", "maxC", "precipitationMm")} for name in fixture["stations"]}


def selected_day_rain():
    stations = {s["id"]: s for s in json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]}
    rain = amounts(stations["moscow"]["normals"]["precipitationMm"]) * 0.5
    rain[14] = 100
    return {"rain": [round(float(rain[i]), 6) for i in (13, 14, 15)]}


def snow_depth(normals):
    mean = (curve(normals["minC"]) + curve(normals["maxC"])) / 2
    rain = amounts(normals["precipitationMm"])
    water = 0
    snow = np.zeros(365)
    for i in range(3 * 365):
        day = i % 365
        if mean[day] < 1:
            water = min(2000, water + rain[day])
        if mean[day] > 0:
            water = max(0, water - 3 * mean[day])
        snow[day] = water / 200
    return snow


def selected_day_weather():
    stations = {s["id"]: s for s in json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]}
    normals = stations["moscow"]["normals"]
    return {"selected": [0, 0, 0], "adjacent": [round(float(v), 6) for v in (curve(normals["cloud"])[15], curve(normals["windMS"])[15], snow_depth(normals)[15])]}


def sun_properties(fixture):
    latitude = np.radians(np.asarray(fixture["sun"]["latitudes"], dtype=float))[:, None]
    day = np.asarray(fixture["sun"]["days"], dtype=float)[None, :]
    declination = np.arcsin(np.sin(np.radians(23.44)) * np.sin(2 * np.pi * (day - 80) / 365))
    hour_angle = np.arccos(np.clip(-np.tan(latitude) * np.tan(declination), -1, 1))
    hours = 24 * hour_angle / np.pi
    altitude = 90 - np.abs(np.degrees(latitude - declination))
    valid = np.isfinite(hours).all() and np.isfinite(altitude).all() and (hours >= 0).all() and (hours <= 24).all() and (altitude <= 90).all()
    valid = valid and np.allclose(hours[np.abs(latitude[:, 0]) < 1e-12], 12) and (np.ptp(hours[np.abs(latitude[:, 0]) > 1e-12], axis=1) > 0).all()
    return {"within": bool(valid)}


def place_properties():
    stations = json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]
    coordinates = np.radians(np.asarray([s["at"] for s in stations]))
    lon, lat = coordinates[:, 0], coordinates[:, 1]
    points = np.column_stack((np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)))
    chord = cdist(points, points)
    distance = 2 * np.arcsin(np.clip(chord / 2, 0, 1)) * 6371
    assert np.isfinite(distance).all() and np.allclose(distance, distance.T) and np.allclose(np.diag(distance), 0)
    assert np.all(distance[np.triu_indices(len(stations), 1)] > 0)
    return {"stations": len(stations)}


def shelter_properties():
    stations = {s["id"]: s for s in json.loads(STATIONS.read_text(encoding="utf-8"))["stations"]}
    moscow = stations["moscow"]["normals"]
    minimum = curve(moscow["minC"])
    maximum = curve(moscow["maxC"])
    mean = (minimum + maximum) / 2
    humidity = np.clip(curve(moscow["relativeHumidity"]), 0, 1)
    room = 19 + 3 * np.clip(mean / 30, 0, 1)
    greenhouse_minimum = np.maximum(5, minimum)
    snow_moscow = snow_depth(moscow)
    snow_singapore = snow_depth(stations["singapore"]["normals"])
    valid = (greenhouse_minimum >= 5).all() and (room - 1 >= 18).all() and (room + 1 <= 23).all()
    valid = valid and (0.4 + 0.15 * humidity >= 0.4).all() and (0.4 + 0.15 * humidity <= 0.55).all()
    valid = valid and snow_moscow[14] > 0.02 and snow_moscow[196] == 0 and np.all(snow_singapore == 0)
    return {"checked": bool(valid)}


def station_catalog():
    """The verdicts of python-jsonschema and the yearly figures numpy sums from the monthly normals of every catalog station."""
    root = HERE.parents[2]
    catalog = json.loads((root / "🗂️catalog" / "🌍️climate" / "🔣️.json").read_text(encoding="utf-8"))
    main, climate = (json.loads((root / "🧬️schema" / name).read_text(encoding="utf-8")) for name in ("🔣️.json", "🌍️climate/🔣️.json"))
    registry = Registry().with_resources([(entry["$id"], Resource.from_contents(entry, default_specification=DRAFT7)) for entry in (main, climate)])
    validator = Draft7Validator({"$ref": climate["$id"]}, registry=registry)
    first, *others = catalog["stations"]
    listed = {entry["id"] for entry in catalog["references"]}
    years = []
    for station in catalog["stations"]:
        normals = station["normals"]
        low, high = (float(np.dot(normals[key], DAYS) / DAYS.sum()) for key in ("minC", "maxC"))
        years.append([station["id"], round(float(np.sum(normals["precipitationMm"])), 1) + 0.0, round(low, 3) + 0.0, round(high, 3) + 0.0])
    return {
        "verdicts": [validator.is_valid(catalog), validator.is_valid({**catalog, "stations": [{**first, "extra": 1}, *others]})],
        "unresolved": [s["id"] for s in catalog["stations"] if s["reference"] not in listed],
        "unordered": [s["id"] for s in catalog["stations"] if np.any(np.asarray(s["normals"]["minC"]) > np.asarray(s["normals"]["maxC"]))],
        "years": years,
    }


def adapter():
    from semio_repo_test import Adapter, Outcome

    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    return (Adapter("python")
            .oracle("daily-curve", lambda ctx: Outcome(compute(fixture)))
            .oracle("monthly-means", lambda ctx: Outcome(monthly(fixture)))
            .oracle("sun", lambda ctx: Outcome(sun_properties(fixture)))
            .oracle("places", lambda ctx: Outcome(place_properties()))
            .oracle("station-catalog", lambda ctx: Outcome(station_catalog()))
            .oracle("shelter-and-snow", lambda ctx: Outcome(shelter_properties()))
            .oracle("selected-day-rain", lambda ctx: Outcome(selected_day_rain()))
            .oracle("selected-day-weather", lambda ctx: Outcome(selected_day_weather())))


if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    computed = compute(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        assert computed == fixture["expected"]
    print(json.dumps(computed))
