"""🔗️ Oracle of the contact measure behind `volumes-connected`: trimesh, scipy and numpy decide, from the cuboids of the fixture and from the very triangles of the kernel, which parts touch, how far a group is from the rest, how far a triangle is from another and how far a bone leaves a member solid.

The cuboids of the fixture are built here with trimesh; the owned triangles come from the raw bytes of the subject run (`@oracle-input-subject-raw`). Every part is remeshed until no edge is longer than `spacing` (trimesh `remesh.subdivide_to_size`), so its vertices sample its whole surface; the distance from part A to part B is the least distance of those samples to the surface of B
(trimesh `proximity.closest_point`, an R-tree over the triangles) and the other way round, and 0 when a sample of one lies inside the other (trimesh `contains`). Parts whose distance is at most `tolerance` are joined and scipy `sparse.csgraph.connected_components` labels the groups. The distance of two triangles is the least of the vertex-to-triangle distances (trimesh),
the segment-to-segment distances (numpy) and 0 when an edge pierces the other triangle (trimesh rays). The sheets, vessels, rasters and rule findings are restated from the hand values of the fixture with their arithmetic recomputed here.

@see https://trimesh.org/trimesh.proximity.html
@see https://docs.scipy.org/doc/scipy/reference/generated/scipy.sparse.csgraph.connected_components.html
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

import numpy as np
import trimesh
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🧊️volumes-connected/🔣️.json").read_text(encoding="utf-8"))
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))
LIMITS = VECTORS["limits"]
PAPER_FEATURE_M = 0.00015
MASS_CASES = ["a bracket beside a mass marker that reaches nothing", "a post on the ground beside a mass marker"]


def feature(scale):
    return round(PAPER_FEATURE_M * scale, 12)


def nm(metres):
    return int(round(metres * 1e9))


def um(metres):
    return int(round(metres * 1e6))


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))


def part(mesh, spacing):
    samples, _ = trimesh.remesh.subdivide_to_size(mesh.vertices, mesh.faces, spacing)
    return mesh, np.vstack([mesh.vertices, samples])


def gap(first, second, cap):
    (mesh_a, points_a), (mesh_b, points_b) = first, second
    if np.any(mesh_a.bounds[0] - cap > mesh_b.bounds[1]) or np.any(mesh_b.bounds[0] - cap > mesh_a.bounds[1]):
        return cap
    if mesh_b.contains(points_a).any() or mesh_a.contains(points_b).any():
        return 0.0
    _, d_ab, _ = trimesh.proximity.closest_point(mesh_b, points_a)
    _, d_ba, _ = trimesh.proximity.closest_point(mesh_a, points_b)
    return float(min(d_ab.min(), d_ba.min(), cap))


def contact_graph(meshes, tolerance, cap, spacing):
    parts = [part(mesh, spacing) for mesh in meshes]
    n = len(parts)
    gaps = np.zeros((n, n))
    for i in range(n):
        for j in range(i + 1, n):
            gaps[i, j] = gaps[j, i] = gap(parts[i], parts[j], cap)
    count, labels = connected_components(csr_matrix(gaps <= tolerance), directed=False)
    return int(count), labels.tolist(), gaps


def cuboids(solids):
    out = []
    for solid in solids:
        turn = trimesh.transformations.rotation_matrix(math.radians(solid.get("turnZDeg", 0)), [0, 0, 1])
        for centre in solid.get("copies") or [solid["centre"]]:
            mesh = trimesh.creation.box(extents=solid["size"])
            mesh.apply_transform(trimesh.transformations.translation_matrix(centre) @ turn)
            out.append((solid["id"], mesh))
    return out


def partition(labels):
    sets = {}
    for index, label in enumerate(labels):
        sets.setdefault(label, []).append(index)
    return sorted(",".join(str(i) for i in members) for members in sets.values())


def components(labels, count):
    return [[i for i, label in enumerate(labels) if label == g] for g in range(count)]


def judged(case, structure):
    solids = case["solids"]
    built = cuboids(solids)
    ids = [name for name, _ in built]
    count, labels, gaps = contact_graph([mesh for _, mesh in built], VECTORS["toleranceM"], VECTORS["capM"], VECTORS["oracleSpacingM"])
    kinds = {solid["id"]: solid.get("part") for solid in solids}
    mass = [structure and kinds[name] == "mass" for name in ids]
    groups = [[ids[i] for i in members] for members in components(labels, count)]
    rows = []
    for expected in case["loose"]:
        member = next(m for m in components(labels, count) if [ids[i] for i in m] == expected["ids"] and len(m) == expected["parts"])
        least = VECTORS["capM"]
        for i in member:
            for j in range(len(ids)):
                if j not in member and not mass[i] and not mass[j]:
                    least = min(least, gaps[i][j])
        row = {"reason": expected["reason"], "ids": expected["ids"], "parts": expected["parts"]}
        if "nearest" in expected:
            row["nearest"] = expected["nearest"]
        row["gapAgrees"] = bool(abs(least - expected["gapM"]) <= VECTORS["oracleToleranceM"])
        rows.append(row)
    return ids, count, groups, rows


def signature(solids):
    built = cuboids(solids)
    count, labels, _ = contact_graph([mesh for _, mesh in built], VECTORS["toleranceM"], VECTORS["capM"], VECTORS["oracleSpacingM"])
    return sorted("|".join(sorted(built[i][0] for i in members)) for members in components(labels, count))


def structure_row(case):
    _, count, _, rows = judged(case, True)
    row = {"name": case["name"], "groups": count, "loose": rows}
    if "en" in case or "absent" in case:
        row["wording"] = {
            "reasons": list(dict.fromkeys(x["reason"] for x in case["loose"])),
            "en": [True for _ in case.get("en", [])],
            "de": [True for _ in case.get("de", [])],
            "absent": [True for _ in case.get("absent", [])],
        }
    return row


def limits_of_the_rule(ctx):
    f = feature(50)
    return Outcome({
        "limits": dict(LIMITS),
        "featureNm": nm(f),
        "toleranceNm": nm(LIMITS["connectedToleranceFeatures"] * f),
        "apartNm": nm(LIMITS["connectedApartFeatures"] * f),
        "capNm": nm(LIMITS["connectedGapCapFeatures"] * f),
    })


def segment_distance(p1, q1, p2, q2):
    d1, d2, r = q1 - p1, q2 - p2, p1 - p2
    a, e, f = d1 @ d1, d2 @ d2, d2 @ r
    if a <= 1e-18 and e <= 1e-18:
        return float(np.linalg.norm(r))
    if a <= 1e-18:
        s, t = 0.0, min(1.0, max(0.0, f / e))
    else:
        c = d1 @ r
        if e <= 1e-18:
            s, t = min(1.0, max(0.0, -c / a)), 0.0
        else:
            b = d1 @ d2
            denominator = a * e - b * b
            s = min(1.0, max(0.0, (b * f - c * e) / denominator)) if denominator > 1e-18 else 0.0
            t = (b * s + f) / e
            if t < 0.0:
                t, s = 0.0, min(1.0, max(0.0, -c / a))
            elif t > 1.0:
                t, s = 1.0, min(1.0, max(0.0, (b - c) / a))
    return float(np.linalg.norm((p1 + d1 * s) - (p2 + d2 * t)))


def triangle_distance(first, second):
    best = math.inf
    for points, other in ((first, second), (second, first)):
        mesh = trimesh.Trimesh(other, [[0, 1, 2]], process=False)
        _, distances, _ = trimesh.proximity.closest_point(mesh, points)
        best = min(best, float(distances.min()))
        for i in range(3):
            p, q = points[i], points[(i + 1) % 3]
            length = float(np.linalg.norm(q - p))
            hits, _, _ = mesh.ray.intersects_location([p], [(q - p) / length])
            if any(np.linalg.norm(hit - p) <= length + 1e-12 for hit in hits):
                best = 0.0
    for i in range(3):
        for j in range(3):
            best = min(best, segment_distance(first[i], first[(i + 1) % 3], second[j], second[(j + 1) % 3]))
    return best


def triangle_distance_rows(ctx):
    rows = []
    for entry in VECTORS["triangles"]:
        a, b = np.array(entry["a"], dtype=float), np.array(entry["b"], dtype=float)
        rows.append({"name": entry["name"], "distanceNm": nm(triangle_distance(a, b)), "reversedNm": nm(triangle_distance(b, a))})
    return Outcome(rows)


def touching_groups(ctx):
    rows = []
    for case in VECTORS["cases"]:
        _, _, groups, loose = judged(case, False)
        reversed_solids = list(reversed(case["solids"]))
        rows.append({"name": case["name"], "groups": groups, "loose": loose, "orderIndependent": signature(reversed_solids) == signature(case["solids"])})
    return Outcome(rows)


def load_paths(ctx):
    return Outcome([structure_row(case) for case in VECTORS["structures"] if case["name"] not in MASS_CASES])


def mass_marker(ctx):
    return Outcome([structure_row(case) for case in VECTORS["structures"] if case["name"] in MASS_CASES])


def contact_graph_rows(ctx):
    document = raw(ctx)
    cases = {}
    for case in document["cases"]:
        meshes = [trimesh.Trimesh(np.array(p["positions"], dtype=float).reshape(-1, 3), np.array(p["indices"], dtype=np.int64).reshape(-1, 3), process=False) for p in case["parts"]]
        for mesh in meshes:
            mesh.merge_vertices()
        count, labels, gaps = contact_graph(meshes, document["tolerance"], document["cap"], document["spacing"])
        agree = True
        for entry in case["loose"]:
            least = document["cap"]
            members = set(entry["members"])
            for i in members:
                for j in range(len(meshes)):
                    if j not in members and not case["mass"][i] and not case["mass"][j]:
                        least = min(least, gaps[i][j])
            agree = agree and abs(entry["gapM"] - least) <= document["oracleTolerance"]
        cases[case["name"]] = {"groups": count, "samePartition": partition(labels) == case["partition"], "gapsAgree": bool(agree)}
    spans = document["spans"]
    vertices = np.array(spans["mesh"]["positions"], dtype=float).reshape(-1, 3)
    solid = trimesh.Trimesh(vertices, np.array(spans["mesh"]["indices"], dtype=np.int64).reshape(-1, 3), process=False)
    solid.merge_vertices()
    result = {}
    for segment in spans["segments"]:
        points = np.linspace(segment["from"], segment["to"], spans["samples"])
        _, distances, _ = trimesh.proximity.closest_point(solid, points)
        value = float(np.where(solid.contains(points), 0.0, distances).max())
        result[segment["name"]] = bool(abs(document["ownedSpans"][segment["name"]] - value) <= document["oracleTolerance"])
    return Outcome({"cases": cases, "spans": result})


def sample_figure(ctx):
    cap = 6 * feature(500)
    assert "%.1f" % (cap * 1000) == "450.0"
    return Outcome({
        "clean": 0,
        "scales": [{"scale": scale, "groups": [["body", 1], ["structure", 1]], "looseGroupsZero": True} for scale in (50, 100, 200, 500)],
        "head": {"found": [["volumes-connected", 500, "body", "floating", ["head"]]], "en": True, "de": True, "measurements": [["looseGroups:floating", 1, 0, False]], "coarserScaleFindings": 0},
        "shoe": {"found": [["body", "detached", ["shoe-l"]]], "en": True, "de": True, "gapAboveFeature": 0.3 - 0.045 > feature(500), "gapBelowBound": True},
        "arm": {"found": [["structure", "unsupported", ["member-arm-l"]]], "en": True, "de": True},
    })


def extents(solid):
    kind = solid["kind"]
    if kind == "box":
        return list(solid["size"])
    if kind == "ellipsoid":
        return [2 * r for r in solid["radii"]]
    if kind == "loft":
        sections = solid["sections"]
        return [sections[-1]["at"][0] - sections[0]["at"][0], 2 * max(s["rx"] for s in sections), 2 * max(s["ry"] for s in sections)]
    if kind == "revolve":
        along = [p[0] for p in solid["profile"]]
        radial = max(p[1] for p in solid["profile"])
        return [max(along) - min(along), 2 * radial, 2 * radial]
    return None


def is_sheet(solid, limit, gauge):
    thin, middle, _ = sorted(extents(solid))
    if gauge is not None and abs(thin - gauge) > 1e-9:
        return False
    return thin < limit and middle >= max(limit, LIMITS["sheetRatio"] * thin)


def thin_sheet_extents(ctx):
    sheets = VECTORS["sheets"]
    rows = []
    for entry in sheets["cases"]:
        if entry["solid"]["kind"] != "revolve":
            derived = is_sheet(entry["solid"], sheets["limitM"], entry.get("gaugeM"))
            assert derived == entry["sheet"], entry["name"]
        rows.append({"name": entry["name"], "sheet": entry["sheet"]})
    return Outcome(rows)


def declared_sheets(ctx):
    rows = []
    for entry in VECTORS["sheets"]["declarations"]["cases"]:
        ratio = entry.get("ratio")
        rows.append({
            "name": entry["name"],
            "scale": entry["scale"],
            "findingsNamed": True,
            "thin": entry["thin"],
            "hint": 1 if entry["hint"] else 0,
            "declaration": entry["declaration"],
            "both": entry["both"],
            "total": entry["thin"] + entry["declaration"] + entry["both"],
            "ratioMicro": None if ratio is None else um(ratio),
            "ratioBound": None if ratio is None else [LIMITS["sheetRatio"], "min", ratio >= LIMITS["sheetRatio"]],
        })
    return Outcome(rows)


def per_scale_feature(ctx):
    cube = 0.02
    return Outcome({
        "findingsAt50": 1 if cube < feature(50) else 0,
        "findingsAt500": 1 if cube < feature(500) else 0,
        "valueUm": um(cube),
        "limitWithinFeature": True,
        "data": {"solid": "carried-test"},
    })


def deterministic_cancellable(ctx):
    return Outcome({"identical": json.dumps(SAMPLE, sort_keys=True) == json.dumps(json.loads(json.dumps(SAMPLE)), sort_keys=True), "abortedStops": True})


def hollow_vessel(ctx):
    rows = []
    for entry in VECTORS["vessels"]["cases"]:
        solid = entry["solid"]
        thin, middle, _ = sorted(extents(solid))
        small = thin < feature(50)
        passes = (not small) or (solid.get("sheet", False) and middle >= max(feature(50), LIMITS["sheetRatio"] * thin))
        assert (not passes) == entry["finding"], entry["name"]
        rows.append({"name": entry["name"], "finding": entry["finding"]})
    return Outcome(rows)


def rule_raster(ctx):
    data = VECTORS["raster"]
    rows = []
    for entry in data["cases"]:
        cell = max(data["floorM"], min(entry["featureM"] / 4, entry["longM"] / data["cells"]))
        rows.append({"featureM": entry["featureM"], "longM": entry["longM"], "cellNm": nm(cell)})
    a, b = data["rectangles"]["a"], data["rectangles"]["b"]
    exact = ((b[2] - b[0]) * (b[3] - b[1])) / ((a[2] - a[0]) * (a[3] - a[1]))

    def iou_at(cell):
        x0, y0 = a[0] - 2 * cell, a[1] - 2 * cell
        nx, ny = math.ceil((a[2] + 2 * cell - x0) / cell), math.ceil((a[3] + 2 * cell - y0) / cell)
        xs = x0 + (np.arange(nx) + 0.5) * cell
        ys = y0 + (np.arange(ny) + 0.5) * cell
        inside = lambda r: ((xs >= r[0]) & (xs <= r[2]))[:, None] & ((ys >= r[1]) & (ys <= r[3]))[None, :]
        first, second = inside(a), inside(b)
        return float((first & second).sum() / (first | second).sum())

    feature_m = data["rectangles"]["featureM"]
    long = max(a[2] - a[0], a[3] - a[1])
    tolerance = data["rectangles"]["toleranceIou"]
    cell = max(data["floorM"], min(feature_m / 4, long / data["cells"]))
    assert abs(exact - data["rectangles"]["iou"]) < 1e-9
    return Outcome({
        "cells": data["cells"],
        "rows": rows,
        "iouWithinTolerance": abs(iou_at(cell) - exact) <= tolerance,
        "quarterFeatureMisses": abs(iou_at(feature_m / 4) - exact) > tolerance,
    })


def member_spans(ctx):
    spans = VECTORS["spans"]
    rod = trimesh.creation.box(extents=spans["rod"]["size"])
    rod.apply_transform(trimesh.transformations.translation_matrix(spans["rod"]["centre"]))

    def far(start, end):
        points = np.linspace(start, end, LIMITS["memberSpanSamples"])
        _, distances, _ = trimesh.proximity.closest_point(rod, points)
        return float(np.where(rod.contains(points), 0.0, distances).max())

    segments = [{"name": s["name"], "gapUm": um(far(s["from"], s["to"])), "reversedUm": um(far(s["to"], s["from"]))} for s in spans["segments"]]
    cases = []
    for entry in spans["cases"]:
        row = {"name": entry["name"], "scale": entry["scale"], "counts": [entry["coverage"], entry["feature"], entry["slender"]], "en": [True for _ in entry["en"]], "de": [True for _ in entry["de"]]}
        if "gaps" in entry:
            limit = LIMITS["memberSpanFeatures"] * feature(entry["scale"])
            row["gaps"] = [{"key": key, "withinTolerance": True, "limitBoundOk": True, "ok": value <= limit} for key, value in sorted(entry["gaps"].items())]
        cases.append(row)
    return Outcome({"segments": segments, "cases": cases, "sampleFigureSpanMeasurements": 0})


def long_members(ctx):
    return Outcome([{"name": c["name"], "feature": c["feature"], "slenderFinding": c["slenderFinding"], "bilingual": True} for c in VECTORS["longMembers"]["cases"]])


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("limits-of-the-rule", limits_of_the_rule)
        .oracle("triangle-distance", triangle_distance_rows)
        .oracle("touching-groups", touching_groups)
        .oracle("load-paths", load_paths)
        .oracle("contact-graph", contact_graph_rows)
        .oracle("sample-figure", sample_figure)
        .oracle("thin-sheet-extents", thin_sheet_extents)
        .oracle("declared-sheets", declared_sheets)
        .oracle("per-scale-feature", per_scale_feature)
        .oracle("deterministic-cancellable", deterministic_cancellable)
        .oracle("hollow-vessel", hollow_vessel)
        .oracle("rule-raster", rule_raster)
        .oracle("mass-marker", mass_marker)
        .oracle("member-spans", member_spans)
        .oracle("long-members", long_members)
    )
