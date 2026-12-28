"""👁️ Keeps the drawings of a house to what can be seen: a filled surface that nearer surfaces cover leaves the drawing.

A covered surface still drew the part of its edge that ran exactly along the edge of the surface before it, in its own heavier pen, and a covered surface of the same material as a visible one took that one's edge away.
"""
import re

import shapely
from shapely import affinity
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import unary_union

SHARE = 0.08
"""📏️ A covered surface may still show this share of itself, as long as the rest is thinner than `PAPER`."""
PAPER = 0.00025
"""📏️ The width on paper in metres below which a remainder is not a surface but a doubled line."""


def rings(d):
    """🖊️ The closed rings of a path of straight lines, `None` for a path with curves or an open one."""
    if set(re.findall(r"[A-Za-z]", re.sub(r"\de-?\d", "", d))) - {"M", "L", "Z"}:
        return None
    parts = [p for p in d.split("M") if p.strip()]
    if not all("Z" in p for p in parts):
        return None
    numbers = [[float(v) for v in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", p)] for p in parts]
    return [list(zip(n[::2], n[1::2])) for n in numbers]


def region(shape):
    """⬛️ The surface of a filled shape in the frame it is stored in, `None` for a shape without one that is known here."""
    kind = shape["kind"]
    if not shape.get("filled"):
        return None
    if kind == "rect":
        x, y = shape["x"], shape["y"]
        return box(min(x, x + shape["w"]), min(y, y + shape["h"]), max(x, x + shape["w"]), max(y, y + shape["h"]))
    if kind == "poly" and shape.get("closed"):
        found = [shape["points"]]
    elif kind == "path":
        found = rings(shape["d"])
    elif kind == "ellipse":
        return affinity.scale(Point(shape["cx"], shape["cy"]).buffer(1), shape["rx"], shape["ry"])
    elif kind == "capsule" and shape["r0"] == shape["r1"]:
        return LineString([(shape["x0"], shape["y0"]), (shape["x1"], shape["y1"])]).buffer(shape["r0"])
    else:
        return None
    if not found or any(len(r) < 3 for r in found):
        return None
    out = Polygon()
    for ring in found:
        out = out.symmetric_difference(shapely.make_valid(Polygon(ring)))
    return out


def shift(asset, bone):
    """📍️ The place of a bone at rest in a side view, the only view whose shapes are stored in the frame of their bone."""
    bones, x, y = {b["id"]: b for b in asset["rig"]["bones"]}, 0.0, 0.0
    while bone:
        b = bones[bone]
        x, y, bone = x + b["x"], y + b["y"], b["parent"]
    return x, y


def covered(asset, drawing, denominator):
    """🙈️ The ids of the filled shapes of a drawing that nearer opaque ones cover; what is cut always stays."""
    order = sorted((s for s in drawing["geometry"] if "z" in s), key=lambda s: s["z"])
    placed = []
    for s in order:
        area = region(s)
        if area is not None and drawing["viewpoint"] == "elevation":
            area = affinity.translate(area, *shift(asset, s["bone"]))
        placed.append((s, area))
    clear = {m["id"] for m in asset.get("materials", []) if m.get("transparency", 0) > 0 or m.get("opacity", 1) < 1}
    front, hidden, width = [], set(), PAPER * denominator
    for s, area in reversed(placed):
        if area is None or area.is_empty:
            continue
        opaque = s.get("mask") or s["role"] in ("body", "detail", "texture") or (s["role"] != "glazing" and s.get("material") not in clear)
        if not s.get("cut") and not s.get("mask"):
            near = [f for f in front if f.intersects(area)]
            left = area.difference(unary_union(near)) if near else area
            if left.area <= 1e-9 or (left.area < SHARE * area.area and left.buffer(-width / 2).is_empty):
                hidden.add(s["id"])
                continue
        if opaque:
            front.append(area)
    return hidden


def keep_visible(document):
    """👁️ Takes the covered surfaces out of every drawing of a house and tells how many there were."""
    asset, count = document["asset"], 0
    for denominator, representation in asset["representations"].items():
        for drawing in representation.get("drawings", []):
            hidden = covered(asset, drawing, int(denominator))
            count += len(hidden)
            drawing["geometry"] = [s for s in drawing["geometry"] if "z" not in s or s["id"] not in hidden]
    return count
