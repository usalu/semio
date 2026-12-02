"""🏐️ Handcrafts the staffage assets `volleyball` (indoor, 8 swirl panels) and `beach-volleyball` (18 stitched panels).

Usage: `python3 ball.py [volleyball|beach-volleyball]` writes `🪑️objects/<id>/🔣️.json` and `<ticket>/🧰️scripts/ball-net/rows/<id>.json` (the manifest row).
Every number is designed here: FIVB circumference and mass, panel layouts, the contact cap that flattens with the `press` bone, poses, clips, thermal and structural data.
"""
import json
import math
import os
import sys

from common import BANDS, EXPORTS, SCALES, R, T, box_mesh, linspace, manifest_row, tri_area, write_asset

HERE = os.path.dirname(os.path.abspath(__file__))
G = 9.80665
PRESS = 0.03


def unit(v):
    n = math.sqrt(sum(c * c for c in v))
    return tuple(c / n for c in v)


def shell_area(vertices, triangles, r):
    """📐️ The area of the triangles that lie on the sphere."""
    on = lambda p: abs(math.sqrt(sum(c * c for c in p)) - r) < 2e-4
    return sum(tri_area(vertices[a], vertices[b], vertices[c]) for a, b, c in triangles if on(vertices[a]) and on(vertices[b]) and on(vertices[c]))


def gore_panels(r, cut, slices, n_theta, n_lambda, swirl, shell=0.0):
    """🌀️ Eight swirl panels from pole to pole about the v axis, the pole of contact at -v: each a cone from the centre, cut flat `cut` above the pole, plus `slices` cap slices per panel."""
    pieces = []

    def direction(theta, lam):
        lam += swirl * (2 * theta / math.pi - 1)
        return (math.sin(theta) * math.cos(lam), -math.cos(theta), math.sin(theta) * math.sin(lam))

    theta_cut = math.acos((r - cut) / r) if cut > 0 else 0.0
    for i in range(8):
        lams = linspace(i * math.pi / 4, (i + 1) * math.pi / 4, n_lambda)
        tone = "yellow" if i % 2 == 0 else "blue"
        thetas = ([0.0, theta_cut / 2, theta_cut] if cut > 0 else [0.0]) + linspace(theta_cut, math.pi, n_theta)[1:]

        def point(j, k, t, thetas=thetas, lams=lams):
            if t == 0 and not shell:
                return (0.0, 0.0, 0.0)
            c = math.cos(thetas[j])
            rad = r - shell if t == 0 else (r - cut) / c if cut > 0 and r * c > r - cut else r
            return tuple(rad * x for x in direction(thetas[j], lams[k]))

        vertices, triangles, _ = box_mesh(point, len(thetas) - 1, n_lambda)
        pieces.append({"id": f"panel-{i + 1}", "panel": i, "tone": tone, "weight": 0.0, "vertices": vertices, "triangles": triangles})
        hs = linspace(0.0, cut, slices) if slices else []
        for s in range(slices):
            h0, h1 = hs[s], hs[s + 1]
            t0, t1 = math.acos((r - h0) / r), math.acos((r - h1) / r)
            cap_thetas = ([0.0, t0 / 2, t0] if s > 0 else [0.0]) + linspace(t0, t1, 3)[1:]

            def cap_point(j, k, t, cap_thetas=cap_thetas, lams=lams, h0=h0, h1=h1):
                c = math.cos(cap_thetas[j])
                rad = (r - h1) / c if t == 0 else min(r, (r - h0) / c)
                return tuple(rad * x for x in direction(cap_thetas[j], lams[k]))

            vertices, triangles, _ = box_mesh(cap_point, len(cap_thetas) - 1, n_lambda)
            pieces.append({"id": f"panel-{i + 1}-cap-{s + 1}", "panel": i, "tone": tone, "weight": 1 - h0 / cut, "vertices": vertices, "triangles": triangles})
    return pieces


STRIP = math.tan(math.radians(15))
FACES = [
    ("bottom", (0, -1, 0), (1, 0, 0), (0, 0, 1)),
    ("top", (0, 1, 0), (1, 0, 0), (0, 0, 1)),
    ("left", (1, 0, 0), (0, 0, 1), (0, 1, 0)),
    ("right", (-1, 0, 0), (0, 0, 1), (0, 1, 0)),
    ("back", (0, 0, 1), (0, 1, 0), (1, 0, 0)),
    ("front", (0, 0, -1), (0, 1, 0), (1, 0, 0)),
]


def strip_panels(r, cut, slices, n_a, n_b, shell=0.0):
    """🧵️ Eighteen stitched panels: six cube faces of three parallel strips, the strips of neighbouring faces at right angles; the bottom face is cut flat and carries the cap slices."""
    pieces = []
    bounds = [(-1.0, -STRIP), (-STRIP, STRIP), (STRIP, 1.0)]
    number = 0
    for name, normal, a_axis, b_axis in FACES:
        for s, (a0, a1) in enumerate(bounds):
            number += 1
            tone = "blue" if s == 1 else "yellow"
            a_values, b_values = linspace(a0, a1, n_a), linspace(-1.0, 1.0, n_b)

            def point(j, k, t, a_values=a_values, b_values=b_values, normal=normal, a_axis=a_axis, b_axis=b_axis, name=name):
                if t == 0 and not shell:
                    return (0.0, 0.0, 0.0)
                a, b = a_values[j], b_values[k]
                d = unit(tuple(normal[i] + a * a_axis[i] + b * b_axis[i] for i in range(3)))
                c = -d[1]
                rad = r - shell if t == 0 else (r - cut) / c if name == "bottom" and cut > 0 and r * c > r - cut else r
                return tuple(rad * x for x in d)

            vertices, triangles, _ = box_mesh(point, n_a, n_b)
            pieces.append({"id": f"panel-{number}", "panel": number - 1, "tone": tone, "weight": 0.0, "vertices": vertices, "triangles": triangles})
            if name != "bottom" or not slices:
                continue
            hs = linspace(0.0, cut, slices)
            if s != 1:
                hs = [0.0] + hs[2:]
            for q in range(len(hs) - 1):
                h0, h1 = hs[q], hs[q + 1]
                reach = math.tan(math.acos((r - h1) / r))
                x0, x1 = max(a0, -reach), min(a1, reach)
                xs, ss = linspace(x0, x1, 4), linspace(-1.0, 1.0, 8)

                def cap_point(j, k, t, xs=xs, ss=ss, reach=reach, h0=h0, h1=h1, normal=normal, a_axis=a_axis, b_axis=b_axis):
                    x = xs[j]
                    z = ss[k] * math.sqrt(max(reach * reach - x * x, 0.0))
                    d = unit(tuple(normal[i] + x * a_axis[i] + z * b_axis[i] for i in range(3)))
                    c = -d[1]
                    rad = (r - h1) / c if t == 0 else min(r, (r - h0) / c)
                    return tuple(rad * v for v in d)

                vertices, triangles, _ = box_mesh(cap_point, 4, 8)
                pieces.append({"id": f"panel-{number}-cap-{q + 1}", "panel": number - 1, "tone": tone, "weight": 1 - h0 / cut, "vertices": vertices, "triangles": triangles})
    return pieces


def halves(r, n, shell=0.0):
    """🌗️ Two half balls, one per colour, for the coarsest scale."""
    pieces = []
    for i, tone in enumerate(("yellow", "blue")):
        lams = linspace(i * math.pi, (i + 1) * math.pi, n)
        thetas = linspace(0.0, math.pi, n)

        def point(j, k, t, lams=lams, thetas=thetas):
            if t == 0 and not shell:
                return (0.0, 0.0, 0.0)
            rad = r - shell if t == 0 else r
            return (rad * math.sin(thetas[j]) * math.cos(lams[k]), -rad * math.cos(thetas[j]), rad * math.sin(thetas[j]) * math.sin(lams[k]))

        vertices, triangles, _ = box_mesh(point, n, n)
        pieces.append({"id": f"half-{tone}", "panel": i, "tone": tone, "weight": 0.0, "vertices": vertices, "triangles": triangles})
    return pieces


def build(c):
    r = c["radius"]
    tones = {"yellow": c["toneYellow"], "blue": c["toneBlue"]}
    material = {"yellow": "cover-yellow", "blue": "cover-blue"}
    region = {"yellow": "panels-yellow", "blue": "panels-blue"}
    layouts = {50: c["layout"](r, 50), 100: c["layout"](r, 100), 200: c["layout"](r, 200), 500: halves(r, 12)}
    shells = {50: c["shell"](r, 50, 0.002), 100: c["shell"](r, 100, 0.003), 200: c["shell"](r, 200, 0.004), 500: halves(r, 12, 0.008)}
    full = c["layout"](r, 0)
    areas = {tone: sum(shell_area(p["vertices"], p["triangles"], r) for p in full if p["tone"] == tone) for tone in tones}
    sphere = 4 * math.pi * r * r
    areas = {tone: round(area * sphere / sum(areas.values()), 4) for tone, area in areas.items()}

    count = max(p["panel"] for p in full) + 1
    panel_tone = {p["panel"]: p["tone"] for p in full}

    def solid(piece, scale):
        bone = f"panel-{piece['panel'] + 1}" if scale in (50, 100) else "spin"
        out = {"id": piece["id"], "kind": "polyhedron", "bone": bone, "material": material[piece["tone"]], "role": "body", "tone": tones[piece["tone"]]}
        if piece["weight"] > 0:
            out["weights"] = [{"bone": bone, "weight": round(1 - piece["weight"], 6)}, {"bone": "press", "weight": round(piece["weight"], 6)}] if piece["weight"] < 1 else [{"bone": "press", "weight": 1}]
        out["vertices"] = piece["vertices"]
        out["triangles"] = piece["triangles"]
        return out

    def ordered(shapes, pieces, axis, sign):
        depth = {}
        for p in pieces:
            near = min(sign * v[axis] for v in p["vertices"])
            depth[p["panel"]] = min(depth.get(p["panel"], near), near)
        return [shape for _, _, shape in sorted(((-depth[i], i, shape) for i, shape in enumerate(shapes)), key=lambda item: item[:2])]

    volumes, representations = {}, {}
    for scale in SCALES:
        pieces = layouts[scale]
        body = [solid(p, scale) for p in pieces]
        thermal = [{**solid(p, scale), "id": f"th-{p['id']}", "region": region[p["tone"]]} for p in shells[scale]]
        structure = [{"id": f"st-{p['id']}", "of": p["id"], "member": "spin", "part": "member"} for p in pieces if p["weight"] == 0]
        mark = {50: 0.008, 100: 0.016, 200: 0.03, 500: 0.04}[scale]
        structure.append({"id": "mass-ball", "kind": "ellipsoid", "bone": "spin", "material": "cover-yellow", "role": "detail", "tone": 0.3, "radii": [mark, mark, mark], "member": "spin", "part": "mass"})
        if scale != 500:
            patch = {50: [0.02, 0.03, 0.02], 100: [0.03, 0.032, 0.03], 200: [0.04, 0.03, 0.04]}[scale]
            structure.append({"id": "j-contact-pole", "kind": "box", "bone": "press", "material": "cover-yellow", "role": "detail", "tone": 0.3, "size": patch, "transform": {"translation": [0, 0.004 + patch[1] / 2, 0]}, "member": "press", "part": "joint"})
        volumes[str(scale)] = {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": c["volumeDecisions"][scale]}
        if scale in (50, 100):
            shapes = []
            for panel in range(count):
                mine = [p for p in pieces if p["panel"] == panel]
                tone = mine[0]["tone"]
                shapes.append({"id": f"panel-{panel + 1}", "bone": f"panel-{panel + 1}", "role": "body", "z": 3, "filled": True, "tone": tones[tone], "region": region[tone], "material": material[tone], "kind": "body", "of": [p["id"] for p in mine]})
            views = {"elevation": ordered(shapes, pieces, 0, 1), "front": ordered(shapes, pieces, 2, 1), "plan": ordered(shapes, pieces, 1, -1)}
        else:
            shapes = [{"id": "ball", "bone": "spin", "role": "body", "z": 3, "filled": True, "tone": round((tones["yellow"] + tones["blue"]) / 2, 2), "regions": ["panels-yellow", "panels-blue"], "material": "cover-yellow", "kind": "body", "of": [p["id"] for p in pieces]}]
            views = {"elevation": shapes, "front": shapes, "plan": shapes}
        low, high = BANDS[scale]
        representations[str(scale)] = {
            "status": "authored",
            "denominator": scale,
            "validRange": {"minDenominator": low, "maxDenominator": high},
            "pens": {50: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 100: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, 200: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}[scale],
            "hatches": [],
            "geometry": views,
            "decisions": c["decisions"][scale],
        }

    def binding(contact=None, sun=None):
        sunlit = c["sunlit"] if sun is None else sun
        entry = {"exposedFraction": 1, "sunlitFraction": sunlit}
        if contact is not None:
            entry = {"exposedFraction": round(1 - contact, 3), "sunlitFraction": sunlit, "contact": {"fraction": contact, "tempC": c["groundTempC"]}}
        return {"regions": {"panels-yellow": dict(entry), "panels-blue": dict(entry)}, "emitters": {}}

    fly, hit = c["flightHeightM"], c["hitHeightM"]
    hit_force = c["massKg"] * c["hitSpeedMS"] / c["hitContactS"]
    hit_angle = math.radians(c["hitPoleDeg"])
    drop_speed = math.sqrt(2 * G * 1.0)
    rebound_speed = math.sqrt(2 * G * c["reboundM"])
    impact_force = c["massKg"] * (drop_speed + rebound_speed) / c["bounceContactS"] + c["massKg"] * G
    poses = [
        {"id": "resting", "title": c["text"]["restingTitle"], "description": c["text"]["resting"], "bones": {}, "ground": "authored", "contacts": ["floor-contact"], "thermal": binding(c["restContact"]), "loads": []},
        {"id": "in-flight", "title": T("In flight", "Im Flug"), "description": c["text"]["flight"], "bones": {"lift": {"dy": fly}}, "ground": "authored", "contacts": [], "thermal": binding(), "loads": []},
        {
            "id": "spike-contact",
            "title": T("Squashed on the attacker's hand", "Auf der Hand der Angreiferin gestaucht"),
            "description": c["text"]["hit"],
            "bones": {"lift": {"dy": hit}, "spin": {"twistDeg": 90 + c["hitPoleDeg"]}, "press": {"dy": c["hitPressM"]}},
            "ground": "authored",
            "contacts": [],
            "thermal": binding(),
            "loads": [{"id": "hand-strike", "kind": "live", "title": c["text"]["hitLoad"], "anchor": "strike", "fxN": round(hit_force * math.cos(hit_angle), 1), "fyN": round(-hit_force * math.sin(hit_angle), 1), "source": "authored-estimate", "reference": c["hitReference"]}],
        },
        {
            "id": "floor-bounce",
            "title": c["text"]["bounceTitle"],
            "description": c["text"]["bounce"],
            "bones": {"lift": {"dy": -c["bouncePressM"]}, "press": {"dy": c["bouncePressM"]}},
            "ground": "authored",
            "contacts": ["floor-contact"],
            "thermal": binding(c["bounceContact"]),
            "loads": [{"id": "impact", "kind": "imposed", "title": c["text"]["bounceLoad"], "anchor": "centre", "fxN": 0, "fyN": round(-impact_force, 1), "source": "authored-estimate", "reference": c["rulesReference"]}],
        },
    ]

    turn = c["spinTurnS"]
    spin = {
        "id": "spin-topspin",
        "title": T("Topspin", "Topspin"),
        "description": c["text"]["topspin"],
        "durationS": turn,
        "fps": 120,
        "loop": True,
        "rootMotion": "none",
        "keys": [{"t": round(turn * i / 4, 6), "pose": "in-flight", "ease": "linear", "bones": {"lift": {"dy": fly}, "spin": {"twistDeg": 90.0 * i}}} for i in range(5)],
        "contacts": [],
        "phases": [{"id": "revolution", "fromS": 0, "toS": turn, "title": T("One revolution", "Eine Umdrehung"), "ballistic": True}],
        "events": [{"t": 0, "kind": "motion", "title": T("Contact pole passes the bottom", "Kontaktpol passiert den tiefsten Punkt")}],
        "tracks": [],
    }
    wobble = [(0.0, 0.0, 0.0, 0.0), (0.3, 0.035, 0.012, 3.0), (0.6, -0.01, -0.015, 5.0), (0.9, -0.04, 0.008, 1.0)]
    floating = {
        "id": "spin-float",
        "title": T("Float without spin", "Flattern ohne Drall"),
        "description": c["text"]["float"],
        "durationS": 1.2,
        "fps": 60,
        "loop": True,
        "rootMotion": "none",
        "keys": [{"t": t, "pose": "in-flight", "ease": "smooth", "bones": {"lift": {"dy": round(fly + dy, 4)}, "side": {"dx": dz}, "spin": {"twistDeg": twist}}} for t, dz, dy, twist in wobble],
        "contacts": [],
        "phases": [{"id": "wobble", "fromS": 0, "toS": 1.2, "title": T("Knuckling flight", "Flatterflug"), "ballistic": True}],
        "events": [{"t": 0.3, "kind": "motion", "title": T("Wake flips, the ball darts left", "Nachlauf kippt, der Ball weicht nach links aus")}, {"t": 0.9, "kind": "motion", "title": T("Wake flips back, the ball darts right", "Nachlauf kippt zurück, der Ball weicht nach rechts aus")}],
        "tracks": [],
    }
    t_on, t_peak, t_off = 0.01, 0.01 + c["hitContactS"] / 2, 0.01 + c["hitContactS"]
    pole_twist = 90 + c["hitPoleDeg"]
    leave = c["hitSpeedMS"] * (0.04 - t_off)
    squash = {
        "id": "squash-contact",
        "title": T("Squash on contact", "Stauchung beim Kontakt"),
        "description": c["text"]["squash"],
        "durationS": 0.04,
        "fps": 500,
        "loop": False,
        "rootMotion": "none",
        "keys": [
            {"t": 0, "pose": "spike-contact", "ease": "linear", "bones": {"lift": {"dy": hit}, "spin": {"twistDeg": pole_twist}, "press": {"dy": 0}}},
            {"t": t_on, "pose": "spike-contact", "ease": "out", "bones": {"lift": {"dy": hit}, "spin": {"twistDeg": pole_twist}, "press": {"dy": 0}}},
            {"t": t_peak, "pose": "spike-contact", "ease": "in"},
            {"t": t_off, "pose": "spike-contact", "ease": "linear", "bones": {"travel": {"dx": round(c["hitSpeedMS"] * c["hitContactS"] / 2 * math.cos(hit_angle), 4)}, "lift": {"dy": round(hit - c["hitSpeedMS"] * c["hitContactS"] / 2 * math.sin(hit_angle), 4)}, "spin": {"twistDeg": pole_twist + 4}, "press": {"dy": 0}}},
            {"t": 0.04, "pose": "spike-contact", "ease": "linear", "bones": {"travel": {"dx": round((c["hitSpeedMS"] * c["hitContactS"] / 2 + leave) * math.cos(hit_angle), 4)}, "lift": {"dy": round(hit - (c["hitSpeedMS"] * c["hitContactS"] / 2 + leave) * math.sin(hit_angle), 4)}, "spin": {"twistDeg": round(pole_twist + 4 + 360 * c["hitSpinRevS"] * (0.04 - t_off), 2)}, "press": {"dy": 0}}},
        ],
        "contacts": [],
        "phases": [
            {"id": "approach", "fromS": 0, "toS": t_on, "title": T("Hanging at the top of the set", "Am Scheitel des Zuspiels"), "ballistic": True},
            {"id": "contact", "fromS": t_on, "toS": t_off, "title": T("Hand contact", "Handkontakt"), "ballistic": True},
            {"id": "release", "fromS": t_off, "toS": 0.04, "title": T("Leaving the hand", "Verlässt die Hand"), "ballistic": True},
        ],
        "events": [{"t": t_on, "kind": "load-on", "title": T("Hand meets the ball", "Hand trifft den Ball"), "target": "hand-strike"}, {"t": t_off, "kind": "load-off", "title": T("Ball leaves the hand", "Ball verlässt die Hand"), "target": "hand-strike"}],
        "tracks": [{"target": "load:hand-strike", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": t_on, "v": 0}, {"t": t_peak, "v": 1.571}, {"t": t_off, "v": 0}, {"t": 0.04, "v": 0}]}],
    }
    contact = c["bounceContactS"]
    t1 = math.sqrt(2 * 1.0 / G)
    rise1 = rebound_speed / G
    h2 = c["reboundM"] * c["reboundM"]
    rise2 = math.sqrt(2 * h2 / G)
    a1 = t1 + contact + rise1
    l2 = a1 + rise1
    a2 = l2 + contact + rise2
    end = round(a2 + min(0.12, 0.8 * rise2), 3)
    press1, press2 = c["bouncePressM"], round(c["bouncePressM"] * math.sqrt(c["reboundM"]), 4)
    up = lambda dy: {"lift": {"dy": round(dy, 4)}, "press": {"dy": 0}}
    down = lambda p: {"lift": {"dy": -p}, "press": {"dy": p}}
    bounce = {
        "id": "bounce",
        "title": c["text"]["bounceClipTitle"],
        "description": c["text"]["bounceClip"],
        "durationS": end,
        "fps": 60,
        "loop": False,
        "rootMotion": "none",
        "keys": [
            {"t": 0, "pose": "resting", "ease": "in", "bones": up(1.0)},
            {"t": round(t1, 4), "pose": "resting", "ease": "out", "bones": up(0)},
            {"t": round(t1 + contact / 2, 4), "pose": "floor-bounce", "ease": "in", "bones": down(press1)},
            {"t": round(t1 + contact, 4), "pose": "resting", "ease": "out", "bones": up(0)},
            {"t": round(a1, 4), "pose": "resting", "ease": "in", "bones": up(c["reboundM"])},
            {"t": round(l2, 4), "pose": "resting", "ease": "out", "bones": up(0)},
            {"t": round(l2 + contact / 2, 4), "pose": "floor-bounce", "ease": "in", "bones": down(press2)},
            {"t": round(l2 + contact, 4), "pose": "resting", "ease": "out", "bones": up(0)},
            {"t": round(a2, 4), "pose": "resting", "ease": "in", "bones": up(h2)},
            {"t": end, "pose": "resting", "ease": "linear", "bones": up(h2 - 0.5 * G * (end - a2) ** 2)},
        ],
        "contacts": [{"anchor": "floor-contact", "fromS": round(t1, 4), "toS": round(t1 + contact, 4)}, {"anchor": "floor-contact", "fromS": round(l2, 4), "toS": round(l2 + contact, 4)}],
        "phases": [
            {"id": "drop", "fromS": 0, "toS": round(t1, 4), "title": T("Drop from 1 m", "Fall aus 1 m"), "ballistic": True},
            {"id": "first-contact", "fromS": round(t1, 4), "toS": round(t1 + contact, 4), "title": T("First contact", "Erster Kontakt")},
            {"id": "first-flight", "fromS": round(t1 + contact, 4), "toS": round(l2, 4), "title": T("First rebound", "Erster Rücksprung"), "ballistic": True},
            {"id": "second-contact", "fromS": round(l2, 4), "toS": round(l2 + contact, 4), "title": T("Second contact", "Zweiter Kontakt")},
            {"id": "second-flight", "fromS": round(l2 + contact, 4), "toS": end, "title": T("Second rebound", "Zweiter Rücksprung"), "ballistic": True},
        ],
        "events": [
            {"t": round(t1, 4), "kind": "contact-on", "title": T("Ball lands", "Ball setzt auf"), "target": "floor-contact"},
            {"t": round(t1 + contact, 4), "kind": "contact-off", "title": T("Ball lifts off", "Ball hebt ab"), "target": "floor-contact"},
            {"t": round(l2, 4), "kind": "contact-on", "title": T("Ball lands again", "Ball setzt erneut auf"), "target": "floor-contact"},
            {"t": round(l2 + contact, 4), "kind": "contact-off", "title": T("Ball lifts off again", "Ball hebt erneut ab"), "target": "floor-contact"},
        ],
        "tracks": [{"target": "load:impact", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": round(t1, 4), "v": 0}, {"t": round(t1 + contact / 2, 4), "v": 1.571}, {"t": round(t1 + contact, 4), "v": 0}, {"t": round(l2, 4), "v": 0}, {"t": round(l2 + contact / 2, 4), "v": round(1.571 * math.sqrt(c["reboundM"]), 3)}, {"t": round(l2 + contact, 4), "v": 0}, {"t": end, "v": 0}]}],
    }
    clips = [spin, floating, squash, bounce] + c["extraClips"](fly)

    cover_c, bladder_c = 0.0013 * 900 * 1400, 0.0007 * 1000 * 1950
    layers = lambda tone: [
        {"id": "cover", "title": c["text"]["coverLayer"], "kind": "polymer", "material": material[tone], "thicknessM": 0.002, "resistanceM2KW": round(0.0013 / 0.2 + 0.0007 / 0.09, 6), "heatCapacityJM2K": round(cover_c + bladder_c), "source": "authored-estimate", "reference": "incropera-2018"},
    ]
    regions = [
        {"id": region[tone], "title": c["text"]["region"][tone], "kind": "surface", "model": "passive", "material": material[tone], "areaM2": areas[tone], "characteristicLengthM": round(2 * r, 4), "geometry": "sphere", "skyViewFactor": c["skyView"], "layers": layers(tone), "heatCapacityJM2K": round(cover_c + bladder_c), "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": c["rulesReference"]}
        for tone in ("yellow", "blue")
    ]
    rig = {
        "kind": "mechanical",
        "root": "floor",
        "bones": [
            {"id": "floor", "parent": None, "title": c["text"]["floorBone"], "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "fixed"}},
            {"id": "travel", "parent": "floor", "title": T("Travel along the court (x)", "Weg entlang des Feldes (x)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -30, "maxM": 30}},
            {"id": "lift", "parent": "travel", "title": T("Height of the ball centre above its resting height (y)", "Höhe der Ballmitte über ihrer Ruhehöhe (y)"), "x": 0, "y": r, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -PRESS, "maxM": 15}},
            {"id": "side-turn", "parent": "lift", "title": T("Lateral frame (u to the left of the court)", "Seitlicher Rahmen (u zur linken Feldseite)"), "x": 0, "y": 0, "angleDeg": 0, "abductionDeg": 90, "lengthM": 0.005, "joint": {"type": "fixed"}},
            {"id": "side", "parent": "side-turn", "title": T("Lateral drift (z)", "Seitliche Abweichung (z)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -15, "maxM": 15}},
            {"id": "axis", "parent": "side", "title": T("Spin axis, lateral at rest; tilt it for side spin", "Drallachse, in Ruhe seitlich; für Seitendrall neigen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 90}},
            {"id": "spin", "parent": "axis", "title": T("Spin about the axis (positive twist is topspin)", "Drall um die Achse (positive Verdrehung ist Topspin)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "revolute", "continuousTwist": True}, "mass": {"kg": c["massKg"], "comX": 0, "comY": 0, "distribution": "point", "source": "literature", "reference": c["rulesReference"]}},
            {"id": "press", "parent": "spin", "title": T("Contact pole, pressed towards the centre", "Kontaktpol, zur Mitte gedrückt"), "x": 0, "y": -r, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": PRESS}},
        ]
        + [{"id": f"panel-{i + 1}", "parent": "spin", "title": T(f"Panel {i + 1} ({panel_tone[i]})", f"Feld {i + 1} ({'gelb' if panel_tone[i] == 'yellow' else 'blau'})"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.005, "joint": {"type": "fixed"}} for i in range(count)],
    }
    anchors = [
        {"id": "floor-contact", "bone": "press", "x": 0, "y": 0, "kind": "contact", "title": c["text"]["contactAnchor"], "support": "contact", "normalDeg": 90, "footprintLengthM": c["footprintM"], "footprintWidthM": c["footprintM"], "frictionCoefficient": c["friction"]},
        {"id": "strike", "bone": "press", "x": 0, "y": 0, "kind": "load", "title": T("Contact pole where a hand or forearm meets the ball", "Kontaktpol, an dem Hand oder Unterarm den Ball trifft")},
        {"id": "centre", "bone": "spin", "x": 0, "y": 0, "kind": "load", "title": T("Ball centre and centre of mass", "Ballmitte und Schwerpunkt")},
        {"id": "centre-mark", "bone": "side", "x": 0, "y": 0, "kind": "attachment", "title": T("Ball centre in the frame that does not spin (attach trails and labels here)", "Ballmitte im nicht drehenden Rahmen (Flugspuren und Beschriftungen hier anhängen)")},
        {"id": "top", "bone": "side", "x": 0, "y": r, "kind": "attachment", "title": T("Top of the ball in the frame that does not spin", "Oberster Punkt des Balls im nicht drehenden Rahmen")},
    ]
    asset = {
        "id": c["id"],
        "category": "objects",
        "title": c["title"],
        "summary": c["summary"],
        "tags": c["tags"],
        "provenance": {"author": "Semio staffage content (volleyball teaching site, Fable 5.2)", "method": "handcrafted", "created": "2026-11-30", "references": c["references"], "notes": c["notes"]},
        "dimensions": {"heightM": round(2 * r, 4), "widthM": round(2 * r, 4), "depthM": round(2 * r, 4), "massKg": c["massKg"]},
        "materials": c["materials"],
        "rig": rig,
        "anchors": anchors,
        "representations": representations,
        "symbols": [],
        "poses": poses,
        "clips": clips,
        "thermal": {"environment": c["environment"], "referenceEnvironment": c["referenceEnvironment"], "passengers": [], "operating": [], "regions": regions, "emitters": [], "assumptions": c["thermalAssumptions"]},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": c["structureAssumptions"], "clinical": False},
        "volumes": volumes,
        "presentation": {"defaultPose": "resting", "defaultClip": "spin-topspin", "defaultScale": 50},
        "exports": EXPORTS,
        "completion": "authored",
    }
    path = write_asset(asset)
    os.makedirs(f"{HERE}/rows", exist_ok=True)
    with open(f"{HERE}/rows/{c['id']}.json", "w", encoding="utf-8") as out:
        json.dump(R(manifest_row(asset, 0, ["thermal", "structural"], c["distinction"])), out, ensure_ascii=False)
    print(path, {s: len(volumes[str(s)]["body"]) for s in SCALES}, areas)


if __name__ == "__main__":
    from ball_texts import CONFIGS

    for name in sys.argv[1:] or list(CONFIGS):
        build(CONFIGS[name])
