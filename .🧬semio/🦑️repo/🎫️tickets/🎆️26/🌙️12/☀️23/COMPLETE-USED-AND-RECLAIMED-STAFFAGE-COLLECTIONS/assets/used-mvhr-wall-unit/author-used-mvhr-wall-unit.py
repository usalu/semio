"""🌬 Authoritative generator of the staffage asset `used-mvhr-wall-unit`.

Every hand-chosen number of the used wall-hung residential heat recovery unit (250 m3/h, counterflow exchanger) on its
Euro pallet lives here; the script writes `🔣️.json` next to itself. Each scale has its own hand-written part list; the 2D
shapes, the solids, the thermal and the structural lists of a scale are all read from that list, so they agree.

See the report `../../reports/used-mvhr-wall-unit.md` for the reference table and the decisions.
"""

import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = os.path.join(HERE, "..", "..", "tags.json")

XB, XF, XC = -0.28, 0.25, 0.27
YB, YT, YS = 0.224, 1.074, 0.924
ZW = 0.375
DECK = 0.144
LEAN = 10.0
COVER_H = 0.70
COVER_T = 0.028
PROUD = 0.008
FOOT_X = XB - COVER_H * math.sin(math.radians(LEAN))
FILTER_Y = 1.004
FILTER_Z = 0.19
PULL = 0.15
LIFT_DY = 0.25
CLEAR_DY = 0.05
WALL_DY = 1.0 - YB
SPIGOTS = [("outdoor", -0.145, -0.19, 0.12), ("exhaust", -0.145, 0.19, 0.17), ("supply", 0.115, -0.19, 0.10), ("extract", 0.115, 0.19, 0.14)]
HEX_Y = 0.56
HEX = [(0.0, HEX_Y + 0.21), (0.17, HEX_Y + 0.105), (0.17, HEX_Y - 0.105), (0.0, HEX_Y - 0.21), (-0.17, HEX_Y - 0.105), (-0.17, HEX_Y + 0.105)]
ALL = ("elevation", "front", "plan")
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def r(v, n=5):
    """🔢 Rounds a number for the document."""
    return round(v + 0.0, n)


def tx(en, de):
    """🌐 A bilingual text."""
    return {"en": en, "de": de}


BONES = {}


def bone(id_, parent, x, y, a, length, joint, title, z=None):
    """🦴 Registers a bone (rest placement relative to its parent)."""
    b = {"id": id_, "parent": parent, "title": title, "x": r(x), "y": r(y), "angleDeg": r(a, 4), "lengthM": r(length), "joint": joint}
    if z is not None:
        b["z"] = z
    BONES[id_] = b
    return b


def frame(id_):
    """🧭 World rest origin and world angle of a bone."""
    b = BONES[id_]
    if b["parent"] is None:
        return (b["x"], b["y"]), b["angleDeg"]
    (ox, oy), pa = frame(b["parent"])
    c, s = math.cos(math.radians(pa)), math.sin(math.radians(pa))
    return (ox + c * b["x"] - s * b["y"], oy + s * b["x"] + c * b["y"]), pa + b["angleDeg"]


def to_local(id_, x, y):
    """↩️ World rest point to bone-local (u, v)."""
    (ox, oy), a = frame(id_)
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    dx, dy = x - ox, y - oy
    return c * dx + s * dy, -s * dx + c * dy


def to_world(id_, u, v):
    """↪️ Bone-local (u, v) to world rest point."""
    (ox, oy), a = frame(id_)
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return ox + c * u - s * v, oy + s * u + c * v


def build_rig():
    """🦴 The rig: pallet root, the unit on its vertical lift, rail, the pulled filter and the cover on its three-bone carrier."""
    BONES.clear()
    bone("pallet", None, -0.6, 0.0, 0.0, 1.2, {"type": "fixed"}, tx("Euro pallet with the two squared bearers (stays on the ground)", "Europalette mit den zwei Kanthölzern (bleibt am Boden)"))
    bone("unit", "pallet", XB + 0.6, YT, 0.0, XF - XB, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.5}, tx("Casing with exchanger, fans, spigots and trap, travelling vertically (sling lift or wall height)", "Gehäuse mit Wärmeübertrager, Ventilatoren, Stutzen und Siphon, senkrecht verfahrbar (Gehänge oder Wandhöhe)"))
    bone("bracket", "unit", 0.0, -0.029, 0.0, 0.016, {"type": "fixed"}, tx("Wall rail taken off the old wall, hooked into the back of the casing", "Von der alten Wand abgenommene Wandschiene, in die Gehäuserückseite eingehängt"))
    bone("filter", "unit", XC - XB, FILTER_Y - YT, 0.0, 0.05, {"type": "prismatic", "axisDeg": 0, "minM": -PULL, "maxM": 0.25}, tx("Extract-air filter cartridge sliding in its slot, at rest pulled out 150 mm", "Abluft-Filterkassette in ihrem Schacht, in Ruhe 150 mm herausgezogen"), z=FILTER_Z)
    bone("cover-lift", "pallet", FOOT_X + 0.6, DECK, 0.0, 0.02, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.5}, tx("Vertical travel of the removed front cover", "Senkrechter Weg der abgenommenen Frontabdeckung"))
    bone("cover-shift", "cover-lift", 0.0, 0.0, 0.0, 0.02, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.8}, tx("Horizontal travel of the front cover to the casing front", "Waagrechter Weg der Frontabdeckung zur Gehäusefront"))
    bone("cover", "cover-shift", 0.0, 0.0, 90.0 - LEAN, COVER_H, {"type": "revolute", "minDeg": -5, "maxDeg": 15}, tx("Front cover standing on its lower edge, leaning against the back of the casing", "Frontabdeckung auf ihrer Unterkante, an die Gehäuserückseite gelehnt"))


def P(id_, bone_, kind, geo, material, tone, region, role="body", views=ALL, texture=False, sheet=False, regions=None, thermal=True, pen=None, hatch=None):
    """🧩 One physical part: geometry in the bone frame, the views that draw it and its thermal region."""
    return {"id": id_, "bone": bone_, "kind": kind, "geo": geo, "material": material, "tone": tone, "region": region, "role": role, "views": list(views), "texture": texture, "sheet": sheet, "regions": regions, "thermal": thermal, "pen": pen, "hatch": hatch or {}}


def wbox(bone_, x0, x1, y0, y1, z0, z1):
    """📦 A box given by world rest extents, expressed in an axis-parallel bone frame."""
    (ox, oy), a = frame(bone_)
    assert abs(a) < 1e-9
    zb = BONES[bone_].get("z", 0.0)
    return {"c": [(x0 + x1) / 2 - ox, (y0 + y1) / 2 - oy, (z0 + z1) / 2 - zb], "s": [x1 - x0, y1 - y0, z1 - z0]}


def lbox(u0, u1, v0, v1, w0, w1):
    """📦 A box given by bone-local extents."""
    return {"c": [(u0 + u1) / 2, (v0 + v1) / 2, (w0 + w1) / 2], "s": [u1 - u0, v1 - v0, w1 - w0]}


def wcyl(bone_, axis, cx, cy, cz, rad, a0, a1, ri=None):
    """🛢 A cylinder along a world axis ('x' or 'y') with its axial range in world coordinates, hollow with `ri`."""
    (ox, oy), a = frame(bone_)
    assert abs(a) < 1e-9
    zb = BONES[bone_].get("z", 0.0)
    off = {"x": ox, "y": oy}[axis]
    g = {"axis": axis, "c": [cx - ox, cy - oy, cz - zb], "r": rad, "a0": a0 - off, "a1": a1 - off}
    if ri is not None:
        g["ri"] = ri
    return g


def whex(bone_, x0, x1, pts):
    """⬡ A prism along world x with its section given as world (z, y) points."""
    (ox, oy), a = frame(bone_)
    assert abs(a) < 1e-9
    zb = BONES[bone_].get("z", 0.0)
    return {"u0": x0 - ox, "u1": x1 - ox, "pts": [(y - oy, z - zb) for z, y in pts]}


def world_rect(p):
    """🗺 World rest extents (x0, x1, y0, y1, z0, z1) of a part."""
    g, b = p["geo"], p["bone"]
    zb = BONES[b].get("z", 0.0)
    if p["kind"] == "box":
        cu, cv, cw = g["c"]
        su, sv, sw = g["s"]
        pts = [to_world(b, cu + du * su / 2, cv + dv * sv / 2) for du in (-1, 1) for dv in (-1, 1)]
        xs, ys = [q[0] for q in pts], [q[1] for q in pts]
        return min(xs), max(xs), min(ys), max(ys), zb + cw - sw / 2, zb + cw + sw / 2
    if p["kind"] == "cyl":
        cu, cv, cw = g["c"]
        rad = g["r"]
        if g["axis"] == "y":
            x, y0 = to_world(b, cu, g["a0"])
            _, y1 = to_world(b, cu, g["a1"])
            return x - rad, x + rad, y0, y1, zb + cw - rad, zb + cw + rad
        x0, y = to_world(b, g["a0"], cv)
        x1, _ = to_world(b, g["a1"], cv)
        return x0, x1, y - rad, y + rad, zb + cw - rad, zb + cw + rad
    if p["kind"] == "hex":
        x0, _ = to_world(b, g["u0"], 0)
        x1, _ = to_world(b, g["u1"], 0)
        ys = [to_world(b, 0, v)[1] for v, _ in g["pts"]]
        zs = [zb + w for _, w in g["pts"]]
        return x0, x1, min(ys), max(ys), min(zs), max(zs)
    if p["kind"] == "prism":
        pts = [to_world(b, u, v) for u, v in g["pts"]]
        return min(q[0] for q in pts), max(q[0] for q in pts), min(q[1] for q in pts), max(q[1] for q in pts), zb + g["w0"], zb + g["w1"]
    raise ValueError(p["kind"])


def solid_of(p):
    """🧊 The 3D solid of a part in its bone frame."""
    g = p["geo"]
    base = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": p["role"], "tone": p["tone"]}
    if p["kind"] == "box":
        s = dict(base, kind="box", size=[r(v) for v in g["s"]], transform={"translation": [r(v) for v in g["c"]]})
        if g.get("cr"):
            s["cornerRadius"] = g["cr"]
    elif p["kind"] == "cyl":
        ax = {"x": [1, 0, 0], "y": [0, 1, 0]}[g["axis"]]
        cu, cv, cw = g["c"]
        org = {"x": [0, r(cv), r(cw)], "y": [r(cu), 0, r(cw)]}[g["axis"]]
        if "ri" in g:
            prof = [[r(g["a0"]), r(g["ri"])], [r(g["a0"]), r(g["r"])], [r(g["a1"]), r(g["r"])], [r(g["a1"]), r(g["ri"])], [r(g["a0"]), r(g["ri"])]]
        else:
            prof = [[r(g["a0"]), r(g["r"])], [r(g["a1"]), r(g["r"])]]
        s = dict(base, kind="revolve", profile=prof, axis=ax, origin=org)
    elif p["kind"] == "hex":
        s = dict(base, kind="extrude", profile=[[r(v), r(w)] for v, w in g["pts"]], plane="yz")
        s["from"] = r(g["u0"])
        s["to"] = r(g["u1"])
    elif p["kind"] == "prism":
        s = dict(base, kind="extrude", profile=[[r(u), r(v)] for u, v in g["pts"]], plane="xy")
        s["from"] = r(g["w0"])
        s["to"] = r(g["w1"])
    if p["texture"]:
        s["texture"] = True
    if p["sheet"]:
        s["sheet"] = True
    return s


def rect(x0, x1, y0, y1):
    """⬛ A rect geometry."""
    return {"kind": "rect", "x": r(x0), "y": r(y0), "w": r(x1 - x0), "h": r(y1 - y0)}


def ring_path(cx, cy, ro, ri):
    """⭕ An annulus as an even-odd path."""
    def circ(rad):
        return f"M {r(cx + rad)} {r(cy)} A {rad} {rad} 0 1 0 {r(cx - rad)} {r(cy)} A {rad} {rad} 0 1 0 {r(cx + rad)} {r(cy)} Z"
    return {"kind": "path", "d": circ(ro) + " " + circ(ri)}


def shapes_of(p):
    """✏️ The 2D shapes of a part: elevation in bone-local (u, v), front in world (z, y), plan in world (x, z), all at rest."""
    out = {}
    g, b = p["geo"], p["bone"]
    x0, x1, y0, y1, z0, z1 = world_rect(p)
    fr = rect(z0, z1, y0, y1)
    pl = rect(x0, x1, z0, z1)
    if p["kind"] == "box":
        cu, cv, _ = g["c"]
        su, sv, _ = g["s"]
        el = rect(cu - su / 2, cu + su / 2, cv - sv / 2, cv + sv / 2)
    elif p["kind"] == "cyl":
        cu, cv, _ = g["c"]
        rad = g["r"]
        if g["axis"] == "y":
            el = rect(cu - rad, cu + rad, g["a0"], g["a1"])
            cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
            pl = ring_path(cx, cz, rad, g["ri"]) if "ri" in g else {"kind": "ellipse", "cx": r(cx), "cy": r(cz), "rx": r(rad), "ry": r(rad)}
        else:
            el = rect(g["a0"], g["a1"], cv - rad, cv + rad)
            fr = {"kind": "ellipse", "cx": r((z0 + z1) / 2), "cy": r((y0 + y1) / 2), "rx": r(rad), "ry": r(rad)}
    elif p["kind"] == "hex":
        vs = [v for v, _ in g["pts"]]
        el = rect(g["u0"], g["u1"], min(vs), max(vs))
        (_, oy), _ = frame(b)
        zb = BONES[b].get("z", 0.0)
        fr = {"kind": "poly", "points": [[r(w + zb), r(v + oy)] for v, w in g["pts"]], "closed": True}
    elif p["kind"] == "prism":
        el = {"kind": "poly", "points": [[r(u), r(v)] for u, v in g["pts"]], "closed": True}
    turning = b == "cover"
    for view, geo in (("elevation", el), ("front", el if turning else fr), ("plan", el if turning else pl)):
        if view not in p["views"]:
            continue
        s = {"id": p["id"], "bone": b, "role": p["role"], "z": 0, "filled": True, "tone": p["tone"], "material": p["material"]}
        if view in p["hatch"]:
            s["hatch"] = p["hatch"][view]
        if p["pen"]:
            s["penMm"] = p["pen"]
        if p["regions"]:
            s["regions"] = p["regions"]
        elif p["region"]:
            s["region"] = p["region"]
        s.update(geo)
        if turning and view != "elevation":
            s["solid"] = {"kind": "extruded", "sweep": "w", "z0": r(z0), "z1": r(z1)}
        out[view] = s
    return out


def pallet_boards(fine):
    """🪵 The Euro pallet after EN 13698-1, board by board: five deck boards, three stringer boards, nine blocks, three bottom boards."""
    out = []
    deck = [(-0.40, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.40)]
    xs = [(-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6)]
    zs = [(-0.40, -0.30), (-0.0725, 0.0725), (0.30, 0.40)]
    for i, (za, zb) in enumerate(deck):
        out.append(P(f"deck-board-{i}", "pallet", "box", wbox("pallet", -0.6, 0.6, 0.122, DECK, za, zb), "pallet-pine", 0.64 if i % 2 == 0 else 0.6, "pallet"))
    for i, (xa, xb) in enumerate(xs):
        out.append(P(f"stringer-{i}", "pallet", "box", wbox("pallet", xa, xb, 0.1, 0.122, -0.4, 0.4), "pallet-pine", 0.55, "pallet"))
    for i, (xa, xb) in enumerate(xs):
        for j, (za, zb) in enumerate(zs):
            out.append(P(f"block-{i}{j}", "pallet", "box", wbox("pallet", xa, xb, 0.022, 0.1, za, zb), "pallet-pine", 0.47 if fine else 0.5, "pallet"))
    for j, (za, zb) in enumerate(zs):
        out.append(P(f"bottom-board-{j}", "pallet", "box", wbox("pallet", -0.6, 0.6, 0.0, 0.022, za, zb), "pallet-pine", 0.57, "pallet"))
    return out


SLOT_Y0, SLOT_Y1 = FILTER_Y - 0.0235, FILTER_Y + 0.0285
SLOT_Z0, SLOT_Z1 = FILTER_Z - 0.125, FILTER_Z + 0.125
PALLET_X = [(-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6)]
PALLET_Z = [(-0.40, -0.30), (-0.0725, 0.0725), (0.30, 0.40)]
END_GRAIN = {"elevation": "end-grain"}


def parts_50():
    """🧩 1:50, smallest feature 7.5 mm: every board, panel, foam block, filter, collar, cut duct stub and fitting on its own; the fascia keeps its two filter slots."""
    o = pallet_boards(True)
    o.append(P("bearer-back", "pallet", "box", wbox("pallet", -0.25, -0.19, DECK, YB, -0.38, 0.38), "spruce", 0.72, "bearers", hatch=END_GRAIN))
    o.append(P("bearer-front", "pallet", "box", wbox("pallet", 0.16, 0.22, DECK, YB, -0.38, 0.38), "spruce", 0.72, "bearers", hatch=END_GRAIN))
    o.append(P("cover", "cover", "box", lbox(0, COVER_H, 0, COVER_T, -ZW, ZW), "painted-steel-aged", 0.84, "front-cover"))
    o.append(P("rail", "bracket", "box", wbox("bracket", XB - 0.016, XB, 1.0, 1.045, -0.30, 0.30), "galv", 0.55, "bracket"))
    for k, zc in enumerate((-0.27, 0.27)):
        o.append(P(f"spacer-{k}", "unit", "box", wbox("unit", XB - 0.016, XB, YB + 0.03, YB + 0.07, zc - 0.02, zc + 0.02), "epdm", 0.15, "casing", role="detail"))
    o.append(P("inner-body", "unit", "box", wbox("unit", XB + 0.015, 0.24, YB + 0.015, SLOT_Y0, -0.36, 0.36), "epp-foam", 0.2, "inner-body", hatch={"front": "foam"}))
    o.append(P("foam-back", "unit", "box", wbox("unit", XB + 0.015, XC - 0.345, SLOT_Y0, SLOT_Y1, -0.36, 0.36), "epp-foam", 0.2, "inner-body", views=()))
    for k, (za, zb) in enumerate(((-0.36, -SLOT_Z1), (-SLOT_Z0, SLOT_Z0), (SLOT_Z1, 0.36))):
        o.append(P(f"foam-rib-{k}", "unit", "box", wbox("unit", XC - 0.345, 0.24, SLOT_Y0, SLOT_Y1, za, zb), "epp-foam", 0.2, "inner-body", views=()))
    o.append(P("foam-lid", "unit", "box", wbox("unit", XB + 0.015, 0.24, SLOT_Y1, YT - 0.015, -0.36, 0.36), "epp-foam", 0.2, "inner-body", views=()))
    o.append(P("exchanger", "unit", "hex", whex("unit", 0.24, XF, HEX), "ps-plate", 0.93, "heat-exchanger"))
    for k, zc in enumerate((-0.265, 0.265)):
        o.append(P(f"fan-cap-{k}", "unit", "cyl", wcyl("unit", "x", 0, 0.335, zc, 0.075, 0.24, XF), "pp-black", 0.1, "inner-body", role="detail", views=("front",)))
    o.append(P("panel-back", "unit", "box", wbox("unit", XB, XB + 0.015, YB, YT, -ZW, ZW), "painted-steel-aged", 0.8, "casing"))
    o.append(P("panel-bottom", "unit", "box", wbox("unit", XB + 0.015, XF, YB, YB + 0.015, -ZW, ZW), "painted-steel-aged", 0.8, "casing"))
    o.append(P("panel-top", "unit", "box", wbox("unit", XB + 0.015, XF, YT - 0.015, YT, -ZW, ZW), "painted-steel-aged", 0.88, "casing"))
    o.append(P("panel-left", "unit", "box", wbox("unit", XB + 0.015, XF, YB + 0.015, YT - 0.015, ZW - 0.015, ZW), "painted-steel-aged", 0.86, "casing"))
    o.append(P("panel-right", "unit", "box", wbox("unit", XB + 0.015, XF, YB + 0.015, YT - 0.015, -ZW, -ZW + 0.015), "painted-steel-aged", 0.86, "casing"))
    o.append(P("fascia-lower", "unit", "box", wbox("unit", XF, XC, YS, SLOT_Y0, -ZW, ZW), "painted-steel-aged", 0.9, "casing"))
    o.append(P("fascia-upper", "unit", "box", wbox("unit", XF, XC, SLOT_Y1, YT, -ZW, ZW), "painted-steel-aged", 0.9, "casing"))
    for k, (za, zb) in enumerate(((-ZW, -SLOT_Z1), (-SLOT_Z0, SLOT_Z0), (SLOT_Z1, ZW))):
        o.append(P(f"fascia-pier-{k}", "unit", "box", wbox("unit", XF, XC, SLOT_Y0, SLOT_Y1, za, zb), "painted-steel-aged", 0.9, "casing"))
    o.append(P("filter-fixed-media", "unit", "box", wbox("unit", XC - 0.34, XC, FILTER_Y - 0.0225, FILTER_Y + 0.0225, -FILTER_Z - 0.12, -FILTER_Z + 0.12), "filter-media-dusty", 0.45, "filters", views=()))
    o.append(P("filter-fixed-cap", "unit", "box", wbox("unit", XC, XC + 0.015, FILTER_Y - 0.03, FILTER_Y + 0.03, -FILTER_Z - 0.13, -FILTER_Z + 0.13), "pp-black", 0.12, "filters", role="detail"))
    o.append(P("filter-media", "filter", "box", wbox("filter", XC + PULL - 0.34, XC + PULL, FILTER_Y - 0.0225, FILTER_Y + 0.0225, FILTER_Z - 0.12, FILTER_Z + 0.12), "filter-media-dusty", 0.45, "filters", views=("elevation", "plan")))
    o.append(P("filter-cap", "filter", "box", wbox("filter", XC + PULL, XC + PULL + 0.015, FILTER_Y - 0.03, FILTER_Y + 0.03, FILTER_Z - 0.13, FILTER_Z + 0.13), "pp-black", 0.12, "filters", role="detail"))
    o.append(P("display", "unit", "box", wbox("unit", XC, XC + 0.0005, 0.99, 1.02, -0.04, 0.04), "display-glass", 0.18, None, role="glazing", texture=True, views=("front",), thermal=False))
    o.append(P("type-plate", "unit", "box", wbox("unit", -0.2, -0.1, 0.30, 0.36, -ZW - 0.0005, -ZW), "paper-label", 0.95, None, role="texture", texture=True, views=("elevation",), thermal=False))
    for name, cx, cz, length in SPIGOTS:
        o.append(P(f"collar-{name}", "unit", "cyl", wcyl("unit", "y", cx, 0, cz, 0.079, YT, YT + 0.05, ri=0.071), "pp-black", 0.14, "spigots", views=("elevation", "front")))
        o.append(P(f"duct-stub-{name}", "unit", "cyl", wcyl("unit", "y", cx, 0, cz, 0.0815, YT + 0.02, YT + 0.02 + length, ri=0.0795), "galv-duct", 0.66, "spigots"))
    o.append(P("trap", "unit", "cyl", wcyl("unit", "y", 0.10, 0, 0.15, 0.02, YB - 0.05, YB), "pp-white", 0.9, "condensate-trap", views=("elevation", "front")))
    o.append(P("drain-hose", "unit", "cyl", wcyl("unit", "y", 0.10, 0, 0.15, 0.0125, YB - 0.074, YB - 0.05), "pe-hose", 0.7, "condensate-trap", role="detail", views=("elevation", "front")))
    return o


def parts_100():
    """🧩 1:100, smallest feature 15 mm: pallet construction kept, casing as five 16 mm shells, fascia with its two slots, filters as cartridges, collar and stub as one pipe, trap with hose as one piece."""
    o = pallet_boards(False)
    o.append(P("bearer-back", "pallet", "box", wbox("pallet", -0.25, -0.19, DECK, YB, -0.38, 0.38), "spruce", 0.72, "bearers", hatch=END_GRAIN))
    o.append(P("bearer-front", "pallet", "box", wbox("pallet", 0.16, 0.22, DECK, YB, -0.38, 0.38), "spruce", 0.72, "bearers", hatch=END_GRAIN))
    o.append(P("cover", "cover", "box", lbox(0, COVER_H, 0, COVER_T, -ZW, ZW), "painted-steel-aged", 0.84, "front-cover"))
    o.append(P("rail", "bracket", "box", wbox("bracket", XB - 0.016, XB, 1.0, 1.045, -0.30, 0.30), "galv", 0.55, "bracket"))
    o.append(P("spacers", "unit", "box", wbox("unit", XB - 0.016, XB, YB + 0.03, YB + 0.07, -0.29, 0.29), "epdm", 0.15, "casing"))
    o.append(P("inner-body", "unit", "box", wbox("unit", XB + 0.016, 0.234, YB + 0.016, FILTER_Y - 0.03, -0.359, 0.359), "epp-foam", 0.2, "inner-body"))
    o.append(P("foam-lid", "unit", "box", wbox("unit", XB + 0.016, 0.234, FILTER_Y + 0.03, YT - 0.016, -0.359, 0.359), "epp-foam", 0.2, "inner-body", views=()))
    o.append(P("foam-back", "unit", "box", wbox("unit", XB + 0.016, XC - 0.36, FILTER_Y - 0.03, FILTER_Y + 0.03, -0.359, 0.359), "epp-foam", 0.2, "inner-body", views=()))
    o.append(P("exchanger", "unit", "hex", whex("unit", 0.234, XF, HEX), "ps-plate", 0.93, "heat-exchanger"))
    for k, zc in enumerate((-0.265, 0.265)):
        o.append(P(f"fan-cap-{k}", "unit", "cyl", wcyl("unit", "x", 0, 0.335, zc, 0.075, 0.234, XF), "pp-black", 0.1, "inner-body", role="detail", views=("front",)))
    o.append(P("shell-back", "unit", "box", wbox("unit", XB, XB + 0.016, YB, YT, -ZW, ZW), "painted-steel-aged", 0.8, "casing"))
    o.append(P("shell-bottom", "unit", "box", wbox("unit", XB + 0.016, XF, YB, YB + 0.016, -ZW, ZW), "painted-steel-aged", 0.8, "casing"))
    o.append(P("shell-top", "unit", "box", wbox("unit", XB + 0.016, XF, YT - 0.016, YT, -ZW, ZW), "painted-steel-aged", 0.88, "casing"))
    o.append(P("shell-left", "unit", "box", wbox("unit", XB + 0.016, XF, YB + 0.016, YT - 0.016, ZW - 0.016, ZW), "painted-steel-aged", 0.86, "casing"))
    o.append(P("shell-right", "unit", "box", wbox("unit", XB + 0.016, XF, YB + 0.016, YT - 0.016, -ZW, -ZW + 0.016), "painted-steel-aged", 0.86, "casing"))
    o.append(P("fascia-lower", "unit", "box", wbox("unit", XF, XC, YS, FILTER_Y - 0.03, -ZW, ZW), "painted-steel-aged", 0.9, "casing"))
    o.append(P("fascia-upper", "unit", "box", wbox("unit", XF, XC, FILTER_Y + 0.03, YT, -ZW, ZW), "painted-steel-aged", 0.9, "casing"))
    for k, (za, zb) in enumerate(((-ZW, -0.32), (-0.06, 0.06), (0.32, ZW))):
        o.append(P(f"fascia-pier-{k}", "unit", "box", wbox("unit", XF, XC, FILTER_Y - 0.03, FILTER_Y + 0.03, za, zb), "painted-steel-aged", 0.9, "casing"))
    o.append(P("filter-fixed", "unit", "box", wbox("unit", XC - 0.34, XC + 0.015, FILTER_Y - 0.03, FILTER_Y + 0.03, -0.32, -0.06), "filter-media-dusty", 0.3, "filters"))
    o.append(P("filter", "filter", "box", wbox("filter", XC + PULL - 0.34, XC + PULL, FILTER_Y - 0.03, FILTER_Y + 0.03, 0.06, 0.32), "filter-media-dusty", 0.42, "filters", views=("elevation", "plan")))
    o.append(P("filter-cap", "filter", "box", wbox("filter", XC + PULL, XC + PULL + 0.015, FILTER_Y - 0.03, FILTER_Y + 0.03, 0.06, 0.32), "pp-black", 0.12, "filters"))
    for name, cx, cz, length in SPIGOTS:
        o.append(P(f"spigot-{name}", "unit", "cyl", wcyl("unit", "y", cx, 0, cz, 0.0815, YT, YT + 0.02 + length, ri=0.065), "galv-duct", 0.66, "spigots"))
    o.append(P("trap", "unit", "cyl", wcyl("unit", "y", 0.10, 0, 0.15, 0.02, YB - 0.074, YB), "pp-white", 0.9, "condensate-trap", views=("elevation", "front")))
    return o


def parts_200():
    """🧩 1:200, smallest feature 30 mm: pallet as deck plate on nine blocks and three skids, casing as one mass with the open front as a recessed plate that carries the exchanger prism, the pulled filter as one bar reaching into the mass, both filter caps widened to 30 mm."""
    o = []
    o.append(P("deck", "pallet", "box", wbox("pallet", -0.6, 0.6, 0.114, DECK, -0.4, 0.4), "pallet-pine", 0.62, "pallet"))
    for i, (xa, xb) in enumerate(PALLET_X):
        for j, (za, zb) in enumerate(PALLET_Z):
            o.append(P(f"block-{i}{j}", "pallet", "box", wbox("pallet", xa, xb, 0.03, 0.114, za, zb), "pallet-pine", 0.5, "pallet"))
    for j, (za, zb) in enumerate(PALLET_Z):
        o.append(P(f"skid-{j}", "pallet", "box", wbox("pallet", -0.6, 0.6, 0.0, 0.03, za, zb), "pallet-pine", 0.57, "pallet"))
    o.append(P("bearer-back", "pallet", "box", wbox("pallet", -0.25, -0.19, DECK, YB, -0.36, 0.36), "spruce", 0.72, "bearers"))
    o.append(P("bearer-front", "pallet", "box", wbox("pallet", 0.16, 0.22, DECK, YB, -0.36, 0.36), "spruce", 0.72, "bearers"))
    o.append(P("cover", "cover", "box", lbox(0, COVER_H, 0, 0.03, -ZW, ZW), "painted-steel-aged", 0.84, "front-cover"))
    o.append(P("rail", "bracket", "box", wbox("bracket", XB - 0.03, XB, 1.0, 1.045, -0.30, 0.30), "galv", 0.55, "bracket"))
    o.append(P("casing", "unit", "box", wbox("unit", XB, 0.19, YB, YT, -ZW, ZW), "painted-steel-aged", 0.86, "casing"))
    o.append(P("open-front", "unit", "box", wbox("unit", 0.19, 0.22, YB + 0.03, YS, -0.345, 0.345), "epp-foam", 0.2, "inner-body"))
    o.append(P("exchanger", "unit", "hex", whex("unit", 0.22, XF, HEX), "ps-plate", 0.93, "heat-exchanger"))
    o.append(P("front-rim", "unit", "box", wbox("unit", 0.19, XF, YB, YB + 0.03, -ZW, ZW), "painted-steel-aged", 0.82, "casing"))
    for k, (za, zb) in enumerate(((-ZW, -0.345), (0.345, ZW))):
        o.append(P(f"front-cheek-{k}", "unit", "box", wbox("unit", 0.19, XF, YB + 0.03, YS, za, zb), "painted-steel-aged", 0.86, "casing"))
    o.append(P("fascia", "unit", "box", wbox("unit", 0.19, XC, YS, YT, -ZW, ZW), "painted-steel-aged", 0.9, "casing"))
    o.append(P("filter-fixed-cap", "unit", "box", wbox("unit", XC, XC + 0.03, FILTER_Y - 0.03, FILTER_Y + 0.03, -0.32, -0.06), "pp-black", 0.12, "filters"))
    o.append(P("filter", "filter", "box", wbox("filter", XC - 0.19, XC + PULL, FILTER_Y - 0.03, FILTER_Y + 0.03, 0.06, 0.32), "filter-media-dusty", 0.42, "filters"))
    o.append(P("filter-cap", "filter", "box", wbox("filter", XC + PULL, XC + PULL + 0.03, FILTER_Y - 0.03, FILTER_Y + 0.03, 0.06, 0.32), "pp-black", 0.12, "filters"))
    for name, cx, cz, length in SPIGOTS:
        o.append(P(f"spigot-{name}", "unit", "cyl", wcyl("unit", "y", cx, 0, cz, 0.08, YT, YT + 0.02 + length, ri=0.05), "galv-duct", 0.66, "spigots"))
    o.append(P("trap", "unit", "cyl", wcyl("unit", "y", 0.10, 0, 0.15, 0.02, YB - 0.074, YB), "pp-white", 0.9, "condensate-trap", views=("elevation", "front")))
    return o


def parts_500():
    """🧩 1:500, smallest feature 75 mm: pallet and bearers as one stepped block, the unit as one mass with four ducts, the pulled filter as a widened bar and the widened cover."""
    o = []
    step = [(0.0, 0.0), (1.2, 0.0), (1.2, DECK), (0.82, DECK), (0.82, YB), (0.35, YB), (0.35, DECK), (0.0, DECK)]
    o.append(P("pallet-block", "pallet", "prism", {"pts": step, "w0": -0.4, "w1": 0.4}, "pallet-pine", 0.6, "pallet", regions=["pallet", "bearers"]))
    o.append(P("cover", "cover", "box", lbox(0, COVER_H, 0, 0.075, -ZW, ZW), "painted-steel-aged", 0.84, "front-cover"))
    o.append(P("unit-mass", "unit", "box", wbox("unit", XB, XC, YB, YT, -ZW, ZW), "painted-steel-aged", 0.86, "casing", regions=["casing", "inner-body", "heat-exchanger", "condensate-trap", "bracket"]))
    o.append(P("filter", "filter", "box", wbox("filter", XC - 0.19, XC + PULL, FILTER_Y - 0.0375, FILTER_Y + 0.0375, 0.06, 0.32), "filter-media-dusty", 0.42, "filters"))
    for name, cx, cz, length in SPIGOTS:
        o.append(P(f"duct-{name}", "unit", "cyl", wcyl("unit", "y", cx, 0, cz, 0.08, YT, YT + 0.19), "galv-duct", 0.66, "spigots"))
    return o


PARTS_OF = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}

HATCHES = {
    50: [
        {"id": "end-grain", "title": tx("Sawn end grain of the softwood timbers", "Gesägtes Hirnholz der Nadelhölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
        {"id": "foam", "title": tx("Bead structure of the expanded polypropylene body", "Perlstruktur des Körpers aus expandiertem Polypropylen"), "pattern": "dots", "angleDeg": 60, "spacingMm": 0.6, "penMm": 0.1},
    ],
    100: [{"id": "end-grain", "title": tx("Sawn end grain of the two bearers", "Gesägtes Hirnholz der zwei Kanthölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}],
    200: [],
    500: [],
}


def stroke(view, id_, bone_, region, pts, on, tone=0.35):
    """〰 One open texture stroke lying on the part `on`, painted directly above it."""
    return view, {"id": id_, "bone": bone_, "role": "texture", "z": on, "filled": False, "tone": tone, "region": region, "kind": "poly", "points": [[r(a), r(b)] for a, b in pts], "closed": False}


def fan_rim(k, zc):
    """🌀 The rim of a round fan cover in the front view, drawn by hand because cover and foam share one region and the line drawing joins their outlines."""
    turn = [math.radians(10 * i) for i in range(36)]
    view, s = stroke("front", f"fan-rim-{k}", "unit", "inner-body", [(zc + 0.075 * math.cos(q), 0.335 + 0.075 * math.sin(q)) for q in turn], f"fan-cap-{k}", 0.6)
    return view, dict(s, closed=True)


def side(bone_, pts):
    """↩️ World rest points as side-elevation points of a bone."""
    return [to_local(bone_, x, y) for x, y in pts]


def strokes(scale):
    """〰 The inner line work of the three views, drawn by hand per view: exchanger plates, air channels, fan hubs, filter pleats and grips, spiral seams of the sawn ducts, panel hems, nail rows, the pallet stamp, the limescale run, scratches and scuffs."""
    out = []
    if scale == 50:
        for k in range(-5, 6):
            y = HEX_Y + k * 0.035
            half = 0.17 if abs(y - HEX_Y) <= 0.105 else 0.17 * (0.21 - abs(y - HEX_Y)) / 0.105
            out.append(stroke("front", f"plate-line-{k + 5}", "unit", "heat-exchanger", [(-half + 0.008, y), (half - 0.008, y)], "exchanger", 0.6))
        for k, (sz, sy) in enumerate(((-1, 1), (1, 1), (-1, -1), (1, -1))):
            out.append(stroke("front", f"channel-{k}", "unit", "inner-body", [(sz * 0.17, HEX_Y + sy * 0.105), (sz * 0.25, HEX_Y + sy * 0.2), (sz * 0.25, HEX_Y + sy * 0.3) if sy > 0 else (sz * 0.265, HEX_Y + sy * 0.15)], "inner-body", 0.55))
        for k, zc in enumerate((-0.265, 0.265)):
            out.append(fan_rim(k, zc))
            out.append(stroke("front", f"fan-hub-{k}-a", "unit", "inner-body", [(zc - 0.03, 0.335), (zc + 0.03, 0.335)], f"fan-cap-{k}", 0.6))
            out.append(stroke("front", f"fan-hub-{k}-b", "unit", "inner-body", [(zc, 0.305), (zc, 0.365)], f"fan-cap-{k}", 0.6))
        out.append(stroke("front", "limescale-run", "unit", "inner-body", [(0.15, YB + 0.02), (0.16, YB + 0.06), (0.152, YB + 0.11), (0.158, YB + 0.15)], "inner-body", 0.8))
        out.append(stroke("elevation", "pallet-stamp", "pallet", "pallet", [(0.56, 0.04), (0.64, 0.04), (0.64, 0.085), (0.56, 0.085), (0.56, 0.04)], "block-10", 0.3))
        out.append(stroke("front", "cover-scuff-a", "cover", "front-cover", [(-0.30, 0.42), (-0.22, 0.45), (-0.16, 0.445)], "cover", 0.5))
        out.append(stroke("front", "cover-scuff-b", "cover", "front-cover", [(0.12, 0.26), (0.2, 0.3)], "cover", 0.5))
        out.append(stroke("front", "cover-grip", "cover", "front-cover", [(-0.1, DECK + 0.03), (0.1, DECK + 0.03)], "cover", 0.4))
        for k in range(7):
            xw = XC + 0.012 + k * 0.021
            out.append(stroke("elevation", f"pleat-side-{k}", "filter", "filters", side("filter", [(xw, FILTER_Y - 0.0225), (xw, FILTER_Y + 0.0225)]), "filter-media", 0.3))
            out.append(stroke("plan", f"pleat-top-{k}", "filter", "filters", [(xw, FILTER_Z - 0.12), (xw, FILTER_Z + 0.12)], "filter-media", 0.3))
        for name, cx, cz, length in SPIGOTS:
            for k in range(int(length / 0.045)):
                ya = YT + 0.055 + k * 0.045
                yb = min(ya + 0.03, YT + 0.02 + length)
                out.append(stroke("elevation", f"seam-side-{name}-{k}", "unit", "spigots", side("unit", [(cx - 0.0815, ya), (cx + 0.0815, yb)]), f"duct-stub-{name}", 0.4))
                out.append(stroke("front", f"seam-front-{name}-{k}", "unit", "spigots", [(cz - 0.0815, yb), (cz + 0.0815, ya)], f"duct-stub-{name}", 0.4))
        out.append(stroke("elevation", "hem-back", "unit", "casing", side("unit", [(XB + 0.04, YB + 0.03), (XB + 0.04, YT - 0.03)]), "panel-right", 0.45))
        out.append(stroke("elevation", "hem-front", "unit", "casing", side("unit", [(XF - 0.025, YB + 0.03), (XF - 0.025, YT - 0.03)]), "panel-right", 0.45))
        out.append(stroke("elevation", "side-scratch", "unit", "casing", side("unit", [(-0.13, 0.72), (-0.09, 0.78), (0.0, 0.86)]), "panel-right", 0.5))
        out.append(stroke("elevation", "handling-scuff", "unit", "casing", side("unit", [(0.05, 0.3), (0.12, 0.31), (0.17, 0.33)]), "panel-right", 0.5))
        out.append(stroke("elevation", "plate-ghost", "unit", "casing", side("unit", [(-0.2, 0.3), (-0.2, 0.27), (-0.1, 0.27), (-0.1, 0.3)]), "panel-right", 0.6))
        for k, zc in enumerate((-ZW + 0.03, ZW - 0.03)):
            out.append(stroke("plan", f"top-hem-{k}", "unit", "casing", [(XB + 0.03, zc), (XF - 0.01, zc)], "panel-top", 0.45))
        out.append(stroke("plan", "dust-edge", "unit", "casing", [(XB + 0.03, -0.3), (XB + 0.045, -0.1), (XB + 0.035, 0.12), (XB + 0.05, 0.3)], "panel-top", 0.6))
        for i, zc in enumerate((-0.3275, -0.16375, 0.0, 0.16375, 0.3275)):
            for k, xc in enumerate((-0.5275, 0.5275)):
                out.append(stroke("plan", f"nails-{i}-{k}", "pallet", "pallet", [(xc, zc - 0.035), (xc, zc + 0.035)], f"deck-board-{i}", 0.3))
    if scale == 100:
        for k in (-3, 0, 3):
            y = HEX_Y + k * 0.035
            out.append(stroke("front", f"plate-line-{k + 3}", "unit", "heat-exchanger", [(-0.15, y), (0.15, y)], "exchanger", 0.6))
        for k, zc in enumerate((-0.265, 0.265)):
            out.append(fan_rim(k, zc))
        for k, sz in enumerate((-1, 1)):
            out.append(stroke("front", f"channel-{k}", "unit", "inner-body", [(sz * 0.17, HEX_Y + 0.105), (sz * 0.25, HEX_Y + 0.2), (sz * 0.25, HEX_Y + 0.3)], "inner-body", 0.55))
        out.append(stroke("elevation", "hem-front", "unit", "casing", side("unit", [(XF - 0.03, YB + 0.04), (XF - 0.03, YT - 0.04)]), "shell-right", 0.45))
        for k in range(3):
            xw = XC + 0.03 + k * 0.045
            out.append(stroke("plan", f"pleat-top-{k}", "filter", "filters", [(xw, 0.08), (xw, 0.30)], "filter", 0.3))
    return out


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(scale, parts):
    """🗺 The authored 2D representation of a scale, every filled shape the twin of one solid."""
    geo = {"elevation": [], "front": [], "plan": []}
    near = {"elevation": lambda p, q: -q[4], "front": lambda p, q: q[1] if p["bone"] == "cover" else (q[0] + q[1]) / 2, "plan": lambda p, q: q[3]}
    zs = {v: {} for v in geo}
    for view in geo:
        drawn = [p for p in parts if view in p["views"]]
        order = sorted(range(len(drawn)), key=lambda i: (round(near[view](drawn[i], world_rect(drawn[i])), 4), drawn[i]["bone"] == "cover", i))
        for rank, i in enumerate(order):
            zs[view][drawn[i]["id"]] = 10 * (rank + 1)
    for p in parts:
        for view, s in shapes_of(p).items():
            s["z"] = zs[view][p["id"]]
            geo[view].append(s)
    count = {}
    for view, s in strokes(scale):
        host = (view, s["z"])
        count[host] = count.get(host, 0) + 1
        s["z"] = zs[view][s["z"]] + min(count[host], 9)
        geo[view].append(s)
    for view in geo:
        geo[view].sort(key=lambda q: q["z"])
    lo, hi = RANGE[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": HATCHES[scale], "geometry": geo, "decisions": REP_DECISIONS[scale]}


def area_of(p):
    """📐 Total surface of one part (m²)."""
    g = p["geo"]
    if p["kind"] == "box":
        a, b, c = g["s"]
        return 2 * (a * b + b * c + c * a)
    if p["kind"] == "cyl":
        length = g["a1"] - g["a0"]
        if "ri" in g:
            return 2 * math.pi * (g["r"] + g["ri"]) * length + 2 * math.pi * (g["r"] ** 2 - g["ri"] ** 2)
        return 2 * math.pi * g["r"] * length + 2 * math.pi * g["r"] ** 2
    if p["kind"] == "hex":
        pts = g["pts"]
        n = len(pts)
        a = abs(sum(pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1] for i in range(n))) / 2
        per = sum(math.dist(pts[i], pts[(i + 1) % n]) for i in range(n))
        return 2 * a + per * (g["u1"] - g["u0"])
    if p["kind"] == "prism":
        pts = g["pts"]
        n = len(pts)
        a = abs(sum(pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1] for i in range(n))) / 2
        per = sum(math.dist(pts[i], pts[(i + 1) % n]) for i in range(n))
        return 2 * a + per * (g["w1"] - g["w0"])
    return 0.0


def contact_area(p, q):
    """🤝 Face contact between two axis-parallel boxes of one region."""
    if p["kind"] != "box" or q["kind"] != "box":
        return 0.0
    if abs(frame(p["bone"])[1]) > 1e-9 or abs(frame(q["bone"])[1]) > 1e-9:
        return 0.0
    A, B = world_rect(p), world_rect(q)
    tot = 0.0
    for ax in range(3):
        lo, hi = 2 * ax, 2 * ax + 1
        if abs(A[hi] - B[lo]) < 1e-9 or abs(B[hi] - A[lo]) < 1e-9:
            o = 1.0
            for bx in range(3):
                if bx != ax:
                    o *= max(0.0, min(A[2 * bx + 1], B[2 * bx + 1]) - max(A[2 * bx], B[2 * bx]))
            tot += o
    return tot


def region_areas(parts):
    """🌡 Outer area per region of a part list: part surfaces minus both faces of every contact inside the region."""
    out = {}
    th = [p for p in parts if p["thermal"] and p["region"]]
    for p in th:
        out[p["region"]] = out.get(p["region"], 0.0) + area_of(p)
    for i, p in enumerate(th):
        for q in th[i + 1:]:
            if p["region"] == q["region"]:
                out[p["region"]] -= 2 * contact_area(p, q)
    return out


FANS = [("supply", -0.265), ("extract", 0.265)]
FAN_R, FAN_X0, FAN_X1, FAN_Y = 0.085, 0.06, 0.20, 0.335

LAYER = {
    "casing": ("sheet", "Powder-coated steel sheet 0.8 mm", "Pulverbeschichtetes Stahlblech 0,8 mm", "metal", "painted-steel-aged", 0.0008, 1.6e-05, 2900),
    "front-cover": ("sheet", "Powder-coated steel sheet 0.8 mm on 19 mm foam", "Pulverbeschichtetes Stahlblech 0,8 mm auf 19 mm Schaum", "metal", "painted-steel-aged", 0.0008, 1.6e-05, 3900),
    "inner-body": ("foam", "Expanded polypropylene 25 mm", "Expandiertes Polypropylen 25 mm", "insulation", "epp-foam", 0.025, 0.64, 2400),
    "heat-exchanger": ("plate", "Polystyrene plate 0.2 mm", "Polystyrolplatte 0,2 mm", "polymer", "ps-plate", 0.0002, 0.0013, 270),
    "filters": ("media", "Synthetic filter fleece 20 mm, dust-laden", "Synthetisches Filtervlies 20 mm, staubbeladen", "insulation", "filter-media-dusty", 0.02, 0.5, 2000),
    "spigots": ("wall", "Galvanised duct wall 0.5 mm", "Verzinkte Rohrwand 0,5 mm", "metal", "galv-duct", 0.0005, 1e-05, 1800),
    "condensate-trap": ("body", "Polypropylene wall 2 mm", "Polypropylenwand 2 mm", "polymer", "pp-white", 0.002, 0.0091, 3400),
    "bracket": ("rail", "Galvanised steel 2 mm", "Verzinkter Stahl 2 mm", "metal", "galv", 0.002, 4e-05, 7200),
    "pallet": ("boards", "Pallet timber 22 mm", "Palettenholz 22 mm", "timber", "pallet-pine", 0.022, 0.169, 19360),
    "bearers": ("timber", "Spruce bearer 60 mm", "Fichten-Kantholz 60 mm", "timber", "spruce", 0.06, 0.5, 43200),
    "fans": ("housing", "Polypropylene fan housing 3 mm", "Polypropylen-Ventilatorgehäuse 3 mm", "polymer", "pp-black", 0.003, 0.0136, 5100),
}
REGION_IDS = list(LAYER.keys())


def cyl_solid(id_, bone_, axis, cx, cy, cz, rad, a0, a1, material, tone, extra):
    """🛢 A plain revolve solid from world numbers."""
    g = wcyl(bone_, axis, cx, cy, cz, rad, a0, a1)
    p = P(id_, bone_, "cyl", g, material, tone, None)
    s = solid_of(p)
    s.update(extra)
    return s


def box_solid(id_, bone_, ext, material, tone, extra, sheet=False):
    """📦 A plain box solid from world extents."""
    p = P(id_, bone_, "box", wbox(bone_, *ext), material, tone, None, sheet=sheet)
    s = solid_of(p)
    s.update(extra)
    return s


def thermal_list(scale, parts):
    """🌡 The thermal list of a scale: the body parts of every region by reference, patches for merged regions, the hidden fans and the two air outlets."""
    f = FEATURE[scale]
    out = []
    have = set()
    for p in parts:
        if p["thermal"] and p["region"]:
            out.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"], "layer": LAYER[p["region"]][0]})
            have.add(p["region"])
    patches = {
        "inner-body": ("unit", (XB + 0.03, 0.19, YB + 0.03, YT - 0.03, -0.345, 0.345), "epp-foam"),
        "heat-exchanger": ("unit", (XC - f - 0.001, XC - 0.001, HEX_Y - 0.15, HEX_Y + 0.15, -0.15, 0.15), "ps-plate"),
        "condensate-trap": ("unit", (0.0625, 0.1375, YB + 0.001, YB + 0.076, 0.1125, 0.1875), "pp-white"),
        "bracket": ("bracket", (XB + 0.001, XB + 0.076, 0.97, 1.045, -0.30, 0.30), "galv"),
        "filters": ("unit", (XC - 0.2, XC - 0.001, FILTER_Y - 0.0375, FILTER_Y + 0.0375, -FILTER_Z - 0.13, -FILTER_Z + 0.13), "filter-media-dusty"),
    }
    if scale == 500:
        patches["bearers"] = ("pallet", (-0.25, -0.175, DECK + 0.001, DECK + 0.076, -0.36, 0.36), "spruce")
    if scale == 200:
        patches = {}
    for reg, (b, ext, mat) in patches.items():
        if reg not in have:
            out.append(box_solid(f"th-{reg}-patch", b, ext, mat, 0.5, {"region": reg, "layer": LAYER[reg][0]}))
            have.add(reg)
    for name, zc in FANS:
        out.append(cyl_solid(f"th-fan-{name}", "unit", "x", 0, FAN_Y, zc, FAN_R, FAN_X0, FAN_X1, "pp-black", 0.4, {"region": "fans", "layer": "housing"}))
    h = {50: 0.008, 100: 0.015, 200: 0.03, 500: 0.075}[scale]
    for eid, name in (("supply-air", "supply"), ("exhaust-air", "exhaust")):
        _, cx, cz, length = [s for s in SPIGOTS if s[0] == name][0]
        top = YT + 0.19 if scale == 500 else YT + 0.02 + length
        out.append(cyl_solid(f"th-{eid}", "unit", "y", cx, 0, cz, 0.06, top - h, top, "galv-duct", 0.5, {"role": "detail", "region": "spigots", "tags": [eid]}))
    return out


CONTACTS = [("pallet-contact-back-right", 0.0725, -0.35), ("pallet-contact-back-left", 0.0725, 0.35), ("pallet-contact-front-right", 1.1275, -0.35), ("pallet-contact-front-left", 1.1275, 0.35)]
PALLET_CONTACTS = [c[0] for c in CONTACTS]
UNIT_KG, RAIL_KG, COVER_KG = 41.6, 0.6, 3.8


def masses():
    """⚖️ Bone masses: pallet timber from volume times density, the unit from the data-sheet class, rail and cover from sheet area."""
    pal = [p for p in parts_50() if p["bone"] == "pallet"]
    m = mx = my = 0.0
    for p in pal:
        x0, x1, y0, y1, z0, z1 = world_rect(p)
        mm = (x1 - x0) * (y1 - y0) * (z1 - z0) * {"pallet-pine": 550.0, "spruce": 450.0}[p["material"]]
        m += mm
        mx += mm * ((x0 + x1) / 2 + 0.6)
        my += mm * (y0 + y1) / 2
    ucx, ucy = to_local("unit", -0.02, 0.63)
    return {
        "pallet": (m, mx / m, my / m, "point"),
        "unit": (UNIT_KG, ucx, ucy, "point"),
        "bracket": (RAIL_KG, -0.008, -0.0065, "point"),
        "cover": (COVER_KG, COVER_H / 2, COVER_T / 2, "uniform"),
    }


def marker(id_, bone_, u, v, w, f, mat, extra):
    """🧊 A feature-sized cube marker for joints."""
    s = {"id": id_, "bone": bone_, "material": mat, "role": "body", "tone": 0.4, "kind": "box", "size": [f, f, f], "transform": {"translation": [r(u), r(v), r(w)]}}
    s.update(extra)
    return s


def structure_list(scale, parts):
    """🏗 The structural list of a scale: pallet timbers, chassis sheets, rail and cover as members, joints, supports and masses."""
    f = FEATURE[scale]
    out = []
    ids = {p["id"] for p in parts}
    for p in parts:
        if p["bone"] == "pallet":
            out.append({"id": f"member-{p['id']}", "of": p["id"], "member": "pallet", "part": "member"})
        if p["bone"] == "cover":
            out.append({"id": "member-cover", "of": p["id"], "member": "cover", "part": "member"})
    if "rail" in ids:
        out.append({"id": "member-rail", "of": "rail", "member": "bracket", "part": "member"})
    else:
        out.append(box_solid("member-rail", "bracket", (XB + 0.001, XB + 0.076, 0.97, 1.045, -0.30, 0.30), "galv", 0.55, {"member": "bracket", "part": "member"}))
    out.append(box_solid("member-chassis-back", "unit", (XB, XB + 0.001, YB, YT, -0.36, 0.36), "galv", 0.7, {"member": "unit", "part": "member"}, sheet=True))
    out.append(box_solid("member-chassis-bottom", "unit", (XB, XF - 0.01, YB, YB + 0.001, -0.36, 0.36), "galv", 0.7, {"member": "unit", "part": "member"}, sheet=True))
    if scale == 50:
        for k, zc in enumerate((-0.36, 0.359)):
            out.append(box_solid(f"member-chassis-side-{k}", "unit", (XB, XF - 0.01, YB, YT, zc, zc + 0.001), "galv", 0.7, {"member": "unit", "part": "member"}, sheet=True))
    out.append(marker("joint-unit", "unit", f / 2, -f / 2, 0.0, f, "galv", {"member": "unit", "part": "joint"}))
    out.append(marker("joint-cover", "cover", f / 2, f / 2 if scale >= 200 else COVER_T / 2, 0.0, f, "painted-steel-aged", {"member": "cover", "part": "joint"}))
    for aid, u, w in CONTACTS:
        out.append({"id": f"support-{aid}", "bone": "pallet", "material": "pallet-pine", "role": "body", "tone": 0.3, "kind": "box", "size": [0.1, f, 0.1], "transform": {"translation": [r(u), r(f / 2), r(w)]}, "member": "pallet", "part": "support", "anchor": aid})
    for b, (kg, cx, cy, _) in masses().items():
        out.append({"id": f"mass-{b}", "bone": b, "material": "galv", "role": "detail", "tone": 0.5, "kind": "ellipsoid", "radii": [f / 2] * 3, "transform": {"translation": [r(cx), r(cy), 0.0]}, "member": b, "part": "mass"})
    return out


MATERIALS = [
    ("painted-steel-aged", "Yellowed white powder-coated steel sheet with scuffs", "Vergilbtes weiß pulverbeschichtetes Stahlblech mit Schrammen", 0.9, 0.38, 7850, 50, 460, 210e9, 235e6, "authored-estimate", "incropera-2018"),
    ("epp-foam", "Anthracite expanded polypropylene inner body", "Anthrazitfarbener Innenkörper aus expandiertem Polypropylen", 0.92, 0.9, 45, 0.039, 1900, None, None, "literature", "iso-10456-2007"),
    ("ps-plate", "White polystyrene plates of the counterflow exchanger, greyed at the inlet faces", "Weiße Polystyrolplatten des Gegenstromübertragers, an den Eintrittsflächen vergraut", 0.9, 0.35, 1050, 0.16, 1300, None, None, "literature", "iso-10456-2007"),
    ("filter-media-dusty", "Synthetic filter fleece, grey with dust", "Synthetisches Filtervlies, grau vom Staub", 0.94, 0.75, 100, 0.04, 1000, None, None, "authored-estimate", "en-iso-16890-1"),
    ("pp-black", "Black polypropylene spigot collars, fan covers and filter caps", "Schwarze Polypropylen-Stutzenkragen, Ventilatordeckel und Filterkappen", 0.94, 0.92, 905, 0.22, 1900, None, None, "literature", "iso-10456-2007"),
    ("pp-white", "White polypropylene condensate trap", "Weißer Polypropylen-Kondensatsiphon", 0.92, 0.4, 905, 0.22, 1900, None, None, "literature", "iso-10456-2007"),
    ("pe-hose", "Cut PE condensate hose", "Abgeschnittener PE-Kondensatschlauch", 0.92, 0.5, 950, 0.4, 2000, None, None, "literature", "iso-10456-2007"),
    ("galv-duct", "Dull galvanised spiral duct, sawn off", "Mattes verzinktes Wickelfalzrohr, abgesägt", 0.28, 0.6, 7850, 50, 460, None, None, "literature", "incropera-2018"),
    ("galv", "Galvanised steel wall rail and chassis sheet", "Verzinkte Stahl-Wandschiene und Chassisblech", 0.28, 0.6, 7850, 50, 460, 210e9, 235e6, "literature", "incropera-2018"),
    ("epdm", "Black EPDM wall spacers", "Schwarze EPDM-Wandabstandshalter", 0.92, 0.9, 1150, 0.25, 2000, None, None, "literature", "iso-10456-2007"),
    ("display-glass", "Display window", "Displayfenster", 0.9, 0.1, 2500, 1.0, 840, None, None, "literature", "iso-10456-2007"),
    ("paper-label", "Faded type plate without legible text", "Verblichenes Typenschild ohne lesbaren Text", 0.9, 0.3, 800, 0.1, 1300, None, None, "authored-estimate", "incropera-2018"),
    ("pallet-pine", "Weathered grey pine and spruce of a used Euro pallet", "Vergrautes Kiefern- und Fichtenholz einer gebrauchten Europalette", 0.9, 0.65, 550, 0.13, 1600, 11e9, 24e6, "literature", "en-13698-1"),
    ("spruce", "Sawn spruce squared bearer", "Gesägtes Fichten-Kantholz", 0.9, 0.55, 450, 0.12, 1600, 11e9, 24e6, "literature", "en-338-2016"),
]

REFERENCES = [
    ("en-13141-7", "EN 13141-7:2021 Ventilation for buildings - Performance testing of components/products for residential ventilation - Part 7: Performance testing of ducted mechanical supply and exhaust ventilation units (including heat recovery): air volume flow, temperature ratio, electrical power input, casing leakage and sound."),
    ("en-308-1997", "EN 308:1997 Heat exchangers - Test procedures for establishing performance of air to air and flue gases heat recovery devices (temperature ratio of plate heat exchangers)."),
    ("mvhr-class-data", "Typical data of wall-hung residential heat recovery units of the 250 to 350 m3/h class with counterflow plate exchanger, as their makers publish them: casings about 0.7 to 0.8 m wide and 0.8 to 0.85 m high, 35 to 50 kg, four DN 160 spigots on top, two EC radial fans, two filter cartridges pulled from the front, condensate connection below, temperature ratio 85 to 95 % (general knowledge of the class, no single data sheet followed; the asset is the assigned 750 x 850 x 550 mm)."),
    ("en-1506-2007", "EN 1506:2007 Ventilation for buildings - Sheet metal air ducts and duct fittings with circular cross-section - Dimensions (nominal size 160: duct inner diameter 160 mm, fitting spigot 158.9 mm, sheet 0.5 mm)."),
    ("en-iso-16890-1", "EN ISO 16890-1:2016 Air filters for general ventilation - Part 1: Technical specifications, requirements and classification system based upon particulate matter efficiency (ePM): coarse and ePM1 filter cartridges of residential units."),
    ("din-1946-6", "DIN 1946-6:2019 Raumlufttechnik - Teil 6: Lüftung von Wohnungen (ventilation levels: nominal ventilation as the design level, intensive ventilation as the maximum of the unit)."),
    ("en-13698-1", "EN 13698-1:2003 Pallet production specification - Part 1: Construction specification for 800 mm x 1200 mm flat wooden pallets (1200 x 800 x 144 mm, 22 mm boards, 78 mm blocks, nine blocks, about 25 kg)."),
    ("en-338-2016", "EN 338:2016 Structural timber - Strength classes (C24: E0,mean 11 GPa, f_m,k 24 MPa, mean density 420 kg/m3 at 12 % moisture)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (conductivity and heat capacity of timber, polymers, foams, rubber)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity and absorptivity of painted and galvanised metals, properties of metals)."),
]


def material(m):
    """🧱 A material entry."""
    id_, en, de, eps, alpha, rho, k, cp, e, f, src, ref = m
    out = {"id": id_, "title": tx(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        out["elasticModulusPa"] = e
        out["strengthPa"] = f
    out["source"] = src
    out["reference"] = ref
    return out


def regions_doc(areas):
    """🔥 The thermal regions with their materials, layers, operating heat and nameplates."""
    spec = [
        ("casing", "Casing panels, fascia and wall spacers", "Gehäusebleche, Bedienblende und Wandabstandshalter", "surface", "operating", "vertical-plate", 0.85, 0.3, {"key": "fan", "heatW": 14}, None, None, "total"),
        ("front-cover", "Removed front cover", "Abgenommene Frontabdeckung", "surface", "passive", "vertical-plate", 0.70, 0.3, None, 0, "passive", "total"),
        ("inner-body", "Expanded polypropylene inner body with fan covers", "Innenkörper aus expandiertem Polypropylen mit Ventilatordeckeln", "surface", "passive", "vertical-plate", 0.82, 0.2, None, None, None, "total"),
        ("heat-exchanger", "Counterflow plate heat exchanger", "Gegenstrom-Plattenwärmeübertrager", "surface", "passive", "vertical-plate", 0.0025, 0.1, None, 0, "passive", "exchange"),
        ("filters", "Two dust-laden filter cartridges", "Zwei staubbeladene Filterkassetten", "surface", "passive", "horizontal-plate-up", 0.34, 0.3, None, None, None, "total"),
        ("spigots", "Four DN 160 spigots with sawn-off duct stubs", "Vier Stutzen DN 160 mit abgesägten Rohrstücken", "surface", "operating", "cylinder", 0.163, 0.6, {"key": "fan", "heatW": -24}, None, None, "total"),
        ("condensate-trap", "Condensate trap with cut hose", "Kondensatsiphon mit abgeschnittenem Schlauch", "water", "passive", "cylinder", 0.04, 0.2, None, None, None, "total"),
        ("bracket", "Wall rail", "Wandschiene", "surface", "passive", "vertical-plate", 0.045, 0.3, None, None, None, "total"),
        ("pallet", "Euro pallet", "Europalette", "surface", "passive", "horizontal-plate-up", 0.8, 0.8, None, None, None, "total"),
        ("bearers", "Squared timber bearers", "Kanthölzer", "surface", "passive", "horizontal-plate-up", 0.08, 0.4, None, None, None, "total"),
        ("fans", "Two EC radial fans", "Zwei EC-Radialventilatoren", "engine", "operating", "cylinder", 0.17, 0.0, {"key": "fan", "heatW": 30}, 170, "electrical-input", "total"),
    ]
    out = []
    for id_, en, de, kind, model, geom, lc, svf, op, rated, basis, ab in spec:
        lid, len_, lde, lkind, lmat, th, res, hc = LAYER[id_]
        reg = {"id": id_, "title": tx(en, de), "kind": kind, "model": model, "material": lmat, "areaM2": r(areas[id_], 4)}
        if ab == "exchange":
            reg["areaBasis"] = "exchange"
        reg.update({"characteristicLengthM": lc, "geometry": geom, "skyViewFactor": svf,
                    "layers": [{"id": lid, "title": tx(len_, lde), "kind": lkind, "material": lmat, "thicknessM": th, "resistanceM2KW": res, "heatCapacityJM2K": hc, "source": "authored-estimate", "reference": "iso-10456-2007"}],
                    "heatCapacityJM2K": hc})
        if op:
            reg["operating"] = op
        if rated is not None:
            reg["ratedPowerW"] = rated
            reg["ratedPowerBasis"] = basis
        if id_ == "fans":
            reg["hidden"] = tx("The two radial fans of 170 mm sit inside the foam body behind their round covers in the lower corners; they are not drawn.", "Die zwei Radialventilatoren von 170 mm sitzen im Schaumkörper hinter ihren runden Deckeln in den unteren Ecken; sie werden nicht gezeichnet.")
        reg["source"] = "authored-estimate"
        reg["reference"] = {"fans": "mvhr-class-data", "heat-exchanger": "en-308-1997", "spigots": "en-1506-2007", "filters": "en-iso-16890-1", "pallet": "en-13698-1"}.get(id_, "incropera-2018")
        out.append(reg)
    return out


def anchors_doc():
    """📍 Supports, the two air outlets and the load point of the connected ducts."""
    out = []
    names = {"back-right": tx("Back right corner block on the ground", "Hinterer rechter Eckklotz am Boden"), "back-left": tx("Back left corner block on the ground", "Hinterer linker Eckklotz am Boden"), "front-right": tx("Front right corner block on the ground", "Vorderer rechter Eckklotz am Boden"), "front-left": tx("Front left corner block on the ground", "Vorderer linker Eckklotz am Boden")}
    for aid, u, w in CONTACTS:
        out.append({"id": aid, "bone": "pallet", "x": u, "y": 0.0, "z": w, "kind": "support", "title": names[aid.replace("pallet-contact-", "")], "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.5})
    u, v = to_local("unit", -0.02, YT)
    out.append({"id": "lifting-point", "bone": "unit", "x": r(u), "y": r(v), "z": 0.0, "kind": "support", "title": tx("Hook of the round sling slung under the casing, above the centre of mass", "Haken der unter dem Gehäuse durchgeführten Rundschlinge, über dem Schwerpunkt"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.05, "footprintWidthM": 0.05})
    out.append({"id": "wall-bracket", "bone": "bracket", "x": -0.008, "y": -0.0225, "z": 0.0, "kind": "support", "title": tx("Rail screwed to the new wall", "An die neue Wand geschraubte Schiene"), "support": "pin", "normalDeg": 0, "footprintLengthM": 0.045, "footprintWidthM": 0.6})
    u, v = to_local("unit", XB - 0.016, YB + 0.05)
    out.append({"id": "wall-rest", "bone": "unit", "x": r(u), "y": r(v), "z": 0.0, "kind": "support", "title": tx("EPDM spacers of the lower back against the wall", "EPDM-Abstandshalter der unteren Rückseite an der Wand"), "support": "roller", "normalDeg": 0, "footprintLengthM": 0.04, "footprintWidthM": 0.58, "frictionCoefficient": 0.3})
    for aid, name, en, de in (("supply-spigot", "supply", "Mouth of the supply-air duct stub", "Mündung des Zuluft-Rohrstücks"), ("exhaust-spigot", "exhaust", "Mouth of the exhaust-air duct stub", "Mündung des Fortluft-Rohrstücks")):
        _, cx, cz, length = [s for s in SPIGOTS if s[0] == name][0]
        u, v = to_local("unit", cx, YT + 0.02 + length)
        out.append({"id": aid, "bone": "unit", "x": r(u), "y": r(v), "z": cz, "kind": "emitter", "title": tx(en, de)})
    u, v = to_local("unit", -0.015, YT + 0.05)
    out.append({"id": "duct-connection", "bone": "unit", "x": r(u), "y": r(v), "z": 0.0, "kind": "load", "title": tx("Centre of the four connected ducts", "Mitte der vier angeschlossenen Rohre")})
    return out


def binding(fan, ground_contact=True):
    """🌬 The thermal binding of a pose: every region and both air outlets."""
    regs = {}
    for rid in REGION_IDS:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if rid == "pallet" and ground_contact:
            b = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 18}}
        if rid == "fans":
            b = {"exposedFraction": 0, "sunlitFraction": 0}
        regs[rid] = b
    return {"operating": {"fan": fan}, "regions": regs, "emitters": {"supply-air": fan, "exhaust-air": fan}}


def poses_doc():
    """🧍 Stored, lifted, reinstalled running and off, and the keys of the lift and of the filter change."""
    lifted = {"unit": {"dy": LIFT_DY}}
    clear = {"unit": {"dy": CLEAR_DY}}
    wall = {"unit": {"dy": r(WALL_DY)}, "filter": {"dx": -PULL}, "cover-lift": {"dy": r(YB - DECK + WALL_DY)}, "cover-shift": {"dx": r(XC + PROUD - FOOT_X)}, "cover": {"angleDeg": LEAN}}
    pulled = dict(wall)
    pulled["filter"] = {"dx": 0.15}
    ducts = {"id": "duct-weight", "kind": "carried", "title": tx("Weight of the four connected duct runs on the spigots, 8 kg", "Gewicht der vier angeschlossenen Rohrstränge auf den Stutzen, 8 kg"), "anchor": "duct-connection", "fxN": 0, "fyN": -78.5, "source": "authored-estimate", "reference": "en-1506-2007"}
    wall_contacts = PALLET_CONTACTS + ["wall-bracket", "wall-rest"]
    return [
        {"id": "stored", "title": tx("Stored on the pallet", "Auf der Palette gelagert"), "description": tx("The unit stands on two bearers on a Euro pallet with its front open: the cover leans against its back, the grey extract-air filter is pulled out 150 mm, the four sawn duct stubs still sit on the spigots, the trap is drained and the wall rail hangs in the back.", "Das Gerät steht mit offener Front auf zwei Kanthölzern auf einer Europalette: die Abdeckung lehnt an seiner Rückseite, der graue Abluftfilter ist 150 mm herausgezogen, die vier abgesägten Rohrstücke stecken noch auf den Stutzen, der Siphon ist entleert und die Wandschiene hängt in der Rückseite."), "bones": {}, "ground": "authored", "contacts": PALLET_CONTACTS, "thermal": binding(0), "loads": []},
        {"id": "lift-clear", "key": True, "title": tx("Lifted clear of the bearers", "Von den Kanthölzern abgehoben"), "description": tx("In-between key of the lift: the round sling takes the weight and the unit hangs 50 mm above the bearers.", "Zwischenschlüssel des Anhebens: die Rundschlinge übernimmt das Gewicht und das Gerät hängt 50 mm über den Kanthölzern."), "bones": clear, "ground": "authored", "contacts": PALLET_CONTACTS + ["lifting-point"], "thermal": binding(0), "loads": []},
        {"id": "lifted", "title": tx("Lifted on the round sling", "An der Rundschlinge angehoben"), "description": tx("The unit hangs level 250 mm above the bearers from a round sling slung under the casing with the hook above its centre of mass; the pallet, the bearers and the cover stay behind, the cover still leaning against the rising back.", "Das Gerät hängt waagrecht 250 mm über den Kanthölzern an einer unter dem Gehäuse durchgeführten Rundschlinge, der Haken über dem Schwerpunkt; Palette, Kanthölzer und Abdeckung bleiben zurück, die Abdeckung lehnt weiter an der aufsteigenden Rückseite."), "bones": lifted, "ground": "authored", "contacts": PALLET_CONTACTS + ["lifting-point"], "thermal": binding(0), "loads": []},
        {"id": "reinstalled", "title": tx("Reinstalled and running", "Wieder eingebaut und in Betrieb"), "description": tx("Hung on its rail on a new wall with the lower edge 1.0 m above the floor, the cover clipped on and both filters pushed in, the unit runs at nominal ventilation: 150 m3/h, outdoor air of -5 degrees C is warmed to 18.4 degrees C by extract air of 21 degrees C, the exhaust air leaves at -2.4 degrees C and the two cold duct stubs draw about 24 W from the room.", "An seiner Schiene an einer neuen Wand mit der Unterkante 1,0 m über dem Boden aufgehängt, die Abdeckung eingeclipst und beide Filter eingeschoben, läuft das Gerät in Nennlüftung: 150 m3/h, Außenluft von -5 Grad C wird von Abluft mit 21 Grad C auf 18,4 Grad C erwärmt, die Fortluft verlässt das Gerät mit -2,4 Grad C und die zwei kalten Rohrstücke entziehen dem Raum etwa 24 W."), "bones": wall, "ground": "authored", "contacts": wall_contacts, "thermal": binding(0.6), "loads": [ducts]},
        {"id": "reinstalled-off", "title": tx("Reinstalled, switched off", "Wieder eingebaut, ausgeschaltet"), "description": tx("The reinstalled unit on the wall with its fans stopped: no air flow, every surface at room temperature.", "Das wieder eingebaute Gerät an der Wand mit stehenden Ventilatoren: kein Luftstrom, jede Fläche auf Raumtemperatur."), "bones": dict(wall), "ground": "authored", "contacts": wall_contacts, "thermal": binding(0), "loads": [ducts]},
        {"id": "filter-pulled", "key": True, "title": tx("Extract-air filter pulled", "Abluftfilter gezogen"), "description": tx("Key of the filter change: with the fans stopped the extract-air cartridge is drawn 300 mm out of its slot through the fascia.", "Schlüssel des Filterwechsels: bei stehenden Ventilatoren ist die Abluftkassette 300 mm aus ihrem Schacht durch die Blende gezogen."), "bones": pulled, "ground": "authored", "contacts": wall_contacts, "thermal": binding(0), "loads": [ducts]},
    ]


def clips_doc():
    """🎞 The lift off the pallet and the filter change of the running unit on the wall."""
    zero = lambda d: [{"target": "operating:fan", "ease": "step", "keys": [{"t": 0, "v": 0}, {"t": d, "v": 0}]}, {"target": "emitter:supply-air", "ease": "step", "keys": [{"t": 0, "v": 0}, {"t": d, "v": 0}]}, {"target": "emitter:exhaust-air", "ease": "step", "keys": [{"t": 0, "v": 0}, {"t": d, "v": 0}]}]
    lift = {"id": "lift", "title": tx("Lift off the pallet", "Abheben von der Palette"), "description": tx("The round sling tightens, lifts the unit 50 mm clear of the bearers and then hoists it level to 250 mm; pallet, bearers and the leaning cover stay behind.", "Die Rundschlinge spannt sich, hebt das Gerät 50 mm von den Kanthölzern ab und zieht es dann waagrecht auf 250 mm hoch; Palette, Kanthölzer und die angelehnte Abdeckung bleiben zurück."),
            "durationS": 10, "fps": 10, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "lift-clear", "ease": "smooth"}, {"t": 9, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "step"}],
            "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in PALLET_CONTACTS] + [{"anchor": "lifting-point", "fromS": 2, "toS": 10}],
            "phases": [{"id": "sling", "fromS": 0, "toS": 2, "title": tx("Sling tightens", "Schlinge spannt sich")}, {"id": "lift-off", "fromS": 2, "toS": 4, "title": tx("Lift off the bearers", "Von den Kanthölzern abheben")}, {"id": "hoist", "fromS": 4, "toS": 10, "title": tx("Hoist", "Hochziehen")}],
            "events": [{"t": 2, "kind": "contact-on", "title": tx("Sling takes the weight", "Schlinge übernimmt das Gewicht"), "target": "lifting-point"}],
            "tracks": zero(10)}
    wall_contacts = PALLET_CONTACTS + ["wall-bracket", "wall-rest"]
    fan = [{"t": 0, "v": 0.6}, {"t": 3, "v": 0}, {"t": 21, "v": 0.6}, {"t": 24, "v": 0.6}]
    change = {"id": "filter-change", "title": tx("Filter change on the wall", "Filterwechsel an der Wand"), "description": tx("The running unit is switched off, the extract-air cartridge is drawn 300 mm out through the fascia, held, pushed back and the fans start again at nominal ventilation.", "Das laufende Gerät wird ausgeschaltet, die Abluftkassette 300 mm durch die Blende herausgezogen, gehalten, wieder eingeschoben und die Ventilatoren laufen in Nennlüftung wieder an."),
              "durationS": 24, "fps": 10, "loop": False, "rootMotion": "none",
              "keys": [{"t": 0, "pose": "reinstalled", "ease": "step"}, {"t": 3, "pose": "reinstalled-off", "ease": "smooth"}, {"t": 9, "pose": "filter-pulled", "ease": "linear"}, {"t": 13, "pose": "filter-pulled", "ease": "smooth"}, {"t": 19, "pose": "reinstalled-off", "ease": "step"}, {"t": 21, "pose": "reinstalled", "ease": "step"}, {"t": 24, "pose": "reinstalled", "ease": "step"}],
              "contacts": [{"anchor": a, "fromS": 0, "toS": 24} for a in wall_contacts],
              "phases": [{"id": "running", "fromS": 0, "toS": 3, "title": tx("Running at 150 m3/h", "Betrieb mit 150 m3/h")}, {"id": "pull", "fromS": 3, "toS": 13, "title": tx("Pull the filter", "Filter ziehen")}, {"id": "push", "fromS": 13, "toS": 21, "title": tx("Push the filter back", "Filter einschieben")}, {"id": "restart", "fromS": 21, "toS": 24, "title": tx("Fans restart", "Ventilatoren laufen an")}],
              "events": [{"t": 3, "kind": "shutdown", "title": tx("Fans stop", "Ventilatoren stehen"), "target": "fans"}, {"t": 3, "kind": "motion", "title": tx("Filter drawn out", "Filter wird gezogen"), "target": "filter"}, {"t": 21, "kind": "operating", "title": tx("Fans start", "Ventilatoren laufen an"), "target": "fans"}],
              "tracks": [{"target": "operating:fan", "ease": "step", "keys": fan}, {"target": "emitter:supply-air", "ease": "step", "keys": fan}, {"target": "emitter:exhaust-air", "ease": "step", "keys": fan}]}
    return [lift, change]


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: tx(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


STYLES_2D = ("Monochrome realistic drawing: the parts differ by tone only, dark foam and black polypropylene against the light yellowed sheet and the mid-grey galvanised ducts.", "Einfarbige realistische Zeichnung: die Teile unterscheiden sich nur im Tonwert, dunkler Schaum und schwarzes Polypropylen gegen das helle vergilbte Blech und die mittelgrauen verzinkten Rohre.")
OVERLAYS_2D = ("Thermal colours, the two air jets of the supply and exhaust stubs and the reactions at the pallet blocks or at the wall rail lie over the drawing and follow the unit bone.", "Thermische Farben, die zwei Luftstrahlen des Zuluft- und des Fortluftstücks und die Reaktionen an den Palettenklötzen oder an der Wandschiene liegen über der Zeichnung und folgen dem Geräteknochen.")

REP_DECISIONS = {
    50: D(
        ("Side elevation from the right, 24 x 25 mm on paper: the pallet, the two bearer ends, the casing side 530 mm deep and 850 mm high with the 20 mm fascia in front, the cover leaning against the back, the four duct stubs of unequal length on top and the extract-air filter standing 150 mm out of the fascia. Front, 16 x 25 mm: the open front with the dark foam body, the hexagonal exchanger face and the two fan covers below the fascia band with its two filter caps. Plan, 24 x 16 mm: the casing top with the four open duct rings, the pulled filter in front, the leaning cover behind, on the five deck boards.", "Seitenansicht von rechts, auf Papier 24 x 25 mm: die Palette, die zwei Kantholzenden, die Gehäuseseite 530 mm tief und 850 mm hoch mit der 20 mm Blende davor, die an die Rückseite gelehnte Abdeckung, oben die vier ungleich langen Rohrstücke und der 150 mm aus der Blende stehende Abluftfilter. Vorderansicht, 16 x 25 mm: die offene Front mit dem dunklen Schaumkörper, der sechseckigen Übertragerfläche und den zwei Ventilatordeckeln unter dem Blendenband mit seinen zwei Filterkappen. Grundriss, 24 x 16 mm: die Gehäuseoberseite mit den vier offenen Rohrringen, davor der gezogene Filter, dahinter die angelehnte Abdeckung, auf den fünf Deckbrettern."),
        ("Every part at its true size: 15 mm casing panels, the fascia in five pieces around the two filter slots of 250 x 52 mm, filter cartridges 240 x 45 x 340 mm with 15 mm caps, collars of 158 mm and duct stubs of 163 mm outer diameter with a 2 mm wall, the 40 mm trap with its cut 25 mm hose, the 45 mm wall rail, the two 40 mm spacers, every board and block of the pallet.", "Jedes Teil in wahrer Größe: 15 mm Gehäusewände, die Blende in fünf Stücken um die zwei Filterschächte von 250 x 52 mm, Filterkassetten 240 x 45 x 340 mm mit 15 mm Kappen, Kragen mit 158 mm und Rohrstücke mit 163 mm Außendurchmesser und 2 mm Wand, der 40 mm Siphon mit seinem abgeschnittenen 25 mm Schlauch, die 45 mm Wandschiene, die zwei 40 mm Abstandshalter, jedes Brett und jeder Klotz der Palette."),
        ("The sheet-on-foam sandwich of each casing wall is one 15 mm panel; the cover with its foam lining is one 28 mm plate; the foam body is one block below the filter level with a lid and ribs around the slots.", "Der Blech-Schaum-Aufbau jeder Gehäusewand ist eine 15 mm Platte; die Abdeckung mit ihrer Schaumauskleidung ist eine 28 mm Platte; der Schaumkörper ist ein Block unter der Filterebene mit Deckel und Rippen um die Schächte."),
        ("Screws, cable glands, the mains lead, the air passages inside the foam body and the fan wheels behind their covers; the type plate carries no text.", "Schrauben, Kabelverschraubungen, die Netzleitung, die Luftwege im Schaumkörper und die Ventilatorräder hinter ihren Deckeln; das Typenschild trägt keinen Text."),
        ("The 2 mm duct walls and the 0.5 mm display window are below 0.1 mm of paper and read through their outline; the plates of the exchanger are eleven lines for some two hundred plates.", "Die 2 mm Rohrwände und das 0,5 mm Displayfenster liegen unter 0,1 mm Papier und lesen sich über ihre Umrisslinie; die Platten des Übertragers sind elf Linien für rund zweihundert Platten."),
        ("The sawn ends of the two bearers carry a 45 degree end-grain hatch in the side elevation; the foam body carries a dot hatch in the front view. By hand per view: plate lines, air-channel edges, fan cover rims and hubs, the limescale run in the front; the pallet stamp, panel hems, a scratch, a handling scuff, the ghost of a second label, filter pleats and spiral seams in the side; top hems, a dust edge, pleats and nail rows in the plan.", "Die gesägten Enden der zwei Kanthölzer tragen in der Seitenansicht eine Hirnholzschraffur unter 45 Grad; der Schaumkörper trägt in der Vorderansicht eine Punktschraffur. Von Hand je Ansicht: Plattenlinien, Luftkanalkanten, Ränder und Naben der Ventilatordeckel, die Kalkspur vorn; der Palettenstempel, Blechkanten, ein Kratzer, eine Transportschramme, der Schatten eines zweiten Etiketts, Filterfalten und Wickelfalze in der Seite; Deckelkanten, ein Staubrand, Falten und Nagelreihen im Grundriss."),
        STYLES_2D, OVERLAYS_2D),
    100: D(
        ("Side elevation 12 x 13 mm, front 8 x 13 mm, plan 12 x 8 mm on paper: the same outline as at 1:50 with the leaning cover, the four stubs and the pulled filter.", "Seitenansicht 12 x 13 mm, Vorderansicht 8 x 13 mm, Grundriss 12 x 8 mm auf Papier: derselbe Umriss wie in 1:50 mit der angelehnten Abdeckung, den vier Rohrstücken und dem gezogenen Filter."),
        ("The pallet board by board, the bearers, the 16 mm casing shells, the fascia with its two slots, the open front with the foam body and the hexagonal exchanger, the two round black fan covers in its lower corners, both filter cartridges, the four ducts as rings, the trap and the wall rail.", "Die Palette Brett für Brett, die Kanthölzer, die 16 mm Gehäuseschalen, die Blende mit ihren zwei Schächten, die offene Front mit Schaumkörper und sechseckigem Übertrager, die zwei runden schwarzen Ventilatordeckel in ihren unteren Ecken, beide Filterkassetten, die vier Rohre als Ringe, der Siphon und die Wandschiene."),
        ("Collar and duct stub are one pipe with a 16.5 mm wall; the filter media is a bar of 60 x 260 mm with its 15 mm cap; trap and hose are one 40 mm cylinder; the two spacers are one strip.", "Kragen und Rohrstück sind ein Rohr mit 16,5 mm Wand; das Filtermedium ist ein Balken von 60 x 260 mm mit seiner 15 mm Kappe; Siphon und Schlauch sind ein 40 mm Zylinder; die zwei Abstandshalter sind eine Leiste."),
        ("The hub crosses of the fan covers, display, type plate, scratches, spiral seams and nail rows.", "Die Nabenkreuze der Ventilatordeckel, Display, Typenschild, Kratzer, Wickelfalze und Nagelreihen."),
        ("The casing panels are drawn 16 mm instead of 15 mm, the rail and spacers 16 mm deep; three lines stand for the exchanger plates.", "Die Gehäusewände sind 16 mm statt 15 mm gezeichnet, Schiene und Abstandshalter 16 mm tief; drei Linien stehen für die Übertragerplatten."),
        ("End-grain hatch on the two bearer ends in the side elevation; by hand three plate lines, two channel edges and the rims of the two fan covers in the front, the front hem in the side, three pleat lines on the pulled filter in the plan.", "Hirnholzschraffur an den zwei Kantholzenden in der Seitenansicht; von Hand drei Plattenlinien, zwei Kanalkanten und die Ränder der zwei Ventilatordeckel vorn, die vordere Blechkante in der Seite, drei Faltenlinien auf dem gezogenen Filter im Grundriss."),
        STYLES_2D, OVERLAYS_2D),
    200: D(
        ("Side elevation 6 x 6.5 mm, front 4 x 6.5 mm, plan 6 x 4 mm on paper: casing block on two bearers on the pallet, four ducts, the filter bar in front, the cover as a leaning plate behind.", "Seitenansicht 6 x 6,5 mm, Vorderansicht 4 x 6,5 mm, Grundriss 6 x 4 mm auf Papier: Gehäuseblock auf zwei Kanthölzern auf der Palette, vier Rohre, vorn der Filterbalken, hinten die Abdeckung als angelehnte Platte."),
        ("Pallet as a deck plate on nine blocks and three skids, the bearers, the casing, the dark open front as a recessed plate with a 30 mm rim below and the white hexagonal exchanger on it, the fascia with the black cap of the pushed-in supply filter, the pulled extract filter with its cap, four ducts, the trap, the rail.", "Palette als Deckplatte auf neun Klötzen und drei Kufen, die Kanthölzer, das Gehäuse, die dunkle offene Front als vertiefte Platte mit 30 mm Rand unten und dem weißen sechseckigen Übertrager darauf, die Blende mit der schwarzen Kappe des eingeschobenen Zuluftfilters, der gezogene Abluftfilter mit seiner Kappe, vier Rohre, der Siphon, die Schiene."),
        ("Casing panels and foam body are one mass; the deck boards and stringers are one 30 mm plate; the foam body in the open front is one dark plate and the exchanger one prism of 30 mm in front of it; the ducts are pipes with a 30 mm wall.", "Gehäusewände und Schaumkörper sind eine Masse; Deckbretter und Querbretter sind eine 30 mm Platte; der Schaumkörper in der offenen Front ist eine dunkle Platte und der Übertrager ein Prisma von 30 mm davor; die Rohre sind Rohre mit 30 mm Wand."),
        ("The fan covers, the media of the pushed-in filter behind its cap, the spacers, every texture line.", "Die Ventilatordeckel, das Medium des eingeschobenen Filters hinter seiner Kappe, die Abstandshalter, jede Texturlinie."),
        ("Cover and rail are widened from 28 and 16 mm to 30 mm, the bottom boards from 22 to 30 mm, the two filter caps from 15 to 30 mm.", "Abdeckung und Schiene sind von 28 und 16 mm auf 30 mm verbreitert, die Bodenbretter von 22 auf 30 mm, die zwei Filterkappen von 15 auf 30 mm."),
        ("No hatch and no texture line: at 0.15 mm per 30 mm the tones carry the difference between sheet, foam, zinc and timber.", "Keine Schraffur und keine Texturlinie: bei 0,15 mm je 30 mm tragen die Tonwerte den Unterschied zwischen Blech, Schaum, Zink und Holz."),
        STYLES_2D, OVERLAYS_2D),
    500: D(
        ("Side elevation 2.4 x 2.6 mm, front 1.6 x 2.6 mm, plan 2.4 x 1.6 mm on paper: one casing block on a pallet block with four duct stumps on top, the filter bar in front and the cover as a leaning slab behind.", "Seitenansicht 2,4 x 2,6 mm, Vorderansicht 1,6 x 2,6 mm, Grundriss 2,4 x 1,6 mm auf Papier: ein Gehäuseblock auf einem Palettenblock mit vier Rohrstümpfen oben, dem Filterbalken vorn und der Abdeckung als angelehnter Scheibe hinten."),
        ("Stepped pallet block, casing mass, four ducts, the pulled filter, the cover.", "Gestufter Palettenblock, Gehäusemasse, vier Rohre, der gezogene Filter, die Abdeckung."),
        ("Casing, fascia, foam body, exchanger, trap and rail are one mass of 550 x 850 x 750 mm; the pallet and the two bearers are one stepped block of 1200 x 144 x 800 mm with a plinth of 470 x 80 mm under the unit; the four duct stubs are cut to one length of 190 mm.", "Gehäuse, Blende, Schaumkörper, Übertrager, Siphon und Schiene sind eine Masse von 550 x 850 x 750 mm; die Palette und die zwei Kanthölzer sind ein gestufter Block von 1200 x 144 x 800 mm mit einem Sockel von 470 x 80 mm unter dem Gerät; die vier Rohrstücke sind auf eine Länge von 190 mm gebracht."),
        ("The open front, the trap, the rail, the pallet openings and all line work.", "Die offene Front, der Siphon, die Schiene, die Palettenöffnungen und alle Binnenlinien."),
        ("Widened to the smallest feature of 75 mm (0.15 mm on paper): the cover from 28 to 75 mm, the filter from 60 to 75 mm in height; the space between the two bearers is closed to a plinth, because a bearer of 60 mm between pallet and casing does not print.", "Auf das kleinste Merkmal von 75 mm (0,15 mm auf Papier) verbreitert: die Abdeckung von 28 auf 75 mm, der Filter in der Höhe von 60 auf 75 mm; der Raum zwischen den zwei Kanthölzern ist zu einem Sockel geschlossen, weil ein Kantholz von 60 mm zwischen Palette und Gehäuse nicht druckt."),
        ("None: filled shapes in four tones.", "Keine: gefüllte Flächen in vier Tonwerten."),
        STYLES_2D, OVERLAYS_2D),
}

VOL_DECISIONS = {
    50: [
        tx("Body: the casing as five 15 mm panels open to the front, the fascia in five pieces that leave the two filter slots open, the foam body as a block with ribs and a lid around the slots, the exchanger as a hexagonal prism standing 10 mm proud, two fan covers, both filter cartridges with their caps (the extract-air one 150 mm out on its own bone), four hollow collars and four hollow sawn duct stubs of 120, 170, 100 and 140 mm, the trap with its cut hose, the rail, two spacers, the cover as a plate on its carrier and the pallet board by board; display and type plate are texture sheets.", "Körper: das Gehäuse als fünf 15 mm Platten, nach vorn offen, die Blende in fünf Stücken, die die zwei Filterschächte offen lassen, der Schaumkörper als Block mit Rippen und Deckel um die Schächte, der Übertrager als sechseckiges Prisma, das 10 mm vorsteht, zwei Ventilatordeckel, beide Filterkassetten mit ihren Kappen (die der Abluft 150 mm herausgezogen auf eigenem Knochen), vier hohle Kragen und vier hohle abgesägte Rohrstücke von 120, 170, 100 und 140 mm, der Siphon mit seinem abgeschnittenen Schlauch, die Schiene, zwei Abstandshalter, die Abdeckung als Platte an ihrem Träger und die Palette Brett für Brett; Display und Typenschild sind Texturbleche."),
        tx("Thermal: every exposed part refers to its body solid and names its region; the two radial fans are hidden cylinders inside the foam body; the patches of the supply-air and exhaust-air emitters stand in the mouths of their duct stubs.", "Thermik: jedes freiliegende Teil verweist auf seinen Körper und nennt seine Region; die zwei Radialventilatoren sind verdeckte Zylinder im Schaumkörper; die Flächen der Zuluft- und Fortluft-Emitter stehen in den Mündungen ihrer Rohrstücke."),
        tx("Structure: the pallet timbers, the cover and the rail are members by reference, the casing is carried by two chassis sheets (back and bottom) on the unit bone; joints at the unit and cover origins, four contact supports under the corner blocks, one mass marker per weighted bone.", "Tragwerk: Palettenhölzer, Abdeckung und Schiene sind Stäbe per Verweis, das Gehäuse tragen zwei Chassisbleche (Rücken und Boden) am Geräteknochen; Gelenke an den Ursprüngen von Gerät und Abdeckung, vier Kontaktlager unter den Eckklötzen, ein Massenpunkt je gewichtetem Knochen."),
    ],
    100: [
        tx("Body: the same object with 16 mm shells, the fascia with its two slots, the foam body with a lid over the filter level, the exchanger prism, both filters as cartridges of 60 x 260 mm, collar and stub merged into one pipe with a 16.5 mm wall, trap and hose as one cylinder, the spacers as one strip, the two fan covers as plain discs of 150 mm; display and type plate are left out.", "Körper: dasselbe Objekt mit 16 mm Schalen, die Blende mit ihren zwei Schächten, der Schaumkörper mit Deckel über der Filterebene, das Übertragerprisma, beide Filter als Kassetten von 60 x 260 mm, Kragen und Rohrstück zu einem Rohr mit 16,5 mm Wand verschmolzen, Siphon und Schlauch als ein Zylinder, die Abstandshalter als eine Leiste, die zwei Ventilatordeckel als glatte Scheiben von 150 mm; Display und Typenschild entfallen."),
        tx("Thermal: body solids by reference, the hidden fans and the two emitter patches as at 1:50.", "Thermik: Körper per Verweis, die verdeckten Ventilatoren und die zwei Emitterflächen wie in 1:50."),
        tx("Structure: as at 1:50 with markers of 15 mm.", "Tragwerk: wie in 1:50 mit Markern von 15 mm."),
    ],
    200: [
        tx("Body: the casing as one mass to 60 mm behind the front, the open front as a dark plate recessed 30 mm with a rim below, the exchanger as a hexagonal prism of 30 mm on it, the fascia with the cap of the pushed-in filter widened to 30 mm, the pulled filter as one bar with its 30 mm cap that reaches 190 mm into the mass so that it never leaves it, four duct pipes with a 30 mm wall, the trap, cover and rail widened to 30 mm, the pallet as a deck plate on nine blocks and three skids.", "Körper: das Gehäuse als eine Masse bis 60 mm hinter die Front, die offene Front als dunkle, 30 mm vertiefte Platte mit Rand unten, darauf der Übertrager als sechseckiges Prisma von 30 mm, die Blende mit der auf 30 mm verbreiterten Kappe des eingeschobenen Filters, der gezogene Filter als ein Balken mit seiner 30 mm Kappe, der 190 mm in die Masse reicht und sie so nie verlässt, vier Rohre mit 30 mm Wand, der Siphon, Abdeckung und Schiene auf 30 mm verbreitert, die Palette als Deckplatte auf neun Klötzen und drei Kufen."),
        tx("Thermal: body solids by reference with the exchanger prism as its own region, the hidden fans and the two emitter patches.", "Thermik: Körper per Verweis mit dem Übertragerprisma als eigener Region, die verdeckten Ventilatoren und die zwei Emitterflächen."),
        tx("Structure: as at 1:50 with markers of 30 mm.", "Tragwerk: wie in 1:50 mit Markern von 30 mm."),
    ],
    500: [
        tx("Body: four masses and four ducts: pallet and bearers as one stepped block, the unit as one block of 550 x 850 x 750 mm, four duct cylinders of 160 mm and one length, the filter bar 75 mm high reaching into the block, the cover widened to a 75 mm slab so that it prints.", "Körper: vier Massen und vier Rohre: Palette und Kanthölzer als ein gestufter Block, das Gerät als ein Block von 550 x 850 x 750 mm, vier Rohrzylinder von 160 mm und einer Länge, der 75 mm hohe Filterbalken, der in den Block reicht, die Abdeckung zur 75 mm Scheibe verbreitert, damit sie druckt."),
        tx("Thermal: the block carries the merged regions; foam body, exchanger, trap and rail are patches so that every region keeps a place, with the hidden fans and the emitter patches.", "Thermik: der Block trägt die zusammengefassten Regionen; Schaumkörper, Übertrager, Siphon und Schiene sind Flächen, damit jede Region einen Ort behält, dazu die verdeckten Ventilatoren und die Emitterflächen."),
        tx("Structure: pallet block, cover and a rail sheet as members, the two chassis sheets, markers of 75 mm.", "Tragwerk: Palettenblock, Abdeckung und ein Schienenblech als Stäbe, die zwei Chassisbleche, Marker von 75 mm."),
    ],
}

AREA_OVERRIDES = {"spigots": 0.65}

SUMMARY = tx(
    "A dismantled wall-hung residential ventilation unit with heat recovery as a reuse dealer offers it: a white powder-coated casing 750 mm wide, 850 mm high and 550 mm deep for up to 250 m3/h, with a counterflow plate exchanger in an expanded-polypropylene body, two EC fans and four DN 160 spigots on top that still carry the sawn-off duct stubs of the old installation. It stands on two bearers on a Euro pallet with its front open: the removed cover leans against its back, the grey, dust-laden extract-air filter is pulled half out of the fascia, the condensate trap is drained and its hose cut, the wall rail hangs in the back. Reinstalled on its rail it runs at 150 m3/h and returns 90 % of the extract-air heat.",
    "Ein ausgebautes wandhängendes Wohnraumlüftungsgerät mit Wärmerückgewinnung, wie ein Händler für gebrauchte Haustechnik es anbietet: ein weiß pulverbeschichtetes Gehäuse, 750 mm breit, 850 mm hoch und 550 mm tief, für bis zu 250 m3/h, mit einem Gegenstrom-Plattenwärmeübertrager in einem Körper aus expandiertem Polypropylen, zwei EC-Ventilatoren und vier Stutzen DN 160 oben, auf denen noch die abgesägten Rohrstücke der alten Anlage stecken. Es steht mit offener Front auf zwei Kanthölzern auf einer Europalette: die abgenommene Abdeckung lehnt an seiner Rückseite, der graue, staubbeladene Abluftfilter ist halb aus der Blende gezogen, der Kondensatsiphon ist entleert und sein Schlauch abgeschnitten, die Wandschiene hängt in der Rückseite. An seiner Schiene wieder eingebaut läuft es mit 150 m3/h und gewinnt 90 % der Abluftwärme zurück.")

NOTES = tx(
    "Casing size and air flow are the assigned 750 x 850 x 550 mm and 250 m3/h; mass, fan power, temperature ratio, filter size, spigot positions and every inner dimension are typical values of this class of unit chosen by the author (authored estimates, nothing is measured, no data sheet of one model was followed). No make is meant and the type plate carries no text. Wall, ducts, sling and hands are not part of the asset: they are the supports and loads of the poses. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
    "Gehäusegröße und Luftstrom sind die vorgegebenen 750 x 850 x 550 mm und 250 m3/h; Masse, Ventilatorleistung, Temperaturverhältnis, Filtergröße, Stutzenlage und alle Innenmaße sind vom Verfasser gewählte typische Werte dieser Geräteklasse (Schätzwerte, nichts ist gemessen, kein Datenblatt eines Modells wurde befolgt). Kein Fabrikat ist gemeint, das Typenschild trägt keinen Text. Wand, Rohre, Gehänge und Hände gehören nicht zum Asset: sie sind die Lager und Lasten der Posen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")

NEW_TAGS = {
    "counterflow": tx("counterflow", "Gegenstrom"),
    "air-filter": tx("air filter", "Luftfilter"),
    "duct-spigot": tx("duct spigot", "Rohrstutzen"),
    "euro-pallet": tx("Euro pallet", "Europalette"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "ventilation", "mvhr", "mechanical-ventilation", "heat-recovery", "heat-exchanger", "counterflow", "wall-hung", "wall-unit", "fan", "supply-air", "extract-air", "air-filter", "duct-spigot", "dismantled", "powder-coated-steel", "sheet-steel", "galvanised-steel", "polypropylene", "pallet", "euro-pallet", "timber", "operating", "thermal"]

THERMAL_ASSUMPTIONS = [
    tx("Stored and lifted, the unit is off and has the 18 degC of the hall. Reinstalled at nominal ventilation (fan level 0.6) it moves 150 m3/h each way: outdoor air of -5 degC is warmed by extract air of 21 degC with a temperature ratio of 0.90 (EN 308) to 18.4 degC, the exhaust air leaves at -2.4 degC. The two emitters state the full 250 m3/h of intensive ventilation and are scaled by the fan level.", "Gelagert und gehoben ist das Gerät aus und hat die 18 °C der Halle. Wieder eingebaut bewegt es in Nennlüftung (Ventilatorstufe 0,6) 150 m3/h je Richtung: Außenluft von -5 °C wird von Abluft mit 21 °C mit einem Temperaturverhältnis von 0,90 (EN 308) auf 18,4 °C erwärmt, die Fortluft verlässt das Gerät mit -2,4 °C. Die zwei Emitter nennen die vollen 250 m3/h der Intensivlüftung und werden mit der Ventilatorstufe skaliert."),
    tx("Only the two fans draw power: 170 W electrical input at 250 m3/h (authored estimate for the class), about 52 W at 150 m3/h; the exchanger, the casing and the ducts are passive. The fan heat stays in the air streams; the casing gives a small part of it to the room, and the two cold duct stubs of outdoor and exhaust air take heat from the room, both as operating heat of their regions.", "Nur die zwei Ventilatoren nehmen Leistung auf: 170 W elektrisch bei 250 m3/h (Schätzwert für die Klasse), etwa 52 W bei 150 m3/h; Übertrager, Gehäuse und Rohre sind passiv. Die Ventilatorwärme bleibt in den Luftströmen; das Gehäuse gibt einen kleinen Teil an den Raum ab, und die zwei kalten Rohrstücke von Außen- und Fortluft entziehen dem Raum Wärme, beides als Betriebswärme ihrer Regionen."),
    tx("The exchanger region states its exchange surface of about 32 m2 (some two hundred plates), not its visible face. Aged surfaces carry the values of their state: yellowed powder coat emissivity 0.9, dull galvanised duct 0.28 (about 0.1 when new), dust-laden fleece 0.94 (Incropera).", "Die Übertragerregion nennt ihre Austauschfläche von etwa 32 m2 (rund zweihundert Platten), nicht ihre sichtbare Fläche. Gealterte Oberflächen tragen die Werte ihres Zustands: vergilbte Pulverbeschichtung Emissionsgrad 0,9, mattes verzinktes Rohr 0,28 (neu etwa 0,1), staubbeladenes Vlies 0,94 (Incropera)."),
]


def structure_assumptions(ms, total):
    """🏗 The structural assumptions with the masses of the model."""
    pal = ms["pallet"][0]
    return [
        tx(f"Masses: unit {UNIT_KG:.1f} kg with filters and trap, wall rail {RAIL_KG:.1f} kg, front cover {COVER_KG:.1f} kg (0.8 mm sheet with foam lining), pallet with the two bearers {pal:.1f} kg from board volumes at 550 and 450 kg/m3; together {total:.1f} kg.", f"Massen: Gerät {UNIT_KG:.1f} kg mit Filtern und Siphon, Wandschiene {RAIL_KG:.1f} kg, Frontabdeckung {COVER_KG:.1f} kg (0,8 mm Blech mit Schaumauskleidung), Palette mit den zwei Kanthölzern {pal:.1f} kg aus den Brettvolumen bei 550 und 450 kg/m3; zusammen {total:.1f} kg."),
        tx("Stored, the pallet stands on its nine blocks, of which the four corner blocks are the contacts (friction 0.5); the unit stands on two 60 x 80 mm spruce bearers 410 mm apart, the cover stands on the deck and leans 10 degrees against the back. Lifted, a round sling under the casing hangs the unit from one hook above its centre of mass (pin). Reinstalled, the rail screwed to the wall carries the weight (pin) and the two spacers of the lower back press against the wall (roller); the four connected duct runs load the spigots with 8 kg.", "Gelagert steht die Palette auf ihren neun Klötzen, von denen die vier Eckklötze die Kontakte sind (Reibung 0,5); das Gerät steht auf zwei Fichten-Kanthölzern 60 x 80 mm im Abstand von 410 mm, die Abdeckung steht auf dem Deck und lehnt mit 10 Grad an der Rückseite. Gehoben hängt eine Rundschlinge unter dem Gehäuse das Gerät an einen Haken über seinem Schwerpunkt (Gelenk). Wieder eingebaut trägt die an die Wand geschraubte Schiene das Gewicht (Gelenk) und die zwei Abstandshalter der unteren Rückseite drücken gegen die Wand (Rollenlager); die vier angeschlossenen Rohrstränge belasten die Stutzen mit 8 kg."),
        tx(f"The solver treats the asset as one rigid body: in the lifted and reinstalled poses the {pal:.1f} kg of pallet and bearers left on the floor stay on their four contacts and are part of the reactions. The casing is carried by its galvanised chassis (back and bottom sheet of 1 mm); the foam body carries no load.", f"Der Löser behandelt das Asset als einen starren Körper: in der gehobenen und den Einbauposen bleiben die {pal:.1f} kg von Palette und Kanthölzern auf ihren vier Kontakten am Boden und gehen in die Reaktionen ein. Das Gehäuse trägt sein verzinktes Chassis (Rücken- und Bodenblech von 1 mm); der Schaumkörper trägt nicht."),
    ]


def main():
    """🚀 Builds every scale, the models and writes the asset document."""
    build_rig()
    ms = masses()
    for b, (kg, cx, cy, dist) in ms.items():
        BONES[b]["mass"] = {"kg": r(kg, 4), "comX": r(cx, 4), "comY": r(cy, 4), "distribution": dist, "source": "literature" if b == "pallet" else "authored-estimate", "reference": {"pallet": "en-13698-1"}.get(b, "mvhr-class-data")}
    total = sum(v[0] for v in ms.values())
    reps, vols = {}, {}
    areas = None
    for scale in (50, 100, 200, 500):
        parts = PARTS_OF[scale]()
        ids = [p["id"] for p in parts]
        assert len(ids) == len(set(ids)), scale
        if scale == 50:
            areas = region_areas(parts)
            areas["fans"] = 2 * (2 * math.pi * FAN_R * (FAN_X1 - FAN_X0) + 2 * math.pi * FAN_R ** 2)
            areas["heat-exchanger"] = 32.0
            areas.update(AREA_OVERRIDES)
        reps[str(scale)] = representation(scale, parts)
        vols[str(scale)] = {"status": "authored", "denominator": scale, "body": [solid_of(p) for p in parts], "thermal": thermal_list(scale, parts), "structure": structure_list(scale, parts), "decisions": VOL_DECISIONS[scale]}
        print("[DEBUG] scale", scale, "body", len(vols[str(scale)]["body"]), "thermal", len(vols[str(scale)]["thermal"]), "structure", len(vols[str(scale)]["structure"]))
    xs = [world_rect(p) for p in parts_50() if not p["texture"]]
    ext = (min(q[0] for q in xs), max(q[1] for q in xs), min(q[2] for q in xs), max(q[3] for q in xs), min(q[4] for q in xs), max(q[5] for q in xs))
    print("[DEBUG] extents", [r(v, 4) for v in ext], "mass", r(total, 3))
    print("[DEBUG] areas", {k: r(v, 4) for k, v in areas.items()})
    titles = json.load(open(TAGS, encoding="utf-8"))
    tags = []
    for t in TAG_IDS:
        tags.append({"id": t, "title": NEW_TAGS[t] if t in NEW_TAGS else titles[t]})
    thermal = {"environment": {"airTempC": 18, "meanRadiantTempC": 18, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
               "passengers": [],
               "operating": [{"id": "fan", "title": tx("Fans", "Ventilatoren"), "levels": [{"v": 0, "title": tx("Off", "Aus")}, {"v": 0.6, "title": tx("Nominal ventilation (150 m3/h, 52 W)", "Nennlüftung (150 m3/h, 52 W)")}, {"v": 1, "title": tx("Intensive ventilation (250 m3/h, 170 W)", "Intensivlüftung (250 m3/h, 170 W)")}]}],
               "regions": regions_doc(areas),
               "emitters": [
                   {"id": "supply-air", "kind": "vent", "title": tx("Supply air leaving the supply duct stub towards the rooms", "Zuluft aus dem Zuluft-Rohrstück zu den Räumen"), "anchor": "supply-spigot", "directionDeg": 90, "diameterM": 0.159, "operatingKey": "fan", "volumeFlowM3S": 0.0694, "temperatureRiseK": 0.4, "source": "authored-estimate", "reference": "en-308-1997"},
                   {"id": "exhaust-air", "kind": "vent", "title": tx("Exhaust air after the exchanger leaving to the outside", "Fortluft nach dem Wärmeübertrager nach außen"), "anchor": "exhaust-spigot", "directionDeg": 90, "diameterM": 0.159, "operatingKey": "fan", "volumeFlowM3S": 0.0694, "temperatureRiseK": -20.4, "vapourKgPerKg": 0.004, "source": "authored-estimate", "reference": "en-308-1997"}],
               "assumptions": THERMAL_ASSUMPTIONS}
    structure = {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": PALLET_CONTACTS, "assumptions": structure_assumptions(ms, total), "clinical": False}
    asset = {
        "id": "used-mvhr-wall-unit", "category": "components",
        "title": tx("Used Residential Heat Recovery Unit", "Gebrauchtes Wohnraumlüftungsgerät"),
        "summary": SUMMARY,
        "tags": tags,
        "provenance": {"author": "Semio staffage component authors (used and reclaimed completion, row 58)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": a, "citation": b} for a, b in REFERENCES], "notes": NOTES},
        "dimensions": {"heightM": r(ext[3] - ext[2], 4), "widthM": r(ext[1] - ext[0], 4), "depthM": r(ext[5] - ext[4], 4), "massKg": r(total, 3)},
        "materials": [material(m) for m in MATERIALS],
        "rig": {"kind": "mechanical", "root": "pallet", "bones": list(BONES.values())},
        "volumes": vols,
        "anchors": anchors_doc(),
        "representations": reps,
        "symbols": [],
        "poses": poses_doc(),
        "clips": clips_doc(),
        "thermal": thermal,
        "structure": structure,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print("[DEBUG] wrote", OUT, os.path.getsize(OUT))


if __name__ == "__main__":
    main()
