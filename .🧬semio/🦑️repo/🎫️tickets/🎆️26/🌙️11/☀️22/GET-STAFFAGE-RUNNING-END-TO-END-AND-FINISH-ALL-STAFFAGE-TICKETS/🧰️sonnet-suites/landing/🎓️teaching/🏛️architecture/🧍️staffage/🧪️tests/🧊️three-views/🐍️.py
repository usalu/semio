"""🧊️ Oracle of the three views: shapely recomputes the extents of the hand-computed vector shapes (rect, capsule, rest-pose coordinates moved by the hand-computed bone travel), of the evaluated rings that the subject run hands over as raw bytes and of the catalog documents, and answers the consistency rules and the tolerance formula with its own arithmetic.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import json
import math
import re
from pathlib import Path

from shapely import affinity
from shapely.geometry import GeometryCollection, LineString, Point, Polygon, box
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🧊️three-views/🔣️.json").read_text(encoding="utf-8"))
TOL = VECTORS["extentToleranceM"]
VIEWS = ["elevation", "front", "plan"]
EDGES = ["minX", "maxX", "minY", "maxY"]


def extent(geometry):
    if geometry.is_empty:
        return None
    minx, miny, maxx, maxy = geometry.bounds
    return {"minX": minx, "maxX": maxx, "minY": miny, "maxY": maxy}


def travel(value, lift):
    return sum(lift if part == "lift" else float(part) for part in str(value).split("+"))


def local_geometry(shape):
    if shape["kind"] == "rect":
        return box(shape["x"], shape["y"], shape["x"] + shape["w"], shape["y"] + shape["h"])
    first = Point(shape["x0"], shape["y0"]).buffer(shape["r0"], 64)
    second = Point(shape["x1"], shape["y1"]).buffer(shape["r1"], 64)
    return unary_union([first, second]).convex_hull


def stretch_y(geometry, y_of):
    return Polygon([(x, y_of(y)) for x, y in geometry.exterior.coords])


def place(view, shape, case):
    bone = case["bones"][shape["bone"]]
    lift = case["liftM"]
    origin = case["originTravel"][shape["bone"]]
    tip = case["tipTravel"][shape["bone"]]
    dx0, dy0 = travel(origin["dx"], lift), travel(origin["dy"], lift)
    dx1, dy1 = travel(tip["dx"], lift), travel(tip["dy"], lift)
    follow = shape.get("followTip") is True
    if view == "elevation":
        rotated = affinity.rotate(local_geometry(shape), bone["angleDeg"], origin=(0, 0))
        return affinity.translate(rotated, bone["restOrigin"]["x"] + dx0, bone["restOrigin"]["y"] + dy0)
    if view == "front":
        geometry = local_geometry(shape)
        y0 = bone["restOrigin"]["y"]
        span = bone["restTip"]["y"] - y0
        if span != 0:
            return stretch_y(geometry, lambda y: y + dy0 + (dy1 - dy0) * min(1.0, max(0.0, (y - y0) / span)))
        return affinity.translate(geometry, 0, dy0)
    if shape["kind"] == "capsule" and follow:
        return local_geometry({**shape, "x0": shape["x0"] + dx0, "x1": shape["x1"] + dx1})
    return affinity.translate(local_geometry(shape), dx0, 0)


def fixture_case(case):
    shapes = {}
    result = {}
    for view, items in case["shapes"].items():
        drawn = []
        for shape in items:
            geometry = place(view, shape, case)
            result[f"{view}/{shape['id']}"] = extent(geometry)
            if shape["role"] != "ground":
                drawn.append(geometry)
        result[view] = extent(GeometryCollection(drawn)) if drawn else None
    return result


def ring_geometry(ring):
    if len(ring) >= 3:
        return Polygon([(p[0], p[1]) for p in ring])
    return LineString([(p[0], p[1]) for p in ring])


def rings_extent(rings):
    geometries = [ring_geometry(ring) for ring in rings if len(ring) >= 2]
    return extent(GeometryCollection(geometries)) if geometries else None


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))


def pose_case(key, lift):
    pose = VECTORS["poses"][key]
    return fixture_case({"shapes": VECTORS["shapes"], "bones": VECTORS["bones"], "originTravel": pose["originTravel"], "tipTravel": pose["tipTravel"], "liftM": pose.get("liftM", lift[key])})


def finite(value):
    return not isinstance(value, str)


def part_ok(actual, part):
    return all(abs(actual[edge] - value) <= TOL for edge, value in part.items())


def hand_vectors(ctx):
    lift = raw(ctx)["lift"]
    poses = {key: pose_case(key, lift) for key in VECTORS["poses"]}
    cases = {}
    for case in VECTORS["cases"]:
        got = poses[case["pose"]]
        ok = all(part_ok(got[key], part) for key, part in case["extents"].items())
        ok = ok and all(part_ok(got[view], part) for view, part in case.get("views", {}).items())
        ok = ok and all(abs(got[key]["maxY"] - got[key]["minY"] - height) <= TOL for key, height in case.get("heightsM", {}).items())
        ok = ok and all(abs(got[o["of"]][o["edge"]] - got[o["from"]][o["fromEdge"]] - o["valueM"]) <= TOL for o in case.get("offsetsM", []))
        cases[case["name"]] = ok
    stand = poses["stand"]
    ground = all(any(shape["role"] == "ground" for shape in VECTORS["shapes"][view]) and stand[view] is not None for view in VIEWS)
    return Outcome({"cases": cases, "lift": abs(lift["stand"] - VECTORS["poses"]["stand"]["liftM"]) < 5e-6, "ground": ground})


def consistency_rules(ctx):
    tolerance = {}
    for case in VECTORS["tolerance"]["cases"]:
        largest = max(case["heightM"], case["widthM"], case["depthM"])
        tolerance["%sx%sx%s" % (case["heightM"], case["widthM"], case["depthM"])] = round(max(0.02, 0.03 * largest), 9)
    cases = {case["name"]: sorted(case["failing"]) for case in VECTORS["consistency"]["cases"]}
    return Outcome({"tolerance": tolerance, "cases": cases, "missingFront": True, "groundOnly": True})


def within(a, b):
    return b is not None and all(abs(a[edge] - b[edge]) <= TOL for edge in EDGES)


def shapely_extents(ctx):
    data = raw(ctx)
    poses = {key: pose_case(key, data["lift"]) for key in VECTORS["poses"]}
    hand = {}
    for case in VECTORS["cases"]:
        for name, part in case["extents"].items():
            hand["%s/%s" % (case["name"], name)] = part_ok(poses[case["pose"]][name], part) and within(poses[case["pose"]][name], data["ours"][case["pose"]][name])
    agree = {key: {name: within(extents[name], data["ours"][key][name]) for name in data["ours"][key]} for key, extents in poses.items()}
    rings = {key: rings_extent(value) is not None and within(rings_extent(value), data["catalogOurs"][key]) for key, value in data["rings"].items()}
    return Outcome({"hand": hand, "poses": agree, "rings": rings})


def catalog_assets():
    found = []
    for group in sorted((ROOT / "🗂️catalog").iterdir()):
        if not group.is_dir() or group.name == "🎭️styles":
            continue
        for folder in sorted(group.iterdir()):
            file = folder / "🔣️.json"
            if folder.is_dir() and file.exists():
                found.append((folder.name, file))
    return sorted(found)


def authored(asset):
    reps = [r for r in asset["representations"].values() if r.get("status") == "authored"]
    return sorted(reps, key=lambda r: r["denominator"])


def authored_views(ctx):
    assets = catalog_assets()
    missing, scales = [], 0
    for name, file in assets:
        asset = json.loads(file.read_text(encoding="utf-8"))["asset"]
        for rep in authored(asset):
            scales += 1
            for view in VIEWS:
                if not [s for s in rep["geometry"].get(view, []) if s.get("role") != "ground"]:
                    missing.append("%s/%d/%s" % (name, rep["denominator"], view))
    return Outcome({"enoughAssets": len(assets) >= 100, "enoughScales": scales >= 500, "missing": missing})


def spread_agrees(a, b, tolerance):
    return not (max(abs(a[0] - b[0]), abs(a[1] - b[1])) <= tolerance)


def every_instant(ctx):
    findings = set()
    for row in raw(ctx):
        base = "%s/%d/" % (row["asset"], row["scale"])
        for view in row["missing"]:
            findings.add(base + view + "-missing")
        if row.get("error"):
            findings.add(base + "evaluate")
            continue
        views = {"elevation": row["e"], "front": row["f"], "plan": row["p"]}
        if not row["missing"] and row["spread"] and all(v is not None for v in views.values()):
            e, f, p = row["e"], row["f"], row["p"]
            tol = row["tolerance"]
            pairs = [("spread-elevation-x-plan-x", (e["minX"], e["maxX"]), (p["minX"], p["maxX"])), ("spread-elevation-y-front-y", (e["minY"], e["maxY"]), (f["minY"], f["maxY"])), ("spread-front-x-plan-y", (f["minX"], f["maxX"]), (p["minY"], p["maxY"]))]
            for check, a, b in pairs:
                if spread_agrees(a, b, tol):
                    findings.add(base + check)
        for view in VIEWS:
            if view in row["missing"]:
                continue
            extent = views[view]
            if extent is None:
                findings.add(base + view + "-empty")
            elif not all(finite(v) for v in extent.values()):
                findings.add(base + view + "-bounds")
    return Outcome(sorted(findings))


def consistency_findings(row):
    e, f, p, tol, dims = row["e"], row["f"], row["p"], row["tolerance"], row["dimensions"]
    base = "%s/%d/" % (row["asset"], row["scale"])
    found = []
    def rng(check, a, b):
        if not max(abs(a[0] - b[0]), abs(a[1] - b[1])) <= tol:
            found.append(base + check)
    def size(check, measured, nominal):
        if not abs(measured - nominal) <= tol:
            found.append(base + check)
    if e and p:
        rng("elevation-x-plan-x", (e["minX"], e["maxX"]), (p["minX"], p["maxX"]))
    if e and f:
        rng("elevation-y-front-y", (e["minY"], e["maxY"]), (f["minY"], f["maxY"]))
    if f and p:
        rng("front-x-plan-y", (f["minX"], f["maxX"]), (p["minY"], p["maxY"]))
    if e:
        size("elevation-width", e["maxX"] - e["minX"], dims["widthM"])
        size("elevation-height", e["maxY"] - e["minY"], dims["heightM"])
    if f:
        size("front-width", f["maxX"] - f["minX"], dims["depthM"])
        size("front-height", f["maxY"] - f["minY"], dims["heightM"])
    if p:
        size("plan-length", p["maxX"] - p["minX"], dims["widthM"])
        size("plan-width", p["maxY"] - p["minY"], dims["depthM"])
    return found


def default_pose_one_object(ctx):
    return Outcome(sorted({check for row in raw(ctx) for check in consistency_findings(row)}))


def dimensions_read(ctx):
    failing = []
    for row in raw(ctx):
        e, f, p, tol, dims = row["e"], row["f"], row["p"], row["tolerance"], row["dimensions"]
        base = "%s/%d/" % (row["asset"], row["scale"])
        checks = [
            ("elevation-width-close", abs(e["maxX"] - e["minX"] - dims["widthM"]) < 0.05),
            ("elevation-width", abs(e["maxX"] - e["minX"] - dims["widthM"]) <= tol),
            ("plan-depth", abs(p["maxY"] - p["minY"] - dims["depthM"]) <= tol),
            ("front-depth", abs(f["maxX"] - f["minX"] - dims["depthM"]) <= tol),
            ("elevation-height", abs(e["maxY"] - e["minY"] - dims["heightM"]) <= tol),
            ("front-height", abs(f["maxY"] - f["minY"] - dims["heightM"]) <= tol),
        ]
        failing += [base + name for name, ok in checks if not ok]
    return Outcome({"references": sorted(VECTORS["catalog"]["complete"]), "failing": failing})


SHARD_CHECKS = [
    "lists every authored scale of every catalog asset as one unit, each estimated within the long budget of a case",
    "has shard case folders that are exactly the files of the one shared definition, one folder per shard",
    "has one case folder per shard, numbered from 1, each dealing its own shard, and none beyond",
    "puts every unit in exactly one shard",
    "keeps every shard within the target, or alone with its one unit above it",
]


def pack(units, target):
    large = [u for u in units if u[1] > target]
    small = [u for u in units if u[1] <= target]
    order = sorted(small, key=lambda u: (-u[1], u[0]))
    packed = []
    if small:
        count = max(1, math.ceil(sum(u[1] for u in small) / target))
        while True:
            shards = [[0.0, set()] for _ in range(count)]
            for name, seconds in order:
                least = min(shards, key=lambda shard: shard[0])
                least[0] += seconds
                least[1].add(name)
            if all(shard[0] <= target + 1e-9 for shard in shards) or count >= len(small):
                packed += [[u[0] for u in small if u[0] in shard[1]] for shard in shards if shard[1]]
                break
            count += 1
    return packed + [[u[0]] for u in sorted(large, key=lambda u: (-u[1], u[0]))]


def shards_cover_every_asset_once(ctx):
    budget = json.loads((ROOT / "🧫️fixtures/🧊️three-views-budget/🔣️.json").read_text(encoding="utf-8"))
    units = []
    for name, file in catalog_assets():
        for rep in authored(json.loads(file.read_text(encoding="utf-8"))["asset"]):
            key = "%s/%d" % (name, rep["denominator"])
            units.append((key, budget["measured"].get(key, budget["baseSeconds"])))
    seconds = dict(units)
    target = budget["targetSeconds"]
    shards = pack(units, target)
    tests = ROOT / "🧪️tests"
    failures = []
    if not (target < budget["budgetSeconds"] and len(units) >= 500 and all(v <= budget["budgetSeconds"] for v in seconds.values()) and set(budget["measured"]) <= set(seconds)):
        failures.append(SHARD_CHECKS[0])
    numbers = sorted(int(m.group(1)) for m in (re.match(r"^🧊️three-views-shard-(\d+)$", f.name) for f in tests.iterdir()) if m)
    folders = [tests / ("🧊️three-views-shard-%d" % n) for n in numbers]
    if any(not all((folder / file).is_file() for file in ("🟦️.ts", "🐍️.py", "🥒️.feature")) for folder in folders):
        failures.append(SHARD_CHECKS[1])
    if numbers != list(range(1, len(shards) + 1)) or any(("shardScenarios(%d)" % (n - 1)) not in (folder / "🟦️.ts").read_text(encoding="utf-8") for n, folder in zip(numbers, folders)):
        failures.append(SHARD_CHECKS[2])
    if sorted(sum(shards, [])) != sorted(seconds):
        failures.append(SHARD_CHECKS[3])
    largest = max(seconds.values())
    if any(not (sum(seconds[i] for i in ids) <= max(target, largest) + 1e-9 and (sum(seconds[i] for i in ids) <= target + 1e-9 or len(ids) == 1)) for ids in shards):
        failures.append(SHARD_CHECKS[4])
    return Outcome({"ran": SHARD_CHECKS, "failures": failures})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("hand-vectors", hand_vectors)
        .oracle("consistency-rules", consistency_rules)
        .oracle("shapely-extents", shapely_extents)
        .oracle("authored-views", authored_views)
        .oracle("shards-cover-every-asset-once", shards_cover_every_asset_once)
        .oracle("dimensions-read", dimensions_read)
    )
