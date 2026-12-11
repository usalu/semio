"""🧊️ Oracle of the `member` shape: numpy solves the bone chain of the rig, builds the section frame and the corners of both end sections in three dimensions, and shapely takes the convex hull of their projection into the side, front and plan view (the exact outline of a convex prism).

Extents are relative to the origin of the bone that carries the member and rounded to 0.1 micrometre, so the ground contact of the figure does not enter.

@see https://shapely.readthedocs.io/en/stable/manual.html#object.convex_hull
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

import numpy as np
from shapely.geometry import MultiPoint

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
LABRADOR = json.loads(next((ROOT / "🗂️catalog").glob("*/labrador-dog/🔣️.json")).read_text(encoding="utf-8"))["asset"]
VIEWS = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}
RECT_BAR = {"from": {"x": 0, "y": 0, "z": 0}, "to": {"x": 0.4, "y": 0.6, "z": 0.3}, "section": {"kind": "rect", "w": 0.06, "h": 0.04}}


def turn(axis, degrees):
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return np.array({"z": [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]], "y": [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], "x": [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]}[axis])


def orientation(angle, abduction, twist):
    return turn("z", angle) @ turn("y", -abduction) @ turn("x", -twist)


def clamp(value, low, high):
    return max(low, min(high, value))


def effective(bone, offset):
    joint = bone["joint"]
    if joint["type"] == "revolute" and joint.get("continuousTwist"):
        return {"twistDeg": offset.get("twistDeg", 0.0)}
    if joint["type"] == "revolute":
        return {
            "angleDeg": clamp(offset.get("angleDeg", 0.0), joint["minDeg"], joint["maxDeg"]),
            "abductionDeg": clamp(offset.get("abductionDeg", 0.0), -180, 180),
            "twistDeg": clamp(offset.get("twistDeg", 0.0), joint.get("twistMinDeg", -180), joint.get("twistMaxDeg", 180)),
        }
    if joint["type"] == "prismatic":
        axis = math.radians(joint.get("axisDeg", 0.0))
        s = clamp(offset.get("dx", 0.0) * math.cos(axis) + offset.get("dy", 0.0) * math.sin(axis), joint["minM"], joint["maxM"])
        return {"dx": s * math.cos(axis), "dy": s * math.sin(axis)}
    return {}


def chain(asset, offsets):
    frames = {}
    for bone in asset["rig"]["bones"]:
        offset = effective(bone, offsets.get(bone["id"], {}))
        origin, basis = frames[bone["parent"]] if bone["parent"] else (np.zeros(3), np.eye(3))
        here = origin + basis @ np.array([bone["x"] + offset.get("dx", 0.0), bone["y"] + offset.get("dy", 0.0), bone.get("z", 0.0)])
        rest = orientation(bone["angleDeg"], bone.get("abductionDeg", 0.0), bone.get("twistDeg", 0.0))
        moved = orientation(offset.get("angleDeg", 0.0), offset.get("abductionDeg", 0.0), offset.get("twistDeg", 0.0))
        frames[bone["id"]] = (here, basis @ rest @ moved)
    return frames


def pose_offsets(asset, pose, extra=None):
    offsets = dict(next(p for p in asset["poses"] if p["id"] == pose)["bones"])
    return {**offsets, **(extra or {})}


def place(frames, bone, p):
    origin, basis = frames[bone]
    return origin + basis @ np.array([p["x"], p["y"], p["z"]])


def corners(frames, bone, member):
    a, b = place(frames, member["from"].get("bone", bone), member["from"]), place(frames, member["to"].get("bone", bone), member["to"])
    bar = (b - a) / np.linalg.norm(b - a)
    v = frames[member["from"].get("bone", bone)][1][:, 1]
    width = v - (v @ bar) * bar
    width /= np.linalg.norm(width)
    depth = np.cross(bar, width)
    section = member["section"]
    if section["kind"] == "circle":
        offsets = [(section["d"] / 2 * math.cos(2 * math.pi * i / 32), section["d"] / 2 * math.sin(2 * math.pi * i / 32)) for i in range(32)]
    else:
        offsets = [(s * section["w"] / 2, t * section["h"] / 2) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return [centre + s * width + t * depth for centre in (a, b) for s, t in offsets]


def hull(points, view, origin):
    ax, ay = VIEWS[view]
    return MultiPoint([(p[ax] - origin[ax], p[ay] - origin[ay]) for p in points]).convex_hull


def rounded(value):
    return round(float(value), 7) + 0.0


def extent(shape):
    minx, miny, maxx, maxy = shape.bounds
    return {"minX": rounded(minx), "maxX": rounded(maxx), "minY": rounded(miny), "maxY": rounded(maxy)}


def outlines(asset, pose, bone, member, extra=None):
    frames = chain(asset, pose_offsets(asset, pose, extra))
    points = corners(frames, bone, member)
    return {view: extent(hull(points, view, frames[bone][0])) for view in VIEWS}


def diagonal_bar(ctx):
    result = {pose: outlines(SAMPLE, pose, "torso", RECT_BAR) for pose in ["stand", "stride-left-forward", "carry-bag"]}
    frames = chain(SAMPLE, pose_offsets(SAMPLE, "stand"))
    thin = {**RECT_BAR, "section": {"kind": "rect", "w": 0.02, "h": 0.02}}
    elevation = hull(corners(frames, "torso", thin), "elevation", frames["torso"][0])
    minx, miny, maxx, maxy = elevation.bounds
    return Outcome({"poses": result, "lessThanHalfBox": elevation.area < 0.5 * (maxx - minx) * (maxy - miny)})


def turned_bone(ctx):
    return Outcome(outlines(SAMPLE, "stand", "arm-l", RECT_BAR, {"arm-l": {"angleDeg": -140, "abductionDeg": 20}}))


def two_bones(ctx):
    member = {"from": {"x": 0.3, "y": 0, "z": 0}, "to": {"bone": "shank-l", "x": 0.2, "y": 0.05, "z": 0.1}, "section": {"kind": "circle", "d": 0.05}}
    return Outcome({pose: outlines(SAMPLE, pose, "arm-l", member) for pose in ["stand", "stride-left-forward"]})


def depth_order(ctx):
    frames = chain(SAMPLE, pose_offsets(SAMPLE, "stand"))
    member = {**RECT_BAR, "section": {"kind": "rect", "w": 0.04, "h": 0.04}}
    nearest = max(point[1] for point in corners(frames, "torso", member))
    origin, basis = frames["torso"]
    top = max(origin[1], (origin + basis @ np.array([0.4, 0.6, 0.3]))[1])
    return Outcome({"inBand": bool(top - 1e-9 <= nearest <= top + 0.03)})


def paper_units_refused(ctx):
    symbol = {"units": "paper-mm", "geometry": {"elevation": [{"kind": "member"}], "front": [{"kind": "member"}], "plan": [{"kind": "member"}]}}
    return Outcome({"refused": symbol["units"] == "paper-mm" and any(shape["kind"] == "member" for shapes in symbol["geometry"].values() for shape in shapes)})


def depiction_extent(ctx):
    frames = chain(SAMPLE, pose_offsets(SAMPLE, "stand"))
    points = corners(frames, "torso", RECT_BAR)
    result = {}
    for view in VIEWS:
        minx, miny, maxx, maxy = hull(points, view, frames["torso"][0]).bounds
        size = {"width": round(maxx - minx, 3) + 0.0, "height": round(maxy - miny, 3) + 0.0}
        result[view] = {"dark-line": size, "light-solid": size}
    return Outcome(result)


def labrador_head(ctx):
    def part(x0, x1, d):
        return {"from": {"x": x0, "y": 0.018, "z": 0}, "to": {"x": x1, "y": 0.018, "z": 0}, "section": {"kind": "circle", "d": d}}

    result = {}
    for pose in ["standing-alert", "sniffing-head-down"]:
        frames = chain(LABRADOR, pose_offsets(LABRADOR, pose))
        result[pose] = {}
        for view in ["front", "plan"]:
            for name, member in (("head-cranium", part(0, 0.13, 0.115)), ("head-muzzle", part(0.13, 0.25, 0.06))):
                minx, miny, maxx, maxy = hull(corners(frames, "head", member), view, frames["head"][0]).bounds
                result[pose][f"{view}/{name}"] = {"wide": maxx - minx > 0.01, "tall": maxy - miny > 0.01}
    return Outcome(result)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("diagonal-bar", diagonal_bar)
        .oracle("turned-bone", turned_bone)
        .oracle("two-bones", two_bones)
        .oracle("depth-order", depth_order)
        .oracle("paper-units-refused", paper_units_refused)
        .oracle("depiction-extent", depiction_extent)
        .oracle("labrador-head", labrador_head)
    )
