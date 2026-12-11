"""🐍️ Oracle of the representation copies: the fixture figure is mutated here with its own code and judged from the raw documents, the extents of the drawings are measured with shapely.

A shape is reduced to its raw members with every number rounded to 0.1 mm, a copy is a multiset of equal shapes, a subset or the same multiset after every length is multiplied by the factor of the denominators or of the shapely extents; the code verdicts are read from the valid ranges, pens and limiting sizes of the document.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import copy
import json
import math
import re
from collections import Counter
from pathlib import Path

from shapely.affinity import scale as shapely_scale
from shapely.geometry import LineString, Point, box
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VIEWS = ["elevation", "front", "plan"]
LENGTHS = ["x0", "y0", "x1", "y1", "r0", "r1", "cx", "cy", "rx", "ry", "x", "y", "w", "h", "r"]
ROUND_M = 1e-4
PEN_MIN, PEN_MAX, SPACING_MAX = 0.03, 2, 20
NUMBER = re.compile(r"-?\d*\.?\d+(?:e-?\d+)?", re.IGNORECASE)
COMMAND = re.compile(r"([a-df-zA-DF-Z])([^a-df-zA-DF-Z]*)")


def load():
    asset = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
    authored = [key for key in ("200", "100", "50") if asset["representations"][key]["status"] == "authored"]
    asset["representations"]["500"] = {"status": "unavailable", "denominator": 500, "limitingSizeM": 0.05}
    return asset, authored


def text(number):
    return str(int(number)) if number == int(number) else repr(number)


def scaled_path(d, factor):
    def command(match):
        letter, args = match.group(1), match.group(2)
        counter = [0]

        def number(found):
            position = counter[0] % 7
            counter[0] += 1
            return found.group(0) if letter.lower() == "a" and position in (2, 3, 4) else text(float(found.group(0)) * factor)

        return letter + NUMBER.sub(number, args)

    return COMMAND.sub(command, d)


def scaled(shape, factor):
    out = dict(shape)
    for key in LENGTHS:
        if isinstance(out.get(key), (int, float)):
            out[key] = out[key] * factor
    if "points" in out:
        out["points"] = [[x * factor, y * factor] for x, y in out["points"]]
    if "d" in out:
        out["d"] = scaled_path(out["d"], factor)
    return out


def rounded(node, key=None):
    if isinstance(node, dict):
        return {k: rounded(v, k) for k, v in sorted(node.items())}
    if isinstance(node, list):
        return [rounded(v) for v in node]
    if isinstance(node, bool) or node is None:
        return node
    if isinstance(node, (int, float)):
        return math.floor(node / ROUND_M + 0.5)
    if key == "d":
        return NUMBER.sub(lambda m: str(math.floor(float(m.group(0)) / ROUND_M + 0.5)), node)
    return node


def placed(rep):
    return [(view, shape) for view in VIEWS for shape in rep["geometry"][view]]


def signature(view, shape, factor=1.0):
    return json.dumps([view, rounded(scaled(shape, factor) if factor != 1 else shape)], sort_keys=True)


def signatures(items, factor=1.0):
    return Counter(signature(view, shape, factor) for view, shape in items)


def region(shape):
    if "x0" in shape and "r0" in shape:
        return unary_union([Point(shape["x0"], shape["y0"]).buffer(shape["r0"]), Point(shape["x1"], shape["y1"]).buffer(shape["r1"])])
    if "rx" in shape:
        return shapely_scale(Point(shape["cx"], shape["cy"]).buffer(1), shape["rx"], shape["ry"])
    if "w" in shape:
        return box(shape["x"], shape["y"], shape["x"] + shape["w"], shape["y"] + shape["h"])
    if "points" in shape:
        return LineString(shape["points"])
    return None


def extent(items):
    parts = [part for _, shape in items for part in [region(shape)] if part is not None]
    if not parts:
        return 0.0
    minx, miny, maxx, maxy = unary_union(parts).bounds
    return max(abs(minx), abs(miny), abs(maxx), abs(maxy))


def compare(coarse, fine):
    a, b = placed(coarse), placed(fine)
    sa, sb = signatures(a), signatures(b)
    shared = sum((sa & sb).values())
    if sa == sb:
        return {"kind": "identical", "shared": shared}
    if len(a) > 0 and shared == len(a):
        return {"kind": "subset", "shared": shared}
    factors = {coarse["denominator"] / fine["denominator"], fine["denominator"] / coarse["denominator"]}
    ea, eb = extent(a), extent(b)
    if ea > 0 and eb > 0:
        factors |= {eb / ea, ea / eb}
    for factor in factors:
        if abs(factor - 1) >= 1e-9 and signatures(a, factor) == sb:
            return {"kind": "scaled", "shared": shared}
    return {"kind": "distinct", "shared": shared}


def pens_implausible(rep):
    pens = [value for value in rep["pens"].values() if value is not None]
    shapes = [shape["penMm"] for _, shape in placed(rep) if "penMm" in shape]
    hatches = [hatch for hatch in rep.get("hatches", []) if not (PEN_MIN <= hatch["spacingMm"] <= SPACING_MAX and PEN_MIN <= hatch["penMm"] <= PEN_MAX)]
    return any(not (PEN_MIN <= value <= PEN_MAX) for value in pens + shapes) or len(hatches) > 0


def verdicts(asset):
    reps = asset["representations"]
    authored = sorted((rep for rep in reps.values() if rep["status"] == "authored"), key=lambda rep: rep["denominator"])
    coarse_first = authored[::-1]
    copied = any(compare(coarse_first[i], coarse_first[j])["kind"] != "distinct" for i in range(len(coarse_first)) for j in range(i + 1, len(coarse_first)))
    overlap = any(rep["validRange"]["maxDenominator"] > nxt["validRange"]["minDenominator"] for rep, nxt in zip(authored, authored[1:]))
    return {
        "copied": copied,
        "overlap": overlap,
        "penUnits": any(pens_implausible(rep) for rep in authored),
        "limitingSize": any(not rep["limitingSizeM"] > 0 for rep in reps.values() if rep["status"] == "unavailable"),
    }


def with_geometry(asset, key, geometry):
    asset["representations"][key]["geometry"] = geometry


def doubled(asset):
    with_geometry(asset, "200", {view: [scaled(shape, 2) for shape in asset["representations"]["100"]["geometry"][view]] for view in VIEWS})


def mutated(change):
    asset, _ = load()
    change(asset)
    return asset


def kind_of(asset, coarse, fine):
    return compare(asset["representations"][coarse], asset["representations"][fine])


def separately_authored(ctx):
    asset, _ = load()
    found = verdicts(asset)
    return Outcome({"copied": found["copied"], "overlap": found["overlap"], "penUnits": found["penUnits"], "limitingSize": found["limitingSize"], "kind": kind_of(asset, "200", "100")["kind"]})


def identical_copy(ctx):
    asset = mutated(lambda a: with_geometry(a, "100", copy.deepcopy(a["representations"]["50"]["geometry"])))
    return Outcome({"kind": kind_of(asset, "100", "50")["kind"], "copied": verdicts(asset)["copied"]})


def shapes_deleted(ctx):
    asset = mutated(lambda a: with_geometry(a, "100", {view: copy.deepcopy(a["representations"]["50"]["geometry"][view][:6]) for view in VIEWS}))
    found = kind_of(asset, "100", "50")
    return Outcome({"kind": found["kind"], "shared": found["shared"], "copied": verdicts(asset)["copied"]})


def scaled_copy(ctx):
    asset = mutated(doubled)
    return Outcome({"kind": kind_of(asset, "200", "100")["kind"], "copied": verdicts(asset)["copied"]})


def with_path(path):
    def change(asset):
        shape = {"id": path["id"], "bone": "torso", "role": "body", "z": 0, "filled": False, "tone": 0.5, "kind": "path", "d": path["d"]}
        for view in VIEWS:
            asset["representations"]["100"]["geometry"][view].append(copy.deepcopy(shape))
        doubled(asset)

    return change


def scaled_arc_copy(ctx):
    asset = mutated(with_path({"id": "arc", "d": "M 0 0 A 0.1 0.2 30 0 1 0.2 0.1 L 0.3 0.1"}))
    return Outcome({"kind": kind_of(asset, "200", "100")["kind"], "d": asset["representations"]["200"]["geometry"]["elevation"][-1]["d"]})


def scaled_exponent_path(ctx):
    asset = mutated(with_path({"id": "small", "d": "M 0 0 C -8.333e-05 0.1 0.2 0.1 0.3 0.1"}))
    return Outcome({"threw": False, "kind": kind_of(asset, "200", "100")["kind"]})


def overlap_and_pens(ctx):
    def change(asset):
        asset["representations"]["100"]["validRange"] = {"minDenominator": 60, "maxDenominator": 200}
        asset["representations"]["100"]["pens"]["body"] = 0.0003

    found = verdicts(mutated(change))
    return Outcome({"overlap": found["overlap"], "penUnits": found["penUnits"]})


def limiting_size(ctx):
    def change(asset):
        asset["representations"]["500"]["limitingSizeM"] = 0

    return Outcome({"limitingSize": verdicts(mutated(change))["limitingSize"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("separately-authored", separately_authored)
        .oracle("identical-copy", identical_copy)
        .oracle("shapes-deleted", shapes_deleted)
        .oracle("scaled-copy", scaled_copy)
        .oracle("scaled-arc-copy", scaled_arc_copy)
        .oracle("scaled-exponent-path", scaled_exponent_path)
        .oracle("overlap-and-pens", overlap_and_pens)
        .oracle("limiting-size", limiting_size)
    )
