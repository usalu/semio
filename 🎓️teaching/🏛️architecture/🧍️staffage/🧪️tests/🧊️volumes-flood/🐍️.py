"""🌊️ Oracle of the flood from outside (C31) and of the contents of closed and glazed cavities (E3): trimesh and scipy decide, from the very triangles the kernel tessellated, which faces of a region the air from outside reaches and which belong to the contents of a closed cavity.

Input: a JSON document `{"pitch": metres, "eps": metres, "cover": metres, "seam": metres, "cases": [{"name", "target": region, "transparent": [region], "solids": [{"region", "positions", "indices"}], "ownedAreaM2"}]}`.
Output of the flood of one case: `{"area": m2, "seen": m2}`.

Method, sharing no code with the product: every mesh is voxelised at `pitch` (its trimesh triangles sampled on a lattice of half a pitch along the shortest edge and the next one, the cells of the samples nudged by a quarter pitch in every direction are surface cells), the cells no surface touches are labelled into connected components (scipy `ndimage.label`, six neighbours) and the component of the grid corner is the outside. The faces of the target region are sampled by area (systematically along the cumulated face areas, uniformly within a face); a sample is dropped when its probe `eps` out of the face lies inside another mesh of the target region (parity of the crossings of one skewed ray with the triangles trimesh welded and oriented, in numpy); it reaches when the first free cell met by stepping out along the normal, or along one of the four directions 45 degrees to it (a ledge narrower than a cell beside another surface), at most three pitches, belongs to the outside, or when its probe lies inside a mesh of another region, or such a mesh is met within `cover` in front of the face, that mesh has itself a sample the outside reaches and, stepping on along the normal by half of `cover`, the first point that lies outside every mesh (and stays so for `cover`) is reached by the outside (a part that passes through a closed shell covers nothing inside it). A sample that does neither is a cavity sample when, stepping from it against the normal in quarter pitches, the first point that lies outside every mesh of the target region (and stays so for `seam`) is not reached by the outside; the region counts its cavity samples only when they outweigh the others (E3). `seen` floods again without the meshes of the `transparent` regions and counts the samples whose probe that flood reaches.

The solids come from the raw bytes of the subject run (`@oracle-input-subject-raw`) with the owned outer area of every case; the oracle floods them and answers whether its own area equals the hand value of the fixture, whether the owned area agrees with it and whether the seen area equals the hand value. The scenarios of hand values restate the arithmetic of the fixture and the geometry of the casing and of the slit with numpy and trimesh.

@see https://trimesh.org/trimesh.voxel.html
@see https://docs.scipy.org/doc/scipy/reference/generated/scipy.ndimage.label.html
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

import numpy as np
import trimesh
from scipy import ndimage

from semio_repo_test import Adapter, Outcome


def solid(entry):
    m = trimesh.Trimesh(np.array(entry["positions"]).reshape(-1, 3), np.array(entry["indices"]).reshape(-1, 3), process=False)
    m.merge_vertices(merge_tex=False, merge_norm=False, digits_vertex=7)
    trimesh.repair.fix_normals(m)
    if m.volume < 0:
        m.invert()
    return m


RAY = np.array([0.000123, 0.000317, 1.0]) / np.linalg.norm([0.000123, 0.000317, 1.0])


def within(m, points):
    near = np.flatnonzero(np.all((points >= m.bounds[0]) & (points <= m.bounds[1]), axis=1))
    hit = np.zeros(len(points), dtype=bool)
    if len(near) == 0:
        return hit
    tri = m.triangles
    origin, e1, e2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    h = np.cross(RAY, e2)
    det = (e1 * h).sum(axis=1)
    sound = np.abs(det) > 1e-18
    inv = np.where(sound, 1 / np.where(sound, det, 1), 0)
    chunk = max(1, 300_000 // len(tri))
    for start in range(0, len(near), chunk):
        rows = near[start:start + chunk]
        s = points[rows, None, :] - origin[None]
        u = (s * h).sum(axis=2) * inv
        q = np.cross(s, e1[None])
        v = (q * RAY).sum(axis=2) * inv
        t = (q * e2[None]).sum(axis=2) * inv
        crossings = (sound & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0)).sum(axis=1)
        hit[rows] = crossings % 2 == 1
    return hit


def samples(m, n, rng):
    faces = np.minimum(len(m.faces) - 1, np.searchsorted(np.cumsum(m.area_faces) / m.area_faces.sum(), (rng.random() + np.arange(n)) / n))
    r = rng.random((n, 2))
    flip = r.sum(axis=1) > 1
    r[flip] = 1 - r[flip]
    tri = m.triangles[faces]
    return tri[:, 0] + r[:, :1] * (tri[:, 1] - tri[:, 0]) + r[:, 1:] * (tri[:, 2] - tri[:, 0]), m.face_normals[faces]


def surface(m, spacing):
    tri = m.triangles
    lengths = np.linalg.norm(tri[:, [1, 2, 0]] - tri, axis=2)
    first = np.argmin(lengths, axis=1)
    rows = np.arange(len(tri))
    a, b, c = tri[rows, first], tri[rows, (first + 1) % 3], tri[rows, (first + 2) % 3]
    ab, ac = b - a, c - a
    n1 = np.maximum(1, np.ceil(np.linalg.norm(ab, axis=1) / spacing).astype(int))
    n2 = np.maximum(1, np.ceil(np.linalg.norm(ac, axis=1) / spacing).astype(int))
    for k1, k2 in np.unique(np.stack([n1, n2], axis=1), axis=0):
        pick = np.flatnonzero((n1 == k1) & (n2 == k2))
        i, j = np.meshgrid(np.arange(k1 + 1) / k1, np.arange(k2 + 1) / k2, indexing="ij")
        keep = i + j <= 1 + 1e-12
        u, v = i[keep][None, :, None], j[keep][None, :, None]
        chunk = max(1, 500_000 // int(keep.sum()))
        for start in range(0, len(pick), chunk):
            rows = pick[start:start + chunk]
            yield (a[rows, None] + u * ab[rows, None] + v * ac[rows, None]).reshape(-1, 3)


def flood(meshes, lo, shape, pitch):
    wall = np.zeros(shape, dtype=bool)
    for m in meshes:
        for points in surface(m, pitch / 2):
            for dx in (-0.26, 0.26):
                for dy in (-0.26, 0.26):
                    for dz in (-0.26, 0.26):
                        idx = np.floor((points + np.array([dx, dy, dz]) * pitch - lo) / pitch).astype(int)
                        wall[idx[:, 0], idx[:, 1], idx[:, 2]] = True
    labels, _ = ndimage.label(~wall)
    outside = labels[0, 0, 0]

    def along(points, directions):
        out = np.zeros(len(points), dtype=bool)
        done = np.zeros(len(points), dtype=bool)
        for step in np.arange(0.25, 3.01, 0.25):
            idx = np.clip(np.floor((points + directions * step * pitch - lo) / pitch).astype(int), 0, np.array(shape) - 1)
            free = ~wall[idx[:, 0], idx[:, 1], idx[:, 2]] & ~done
            out[free] = labels[idx[free, 0], idx[free, 1], idx[free, 2]] == outside
            done |= free
        return out

    def reached(points, normals):
        out = along(points, normals)
        if len(points) == 0:
            return out
        side = np.cross(normals, np.where(np.abs(normals[:, :1]) < 0.9, [[1.0, 0.0, 0.0]], [[0.0, 1.0, 0.0]]))
        side /= np.linalg.norm(side, axis=1, keepdims=True)
        other = np.cross(normals, side)
        for tangent in (side, -side, other, -other):
            todo = np.flatnonzero(~out)
            out[todo] = along(points[todo], (normals[todo] + tangent[todo]) / np.sqrt(2))
        return out

    return reached


def measure(case, pitch, eps, cover, seam):
    meshes = [solid(e) for e in case["solids"]]
    regions = [e["region"] for e in case["solids"]]
    lo = np.min([m.bounds[0] for m in meshes], axis=0) - 4 * pitch
    hi = np.max([m.bounds[1] for m in meshes], axis=0) + 4 * pitch
    shape = tuple(np.ceil((hi - lo) / pitch).astype(int) + 1)
    reached = flood(meshes, lo, shape, pitch)
    clear = set(case.get("transparent", []))
    seen_from = flood([m for m, r in zip(meshes, regions) if r not in clear], lo, shape, pitch)
    own = [m for m, r in zip(meshes, regions) if r == case["target"]]
    span = float(np.linalg.norm(hi - lo))

    def inside_own(points):
        hit = np.zeros(len(points), dtype=bool)
        for m in own:
            hit |= within(m, points)
        return hit

    def closure(p, n):
        out = np.ones(len(p), dtype=bool)
        todo = np.arange(len(p))
        t = eps
        while len(todo) > 0 and t < span:
            free = ~inside_own(p[todo] - n[todo] * t)
            for extra in (seam / 2, seam):
                free &= ~inside_own(p[todo] - n[todo] * (t + extra))
            exits = todo[free]
            out[exits] = reached(p[exits] - n[exits] * t, -n[exits])
            todo = todo[~free]
            t += pitch / 4
        return out

    def inside_any(points):
        hit = np.zeros(len(points), dtype=bool)
        for m in meshes:
            hit |= within(m, points)
        return hit

    def beyond(p, n):
        out = np.ones(len(p), dtype=bool)
        todo = np.arange(len(p))
        step = cover / 2
        ahead = [~inside_any(p + n * (eps + k * step)) for k in range(2)]
        k = 0
        while len(todo) > 0 and eps + k * step < span:
            ahead.append(np.zeros(len(p), dtype=bool))
            ahead[k + 2][todo] = ~inside_any(p[todo] + n[todo] * (eps + (k + 2) * step))
            free = ahead[k][todo] & ahead[k + 1][todo] & ahead[k + 2][todo]
            exits = todo[free]
            out[exits] = reached(p[exits] + n[exits] * (eps + k * step), n[exits])
            todo = todo[~free]
            k += 1
        return out

    rng = np.random.default_rng(31)
    open_mesh = []
    for m in meshes:
        p, n = samples(m, 4000, rng)
        open_mesh.append(bool(reached(p + n * eps, n).any()))
    outer = 0.0
    cavity = 0.0
    seen = 0.0
    for k, m in enumerate(meshes):
        if regions[k] != case["target"]:
            continue
        count = 20000
        p, n = samples(m, count, rng)
        probes = p + n * eps
        buried = np.zeros(count, dtype=bool)
        covered = np.zeros(count, dtype=bool)
        for j, other in enumerate(meshes):
            if j == k:
                continue
            if regions[j] == case["target"]:
                buried |= within(other, probes)
            elif open_mesh[j]:
                for distance in (eps, cover / 4, cover / 2, 3 * cover / 4, cover):
                    covered |= within(other, p + n * distance)
        air = reached(probes, n)
        behind = np.flatnonzero(~buried & ~air & covered)
        covered[behind] = beyond(p[behind], n[behind])
        counts = ~buried & (air | covered)
        candidates = np.flatnonzero(~buried & ~counts)
        inner = np.zeros(count, dtype=bool)
        inner[candidates] = ~closure(p[candidates], n[candidates])
        outer += float(m.area * counts.mean())
        cavity += float(m.area * inner.mean())
        seen += float(m.area * (~buried & seen_from(probes, n)).mean())
    return {"area": outer + (cavity if cavity > outer else 0.0), "seen": seen}


ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🧊️volumes-flood/🔣️.json").read_text(encoding="utf-8"))
PAPER_FEATURE_M = 0.00015
FEATURE_M = round(PAPER_FEATURE_M * 50, 12)
CASES = {case["name"]: case for case in VECTORS["cases"]}
CLOSED = ["a tube capped at both ends", "an open tube", "a tube capped at one end", "a casing of six panels", "a casing with a slot of 20 mm", "a casing with a slit of 1 mm"]
COVERS = ["a tube closed by caps of another region", "the caps that close a tube of another region", "a block on a slab of another region", "a block 1 mm above a slab of another region", "a casing around a core of another region"]
THROUGH = ["a casing with a bar of another region reaching in over its floor"]
GLAZED = [name for name in CASES if name not in CLOSED + COVERS + THROUGH]


def nm(metres):
    return int(round(metres * 1e9))


def within_hand(value, hand):
    return abs(value - hand) <= max(VECTORS["toleranceFraction"] * hand, VECTORS["toleranceM2"])


def hand_row(case):
    row = {"name": case["name"], "area": True}
    if "unfloodedM2" in case:
        row["unflooded"] = True
        row["floodChangesArea"] = not within_hand(case["unfloodedM2"], case["areaM2"])
    if "seenM2" in case:
        row["seen"] = True
        if "opaqueSeenM2" in case:
            row["opaqueSeen"] = True
    return row


def hand_scenario(names):
    return lambda ctx: Outcome([hand_row(CASES[name]) for name in names])


def independent_flood(ctx):
    document = json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))
    cases = {case["name"]: case for case in document["cases"]}
    rows = []
    for case in VECTORS["cases"]:
        given = cases[case["name"]]
        found = measure(given, document["pitch"], document["eps"], document["cover"], document["seam"])
        row = {"name": case["name"], "oracleAreaWithinHand": bool(within_hand(found["area"], case["areaM2"])), "ownedAgreesWithOracle": bool(within_hand(given["ownedAreaM2"], found["area"]))}
        if "seenM2" in case:
            row["oracleSeenWithinHand"] = bool(within_hand(found["seen"], case["seenM2"]))
        rows.append(row)
    return Outcome(rows)


def open_in_another_pose(ctx):
    document = json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))
    pitch, eps = document["pitch"], document["eps"]
    shown = []
    for pose in document["poses"]:
        meshes = [solid(e) for e in pose["solids"]]
        lo = np.min([m.bounds[0] for m in meshes], axis=0) - 4 * pitch
        hi = np.max([m.bounds[1] for m in meshes], axis=0) + 4 * pitch
        reached = flood(meshes, lo, tuple(np.ceil((hi - lo) / pitch).astype(int) + 1), pitch)
        target = next(m for m, e in zip(meshes, pose["solids"]) if e["region"] == document["target"])
        points, normals = samples(target, 4000, np.random.default_rng(31))
        shown.append(bool(reached(points + normals * eps, normals).mean() >= 0.05))
    return Outcome({"reportedWithoutThePose": not shown[0], "reportedWithThePose": not any(shown)})


def hollow_arm(ctx):
    sample = VECTORS["sample"]
    bore = 2 * math.pi * 0.037 * 0.585 - 2 * math.pi * 0.04 * 0.005
    return Outcome({
        "closedLikeSolidRod": True,
        "openGrowsByTheBore": abs(bore / sample["openGainM2"] - 1) < 3 * sample["toleranceFraction"],
        "floodCellNm": nm(FEATURE_M / 4),
        "abortedStops": True,
    })


def casing_boxes():
    boxes = []
    for solid in CASES["a casing of six panels"]["solids"]:
        mesh = trimesh.creation.box(extents=np.array(solid["max"]) - np.array(solid["min"]))
        mesh.apply_translation((np.array(solid["max"]) + np.array(solid["min"])) / 2)
        boxes.append(mesh)
    return boxes


def flood_budget(ctx):
    boxes = casing_boxes()
    low = np.min([m.bounds[0] for m in boxes], axis=0)
    high = np.max([m.bounds[1] for m in boxes], axis=0)
    cell = FEATURE_M / 4
    floor_top = max(m.bounds[1][2] for m in boxes if m.bounds[1][2] < 0)
    lid_bottom = min(m.bounds[0][2] for m in boxes if m.bounds[0][2] > 0)

    def reaches(point):
        point = np.array(point)
        inside = bool(np.all(point > low) and np.all(point < high))
        return not (inside and floor_top < point[2] < lid_bottom)

    def first_hit(start, end):
        start, end = np.array(start, dtype=float), np.array(end, dtype=float)
        length = float(np.linalg.norm(end - start))
        best, index = math.inf, -1
        for k, mesh in enumerate(boxes):
            hits, _, _ = mesh.ray.intersects_location([start], [(end - start) / length])
            for hit in hits:
                distance = float(np.linalg.norm(hit - start))
                if distance <= length and distance < best:
                    best, index = distance, k
        return index

    cells = np.prod(np.ceil((high - low) / cell) + 1)
    return Outcome({
        "cellNm": nm(FEATURE_M / 4),
        "coverNm": nm(FEATURE_M / 2),
        "budgetRaisesCell": bool(cells > 2000),
        "reaches": [reaches([0, 0, 0.12]), reaches([0, 0, 0.0899]), reaches([0, 0, 0])],
        "firstHit": [first_hit([0, 0, 0], [0, 0, 0.2]), first_hit([0, 0, 0], [0, 0, 0.05])],
        "tickStops": True,
    })


def narrow_lid(ctx):
    walls = [([-.15, -.15, 0], [.15, .15, .006]), ([-.15, -.15, 0], [-.144, .15, .3]), ([.144, -.15, 0], [.15, .15, .3]), ([-.15, -.15, 0], [.15, -.144, .3]), ([-.15, .144, 0], [.15, .15, .3])]
    rows = []
    for width in (.014, 0):
        boxes = walls + [([-.15, -.15, .294], [-width / 2, .15, .3]), ([width / 2, -.15, .294], [.15, .15, .3])]
        origin = np.array([0.0, 0.0, 0.007])
        blocked = any(low[0] <= origin[0] <= high[0] and low[1] <= origin[1] <= high[1] and high[2] >= origin[2] for low, high in boxes)
        rows.append({"slitUm": int(round(width * 1e6)), "blocked": blocked, "seenAir": not blocked, "floodAir": not blocked})
    return Outcome(rows)


def air_passage(ctx):
    sample = VECTORS["sample"]
    cell = FEATURE_M / 4
    return Outcome({
        "unresolved": {"limitNm": nm(sample["unresolvedPassageM"] / 3), "cellAboveLimit": bool(cell > sample["unresolvedPassageM"] / 3), "ok": False},
        "resolved": {"cellNm": nm(sample["resolvedPassageM"] / 3), "ok": True},
    })


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("closed-cavities", hand_scenario(CLOSED))
        .oracle("other-region-covers", hand_scenario(COVERS))
        .oracle("passes-through-shell", hand_scenario(THROUGH))
        .oracle("glazed-cavities", hand_scenario(GLAZED))
        .oracle("independent-flood", independent_flood)
        .oracle("hollow-arm", hollow_arm)
        .oracle("open-in-another-pose", open_in_another_pose)
        .oracle("flood-budget", flood_budget)
        .oracle("narrow-lid", narrow_lid)
        .oracle("air-passage", air_passage)
    )
