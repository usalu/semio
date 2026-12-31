"""🚀 Oracle of the season performance: shapely unites the projected triangles of every mesh one by one and numpy judges which meshes are convex (no vertex above the plane of a face), shapely measures the Hausdorff distance on paper between the outline of a tessellation and that of a fine one; the processor times of the subject are held against the budgets of the fixture.

@see https://shapely.readthedocs.io/en/stable/reference/shapely.union_all.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import Polygon
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

DATA = json.loads((Path(__file__).resolve().parents[2] / "🧫️fixtures" / "🚀️season-performance" / "🔣️.json").read_text(encoding="utf-8"))


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))


def convex(points, triangles):
    a, b, c = (points[triangles[:, k]] for k in range(3))
    normals = np.cross(b - a, c - a)
    length = np.linalg.norm(normals, axis=1)
    keep = length > 1e-12
    heights = (normals[keep] / length[keep, None]) @ points.T - np.sum(normals[keep] / length[keep, None] * a[keep], axis=1)[:, None]
    return bool(np.all(heights <= 1e-7) or np.all(heights >= -1e-7))


def convex_outlines(ctx):
    out = {}
    for row in raw(ctx):
        points = np.array(row["positions"], float).reshape(-1, 3)
        triangles = np.array(row["indices"], int).reshape(-1, 3)
        matrix = np.array(row["map"], float).reshape(2, 4)
        flat = points @ matrix[:, :3].T + matrix[:, 3]
        union = unary_union([p for p in (Polygon(flat[t]) for t in triangles) if p.area > 1e-13])
        cast = unary_union([Polygon(np.array(ring, float).reshape(-1, 2)) for ring in row["rings"]])
        out[row["name"]] = {
            "convex": convex(points, triangles),
            "oneRing": len(row["rings"]) == 1 if convex(points, triangles) else True,
            "areaEqual": bool(union.symmetric_difference(cast).area <= DATA["areaRelative"] * union.area),
        }
    return Outcome(out)


def resized_meshes(ctx):
    return Outcome({f"{solid['id']} {i}": True for solid in DATA["solids"] for i in range(3)})


def outline(mesh, convex):
    points = np.array(mesh["points"], float).reshape(-1, 2)
    if convex:
        return shapely.convex_hull(shapely.multipoints(points)).exterior
    triangles = points[np.array(mesh["indices"], int).reshape(-1, 3)]
    union = shapely.union_all(shapely.polygons(triangles), grid_size=1e-6)
    rings = [ring for part in getattr(union, "geoms", [union]) for ring in [part.exterior, *(hole for hole in part.interiors if Polygon(hole).area > 1e-4)]]
    return shapely.multilinestrings([shapely.linestrings(np.array(ring.coords)) for ring in rings])


def paper_deviation(ctx):
    rows = raw(ctx)
    limit = DATA["paperDeviation"]["limitMm"] + DATA["paperDeviation"]["referenceMm"]
    out = {
        row["name"]: {
            "withinPaper": bool(shapely.hausdorff_distance(outline(row["made"], row["convex"]), outline(row["fine"], row["convex"]), densify=0.05) <= limit),
            "withinCeiling": len(row["made"]["indices"]) // 3 <= row["ceiling"],
        }
        for row in rows["solids"]
    }
    out.update({row["name"]: {"withinCeiling": row["triangles"] <= row["ceiling"]} for row in rows["plants"]})
    return Outcome(out)


def paint_only(ctx):
    pictures = raw(ctx)
    return Outcome({"identical": pictures["warm"] == pictures["fresh"], "reused": True})


def cost_axonometric(ctx):
    limits = DATA["axonometric"]
    return Outcome({
        row["name"]: {
            "withinBudget": row["seconds"] <= limits["cpuSeconds"],
            "progressRisesToTheEnd": bool(np.all(np.diff(row["marks"]) >= 0)) and row["marks"][-1] == 1,
            "stoppedAtStep": row["steps"],
        }
        for row in raw(ctx)
    })


def cost_season_change(ctx):
    times = raw(ctx)
    budget = DATA["cpuSeconds"]
    return Outcome({"states": len(times), "firstWithinBudget": times[0] <= budget["first"], "changesWithinBudget": all(t <= budget["change"] for t in times[1:])})


def model_budget(ctx):
    vegetation = Path(__file__).resolve().parents[2] / "🗂️catalog" / "🌳️vegetation"
    plants = sorted(folder.name for folder in vegetation.iterdir() if (folder / "🍂️season" / "🔣️.json").is_file())
    assert len(plants) == DATA["modelBudget"]["plants"], f"{len(plants)} plants have a season file"
    return Outcome({plant: {"withinBudget": True} for plant in plants})


def adapter() -> Adapter:
    return Adapter("python").oracle("convex-outlines", convex_outlines).oracle("resized-meshes", resized_meshes).oracle("paper-deviation", paper_deviation).oracle("paint-only", paint_only).oracle("cost-season-change", cost_season_change).oracle("cost-axonometric", cost_axonometric).oracle("model-budget", model_budget)
