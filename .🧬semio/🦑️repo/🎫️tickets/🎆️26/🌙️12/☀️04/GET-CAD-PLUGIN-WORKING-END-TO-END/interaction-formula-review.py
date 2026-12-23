"""🔬️ Independent check of the figures shown by the CAD interactions: python3 -I interaction-formula-review.py"""
import glob, importlib.util, json, math, pathlib
from math import atan2, ceil, cos, degrees, pi, radians, sin, sqrt

T = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("sim", T / "simulate-interaction.py")
sim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sim)
CAD = next((T.parents[6] / "✏️s").glob("*/*cad/*/*cad"))
BASE = next(CAD.glob("*/*/*/*any/*/*/*modelDefinitions"))
RESULTS = []


class S:
    """🕹️ One simulated session of the interaction whose file name ends with `name`."""

    def __init__(self, name, objects=(), grid=0.0001):
        path = next(p for p in glob.glob(f"{BASE}/*/🕹️interactions/*.json") if p.endswith(name + ".json"))
        self.scene = {"grid": grid, "objects": list(objects)}
        self.s = sim.Session(json.load(open(path)), self.scene, sim.load_registry(pathlib.Path(path)))
        self.s.apply("start")

    def __call__(self, event, payload=None):
        if event == "selection.changed":
            payload = {"targets": [sim.selection_record(next(o for o in self.scene["objects"] if o["id"] == t)) for t in payload]}
        self.s.apply(event, payload)
        return self

    def move(self, *p):
        return self("pointer.move", list(p))

    def click(self, *p):
        return self.move(*p)("pointer.down", list(p))

    def rows(self):
        out = {}
        for _, i in sim.display(self.s.spec, self.s.state, self.s.context):
            if not i:
                continue
            if i["kind"] == "readout":
                out.update({r["id"]: r["value"] for r in i["rows"]})
            elif i["kind"] == "dimension":
                out["dim:" + i["id"]] = i["value"]
            elif i["kind"] == "angle":
                out["ang:" + i["id"]] = degrees(i["value"])
            elif i["kind"] == "parts":
                out["parts:" + i["id"]] = i["parts"]
        return out


def check(tool, case, figure, expected, shown, tol=1e-3):
    ok = shown is not None and (abs(shown - expected) <= tol if isinstance(expected, (int, float)) else shown == expected)
    RESULTS.append((tool, case, figure, expected, shown, "PASS" if ok else "FAIL"))


def table(tool, case, rows, expected):
    for figure, value in expected.items():
        check(tool, case, figure, value, rows.get(figure))


def azimuth(east, north):
    return atan2(east, north) % (2 * pi)


def ring(points):
    n = [0.0, 0.0, 0.0]
    for a, b in zip(points, points[1:] + points[:1]):
        n = [n[0] + a[1] * b[2] - a[2] * b[1], n[1] + a[2] * b[0] - a[0] * b[2], n[2] + a[0] * b[1] - a[1] * b[0]]
    return sqrt(sum(v * v for v in n)) / 2


def turned(yaw, *points):
    return [sim.rotate_z(list(p), yaw) for p in points]


# region 🔖️Walls
for tool, height, justify_event, times in (("placeWall", 3.0, "mode.justification", (0, 2, 1)), ("placeConcreteWall", 2.75, "justify.next", (0, 1, 2))):
    for justify, repeat in enumerate(times):
        for order in (1, -1):
            w = S(tool)
            for _ in range(repeat):
                w(justify_event)
            w("set.thickness", 0.3)
            if tool == "placeWall":
                w("set.height", height)
            for p in [(0, 0, 0), (4, 0, 0), (4, 3, 0), (0, 3, 0)][::order]:
                w.click(*p)
            w("close")
            if tool == "placeConcreteWall":
                w("set.height", height)
            parts = w.s.context["placed"] if tool == "placeConcreteWall" else w.s.commit_params()["parts"]
            d = -min(c[0] for p in parts for c in sim.part_corners(p))
            outer, inner = (4 + 2 * d, 3 + 2 * d), (4 - 2 * (0.3 - d), 3 - 2 * (0.3 - d))
            true_volume = (outer[0] * outer[1] - inner[0] * inner[1]) * height
            case = f"closed 4x3 t0.3 just{justify} order{order}"
            check(tool, case, "volume (mitred ring)", true_volume, w.rows().get("volume"))
            if tool == "placeConcreteWall":
                check(tool, case, "formwork (both faces)", 2 * (sum(outer) + sum(inner)) * height, w.rows().get("formwork"))
for L, t, h in ((5, 0.3, 2.75), (12, 0.12, 4.0)):
    w = S("placeConcreteWall")("set.thickness", t)
    w.click(0, 0, 0).click(0, -L, 0)("confirm")("set.height", h)
    table("placeConcreteWall", f"single {L} t{t}", w.rows(), {"volume": L * t * h, "formwork": 2 * L * h + 2 * t * h, "weight": L * t * h * 2.5, "slenderness": h / t})
# endregion 🔖️Walls

# region 🔖️Railing and ceiling
for spacing, points in ((1.5, [(0, 0, 0), (3, 0, 0)]), (1.0, [(0, 0, 0), (0, -7.3, 0), (-2, -7.3, 0)])):
    r = S("placeRailing")("mode.infill")("set.spacing", spacing)("set.height", 1.0)
    for p in points:
        r.click(*p)
    r("confirm")
    lengths = [math.dist(a, b) for a, b in zip(points, points[1:])]
    bays = [ceil(x / spacing - 1e-9) for x in lengths]
    built = sum(p["extent"][0] * p["extent"][2] for p in r.s.commit_params()["parts"] if abs(p["extent"][1] - 0.012) < 1e-9)
    case = f"L={sum(lengths)} s={spacing}"
    table("placeRailing", case, r.rows(), {"total": sum(lengths), "posts": sum(bays) + 1})
    check("placeRailing", case, "panel area = built panels", built, r.rows().get("panels"))
for size, mode in (((4.85, 3.0), "corner"), ((4.85, 3.0), "centred"), ((3.6, 2.4), "centred")):
    c = S("placeCeiling")
    c.click(0, 0, 0).click(size[0], size[1], 0)
    if mode == "corner":
        c("grid.next")
    rows = c.rows()
    rest = size[0] - 0.6 * math.floor(size[0] / 0.6 + 1e-9)
    border = 0.6 if rest < 1e-6 else rest if mode == "corner" else (rest + 0.6) / 2
    case = f"{size} {mode}"
    table("placeCeiling", case, rows, {"area": size[0] * size[1], "trim": 2 * sum(size), "border-x": border})
# endregion 🔖️Railing and ceiling

# region 🔖️Openings, beam, slab, roof, stair
for length, t, h, yaw in ((5, 0.3, 2.75, 0.0), (3, 0.115, 2.5, pi / 2)):
    host = [{"id": "w", "typology": "building.building.wall", "origin": [sin(yaw) * t / 2, -cos(yaw) * t / 2, 0], "extent": [length, t, h], "yaw": yaw}]
    d = S("placeDoor", host).move(length / 2 * cos(yaw), length / 2 * sin(yaw), 0).rows()
    # Default opening 1.135 m: the former 1.01 m left 0.89 m clear, below the 0.90 m asked for barrier-free doors.
    table("placeDoor", f"wall {length} yaw {yaw:.2f}", d, {"width": 1.135, "clear": 1.135 - 2 * 0.06, "height": 2.135, "lintel": h - 2.135, "wall": length})
    w = S("placeWindow", host).move(length / 2 * cos(yaw), length / 2 * sin(yaw), 0).rows()
    table("placeWindow", f"wall {length} yaw {yaw:.2f}", w, {"width": 1.2, "height": 1.25, "sill": 0.9, "head": 2.15, "ratio": 1.5 / (length * h), "wall": length})
for end in ((6, 0, 0), (0, -4.2, 0)):
    b = S("placeBeam")
    b.click(0, 0, 0).move(*end)
    span = math.hypot(*end[:2])
    table("placeBeam", f"span {span}", b.rows(), {"span": span, "ratio": span / 0.5, "volume": 0.3 * 0.5 * span, "mass": 0.3 * 0.5 * span * 2500, "headroom": 3.0 - 0.5})
s = S("placeSlab")("mode.next")
s.click(1, 1, 0).click(1 + 4 * cos(0.5), 1 + 4 * sin(0.5), 0).move(1 - 3 * sin(0.5), 1 + 3 * cos(0.5), 0)
table("placeSlab", "rotated 4x3", s.rows(), {"area": 12, "perimeter": 14, "volume": 2.4, "weight": 6, "slenderness": 15})
s = S("placeSlab")("mode.next")
s.click(0, 0, 0).click(4, 0, 3).move(0, 3, 0)
table("placeSlab", "second edge point 3 m higher", s.rows(), {"area": 12, "dim:length": 4, "dim:width": 3})
for size, form, pitch, overhang in (((10, 6), "gable", 40, 0.5), ((6, 10), "shed", 10, 0.0)):
    r = S("placeRoof")
    r.click(0, 0, 0).click(size[0], size[1], 0)("form." + form)("set.eave", 3).move(2, 2, 3.5)("pointer.down", [2, 2, 3.5])("set.pitch", pitch)("set.overhang", overhang)
    run = min(size) / 2 if form == "gable" else min(size)
    plan = (size[0] + 2 * overhang) * (size[1] + 2 * overhang)
    table("placeRoof", f"{form} {size}", r.rows(), {"plan": plan, "area": plan / cos(radians(pitch)), "volume": plan * 0.25, "ridge": 3 + run * math.tan(radians(pitch)) + 0.25, "eave-edge": 3 - overhang * math.tan(radians(pitch))})
for rise, end, half in ((2.8, (4.5, 0, 0), False), (3.6, (0, -3, 0), True), (1.0, (-0.9, 0, 0), False)):
    st = S("placeStair")
    st.click(0, 0, 0)
    if half:
        st("mode.next")
    st("set.rise", rise).click(*end).move(end[0] or 1.2, end[1] or 1.2, 0)
    rows = st.rows()
    n = ceil(rise / 0.18 - 1e-6)
    going = rows["run"] / (n / 2 - 1 if half else n - 1)
    table("placeStair", f"rise {rise} half={half}", rows, {"steps": n, "riser": rise / n, "going": going, "rule": 2 * rise / n + going, "ang:pitch": degrees(atan2(rise / n, going))})
# endregion 🔖️Openings, beam, slab, roof, stair

# region 🔖️Columns and foundations
for b, d, h in ((0.3, 0.5, 4.0), (0.6, 0.6, 3.0)):
    c = S("placeColumn")("set.width", b)("set.depth", d)("set.height", h).move(2, 1, 0)
    table("placeColumn", f"{b}x{d}x{h}", c.rows(), {"volume": b * d * h, "section": b * d, "slenderness": h * sqrt(12) / min(b, d)})
for side, slab, h, ratio, steps in ((0.4, 0.25, 3.0, 3.0, 2), (1.5, 0.4, 6.0, 4.0, 3)):
    m = S("placeMushroomColumn")("set.width", side)("set.slab", slab)("set.height", h)
    m.click(0, 0, 0)
    if steps == 3:
        m("capital.more")
    m("set.ratio", ratio)
    cap, depth = side * ratio, 0.45
    volume = side**2 * (h - depth) + sum((side + (cap - side) * i / steps) ** 2 * depth / steps for i in range(1, steps + 1))
    table("placeMushroomColumn", f"shaft {side} ratio {ratio}", m.rows(), {"volume": volume, "capital": cap, "spread": (cap - side) / 2 / depth, "control": 4 * cap + 4 * pi * (slab - 0.04), "slenderness": (h - depth) * sqrt(12) / side})
f = S("placeFoundation")
f.click(0, 0, 0).move(-1.2, 0.75, 0)
table("placeFoundation", "pad 2.4", f.rows(), {"area": 5.76, "volume": 5.76 * 0.5, "excavation": 5.76 * 1.0, "load": 5.76 * 200})
f = S("placeFoundation")("mode.next")
for p in [(0, 0, 0), (10, 0, 0), (10, 8, 0), (0, 8, 0), (0, 0, 0)]:
    f.click(*p)
f.move(5, 0, 0)
table("placeFoundation", "strip loop 10x8", f.rows(), {"length": 36, "area": 36 * 0.6, "volume": 36 * 0.6 * 0.4, "load": 36 * 0.6 * 200, "line-load": 0.6 * 200})
# endregion 🔖️Columns and foundations

# region 🔖️Energy
for p1, storeys in (((10, 6, 0), 2), ((-5, -12, 0), 1), ((40, 20, 0), 5)):
    hull = S("constructHull")
    hull.click(0, 0, 0).click(*p1)
    for _ in range(storeys - 1):
        hull("mode.more")
    l, w = abs(p1[0]), abs(p1[1])
    envelope = 2 * (l + w) * 3 * storeys + 2 * l * w
    table("constructHull", f"{l}x{w}x{storeys}", hull.rows(), {"footprint": l * w, "gfa": l * w * storeys, "envelope": envelope, "volume": l * w * 3 * storeys, "compactness": envelope / (l * w * 3 * storeys)})
for yaw_deg in (0, 30):
    outline = turned(radians(yaw_deg), [0, 0, 0], [10, 0, 0], [10, 4, 0], [0, 4, 0], [0, 0, 0])
    face = [{"id": "c", "typology": "surface.planar", "points": outline}]
    for tool, figure, value in (("constructHull", "footprint", 40), ("constructRoof", "area", 40), ("constructBasePlate", "area", 40), ("constructOneWayRe-72a083", "span", 4), ("constructSolidEle-105046", "volume", 40), ("constructSurfaceE-7da86f", "dim:dim-u", 10)):
        t = S(tool, face, 0.001)("mode.surface")("selection.changed", ["c"])
        shown = t.rows().get(figure)
        check(tool.split("-")[0], f"picked 10x4 rectangle turned {yaw_deg} deg", figure, value if shown is not None else "refused", shown if shown is not None else "refused")
for p1, pitch, form, flip, faces in (((10, 6, 3), 30, 1, False, (0, -1)), ((10, 6, 3), 40, 2, True, (-1, 0))):
    r = S("constructRoof")
    r.click(0, 0, 3).click(*p1)
    for _ in range(form):
        r("mode.form")
    if flip:
        r("mode.ridge")
    r("set.pitch", pitch)
    plan = p1[0] * p1[1]
    across = p1[0] if flip else p1[1]
    rise = across / (2 if form == 2 else 1) * math.tan(radians(pitch))
    side = {(0, -1): "slope-south", (-1, 0): "slope-west"}[faces]
    table("constructRoof", f"form{form} pitch{pitch}", r.rows(), {"plan": plan, "area": plan / cos(radians(pitch)), "rise": rise, side: azimuth(*faces)})
    r("confirm")
    table("constructRoof", f"form{form} fabric", r.rows(), {"heatLoss": 0.2 * plan / cos(radians(pitch)), "peakLoss": 0.2 * plan / cos(radians(pitch)) * 30})
for a, b, height in (((0, 0, 0), (8, 0, 0), 3.5), ((0, 0, 0), (0, 5, 0), 2.7), ((8, 6, 0), (0, 6, 0), 3.5)):
    w = S("constructExternalWall")
    w.click(*a).click(*b)("set.height", height)("confirm")
    length = math.dist(a, b)
    outward = ((b[1] - a[1]) / length, -(b[0] - a[0]) / length)
    side = min((("north", (0, 1)), ("east", (1, 0)), ("south", (0, -1)), ("west", (-1, 0))), key=lambda s: math.dist(s[1], outward))[0]
    table("constructExternalWall", f"{a}->{b}", w.rows(), {"length": length, "grossArea": length * height, "heatLoss": 0.24 * length * height, "peakLoss": 0.24 * length * height * 30, "facade-" + side: azimuth(*outward)})
for l, w, attached in ((12, 8, ()), (12, 8, ("North", "East")), (30, 5, ("South",))):
    p = S("constructBasePlate")
    p.click(0, 0, 0).click(-l, -w, 0)
    for name in attached:
        p("mode.side" + name)
    exposed = 2 * (l + w) - sum(l if n in ("North", "South") else w for n in attached)
    table("constructBasePlate", f"{l}x{w} attached {attached}", p.rows(), {"area": l * w, "perimeter": exposed, "bPrime": l * w / (0.5 * exposed), "heatLoss": 0.3 * l * w})
for yaw, count, side, az in ((0.0, 3, "south", pi), (pi / 2, 1, "east", pi / 2), (pi, 2, "north", 0.0)):
    wall = [{"id": "w", "typology": "building.building.wall", "origin": [sin(yaw) * 0.1, -cos(yaw) * 0.1, 0], "extent": [8, 0.2, 2.7], "yaw": yaw}]
    w = S("constructWindows", wall, 0.001)
    w.click(cos(yaw), sin(yaw), 1)
    for event, value in (("set.width", 1.5), ("set.height", 1.4), ("set.count", count), ("set.offset", 0.5), ("set.spacing", 2.0), ("set.uvalue", 1.1), ("set.gvalue", 0.5)):
        w(event, value)
    area = count * 1.5 * 1.4
    table("constructWindows", f"yaw {yaw:.2f} n={count}", w.rows(), {"glazedArea": area, "wallArea": 21.6, "wwr": area / 21.6, "heatLoss": 1.1 * area, "peakLoss": 33 * area, "solarAperture": 0.5 * area, "facade-" + side: az})
# endregion 🔖️Energy

# region 🔖️Reinforced concrete
for b, d, h, rho in ((0.3, 0.3, 3.0, 2.0), (0.25, 0.6, 5.0, 0.2), (3, 3, 60, 4)):
    c = S("constructReinforc-411bd6")
    c.click(0, 0, 0)("set.width", b)("set.depth", d)("confirm")("set.height", h)("confirm")("set.ratio", rho)
    table("constructReinforc-column", f"{b}x{d}x{h}", c.rows(), {"sectionArea": b * d, "volume": b * d * h, "selfWeight": 25 * b * d * h, "slenderness": h * sqrt(12) / min(b, d), "steelArea": rho * b * d * 100, "steelMass": rho / 100 * b * d * h * 7850})
for length, t, h, rho in ((5, 0.2, 2.75, 0.4), (12, 0.35, 6.0, 4)):
    w = S("constructReinforc-e8fc67")
    w.click(0, 0, 0).click(0, -length, 0)("set.thickness", t)("confirm")("set.height", h)("confirm")("set.ratio", rho)
    table("constructReinforc-innerwall", f"{length} t{t}", w.rows(), {"volume": length * t * h, "selfWeight": 25 * length * t * h, "slenderness": h / t, "steelArea": rho * t * 100, "steelMass": rho / 100 * length * t * h * 7850})
for length, t, ins, h in ((6, 0.25, 0.16, 3.0), (4, 0.12, 0.0, 2.8)):
    w = S("constructReinforc-c38891")
    w.click(0, 0, 0).click(length, 0, 0)("set.height", h)("set.thickness", t)("set.insulation", ins)("set.ratio", 1.5)
    u = 1 / (0.17 + t / 2.3 + ins / 0.035)
    table("constructReinforc-outerwall", f"{length} t{t} ins{ins}", w.rows(), {"faceArea": length * h, "uValue": u, "heatLoss": u * length * h, "volume": length * t * h, "selfWeight": 25 * length * t * h, "facade-south": pi})
for p1, supports, h, rho, k in (((4, 9, 0), 0, 0.2, 0.5, 1.0), ((-9, -4, 0), 3, 0.25, 0.13, 0.4), ((2, 6, 0), 2, 0.07, 1, 1.5)):
    s = S("constructOneWayRe-72a083")
    s.click(0, 0, 0).click(*p1)
    for _ in range(supports):
        s("mode.support")
    s("confirm")("set.height", h)
    span, across = sorted((abs(p1[0]), abs(p1[1])))
    load = 1.35 * (25 * h + 1.5) + 1.5 * 2.0
    moment = load * span**2 / (2 if k == 0.4 else 8)
    case = f"span {span} h {h} support {supports}"
    table("constructOneWay", case, s.rows(), {"span": span, "across": across, "limit": 20 * k, "effective": h - 0.035, "ld": span / (h - 0.035), "volume": span * across * h, "load": load, "moment": moment})
    s("confirm")("set.ratio", rho)
    table("constructOneWay", case, s.rows(), {"steelArea": rho * h * 100, "steelMass": rho / 100 * span * across * h * 7850})
# endregion 🔖️Reinforced concrete

# region 🔖️FEM
for end, n, order in (((6, 0, 0), 4, 1), ((0, 3, 4), 1, 2), ((0, -40, 0), 64, 2)):
    line = S("constructLineElem-0d404b")
    line.click(0, 0, 0).click(*end)("set.divisions", n)
    if order == 2:
        line("mode.order")
    length = math.hypot(*end)
    table("constructLineElem", f"L={length} n={n} order{order}", line.rows(), {"length": length, "elementLength": length / n, "nodes": order * n + 1, "dofs": 6 * (order * n + 1)})
for p1, u, v, order in (((6, 4, 0), 6, 4, 1), ((10, 1, 0), 2, 8, 2), ((-32, -8, 0), 16, 16, 2)):
    s = S("constructSurfaceE-7da86f")
    s.click(0, 0, 0).click(*p1)("set.divisions", u)("mode.axis")("set.divisions", v)
    if order == 2:
        s("mode.order")
    a, b = abs(p1[0]), abs(p1[1])
    nodes = (u + 1) * (v + 1) + (order - 1) * (u * (v + 1) + v * (u + 1))
    table("constructSurfaceE", f"{a}x{b} {u}x{v} order{order}", s.rows(), {"elements": u * v, "sizeU": a / u, "sizeV": b / v, "aspect": max(a / u, b / v) / min(a / u, b / v), "nodes": nodes, "dofs": 6 * nodes})
for p1, h, nx, order in (((6, 4, 0), 1.0, 2, 1), ((-10, -0.5, 0), 3, 8, 2)):
    s = S("constructSolidEle-105046")
    s.click(0, 0, 0).click(*p1)("set.height", h)("confirm")("set.divisions", nx)
    if order == 2:
        s("mode.order")
    rows = s.rows()
    ny, nz = rows["divisionsY"], rows["divisionsZ"]
    nodes = (nx + 1) * (ny + 1) * (nz + 1) + (order - 1) * (nx * (ny + 1) * (nz + 1) + ny * (nx + 1) * (nz + 1) + nz * (nx + 1) * (ny + 1))
    sizes = (abs(p1[0]) / nx, abs(p1[1]) / ny, h / nz)
    table("constructSolidEle", f"{p1[:2]} h{h} order{order}", rows, {"elements": nx * ny * nz, "nodes": nodes, "dofs": 3 * nodes, "aspect": max(sizes) / min(sizes), "volume": abs(p1[0] * p1[1]) * h})
# endregion 🔖️FEM

# region 🔖️Shapes
for corner, cursor_height in (((4, 3, 0), 2.5), ((-5, -3, 0), -2.0)):
    b = S("📦️box")
    b.click(0, 0, 0).click(*corner).move(corner[0], corner[1], cursor_height)
    w, d, h = abs(corner[0]), abs(corner[1]), abs(cursor_height)
    table("box", f"{w}x{d} dragged to {cursor_height}", b.rows(), {"area": w * d, "height": h, "volume": w * d * h, "surface": 2 * (w * d + w * h + d * h)})
for radius in (2.0, 0.25):
    s = S("🌐️sphere")
    s.click(0, 0, 0).move(radius, 0, 0)
    table("sphere", f"r={radius}", s.rows(), {"surface": 4 * pi * radius**2, "volume": 4 / 3 * pi * radius**3, "diameter": 2 * radius})
    c = S("⭕️circle")
    c.click(1, 1, 0).move(1, 1 - radius, 0)
    table("circle", f"r={radius}", c.rows(), {"circumference": 2 * pi * radius, "area": pi * radius**2, "diameter": 2 * radius})
for radius, height in ((2, 3), (0.5, -4)):
    c = S("🥫️cylinder")
    c.click(0, 0, 0).click(radius, 0, 0).move(0, 0, height)
    table("cylinder", f"r={radius} h={height}", c.rows(), {"base": pi * radius**2, "volume": pi * radius**2 * abs(height), "lateral": 2 * pi * radius * abs(height), "total": 2 * pi * radius * (radius + abs(height))})
for cursor, sweep, radius in (((0, -2, 0), 270, 2), ((0, 2, 0), 90, 2)):
    a = S("🌙️arc")
    a.click(0, 0, 0).click(radius, 0, 0).move(*cursor)
    table("arc", f"ccw sweep {sweep}", a.rows(), {"angle": radians(sweep), "length": radians(sweep) * radius, "ang:angle": sweep})
for points in ([(0, 0, 0), (4, 0, 0), (4, 3, 0), (0, 3, 0)], [(0, 0, 0), (0, 3, 0), (4, 3, 0), (4, 0, 0)], [(0, 0, 0), (3, 0, 0), (3, 0, 4)]):
    p = S("📈️polyline")
    for q in points:
        p.click(*q)
    p.move(*points[0])
    table("polyline", str(points), p.rows(), {"perimeter": sum(math.dist(a, b) for a, b in zip(points, points[1:] + points[:1])), "area": ring([list(q) for q in points])})


def picked(tool, *objects):
    s = S(tool, objects)
    s("selection.changed", [objects[0]["id"]])
    if s.s.state.startswith("select"):
        s("confirm")
    return s


def line(name, points):
    return {"id": name, "typology": "curve.line", "points": points}


for target, angle in (((0, 5, 0), 90), ((-5, 0, 0), 180), ((0, -5, 0), -90)):
    box = {"id": "b", "typology": "spatial.solid.box", "origin": [0, 0, 0], "extent": [4, 2, 3], "yaw": 0.0}
    r = picked("🔃️rotate", box)
    r.click(0, 0, 0).click(5, 0, 0).move(*target)
    table("rotate", f"to {angle}", r.rows(), {"angle": radians(angle), "ang:sweep": abs(angle)})
for tool, volume in (("↕️scale1d", 72), ("🪗️scale3d", 648)):
    s = picked(tool, box)
    s.click(0, 0, 0).click(2, 0, 0).move(6, 0, 0)
    table(tool[2:], "factor 3", s.rows(), {"factor": 3, "reference": 2, "target": 6})
    check(tool[2:], "factor 3", "ghost volume", volume, sum(sim.part_volume(p) for p in s.rows()["parts:ghosts"]))
for count in (1, 3):
    c = picked("📋️copy", box)
    c.click(0, 0, 0)("set.count", count).move(6, 0, 0)
    table("copy", f"n={count}", c.rows(), {"distance": 6, "copies": count, "reach": 6 * count})
for a, b, offset in (((6, 0, 0), (6, 5, 0), 8), ((0, 0, 0), (1, 1, 0), sqrt(2))):
    m = picked("🪞️mirror", box)
    m.click(*a).move(*b)
    table("mirror", f"{a}{b}", m.rows(), {"offset": offset})
for tool in ("🍥️fillet", "🪓️chamfer"):
    for corner, l1, l2 in ((90, 4, 4), (30, 4, 4), (150, 4, 4), (30, 10, 1)):
        a = radians(corner)
        s = picked(tool, line("a", [[0, 0, 0], [l1, 0, 0]]), line("b", [[0, 0, 0], [l2 * cos(a), l2 * sin(a), 0]]))
        s("selection.changed", ["b"])
        if s.s.state.startswith("select"):
            s("confirm")
        short = min(l1, l2)
        largest = short * math.tan(a / 2) if "fillet" in tool else short
        table(tool[2:], f"corner {corner} legs {l1}/{l2}", s.rows(), {"limit": largest})
        s("confirm")
        check(tool[2:], f"corner {corner} legs {l1}/{l2}", "default (half shorter) accepted only if it fits", short / 2 <= largest, s.s.state == "committed")
for target, angle in (((4, 0, 0), 0), ((3, 0, 1), 45), ((2, 0, 3), 90)):
    e = picked("🚀️extrudeCrv", line("c", [[0, 0, 0], [4, 0, 0]]))
    e("mode.direction").click(*target).move(target[0] + (target[0] - 2), 0, target[2] * 2)
    rows = e.rows()
    check("extrudeCrv", f"direction {angle} deg to curve", "area", 4 * rows["distance"] * sin(radians(angle)), rows.get("area"))
for outline, volume, plan in (([[0, 0, 0], [4, 0, 0], [4, 3, 0], [0, 3, 0], [0, 0, 0]], 24, True), ([[0, 0, 0], [4, 0, 0], [4, 0, 3], [0, 0, 3], [0, 0, 0]], 0, False)):
    case = "horizontal 4x3" if plan else "upright 4x3 profile, +Z"
    e = picked("🧱️extrudeWire", {"id": "w", "typology": "curve.polyline", "points": outline})
    e("set.distance", 2)
    e.s.context["wire"][0]["area"] = ring(outline[:-1])
    check("extrudeWire", case, "swept volume (profile area measured in 3D as the runtime does)", volume, e.rows().get("volume"))
    o = picked("🧭️offsetSurface", {"id": "w", "typology": "surface.planar", "points": outline})
    o("set.distance", 2)
    if plan:
        check("offsetSurface", case, "area", 12, o.rows().get("area"))
# endregion 🔖️Shapes

fails = [r for r in RESULTS if r[5] == "FAIL"]
print(f"{len(RESULTS)} figures compared, {len(RESULTS) - len(fails)} pass, {len(fails)} fail, {len({r[0] for r in RESULTS})} tools")
for tool, case, figure, expected, shown, verdict in RESULTS:
    fmt = lambda v: f"{v:.4g}" if isinstance(v, (int, float)) else str(v)
    print(f"{verdict}|{tool}|{case}|{figure}|{fmt(expected)}|{fmt(shown)}")
