"""🗺️ Independent oracle of the world outline: shapely point in polygon, ring validity and ring intersection.

Run `.venv/bin/python 🐍️.py` from any folder; the repo test runner imports `adapter()`.
"""
import json
from pathlib import Path

from shapely import STRtree
from shapely.geometry import Point, Polygon
from shapely.ops import unary_union
from shapely.prepared import prep

ROOT = Path(__file__).resolve().parents[2]


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


FIXTURE = read("🧫️fixtures/🗺️world/🔣️.json")
WORLD = read("🗂️catalog/🗺️world/🔣️.json")
STATIONS = read("🗂️catalog/🌍️climate/🔣️.json")["stations"]


def ground():
    return prep(unary_union([Polygon(ring) for ring in WORLD["land"]]).difference(unary_union([Polygon(ring) for ring in WORLD["lakes"]])))


def known_points():
    land = ground()
    return {"land": [land.contains(Point(point["at"])) for point in FIXTURE["points"]]}


def stations_on_land():
    land = ground()
    return {"inWater": [station["id"] for station in STATIONS if not land.contains(Point(station["at"]))]}


def meeting(shapes):
    tree = STRtree(shapes)
    return sorted([int(i), int(j)] for i, j in zip(*tree.query(shapes, predicate="intersects")) if i < j)


def rings():
    land, lakes = [Polygon(ring) for ring in WORLD["land"]], [Polygon(ring) for ring in WORLD["lakes"]]
    every = WORLD["land"] + WORLD["lakes"]
    whole = unary_union(land)
    return {
        "landRings": len(land),
        "lakes": len(lakes),
        "points": sum(len(ring) for ring in every),
        "crossing": [i for i, shape in enumerate(land + lakes) if not shape.is_valid],
        "landMeeting": meeting(land),
        "lakesMeeting": meeting(lakes),
        "lakesLeavingLand": [i for i, lake in enumerate(lakes) if not whole.contains(lake)],
        "offSheet": sum(not (-180 <= lon <= 180 and -90 <= lat <= 90 and round(lon, 2) == lon and round(lat, 2) == lat) for ring in every for lon, lat in ring),
    }


def adapter():
    from semio_repo_test import Adapter, Outcome

    return Adapter("python").oracle("known-points", lambda ctx: Outcome(known_points())).oracle("stations-on-land", lambda ctx: Outcome(stations_on_land())).oracle("rings", lambda ctx: Outcome(rings()))


if __name__ == "__main__":
    computed = {"known-points": known_points(), "stations-on-land": stations_on_land(), "rings": rings()}
    assert computed["known-points"] == FIXTURE["expected"], [point["id"] for point, verdict in zip(FIXTURE["points"], computed["known-points"]["land"]) if verdict != point["land"]]
    assert computed["stations-on-land"] == {"inWater": []}, computed["stations-on-land"]
    assert not any(computed["rings"][key] for key in ("crossing", "landMeeting", "lakesMeeting", "lakesLeavingLand", "offSheet")), computed["rings"]
    assert FIXTURE["limits"]["pointsFrom"] <= computed["rings"]["points"] <= FIXTURE["limits"]["pointsTo"], computed["rings"]["points"]
    print(json.dumps(computed["rings"]), len(FIXTURE["points"]), "known points,", len(STATIONS), "stations")
