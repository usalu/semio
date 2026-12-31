"""🍂️ Oracle of the season transform: its own rank of the thinned solids, numpy for the centroid, the pivot and the colour mix, shapely for the resized projections, python-jsonschema for the schema verdicts.

`python3 🐍️.py --write` writes the expected values into the fixture, without it they are compared.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import copy
import json
import sys
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7
from shapely import affinity
from shapely.geometry import LinearRing, LineString, MultiPoint, Polygon
from shapely.ops import unary_union

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = ROOT / "🧫️fixtures/🍂️season/🔣️.json"
VIEWS = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def rounded(value):
    return round(float(value), 6) + 0.0


def hashed(text):
    units = np.frombuffer(text.encode("utf-16-le"), dtype="<u2")
    h = 0x811C9DC5
    for unit in units:
        h = ((h ^ int(unit)) * 0x01000193) & 0xFFFFFFFF
    h = ((h ^ (h >> 16)) * 0x85EBCA6B) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 0xC2B2AE35) & 0xFFFFFFFF
    return h ^ (h >> 16)


def kept(ids, share):
    order = sorted(ids, key=lambda i: (hashed(i), i))
    return sorted(i for k, i in enumerate(order) if (k + 0.5) / len(order) < share)


def weathered(fixture):
    given = fixture["weathered"]

    def blend(a, b, step):
        return a if step <= 0 or a == b else b if step >= 8 else f"{a}-to-{b}-{step}"

    def rounds(x):
        return int(np.floor(x + 0.5))

    out = []
    for state in given["states"]:
        looks = {}
        for name in given["tissues"]:
            look = given["stage"]["tissues"][name]
            course = look["material"]
            at = state["progress"] * (len(course) - 1)
            i = min(len(course) - 2, int(at))
            looks[name] = [look["share"], look["size"], blend(course[i], course[i + 1], rounds((at - i) * 8))]
        for name, look in given["stage"]["parts"].items():
            looks[name] = [look["share"], look["size"], "own"]
        for kind, body in given["weather"].items():
            strength = state.get(kind, 0)
            if strength <= 0:
                continue
            for name in body["parts"]:
                if "s" not in body.get("stages", {}).get(name, ["s"]):
                    continue
                looks[name] = [max(looks.get(name, [0])[0], strength), *looks.get(name, [0, 1, "own"])[1:]]
            shown = {p["id"] for p in given["parts"]} & set(looks)
            added = set(body["parts"]) - set(given["stage"]["parts"])
            inherited = [(n, body["tissues"][t]) for n, t in given["heirs"].items() if n in shown and n not in added and t in body["tissues"] and n not in body.get("looks", {})]
            for name, factor in [*body["tissues"].items(), *body.get("looks", {}).items(), *inherited]:
                share, size, material = looks[name]
                if "material" in factor:
                    material = blend(material, factor["material"], rounds(strength * factor.get("tint", 1) * 8))
                looks[name] = [min(1, share * (1 + (factor["share"] - 1) * strength)), size * (1 + (factor["size"] - 1) * strength), material]
        for part in given["parts"]:
            if "tissue" in part and part["id"] in looks:
                host = looks[part["tissue"]]
                looks[part["id"]] = [looks[part["id"]][0] * host[0], looks[part["id"]][1] * host[1], looks[part["id"]][2]]
        out.append([[name, rounded(v[0]), rounded(v[1]), v[2]] for name, v in sorted(looks.items())])
    return out


def worn(fixture):
    out = []
    for solids in fixture["worn"]:
        areas = {}
        for solid in solids:
            areas[solid["material"]] = areas.get(solid["material"], 0) + surface(*mesh(solid))
        out.append(max(areas, key=areas.get) if areas else None)
    for case in fixture["dressed"]:
        areas = {}
        for solid in case["solids"]:
            material = case["wear"][solid["id"]]
            areas[material] = areas.get(material, 0) + surface(*mesh(solid))
        out.append(max(areas, key=areas.get))
    return out


def holds(tissue, solid):
    return solid["material"] in tissue["materials"] and ("ids" not in tissue or claimed(solid["id"], tissue["ids"]))


def plant_of(name):
    return read(ROOT / f"🗂️catalog/🌳️vegetation/{name}/🔣️.json")["asset"]


def year_of(name):
    return read(ROOT / f"🗂️catalog/🌳️vegetation/{name}/🍂️season/🔣️.json")["season"]


def shed(season, stage, body, progress):
    """The solids a stage takes from a body: per tissue the organs whose rank is at or above its share, all of them at size nought."""
    looks = next(s for s in season["stages"] if s["stage"] == stage)["tissues"]
    out = set()
    for tissue in season["tissues"]:
        look = looks[tissue["id"]]
        members = [s for s in body if holds(tissue, s)]
        share = course_at(look["share"], progress) if course_at(look["size"], progress) > 0 else 0
        out.update(gone(members, share, tissue.get("segmented", False)))
    return out


def kept_shapes(fixture):
    """Every filled elevation shape that depicts no solid of a tissue, listed for every stage: the solids of its bone and material and its namesake, else its namesake, else every solid of its material."""
    season = read(ROOT / "🧫️fixtures/🍂️season" / fixture["season"])["season"]
    asset = plant_of(season["asset"])
    body = asset["volumes"]["50"]["body"]
    untouched = []
    for shape in asset["representations"]["50"]["geometry"]["elevation"]:
        if not shape.get("filled") or shape.get("kind") == "body":
            continue
        material = shape.get("material")
        bound = [s for s in body if s["bone"] == shape["bone"] and s["material"] == material]
        named = [s for s in body if s["id"] == shape["id"]]
        bearers = bound + [s for s in named if s["material"] == material and s["bone"] != shape["bone"]] if bound else named
        bearers = bearers or [s for s in body if s["material"] == material]
        if not any(holds(tissue, solid) for tissue in season["tissues"] for solid in bearers):
            untouched.append(shape["id"])
    return [[stage["stage"], untouched] for stage in season["stages"]]


def plane(fixture):
    out = []
    for case in fixture["plane"]:
        matrix = np.array([case["u"], case["v"]], float).T
        if abs(np.linalg.det(matrix)) < 1e-6:
            out.append(None)
            continue
        out.append([rounded(v) for v in np.linalg.solve(matrix, np.array(case["at"], float) - np.array(case["o"], float))])
    return out


def kin(fixture):
    given = fixture["kin"]
    out = []
    for asked in given["asked"]:
        size = asked["size"]
        same = [s for s in given["solids"] if s["material"] == asked["material"]]
        near = [s for s in same if s["bone"] == asked["bone"]]
        if any("tissue" not in s and s["size"] >= size for s in near):
            out.append(None)
            continue
        closest = lambda pool: min(pool, key=lambda s: np.linalg.norm(np.subtract(s["at"], asked["at"])), default=None)
        alike = lambda pool: closest([s for s in pool if size / 3 <= s["size"] <= size * 3])
        found = alike(near) or alike(same) or (closest(near) or closest(same) if all("tissue" in s for s in same) else None)
        out.append(None if found is None else found.get("tissue"))
    return out


def outlived(fixture):
    """The leaf and flower solids every stage leaves on the plant at every scale; where none is left, no rendition of the scale keeps one either."""
    out = []
    for case in fixture["outlived"]["plants"]:
        asset, season = plant_of(case["asset"]), year_of(case["asset"])
        leafy = {r["material"] for r in asset["thermal"]["regions"] if any(w in r["kind"] for w in ("foliage", "flower", "blossom", "petal", "leaf"))}
        folder = ROOT / f"🗂️catalog/🌳️vegetation/{case['asset']}/🎭️styles"
        renditions = {name: read(folder / name / "🔣️.json")["rendition"] for name in sorted(("aquarell", "manga", "goofy", "retro", "futuristic")) if (folder / name / "🔣️.json").exists()}
        for stage in case["stages"]:
            for scale in map(str, case["scales"]):
                body = asset["volumes"][scale]["body"]
                lost = shed(season, stage, body, fixture["stages"]["state"]["progress"])
                left = sum(s["material"] in leafy and s["id"] not in lost for s in body)
                bare = [[name, 0] for name, rendition in renditions.items() if scale in rendition["volumes"]] if left == 0 else None
                out.append([case["asset"], stage, int(scale), left, bare])
    return {"plants": out, "stale": []}


def nearest_kin(solids, asked):
    size = asked["size"]
    near = [s for s in solids if s["bone"] == asked["bone"]]
    if any("tissue" not in s and s["size"] >= size for s in near):
        return None
    closest = lambda pool: min(pool, key=lambda s: np.linalg.norm(np.subtract(s["at"], asked["at"])), default=None)
    alike = lambda pool: closest([s for s in pool if size / 3 <= s["size"] <= size * 3])
    found = alike(near) or alike(solids) or (closest(near) or closest(solids) if all("tissue" in s for s in solids) else None)
    return None if found is None else found.get("tissue")


def standing(fixture):
    """A solid in a leaf material the plant has no solid of is sought among all its foliage, every other one among the solids of its material."""
    given = fixture["standing"]
    out = []
    for asked in given["asked"]:
        same = [s for s in given["solids"] if s["material"] == asked["material"]]
        crown = [s for s in given["solids"] if s["material"] in given["leafy"]]
        out.append(nearest_kin(same or (crown if asked["material"] in given["leafy"] else []), asked))
    return out


def outliving(fixture):
    given = fixture["outliving"]
    leafy = set(given["leafy"])
    out = []
    for case in given["cases"]:
        crown = {s["id"]: s["material"] for s in case["plant"] if s["material"] in leafy}
        rows = []
        for solid in case["own"]:
            if solid["material"] not in leafy or solid["id"] not in case["kept"]:
                continue
            stood = {i for i, m in crown.items() if m == solid["material"]} or set(crown)
            if stood and stood.isdisjoint(case["left"]):
                rows.append(solid["id"])
        out.append(rows)
    return out


def stems(fixture):
    """Shapely cuts the shapes with a line at every height; a height counts when the wood is cut and nothing drawn is met there."""

    def shape(rings):
        area = Polygon()
        for ring in rings:
            area = area.symmetric_difference(Polygon(ring))
        return area

    out = []
    for case in fixture["stems"]:
        wood, drawn = (unary_union([shape(rings) for rings in case[name]]) for name in ("wood", "drawn"))
        gaps = []
        for i in range(case["bands"]):
            y = (i + 0.5) * case["top"] / case["bands"]
            stem = wood.intersection(LineString([(-1e3, y), (1e3, y)]))
            if stem.is_empty:
                break
            if not stem.intersects(drawn):
                gaps.append(rounded(y))
        out.append(gaps)
    return out


def pens(fixture):
    return [shape["id"] for shape in fixture["pens"] if shape.get("penMm", 1) < 0.1]


def standins(fixture):
    """Masses that stand for several all stay and shrink so that their area is the share of the plant, unless the evenly spread ranks of the plant leave it none."""
    out = []
    for given in fixture["standins"]:
        thinned = given["each"] >= 1.5 and 0 < given["share"] < 1
        left = int(np.sum((np.arange(given["count"]) + 0.5) / given["count"] < given["share"]))
        share = (1.0 if left else 0.0) if thinned else given["share"]
        out.append([rounded(share), rounded(given["size"] * (np.sqrt(given["share"]) if thinned and left else 1))])
    return out


def blades(fixture):
    out = []
    for solid in fixture["blades"]:
        points = mesh(solid)[0]
        out.append(rounded(surface(*mesh(solid)) / 2 / np.linalg.norm(np.ptp(points, axis=0))))
    return out


def dyes(fixture):
    return [own if before == after else after for before, after, own in fixture["dyes"]]


def heirs(fixture):
    given = fixture["heirs"]
    leafy = {r["id"] for r in given["regions"] if any(w in r["kind"] for w in ("foliage", "flower", "blossom", "petal", "leaf"))}
    colours = {**given["colours"], **{m["id"]: m["colour"] for m in given["materials"]}}
    rgb = lambda m: np.array([int(colours[m][i : i + 2], 16) for i in (1, 3, 5)], float)
    out = []
    for part in given["parts"]:
        if part.get("region") not in leafy:
            continue
        own = max(set(part["solids"]), key=part["solids"].count)
        choices = [(np.linalg.norm(rgb(own) - rgb(m)), k, t["id"]) for k, t in enumerate(given["tissues"]) for m in t["materials"]]
        out.append([part["id"], min(choices)[2]])
    return sorted(out)


def width(fixture):
    out = []
    for rings in fixture["width"]:
        shapes = [Polygon(ring) for ring in rings]
        outer = [s for s, ring in zip(shapes, rings) if LinearRing(ring).is_ccw]
        holes = [s for s, ring in zip(shapes, rings) if not LinearRing(ring).is_ccw]
        area = sum(s.area for s in outer) - sum(s.area for s in holes)
        edge = sum(s.length for s in shapes)
        out.append(rounded(2 * area / edge) if edge else 0.0)
    return out


def underlayer(fixture):
    """An outline without a solid of its own, more than twice as large as the solids of its bone and material can cast together (the hull of each in its own two longest directions), is one to redraw."""
    given = fixture["underlayer"]
    asset = read(ROOT / f"🗂️catalog/🌳️vegetation/{given['asset']}/🔣️.json")["asset"]
    shapes = {s["id"]: s for s in asset["representations"]["50"]["geometry"][given["view"]]}
    out = []
    for name in given["shapes"]:
        shape = shapes[name]
        assert all(s["id"] != name for s in asset["volumes"]["50"]["body"])
        cast = 0.0
        for solid in asset["volumes"]["50"]["body"]:
            if solid["bone"] != shape["bone"] or solid["material"] != shape["material"]:
                continue
            points = mesh(solid)[0]
            points = points - points.mean(axis=0)
            axes = np.linalg.svd(points, full_matrices=False)[2][:2]
            cast += MultiPoint([tuple(p) for p in points @ axes.T]).convex_hull.area
        numbers = [float(word) for word in shape["d"].split() if not word.isalpha()]
        out.append(bool(Polygon(list(zip(numbers[0::2], numbers[1::2]))).area > 2 * cast))
    return out


def mixed(fixture):
    """What every filled outline that depicts one tissue solid must wear: the material of its tissue in the stage, a course blended by eighths, or nothing once the solid is shed."""
    given = fixture["mixed"]
    asset, season = plant_of(given["asset"]), year_of(given["asset"])
    body = asset["volumes"]["50"]["body"]
    progress = fixture["stages"]["state"]["progress"]
    out = []
    for stage in given["stages"]:
        looks = next(s for s in season["stages"] if s["stage"] == stage)["tissues"]
        lost = shed(season, stage, body, progress)
        for shape in asset["representations"]["50"]["geometry"][given["view"]]:
            if not shape.get("filled") or "material" not in shape:
                continue
            named = [s for s in body if s["id"] == shape["id"] and s["material"] == shape["material"]]
            depicted = named or [s for s in body if s["bone"] == shape["bone"] and s["material"] == shape["material"]]
            if len(depicted) != 1:
                continue
            solid = depicted[0]
            tissue = next((t for t in season["tissues"] if holds(t, solid)), None)
            if tissue is None:
                continue
            course = looks[tissue["id"]].get("material", solid["material"])
            if isinstance(course, list):
                at = progress * (len(course) - 1)
                i = min(len(course) - 2, int(at))
                step = int(np.floor((at - i) * 8 + 0.5))
                a, b = course[i], course[i + 1]
                course = a if step <= 0 or a == b else b if step >= 8 else f"{a}-to-{b}-{step}"
            out.append([stage, shape["id"], None if solid["id"] in lost else course])
    return {"worn": out, "off": []}


def ranks(fixture):
    given = fixture["ranks"]
    return [kept(given["ids"], share) for share in given["shares"]]


def organ_key(solid):
    tag = next((t for t in solid.get("tags", []) if t.startswith("organ-")), None)
    return "#" + tag[len("organ-") :] if tag else solid["id"].split("-", 1)[-1]


def organ_groups(solids, segmented=False):
    groups = {}
    for solid in solids:
        key = organ_key(solid)
        head, _, tail = key.rpartition("-")
        groups.setdefault((solid["bone"], head if segmented and head and tail.isdigit() else key), []).append(solid["id"])
    return groups


def organs(fixture):
    groups = [organ_groups(fixture["organs"]["solids"]), organ_groups(fixture["organs"]["segmented"], True)]
    return [[bone, key, ids] for group in groups for (bone, key), ids in group.items()]


def gone(solids, share, segmented=False):
    named = {(ids[0] if len(ids) == 1 else f"{bone}\n{key}"): ids for (bone, key), ids in organ_groups(solids, segmented).items()}
    stay = set(kept(list(named), share))
    return [i for name, ids in named.items() if name not in stay for i in ids]


def rotate(q, p):
    x, y, z, w = q
    u = np.array([x, y, z])
    return p + 2 * np.cross(u, np.cross(u, p) + w * p)


def mesh(solid):
    transform = solid.get("transform", {})
    if solid["kind"] == "box":
        half = np.array(solid["size"], float) / 2
        points = np.array([[sx, sy, sz] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)], float) * half
        quads = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
        triangles = [t for a, b, c, d in quads for t in ((a, b, c), (a, c, d))]
    else:
        points = np.array(solid["vertices"], float)
        triangles = solid["triangles"]
    points = points * np.array(transform.get("scale", [1, 1, 1]), float)
    points = np.array([rotate(transform.get("rotation", [0, 0, 0, 1]), p) for p in points]) + np.array(transform.get("translation", [0, 0, 0]), float)
    return points, triangles


def pivots(points, triangles):
    corners = points[np.array(triangles)]
    areas = np.linalg.norm(np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]), axis=1) / 2
    centre = (areas[:, None] * corners.mean(axis=1)).sum(axis=0) / areas.sum()
    off = (points[:, 1:] ** 2).sum(axis=1)
    near = points[off <= off.min() + 1e-12]
    return {"centre": centre, "base": near[near[:, 0].argmin()]}, areas.sum()


def resize(fixture):
    given = fixture["resize"]
    solids = {solid["id"]: solid for solid in given["solids"]}
    rows = []
    for case in given["cases"]:
        points, triangles = mesh(solids[case["solid"]])
        at, area = pivots(points, triangles)
        pivot = at[case["pivot"]]
        views = {}
        cloud = np.concatenate([copy for copy, _ in copies(solids[case["solid"]])])
        for view, axes in VIEWS.items():
            hull = MultiPoint([tuple(p[list(axes)]) for p in cloud]).convex_hull
            scaled = affinity.scale(hull, xfact=case["size"], yfact=case["size"], origin=tuple(pivot[list(axes)]))
            views[view] = {"bounds": [rounded(v) for v in scaled.bounds], "area": rounded(scaled.area)}
        rows.append({"pivot": [rounded(v) for v in pivot], "area": rounded(area * len(copies(solids[case["solid"]])) * case["size"] ** 2), "views": views})
    return rows


def blend(fixture):
    a, b = (np.array([int(fixture["blend"][key][i : i + 2], 16) for i in (1, 3, 5)], float) for key in ("from", "to"))
    return ["#" + "".join(f"{int(np.floor(v + 0.5)):02x}" for v in a + (b - a) * step / 8) for step in range(9)]


def mutated(document, case):
    out = copy.deepcopy(document)
    if case["path"]:
        *head, last = case["path"]
        at = out
        for key in head:
            at = at[key]
        if case.get("delete"):
            del at[last]
        else:
            at[last] = case["value"]
    return out


def schema(fixture):
    main, style, season = (read(ROOT / f"🧬️schema/{name}🔣️.json") for name in ("", "🎭️style/", "🍂️season/"))
    registry = Registry().with_resources([(entry["$id"], Resource.from_contents(entry, default_specification=DRAFT7)) for entry in (main, style, season)])
    validator = Draft7Validator({"$ref": season["$id"]}, registry=registry)
    document = read(ROOT / "🧫️fixtures/🍂️season" / fixture["season"])
    return [validator.is_valid(mutated(document, case)) for case in fixture["schema"]["cases"]]


def stages(fixture):
    season = read(ROOT / "🧫️fixtures/🍂️season" / fixture["season"])["season"]
    asset = read(ROOT / f"🗂️catalog/🌳️vegetation/{season['asset']}/🔣️.json")["asset"]
    body = asset["volumes"]["50"]["body"]
    progress = fixture["stages"]["state"]["progress"]
    out = {}
    for stage in season["stages"]:
        ids = []
        for tissue in season["tissues"]:
            look = stage["tissues"][tissue["id"]]
            share = course_at(look["share"], progress)
            members = [s for s in body if s["material"] in tissue["materials"] and any(s["id"].startswith(p) for p in tissue.get("ids", [""]))]
            ids += gone(members, share)
        out[stage["stage"]] = sorted(ids)
    return out


def seasoned(fixture):
    season = read(ROOT / "🧫️fixtures/🍂️season" / fixture["season"])["season"]
    asset = read(ROOT / f"🗂️catalog/🌳️vegetation/{season['asset']}/🔣️.json")["asset"]
    calm = season["poses"]["calm"]
    winter = season["stages"][0]["title"]
    return {
        "authored": {"sameVolume": True, "sameShapes": True, "rigUnchanged": True, "cached": True},
        "title": {language: f"{winter[language]}, {calm[language]}" for language in ("en", "de")},
        "offered": sorted(pose["id"] for pose in asset["poses"] if pose["id"] in season["poses"]),
        "snowPoseLoads": sorted({load["kind"] for pose in asset["poses"] if pose["id"] == "snow" for load in pose["loads"] if load["kind"] == "wind"}),
        "bare": {"exposed": 0, "emitter": 0, "areaPositive": True},
        "detached": ["head-front-1"],
    }


def surface(points, triangles):
    corners = points[np.array(triangles)]
    return float(np.linalg.norm(np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]), axis=1).sum() / 2)


def about_u(points, angle, origin):
    c, s = np.cos(angle), np.sin(angle)
    q = points - origin
    return np.stack([q[:, 0], c * q[:, 1] - s * q[:, 2], s * q[:, 1] + c * q[:, 2]], axis=1) + origin


def copies(solid):
    points, triangles = mesh(solid)
    repeat = solid.get("repeat")
    if not repeat:
        return [(points, triangles)]
    step = np.array(repeat.get("translation", [0, 0, 0]), float)
    origin = np.array(repeat.get("origin", [0, 0, 0]), float)
    out, now = [], points
    for _ in range(repeat["count"]):
        out.append((now, triangles))
        now = about_u(now, repeat.get("rotationRad", 0), origin) + step
    return out


def girth(fixture):
    rows = []
    for case in fixture["girth"]["cases"]:
        factor = np.array([1, case["girth"], case["girth"]])
        line = np.array([0, *case["axis"]], float)
        moved = [(line + factor * (points - line), triangles) for points, triangles in copies(case["solid"])]
        cloud = np.concatenate([points for points, _ in moved])
        views = {}
        for view, axes in VIEWS.items():
            hull = MultiPoint([tuple(p[list(axes)]) for p in cloud]).convex_hull
            views[view] = {"bounds": [rounded(v) for v in hull.bounds], "area": rounded(hull.area)}
        rows.append({"area": rounded(sum(surface(*entry) for entry in moved)), "views": views})
    return rows


def axis(fixture):
    rows = []
    for organ in fixture["axis"]["organs"]:
        clouds = [mesh(solid)[0] for solid in organ]
        cloud = np.concatenate(clouds)
        if all(cloud[:, d].min() < 0 < cloud[:, d].max() for d in (1, 2)):
            rows.append([0.0, 0.0])
            continue
        near = min((pivots(*mesh(solid))[0]["base"] for solid in organ), key=lambda p: (p[1] ** 2 + p[2] ** 2, p[0]))
        rows.append([rounded(near[1]), rounded(near[2])])
    return rows


def strokes(fixture):
    given = fixture["strokes"]
    line = LineString(given["points"])
    rows = []
    for case in given["cases"]:
        sized = affinity.scale(line, xfact=case["size"], yfact=case["size"], origin=tuple(case["pivot"][:2]))
        wide = affinity.scale(sized, xfact=1, yfact=case["girth"], origin=(0, case["axis"][0]))
        rows.append([[rounded(x), rounded(y)] for x, y in wide.coords])
    return rows


def claimed(identifier, prefixes):
    return any(identifier == p[:-1] if p.endswith("$") else identifier.startswith(p) for p in prefixes)


def exact(fixture):
    return [[i for i in fixture["exact"]["ids"] if claimed(i, prefixes)] for prefixes in fixture["exact"]["prefixes"]]


def colour(fixture):
    given = fixture["colour"]
    regions = {r["id"]: r for r in given["regions"]}
    parents = {b["id"]: b["parent"] for b in given["bones"]}

    def covering(bone):
        totals = {}
        for solid in given["solids"]:
            if solid["bone"] == bone:
                totals[solid["material"]] = totals.get(solid["material"], 0) + surface(*mesh(solid))
        return max(totals, key=totals.get) if totals else None

    out = []
    for case in given["cases"]:
        shape = case["shape"]
        bound = [regions[i] for i in ([shape["region"]] if "region" in shape else []) + shape.get("regions", [])]
        if bound:
            region = max(bound, key=lambda r: r["areaM2"])
            out.append(region["layers"][-1]["material"] if region["layers"] else region["material"])
        elif case.get("claimed"):
            out.append(case["claimed"][0])
        else:
            bone = shape["bone"]
            while covering(bone) is None:
                bone = parents[bone]
            out.append(covering(bone))
    return out


def pose(fixture):
    given = fixture["pose"]
    asset = read(ROOT / "🗂️catalog/🌳️vegetation/lavender-bush/🔣️.json")["asset"]
    default = asset["presentation"]["defaultPose"]
    ids = [p["id"] for p in asset["poses"]]
    named = {key: ids[i % len(ids)] for i, key in enumerate(["sag", "snow", "dry"], start=1)}
    if "snow" in ids:
        named["snow"] = "snow"
    rows = []
    for state in given["states"]:
        shown = named.get(given["stages"].get(state["stage"], ""))
        strong = [(state[kind], -i, named[key]) for i, (kind, key) in enumerate(given["weather"].items()) if state[kind] >= 0.5]
        if strong:
            shown = max(strong)[2]
        shown = shown or default
        authored = [load for p in asset["poses"] if p["id"] == shown for load in p["loads"] if load["kind"] == "snow"]
        rows.append({"shown": shown, "snowN": rounded(sum(-load["fyN"] * state["snow"] for load in authored)) if authored else None})
    return rows


def course_at(course, progress):
    return float(np.interp(progress, np.linspace(0, 1, len(course)), course)) if isinstance(course, list) else course


def courses(fixture):
    given = fixture["courses"]
    return [[rounded(course_at(course, p)) for p in given["progress"]] for course in given["courses"]]


def hang(fixture):
    given = fixture["hang"]
    gap = given["gap"]

    def box(solid):
        points = mesh(solid)[0]
        return points.min(axis=0), points.max(axis=0)

    front = [box(s) for s in given["plant"]]
    loose = {s["id"]: box(s) for s in given["added"]}
    for i in [i for i, (lo, _) in loose.items() if lo[1] <= gap]:
        front.append(loose.pop(i))
    grew = True
    while grew:
        grew = False
        for i, (lo, hi) in list(loose.items()):
            if any(np.linalg.norm(np.maximum(0, np.maximum(a - hi, lo - b))) <= gap for a, b in front):
                front.append(loose.pop(i))
                grew = True
    return sorted(loose)


def layers(fixture):
    """The elevation is seen from -z: an organ lies over a mass whose surface at the ray through its centre it reaches, up to the depth it may sink, and under it otherwise."""
    given = fixture["layers"]
    out = []
    for organ in given["organs"]:
        at = np.array(organ["transform"]["translation"], float)
        r = organ["radii"][0]
        met = {}
        for mass in given["masses"]:
            centre = np.array(mass["transform"]["translation"], float)
            radius = mass["radii"][0]
            off = np.linalg.norm(at[:2] - centre[:2])
            if off >= radius + r:
                continue
            surface = -centre[2] + np.sqrt(max(radius**2 - off**2, 0))
            met[mass["id"]] = "over" if -at[2] + r + min(2 * r, 0.06) >= surface else "under"
        out.append([organ["id"], met])
    return out


def limbs(fixture):
    given = fixture["limbs"]
    solids = given["solids"]
    out = []
    for shape in given["shapes"]:
        bound = [s["id"] for s in solids if s["bone"] == shape["bone"] and s["material"] == shape["material"]]
        named = [s["id"] for s in solids if s["id"] == shape["id"] and s["material"] == shape["material"] and s["bone"] != shape["bone"]]
        own = bound + named if bound else [s["id"] for s in solids if s["id"] == shape["id"]]
        out.append(own or [s["id"] for s in solids if s["material"] == shape["material"]])
    for shape in given["surfaces"]:
        material = shape.get("material")
        named = [s["id"] for s in solids if s["id"] == shape["id"] and material in (None, s["material"])]
        bound = [s["id"] for s in solids if s["bone"] == shape["bone"] and s["material"] == material]
        out.append(named or bound or ([] if shape["filled"] else [s["id"] for s in solids if s["bone"] == shape["bone"]]))
    return out


def carrier(fixture):
    """Every asked box hangs at its corner nearest to the faces of what carries it: the wood and the boxes every stage shows."""
    given = fixture["carrier"]
    corners = {s["id"]: mesh(s)[0] for s in given["wood"] + given["lasting"] + given["passing"]}

    def to_surface(p, points):
        lo, hi = points.min(axis=0), points.max(axis=0)
        outside = np.linalg.norm(np.maximum(0, np.maximum(lo - p, p - hi)))
        return outside if outside > 0 else float(min((p - lo).min(), (hi - p).min()))

    carriers = {"twig-near": ["wood"], "twig-far": ["twig-near"], "catkin-end": ["wood", "twig-near", "twig-far"]}
    out = []
    for name in given["asked"]:
        distances = [(round(min(to_surface(p, corners[c]) for c in carriers[name]), 9), i, p[0]) for i, p in enumerate(corners[name])]
        out.append(rounded(min(distances)[2]))
    return out


def styles(fixture):
    season = read(ROOT / "🧫️fixtures/🍂️season" / fixture["season"])["season"]
    folder = ROOT / f"🗂️catalog/🌳️vegetation/{season['asset']}/🎭️styles"
    return {"styles": [name for name in ("aquarell", "manga", "goofy", "retro", "futuristic") if (folder / name / "🔣️.json").exists()], "refused": [], "floating": []}


def words(fixture):
    import re

    pattern = re.compile(r"(frühling|frühjahr|sommer|herbst|winter|blüh|blüte|frucht|früchte|schnee|unbelaubt|januar|februar|april|juni|juli|september|oktober|november|dezember)|(?<![^\W\d_])(reif|ernte|(mai|märz|august)(?![^\W\d_]))", re.IGNORECASE)
    return [pattern.search(german) is not None for german, _ in fixture["words"]]


def sight(fixture):
    mass = fixture["layers"]["mass"]
    centre = np.array(mass["transform"]["translation"], float)
    radius = mass["radii"][0]
    out = []
    for organ in fixture["sight"]["organs"]:
        if organ["kind"] == "capsule":
            a, b = np.array(organ["p0"], float), np.array(organ["p1"], float)
            size = 2 * organ["r0"]
            points = [a + (b - a) * t for t in np.linspace(0, 1, 201)]
        else:
            size = 2 * organ["radii"][0]
            points = [np.array(organ["transform"]["translation"], float)]
        lost = []
        for p in points:
            off = np.linalg.norm(p[:2] - centre[:2])
            surface = -centre[2] + np.sqrt(max(radius**2 - off**2, 0))
            lost.append(bool(off < radius and surface > -p[2] + size / 2 + min(size, 0.06)))
        twig = organ["kind"] == "capsule" and np.linalg.norm(b - a) + size > 4 * size and size <= 0.06
        out.append("none" if all(lost) or (twig and np.mean(lost) > 0.5) else "some" if any(lost) else "all")
    return out


def laced(fixture):
    rows = []
    for case in fixture["laced"]["cases"]:
        core = LinearRing(case["core"])
        lace = unary_union([Polygon(ring) for ring in case["lace"]]) if case["lace"] else Polygon()
        share = core.intersection(lace).length / core.length
        rows.append([rounded(round(share, 3)), bool(share >= fixture["laced"]["share"])])
    return rows


def split(fixture):
    given = fixture["split"]
    body = read(ROOT / "🗂️catalog/🌳️vegetation" / given["asset"] / "🔣️.json")["asset"]["volumes"]["50"]["body"]
    material = {solid["id"]: solid["material"] for solid in body}
    return sorted([name, sorted(i for i in given["of"] if material.get(i) == name)] for name in {material[i] for i in given["of"] if i in material})


def compute(fixture):
    return {"standing": standing(fixture), "outliving": outliving(fixture), "stems": stems(fixture), "pens": pens(fixture), "dyes": dyes(fixture), "standins": standins(fixture), "blades": blades(fixture), "outlived": outlived(fixture), "mixed": mixed(fixture), "underlayer": underlayer(fixture), "width": width(fixture), "heirs": heirs(fixture), "kin": kin(fixture), "plane": plane(fixture), "kept": kept_shapes(fixture), "worn": worn(fixture), "weathered": weathered(fixture), "ranks": ranks(fixture), "organs": organs(fixture), "resize": resize(fixture), "blend": blend(fixture), "schema": schema(fixture), "stages": stages(fixture), "seasoned": seasoned(fixture), "colour": colour(fixture), "exact": exact(fixture), "girth": girth(fixture), "axis": axis(fixture), "strokes": strokes(fixture), "pose": pose(fixture), "courses": courses(fixture), "hang": hang(fixture), "layers": layers(fixture), "limbs": limbs(fixture), "carrier": carrier(fixture), "styles": styles(fixture), "words": words(fixture), "sight": sight(fixture), "laced": laced(fixture), "split": split(fixture)}


def adapter():
    from semio_repo_test import Adapter, Outcome

    fixture = read(FIXTURE)
    scenarios = {"standing": standing, "outliving": outliving, "stems": stems, "pens": pens, "dyes": dyes, "standins": standins, "blades": blades, "outlived": outlived, "mixed": mixed, "underlayer": underlayer, "width": width, "heirs": heirs, "kin": kin, "plane": plane, "kept": kept_shapes, "worn": worn, "weathered": weathered, "ranks": ranks, "organs": organs, "resize": resize, "blend": blend, "schema": schema, "stages": stages, "seasoned": seasoned, "colour": colour, "exact": exact, "girth": girth, "axis": axis, "strokes": strokes, "pose": pose, "courses": courses, "hang": hang, "layers": layers, "limbs": limbs, "carrier": carrier, "styles": styles, "words": words, "sight": sight, "laced": laced, "split": split}
    built = Adapter("python")
    for name, run in scenarios.items():
        built = built.oracle(name, lambda ctx, run=run: Outcome(run(fixture)))
    return built


if __name__ == "__main__":
    fixture = read(FIXTURE)
    computed = compute(fixture)
    assert computed["schema"] == [case["accept"] for case in fixture["schema"]["cases"]], computed["schema"]
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        assert computed == fixture["expected"]
    print("season oracle ok")
