"""🧫️ Prints the inputs of the shared fill-region fixture; `regions-expect.ts` adds the expected regions and writes it."""
import json, math, sys
def rect(paint, x0, y0, x1, y1, z=0):
    return {"paint": paint, "points": [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]}
def poly(paint, xy, depth):
    return {"paint": paint, "points": [[x, y, depth(x, y)] for x, y in xy]}
def outline(points):
    return [[points[i][:2], points[(i + 1) % len(points)][:2]] for i in range(len(points))]
def case(id, polygons, boundaries=None, translucent=(), extra=(), width=100, height=100):
    lines = []
    for polygon in [*polygons, *translucent]:
        lines += outline(polygon["points"])
    return {"id": id, "width": width, "height": height, "polygons": polygons, "translucent": list(translucent),
            "boundaries": (lines if boundaries is None else boundaries) + list(extra)}
cases = []
square = rect(1, -20, -20, 20, 20)
cases.append(case("square-of-two-triangles", [square], extra=[[[-20, -20], [20, 20]]]))
cases.append(case("overlapping-squares", [rect(1, -30, -30, 10, 10, 2), rect(2, -10, -10, 30, 30, 1)]))
ring = [rect(1, -30, -30, 30, -10, 1), rect(1, -30, 10, 30, 30, 1), rect(1, -30, -10, -10, 10, 1), rect(1, 10, -10, 30, 10, 1)]
cases.append(case("hole-showing-farther-square", [*ring, rect(2, -20, -20, 20, 20, 5)]))
cases.append(case("nested-island-in-hole", [*ring, rect(1, -5, -5, 5, 5, 1)]))
cases.append(case("cyclic-bars", [
    poly(1, [(-44, 10), (44, 10), (44, 20), (-44, 20)], lambda x, y: 2 - x / 20),
    poly(2, [(27, 36), (39, 36), (0, -42), (-12, -42)], lambda x, y: 1 + (y + 30) / 45),
    poly(3, [(-39, 36), (-27, 36), (12, -42), (0, -42)], lambda x, y: 2)]))
cases.append(case("interpenetrating-planes", [
    poly(1, [(-20, -20), (20, -20), (20, 20), (-20, 20)], lambda x, y: x / 20),
    poly(2, [(-20, -20), (20, -20), (20, 20), (-20, 20)], lambda x, y: -x / 20)], extra=[[[0, -20], [0, 20]]]))
cases.append(case("disjoint-components", [rect(7, -40, -10, -20, 10), rect(7, 20, -10, 40, 10)]))
cases.append(case("corner-touching-squares", [rect(1, -20, -20, 0, 0), rect(1, 0, 0, 20, 20)]))
cases.append(case("viewport-clipping", [poly(3, [(-200, 0), (200, -200), (200, 200)], lambda x, y: 1)]))
cases.append(case("t-junction-sharing", [rect(1, -30, -30, 0, 30), rect(2, 0, -10, 30, 10)]))
disc = [(round(40 * math.cos(2 * math.pi * i / 64), 6), round(40 * math.sin(2 * math.pi * i / 64), 6)) for i in range(64)]
disc_case = case("disc-of-one-paint", [], boundaries=[[[0, 0], list(p)] for p in disc] + outline([list(p) for p in disc]))
disc_case["polygons"] = [{"paint": 4, "points": [[0, 0, 0], [*disc[i], 0], [*disc[(i + 1) % 64], 0]]} for i in range(64)]
cases.append(disc_case)
cases.append(case("coincident-paints", [rect(9, -20, -20, 20, 20, 1), rect(5, -20, -20, 20, 20, 1)]))
tilted = lambda x, y: x / 16 + y / 8
quad = [(-20, -20), (20, -20), (20, 20), (-20, 20)]
coplanar = case("coplanar-tessellations", [poly(9, quad, tilted), poly(5, quad[1:] + quad[:1], tilted)], boundaries=outline(quad) * 2)
cases.append(coplanar)
cases.append(case("one-grid-sliver", [rect(1, -20, -20, 20, 20, 2), rect(2, -20 + 1 / 1024, -20, 20, 20, 1)]))
cases.append(case("dangling-boundaries", [square], extra=[[[-10, 0], [10, 5]], [[20, 0], [40, 7]], [[-45, -45], [-35, -40]]]))
gap = case("junction-gap", [rect(1, -30, 0, 30, 30, 1), rect(2, 0, 0, 30, 30, 0)], boundaries=outline([[-30, 0], [30, 0], [30, 30], [-30, 30]]))
gap["junctions"] = [[[0, 30], [0, 1.2 / 1024]]]
cases.append(gap)
cases.append(case("translucent-panes", [rect(1, -20, -20, 20, 20, 5)], translucent=[rect(20, -30, -10, 10, 10, 3), rect(30, -10, -5, 30, 5, 1), rect(40, -5, -30, 5, 30, 9)]))
import random
random.seed(5)
def scatter(count, paints):
    return [{"paint": paints[i % len(paints)], "points": [[random.randrange(-4000, 4000) / 64, random.randrange(-4000, 4000) / 64, i] for _ in range(3)]} for i in range(count)]
cases.append(case("scattered-triangles", scatter(14, [1, 2, 3, 4]), translucent=scatter(3, [20, 30])))
cases.append(case("empty", []))
def backing(id, paints, across):
    squares = [rect(index, -30 + 20 * index, -10, -10 + 20 * index, 10) for index in range(len(paints))]
    edges = [[square["points"][i], square["points"][(i + 1) % 4]] for square in squares for i in range(4)]
    item = case(id, squares, boundaries=edges)
    item["paints"] = [{"target": target, "color": color} for target, color in paints]
    item["acrossTargets"] = across
    cases.append(item)
backing("backing-one-colour-range", [(0, 0x808080), (0, 0x858585), (0, 0x8a8a8a)], False)
backing("backing-across-colour-ranges", [(0, 0x404040), (0, 0x808080), (0, 0xc0c0c0)], False)
backing("backing-none-between-layers-under-lines", [(0, 0x808080), (1, 0x858585)], False)
backing("backing-between-layers-without-lines", [(0, 0x808080), (1, 0x858585)], True)
json.dump({"cases": cases}, sys.stdout, ensure_ascii=False)
