"""🔗️ Oracle of the same-region merge: shapely measures the visible outline length of every shape. A shape's outline is hidden by every filled shape of a higher z, and, for a filled shape, by every filled shape of the same region and bone (they read as one silhouette); unfilled strokes are never merged.

@see https://shapely.readthedocs.io/en/stable/manual.html#object.difference
@see ./🥒️.feature
"""
import json
from pathlib import Path

from shapely.geometry import box

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DATA = json.loads((ROOT / "🧫️fixtures/🔗️region-merge/🔣️.json").read_text(encoding="utf-8"))
EVERY = ["body-a", "body-b", "detail-ring", "ring-under-cover", "ring-over-cover"]


def polygon(shape):
    return box(shape["x"], shape["y"], shape["x"] + shape["w"], shape["y"] + shape["h"])


def lengths():
    shapes = DATA["shapes"]
    out = {}
    for p in shapes:
        outline = polygon(p).exterior
        for q in shapes:
            if q is p or not q["filled"]:
                continue
            merged = p["filled"] and q["region"] == p["region"] and q["bone"] == p["bone"]
            if q["z"] > p["z"] or merged:
                outline = outline.difference(polygon(q))
        out[p["id"]] = outline.length * DATA["paperMmPerM"]
    return out


def pick(ids):
    found = lengths()
    return {name: round(found[name] * 100) / 100 for name in ids}


def with_sum(ids):
    found = lengths()
    out = pick(ids)
    out["sum"] = round(sum(found[name] for name in ids) * 100) / 100
    return out


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("filled-merge", lambda ctx: Outcome(with_sum(["body-a", "body-b"])))
        .oracle("unfilled-survives", lambda ctx: Outcome(pick(["detail-ring"])))
        .oracle("higher-z-covers", lambda ctx: Outcome(pick(["ring-under-cover", "ring-over-cover"])))
        .oracle("shapely-lengths", lambda ctx: Outcome(pick(EVERY)))
    )
