"""🏠️ Scenery the demand clips share: daylight that is one sun for every window of a house, and the heat ripples of everything warm in a room.

@see ../../../🏗️authoring/🎨️visuals — the house section, the rays and the ripples these build on
"""
from __future__ import annotations

import importlib

import numpy as np
from manim import PI, Arc, Group, Line, Rectangle, UpdateFromAlphaFunc, VGroup, always_redraw, there_and_back

_visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
_clock = importlib.import_module("🎓️teaching.🧰️interop.🕐️clock.🐍️")
_theme = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")
WARMTH = _visuals.P_ORANGE
SEASON_ELEVATION = {"january": 18.0, "spring": 28.0, "july": 46.0}
SEASON_OFFSETS = {"january": (0.16, 0.05, -0.06), "spring": (0.17, 0.07, -0.03), "july": (0.17, 0.10, 0.03)}


def box_entry(start, step, boxes) -> float:
    """📦 Length along the ray ``start + k·step`` at which it first meets one of the ``boxes`` given as (x0, x1, y0, y1); infinite when it passes them all.

    https://en.wikipedia.org/wiki/Slab_method
    """
    first = np.inf
    for x0, x1, y0, y1 in boxes:
        near = max((x0 - start[0]) / step[0], (y1 - start[1]) / step[1])
        far = min((x1 - start[0]) / step[0], (y0 - start[1]) / step[1])
        if 0.0 <= near <= far:
            first = min(first, near)
    return first


def daylight(house, elevation: float, offsets, *, reach: float = 3.6, gap: float = 0.5, boxes=(), windows=(0, 1)):
    """🌤️ Sun rays of one ``elevation`` in degrees through the panes of a ``house_section``: every ray has the same direction, meets the glass ``offsets`` (house units) off its window's middle and ends on the first thing it meets inside, a piece of furniture in ``boxes`` or the floor of its storey.

    Returns what ``sun_rays`` returns, plus the direction ``dir`` and the sun's centre ``sun_c`` at ``reach`` from the mean hit point.
    """
    unit = float(house["w_width"]) / 3.6
    step = np.array([np.cos(np.radians(elevation)), -np.sin(np.radians(elevation)), 0.0])
    floors = (float(house["y_f"]), float(house["level_1"].get_top()[1]))
    aims = [(np.array([house["windows"][k]["outer"], house["windows"][k]["center"][1] + dy * unit, 0.0]), floors[k]) for k in windows for dy in offsets]
    hits = [hit for hit, _ in aims]
    sun_c = np.mean(hits, axis=0) - step * reach
    starts = [hit - step * (float(np.dot(hit - sun_c, step)) - gap) for hit in hits]
    lands = [hit + step * min((floor + 0.02 - hit[1]) / step[1], box_entry(hit, step, boxes)) for hit, floor in aims]
    out = VGroup(*[_visuals.radiation_ray(s, h) for s, h in zip(starts, hits)])
    inside = VGroup(*[_visuals.radiation_ray(h, p, stroke_width=2.0).set_stroke(opacity=0.5) for h, p in zip(hits, lands)])
    return {"out": out, "in": inside, "group": VGroup(out, inside), "starts": starts, "hits": hits, "lands": lands, "dir": step, "sun_c": sun_c,
            "paths": [[s, h, p] for s, h, p in zip(starts, hits, lands)]}


def solids(house):
    """🧱 Boxes (x0, x1, y0, y1) of the parts of a ``house_section`` no ray may cross: the wall pieces at the windows, the floor slab between the storeys and the eave above them."""
    x_out = float(house["bottom_left"][0])
    unit = float(house["w_width"]) / 3.6
    lower, upper = house["windows"]
    spans = ((house["y_f"], lower["sill"]), (lower["lintel"], upper["sill"]), (upper["lintel"], house["y_c"]))
    walls = [(x_out, float(house["x_l"]), float(a), float(b)) for a, b in spans]
    deck = house["level_1"]
    return [*walls, (float(house["x_l"]), float(house["x_r"]), float(deck.get_bottom()[1]), float(deck.get_top()[1])),
            (x_out - 0.26 * unit, x_out, float(house["y_c"]) - 0.14 * unit, float(house["y_c"]))]


def headroom(house, points, *, down: bool = False) -> float:
    """📏 Free height from ``points`` to the next slab above them, or below them for ``down``."""
    deck = house["level_1"]
    under, over = float(deck.get_bottom()[1]), float(deck.get_top()[1])
    if down:
        return min(float(p[1]) - (over if p[1] > over else float(house["y_f"])) for p in points)
    return min((under if p[1] < under else float(house["y_c"])) - float(p[1]) for p in points)


def warmth(house, run_time: float, up=(), down=(), *, reach: float = 0.4):
    """♨️ Heat ripples of every warm thing in a house for ``run_time`` seconds — ``up`` from heads, devices and radiators, ``down`` from pendant lamps — in one colour, in one beat and never through a slab."""
    cycles = max(1.0, run_time / 1.4)
    return [_visuals.ripples(points, r_max=min(reach, headroom(house, points, down=falling) - 0.08), cycles=cycles, color=WARMTH, down=falling)
            for points, falling in ((list(up), False), (list(down), True)) if points]


def glow(house, up=(), down=(), *, reach: float = 0.4, level=lambda: 1.0):
    """🔥 The ripples of ``warmth`` as one living mobject for scenes whose stage runs on trackers: they keep radiating through every play and hold, ``level() ∈ [0, 1]`` turns them up and down."""
    watch = _clock.stopwatch(1 / 1.4)
    sources = [(point, falling, min(reach, headroom(house, points, down=falling) - 0.08)) for points, falling in ((list(up), False), (list(down), True)) if points for point in points]

    def build():
        strength, beat = float(np.clip(level(), 0.0, 1.0)), watch()
        return VGroup(*[Arc(radius=0.05 + span * u, start_angle=PI if falling else 0.0, angle=PI, arc_center=point, color=WARMTH, stroke_width=2, stroke_opacity=0.65 * (1.0 - u) * strength)
                        for point, falling, span in sources for u in ((beat + ring / 3) % 1.0 for ring in range(3))])

    return always_redraw(build)


def warm_top(piece, lift: float = 0.03):
    """🌡️ The point above the highest part of a warm piece its ripples rise from: the crown of a head, the top edge of a radiator."""
    points = np.array([point[:2] for part in piece.family_members_with_points() for point in part.points])
    top = points[:, 1].max()
    crest = points[points[:, 1] > top - 0.04 * (top - points[:, 1].min()), 0]
    return np.array([(crest.min() + crest.max()) / 2, top + lift, 0.0])


def ground_band(x0: float, x1: float, y: float, depth: float = 0.2):
    """🟫 Ground under a building: the grade line at ``y`` over a soil band with horizontal layer lines."""
    gray = _theme.color("gray")
    band = Rectangle(width=x1 - x0, height=depth, stroke_width=0, fill_color=gray, fill_opacity=0.14).move_to([(x0 + x1) / 2, y - depth / 2, 0.0])
    lines = [Line([x0, y - depth * share, 0.0], [x1, y - depth * share, 0.0], color=color, stroke_width=width, stroke_opacity=opacity)
             for share, color, width, opacity in ((0.38, gray, 1.1, 0.5), (0.72, gray, 1.1, 0.5), (0.0, _visuals.P_WHITE, 2.2, 0.65))]
    return VGroup(band, *lines).set_z_index(-2)


def outdoor_unit(foot, metre: float, *, rate: float = 1.0):
    """🌀 Front of an air-source heat pump, 1.1 m wide and 0.95 m high on two feet at ``foot``: the casing, its turning fan and the grille beside it. The staffage catalog holds this unit only from the side, where no fan shows.

    https://en.wikipedia.org/wiki/Air_source_heat_pump
    """
    base, gray = np.array([foot[0], foot[1], 0.0]), _theme.color("gray")
    at = lambda x, y: base + np.array([x * metre, y * metre, 0.0])
    case = Rectangle(width=1.1 * metre, height=0.85 * metre, color=_visuals.P_WHITE, stroke_width=1.8, fill_color=gray, fill_opacity=1.0).move_to(at(0.0, 0.525))
    feet = [Rectangle(width=0.14 * metre, height=0.1 * metre, color=_visuals.P_WHITE, stroke_width=1.2, fill_color=gray, fill_opacity=1.0).move_to(at(x, 0.05)) for x in (-0.38, 0.38)]
    fan = _visuals.fitted_staffage("ventilation-mechanical-duct-fan", width=0.7 * metre, height=0.7 * metre, rate=rate, loop=True).move_to(at(-0.14, 0.525))
    grille = [Line(at(0.29, y), at(0.48, y), color=_visuals.P_WHITE, stroke_width=1.4) for y in (0.27, 0.40, 0.53, 0.66, 0.79)]
    return Group(*feet, case, *grille, fan)


def border_pulse(*frames, color=None, width: float = 5.0):
    """🔲 Pulse of the outlines of ``frames`` only: a brighter copy of every border flares up and fades, while fills and lettering keep their colours and stay readable.

    A part without a drawn line, such as the letters inside a card, is left out unless nothing in ``frames`` has a line."""
    parts = [part for frame in frames for part in frame.family_members_with_points()]
    lined = [part for part in parts if part.get_stroke_width() > 0 and part.get_stroke_opacity() > 0]
    glow = VGroup(*[part.copy().set_fill(opacity=0) for part in lined or parts])
    glow.set_stroke(_visuals.P_WHITE if color is None else color, width=width, opacity=0).set_z_index(9)
    return UpdateFromAlphaFunc(glow, lambda mob, alpha: mob.set_stroke(opacity=there_and_back(alpha)), remover=True)
