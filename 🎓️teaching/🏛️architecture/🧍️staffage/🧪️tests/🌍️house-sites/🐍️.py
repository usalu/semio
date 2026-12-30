"""🌍️ Independently validate the site catalog schema and bearings with jsonschema and Shapely."""
import json
from math import floor
from pathlib import Path
from zoneinfo import ZoneInfo

from jsonschema import Draft202012Validator
from shapely.affinity import rotate
from shapely.geometry import Point
from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
CONTEXT = ROOT / "🔨️modules" / "🗂️catalog" / "🏠️house" / "🌍️context"
SITES = json.loads((CONTEXT / "🔣️.json").read_text(encoding="utf-8"))


def site_catalog():
    schema = json.loads((CONTEXT / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
    Draft202012Validator(schema).validate(SITES)
    ids = sorted(path.parent.name for path in (ROOT / "🗂️catalog" / "🏠️houses").glob("*/🔣️.json"))
    assert ids == sorted(SITES)
    coordinates = {(site["latitude"], site["longitude"]) for site in SITES.values()}
    for site in SITES.values():
        ZoneInfo(site["timeZone"])
    plants = [[key, len({plant["scientificName"] for plant in SITES[key]["garden"]["plants"].values()})] for key in ids]
    return Outcome({"ids": ids, "coordinates": len(coordinates), "plants": plants})


def site_bearing():
    directions = []
    for key, site in sorted(SITES.items()):
        ray = rotate(Point(0, -1), site["viewAzimuth"] - site["northAzimuth"], origin=(0, 0))
        directions.append([key, [round(ray.x, 5) + 0, round(ray.y, 5) + 0]])
    return Outcome(directions)


def site_relief():
    folder = CONTEXT.parent / "🏞️landscape"
    schema = json.loads((folder / "🧬️schema" / "🔣️relief.schema.json").read_text(encoding="utf-8"))
    samples = json.loads((folder / "🔣️relief.json").read_text(encoding="utf-8"))
    Draft202012Validator(schema).validate(samples)
    assert sorted(samples) == sorted(SITES)
    projection = []
    for key, sample in sorted(samples.items()):
        site = SITES[key]
        assert sample["at"] == [site["longitude"], site["latitude"]]
        assert site["elevationM"] == floor(sample["originM"] + 0.5)
        assert sample["bearings"] == [(site["viewAzimuth"] + index * 22.5) % 360 for index in range(16)]
        assert all(a < b for a, b in zip(sample["distancesM"], sample["distancesM"][1:]))
        values = sum(sample["elevationM"], [])
        measured = [value for value in values if value is not None]
        assert len(measured) >= 16
        projection.append([key, sample["originM"], min(measured), max(measured), values.count(None)])
    return Outcome(projection)


def adapter() -> Adapter:
    return Adapter("python").oracle("site-catalog", site_catalog).oracle("site-bearing", site_bearing).oracle("site-relief", site_relief)
