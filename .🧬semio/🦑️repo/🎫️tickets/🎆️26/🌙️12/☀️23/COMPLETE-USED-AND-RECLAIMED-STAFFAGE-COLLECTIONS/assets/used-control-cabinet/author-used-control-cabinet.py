"""🗄️ Authoritative chisel of the used building automation control cabinet: states every hand-chosen number and writes `🔣️.json` next to it.

Every scale has its own hand-written parts table in world rest coordinates (x ahead = the door side, y up, z left); the 3D solids
(bone-local) and the three 2D views are written from the table of that scale, so 2D and 3D agree by construction.

@see ../../brief.md
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")

YB = 0.144
UP = (0.15, YB + 0.1, 0.4, "up")
BONES = {"pallet": (0.0, 0.0, 0.0, "plain"), "carrier": (0.0, YB, 0.0, "plain"), "cabinet": (0.0, YB, 0.0, "plain"), "door": UP, "door-face": UP, "door-inside": UP}
FACE_Z = {"door-face": 5.0, "door-inside": 3.9}
AX = {"x": 0, "y": 1, "z": 2}


def t(en, de):
    """🗣️ A bilingual text."""
    return {"en": en, "de": de}


def r6(v):
    """🎯️ Rounded to 0.01 mm."""
    return round(v + 0.0, 5)


def H(h):
    """📐️ World height of a height above the cabinet base."""
    return YB + h


def loc(bone, p):
    """🧭️ World rest point to the local frame of a bone."""
    bx, by, bz, kind = BONES[bone]
    if kind == "up":
        return [r6(p[1] - by), r6(-(p[0] - bx)), r6(p[2] - bz)]
    return [r6(p[0] - bx), r6(p[1] - by), r6(p[2] - bz)]


def locdir(bone, d):
    """➡️ World direction to the local frame of a bone."""
    if BONES[bone][3] == "up":
        return [d[1], -d[0], d[2]]
    return list(d)


def part(pid, bone, kind, mat, tone, region, views, **kw):
    """🧩️ One row of a parts table."""
    d = dict(id=pid, bone=bone, kind=kind, mat=mat, tone=tone, region=region, views=views)
    d.update(kw)
    return d


def box(pid, bone, mat, tone, region, lo, hi, views="efp", **kw):
    """📦️ An axis-aligned box from its low and high world corners."""
    return part(pid, bone, "box", mat, tone, region, views, lo=list(lo), hi=list(hi), **kw)


def cyl(pid, bone, mat, tone, region, axis, c, r, a0, a1, views="efp", **kw):
    """🥫️ A cylinder along a world axis through `c`, from a0 to a1 along that axis."""
    return part(pid, bone, "cyl", mat, tone, region, views, axis=axis, c=list(c), r=r, a0=a0, a1=a1, **kw)


def tube(pid, bone, mat, tone, region, axis, lo, hi, wall, views="efp", **kw):
    """🧃️ A rectangular tube open along a world axis (x or y) with a true wall."""
    return part(pid, bone, "tube", mat, tone, region, views, axis=axis, lo=list(lo), hi=list(hi), wall=wall, **kw)


def ring(pid, bone, mat, tone, region, c, ro, ri, z0, z1, views="efp", **kw):
    """⭕️ An eye standing in the x-y plane: a twelve-sided disc with a bore, between two lateral positions."""
    return part(pid, bone, "ring", mat, tone, region, views, c=list(c), ro=ro, ri=ri, z0=z0, z1=z1, **kw)


def extent(p):
    """📏️ World bounds of a part."""
    if p["kind"] in ("box", "tube"):
        return list(p["lo"]), list(p["hi"])
    if p["kind"] == "ring":
        return [p["c"][0] - p["ro"], p["c"][1] - p["ro"], p["z0"]], [p["c"][0] + p["ro"], p["c"][1] + p["ro"], p["z1"]]
    i = AX[p["axis"]]
    lo = [p["c"][k] - p["r"] for k in range(3)]
    hi = [p["c"][k] + p["r"] for k in range(3)]
    lo[i], hi[i] = p["a0"], p["a1"]
    return lo, hi


def gon(cx, cy, r, n=12, phase=0.5):
    """🔷️ A regular polygon with a flat side down."""
    return [[r6(cx + r * math.cos(2 * math.pi * (k + phase) / n)), r6(cy + r * math.sin(2 * math.pi * (k + phase) / n))] for k in range(n)]


def solid_of(p):
    """🧱️ The volume solid of one part, in the frame of its bone."""
    bone = p["bone"]
    s = {"id": p["id"], "bone": bone, "material": p["mat"], "role": "detail" if p.get("texture") else "body", "tone": p["tone"]}
    for flag in ("sheet", "texture", "slender"):
        if p.get(flag):
            s[flag] = True
    if p["kind"] == "raw":
        s.update(p["solid"])
        return s
    lo, hi = extent(p)
    up = BONES[bone][3] == "up"
    if p["kind"] == "box":
        c = [(a + b) / 2 for a, b in zip(lo, hi)]
        sz = [b - a for a, b in zip(lo, hi)]
        if up:
            sz = [sz[1], sz[0], sz[2]]
        s.update(kind="box", size=[r6(v) for v in sz], transform={"translation": loc(bone, c)})
    elif p["kind"] == "cyl":
        c = list(p["c"])
        c[AX[p["axis"]]] = p["a0"]
        d = [0, 0, 0]
        d[AX[p["axis"]]] = 1
        s.update(kind="revolve", profile=[[0, r6(p["r"])], [r6(p["a1"] - p["a0"]), r6(p["r"])]], axis=locdir(bone, d), origin=loc(bone, c))
    elif p["kind"] == "tube":
        w = p["wall"]
        if p["axis"] == "x":
            a, b = loc(bone, lo), loc(bone, hi)
            outer = [[a[1], a[2]], [b[1], a[2]], [b[1], b[2]], [a[1], b[2]]]
            inner = [[r6(a[1] + w), r6(a[2] + w)], [r6(a[1] + w), r6(b[2] - w)], [r6(b[1] - w), r6(b[2] - w)], [r6(b[1] - w), r6(a[2] + w)]]
            s.update(kind="extrude", plane="yz", profile=outer, holes=[inner], **{"from": a[0], "to": b[0]})
        else:
            a, b = loc(bone, lo), loc(bone, hi)
            outer = [[a[2], a[0]], [b[2], a[0]], [b[2], b[0]], [a[2], b[0]]]
            inner = [[r6(a[2] + w), r6(a[0] + w)], [r6(a[2] + w), r6(b[0] - w)], [r6(b[2] - w), r6(b[0] - w)], [r6(b[2] - w), r6(a[0] + w)]]
            s.update(kind="extrude", plane="zx", profile=outer, holes=[inner], **{"from": a[1], "to": b[1]})
    else:
        c = loc(bone, p["c"])
        s.update(kind="extrude", plane="xy", profile=gon(c[0], c[1], p["ro"]), holes=[list(reversed(gon(c[0], c[1], p["ri"])))], **{"from": r6(p["z0"]), "to": r6(p["z1"])})
    return s


def near(view, lo, hi):
    """👁️ Nearness of a part to the viewer of a view (elevation seen from -z, front from +x, plan from +y)."""
    return {"elevation": -lo[2], "front": hi[0], "plan": hi[1]}[view]


def shape_of(p, view):
    """✏️ The 2D shape of one part in one view; parts of the door carry a solid placement so that they swing with it."""
    lo, hi = extent(p)
    bone = p["bone"]
    s = {"id": p["id"], "bone": bone, "role": p.get("role2d") or ("detail" if p.get("texture") else "body"), "z": round(3 + (lo[0] if view == "front" and p.get("backdrop") else near(view, lo, hi)), 4), "filled": not p.get("outline"), "tone": p["tone"], "material": p["mat"]}
    if p.get("regions"):
        s["regions"] = p["regions"]
    elif p["region"]:
        s["region"] = p["region"]
    if p.get("hatch") and view in p["hatch"][1]:
        s["hatch"] = p["hatch"][0]
    if view == "elevation" and bone.startswith("door"):
        s["z"] = round(20.0 - hi[0], 4)
        s["_fixed"] = True
    if view == "front" and bone == "pallet" and not p["id"].startswith("chock"):
        s["z"] = round(s["z"] - 2.0, 4)
    if view == "front" and p["id"].startswith("eyebolt"):
        s["z"] = 3.25
    if view == "front" and (bone in FACE_Z or p.get("zf") is not None):
        s["z"] = round(p["zf"] if p.get("zf") is not None else FACE_Z[bone] + (0.0 if bone == "door-inside" else 0.4 - lo[2]), 4)
        s["_fixed"] = True
    if BONES[bone][3] == "up":
        a, b = loc(bone, lo), loc(bone, hi)
        u0, u1 = sorted((a[0], b[0]))
        v0, v1 = sorted((a[1], b[1]))
        if view == "front" and (p["kind"] == "cyl" or p.get("face")):
            w0, w1 = sorted((a[2], b[2]))
            if p["kind"] == "cyl":
                pts = gon((u0 + u1) / 2, (w0 + w1) / 2, p["r"], 16)
            else:
                pts = [[u0, w0], [u1, w0], [u1, w1], [u0, w1]]
            s.update(kind="poly", points=pts, closed=True, solid={"kind": "extruded", "sweep": "v", "z0": r6(v0), "z1": r6(v1)})
        else:
            s.update(kind="rect", x=u0, y=v0, w=r6(u1 - u0), h=r6(v1 - v0), solid={"kind": "extruded", "sweep": "w", "z0": r6(lo[2]), "z1": r6(hi[2])})
        return s
    bx, by, _, _ = BONES[bone]
    if view == "elevation":
        x0, y0, x1, y1 = lo[0] - bx, lo[1] - by, hi[0] - bx, hi[1] - by
    elif view == "front":
        x0, y0, x1, y1 = lo[2], lo[1], hi[2], hi[1]
    else:
        x0, y0, x1, y1 = lo[0], lo[2], hi[0], hi[2]
    along = {"elevation": "z", "front": "x", "plan": "y"}[view]
    if p["kind"] == "cyl" and p["axis"] == along:
        s.update(kind="ellipse", cx=r6((x0 + x1) / 2), cy=r6((y0 + y1) / 2), rx=p["r"], ry=p["r"])
    elif p["kind"] == "ring" and view == "elevation":
        s.update(kind="poly", points=gon(p["c"][0] - bx, p["c"][1] - by, p["ro"]), closed=True)
    else:
        s.update(kind="rect", x=r6(x0), y=r6(y0), w=r6(x1 - x0), h=r6(y1 - y0))
    return s


def backs(parts, x0, tone):
    """🧱️ The back of every fitting of the outer door face: the piece of the leaf behind it together with the depth of the fitting itself, with the outline of that fitting; hidden under it while the door is shut, painted over it once the door stands open beyond a right angle, so that the front view shows the inner face without the fittings of the outer one."""
    B = []
    for p in parts:
        if p["bone"] != "door-face" or "f" not in p["views"] or p["kind"] not in ("box", "cyl") or p["id"].startswith(("rivet", "touch-screen", "isolator-knob", "door-leaf")):
            continue
        lo, hi = extent(p)
        common = dict(views="f", nosolid=True, zf=round(4.2 + 0.4 - lo[2], 4))
        if p["kind"] == "cyl":
            B.append(cyl(p["id"] + "-back", "door", "painted-steel", tone, "door", "x", p["c"], p["r"], x0, min(hi[0], 0.175), **common))
        else:
            B.append(box(p["id"] + "-back", "door", "painted-steel", tone, "door", (x0, lo[1], lo[2]), (min(hi[0], 0.175), hi[1], hi[2]), face=True, **common))
    return B


def scratch(sid, bone, mat, tone, region, plane, a, b, lo, hi, half=0.002):
    """🪒️ A scratch as a real 0.4 mm strip on a face: a slanted thin prism between two points of the face plane."""
    prof = [[a[0], r6(a[1] - half)], [b[0], r6(b[1] - half)], [b[0], r6(b[1] + half)], [a[0], r6(a[1] + half)]]
    return part(sid, bone, "raw", mat, tone, region, "", texture=True, solid={"kind": "extrude", "plane": plane, "profile": prof, "from": lo, "to": hi})


def stroke(sid, bone, pts, tone=0.4, z=9.0, role="detail"):
    """〰️ An open detail stroke."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "points": pts, "closed": False}


PX = [-0.25, 0.0, 0.25]
PZ = [-0.35, 0.0, 0.35]
DX = [-0.25, -0.125, 0.0, 0.125, 0.25]
GLAND_Z = [-0.2, -0.1, 0.0, 0.1, 0.2]
GLAND_X = -0.07
EYES = [(0.085, 0.36), (0.085, -0.36), (-0.085, 0.36), (-0.085, -0.36)]
GREY, DARK, ZINC, DUCT, POLY = 0.86, 0.3, 0.7, 0.62, 0.45
DUCT_H = [0.2, 0.46, 0.74, 1.0, 1.26, 1.52, 1.78]


def pallet_boards():
    """🪵️ The half pallet 600 x 800 x 144 mm board by board, with the two nailed chocks."""
    P = []
    for i, x in enumerate(PX):
        P.append(box(f"bottom-board-{i}", "pallet", "softwood", 0.55, "pallet", (x - 0.05, 0.0, -0.4), (x + 0.05, 0.022, 0.4), views="e" + ("f" if i == 2 else "")))
    for i, x in enumerate(PX):
        for j, z in enumerate(PZ):
            P.append(box(f"block-{i}-{j}", "pallet", "softwood", 0.5, "pallet", (x - 0.05, 0.022, z - 0.05), (x + 0.05, 0.1, z + 0.05), views=("e" if j == 0 else "") + ("f" if i == 2 else "")))
    for j, z in enumerate(PZ):
        P.append(box(f"cross-board-{j}", "pallet", "softwood", 0.58, "pallet", (-0.3, 0.1, z - 0.05), (0.3, 0.122, z + 0.05), views=("e" if j == 0 else "") + "fp"))
    for i, x in enumerate(DX):
        P.append(box(f"deck-board-{i}", "pallet", "softwood", 0.62, "pallet", (x - 0.05, 0.122, -0.4), (x + 0.05, 0.144, 0.4), views="e" + ("f" if i == 4 else "") + "p", hatch=("grain", "p")))
    P.append(box("chock-front", "pallet", "softwood", 0.45, "pallet", (0.15, 0.144, -0.38), (0.19, 0.184, 0.38)))
    P.append(box("chock-back", "pallet", "softwood", 0.45, "pallet", (-0.19, 0.144, -0.38), (-0.15, 0.184, 0.38)))
    return P


def scale_50():
    """🔬️ The model of 1:50 (smallest feature 7.5 mm): every board, sheet, device, gland and eye."""
    P = pallet_boards()
    c, d, f, n = "cabinet", "door", "door-face", "door-inside"
    P.append(tube("plinth", c, "plinth-steel", DARK, "plinth", "y", (-0.15, H(0), -0.4), (0.15, H(0.1), 0.4), 0.002))
    P.append(box("plinth-flange", c, "plinth-steel", DARK, "plinth", (0.108, H(0.098), -0.398), (0.148, H(0.1), 0.398), views="", sheet=True))
    P.append(tube("shell", c, "painted-steel", GREY, "enclosure", "x", (-0.1485, H(0.1), -0.4), (0.125, H(1.9), 0.4), 0.0015, views="f", backdrop=True))
    P.append(box("carcass", c, "painted-steel", GREY, "enclosure", (-0.15, H(0.1), -0.4), (0.125, H(1.9), 0.4), views="ep", nosolid=True))
    P.append(box("back-panel", c, "painted-steel", 0.8, "enclosure", (-0.15, H(0.1), -0.4), (-0.1485, H(1.9), 0.4), views="", sheet=True))
    for i, z in enumerate(GLAND_Z):
        v = ("e" if i == 0 else "") + "fp"
        P.append(cyl(f"gland-{i}", c, "polyamide", 0.55, "roof-fittings", "y", (GLAND_X, 0, z), 0.0165, H(1.9), H(1.925), views=v))
        P.append(cyl(f"cable-stub-{i}", c, "pvc-cable", 0.2, "roof-fittings", "y", (GLAND_X, 0, z), 0.007, H(1.925), H(1.96), views=v))
    for i, (x, z) in enumerate(EYES):
        P.append(ring(f"eyebolt-{i}", c, "galvanised-steel", ZINC, "roof-fittings", (x, H(1.9) + 0.0193, 0), 0.02, 0.011, z - 0.005, z + 0.005, views=("e" if z < 0 else "") + ("f" if x > 0 else "") + "p"))
    for nm, z in (("right", -0.33), ("left", 0.3)):
        P.append(box(f"plate-rail-{nm}", c, "galvanised-steel", 0.7, "interior-fittings", (-0.1485, H(0.15), z), (-0.12, H(1.85), z + 0.03), views=""))
    P.append(box("mounting-plate", c, "galvanised-steel", 0.75, "interior-fittings", (-0.12, H(0.15), -0.35), (-0.117, H(1.85), 0.35), views="f", sheet=True))
    P.append(box("duct-right", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), -0.35), (-0.057, H(1.82), -0.31), views="f"))
    P.append(box("duct-left", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), 0.31), (-0.057, H(1.82), 0.35), views="f"))
    for i, h in enumerate(DUCT_H):
        P.append(box(f"duct-{i}", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(h), -0.31), (-0.057, H(h + 0.04), 0.31), views="f"))
    for i, h in enumerate([0.35, 0.62, 0.89, 1.15, 1.41, 1.67]):
        P.append(box(f"din-rail-{i}", c, "galvanised-steel", 0.78, "interior-fittings", (-0.117, H(h - 0.0175), -0.3), (-0.1095, H(h + 0.0175), 0.3), views="f"))
    P.append(box("terminals-lower", c, "polymer", 0.7, "terminals", (-0.1095, H(0.3275), -0.29), (-0.0645, H(0.3725), 0.29), views="f"))
    P.append(box("terminals-upper", c, "polymer", 0.7, "terminals", (-0.1095, H(0.5975), -0.29), (-0.0645, H(0.6425), 0.29), views="f"))
    for i in range(10):
        P.append(box(f"io-module-{i}", c, "polymer", 0.8 if i % 2 else 0.74, "controllers", (-0.1095, H(0.84), -0.29 + 0.045 * i), (-0.0495, H(0.94), -0.245 + 0.045 * i), views="f"))
    P.append(box("coupling-relays", c, "polymer", 0.5, "switchgear", (-0.1095, H(0.85), 0.18), (-0.0395, H(0.93), 0.29), views="f"))
    for i, z in enumerate([-0.29, -0.09, 0.11]):
        P.append(box(f"controller-{i}", c, "polymer", 0.82, "controllers", (-0.1095, H(1.095), z), (-0.0445, H(1.205), z + 0.18), views="f"))
    P.append(box("transformer", c, "transformer-core", 0.25, "power-supply", (-0.117, H(1.345), 0.14), (0.003, H(1.475), 0.29), views="f"))
    P.append(box("power-supply-unit", c, "polymer", 0.6, "power-supply", (-0.1095, H(1.3475), 0.06), (0.0005, H(1.4725), 0.12), views="f"))
    P.append(box("fuse-terminals", c, "polymer", 0.55, "switchgear", (-0.1095, H(1.375), -0.28), (-0.0495, H(1.445), 0.0), views="f"))
    P.append(box("main-switch", c, "polymer", 0.35, "switchgear", (-0.1095, H(1.625), -0.3), (-0.0395, H(1.715), -0.23), views="f"))
    P.append(box("residual-current-device", c, "polymer", 0.78, "switchgear", (-0.1095, H(1.625), -0.21), (-0.0395, H(1.715), -0.138), views="f"))
    P.append(box("circuit-breakers", c, "polymer", 0.84, "switchgear", (-0.1095, H(1.625), -0.12), (-0.0395, H(1.715), 0.024), views="f"))
    P.append(box("contactors", c, "polymer", 0.4, "switchgear", (-0.1095, H(1.63), 0.05), (-0.0295, H(1.71), 0.14), views="f"))
    P.append(box("fuse-holders", c, "polymer", 0.66, "switchgear", (-0.1095, H(1.625), 0.16), (-0.0395, H(1.715), 0.214), views="f"))
    P.append(box("door-leaf", d, "painted-steel", 0.9, "door", (0.125, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="ep"))
    P.append(box("door-leaf-face", f, "painted-steel", 0.9, "door", (0.125, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="f", nosolid=True, zf=4.0))
    P.append(box("document-pocket", n, "polymer", 0.35, "interior-fittings", (0.095, H(0.92), -0.15), (0.125, H(1.25), 0.15), views="fp"))
    P.append(box("touch-panel", f, "polymer", 0.25, "devices", (0.15, H(1.5), -0.1), (0.162, H(1.64), 0.1), face=True))
    P.append(box("touch-screen", f, "polymer", 0.08, "devices", (0.162, H(1.524), -0.078), (0.1624, H(1.616), 0.078), views="f", face=True, texture=True, sheet=True, zf=5.5005))
    for i, (z, tone) in enumerate([(-0.085, 0.95), (-0.035, 0.4), (0.015, 0.7)]):
        P.append(cyl(f"lamp-{i}", f, "polymer", tone, "devices", "x", (0, H(1.4), z), 0.015, 0.15, 0.162, views=("e" if i == 0 else "") + "fp"))
        P.append(box(f"label-ghost-{i}", f, "painted-steel", 0.97, "door", (0.15, H(1.342), z - 0.022), (0.1504, H(1.36), z + 0.022), views="f", face=True, texture=True, sheet=True, outline=True))
    P.append(box("isolator-plate", f, "polymer", 0.75, "devices", (0.15, H(1.65), -0.3), (0.162, H(1.72), -0.23), face=True))
    P.append(cyl("isolator-knob", f, "polymer", 0.35, "devices", "x", (0, H(1.685), -0.265), 0.022, 0.162, 0.195, zf=5.7005))
    P.append(box("swing-handle", f, "polymer", 0.2, "devices", (0.15, H(0.93), -0.375), (0.17, H(1.08), -0.345), face=True))
    P.append(box("label-ghost-plant", f, "painted-steel", 0.97, "door", (0.15, H(1.74), -0.105), (0.1504, H(1.78), 0.045), views="f", face=True, texture=True, sheet=True, outline=True))
    for i, z in enumerate([-0.07, 0.01]):
        P.append(cyl(f"rivet-hole-{i}", f, "painted-steel", 0.1, "door", "x", (0, H(1.76), z), 0.004, 0.1504, 0.1508, views="f", texture=True, outline=True))
    SCU = [((-0.09, 0.42), (0.02, 0.47)), ((-0.06, 0.38), (0.05, 0.44))]
    for i, (a, b) in enumerate(SCU):
        P.append(scratch(f"side-scuff-{i}", c, "painted-steel", 0.55, "enclosure", "xy", a, b, -0.4004, -0.4))
    P.append(box("plinth-chip", c, "galvanised-steel", 0.75, "plinth", (0.15, H(0.0), -0.36), (0.1504, H(0.022), -0.32), views="f", texture=True, sheet=True))
    P += backs(P, 0.125, 0.9)
    E = [stroke("side-fold-front", c, [[0.11, 0.1], [0.11, 1.9]]), stroke("side-fold-back", c, [[-0.135, 0.1], [-0.135, 1.9]]), stroke("plinth-joint", c, [[-0.15, 0.1], [0.15, 0.1]])]
    E += [stroke(f"side-scuff-{i}", c, [list(a), list(b)], 0.5) for i, (a, b) in enumerate(SCU)]
    F = []
    for i, zz in enumerate([-0.102, -0.084, -0.066, -0.048, -0.03, -0.012, 0.006]):
        F.append(stroke(f"breaker-pole-{i}", c, [[zz, H(1.625)], [zz, H(1.715)]], 0.45, 2.96))
    for i, h in enumerate([0.35, 0.62]):
        F.append(stroke(f"terminal-rail-line-{i}", c, [[-0.29, H(h)], [0.29, H(h)]], 0.4, 2.94))
    Pl = [stroke("roof-fold", c, [[0.11, -0.4], [0.11, 0.4]]), stroke("door-joint", c, [[0.125, -0.4], [0.125, 0.4]], 0.3)]
    return P, (E, F, Pl)


def scale_100():
    """🔎️ The model of 1:100 (smallest feature 15 mm): devices of one rail merged into their rows, lamps and rails left out."""
    P = pallet_boards()
    c, d, f, n = "cabinet", "door", "door-face", "door-inside"
    P.append(tube("plinth", c, "plinth-steel", DARK, "plinth", "y", (-0.15, H(0), -0.4), (0.15, H(0.1), 0.4), 0.002))
    P.append(box("plinth-flange", c, "plinth-steel", DARK, "plinth", (0.108, H(0.098), -0.398), (0.148, H(0.1), 0.398), views="", sheet=True))
    P.append(tube("shell", c, "painted-steel", GREY, "enclosure", "x", (-0.1485, H(0.1), -0.4), (0.125, H(1.9), 0.4), 0.0015, views="f", backdrop=True))
    P.append(box("carcass", c, "painted-steel", GREY, "enclosure", (-0.15, H(0.1), -0.4), (0.125, H(1.9), 0.4), views="ep", nosolid=True))
    P.append(box("back-panel", c, "painted-steel", 0.8, "enclosure", (-0.15, H(0.1), -0.4), (-0.1485, H(1.9), 0.4), views="", sheet=True))
    for i, z in enumerate(GLAND_Z):
        P.append(cyl(f"gland-{i}", c, "polyamide", 0.45, "roof-fittings", "y", (GLAND_X, 0, z), 0.0165, H(1.9), H(1.96), views=("e" if i == 0 else "") + "fp"))
    for i, (x, z) in enumerate(EYES):
        P.append(box(f"eyebolt-{i}", c, "galvanised-steel", ZINC, "roof-fittings", (x - 0.02, H(1.9), z - 0.008), (x + 0.02, H(1.939), z + 0.008), views=("e" if z < 0 else "") + ("f" if x > 0 else "") + "p"))
    for nm, z in (("right", -0.33), ("left", 0.3)):
        P.append(box(f"plate-rail-{nm}", c, "galvanised-steel", 0.7, "interior-fittings", (-0.1485, H(0.15), z), (-0.12, H(1.85), z + 0.03), views=""))
    P.append(box("mounting-plate", c, "galvanised-steel", 0.75, "interior-fittings", (-0.12, H(0.15), -0.35), (-0.117, H(1.85), 0.35), views="f", sheet=True))
    P.append(box("duct-right", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), -0.35), (-0.057, H(1.82), -0.31), views="f"))
    P.append(box("duct-left", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), 0.31), (-0.057, H(1.82), 0.35), views="f"))
    for i, h in enumerate(DUCT_H):
        P.append(box(f"duct-{i}", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(h), -0.31), (-0.057, H(h + 0.04), 0.31), views="f"))
    P.append(box("terminals-lower", c, "polymer", 0.7, "terminals", (-0.117, H(0.3275), -0.29), (-0.0645, H(0.3725), 0.29), views="f"))
    P.append(box("terminals-upper", c, "polymer", 0.7, "terminals", (-0.117, H(0.5975), -0.29), (-0.0645, H(0.6425), 0.29), views="f"))
    P.append(box("io-row", c, "polymer", 0.78, "controllers", (-0.117, H(0.84), -0.29), (-0.0495, H(0.94), 0.16), views="f"))
    P.append(box("coupling-relays", c, "polymer", 0.5, "switchgear", (-0.117, H(0.85), 0.18), (-0.0395, H(0.93), 0.29), views="f"))
    for i, z in enumerate([-0.29, -0.09, 0.11]):
        P.append(box(f"controller-{i}", c, "polymer", 0.82, "controllers", (-0.117, H(1.095), z), (-0.0445, H(1.205), z + 0.18), views="f"))
    P.append(box("transformer", c, "transformer-core", 0.25, "power-supply", (-0.117, H(1.345), 0.14), (0.003, H(1.475), 0.29), views="f"))
    P.append(box("power-supply-unit", c, "polymer", 0.6, "power-supply", (-0.117, H(1.3475), 0.06), (0.0005, H(1.4725), 0.12), views="f"))
    P.append(box("fuse-terminals", c, "polymer", 0.55, "switchgear", (-0.117, H(1.375), -0.28), (-0.0495, H(1.445), 0.0), views="f"))
    P.append(box("switch-row", c, "polymer", 0.8, "switchgear", (-0.117, H(1.625), -0.3), (-0.0395, H(1.715), 0.024), views="f"))
    P.append(box("contactor-row", c, "polymer", 0.45, "switchgear", (-0.117, H(1.625), 0.05), (-0.0345, H(1.715), 0.214), views="f"))
    P.append(box("door-leaf", d, "painted-steel", 0.9, "door", (0.125, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="ep"))
    P.append(box("door-leaf-face", f, "painted-steel", 0.9, "door", (0.125, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="f", nosolid=True, zf=4.0))
    P.append(box("document-pocket", n, "polymer", 0.35, "interior-fittings", (0.095, H(0.92), -0.15), (0.125, H(1.25), 0.15), views="fp"))
    P.append(box("touch-panel", f, "polymer", 0.2, "devices", (0.15, H(1.5), -0.1), (0.162, H(1.64), 0.1), views="f", face=True, texture=True, role2d="body"))
    P.append(box("lamp-strip", f, "polymer", 0.55, "devices", (0.15, H(1.385), -0.1), (0.1504, H(1.415), 0.1), views="f", face=True, texture=True, sheet=True))
    P.append(box("isolator", f, "polymer", 0.4, "devices", (0.15, H(1.65), -0.3), (0.195, H(1.72), -0.23), face=True))
    P.append(box("swing-handle", f, "polymer", 0.2, "devices", (0.15, H(0.93), -0.375), (0.17, H(1.08), -0.345), face=True))
    P.append(box("label-ghost-plant", f, "painted-steel", 0.97, "door", (0.15, H(1.74), -0.105), (0.1504, H(1.78), 0.045), views="f", face=True, texture=True, sheet=True, outline=True))
    P += backs(P, 0.125, 0.9)
    E = [stroke("side-fold-front", c, [[0.11, 0.1], [0.11, 1.9]]), stroke("plinth-joint", c, [[-0.15, 0.1], [0.15, 0.1]])]
    Pl = [stroke("door-joint", c, [[0.125, -0.4], [0.125, 0.4]], 0.3)]
    return P, (E, [], Pl)


def scale_200():
    """🔭️ The model of 1:200 (smallest feature 30 mm): deck slab on nine blocks, 30 mm walls and door, one band per rail."""
    P = []
    c, d, f, n = "cabinet", "door", "door-face", "door-inside"
    for i, x in enumerate(PX):
        for j, z in enumerate(PZ):
            P.append(box(f"block-{i}-{j}", "pallet", "softwood", 0.5, "pallet", (x - 0.05, 0.0, z - 0.05), (x + 0.05, 0.1, z + 0.05), views=("e" if j == 0 else "") + ("f" if i == 2 else "")))
    P.append(box("deck", "pallet", "softwood", 0.6, "pallet", (-0.3, 0.1, -0.4), (0.3, 0.144, 0.4)))
    P.append(box("chock-front", "pallet", "softwood", 0.45, "pallet", (0.15, 0.144, -0.38), (0.19, 0.184, 0.38)))
    P.append(box("chock-back", "pallet", "softwood", 0.45, "pallet", (-0.19, 0.144, -0.38), (-0.15, 0.184, 0.38)))
    P.append(box("plinth", c, "plinth-steel", DARK, "plinth", (-0.15, H(0), -0.4), (0.15, H(0.1), 0.4)))
    P.append(tube("shell", c, "painted-steel", GREY, "enclosure", "x", (-0.12, H(0.1), -0.4), (0.12, H(1.9), 0.4), 0.03, views="f", backdrop=True))
    P.append(box("carcass", c, "painted-steel", GREY, "enclosure", (-0.15, H(0.1), -0.4), (0.12, H(1.9), 0.4), views="ep", nosolid=True))
    P.append(box("back-panel", c, "painted-steel", 0.8, "enclosure", (-0.15, H(0.1), -0.4), (-0.12, H(1.9), 0.4), views=""))
    P.append(box("gland-row", c, "polyamide", 0.4, "roof-fittings", (-0.0865, H(1.9), -0.23), (-0.0535, H(1.96), 0.23)))
    P.append(box("mounting-plate", c, "galvanised-steel", 0.75, "interior-fittings", (-0.12, H(0.15), -0.35), (-0.117, H(1.85), 0.35), views="f", sheet=True))
    P.append(box("duct-right", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), -0.35), (-0.057, H(1.82), -0.31), views="f"))
    P.append(box("duct-left", c, "pvc-duct", DUCT, "wiring-ducts", (-0.117, H(0.2), 0.31), (-0.057, H(1.82), 0.35), views="f"))
    P.append(box("terminal-band-lower", c, "polymer", 0.7, "terminals", (-0.117, H(0.3275), -0.29), (-0.06, H(0.3725), 0.29), views="f"))
    P.append(box("terminal-band-upper", c, "polymer", 0.7, "terminals", (-0.117, H(0.5975), -0.29), (-0.06, H(0.6425), 0.29), views="f"))
    P.append(box("io-band", c, "polymer", 0.78, "controllers", (-0.117, H(0.84), -0.29), (-0.05, H(0.94), 0.29), views="f"))
    P.append(box("controller-band", c, "polymer", 0.82, "controllers", (-0.117, H(1.095), -0.29), (-0.045, H(1.205), 0.29), views="f"))
    P.append(box("power-block", c, "transformer-core", 0.3, "power-supply", (-0.117, H(1.345), 0.06), (0.0, H(1.475), 0.29), views="f"))
    P.append(box("switchgear-band", c, "polymer", 0.7, "switchgear", (-0.117, H(1.62), -0.3), (-0.04, H(1.72), 0.214), views="f"))
    P.append(box("door-leaf", d, "painted-steel", 0.9, "door", (0.12, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="ep"))
    P.append(box("door-leaf-face", f, "painted-steel", 0.9, "door", (0.12, H(0.1), -0.4), (0.15, H(1.9), 0.4), views="f", nosolid=True, zf=4.0))
    P.append(box("touch-panel", f, "polymer", 0.2, "devices", (0.15, H(1.47), -0.1), (0.162, H(1.63), 0.1), views="f", face=True, texture=True, role2d="body"))
    P.append(box("isolator", f, "polymer", 0.4, "devices", (0.15, H(1.65), -0.3), (0.195, H(1.72), -0.23), face=True))
    P += backs(P, 0.12, 0.9)
    return P, ([], [], [])


def scale_500():
    """🛰️ The model of 1:500 (smallest feature 75 mm): three runners under a deck, plinth, cabinet block and a door widened to 50 mm."""
    P = []
    c, d, f, n = "cabinet", "door", "door-face", "door-inside"
    for i, x in enumerate(PX):
        P.append(box(f"runner-{i}", "pallet", "softwood", 0.5, "pallet", (x - 0.05, 0.0, -0.4), (x + 0.05, 0.1, 0.4), views="e" + ("f" if i == 2 else "")))
    P.append(box("deck", "pallet", "softwood", 0.6, "pallet", (-0.3, 0.1, -0.4), (0.3, 0.144, 0.4)))
    P.append(box("plinth", c, "plinth-steel", DARK, "plinth", (-0.15, H(0), -0.4), (0.15, H(0.12), 0.4), views="ef"))
    P.append(box("cabinet-block", c, "painted-steel", GREY, "enclosure", (-0.15, H(0.12), -0.4), (0.1, H(1.9), 0.4)))
    P.append(box("door-leaf", d, "painted-steel", 0.92, "door", (0.1, H(0.12), -0.4), (0.15, H(1.9), 0.4), views="ep", regions=["door", "devices"]))
    P.append(box("door-leaf-face", f, "painted-steel", 0.92, "door", (0.1, H(0.12), -0.4), (0.15, H(1.9), 0.4), views="f", nosolid=True, zf=4.0, regions=["door", "devices"]))
    P.append(box("gland-row", c, "polyamide", 0.4, "roof-fittings", (-0.1075, H(1.9), -0.23), (-0.0325, H(1.96), 0.23)))
    P.append(box("device-patch", f, "polymer", 0.3, "devices", (0.15, H(1.48), -0.1), (0.162, H(1.64), 0.1), views="f", face=True, texture=True, role2d="body"))
    P += backs(P, 0.1, 0.92)
    return P, ([], [], [])


SCALES = {50: scale_50, 100: scale_100, 200: scale_200, 500: scale_500}
HIDDEN_REGIONS = {"interior-fittings", "wiring-ducts", "terminals", "switchgear", "power-supply", "controllers"}
CAB_COM = (0.0, 0.93)
DOOR_COM = (0.9, 0.0125)
PALLET_COM = (0.0, 0.08)


def own(sid, bone, kind_fields, mat, tone, **kw):
    """🧱️ A solid stated directly in the frame of its bone."""
    s = {"id": sid, "bone": bone, "material": mat, "role": "body", "tone": tone}
    s.update(kind_fields)
    s.update(kw)
    return s


def wbox(sid, bone, mat, tone, lo, hi, **kw):
    """📦️ A directly stated box from world corners."""
    s = solid_of(box(sid, bone, mat, tone, None, lo, hi))
    s.update(kw)
    return s


def thermal_list(scale, solid_parts):
    """🌡️ The thermal model of one scale: body surfaces by reference, hidden contents as their own solids, coarse stand-ins and the plume outlet."""
    T = []
    for p in solid_parts:
        if p["region"] in HIDDEN_REGIONS:
            T.append(dict(solid_of(p), id=f"th-{p['id']}", region=p["region"]))
        else:
            T.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]})
    if scale == 500:
        T.append(wbox("th-fittings", "cabinet", "galvanised-steel", 0.7, (-0.12, H(0.15), -0.1), (-0.045, H(0.25), 0.1), region="interior-fittings"))
        T.append(wbox("th-ducts", "cabinet", "pvc-duct", 0.6, (-0.12, H(0.2), -0.385), (-0.045, H(1.82), -0.31), region="wiring-ducts"))
        T.append(wbox("th-terminals", "cabinet", "polymer", 0.7, (-0.12, H(0.3), -0.29), (-0.045, H(0.65), 0.29), region="terminals"))
        T.append(wbox("th-controllers", "cabinet", "polymer", 0.8, (-0.12, H(0.84), -0.29), (-0.045, H(1.205), 0.29), region="controllers"))
        T.append(wbox("th-power", "cabinet", "transformer-core", 0.3, (-0.12, H(1.345), 0.06), (0.0, H(1.475), 0.29), region="power-supply"))
        T.append(wbox("th-switchgear", "cabinet", "polymer", 0.7, (-0.12, H(1.62), -0.3), (-0.04, H(1.72), 0.214), region="switchgear"))
    ph = {50: 0.008, 100: 0.015, 200: 0.03, 500: 0.075}[scale]
    T.append({"id": "th-roof-plume", "kind": "revolve", "bone": "cabinet", "material": "painted-steel", "role": "detail", "tone": 0.5, "profile": [[1.9, 0.08], [r6(1.9 + ph), 0.08]], "axis": [0, 1, 0], "origin": [0.03, 0.0, 0.0], "region": "enclosure", "tags": ["roof-plume"]})
    return T


def structure_list(scale):
    """🏗️ The load path of one scale: pallet deck on blocks and runners, side walls from plinth to lifting eyes, door leaf on its hinges."""
    S = []
    mr = {50: 0.03, 100: 0.04, 200: 0.06, 500: 0.09}[scale]
    jt = {50: 0.016, 100: 0.016, 200: 0.03, 500: 0.075}[scale]
    js = {50: 0.06, 100: 0.06, 200: 0.06, 500: 0.08}[scale]
    if scale in (50, 100):
        for i in range(5):
            S.append({"id": f"member-deck-{i}", "of": f"deck-board-{i}", "member": "pallet", "part": "member"})
        for j in range(3):
            S.append({"id": f"joint-cross-{j}", "of": f"cross-board-{j}", "member": "pallet", "part": "joint"})
        for i in range(3):
            for j in (range(3) if scale == 50 else [0, 2]):
                S.append({"id": f"joint-block-{i}-{j}", "of": f"block-{i}-{j}", "member": "pallet", "part": "joint"})
        for i in range(3):
            S.append({"id": f"support-runner-{i}", "of": f"bottom-board-{i}", "member": "pallet", "part": "support", "anchor": f"pallet-runner-{i}"})
    elif scale == 200:
        S.append({"id": "member-deck", "of": "deck", "member": "pallet", "part": "member"})
        for i in range(3):
            for j in range(3):
                if j == 1:
                    S.append({"id": f"support-block-{i}", "of": f"block-{i}-{j}", "member": "pallet", "part": "support", "anchor": f"pallet-runner-{i}"})
                else:
                    S.append({"id": f"joint-block-{i}-{j}", "of": f"block-{i}-{j}", "member": "pallet", "part": "joint"})
    else:
        S.append({"id": "member-deck", "of": "deck", "member": "pallet", "part": "member"})
        for i in range(3):
            S.append({"id": f"support-runner-{i}", "of": f"runner-{i}", "member": "pallet", "part": "support", "anchor": f"pallet-runner-{i}"})
    S.append(wbox("joint-carrier", "carrier", "galvanised-steel", 0.3, (-js / 2, YB - jt, -js / 2), (js / 2, YB, js / 2), member="carrier", part="joint"))
    S.append({"id": "joint-plinth", "of": "plinth", "member": "cabinet", "part": "joint"})
    wt = {50: 0.0015, 100: 0.0015, 200: 0.03, 500: 0.075}[scale]
    x0, x1 = {50: (-0.1485, 0.125), 100: (-0.1485, 0.125), 200: (-0.12, 0.12), 500: (-0.15, 0.1)}[scale]
    for nm, za, zb in (("right", -0.4, -0.4 + wt), ("left", 0.4 - wt, 0.4)):
        w = wbox(f"member-wall-{nm}", "cabinet", "painted-steel", 0.6, (x0, H(0.1), za), (x1, H(1.9), zb), member="cabinet", part="member")
        if wt < 0.0076:
            w["sheet"] = True
        S.append(w)
    if scale == 50:
        for i in range(4):
            S.append({"id": f"joint-eyebolt-{i}", "of": f"eyebolt-{i}", "member": "cabinet", "part": "joint"})
    elif scale == 100:
        for i in (0, 3):
            S.append({"id": f"joint-eyebolt-{i}", "of": f"eyebolt-{i}", "member": "cabinet", "part": "joint"})
    S.append({"id": "member-door", "of": "door-leaf", "member": "door", "part": "member"})
    hs = {50: 0.02, 100: 0.02, 200: 0.03, 500: 0.075}[scale]
    for i, h in enumerate({50: [0.3, 1.0, 1.7], 100: [0.3, 1.7], 200: [0.35, 1.65], 500: [1.0]}[scale]):
        hh = 0.06 if scale != 500 else 0.2
        S.append(wbox(f"joint-hinge-{i}", "door", "galvanised-steel", 0.4, (0.15 - hs, H(h - hh / 2), 0.4 - hs), (0.15, H(h + hh / 2), 0.4), member="door", part="joint"))
    S.append({"id": "mass-cabinet", "kind": "ellipsoid", "bone": "cabinet", "material": "painted-steel", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [CAB_COM[0], CAB_COM[1], 0.0]}, "member": "cabinet", "part": "mass"})
    S.append({"id": "mass-door", "kind": "ellipsoid", "bone": "door", "material": "painted-steel", "role": "detail", "tone": 0.5, "radii": [min(mr, 0.04) if scale != 500 else mr] * 3, "transform": {"translation": [DOOR_COM[0], DOOR_COM[1], -0.4]}, "member": "door", "part": "mass"})
    S.append({"id": "mass-pallet", "kind": "ellipsoid", "bone": "pallet", "material": "softwood", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [PALLET_COM[0], PALLET_COM[1], 0.0]}, "member": "pallet", "part": "mass"})
    return S


def build_scale(scale):
    """🏗️ Body, thermal and structure lists and the three drawings of one authored scale."""
    parts, (E, F, Pl) = SCALES[scale]()
    solid_parts = [p for p in parts if not p.get("nosolid")]
    body = [solid_of(p) for p in solid_parts]
    geom = {"elevation": [], "front": [], "plan": []}
    for p in parts:
        for v, key in (("e", "elevation"), ("f", "front"), ("p", "plan")):
            if v in p["views"]:
                geom[key].append(shape_of(p, key))
    for key in geom:
        for k, sh in enumerate(geom[key]):
            if not sh.pop("_fixed", False):
                sh["z"] = round(sh["z"] + k * 1e-4, 5)
    geom["elevation"] += E
    geom["front"] += F
    geom["plan"] += Pl
    return body, thermal_list(scale, solid_parts), structure_list(scale), geom


def mat(mid, en, de, em, sa, rho, k, c, src="literature", ref="incropera-2018", **kw):
    """🧪️ One material."""
    m = {"id": mid, "title": t(en, de), "emissivity": em, "solarAbsorptivity": sa, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
    m.update(kw)
    m.update(source=src, reference=ref)
    return m


MATERIALS = [
    mat("softwood", "Weathered softwood (pallet pine, strength class C16)", "Verwittertes Nadelholz (Palettenkiefer, Festigkeitsklasse C16)", 0.9, 0.65, 470, 0.13, 1600, ref="en-338", elasticModulusPa=8.0e9, strengthPa=16.0e6),
    mat("painted-steel", "Light grey powder-coated sheet steel (RAL 7035), scuffed", "Lichtgrau pulverbeschichtetes Stahlblech (RAL 7035), verschrammt", 0.9, 0.45, 7850, 50, 460, ref="iec-60890", elasticModulusPa=210e9, strengthPa=235e6),
    mat("plinth-steel", "Dark grey powder-coated plinth steel (RAL 7022), chipped", "Dunkelgrau pulverbeschichteter Sockelstahl (RAL 7022), abgeplatzt", 0.9, 0.85, 7850, 50, 460, elasticModulusPa=210e9, strengthPa=235e6),
    mat("galvanised-steel", "Galvanised steel (mounting plate, rails, eyebolts)", "Verzinkter Stahl (Montageplatte, Tragschienen, Ringschrauben)", 0.28, 0.6, 7850, 50, 460, ref="en-10346", elasticModulusPa=210e9, strengthPa=235e6),
    mat("pvc-duct", "Grey slotted PVC wiring duct", "Grauer geschlitzter PVC-Verdrahtungskanal", 0.9, 0.5, 1400, 0.17, 900, ref="en-iso-10456"),
    mat("polymer", "Polyamide and polycarbonate device housings", "Gerätegehäuse aus Polyamid und Polycarbonat", 0.9, 0.5, 1150, 0.25, 1500, ref="en-iso-10456"),
    mat("polyamide", "Grey polyamide cable gland", "Graue Polyamid-Kabelverschraubung", 0.9, 0.5, 1150, 0.25, 1600, ref="en-iso-10456"),
    mat("pvc-cable", "Black PVC-sheathed copper cable, cut", "Schwarz PVC-ummanteltes Kupferkabel, abgeschnitten", 0.92, 0.9, 1500, 0.17, 900, ref="en-iso-10456"),
    mat("transformer-core", "Varnished laminated iron core with copper windings", "Lackierter geblechter Eisenkern mit Kupferwicklungen", 0.85, 0.8, 7650, 30, 470, src="authored-estimate", ref="en-61558"),
]


def layer(lid, en, de, kind, m, th, r, hc, src="authored-estimate", ref="incropera-2018"):
    """🧶️ One thermal layer."""
    return {"id": lid, "title": t(en, de), "kind": kind, "material": m, "thicknessM": th, "resistanceM2KW": r, "heatCapacityJM2K": hc, "source": src, "reference": ref}


AREAS = {"enclosure": 2.75, "door": 1.57, "plinth": 0.44, "roof-fittings": 0.044, "devices": 0.07, "interior-fittings": 3.3, "wiring-ducts": 1.56, "terminals": 0.25, "switchgear": 0.33, "power-supply": 0.19, "controllers": 0.5, "pallet": 2.05}
HIDDEN = t("Inside the closed cabinet behind the door and the side panels; the front elevation shows it when the door swings open.", "Im geschlossenen Schrank hinter Tür und Seitenwänden; die Vorderansicht zeigt es, sobald die Tür aufschwingt.")
REGION_IDS = ["enclosure", "roof-fittings", "door", "plinth", "devices", "interior-fittings", "wiring-ducts", "terminals", "switchgear", "power-supply", "controllers", "pallet"]


def regions():
    """🌡️ The thermal regions with their layers, models and nameplates."""
    R = []

    def reg(rid, en, de, material, length, geometry, sky, layers, hc, ref, kind="surface", model="passive", **kw):
        r = {"id": rid, "title": t(en, de), "kind": kind, "model": model, "material": material}
        if rid in HIDDEN_REGIONS:
            r["hidden"] = HIDDEN
        r.update(areaM2=AREAS[rid], characteristicLengthM=length, geometry=geometry, skyViewFactor=sky, layers=layers, heatCapacityJM2K=hc)
        r.update(kw)
        r.update(source="authored-estimate", reference=ref)
        R.append(r)

    reg("enclosure", "Enclosure body: side, top, bottom and rear sheets", "Schrankkorpus: Seiten-, Dach-, Boden- und Rückwandblech", "painted-steel", 1.8, "vertical-plate", 0.3,
        [layer("sheet", "Powder-coated sheet steel 1.5 mm", "Pulverbeschichtetes Stahlblech 1,5 mm", "metal", "painted-steel", 0.0015, 0.00003, 5420, ref="iec-62208")], 5420, "iec-60890", ratedPowerW=0, ratedPowerBasis="passive")
    reg("roof-fittings", "Five roof cable glands with cut cable stubs and four lifting eyebolts", "Fünf Dachverschraubungen mit Kabelstümpfen und vier Ringschrauben", "polyamide", 0.04, "cylinder", 0.8,
        [], 3000, "iec-62208", ratedPowerW=0, ratedPowerBasis="passive")
    reg("door", "Door leaf with folded edge, removed label ghosts and rivet holes", "Türblatt mit Kantung, Schatten entfernter Schilder und Nietlöchern", "painted-steel", 1.8, "vertical-plate", 0.3,
        [layer("sheet", "Powder-coated sheet steel 2 mm", "Pulverbeschichtetes Stahlblech 2 mm", "metal", "painted-steel", 0.002, 0.00004, 7220, ref="iec-62208")], 7220, "iec-60890", ratedPowerW=0, ratedPowerBasis="passive")
    reg("plinth", "Plinth 100 mm, dark grey sheet steel", "Sockel 100 mm, dunkelgraues Stahlblech", "plinth-steel", 0.1, "vertical-plate", 0.1,
        [layer("sheet", "Powder-coated sheet steel 2 mm", "Pulverbeschichtetes Stahlblech 2 mm", "metal", "plinth-steel", 0.002, 0.00004, 7220, ref="iec-62208")], 7220, "iec-62208", ratedPowerW=0, ratedPowerBasis="passive")
    reg("devices", "Door devices: 7 inch touch panel, three indicator lamps, isolator handle and swing handle", "Türgeräte: 7-Zoll-Touchpanel, drei Leuchtmelder, Hauptschaltergriff und Schwenkhebel", "polymer", 0.14, "vertical-plate", 0.3,
        [layer("housing", "Polycarbonate housing 3 mm", "Polycarbonatgehäuse 3 mm", "polymer", "polymer", 0.003, 0.012, 5175, ref="en-iso-10456")], 5175, "manufacturer-typical", model="operating", operating={"key": "automation", "heatW": 11})
    reg("interior-fittings", "Mounting plate on its two rails, DIN rails and document pocket", "Montageplatte auf ihren zwei Schienen, Tragschienen und Schaltplantasche", "galvanised-steel", 1.7, "vertical-plate", 0.0,
        [layer("plate", "Galvanised steel plate 3 mm", "Verzinkte Stahlplatte 3 mm", "metal", "galvanised-steel", 0.003, 0.00006, 10830, ref="en-10346")], 10830, "iec-60715", ratedPowerW=0, ratedPowerBasis="passive")
    reg("wiring-ducts", "Slotted wiring ducts 40 x 60 mm, two vertical and seven horizontal", "Geschlitzte Verdrahtungskanäle 40 x 60 mm, zwei senkrechte und sieben waagrechte", "pvc-duct", 0.6, "vertical-plate", 0.0,
        [layer("wall", "PVC duct wall 1.5 mm", "PVC-Kanalwand 1,5 mm", "polymer", "pvc-duct", 0.0015, 0.009, 1890, ref="en-iso-10456")], 1890, "en-iso-10456", ratedPowerW=0, ratedPowerBasis="passive")
    reg("terminals", "Two rows of feed-through terminal blocks for the field cables", "Zwei Reihen Durchgangsklemmen für die Feldkabel", "polymer", 0.045, "vertical-plate", 0.0,
        [], 20000, "iec-60715", ratedPowerW=0, ratedPowerBasis="passive")
    reg("switchgear", "Main switch, residual-current device, circuit breakers, contactors, fuses and coupling relays", "Hauptschalter, Fehlerstromschutzschalter, Leitungsschutzschalter, Schütze, Sicherungen und Koppelrelais", "polymer", 0.09, "vertical-plate", 0.0,
        [layer("housing", "Polyamide housing 2 mm", "Polyamidgehäuse 2 mm", "polymer", "polymer", 0.002, 0.008, 3450, ref="en-iso-10456")], 3450, "iec-60890", model="operating", operating={"key": "supply", "heatW": 22})
    reg("power-supply", "Control transformer 230/24 V 400 VA and 24 V DC power supply unit", "Steuertransformator 230/24 V 400 VA und 24-V-DC-Netzgerät", "transformer-core", 0.13, "vertical-plate", 0.0,
        [], 60000, "en-61558", kind="engine", model="operating", operating={"key": "supply", "heatW": 38}, ratedPowerW=400, ratedPowerBasis="electrical-input")
    reg("controllers", "Three DDC automation stations with ten input/output modules", "Drei DDC-Automationsstationen mit zehn Ein-/Ausgangsmodulen", "polymer", 0.11, "vertical-plate", 0.0,
        [layer("housing", "Polycarbonate housing 2 mm", "Polycarbonatgehäuse 2 mm", "polymer", "polymer", 0.002, 0.008, 3450, ref="en-iso-10456")], 3450, "en-iso-16484-2", model="operating", operating={"key": "automation", "heatW": 30})
    reg("pallet", "Half pallet and chocks, weathered softwood", "Halbpalette und Keile, verwittertes Nadelholz", "softwood", 0.1, "horizontal-plate-up", 0.3, [], 16500, "en-iso-13786", ratedPowerW=0, ratedPowerBasis="passive")
    return R


OPERATING = [
    {"id": "supply", "title": t("Mains supply 230 V", "Netzversorgung 230 V"), "levels": [{"v": 0, "title": t("Isolated", "Freigeschaltet")}, {"v": 1, "title": t("Energised (transformer and switchgear losses 60 W)", "Unter Spannung (Verluste von Transformator und Schaltgeräten 60 W)")}]},
    {"id": "automation", "title": t("Automation stations and touch panel", "Automationsstationen und Touchpanel"), "levels": [{"v": 0, "title": t("Off", "Aus")}, {"v": 1, "title": t("Running (41 W)", "In Betrieb (41 W)")}]},
]


def binding(levels, plume):
    """🌬️ A thermal binding of every region and emitter."""
    regs = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in REGION_IDS}
    regs["pallet"] = {"exposedFraction": 0.85, "sunlitFraction": 0, "contact": {"fraction": 0.15, "tempC": 15}}
    regs["plinth"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 15}}
    return {"operating": levels, "regions": regs, "emitters": {"roof-plume": plume}}


OFF = {"supply": 0, "automation": 0}
RUN = {"supply": 1, "automation": 1}
RUNNERS = ["pallet-runner-0", "pallet-runner-1", "pallet-runner-2"]
FEET = ["plinth-front", "plinth-back"]
SLINGS = ["sling-front", "sling-back"]
CABLES = {"id": "field-cables", "kind": "carried", "title": t("Field cables hanging in the roof glands, 12 kg", "In den Dachverschraubungen hängende Feldkabel, 12 kg"), "bone": "cabinet", "x": GLAND_X, "y": 1.9, "fxN": 0, "fyN": -117.7, "source": "authored-estimate", "reference": "manufacturer-typical"}
PLACED = {"carrier": {"dx": 1.0}, "cabinet": {"dy": -YB}}

POSES = [
    {"id": "stored", "title": t("Stored on the half pallet", "Auf der Halbpalette gelagert"),
     "description": t("Isolated, disconnected and taken off its wall: the cabinet stands upright on its plinth between two nailed chocks on a half pallet, the door closed, the field cables cut a hand above the roof glands and the old labels removed.",
                      "Freigeschaltet, abgeklemmt und von der Wand genommen: der Schrank steht aufrecht auf seinem Sockel zwischen zwei angenagelten Keilen auf einer Halbpalette, die Tür geschlossen, die Feldkabel eine Handbreit über den Dachverschraubungen abgeschnitten, die alten Schilder entfernt."),
     "bones": {}, "ground": "authored", "contacts": RUNNERS, "thermal": binding(OFF, 0), "loads": []},
    {"id": "lifted", "title": t("Lifted by the roof eyebolts", "An den Ringschrauben gehoben"),
     "description": t("A four-leg sling in the four roof eyebolts lifts the cabinet 0.3 m off the pallet; pallet and chocks stay on the ground.", "Ein Vierstranggehänge in den vier Ringschrauben des Dachs hebt den Schrank 0,3 m von der Palette; Palette und Keile bleiben am Boden."),
     "bones": {"cabinet": {"dy": 0.3}}, "ground": "authored", "contacts": RUNNERS + SLINGS, "thermal": binding(OFF, 0), "loads": []},
    {"id": "reinstalled", "title": t("Reinstalled and energised", "Wieder eingebaut und unter Spannung"),
     "description": t("Back in a plant room beside its empty pallet, bolted to the floor through the plinth and wired again: the transformer feeds the automation stations and the touch panel, about 100 W of losses warm the enclosure a few kelvin above the room.",
                      "Wieder in einem Technikraum neben seiner leeren Palette, durch den Sockel am Boden verschraubt und neu verdrahtet: der Transformator speist Automationsstationen und Touchpanel, rund 100 W Verlustwärme erwärmen das Gehäuse einige Kelvin über den Raum."),
     "bones": PLACED, "ground": "authored", "contacts": RUNNERS + FEET, "thermal": binding(RUN, 1), "loads": [CABLES]},
    {"id": "reinstalled-open", "title": t("Reinstalled, door open for service", "Wieder eingebaut, Tür für die Wartung offen"),
     "description": t("The door stands open at 110 degrees on its left-hand hinges and shows the mounting plate with switchgear, transformer, automation stations, input/output modules and terminal rows; the plant keeps running.",
                      "Die Tür steht an ihren linken Scharnieren 110 Grad offen und zeigt die Montageplatte mit Schaltgeräten, Transformator, Automationsstationen, Ein-/Ausgangsmodulen und Klemmenreihen; die Anlage läuft weiter."),
     "bones": dict(PLACED, door={"twistDeg": 110}), "ground": "authored", "contacts": RUNNERS + FEET, "thermal": binding(RUN, 0), "loads": [CABLES]},
    {"id": "reinstalled-off", "title": t("Reinstalled, isolated", "Wieder eingebaut, freigeschaltet"),
     "description": t("Reinstalled and wired, the main switch is off: every surface is at room temperature.", "Wieder eingebaut und verdrahtet, der Hauptschalter ist aus: alle Flächen haben Raumtemperatur."),
     "bones": PLACED, "ground": "authored", "contacts": RUNNERS + FEET, "thermal": binding(OFF, 0), "loads": [CABLES]},
]

CLIPS = [
    {"id": "lift", "title": t("Lift off the pallet", "Von der Palette heben"),
     "description": t("A hoist takes the cabinet up by its four roof eyebolts and lifts it 0.3 m clear of the pallet and chocks within six seconds.", "Ein Hebezeug nimmt den Schrank an seinen vier Ringschrauben auf und hebt ihn innerhalb von sechs Sekunden 0,3 m über Palette und Keile."),
     "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in RUNNERS + SLINGS],
     "phases": [{"id": "lift", "fromS": 0, "toS": 6, "title": t("Lifting", "Heben")}],
     "events": [{"t": 0, "kind": "contact-off", "title": t("Plinth leaves the pallet deck", "Sockel verlässt das Palettendeck"), "target": "cabinet"}, {"t": 6, "kind": "motion", "title": t("Cabinet hangs clear", "Schrank hängt frei"), "target": "cabinet"}],
     "tracks": []},
    {"id": "open-door", "title": t("Open and close the door", "Tür öffnen und schließen"),
     "description": t("On the reinstalled, running cabinet the swing handle is turned, the door swings open to 110 degrees within two seconds, stays open for the look at the automation stations and closes again.",
                      "Am wieder eingebauten, laufenden Schrank wird der Schwenkhebel gedreht, die Tür schwingt innerhalb von zwei Sekunden auf 110 Grad auf, bleibt für den Blick auf die Automationsstationen offen und schließt wieder."),
     "durationS": 8, "fps": 25, "loop": True, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 0.5, "pose": "reinstalled", "ease": "smooth"}, {"t": 2.5, "pose": "reinstalled-open", "ease": "smooth"}, {"t": 5.5, "pose": "reinstalled-open", "ease": "smooth"}, {"t": 7.5, "pose": "reinstalled", "ease": "smooth"}, {"t": 8, "pose": "reinstalled", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in RUNNERS + FEET],
     "phases": [{"id": "opening", "fromS": 0, "toS": 2.5, "title": t("Opening", "Öffnen")}, {"id": "open", "fromS": 2.5, "toS": 5.5, "title": t("Open", "Offen")}, {"id": "closing", "fromS": 5.5, "toS": 8, "title": t("Closing", "Schließen")}],
     "events": [{"t": 0.5, "kind": "motion", "title": t("Latch released", "Verschluss gelöst"), "target": "door"}, {"t": 7.5, "kind": "motion", "title": t("Door latched", "Tür verriegelt"), "target": "door"}],
     "tracks": []},
]


def anchors():
    """📍️ Ground contacts of the pallet, the plinth edges, the two sling points and the plume source."""
    A = []
    for i, x in enumerate(PX):
        A.append({"id": f"pallet-runner-{i}", "bone": "pallet", "x": x, "y": 0, "z": 0, "kind": "contact", "title": t(f"Pallet runner {i + 1} on the ground", f"Palettenkufe {i + 1} am Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.1, "footprintWidthM": 0.8, "frictionCoefficient": 0.5})
    A.append({"id": "plinth-front", "bone": "cabinet", "x": 0.14, "y": 0, "z": 0, "kind": "contact", "title": t("Front edge of the plinth", "Vorderkante des Sockels"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.02, "footprintWidthM": 0.8, "frictionCoefficient": 0.4})
    A.append({"id": "plinth-back", "bone": "cabinet", "x": -0.14, "y": 0, "z": 0, "kind": "contact", "title": t("Back edge of the plinth", "Hinterkante des Sockels"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.02, "footprintWidthM": 0.8, "frictionCoefficient": 0.4})
    A.append({"id": "sling-front", "bone": "cabinet", "x": 0.085, "y": 1.9, "z": 0, "kind": "support", "title": t("Front pair of roof eyebolts", "Vorderes Ringschraubenpaar im Dach"), "support": "pin", "footprintLengthM": 0.04, "footprintWidthM": 0.72})
    A.append({"id": "sling-back", "bone": "cabinet", "x": -0.085, "y": 1.9, "z": 0, "kind": "support", "title": t("Back pair of roof eyebolts", "Hinteres Ringschraubenpaar im Dach"), "support": "pin", "footprintLengthM": 0.04, "footprintWidthM": 0.72})
    A.append({"id": "roof-top", "bone": "cabinet", "x": 0.03, "y": 1.9, "z": 0, "kind": "emitter", "title": t("Roof sheet above the warm interior", "Dachblech über dem warmen Innenraum")})
    return A


PALLET_KG = round(470 * (3 * 0.8 * 0.1 * 0.022 + 9 * 0.1 * 0.1 * 0.078 + 3 * 0.6 * 0.1 * 0.022 + 5 * 0.8 * 0.1 * 0.022 + 2 * 0.04 * 0.04 * 0.76), 2)
SHELL_KG = round(7850 * 0.0015 * (2 * 0.275 * 1.8 + 2 * 0.8 * 0.275 + 0.8 * 1.8), 1)
PLATE_KG = round(7850 * 0.003 * 0.7 * 1.7, 1)
CABINET_KG = round(SHELL_KG + PLATE_KG + 8.0 + 6.0 + 26.5, 1)
DOOR_KG = round(7850 * 0.002 * (0.8 * 1.8 + 2 * (0.8 + 1.8) * 0.025) + 3.0 + 2.0, 1)
RIG = {"kind": "mechanical", "root": "pallet", "bones": [
    {"id": "pallet", "parent": None, "title": t("Half pallet with chocks", "Halbpalette mit Keilen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.3, "joint": {"type": "fixed"},
     "mass": {"kg": PALLET_KG, "comX": PALLET_COM[0], "comY": PALLET_COM[1], "distribution": "point", "source": "authored-estimate", "reference": "en-338"},
     "section": {"areaM2": 0.011, "secondMomentM4": 4.44e-7, "extremeFibreM": 0.011, "material": "softwood", "title": t("Five deck boards 100 x 22 mm", "Fünf Deckbretter 100 x 22 mm")}},
    {"id": "carrier", "parent": "pallet", "title": t("Placement carrier (massless, sets the cabinet beside the pallet)", "Platzierungsträger (masselos, setzt den Schrank neben die Palette)"), "x": 0, "y": YB, "angleDeg": 0, "lengthM": 0,
     "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.5}},
    {"id": "cabinet", "parent": "carrier", "title": t("Enclosure body on its plinth with mounting plate and devices", "Schrankkorpus auf seinem Sockel mit Montageplatte und Geräten"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.15,
     "joint": {"type": "prismatic", "axisDeg": 90, "minM": -YB, "maxM": 0.6},
     "mass": {"kg": CABINET_KG, "comX": CAB_COM[0], "comY": CAB_COM[1], "distribution": "point", "source": "authored-estimate", "reference": "manufacturer-typical"},
     "section": {"areaM2": 0.000825, "secondMomentM4": 5.2e-6, "extremeFibreM": 0.1375, "material": "painted-steel", "title": t("Two side walls 275 x 1.5 mm", "Zwei Seitenwände 275 x 1,5 mm")}},
    {"id": "door", "parent": "cabinet", "title": t("Door on its three left-hand hinges", "Tür an ihren drei linken Scharnieren"), "x": 0.15, "y": 0.1, "z": 0.4, "angleDeg": 90, "lengthM": 1.8,
     "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": 130},
     "mass": {"kg": DOOR_KG, "comX": DOOR_COM[0], "comY": DOOR_COM[1], "distribution": "point", "source": "authored-estimate", "reference": "manufacturer-typical"},
     "section": {"areaM2": 0.0016, "secondMomentM4": 8.5e-8, "extremeFibreM": 0.0125, "material": "painted-steel", "title": t("Door sheet 800 x 2 mm with 25 mm folded edge", "Türblech 800 x 2 mm mit 25 mm Kantung")}},
    {"id": "door-face", "parent": "door", "title": t("Outer face of the door with its fittings and marks (touch panel, lamps, isolator, swing handle, label ghosts, rivet holes)", "Außenseite der Tür mit ihren Anbauten und Spuren (Touchpanel, Leuchtmelder, Hauptschalter, Schwenkhebel, Schilderschatten, Nietlöcher)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "door-inside", "parent": "door", "title": t("Document pocket on the inner door face", "Schaltplantasche auf der Türinnenseite"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
]}

REFS = [
    {"id": "manufacturer-typical", "citation": "Class-typical values, from general knowledge and not from an opened catalogue, of free-standing single-door sheet-steel enclosures 800 x 1800 x 300 mm with 100 mm plinth of the 2000 to 2015 generation: body 1.5 mm, door 2.0 mm, mounting plate 3.0 mm galvanised, RAL 7035, four M12 roof eyebolts, 130 degree hinges, empty mass 95 to 110 kg; fitted building automation cabinets of this size 130 to 150 kg. Values rounded to the class, not those of one product."},
    {"id": "iec-62208", "citation": "IEC 62208:2011 (EN 62208) Empty enclosures for low-voltage switchgear and controlgear assemblies, general requirements (lifting, static loads, sheet-steel enclosures)."},
    {"id": "iec-61439-1", "citation": "IEC 61439-1:2020 Low-voltage switchgear and controlgear assemblies, part 1: general rules (temperature-rise limits, rated values on the nameplate)."},
    {"id": "iec-60890", "citation": "IEC TR 60890:2022 A method of temperature-rise verification of low-voltage switchgear and controlgear assemblies by calculation (effective cooling surface, air temperature rise inside enclosures; heat transfer of painted sheet steel about 5.5 W/m2K)."},
    {"id": "iec-60715", "citation": "IEC 60715:2017 Dimensions of low-voltage switchgear and controlgear, standardized mounting on rails (top-hat rail TH 35-7.5)."},
    {"id": "en-61558", "citation": "EN 61558-2-2:2007 Safety of power transformers, control transformers; typical 400 VA control transformer 230/24 V: about 120 x 100 x 110 mm, 6.5 kg, losses about 9 % at rated load."},
    {"id": "en-iso-16484-2", "citation": "EN ISO 16484-2:2004 Building automation and control systems (BACS), part 2: hardware (automation stations, input/output modules, operator panels in control cabinets); VDI 3814 Blatt 1:2019 for the planning of building automation."},
    {"id": "din-43880", "citation": "DIN 43880:1988 Built-in equipment for electrical installations, overall dimensions (modular width 17.5 to 18 mm, device height 90 mm, depth 70 mm)."},
    {"id": "epal-half-pallet", "citation": "EPAL half pallet (EPAL 6) 800 x 600 x 144 mm with nine blocks, three bottom boards, three stringer boards and five deck boards of 22 mm; construction after EN 13698-1:2003; mass about 9.5 to 12 kg."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C16 mean density 370 kg/m3 dry (pallet pine at 15 to 20 % moisture about 470 kg/m3), E0,mean 8 GPa, fm,k 16 MPa."},
    {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products (galvanised mounting plate and rails); weathered zinc emissivity about 0.25 to 0.3."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (PVC 0.17 W/mK, polyamide 0.25 W/mK, softwood 0.13 W/mK; steel 50 W/mK)."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics (effective storage depth of exposed timber faces)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities of painted and galvanised metals and polymers, natural convection from vertical plates)."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (line groups)."},
    {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for areas on cuts and sections (timber grain hatch)."},
]

PENS = {50: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": 0.1, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
GRAIN = {"id": "grain", "title": t("Timber, grain along the boards", "Holz, Faser längs der Bretter"), "pattern": "lines", "angleDeg": 90, "spacingMm": 0.6, "penMm": 0.1}
HATCHES = {50: [GRAIN], 100: [], 200: [], 500: []}

DECISIONS = {
    50: {
        "silhouette": t("Side elevation 12 x 42 mm on paper: the 300 mm deep enclosure side with its folds, the 25 mm door edge with touch panel, lamp, isolator knob and swing handle standing proud, the dark plinth, glands with cut cable stubs and two lifting eyes on the roof, the half pallet with boards, blocks and chocks below. Front elevation 16 x 42 mm: the closed door with touch panel, three indicator lamps, isolator, swing handle, the ghosts and rivet holes of the removed labels; behind it, shown when the door swings, the mounting plate with ducts, rails and every device row. Plan 12 x 16 mm: roof with five glands, four eyes, the door with its devices and the deck boards around.",
                        "Seitenansicht 12 x 42 mm auf Papier: die 300 mm tiefe Schrankseite mit ihren Kantungen, die 25 mm starke Türkante mit vorstehendem Touchpanel, Leuchtmelder, Hauptschalterknauf und Schwenkhebel, der dunkle Sockel, auf dem Dach Verschraubungen mit Kabelstümpfen und zwei Ringschrauben, unten die Halbpalette mit Brettern, Klötzen und Keilen. Vorderansicht 16 x 42 mm: die geschlossene Tür mit Touchpanel, drei Leuchtmeldern, Hauptschalter, Schwenkhebel, den Schatten und Nietlöchern der entfernten Schilder; dahinter, sichtbar beim Aufschwingen, die Montageplatte mit Kanälen, Schienen und allen Gerätereihen. Grundriss 12 x 16 mm: Dach mit fünf Verschraubungen, vier Ringschrauben, die Tür mit ihren Geräten und ringsum die Deckbretter."),
        "retained": t("Every board, block and chock of the pallet; plinth, enclosure shell with rear sheet, door leaf; five glands with cable stubs, four eyebolts; two plate rails, mounting plate, nine ducts, six rails, two terminal rows, ten input/output modules, coupling relays, three automation stations, transformer, power supply unit, fuse terminals, main switch, residual-current device, breakers, contactors, fuse holders, document pocket; touch panel with screen, three lamps, isolator plate and knob, swing handle.",
                      "Jedes Brett, jeder Klotz und Keil der Palette; Sockel, Schrankkorpus mit Rückwand, Türblatt; fünf Verschraubungen mit Kabelstümpfen, vier Ringschrauben; zwei Plattenschienen, Montageplatte, neun Kanäle, sechs Schienen, zwei Klemmenreihen, zehn Ein-/Ausgangsmodule, Koppelrelais, drei Automationsstationen, Transformator, Netzgerät, Sicherungsklemmen, Hauptschalter, Fehlerstromschutzschalter, Leitungsschutzschalter, Schütze, Sicherungshalter, Schaltplantasche; Touchpanel mit Bildschirm, drei Leuchtmelder, Hauptschalterplatte und -knauf, Schwenkhebel."),
        "merged": t("The eight breakers are one block with pole lines, each terminal row is one strip, the door is a 25 mm leaf that stands for sheet, folded edge and stiffening frame.", "Die acht Leitungsschutzschalter sind ein Block mit Pollinien, jede Klemmenreihe ist ein Streifen, die Tür ist ein 25-mm-Blatt für Blech, Kantung und Versteifungsrahmen."),
        "omitted": t("Wiring inside the ducts, hinges (concealed), door seal, earthing straps and screws.", "Verdrahtung in den Kanälen, Scharniere (verdeckt), Türdichtung, Erdungsbänder und Schrauben."),
        "thinElements": t("The 1.5 mm rear sheet, the 3 mm mounting plate and the screen face are declared sheets; the shell and the plinth are hollow with their true 1.5 and 2 mm walls.", "Die 1,5-mm-Rückwand, die 3-mm-Montageplatte und die Bildschirmfläche sind erklärte Bleche; Korpus und Sockel sind hohl mit ihren wahren Wänden von 1,5 und 2 mm."),
        "hatching": t("Grain lines on the deck boards in plan (DIN ISO 128-50).", "Faserlinien auf den Deckbrettern im Grundriss (DIN ISO 128-50)."),
        "styles": t("Outline 0.25 mm, details 0.13 mm; light grey enclosure, dark plinth and handles, mid-grey weathered pallet.", "Kontur 0,25 mm, Details 0,13 mm; lichtgrauer Schrank, dunkler Sockel und Griffe, mittelgraue verwitterte Palette."),
        "overlays": t("Every part is its own cell so that the thermal view colours enclosure, door, door devices, plinth and pallet apart; door parts carry solid placements and swing with the door in all three views; in the front view every fitting of the outer face has the piece of the leaf behind it as a shape of its own outline on the door bone, while leaf face and fittings lie together on the bone of the outer face, so that the leaf hides the fittings of the outer face once the door is open beyond a right angle and the pocket of the inner face shows.", "Jedes Teil ist eine eigene Zelle, damit die Thermoansicht Korpus, Tür, Türgeräte, Sockel und Palette getrennt einfärbt; Türteile tragen Körperplatzierungen und schwingen in allen drei Ansichten mit der Tür; in der Vorderansicht hat jeder Anbau der Außenseite das Stück Türblatt hinter sich als Form mit seinem eigenen Umriss auf dem Türknochen, während Blattfläche und Anbauten gemeinsam auf dem Knochen der Außenseite liegen, damit das Blatt die Anbauten der Außenseite verdeckt, sobald die Tür über den rechten Winkel hinaus offen ist, und die Tasche der Innenseite erscheint."),
    },
    100: {
        "silhouette": t("Side elevation 6 x 21 mm: enclosure side, door edge with isolator and handle, plinth, glands and eye lugs, pallet. Front 8 x 21 mm: door with touch panel, lamp strip, isolator and handle; behind it plate, ducts and device rows. Plan 6 x 8 mm: roof, glands, lugs, door, deck boards.",
                        "Seitenansicht 6 x 21 mm: Schrankseite, Türkante mit Hauptschalter und Griff, Sockel, Verschraubungen und Hebeösen, Palette. Vorderansicht 8 x 21 mm: Tür mit Touchpanel, Leuchtmelderstreifen, Hauptschalter und Griff; dahinter Platte, Kanäle und Gerätereihen. Grundriss 6 x 8 mm: Dach, Verschraubungen, Ösen, Tür, Deckbretter."),
        "retained": t("Pallet boards, blocks and chocks, plinth, shell, rear sheet, door, glands, eye lugs, mounting plate, ducts, terminal rows, input/output row, relays, three automation stations, transformer, power supply unit, fuse terminals, two switchgear rows, document pocket, isolator, swing handle.",
                      "Palettenbretter, Klötze und Keile, Sockel, Korpus, Rückwand, Tür, Verschraubungen, Hebeösen, Montageplatte, Kanäle, Klemmenreihen, Ein-/Ausgangsreihe, Relais, drei Automationsstationen, Transformator, Netzgerät, Sicherungsklemmen, zwei Schaltgerätereihen, Schaltplantasche, Hauptschalter, Schwenkhebel."),
        "merged": t("Gland and cable stub are one 60 mm cylinder, each eyebolt a 16 mm lug, the ten input/output modules one row, switchgear two rows, isolator plate and knob one block; the devices reach back to the plate because the 7.5 mm rails are left out.",
                    "Verschraubung und Kabelstumpf sind ein 60-mm-Zylinder, jede Ringschraube eine 16-mm-Öse, die zehn Ein-/Ausgangsmodule eine Reihe, die Schaltgeräte zwei Reihen, Hauptschalterplatte und -knauf ein Block; die Geräte reichen bis zur Platte, weil die 7,5-mm-Schienen entfallen."),
        "omitted": t("DIN rails, the three lamps as bodies (12 mm proud; drawn as one strip on the door), screen face, pole lines, small label ghosts, rivet holes, scuffs and the plinth chip.", "Tragschienen, die drei Leuchtmelder als Körper (12 mm vorstehend; als ein Streifen auf der Tür gezeichnet), Bildschirmfläche, Pollinien, kleine Schilderschatten, Nietlöcher, Schrammen und die Sockelabplatzung."),
        "thinElements": t("Rear sheet and mounting plate stay declared sheets; the 8 mm touch panel is a declared texture sheet on the door.", "Rückwand und Montageplatte bleiben erklärte Bleche; das 8-mm-Touchpanel ist ein erklärtes Texturblech auf der Tür."),
        "hatching": t("No hatch at this scale.", "Keine Schraffur in diesem Maßstab."),
        "styles": t("Outline 0.25 mm, three detail lines 0.13 mm.", "Kontur 0,25 mm, drei Detaillinien 0,13 mm."),
        "overlays": t("One cell per part as at 1:50.", "Eine Zelle je Teil wie bei 1:50."),
    },
    200: {
        "silhouette": t("Side elevation 3 x 10.5 mm: enclosure block, door strip with the isolator, plinth, gland row and the pallet as deck on blocks. Front 4 x 10.5 mm: door with touch panel and isolator; behind it one band per rail. Plan 3 x 4 mm: roof with gland row, door, deck.",
                        "Seitenansicht 3 x 10,5 mm: Schrankblock, Türstreifen mit Hauptschalter, Sockel, Verschraubungsreihe und die Palette als Deck auf Klötzen. Vorderansicht 4 x 10,5 mm: Tür mit Touchpanel und Hauptschalter; dahinter ein Band je Schiene. Grundriss 3 x 4 mm: Dach mit Verschraubungsreihe, Tür, Deck."),
        "retained": t("Deck, nine blocks, chocks, plinth, shell, rear wall, door, gland row, two terminal bands, input/output band, controller band, power block, switchgear band, touch panel, isolator.", "Deck, neun Klötze, Keile, Sockel, Korpus, Rückwand, Tür, Verschraubungsreihe, zwei Klemmenbänder, Ein-/Ausgangsband, Reglerband, Netzteilblock, Schaltgeräteband, Touchpanel, Hauptschalter."),
        "merged": t("Deck and stringer boards are one 44 mm deck and the bottom boards are merged into the blocks; shell walls, rear wall and door are typified at 30 mm; the five glands are one row block; every rail is one band, transformer and power supply unit one block.",
                    "Deck- und Querbretter sind ein 44-mm-Deck, die Bodenbretter sind in die Klötze einbezogen; Korpuswände, Rückwand und Tür sind auf 30 mm typisiert; die fünf Verschraubungen sind ein Reihenblock; jede Schiene ist ein Band, Transformator und Netzgerät ein Block."),
        "omitted": t("Eyebolts, swing handle, lamps, horizontal ducts, plate rails, document pocket and all detail strokes.", "Ringschrauben, Schwenkhebel, Leuchtmelder, waagrechte Kanäle, Plattenschienen, Schaltplantasche und alle Detailstriche."),
        "thinElements": t("The 8 mm touch panel is a declared texture sheet; the walls are widened from 1.5 mm to 30 mm.", "Das 8-mm-Touchpanel ist ein erklärtes Texturblech; die Wände sind von 1,5 mm auf 30 mm verbreitert."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm only.", "Nur Kontur 0,18 mm."),
        "overlays": t("One cell per mass.", "Eine Zelle je Masse."),
    },
    500: {
        "silhouette": t("Side elevation 1.2 x 4.1 mm: the tall narrow cabinet block with its door strip on the dark plinth, on a deck over three runners. Front 1.6 x 4.1 mm: door over the plinth and the pallet edge. Plan 1.2 x 1.6 mm: roof, door strip and the deck showing front and back.",
                        "Seitenansicht 1,2 x 4,1 mm: der hohe schmale Schrankblock mit Türstreifen auf dem dunklen Sockel, auf einem Deck über drei Kufen. Vorderansicht 1,6 x 4,1 mm: Tür über Sockel und Palettenkante. Grundriss 1,2 x 1,6 mm: Dach, Türstreifen und das vorn und hinten vorstehende Deck."),
        "retained": t("Height, width and depth of the cabinet, the plinth, the door as its own leaf that still swings, the pallet as deck and runners.", "Höhe, Breite und Tiefe des Schranks, der Sockel, die Tür als eigenes, weiterhin schwingendes Blatt, die Palette als Deck und Kufen."),
        "merged": t("Enclosure and contents are one block; the five glands with their cable stubs one row block; blocks and bottom boards are three runners; deck and stringer boards one 44 mm deck.", "Korpus und Inhalt sind ein Block; die fünf Verschraubungen mit Kabelstümpfen ein Reihenblock; Klötze und Bodenbretter sind drei Kufen; Deck- und Querbretter ein 44-mm-Deck."),
        "omitted": t("Eyebolts, chocks, the single door devices (one dark patch stands for them) and the interior.", "Ringschrauben, Keile, die einzelnen Türgeräte (ein dunkles Feld steht für sie) und das Innere."),
        "thinElements": t("The door leaf is widened from 25 mm to 50 mm (0.1 mm on paper) out of the depth of the block, so the 300 mm depth stays true; the gland row is widened from 33 mm to 75 mm and the plinth is drawn 120 mm high instead of 100 mm so that it prints.", "Das Türblatt ist von 25 mm auf 50 mm (0,1 mm auf Papier) aus der Blocktiefe heraus verbreitert, die Tiefe von 300 mm bleibt damit wahr; die Verschraubungsreihe ist von 33 mm auf 75 mm verbreitert und der Sockel 120 statt 100 mm hoch gezeichnet, damit er druckt."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm only.", "Nur Kontur 0,18 mm."),
        "overlays": t("One cell per mass.", "Eine Zelle je Masse."),
    },
}

VOL_DECISIONS = {
    50: [t("Body: every part as it is: the half pallet board by board with nine blocks and two nailed chocks, the plinth and the enclosure shell hollow with their true 2 and 1.5 mm walls, rear sheet, door leaf on its own bone, five glands with cut cable stubs and four eyebolts with bores on the roof, the mounting plate with ducts, rails and each device; the door devices, the four label ghosts as 0.4 mm plates of unfaded paint, two rivet holes on the bone of the outer door face, the document pocket on the bone of the inner face; two scuffs on the right side sheet and a chip of bare steel on the plinth front as 0.4 mm texture solids.",
           "Körper: jedes Teil, wie es ist: die Halbpalette Brett für Brett mit neun Klötzen und zwei angenagelten Keilen, Sockel und Schrankkorpus hohl mit ihren wahren Wänden von 2 und 1,5 mm, Rückwand, Türblatt auf eigenem Knochen, auf dem Dach fünf Verschraubungen mit Kabelstümpfen und vier Ringschrauben mit Bohrung, die Montageplatte mit Kanälen, Schienen und jedem Gerät; die Türgeräte, die vier Schilderschatten als 0,4-mm-Platten unverblichenen Lacks, zwei Nietlöcher auf dem Knochen der Türaußenseite, die Schaltplantasche auf dem Knochen der Innenseite; zwei Schrammen auf dem rechten Seitenblech und eine Abplatzung mit blankem Stahl an der Sockelfront als 0,4-mm-Texturkörper."),
         t("Thermal: outer surfaces are references to the body solids, the contents of the closed cabinet are hidden regions with their own solids, a thin disc on the roof is the outlet of the warm-air plume. Structure: deck boards are the pallet member, stringer boards and blocks its joints, the bottom boards the supports; the two side walls are the member of the cabinet between the plinth joint and the eyebolt joints; the door leaf hangs on three hinge joints.",
           "Thermik: Außenflächen sind Verweise auf die Körper, der Inhalt des geschlossenen Schranks sind verdeckte Regionen mit eigenen Körpern, eine dünne Scheibe auf dem Dach ist der Auslass der Warmluftfahne. Tragwerk: die Deckbretter sind das Palettenglied, Querbretter und Klötze seine Knoten, die Bodenbretter die Auflager; die zwei Seitenwände sind das Glied des Schranks zwischen Sockelknoten und Ringschraubenknoten; das Türblatt hängt an drei Scharnierknoten.")],
    100: [t("Body: a new model for the 15 mm feature: gland and stub are one cylinder, eyebolts are 16 mm lugs, rails are left out and the devices reach to the plate, the input/output modules are one row, the switchgear two rows, the isolator one block, the lamps are left out, the touch panel is a texture sheet.",
            "Körper: ein neues Modell für das Merkmal von 15 mm: Verschraubung und Stumpf sind ein Zylinder, Ringschrauben sind 16-mm-Ösen, die Schienen entfallen und die Geräte reichen bis zur Platte, die Ein-/Ausgangsmodule sind eine Reihe, die Schaltgeräte zwei Reihen, der Hauptschalter ein Block, die Leuchtmelder entfallen, das Touchpanel ist ein Texturblech."),
          t("Thermal and structure as at 1:50 on the solids of this scale, with two hinge joints, two eye joints and six block joints.", "Thermik und Tragwerk wie bei 1:50 auf den Körpern dieses Maßstabs, mit zwei Scharnierknoten, zwei Ösenknoten und sechs Klotzknoten.")],
    200: [t("Body: a new abstraction for the 30 mm feature: a 44 mm deck on nine blocks, a solid plinth, shell walls, rear wall and door typified at 30 mm, the glands one row block, one band per rail inside, the isolator a block and the touch panel a texture sheet.",
            "Körper: eine neue Abstraktion für das Merkmal von 30 mm: ein 44-mm-Deck auf neun Klötzen, ein voller Sockel, Korpuswände, Rückwand und Tür auf 30 mm typisiert, die Verschraubungen ein Reihenblock, innen ein Band je Schiene, der Hauptschalter ein Block und das Touchpanel ein Texturblech."),
          t("Structure: the deck is the pallet member, the three middle blocks the supports; two 30 mm side walls are the cabinet member on the plinth joint, the door hangs on two hinge joints.", "Tragwerk: das Deck ist das Palettenglied, die drei mittleren Klötze die Auflager; zwei 30-mm-Seitenwände sind das Schrankglied auf dem Sockelknoten, die Tür hängt an zwei Scharnierknoten.")],
    500: [t("Body: the model is already minimal for the 75 mm feature: three runners, deck, plinth, one cabinet block and the door leaf widened to 50 mm; the five roof glands with their stubs are one row block 60 mm high and widened to 75 mm; the eyebolts are left out.",
            "Körper: das Modell ist für das Merkmal von 75 mm bereits minimal: drei Kufen, Deck, Sockel, ein Schrankblock und das auf 50 mm verbreiterte Türblatt; die fünf Dachverschraubungen mit ihren Stümpfen sind ein 60 mm hoher, auf 75 mm verbreiterter Reihenblock; die Ringschrauben entfallen."),
          t("Thermal: the hidden contents are four blocks inside the cabinet block, the door devices one patch on the door. Structure: deck on three runner supports, two 75 mm side walls on the plinth joint, the door on one hinge joint.", "Thermik: der verdeckte Inhalt sind vier Blöcke im Schrankblock, die Türgeräte ein Feld auf der Tür. Tragwerk: Deck auf drei Kufenauflagern, zwei 75-mm-Seitenwände auf dem Sockelknoten, die Tür an einem Scharnierknoten.")],
}

TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("used", "used", "gebraucht"), ("hvac", "HVAC", "HLK"), ("controls", "controls", "Bedienelemente"), ("electrical", "electrical", "Elektro"),
        ("control-cabinet", "control cabinet", "Schaltschrank"), ("building-automation", "building automation", "Gebäudeautomation"), ("sheet-steel", "sheet steel", "Stahlblech"), ("door", "door", "Tür"), ("pallet", "pallet", "Palette")]


def main():
    """✍️ Writes the asset document."""
    reps, vols = {}, {}
    for sc in (50, 100, 200, 500):
        body, thermal, structure, geom = build_scale(sc)
        reps[str(sc)] = {"status": "authored", "denominator": sc, "validRange": {"minDenominator": RANGES[sc][0], "maxDenominator": RANGES[sc][1]}, "pens": PENS[sc], "hatches": HATCHES[sc], "geometry": geom, "decisions": DECISIONS[sc]}
        vols[str(sc)] = {"status": "authored", "denominator": sc, "body": body, "thermal": thermal, "structure": structure, "decisions": VOL_DECISIONS[sc]}
        print(f"[DEBUG] 1:{sc} body {len(body)} thermal {len(thermal)} structure {len(structure)} 2D {[len(v) for v in geom.values()]}")
    total = round(PALLET_KG + CABINET_KG + DOOR_KG, 2)
    asset = {
        "id": "used-control-cabinet", "category": "components",
        "title": t("Used Building Automation Control Cabinet", "Gebrauchter MSR-Schaltschrank"),
        "summary": t("A dismantled floor-standing building automation control cabinet of 800 x 300 x 1800 mm on a 100 mm plinth, %.0f kg, as a reuse dealer offers it: light grey sheet steel with scuffs, the door with touch panel, three indicator lamps, isolator and the ghosts and rivet holes of removed labels, the field cables cut above the roof glands, inside DIN rails with switchgear, a 400 VA control transformer, three automation stations, input/output modules and terminal rows; it stands between two chocks on a half pallet, is lifted by its four roof eyebolts and, reinstalled and energised, gives off about 100 W; its door swings open to 110 degrees." % (CABINET_KG + DOOR_KG),
                     "Ein ausgebauter MSR-Standschaltschrank der Gebäudeautomation von 800 x 300 x 1800 mm auf 100 mm Sockel, %.0f kg, wie ihn ein Wiederverwendungshändler anbietet: lichtgraues Stahlblech mit Schrammen, die Tür mit Touchpanel, drei Leuchtmeldern, Hauptschalter sowie den Schatten und Nietlöchern entfernter Schilder, die Feldkabel über den Dachverschraubungen abgeschnitten, innen Tragschienen mit Schaltgeräten, einem 400-VA-Steuertransformator, drei Automationsstationen, Ein-/Ausgangsmodulen und Klemmenreihen; er steht zwischen zwei Keilen auf einer Halbpalette, wird an seinen vier Ringschrauben gehoben und gibt wieder eingebaut und unter Spannung rund 100 W ab; seine Tür schwingt bis 110 Grad auf." % (CABINET_KG + DOOR_KG)),
        "tags": [{"id": i, "title": t(en, de)} for i, en, de in TAGS],
        "provenance": {"author": "Semio staffage component authors (used and reclaimed completion, row 72)", "method": "handcrafted", "created": "2026-12-23", "references": REFS,
                       "notes": t("Enclosure 800 mm wide, 300 mm deep, 1800 mm high on a 100 mm plinth; body %.1f kg with mounting plate and devices, door %.1f kg; half pallet 800 x 600 x 144 mm, %.1f kg with chocks; dimensions, masses and losses are class-typical authored estimates, nothing is measured; no maker, logo or type-plate text is shown. Standards and literature are cited from general knowledge; the documents were not opened for this model." % (CABINET_KG, DOOR_KG, PALLET_KG),
                                  "Schrank 800 mm breit, 300 mm tief, 1800 mm hoch auf 100 mm Sockel; Korpus %s kg mit Montageplatte und Geräten, Tür %s kg; Halbpalette 800 x 600 x 144 mm, %s kg mit Keilen; Abmessungen, Massen und Verluste sind klassentypische Schätzwerte, nichts ist gemessen; weder Hersteller noch Logo oder Typenschildtext sind dargestellt. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet." % tuple(("%.1f" % v).replace(".", ",") for v in (CABINET_KG, DOOR_KG, PALLET_KG)))},
        "dimensions": {"heightM": 2.104, "widthM": 0.6, "depthM": 0.8, "massKg": total},
        "materials": MATERIALS, "rig": RIG, "anchors": anchors(), "representations": reps, "symbols": [], "poses": POSES, "clips": CLIPS,
        "thermal": {"environment": {"airTempC": 15, "meanRadiantTempC": 15, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
                    "passengers": [], "operating": OPERATING, "regions": regions(),
                    "emitters": [{"id": "roof-plume", "kind": "plume", "title": t("Warm air rising from the roof of the energised cabinet", "Warme Luft, die vom Dach des Schranks unter Spannung aufsteigt"), "anchor": "roof-top", "directionDeg": 90, "diameterM": 0.16, "region": "enclosure", "source": "authored-estimate", "reference": "iec-60890"}],
                    "assumptions": [t("A dealer hall or plant room at 15 degC: stored and isolated every surface is at room temperature; energised, the transformer and power supply unit lose about 38 W, the switchgear 22 W, the automation stations 30 W and the door devices 11 W, in all about 100 W that leave through the closed sheet-steel enclosure without a fan (IEC TR 60890).",
                                      "Eine Händlerhalle oder ein Technikraum bei 15 °C: gelagert und freigeschaltet haben alle Flächen Raumtemperatur; unter Spannung verlieren Transformator und Netzgerät etwa 38 W, die Schaltgeräte 22 W, die Automationsstationen 30 W und die Türgeräte 11 W, zusammen rund 100 W, die das geschlossene Stahlblechgehäuse ohne Lüfter abgibt (IEC TR 60890)."),
                                    t("The nameplate counts the electrical input of the 400 VA control transformer, which feeds every 24 V consumer of the cabinet; the automation stations and the door devices carry no rating of their own so that nothing is counted twice.",
                                      "Das Typenschild zählt die elektrische Aufnahme des 400-VA-Steuertransformators, der alle 24-V-Verbraucher des Schranks speist; Automationsstationen und Türgeräte tragen keine eigene Leistung, damit nichts doppelt gezählt wird.")]},
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": RUNNERS,
                      "assumptions": [t("Stored, the cabinet stands with its plinth on three deck boards between two chocks; the deck boards span between the stringer boards and blocks and the three bottom boards bear on the ground. Lifted, the four roof eyebolts carry it and the side walls hang in tension; reinstalled, the plinth edges carry it and 12 kg of field cables hang in the roof glands.",
                                        "Gelagert steht der Schrank mit seinem Sockel auf drei Deckbrettern zwischen zwei Keilen; die Deckbretter spannen zwischen Querbrettern und Klötzen, die drei Bodenbretter liegen am Boden auf. Gehoben tragen ihn die vier Ringschrauben im Dach und die Seitenwände hängen auf Zug; wieder eingebaut tragen ihn die Sockelkanten und 12 kg Feldkabel hängen in den Dachverschraubungen."),
                                      t("Only the three pallet runners are permanent supports; each pose names the further contacts it uses. The solver treats the asset as one rigid assembly, so in the lifted and reinstalled poses the pallet left on the floor shares the reactions with the slings or the plinth in proportion to stiffness, not as a separate body.",
                                        "Nur die drei Palettenkufen sind ständige Auflager; jede Pose nennt die weiteren Kontakte, die sie nutzt. Der Löser behandelt das Asset als eine starre Baugruppe, die am Boden gebliebene Palette teilt daher in der gehobenen und der eingebauten Pose die Reaktionen mit Schlingen oder Sockel nach Steifigkeit, nicht als eigener Körper."),
                                      t("The folded sheet-steel shell is the load path: side walls between plinth and roof; the mounting plate and the devices hang on the rear wall, the open door shifts %.1f kg 0.4 m in front of the hinge line." % DOOR_KG,
                                        "Der gekantete Stahlblechkorpus ist der Lastweg: Seitenwände zwischen Sockel und Dach; Montageplatte und Geräte hängen an der Rückwand, die offene Tür verlagert %s kg 0,4 m vor die Scharnierlinie." % ("%.1f" % DOOR_KG).replace(".", ","))],
                      "clinical": False},
        "volumes": vols,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"[DEBUG] wrote {OUT} mass {total} cabinet {CABINET_KG} door {DOOR_KG} pallet {PALLET_KG}")


if __name__ == "__main__":
    main()
