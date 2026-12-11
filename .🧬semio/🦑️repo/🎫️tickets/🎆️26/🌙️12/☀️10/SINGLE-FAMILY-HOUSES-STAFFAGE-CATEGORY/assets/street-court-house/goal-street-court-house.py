#!/usr/bin/env python3
"""🎯 Measures the goal rulings 11 to 14 on a document of the house `street-court-house` from its solids and drawings alone: tiny windows of the bridge walls, the glass share of the cantilever front, the loggia railing, the curvature of the pipes, the 1:500 drawing set and the terrain beyond the footprint. Run: `python3 goal-street-court-house.py [file]` (default: the candidate next to this script); prints one JSON object.

See ../../design.md (rulings 11 to 14).
"""
import json
import math
import os
import sys

AXES = {"xy": ("x", "y", "z"), "yz": ("y", "z", "x"), "zx": ("z", "x", "y")}


def origins(rig):
    """🦴 The world origin (x, y) of every bone, summed along its parents."""
    bones = {b["id"]: b for b in rig["bones"]}

    def at(id):
        b = bones[id]
        px, py = at(b["parent"]) if b["parent"] else (0.0, 0.0)
        return (px + b["x"], py + b["y"])

    return {id: at(id) for id in bones}


def extent(solid, org):
    """📦 The world extent of an extruded solid per axis, None for other kinds."""
    if solid["kind"] != "extrude":
        return None
    a, b, c = AXES[solid["plane"]]
    ext = {a: [p[0] for p in solid["profile"]], b: [p[1] for p in solid["profile"]], c: [solid["from"], solid["to"]]}
    ox, oy = org[solid["bone"]]
    shift = {"x": ox, "y": oy, "z": 0.0}
    return {k: (round(min(v) + shift[k], 4), round(max(v) + shift[k], 4)) for k, v in ext.items()}


def union(spans):
    """➕ The total length of the union of intervals."""
    total, end = 0.0, -math.inf
    for a, b in sorted(spans):
        if b > end:
            total += b - max(a, end)
            end = b
    return total


def sagitta(sections):
    """🌙 The largest distance of a loft's section centres from the chord between its ends."""
    p, q = sections[0]["at"], sections[-1]["at"]
    chord = [q[i] - p[i] for i in range(3)]
    length = math.sqrt(sum(c * c for c in chord))
    worst = 0.0
    for s in sections:
        v = [s["at"][i] - p[i] for i in range(3)]
        t = sum(v[i] * chord[i] for i in range(3)) / length ** 2
        worst = max(worst, math.sqrt(sum((v[i] - t * chord[i]) ** 2 for i in range(3))))
    return round(length, 3), round(worst, 3)


def facts(asset):
    """🧾 The measured facts per scale and for the whole document."""
    org = origins(asset["rig"])
    out = {"scales": {}}
    for s, volume in asset["volumes"].items():
        body = volume["body"]
        ext = {x["id"]: extent(x, org) for x in body}
        tiny = [x for x in body if "tiny-window" in x["id"]]
        cant = [x for x in tiny if x["bone"] == "cantilever"]
        shell = [ext[x["id"]] for x in body if x["bone"] == "cantilever" and x["role"] == "body" and x["material"] != "plasterboard" and ext[x["id"]]]
        face_y = (min(e["y"][0] for e in shell), max(e["y"][1] for e in shell))
        face_z = (min(e["z"][0] for e in shell), max(e["z"][1] for e in shell))
        tip = max(e["x"][1] for e in shell)
        face = (face_y[1] - face_y[0]) * (face_z[1] - face_z[0])
        front = [x for x in body if x["id"].startswith("loggia-glass")]
        heights = {ext[x["id"]]["y"] for x in front}
        glass = union([ext[x["id"]]["z"] for x in front]) * (max(h[1] for h in heights) - min(h[0] for h in heights))
        rail = next(x for x in body if x["id"] == "loggia-railing")
        pipes = [x for x in body if x["kind"] == "loft"]
        house = [ext[x["id"]] for x in body if x["bone"] in ("house", "cantilever", "court-fence", "sliding-door") and ext[x["id"]]]
        ground = [ext[x["id"]] for x in body if x["role"] == "ground"]
        foot = {k: (min(e[k][0] for e in house), max(e[k][1] for e in house)) for k in ("x", "z")}
        plot = {k: (min(e[k][0] for e in ground), max(e[k][1] for e in ground)) for k in ("x", "z")}
        drawings = asset["representations"][s]["drawings"]
        out["scales"][s] = {
            "solids": len(body),
            "tinyPanes": len(tiny), "tinyPanesInCantileverWalls": len(cant),
            "tinyPaneMaxM": max((round(max(ext[x["id"]]["x"][1] - ext[x["id"]]["x"][0], ext[x["id"]]["y"][1] - ext[x["id"]]["y"][0]), 3) for x in tiny), default=None),
            "tinyMaterialsRoles": sorted({f'{x["material"]}/{x["role"]}' for x in tiny}),
            "frontFaceM2": round(face, 3), "frontGlassM2": round(glass, 3), "frontGlassShare": round(glass / face, 4), "frontGlassSolids": [x["id"] for x in front],
            "railing": {"material": rail["material"], "role": rail["role"], "bone": rail["bone"], "x": ext["loggia-railing"]["x"], "y": ext["loggia-railing"]["y"], "z": ext["loggia-railing"]["z"]},
            "loggiaDepthM": round(ext["loggia-railing"]["x"][0] - max(ext[x["id"]]["x"][1] for x in front), 3), "cantileverTipX": tip,
            "curvedPipes": [{"id": x["id"], "material": x["material"], "sections": len(x["sections"]), "slender": x.get("slender", False), "chordM": sagitta(x["sections"])[0], "sagittaM": sagitta(x["sections"])[1]} for x in pipes],
            "footprint": foot, "plot": plot,
            "terrainBeyondFootprintM": {"south": round(foot["x"][0] - plot["x"][0], 3), "north": round(plot["x"][1] - foot["x"][1], 3), "east": round(foot["z"][0] - plot["z"][0], 3), "west": round(plot["z"][1] - foot["z"][1], 3)},
            "drawings": [d["id"] for d in drawings],
            "sitePlanTexts": {g["id"]: g["text"] for d in drawings if d["kind"] == "site-plan" for g in d["geometry"] if g.get("kind") == "text"},
        }
    out["pipes"] = asset["building"]["pipes"]
    out["cantilevers"] = asset["building"]["cantilevers"]
    out["features"] = asset["building"]["features"]
    return out


if __name__ == "__main__":
    path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json")
    with open(path, encoding="utf8") as f:
        print(json.dumps(facts(json.load(f)["asset"]), ensure_ascii=False, indent=1))
