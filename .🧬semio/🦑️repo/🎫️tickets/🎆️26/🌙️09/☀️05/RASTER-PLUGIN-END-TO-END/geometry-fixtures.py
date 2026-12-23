#!/usr/bin/env python3
"""🧫️ Rewrites the selection-transform and layer-placement fixtures of the raster geometry commands."""
import json
import pathlib

COMMANDS = next(pathlib.Path(__file__).resolve().parents[7].glob("✏️s/🔌️plugins/*raster/🗿️artifacts/*raster/🏅️standards/*1/🪆️subsets/*any/✏️editor/🎮️commands"))
CONTROLS = dict(pivotX=0, pivotY=0, translateX=0, translateY=0, scaleX=1, scaleY=1, rotationDegrees=0, skewXDegrees=0, skewYDegrees=0, flipHorizontal=False, flipVertical=False, constrainProportions=False)


def controls(**changes):
    return {**CONTROLS, **changes}


def case(name, region, filter_name, **changes):
    return {"name": name, "region": dict(zip(("x", "y", "width", "height"), region)), "filter": filter_name, "controls": controls(**changes)}


SELECTION = {
    "width": 8,
    "height": 8,
    "cases": [
        case("move", (1, 1, 3, 2), "bilinear", translateX=3, translateY=4),
        case("move past the edge", (4, 4, 4, 4), "nearest", translateX=3, translateY=-6),
        case("flip horizontal", (1, 2, 4, 3), "nearest", pivotX=3, pivotY=3.5, flipHorizontal=True),
        case("flip vertical", (2, 1, 3, 4), "nearest", pivotX=3.5, pivotY=3, flipVertical=True),
        case("quarter turn", (2, 2, 4, 4), "nearest", pivotX=4, pivotY=4, rotationDegrees=90),
        case("double", (1, 1, 2, 2), "nearest", pivotX=1, pivotY=1, scaleX=2, scaleY=2),
    ],
}

PLACEMENT = {
    "placement": {"x": 10, "y": -20, "a": 1, "b": 0, "c": 0, "d": 1},
    "cases": [
        {"name": "move", "controls": controls(translateX=5, translateY=7), "expected": {"x": 15, "y": -13, "a": 1, "b": 0, "c": 0, "d": 1}},
        {"name": "double about the centre", "controls": controls(pivotX=10, pivotY=-20, scaleX=2, scaleY=2), "expected": {"x": 10, "y": -20, "a": 2, "b": 0, "c": 0, "d": 2}},
        {"name": "quarter turn about the parent origin", "controls": controls(rotationDegrees=90), "expected": {"x": 20, "y": 10, "a": 0, "b": 1, "c": -1, "d": 0}},
        {"name": "flip about the centre", "controls": controls(pivotX=10, pivotY=-20, flipHorizontal=True), "expected": {"x": 10, "y": -20, "a": -1, "b": 0, "c": 0, "d": 1}},
    ],
}

for folder, fixture in (("🫳️transform-selection", SELECTION), ("🔀️transform-layer", PLACEMENT)):
    path = next(COMMANDS.glob(folder[0] + "*" + folder.split("️")[-1])) / "🧪️tests" / "🧫️fixtures" / "🔣️.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(fixture, indent=2) + "\n", encoding="utf-8")
    print(path)
