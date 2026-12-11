"""⭕️ Oracle of the roundness of the tessellated solids: numpy and trimesh recompute the segments of the rule and measure, on the very triangles and normals the kernel produced (the raw bytes of the subject run), how round each mesh is.

The subject states what the rule claims for every mesh; this oracle counts the meridians (trimesh vertices), measures the gap between the mesh and the analytic circle or sphere (trimesh `triangles_center`, `edges_unique`, `face_normals`), the angle between every vertex normal and the analytic normal and the hard rim vertices, and answers every check of the scenarios as a measured fact.

@see https://trimesh.org/trimesh.base.html
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

import numpy as np
import trimesh

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🧊️model-roundness/🔣️.json").read_text(encoding="utf-8"))
RULE = VECTORS["rule"]


def r9(value):
    return float("%.9g" % value)


def feature(scale):
    return RULE["paperFeatureMm"] * scale / 1000


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))


def measure(entry):
    r, length = entry["radiusM"], entry["lengthM"]
    ratio = min(1.0, entry["chordM"] / r)
    chord = entry["minSegments"] if ratio >= 1 else math.ceil(math.pi / math.acos(1 - ratio))
    floor = entry["roundSegments"] if r > entry["featureM"] else 0
    expected = min(entry["maxSegments"], max(entry["minSegments"], chord, floor))
    vertices = np.array(entry["positions"], dtype=float).reshape(-1, 3)
    normals = np.array(entry["normals"], dtype=float).reshape(-1, 3)
    mesh = trimesh.Trimesh(vertices, np.array(entry["indices"]).reshape(-1, 3), process=False)
    radial = np.hypot(vertices[:, 0], vertices[:, 2])
    off = radial > 1e-9 * max(r, 1e-9) + 1e-12
    turns = np.round(np.arctan2(vertices[off, 2], vertices[off, 0]) / (2 * math.pi) * 1e6).astype(int) % 1000000
    out = {"expectedSegments": expected, "meridians": int(len(np.unique(turns))), "triangles": int(len(mesh.faces)), "gapM": 0.0, "normalErrorDeg": 0.0, "hardRim": 0}
    kind = entry["kind"]
    if kind == "revolved":
        return out
    mid = (mesh.vertices[mesh.edges_unique[:, 0]] + mesh.vertices[mesh.edges_unique[:, 1]]) / 2
    if kind == "sphere":
        points = np.vstack([mesh.triangles_center, mid])
        out["gapM"] = float(r - np.linalg.norm(points, axis=1).min())
        analytic = vertices / np.linalg.norm(vertices, axis=1)[:, None]
        cosine = np.clip((normals * analytic).sum(axis=1), -1, 1)
        out["normalErrorDeg"] = float(np.degrees(np.arccos(cosine)).max())
        return out
    tolerance = 1e-9 * r
    barrel = np.abs(mesh.face_normals[:, 1]) < 0.3
    inside = (mesh.triangles[:, :, 1].min(axis=1) >= -tolerance) & (mesh.triangles[:, :, 1].max(axis=1) <= length + tolerance)
    centres = mesh.triangles_center[barrel & inside]
    on = np.abs(radial - r) < 1e-6 * r
    between = (mid[:, 1] >= -tolerance) & (mid[:, 1] <= length + tolerance) & on[mesh.edges_unique[:, 0]] & on[mesh.edges_unique[:, 1]]
    points = np.vstack([centres, mid[between]])
    out["gapM"] = float(r - np.hypot(points[:, 0], points[:, 2]).min())
    side = (np.abs(normals[:, 1]) < 0.3) & (np.abs(radial - r) < 1e-6 * r) & (vertices[:, 1] >= -tolerance) & (vertices[:, 1] <= length + tolerance)
    analytic = np.zeros_like(vertices[side])
    analytic[:, 0] = vertices[side, 0] / radial[side]
    analytic[:, 2] = vertices[side, 2] / radial[side]
    cosine = np.clip((normals[side] * analytic).sum(axis=1), -1, 1)
    out["normalErrorDeg"] = float(np.degrees(np.arccos(cosine)).max())
    rim = (np.abs(radial - r) < 1e-6 * r) & ((np.abs(vertices[:, 1]) < tolerance) | (np.abs(vertices[:, 1] - length) < tolerance)) & (np.abs(normals[:, 1]) > 0.9)
    out["hardRim"] = int(rim.sum())
    return out


def quality_rule(ctx):
    projection = {}
    for asset in VECTORS["assets"]:
        scales = {}
        chords = []
        for scale in VECTORS["scales"]:
            chord = min(asset["largestM"] * max(scale, RULE["referenceScale"]) / (RULE["referenceScale"] * RULE["largestPerChord"]), RULE["chordPerFeature"] * feature(scale))
            chords.append(chord)
            scales[str(scale)] = {"chordM": r9(chord), "minSegments": RULE["minSegments"], "maxSegments": RULE["maxSegments"][str(scale)], "roundRadiusM": r9(feature(scale)), "roundSegments": RULE["roundSegments"]}
        projection[asset["name"]] = {"scales": scales, "chordsNonDecreasing": chords == sorted(chords)}
    return Outcome(projection)


def round_solids(ctx):
    projection = {}
    for entry in raw(ctx)["meshes"]:
        m = measure(entry)
        r = entry["radiusM"]
        sagitta = r * (1 - math.cos(math.pi / m["expectedSegments"]))
        capped = m["expectedSegments"] == entry["maxSegments"]
        limit = (sagitta if capped else min(sagitta, entry["chordM"])) * (2.05 if entry["kind"] == "sphere" else 1)
        within = m["expectedSegments"] <= entry["minSegments"] or m["gapM"] <= limit * (1 + 1e-6) + 1e-12
        round_floor = r <= entry["featureM"] or m["meridians"] >= min(entry["roundSegments"], entry["maxSegments"])
        projection[entry["name"]] = {
            "segments": m["meridians"],
            "triangles": m["triangles"],
            "meridiansEqualRule": m["meridians"] == m["expectedSegments"],
            "atLeastRound": bool(round_floor and m["meridians"] >= entry["minSegments"]),
            "gapWithinLimit": bool(within),
            "gapPositive": m["gapM"] > 0,
            "gapBelowMinBound": bool(m["gapM"] <= r * (1 - math.cos(math.pi / entry["minSegments"])) * 2.05),
            "normalSmooth": m["normalErrorDeg"] < 0.01,
            "hardRim": m["hardRim"],
        }
    return Outcome(projection)


def coarser_triangles(ctx):
    document = raw(ctx)
    counts = {entry["name"]: measure(entry)["triangles"] for entry in document["meshes"]}
    projection = {}
    for asset in VECTORS["assets"]:
        for radius in VECTORS["radiiM"]:
            for kind in VECTORS["kinds"]:
                series = [counts["%s/1:%s/%s/%s" % (asset["name"], scale, kind, json.dumps(radius))] for scale in VECTORS["scales"]]
                projection["%s/%s/%s" % (asset["name"], kind, json.dumps(radius))] = {"trianglesNonIncreasing": all(b <= a for a, b in zip(series, series[1:])), "counts": series}
    return Outcome(projection)


def marker_triangles(ctx):
    document = raw(ctx)
    by_name = {entry["name"]: entry for entry in document["meshes"]}
    projection = {}
    for size in document["markerSizes"]:
        scales = document["markerScales"]
        chords = [by_name["m/%s/%s/%s" % (json.dumps(size), scale, VECTORS["kinds"][0])]["chordM"] for scale in scales]
        monotone = {}
        for kind in VECTORS["kinds"]:
            series = [measure(by_name["m/%s/%s/%s" % (json.dumps(size), scale, kind)])["triangles"] for scale in scales]
            monotone[kind] = all(b <= a for a, b in zip(series, series[1:]))
        spheres = []
        for scale in scales:
            entry = by_name["m/%s/%s/sphere" % (json.dumps(size), scale)]
            ratio = min(1.0, entry["chordM"] / entry["radiusM"])
            by_chord = entry["minSegments"] if ratio >= 1 else math.ceil(math.pi / math.acos(1 - ratio))
            n = min(entry["maxSegments"], max(entry["minSegments"], by_chord, entry["roundSegments"] if entry["radiusM"] > entry["featureM"] else 0))
            spheres.append(2 * n * (math.ceil(n / 2) - 1))
        projection[json.dumps(size)] = {"chordsNonDecreasing": chords == sorted(chords), "trianglesNonIncreasing": monotone, "sphereTriangles": spheres, "markerKeepsFinest": (max(spheres) == spheres[0]) if size >= 0.1 else None}
    return Outcome(projection)


def catalog_meridians(ctx):
    projection = {}
    for run in raw(ctx)["runs"]:
        large = set(run["large"])
        rows = {}
        for entry in run["meshes"]:
            m = measure(entry)
            rows[entry["name"]] = {"segments": m["meridians"], "meridiansEqualRule": m["meridians"] == m["expectedSegments"], "largeAtLeastRound": entry["name"] not in large or m["meridians"] >= entry["roundSegments"]}
        projection[run["folder"]] = rows
    return Outcome(projection)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("quality-rule", quality_rule)
        .oracle("round-solids", round_solids)
        .oracle("coarser-triangles", coarser_triangles)
        .oracle("marker-triangles", marker_triangles)
        .oracle("catalog-meridians", catalog_meridians)
    )
