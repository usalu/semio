"""🎞️ Oracle of the clip contract. An independent derivation with the standard library re-reads the two player assets (raw JSON: clip events, ballistic phases, anchors) and checks the events of the derived contract; numpy checks the paths (frame grid, start at zero, physically bounded speed and acceleration of the pelvis, hold path ending near the release).

The evaluated positions (contact point, travel) need the staffage evaluation and are compared against the figure bake in 🟦️.ts (the kernel pose of the pelvis); here the events and the grid are independent of the TypeScript derivation.

@see ./🟦️.ts — the TypeScript test; ./🥒️.feature — the specification
Usage: python 🐍️.py"""
import json
import math
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
HUMANS = ROOT.parent / "🏛️architecture" / "🧍️staffage" / "🗂️catalog" / "👤️humans"
ASSETS = {"indoor": "volleyball-player", "beach": "beach-volleyball-player"}
derived = json.loads((ROOT / "🗂️catalog" / "🎞️clips" / "🧮️derived" / "🔣️.json").read_text())
HZ = derived["hz"]
failures = []


def check(cond, msg):
    if not cond:
        failures.append(msg)


for discipline, asset_id in ASSETS.items():
    asset = json.loads((HUMANS / asset_id / "🔣️.json").read_text())["asset"]
    ball = {a["id"] for a in asset["anchors"] if a["kind"] == "attachment"}
    got = derived["players"][discipline]["clips"]
    if discipline == "indoor":
        clip = next(c for c in asset["clips"] if c["id"] == "pokey")
        contact = got["pokey"]
        key = next(k for k in clip["keys"] if k["t"] == contact["contactS"])
        anchor = next(a for a in asset["anchors"] if a["id"] == contact["contactAnchor"])
        finger = next(v for v in asset["volumes"]["50"]["body"] if v["id"] == "finger-2-r")
        centre = np.array([anchor[axis] for axis in "xyz"])
        radius = 0.66 / (2 * np.pi)
        check(anchor["bone"] == finger["bone"] == "fingers-r", "indoor pokey: articulated knuckle")
        check(centre[1] < finger["p1"][1], "indoor pokey: ball on dorsal side")
        check(np.isclose(np.linalg.norm(centre - finger["p1"]), radius + finger["r1"]), "indoor pokey: tangent ball")
        check(key["bones"]["fingers-r"]["angleDeg"] == 40, "indoor pokey: bent fingers at contact")
    pancake = got.get("pancake")
    check(pancake is not None, f"{discipline}: missing pancake")
    if pancake:
        radius = (0.66 if discipline == "indoor" else 0.67) / (2 * np.pi)
        clearance = pancake["contact"]["heightM"] - radius
        check(0.018 < clearance < 0.065, f"{discipline}: back of hand {clearance:.3f} m over court")
        check(pancake["contactAnchor"] == "ball-dorsum-r", f"{discipline}: dorsal hand contact")
    serve = got.get("underhand-serve")
    check(serve is not None, f"{discipline}: missing underhand serve")
    if serve:
        heights = np.array([serve["release"]["heightM"], serve["contact"]["heightM"]])
        check(np.all((0.7 < heights) & (heights < 1.35)), f"{discipline}: underhand release and strike heights {heights}")
        check(0 < serve["contactS"] - serve["releaseS"] <= 0.25, f"{discipline}: short underhand release")
        check("takeoffS" not in serve and serve["releaseAnchor"] != serve["contactAnchor"], f"{discipline}: grounded off-hand release")

    check(set(got) == {c["id"] for c in asset["clips"]}, f"{discipline}: clip set")
    for clip in asset["clips"]:
        c = got[clip["id"]]
        tag = f"{discipline} {clip['id']}"
        check(math.isclose(c["durationS"], clip["durationS"]) and c["loop"] == clip["loop"], f"{tag}: duration or loop")
        events = sorted((e for e in clip["events"] if e.get("target") in ball), key=lambda e: e["t"])
        contacts = [e for e in events if e["title"]["en"].startswith("Ball contact")]
        if not contacts:
            check("contactS" not in c, f"{tag}: contact without event")
            continue
        hit = contacts[0]
        check(math.isclose(c["contactS"], hit["t"]) and c["contactAnchor"] == hit["target"], f"{tag}: contact")
        leaves = [e for e in events if e["title"]["en"].startswith("Ball leaves")]
        release = next((e for e in leaves if e["t"] < hit["t"]), None)
        check(("releaseS" in c) == (release is not None), f"{tag}: release presence")
        if release:
            check(math.isclose(c["releaseS"], release["t"]) and c["releaseAnchor"] == release["target"], f"{tag}: release")
        flights = [p for p in clip["phases"] if p.get("ballistic") and p["fromS"] - 1e-9 <= hit["t"] <= p["toS"] + 1e-9]
        check(("takeoffS" in c) == bool(flights), f"{tag}: flight presence")
        if flights:
            check(math.isclose(c["takeoffS"], flights[0]["fromS"]) and math.isclose(c["landingS"], flights[0]["toS"]), f"{tag}: flight")
        frames = max(2, math.ceil(clip["durationS"] * HZ) + 1)
        dt = clip["durationS"] / (frames - 1)
        if "travel" in c:
            fwd, left = np.array(c["travel"]["forwardM"]), np.array(c["travel"]["leftM"])
            check(len(fwd) == frames == len(left), f"{tag}: travel grid")
            check(abs(fwd[0]) < 1e-9 and abs(left[0]) < 1e-9, f"{tag}: travel starts at zero")
            speed = np.hypot(np.diff(fwd), np.diff(left)) / dt
            check(speed.max() < 8.0, f"{tag}: court speed {speed.max():.2f} m/s")
            acc = np.abs(np.diff(speed)) / dt
            check(acc.max() < 60.0, f"{tag}: court acceleration {acc.max():.1f} m/s2")
        if "hold" in c:
            n = len(c["hold"]["forwardM"])
            check((n - 1) * dt >= c["releaseS"] - 1e-9 and (n - 2) * dt < c["releaseS"] + 1e-9, f"{tag}: hold grid")
            end = np.array([c["hold"]["forwardM"][-1], c["hold"]["heightM"][-1], c["hold"]["leftM"][-1]])
            at = np.array([c["release"]["forwardM"], c["release"]["heightM"], c["release"]["leftM"]])
            check(np.linalg.norm(end - at) < 0.35, f"{tag}: hold ends near release")
        check((0.105 if clip["id"] == "pancake" else 0.2) < c["contact"]["heightM"] < 3.4, f"{tag}: contact height {c['contact']['heightM']}")

if failures:
    print("\n".join(failures))
    sys.exit(1)
print("clip contract oracle: ok")
