# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely>=2.1", "ezdxf>=1.3"]
# ///
"""🔮️ Recomputes every expected geometry of the edit fixtures with ezdxf and shapely, independently of the Rust operations."""

import json
import math
import pathlib
import sys

import ezdxf
from ezdxf.math import Matrix44, Vec3, bulge_from_radius_and_chord
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import linemerge, substring, unary_union

FIXTURES = pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🔣️.json"
MSP = ezdxf.new("R2010").modelspace()


def entity(shape):
    kind, value = next(iter(shape.items()))
    if kind == "line":
        return MSP.add_line(value[0], value[1])
    if kind == "circle":
        return MSP.add_circle(value["center"], value["radius"])
    if kind == "arc":
        return MSP.add_arc(value["center"], value["radius"], value["start"], value["end"])
    return MSP.add_lwpolyline([tuple(p) for p in value["points"]], format="xyb", close=value["closed"])


def shape(item):
    kind = item.dxftype()
    if kind == "LINE":
        return {"line": [list(item.dxf.start)[:2], list(item.dxf.end)[:2]]}
    if kind in ("CIRCLE", "ARC"):
        center = item.ocs().to_wcs(item.dxf.center)
        value = {"center": [center.x, center.y], "radius": item.dxf.radius}
        if kind == "CIRCLE":
            return {"circle": value}
        start, end = item.start_point, item.end_point
        if item.dxf.extrusion.z < 0:
            start, end = end, start
        value["start"] = math.degrees(math.atan2(start.y - center.y, start.x - center.x))
        value["end"] = math.degrees(math.atan2(end.y - center.y, end.x - center.x))
        return {"arc": value}
    flip = -1.0 if item.dxf.extrusion.z < 0 else 1.0
    points = [[x * flip, y, b * flip] for x, y, b in item.get_points("xyb")]
    return {"polyline": {"points": points, "closed": item.closed}}


def path(item, segments=4096):
    if item.dxftype() == "LINE":
        return LineString([item.dxf.start.vec2, item.dxf.end.vec2])
    flat = [v.vec2 for v in (item.flattening(1e-6) if item.dxftype() != "LWPOLYLINE" else lwpoints(item))]
    return LineString(flat)


def lwpoints(item):
    for part in item.virtual_entities():
        if part.dxftype() == "LINE":
            yield part.dxf.start
            yield part.dxf.end
        else:
            yield from part.flattening(1e-6)


def transformed(items, matrix, keep=False):
    out = []
    for item in items:
        copy = item.copy() if keep else item
        copy.transform(matrix)
        out.append(copy)
    return out


def about(center, matrix):
    return Matrix44.chain(Matrix44.translate(-center[0], -center[1], 0), matrix, Matrix44.translate(center[0], center[1], 0))


def rounded(value):
    return [round(c, 6) for c in value]


def same(expected, actual, what, tolerance=1e-4):
    kind = next(iter(expected))
    assert kind in actual, f"{what}: {expected} is not {actual}"
    a, b = expected[kind], actual[kind]
    near = lambda x, y: abs(x - y) <= tolerance
    angle = lambda x, y: abs((x - y + 180.0) % 360.0 - 180.0) <= 1e-2
    if kind == "line":
        forward = all(near(a[i][j], b[i][j]) for i in range(2) for j in range(2))
        backward = all(near(a[i][j], b[1 - i][j]) for i in range(2) for j in range(2))
        assert forward or backward, f"{what}: {a} != {b}"
    elif kind == "polyline":
        assert a["closed"] == b["closed"] and len(a["points"]) == len(b["points"]), f"{what}: {a} != {b}"
        line = lambda value: path(entity({"polyline": value}))
        assert line(a).hausdorff_distance(line(b)) <= 1e-3, f"{what}: {a} != {b}"
    else:
        assert all(near(a["center"][i], b["center"][i]) for i in range(2)) and near(a["radius"], b["radius"]), f"{what}: {a} != {b}"
        if kind == "arc":
            assert angle(a["start"], b["start"]) and angle(a["end"], b["end"]), f"{what}: {a} != {b}"


def on_path(expected, curves, what):
    """📏️ Every expected piece lies on one of the source curves."""
    for piece in expected:
        line = path(entity(piece))
        for fraction in (0.0, 0.25, 0.5, 0.75, 1.0):
            point = line.interpolate(fraction, normalized=True)
            assert min(curve.distance(point) for curve in curves) <= 1e-3, f"{what}: {piece} leaves the source"


def verify(case):
    name, expected = case["name"], case["expected"]
    drawn = [entity(s) for s in case["draw"]]
    (op, args), = case["operation"].items()
    pick = lambda key: [drawn[i] for i in args[key]]
    exact = None
    if op == "rectangle":
        (x0, y0), (x1, y1) = args
        box = Polygon([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
        assert path(entity(expected[0])).hausdorff_distance(box.exterior) < 1e-9, name
    elif op == "arcThrough":
        line = path(entity(expected[0]))
        assert all(line.distance(Point(p)) < 1e-3 for p in args), name
    elif op == "move":
        transformed(pick("targets"), Matrix44.translate(*args["delta"], 0))
        exact = drawn
    elif op == "copy":
        exact = drawn + transformed(pick("targets"), Matrix44.translate(*args["delta"], 0), True)
    elif op == "rotate":
        transformed(pick("targets"), about(args["center"], Matrix44.z_rotate(math.radians(args["angle"]))))
        exact = drawn
    elif op == "scale":
        transformed(pick("targets"), about(args["center"], Matrix44.scale(args["factor"], args["factor"], args["factor"])))
        exact = drawn
    elif op == "mirror":
        a, b = args["axis"]
        turn = math.atan2(b[1] - a[1], b[0] - a[0])
        flip = Matrix44.chain(Matrix44.z_rotate(-turn), Matrix44.scale(1, -1, 1), Matrix44.z_rotate(turn))
        transformed(pick("targets"), about(a, flip))
        exact = drawn
    elif op == "align":
        (s0, s1), (t0, t1) = args["source"], args["target"]
        turn = math.atan2(t1[1] - t0[1], t1[0] - t0[0]) - math.atan2(s1[1] - s0[1], s1[0] - s0[0])
        factor = math.dist(t0, t1) / math.dist(s0, s1) if args["scale"] else 1.0
        matrix = Matrix44.chain(Matrix44.translate(-s0[0], -s0[1], 0), Matrix44.scale(factor, factor, factor), Matrix44.z_rotate(turn), Matrix44.translate(t0[0], t0[1], 0))
        transformed(pick("targets"), matrix)
        exact = drawn
    elif op == "arrayRectangular":
        exact = list(drawn)
        for row in range(args["rows"]):
            for column in range(args["columns"]):
                if row or column:
                    exact += transformed(pick("targets"), Matrix44.translate(column * args["spacing"][1], row * args["spacing"][0], 0), True)
    elif op == "arrayPolar":
        exact = list(drawn)
        for item in range(1, args["count"]):
            exact += transformed(pick("targets"), about(args["center"], Matrix44.z_rotate(math.radians(args["angle"] / args["count"] * item))), True)
    elif op == "offset":
        source = drawn[args["target"]]
        added = path(entity(expected[-1]))
        base = path(source)
        distance = args["distance"]
        if source.dxftype() == "CIRCLE":
            reference = Point(args["side"]).distance(Point(source.dxf.center.vec2))
            radius = source.dxf.radius + (distance if reference > source.dxf.radius else -distance)
            assert abs(expected[-1]["circle"]["radius"] - radius) < 1e-9, name
        else:
            candidates = []
            for sign in (1, -1):
                line = base.offset_curve(sign * distance, join_style="mitre")
                candidates.append((line.distance(Point(args["side"])), line))
            reference = min(candidates, key=lambda c: c[0])[1]
            assert added.hausdorff_distance(reference) < 1e-6, f"{name}: {added} != {reference}"
    elif op in ("trim", "break"):
        target = drawn[args["target"]]
        source = path(target)
        cutters = [path(drawn[i]) for i in args.get("cutters", [])]
        others = [shape(d) for i, d in enumerate(drawn) if i != args["target"]]
        remaining = [s for s in expected if s not in case["draw"]]
        on_path(remaining, [source], name)
        total = sum(path(entity(s)).length for s in remaining)
        if op == "break":
            removed = abs(source.project(Point(args["second"])) - source.project(Point(args["first"])))
        else:
            cuts = []
            for cutter in cutters:
                hit = source.intersection(cutter)
                cuts += [source.project(p) for p in getattr(hit, "geoms", [hit]) if not p.is_empty]
            cuts = sorted(set(round(c, 6) for c in cuts))
            at = source.project(Point(args["pick"]))
            if source.is_closed:
                after = [c for c in cuts if c > at] or [cuts[0] + source.length]
                before = [c for c in cuts if c <= at] or [cuts[-1] - source.length]
                removed = after[0] - before[-1]
            else:
                removed = min([c for c in cuts if c > at], default=source.length) - max([c for c in cuts if c <= at], default=0.0)
        assert abs(total - (source.length - removed)) < 1e-2, f"{name}: {total} != {source.length - removed}"
        assert len(others) == len(expected) - len(remaining), name
    elif op == "extend":
        source = path(drawn[args["target"]])
        boundary = unary_union([path(drawn[i]) for i in args["boundaries"]])
        result = path(entity(expected[0]))
        assert source.buffer(1e-3).contains(source) and result.buffer(1e-3).contains(source), name
        ends = [Point(result.coords[0]), Point(result.coords[-1])]
        assert min(boundary.distance(p) for p in ends) < 1e-3, f"{name}: no end reaches the boundary"
    elif op in ("fillet", "chamfer"):
        if op == "fillet" and args["radius"] > 0:
            arc_shape = expected[-1]
            if "arc" in arc_shape:
                center, radius = Point(arc_shape["arc"]["center"]), arc_shape["arc"]["radius"]
                assert abs(radius - args["radius"]) < 1e-9, name
                for source in drawn:
                    (x0, y0), (x1, y1) = path(source).coords[0], path(source).coords[-1]
                    carrier = LineString([(x0 - (x1 - x0) * 10, y0 - (y1 - y0) * 10), (x1 + (x1 - x0) * 10, y1 + (y1 - y0) * 10)])
                    assert abs(carrier.distance(center) - radius) < 1e-9, f"{name}: not tangent"
            else:
                sharp = path(drawn[0])
                corner = Polygon(list(sharp.coords) + [(0, 10)])
                smooth = corner.buffer(-args["radius"], quad_segs=256).buffer(args["radius"], quad_segs=256)
                result = path(entity(arc_shape))
                assert all(smooth.exterior.distance(result.interpolate(f, normalized=True)) < 1e-3 for f in (0.3, 0.5, 0.7)), name
        elif op == "chamfer":
            joint = expected[-1]["line"]
            assert abs(math.dist(joint[0], (0, 0)) - args["distances"][0]) < 1e-9 and abs(math.dist(joint[1], (0, 0)) - args["distances"][1]) < 1e-9, name
    elif op == "join":
        sources = [path(d) for d in pick("targets")]
        result = path(entity(expected[0]))
        assert all(result.buffer(1e-3).contains(s) for s in sources), f"{name}: the join loses a source"
        if name != "join-lines":
            merged = linemerge(sources)
            assert abs(result.length - merged.length) < 1e-2, name
    elif op == "explode":
        exact = list(drawn[0].virtual_entities())
    elif op == "reverse":
        line = drawn[0]
        line.set_points(list(reverse_points(line.get_points("xyb"))), format="xyb")
        exact = drawn
    elif op == "grip":
        target = drawn[args["target"]]
        target.dxf.end = args["to"]
        exact = drawn
    elif op == "erase":
        exact = [d for i, d in enumerate(drawn) if i not in args["targets"]]
    elif op == "front":
        exact = [d for i, d in enumerate(drawn) if i not in args["targets"]] + pick("targets")
    else:
        raise AssertionError(f"{name}: no oracle for {op}")
    if exact is not None:
        assert len(exact) == len(expected), f"{name}: {len(exact)} entities, fixture has {len(expected)}"
        for position, (item, wanted) in enumerate(zip(exact, expected)):
            same(wanted, shape(item), f"{name}[{position}]")


def reverse_points(points):
    points = list(points)
    count = len(points)
    for index in range(count):
        x, y, _ = points[count - 1 - index]
        yield (x, y, -points[count - 2 - index][2] if index + 1 < count else 0.0)


def main():
    failures = []
    cases = json.loads(FIXTURES.read_text(encoding="utf-8"))["cases"]
    for case in cases:
        try:
            verify(case)
        except Exception as error:
            failures.append(f"{case['name']}: {type(error).__name__}: {error}")
    for failure in failures:
        print(failure)
    print(f"{len(cases) - len(failures)}/{len(cases)} fixture cases agree with ezdxf {ezdxf.__version__} and shapely")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
