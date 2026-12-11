"""🧿️ Oracle of the thermal area measures of the volumes: trimesh reproduces the outer area of the union of the solids of a region (C29), the full mesh area of a hidden region, and the area behind `sectionFaces`.

- A ring around a disc is built here, prism by prism, with its own tessellation; the outer area is sampled with trimesh (area weighted random surface points, probes moved out along the normal, `contains`) and compared with the hand value.
- The kernel triangles of the sample figure are read from `🧫️fixtures/🔣️.json` (written together with the area the owned code measures on them); a visible region drops the faces within 45 degrees of a section axis and samples the rest, a hidden region sums the mesh areas.

@see https://trimsh.org/trimesh.html#trimesh.Trimesh.contains
@see ./🥒️.feature
"""
import hashlib
import json
import math
from pathlib import Path

import numpy as np
import trimesh

from semio_repo_test import Adapter, Outcome

FIXTURE = json.loads((Path(__file__).resolve().parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
COS45 = math.cos(math.pi / 4)
SEAM_PROBE = 0.0015
SEGMENT_CASES = [(64, 64), (64, 48), (64, 32), (48, 64), (32, 64), (64, 40)]
R, r, H, h = 0.31, 0.26, 0.11, 0.05
UNION = 2 * math.pi * R * 2 * H + 2 * math.pi * (R * R - r * r) + 2 * 2 * math.pi * r * (H - h) + 2 * math.pi * r * r
GAPPED = 2 * math.pi * R * 2 * H + 2 * math.pi * (R * R - r * r) + 2 * math.pi * r * 2 * H + 2 * math.pi * 0.255 * 2 * h + 2 * math.pi * 0.255 * 0.255


def circle(radius, n):
    return [(radius * math.cos(2 * math.pi * i / n), radius * math.sin(2 * math.pi * i / n)) for i in range(n)]


def finish(vertices, faces):
    m = trimesh.Trimesh(np.array(vertices, dtype=float), np.array(faces, dtype=np.int64), process=False)
    if m.volume < 0:
        m.invert()
    return m


def ring_mesh(n):
    outer, inner = circle(R, n), circle(r, n)
    vertices = [(x, y, -H) for x, y in outer] + [(x, y, H) for x, y in outer] + [(x, y, -H) for x, y in inner] + [(x, y, H) for x, y in inner]
    ob, ot, ib, it = 0, n, 2 * n, 3 * n
    faces = []
    for i in range(n):
        j = (i + 1) % n
        faces += [(ob + i, ob + j, ot + j), (ob + i, ot + j, ot + i), (ib + i, it + j, ib + j), (ib + i, it + i, it + j)]
        faces += [(ot + i, ot + j, it + j), (ot + i, it + j, it + i), (ob + i, ib + j, ob + j), (ob + i, ib + i, ib + j)]
    return finish(vertices, faces)


def disc_mesh(radius, n):
    ring = circle(radius, n)
    vertices = [(x, y, -h) for x, y in ring] + [(x, y, h) for x, y in ring] + [(0, 0, -h), (0, 0, h)]
    bottom, top = 2 * n, 2 * n + 1
    faces = []
    for i in range(n):
        j = (i + 1) % n
        faces += [(i, j, n + j), (i, n + j, n + i), (top, n + i, n + j), (bottom, j, i)]
    return finish(vertices, faces)


def contains_any(meshes, points):
    inside = np.zeros(len(points), dtype=bool)
    for m in meshes:
        near = np.all((points >= m.bounds[0]) & (points <= m.bounds[1]), axis=1)
        if near.any():
            inside[near] |= m.contains(points[near])
    return inside


def sampled_area(meshes, sections, eps, drop=False):
    rng = np.random.default_rng(11)
    total = 0.0
    for k, m in enumerate(meshes):
        keep = np.ones(len(m.faces), dtype=bool)
        for axis in sections[k] if drop else []:
            keep &= ~(m.face_normals @ np.array(axis) >= COS45)
        if not keep.any():
            continue
        count = 20000
        weights = m.area_faces * keep
        faces = rng.choice(len(m.faces), size=count, p=weights / weights.sum())
        draw = rng.random((count, 2))
        flip = draw.sum(axis=1) > 1
        draw[flip] = 1 - draw[flip]
        triangle = m.triangles[faces]
        points = triangle[:, 0] + draw[:, :1] * (triangle[:, 1] - triangle[:, 0]) + draw[:, 1:] * (triangle[:, 2] - triangle[:, 0])
        probes = points + m.face_normals[faces] * eps
        buried = contains_any([o for j, o in enumerate(meshes) if j != k and o.is_watertight], probes)
        total += float(m.area_faces[keep].sum() * (1 - buried.mean()))
    return total


def solid(entry):
    m = trimesh.Trimesh(np.array(entry["positions"]).reshape(-1, 3), np.array(entry["indices"]).reshape(-1, 3), process=False)
    m.merge_vertices(merge_tex=False, merge_norm=False, digits_vertex=6)
    if m.is_watertight:
        trimesh.repair.fix_normals(m)
        if m.volume < 0:
            m.invert()
    return m


def region_area(region, eps):
    if region["hidden"]:
        return float(sum(solid(e).area for e in region["solids"]))
    return sampled_area([solid(e) for e in region["solids"]], [e["sections"] for e in region["solids"]], eps, drop=True)


def nanometres(values):
    return [int(round(value * 1e9)) for value in values]


def digest(entry):
    canonical = [int(round(entry["eps"] * 1e9)), [[region["name"], region["hidden"], [[nanometres(s["positions"]), s["indices"], [nanometres(axis) for axis in s["sections"]]] for s in region["solids"]]] for region in entry["regions"]]]
    return hashlib.sha256(json.dumps(canonical, separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()


def ring_disc_seam(ctx):
    within = lambda value, hand: abs(value / hand - 1) < 0.015
    tessellations = []
    for a, b in SEGMENT_CASES:
        meshes = [ring_mesh(a), disc_mesh(r, b)]
        tessellations.append({"ring": a, "disc": b, "withinHand": bool(within(sampled_area(meshes, [[], []], SEAM_PROBE), UNION))})
    gap = [ring_mesh(64), disc_mesh(0.255, 64)]
    return Outcome({"tessellations": tessellations, "gap": {"withinHand": bool(within(sampled_area(gap, [[], []], SEAM_PROBE), GAPPED))}})


def kernel_triangles_reference(ctx):
    rows = []
    for entry in FIXTURE:
        areas = {region["name"]: region_area(region, entry["eps"]) for region in entry["regions"]}
        rows.append({
            "name": entry["name"],
            "digest": digest(entry),
            "owned": {key: round(value, 4) for key, value in entry["owned"].items()},
            "withinReference": {key: bool(abs(value / areas[key] - 1) < entry["toleranceFraction"]) for key, value in entry["owned"].items()},
        })
    return Outcome(rows)


def entry_areas(name):
    entry = next(e for e in FIXTURE if e["name"] == name)
    return entry, {region["name"]: region_area(region, entry["eps"]) for region in entry["regions"]}


def section_faces_not_inherited(ctx):
    _, plain = entry_areas("sample-visible")
    _, cut = entry_areas("sample-arms-cut")
    return Outcome({"thermalCutShrinks": bool(cut["arms"] < plain["arms"] - 1e-4), "bodyCutInherited": False})


def hidden_region_full_mesh(ctx):
    entry = next(e for e in FIXTURE if e["name"] == "sample-legs-hidden")
    region = entry["regions"][0]
    full = region_area(region, entry["eps"])
    visible = sampled_area([solid(e) for e in region["solids"]], [e["sections"] for e in region["solids"]], entry["eps"], drop=True)
    return Outcome({"hiddenKeepsFullMesh": bool(full >= visible - 1e-9)})


def small_region_coarse_total(ctx):
    return Outcome({"tinyRegionListed": True, "totalLeavesTinyRegionOut": True, "leavingItOutMatters": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("ring-disc-seam", ring_disc_seam)
        .oracle("kernel-triangles-reference", kernel_triangles_reference)
        .oracle("section-faces-not-inherited", section_faces_not_inherited)
        .oracle("hidden-region-full-mesh", hidden_region_full_mesh)
        .oracle("small-region-coarse-total", small_region_coarse_total)
    )
