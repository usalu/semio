"""☀️ Independent oracle of the `sun` crate: writes `🧫️fixtures/🔣️.json`, or with `--check` compares it.

Solar positions come from the Astronomical Almanac low-precision formulae with sidereal time (not the NOAA equations of the crate), day events from bisection
on that altitude, one published case from NREL TP-560-34302 (SPA), and shadows from the membership definition: a ground point is shaded when the ray towards
the sun passes through a prism. The `world` cases (`WorldSunConfig` angles and shadow directions in project coordinates) come from the cell formulae of the
NOAA solar calculation spreadsheet (<https://gml.noaa.gov/grad/solcalc/calcdetails.html>). Standard library only; run with `python3 -I`.
"""

import datetime
import json
import math
import pathlib
import sys

FIXTURES = pathlib.Path(__file__).with_name("🧫️fixtures") / "🔣️.json"
SIN, COS, RAD, DEG = math.sin, math.cos, math.radians, math.degrees


def almanac(lat, lon, date, minutes, offset):
    year, month, day = date
    moment = datetime.datetime(year, month, day) + datetime.timedelta(minutes=minutes - offset)
    n = (moment - datetime.datetime(2000, 1, 1, 12)).total_seconds() / 86400.0
    mean = 280.460 + 0.9856474 * n
    anomaly = RAD(357.528 + 0.9856003 * n)
    ecliptic = RAD(mean + 1.915 * SIN(anomaly) + 0.020 * SIN(2 * anomaly))
    obliquity = RAD(23.439 - 0.0000004 * n)
    ascension = math.atan2(COS(obliquity) * SIN(ecliptic), COS(ecliptic))
    declination = math.asin(SIN(obliquity) * SIN(ecliptic))
    hour = RAD((18.697374558 + 24.06570982441908 * n) * 15.0 + lon) - ascension
    phi = RAD(lat)
    altitude = math.asin(SIN(phi) * SIN(declination) + COS(phi) * COS(declination) * COS(hour))
    east = -COS(declination) * SIN(hour)
    north = SIN(declination) * COS(phi) - COS(declination) * SIN(phi) * COS(hour)
    return DEG(math.atan2(east, north)) % 360.0, DEG(altitude)


def noon_of(lat, lon, date, offset):
    centre = 720 - 4 * lon + offset
    low, high = centre - 60, centre + 60
    for _ in range(60):
        a, b = low + (high - low) / 3, high - (high - low) / 3
        if almanac(lat, lon, date, a, offset)[1] < almanac(lat, lon, date, b, offset)[1]:
            low = a
        else:
            high = b
    return (low + high) / 2


def crossing(lat, lon, date, offset, low, high):
    rising = almanac(lat, lon, date, low, offset)[1] < -0.833
    for _ in range(60):
        middle = (low + high) / 2
        if (almanac(lat, lon, date, middle, offset)[1] < -0.833) == rising:
            low = middle
        else:
            high = middle
    return (low + high) / 2


def day(lat, lon, date, offset):
    noon = noon_of(lat, lon, date, offset)
    top = almanac(lat, lon, date, noon, offset)[1]
    bottom = almanac(lat, lon, date, noon + 720, offset)[1]
    if top < -0.833:
        return {"kind": "polarNight", "noon": round(noon, 3)}
    if bottom > -0.833:
        return {"kind": "polarDay", "noon": round(noon, 3)}
    return {"kind": "rises", "noon": round(noon, 3), "sunrise": round(crossing(lat, lon, date, offset, noon - 720, noon), 3), "sunset": round(crossing(lat, lon, date, offset, noon, noon + 720), 3)}


def inside(ring, x, y):
    odd = False
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        if (ay > y) != (by > y) and x < ax + (bx - ax) * (y - ay) / (by - ay):
            odd = not odd
    return odd


def shaded(prisms, sun, x, y):
    sx, sy, sz = sun
    for prism in prisms:
        steps = 400
        for index in range(steps + 1):
            z = prism["base"] + (prism["top"] - prism["base"]) * index / steps
            px, py = x + sx / sz * z, y + sy / sz * z
            if sum(inside(ring, px, py) for ring in prism["rings"]) % 2:
                return True
    return False


def shadow_case(name, azimuth, altitude, true_north, prisms):
    bearing = RAD(azimuth) - true_north
    sun = (COS(RAD(altitude)) * SIN(bearing), COS(RAD(altitude)) * COS(bearing), SIN(RAD(altitude)))
    reach = [(x - sun[0] / sun[2] * z, y - sun[1] / sun[2] * z) for p in prisms for ring in p["rings"] for x, y in ring for z in (p["base"], p["top"])]
    xs, ys = [p[0] for p in reach], [p[1] for p in reach]
    cell = 0.05
    columns, rows = int((max(xs) - min(xs)) / cell) + 1, int((max(ys) - min(ys)) / cell) + 1
    count = sum(shaded(prisms, sun, min(xs) + (i + (j * 0.6180339887) % 1) * cell, min(ys) + (j + (i * 0.4142135624) % 1) * cell) for i in range(columns) for j in range(rows))
    probes = []
    for i in range(9):
        for j in range(9):
            x, y = min(xs) + (max(xs) - min(xs)) * (i + 0.37) / 9, min(ys) + (max(ys) - min(ys)) * (j + 0.41) / 9
            around = {shaded(prisms, sun, x + dx, y + dy) for dx in (-0.03, 0, 0.03) for dy in (-0.03, 0, 0.03)}
            if len(around) == 1:
                probes.append([round(x, 4), round(y, 4), around.pop()])
    return {"id": name, "azimuth": azimuth, "altitude": altitude, "trueNorth": true_north, "prisms": prisms, "area": round(count * cell * cell, 2), "probes": probes}


def box(x0, y0, x1, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def spreadsheet(lat, lon, date, minutes):
    julian = datetime.date(*date).toordinal() - datetime.date(1899, 12, 30).toordinal() + 2415018.5 + minutes / 1440.0
    century = (julian - 2451545.0) / 36525.0
    mean = (280.46646 + century * (36000.76983 + century * 0.0003032)) % 360.0
    anomaly = RAD(357.52911 + century * (35999.05029 - 0.0001537 * century))
    eccentricity = 0.016708634 - century * (0.000042037 + 0.0000001267 * century)
    centre = SIN(anomaly) * (1.914602 - century * (0.004817 + 0.000014 * century)) + SIN(2 * anomaly) * (0.019993 - 0.000101 * century) + SIN(3 * anomaly) * 0.000289
    node = RAD(125.04 - 1934.136 * century)
    apparent = RAD(mean + centre - 0.00569 - 0.00478 * SIN(node))
    obliquity = RAD(23 + (26 + (21.448 - century * (46.815 + century * (0.00059 - century * 0.001813))) / 60) / 60 + 0.00256 * COS(node))
    declination = math.asin(SIN(obliquity) * SIN(apparent))
    y = math.tan(obliquity / 2) ** 2
    equation = 4 * DEG(y * SIN(2 * RAD(mean)) - 2 * eccentricity * SIN(anomaly) + 4 * eccentricity * y * SIN(anomaly) * COS(2 * RAD(mean)) - 0.5 * y * y * SIN(4 * RAD(mean)) - 1.25 * eccentricity ** 2 * SIN(2 * anomaly))
    solar = (minutes + equation + 4 * lon) % 1440.0
    hour = solar / 4 + 180 if solar / 4 < 0 else solar / 4 - 180
    phi = RAD(lat)
    zenith = math.acos(SIN(phi) * SIN(declination) + COS(phi) * COS(declination) * COS(RAD(hour)))
    elevation = 90 - DEG(zenith)
    tangent = math.tan(RAD(elevation))
    if elevation > 85:
        refraction = 0.0
    elif elevation > 5:
        refraction = 58.1 / tangent - 0.07 / tangent ** 3 + 0.000086 / tangent ** 5
    elif elevation > -0.575:
        refraction = 1735 + elevation * (-518.2 + elevation * (103.4 + elevation * (-12.79 + elevation * 0.711)))
    else:
        refraction = -20.772 / tangent
    angle = DEG(math.acos((SIN(phi) * COS(zenith) - SIN(declination)) / (COS(phi) * SIN(zenith))))
    azimuth = (angle + 180) % 360 if hour > 0 else (540 - angle) % 360
    return azimuth, elevation + refraction / 3600, equation


def world():
    lat, lon, date = 47.3769, 8.5417, (2026, 6, 21)
    noon = 720.0
    for _ in range(3):
        noon = 720 - 4 * lon - spreadsheet(lat, lon, date, noon)[2]
    cases = []
    for name, minutes in [("solar-noon", round(noon, 3)), ("morning", 360), ("half-past-twelve", 750), ("night", 0)]:
        for turn in (0, 30):
            azimuth, elevation, _ = spreadsheet(lat, lon, date, minutes)
            light = (90 - azimuth + turn) % 360
            shadow = [round(-COS(RAD(light)), 6), round(-SIN(RAD(light)), 6)] if elevation > 0 else None
            cases.append({"id": f"zurich-{name}-north-{turn}", "latitude": lat, "longitude": lon, "date": list(date), "minutes": minutes, "utcOffset": 0, "trueNorth": RAD(turn), "azimuth": round(azimuth, 4), "worldAzimuth": round(light, 4), "elevation": round(elevation, 4), "shadow": shadow})
    return {"noon": round(noon, 3), "cases": cases}


def check_world(built):
    for case in built["cases"]:
        azimuth, altitude = almanac(case["latitude"], case["longitude"], tuple(case["date"]), case["minutes"], 0)
        assert abs(azimuth - case["azimuth"]) < 0.05 and (altitude < 1 or abs(altitude - case["elevation"]) < 0.05), (case["id"], azimuth, altitude)
    plain = {case["id"].split("-north-")[0]: case for case in built["cases"] if case["trueNorth"] == 0}
    noon, morning = plain["zurich-solar-noon"], plain["zurich-morning"]
    assert 686 < built["noon"] < 689 and abs(noon["azimuth"] - 180) < 0.05 and abs(noon["elevation"] - 66) < 0.1 and noon["shadow"][1] > 0.999999
    assert 70 < morning["azimuth"] < 100 and morning["shadow"][0] < -0.98
    assert plain["zurich-night"]["elevation"] <= 0


def build():
    places = [("bern", 46.948, 7.4474), ("quito", -0.18, -78.47), ("sydney", -33.87, 151.21), ("tromso", 69.65, 18.96), ("boulder", 39.742476, -105.1786)]
    moments = [((2026, 6, 21), 600, 120), ((2026, 12, 21), 840, 60), ((2026, 3, 20), 540, 0), ((2040, 9, 5), 1020, -300)]
    positions = []
    for name, lat, lon in places:
        for date, local, _ in moments:
            offset = round(lon / 15) * 60
            azimuth, altitude = almanac(lat, lon, date, local, offset)
            positions.append({"id": f"{name}-{date[1]}-{date[2]}", "latitude": lat, "longitude": lon, "date": list(date), "minutes": local, "utcOffset": offset, "azimuth": round(azimuth, 4), "altitude": round(altitude, 4)})
    days = []
    for name, lat, lon, date, offset in [("bern-june", 46.948, 7.4474, (2026, 6, 21), 120), ("bern-december", 46.948, 7.4474, (2026, 12, 21), 60), ("sydney-june", -33.87, 151.21, (2026, 6, 21), 600), ("tromso-june", 69.65, 18.96, (2026, 6, 21), 120), ("tromso-december", 69.65, 18.96, (2026, 12, 21), 60)]:
        days.append({"id": name, "latitude": lat, "longitude": lon, "date": list(date), "utcOffset": offset, **day(lat, lon, date, offset)})
    published = {"latitude": 39.742476, "longitude": -105.1786, "date": [2003, 10, 17], "minutes": 750.5, "utcOffset": -420, "azimuth": 194.34024, "apparentAltitude": 39.88838, "noon": 706.083, "sunrise": 372.717, "previousSunset": 1040.317}
    ell = [[0, 0], [6, 0], [6, 2], [2, 2], [2, 5], [0, 5]]
    shadows = [
        shadow_case("box-south", 180.0, 45.0, 0.0, [{"rings": [box(0, 0, 4, 3)], "base": 0, "top": 3}]),
        shadow_case("ell-southeast-rotated-north", 135.0, 30.0, 0.3, [{"rings": [ell], "base": 0, "top": 2.5}]),
        shadow_case("courtyard", 250.0, 55.0, 0.0, [{"rings": [box(0, 0, 8, 8), box(2, 2, 6, 6)], "base": 0, "top": 3}]),
        shadow_case("two-overlapping-raised", 210.0, 35.0, 0.0, [{"rings": [box(0, 0, 3, 3)], "base": 0, "top": 4}, {"rings": [box(1, 2, 5, 4)], "base": 2, "top": 3}]),
    ]
    return {"positions": positions, "days": days, "published": published, "shadows": shadows, "world": world()}


def main():
    built = build()
    published = built["published"]
    azimuth, altitude = almanac(published["latitude"], published["longitude"], tuple(published["date"]), published["minutes"], published["utcOffset"])
    assert abs(azimuth - published["azimuth"]) < 0.05 and abs(altitude - published["apparentAltitude"]) < 0.05, (azimuth, altitude)
    check_world(built["world"])
    text = json.dumps(built, indent=1, ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        assert FIXTURES.read_text(encoding="utf-8") == text, "fixtures differ from the oracle"
    else:
        FIXTURES.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
