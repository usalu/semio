"""🌊️ Oracle of the air flow on the surfaces that stand figures side by side (the comparison panes and the playgrounds): numpy and scipy place the world points of a placed figure on its stage and in the 3D scene, and write the air of a pane as the token of its address.

A placed 2D figure lies with its ground point at the stage pixel (xPx, groundPx); the drawing is shifted back by the travel of the rig root (rootM), mirrored across its forward axis (a flip of the paper y in the plan, of the paper x in an elevation) and turned in the plan by the yaw about the ground point (CSS rotate(-yaw), y down). Paper x is ahead; paper up is the height (elevation) or the left side (plan).
A part of the 3D scene stands at (xM, zM) turned by the yaw about the vertical, in the neutral frame (x, y, z) = (left, up, ahead) of the kernel; scipy turns it. The token lists the changed values of the air with the names of the address, in a fixed order.
Run with `--write` to regenerate `🧫️fixtures/🌊️placed-flow/🔣️.json`; without it the script checks the fixture and exits non-zero on a difference.
Run with: `uv run --with numpy --with scipy python 🐍️.py [--write]`

@see ./🟦️.tsx — the TypeScript test that reads the same fixture
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation

FIXTURE = Path(__file__).resolve().parents[4] / "🧫️fixtures" / "🌊️placed-flow" / "🔣️.json"

PLACINGS = [
    {"xPx": 120.0, "groundPx": 300.0, "rootM": 0.0, "mmPerMetre": 10.0, "pxPerMm": 3.78, "yawDeg": 0.0, "mirrored": False},
    {"xPx": 220.5, "groundPx": 180.25, "rootM": 0.6, "mmPerMetre": 20.0, "pxPerMm": 2.0, "yawDeg": 30.0, "mirrored": False},
    {"xPx": 90.0, "groundPx": 140.0, "rootM": -0.3, "mmPerMetre": 10.0, "pxPerMm": 3.78, "yawDeg": 90.0, "mirrored": True},
    {"xPx": 400.0, "groundPx": 250.0, "rootM": 1.25, "mmPerMetre": 5.0, "pxPerMm": 1.5, "yawDeg": -45.0, "mirrored": True},
]
POINTS = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.8, 0.0], [0.0, 0.0, 0.5], [-0.8, 1.2, -0.4], [2.5, 0.3, 1.1]]


def paper(viewpoint, at):
    x, y, z = at
    return np.array([x, y if viewpoint == "elevation" else z])


def stage_point(viewpoint, placing, at):
    k = placing["mmPerMetre"] * placing["pxPerMm"]
    q = paper(viewpoint, at)
    flip = -1.0 if placing["mirrored"] and viewpoint == "elevation" else 1.0
    side = -1.0 if placing["mirrored"] and viewpoint == "plan" else 1.0
    shift = -placing["rootM"] * k
    local = np.array([shift + flip * q[0] * k, -q[1] * k * side])
    theta = np.deg2rad(-placing["yawDeg"]) if viewpoint == "plan" else 0.0
    rotation = np.array([[np.cos(theta), -np.sin(theta)], [np.sin(theta), np.cos(theta)]])
    return np.array([placing["xPx"], placing["groundPx"]]) + rotation @ local


STANDINGS = [
    {"xM": 0.0, "zM": 0.0, "yawDeg": 0.0, "rootM": 0.0},
    {"xM": 3.0, "zM": -1.5, "yawDeg": 90.0, "rootM": 0.0},
    {"xM": 1.25, "zM": 2.0, "yawDeg": 35.0, "rootM": 0.8},
    {"xM": -2.0, "zM": 0.5, "yawDeg": -120.0, "rootM": 1.4},
]
LOCALS = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.8, 0.0], [0.0, 0.0, 1.0], [0.7, 1.1, -0.6]]


def scene_point(standing, local):
    x, y, z = local
    model = np.array([z, y, x - standing["rootM"]])
    turned = Rotation.from_euler("y", standing["yawDeg"], degrees=True).apply(model) + np.array([standing["zM"], 0.0, standing["xM"]])
    return [float(turned[2]), float(turned[1]), float(turned[0])]


# the fields of the air in the order of the address: stored field, address name, factor stored -> shown, decimals shown
ENVIRONMENT = [("airTempC", "air", 1.0, 1), ("meanRadiantTempC", "mrt", 1.0, 1), ("skyTempC", "sky", 1.0, 1), ("groundTempC", "gnd", 1.0, 1), ("relativeHumidity", "rh", 100.0, 0), ("windMS", "wind", 1.0, 1), ("windDirectionDeg", "wdir", 1.0, 0), ("solarWM2", "sun", 1.0, 0), ("diffuseFraction", "dif", 100.0, 0), ("pressurePa", "hpa", 0.01, 2)]
FLOW = [("roughnessM", "z0", 1.0, 3), ("referenceHeightM", "zr", 1.0, 1), ("turbulenceIntensity", "ti", 100.0, 0), ("turbulenceFloorMS", "tf", 1.0, 2), ("lagrangianTimeS", "tt", 1.0, 1), ("lifeS", "life", 1.0, 0), ("seed", "seed", 1.0, 0)]
MARKS = [("spacingMm", "fsp", 1.0, 1), ("minStreakMm", "fst", 1.0, 1), ("periodS", "fpe", 1.0, 1), ("exposureS", "fex", 1.0, 2), ("trailS", "ftr", 1.0, 1), ("strokeMm", "fsw", 1.0, 2)]
LAYER_CODES = {"streams": "s", "tracers": "t", "moisture": "m", "fog": "f", "pathlines": "p"}
LAYER_ORDER = ["streams", "tracers", "moisture", "fog", "pathlines"]
DEFAULT_LAYERS = ["streams", "tracers", "moisture", "fog"]


def shown(value, factor, digits):
    return f"{round(value * factor, digits):.{digits}f}".rstrip("0").rstrip(".") if digits else f"{round(value * factor):d}"


def token(air):
    pairs = []
    layers = air["flow"]
    if sorted(layers) != sorted(DEFAULT_LAYERS):
        pairs.append(("fl", "0" if not layers else ",".join(LAYER_CODES[layer] for layer in LAYER_ORDER if layer in layers)))
    if air["preset"] is not None:
        pairs.append(("env", air["preset"]))
    for key, name, factor, digits in ENVIRONMENT:
        if key in air["environment"]:
            pairs.append((name, shown(air["environment"][key], factor, digits)))
    if air["flowSettings"].get("profile") == "logarithmic":
        pairs.append(("wp", "log"))
    for key, name, factor, digits in FLOW:
        if key in air["flowSettings"]:
            pairs.append((name, shown(air["flowSettings"][key], factor, digits)))
    for key, name, factor, digits in MARKS:
        if key in air["flowDetail"]:
            pairs.append((name, shown(air["flowDetail"][key], factor, digits)))
    return ";".join(f"{name}:{value}" for name, value in pairs)


AIRS = [
    {"preset": None, "environment": {}, "flow": DEFAULT_LAYERS, "flowSettings": {}, "flowDetail": {}},
    {"preset": None, "environment": {"windMS": 3.0, "windDirectionDeg": 90}, "flow": DEFAULT_LAYERS, "flowSettings": {}, "flowDetail": {}},
    {"preset": None, "environment": {"airTempC": -5.5, "relativeHumidity": 0.85, "pressurePa": 95000}, "flow": ["streams", "fog"], "flowSettings": {"profile": "logarithmic", "roughnessM": 0.1, "turbulenceIntensity": 0.25, "seed": 7}, "flowDetail": {"spacingMm": 4.5, "trailS": 6}},
    {"preset": "winter-overcast", "environment": {"relativeHumidity": 0.4}, "flow": [], "flowSettings": {"lifeS": 12}, "flowDetail": {}},
    {"preset": None, "environment": {}, "flow": ["streams", "tracers", "moisture", "fog", "pathlines"], "flowSettings": {}, "flowDetail": {"strokeMm": 0.5}},
]


def build():
    projection = []
    for viewpoint in ["elevation", "plan"]:
        for placing in PLACINGS:
            projection.append({"viewpoint": viewpoint, "placing": placing, "points": [{"at": at, "px": [round(float(v), 9) for v in stage_point(viewpoint, placing, at)]} for at in POINTS]})
    standing = [{"standing": s, "points": [{"local": local, "scene": [round(v, 9) for v in scene_point(s, local)]} for local in LOCALS]} for s in STANDINGS]
    tokens = [{"air": air, "token": token(air)} for air in AIRS]
    return {"projection": projection, "standing": standing, "tokens": tokens}


def main():
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if "--write" in sys.argv:
        FIXTURE.write_text(text, encoding="utf8")
        return 0
    if FIXTURE.read_text(encoding="utf8") != text:
        print(f"{FIXTURE} differs from the oracle; run with --write", file=sys.stderr)
        return 1
    return 0


sys.exit(main())
