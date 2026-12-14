"""🌬️ Ventilation Chapter 2 — Wie viel Luft? (air volume, air change rate and volume flow).

One example house runs through the chapter: its section gives the gross volume
V_e and, after the construction is subtracted, the net air volume V; V and the
air change rate n give the volume flow V̇ = V · n, which Heating writes as V · n
and Cooling as q_v,R. This chapter owns V, n and V̇ of the running example
(V ≈ 440 m³, n = 0,5 h⁻¹, V̇ = 220 m³/h = 0,061 m³/s); every later chapter reads
them from here. Formulas and units are typeset with the shared ``math_*`` helpers,
every shown quantity counts up from 0 and every partial value is computed from the
drawn geometry.
"""

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))


_theme_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")
semio_color = _theme_module.color

import numpy as np
from manim import *

from pathlib import Path as _Path


_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
body_text = _manim_module.body_text
SUBTITLE_FONT_SIZE = _manim_module.SUBTITLE_FONT_SIZE
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
section_assembly = _manim_module.section_assembly
window_chip = _manim_module.window_chip
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
label_number = _manim_module.label_number
smooth_path = _manim_module.smooth_path
WALL_LAYERS, ROOF_LAYERS, FLOOR_LAYERS = _manim_module.WALL_LAYERS, _manim_module.ROOF_LAYERS, _manim_module.FLOOR_LAYERS
MIN_LAYER_LINE, layer_line = _manim_module.MIN_LAYER_LINE, _manim_module.layer_line
roof_layers, construction_layers = _manim_module.roof_layers, _manim_module.construction_layers
def flow_guides(*args, visible: bool = False, **kwargs):
    """🧭 Particle-path guides — kept, temporarily hidden; particles stay visible."""
    return _manim_module.flow_guides(*args, visible=visible, **kwargs)
flow_animation = _manim_module.flow_animation
dim_arrow = _manim_module.dim_arrow
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
room_section = _manim_module.room_section
window_glyph = _manim_module.window_glyph
open_window = _manim_module.open_window
window_opening = _manim_module.window_opening
staffage = _manim_module.staffage
furnish = _manim_module.furnish
footprint = _manim_module.footprint
PASTEL_GREY = _manim_module.PASTEL_GREY
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = _Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
clock_glyph = _manim_module.clock_glyph
tracked_clock = _manim_module.tracked_clock
thermometer_glyph = _manim_module.thermometer_glyph
ripples = _manim_module.ripples

# 🗣️ Timing follows German captions (reading floor in hold_for).
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent topic title — Write once on Beat1, self.add() on later beats.
TITLE_DE = "Wie viel Luft?"


#region Beat helpers
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Same size, colour, opacity and corner as ``_din_ref`` in
    ``1_introduction/scene_1.py`` and ``2_conduction/scene_2.py`` so every module
    footnotes its norm identically. Module 3 is the ventilation-loss chain of
    DIN EN 12831-1 (Q̇_V = V̇ · c_Luft · Δθ); the systems beat cites DIN 1946-6.
    Beats whose diagram already prints the standard in full get no corner chip.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs
#region Moving air
def _streams(streams, rt: float, *, speed: float = 0.8, waves: int = 3):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt)
#endregion


#region Geometry helpers
def _shoelace(points) -> float:
    """📐 Area of a simple polygon from its corners.

    https://en.wikipedia.org/wiki/Shoelace_formula
    """
    if len(points) < 3:
        return 0.0
    p = np.array([np.array(q, dtype=float)[:2] for q in points])
    x, y = p[:, 0], p[:, 1]
    return 0.5 * abs(float(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1))))


def _clip_below(points, y_cut: float) -> list:
    """✂️ Part of a polygon below the line ``y = y_cut``.

    https://en.wikipedia.org/wiki/Sutherland%E2%80%93Hodgman_algorithm
    """
    pts = [np.array(p, dtype=float)[:2] for p in points]
    out = []
    for a, b in zip(pts, pts[1:] + pts[:1]):
        a_in, b_in = a[1] <= y_cut, b[1] <= y_cut
        if a_in:
            out.append(a)
        if a_in != b_in:
            out.append(a + (y_cut - a[1]) / (b[1] - a[1]) * (b - a))
    return out


def _clip_above(points, y_cut: float) -> list:
    """🪞 Part of a polygon above the line ``y = y_cut`` — ``_clip_below`` mirrored."""
    flipped = _clip_below([(float(p[0]), -float(p[1])) for p in points], -y_cut)
    return [np.array([p[0], -p[1]]) for p in flipped]


def _level_for(polys, frac: float) -> float:
    """🌊 Height of the fill line below which ``frac`` of the polygons' area lies (bisection)."""
    ys = [float(np.array(p, dtype=float)[1]) for poly in polys for p in poly]
    lo, hi = min(ys), max(ys)
    total = sum(_shoelace(p) for p in polys)
    for _ in range(40):
        mid = 0.5 * (lo + hi)
        if sum(_shoelace(_clip_below(p, mid)) for p in polys) < frac * total:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def _to_scene(points, origin, scale: float) -> list:
    """🗺️ Metre coordinates of a drawing → scene points."""
    o = np.array(origin, dtype=float)
    return [o + scale * np.array([float(p[0]), float(p[1]), 0.0]) for p in points]


def _poly(points, origin, scale: float, **style):
    """🔷 Polygon from metre coordinates; an empty mobject while it has no area yet."""
    if len(points) < 3:
        return VMobject()
    return Polygon(*_to_scene(points, origin, scale), **style)


def _house_section(wall: float = 0.35, slab: float = 0.30, decke: float = 0.22, roof: float = 0.30):
    """🏠 The example house in section — outer outline, construction pieces and the two air rooms, in metres.

    Footprint 10 m × 8 m, eaves 6 m, ridge 8,5 m, Geschossdecke at 3 m. The roof
    thickness is measured perpendicular to the pitch, so the inner roof line drops
    by ``roof · √(1 + slope²)``. Gross and net volume both follow from the polygons.
    https://de.wikipedia.org/wiki/DIN_V_18599
    """
    w, depth, eave, ridge, floor2 = 10.0, 8.0, 6.0, 8.5, 3.0
    slope = (ridge - eave) / (w / 2)
    drop = roof * np.sqrt(1 + slope ** 2)

    def roof_in(x: float) -> float:
        return eave + slope * min(x, w - x) - drop

    outer = [(0, 0), (w, 0), (w, eave), (w / 2, ridge), (0, eave)]
    eg = [(wall, slab), (w - wall, slab), (w - wall, floor2), (wall, floor2)]
    og = [(wall, floor2 + decke), (w - wall, floor2 + decke), (w - wall, roof_in(w - wall)),
          (w / 2, ridge - drop), (wall, roof_in(wall))]
    pieces = {
        "slab": [(0, 0), (w, 0), (w, slab), (0, slab)],
        "decke": [(wall, floor2), (w - wall, floor2), (w - wall, floor2 + decke), (wall, floor2 + decke)],
        "wall_l": [(0, slab), (wall, slab), (wall, roof_in(wall)), (0, eave - drop)],
        "wall_r": [(w - wall, slab), (w, slab), (w, eave - drop), (w - wall, roof_in(w - wall))],
        "roof_l": [(0, eave), (w / 2, ridge), (w / 2, ridge - drop), (0, eave - drop)],
        "roof_r": [(w / 2, ridge), (w, eave), (w, eave - drop), (w / 2, ridge - drop)],
    }
    a_e = _shoelace(outer)
    a_net = _shoelace(eg) + _shoelace(og)
    d_i = depth - 2 * wall
    return {
        "w": w, "depth": depth, "eave": eave, "ridge": ridge, "wall": wall, "slab": slab,
        "outer": outer, "rooms": [eg, og], "pieces": pieces,
        "A_e": a_e, "V_e": a_e * depth, "A": a_net, "d_i": d_i, "V": a_net * d_i,
        "top_in": ridge - drop,
    }


def _y_range(points, x):
    """📏 Lowest and highest y of the convex polygon ``points`` along the vertical line at ``x``."""
    ys = []
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        if x0 == x1:
            ys += [y0, y1] if abs(x0 - x) < 1e-9 else []
        elif min(x0, x1) - 1e-9 <= x <= max(x0, x1) + 1e-9:
            ys.append(y0 + (y1 - y0) * (x - x0) / (x1 - x0))
    return (min(ys), max(ys)) if ys else None


def _pf_house(house, origin, scale: float, *, eave_m: float = 0.5):
    """🏡 Closed construction from the physical house model, cut around recessed glazing."""
    o, s, w = np.array(origin, dtype=float), scale, house["w"]
    slope = (house["ridge"] - house["eave"]) / (w / 2)
    outline = Polygon(*_to_scene(house["outer"], o, s), color=P_WHITE, stroke_width=1.8)
    inner = VGroup(*[Polygon(*_to_scene(r, o, s), color=P_WHITE, stroke_width=1.2) for r in house["rooms"]])
    material, eaves, construction = VGroup(), VGroup(), VGroup()
    openings = ((1.2, 2.5), (4.1, 5.3))
    layers = WALL_LAYERS
    for name, points in house["pieces"].items():
        if name.startswith("wall_"):
            intervals = ((house["slab"], openings[0][0]), (openings[0][1], openings[1][0]),
                         (openings[1][1], house["eave"]))
            for lo, hi in intervals:
                cut = _clip_below(_clip_above(points, lo), hi)
                if len(cut) >= 3:
                    material.add(section_material(_poly(cut, o, s)))
                    inner_x, outer_x = (house["wall"], 0.0) if name == "wall_l" else (w - house["wall"], w)
                    share = 0.0
                    for _, part in layers[:-1]:
                        share += part
                        x = inner_x + (outer_x - inner_x) * share
                        span = _y_range(cut, x)
                        if span and min(share, 1 - share) * house["wall"] * s >= MIN_LAYER_LINE:
                            construction.add(layer_line(*_to_scene([(x, span[0]), (x, span[1])], o, s)))
        elif name.startswith("roof_"):
            points = [(x - eave_m if x == 0 else x + eave_m if x == w else x,
                       y - slope * eave_m if x in (0, w) else y) for x, y in points]
            piece = section_material(_poly(points, o, s))
            material.add(piece)
            eaves.add(piece)
            top = _to_scene(points[:2], o, s)
            under = _to_scene(points[3:1:-1], o, s)
            construction.add(roof_layers(top, under[0] - top[0] if len(under) else [0, 0, 0], ROOF_LAYERS))
        else:
            material.add(section_material(_poly(points, o, s)))
            xs, ys = [p[0] for p in points], [p[1] for p in points]
            left, bottom = _to_scene([(min(xs), min(ys))], o, s)[0][:2]
            right, top_y = _to_scene([(max(xs), max(ys))], o, s)[0][:2]
            construction.add(construction_layers((left, right, bottom, top_y), FLOOR_LAYERS, "top"))
    ground = Line(o + LEFT * 0.4, o + RIGHT * (w * s + 0.2), color=P_PRIMARY, stroke_width=2.2)
    soil = Rectangle(width=ground.get_length(), height=0.5 * s, stroke_width=0, fill_color=PASTEL_GREY, fill_opacity=0.12)
    soil.move_to(ground.get_center() + DOWN * 0.25 * s)
    soil_layers = VGroup(*[Line(ground.get_start() + DOWN * d * s, ground.get_end() + DOWN * d * s, color=PASTEL_GREY, stroke_width=1.1, stroke_opacity=0.4)
                           for d in (0.16, 0.3)])
    hatch = VGroup(soil, soil_layers)
    windows = []
    for inward, x_m in ((1, house["wall"] / 2), (-1, w - house["wall"] / 2)):
        for sill_m, lintel_m in openings:
            x, sill, lintel = o[0] + x_m * s, o[1] + sill_m * s, o[1] + lintel_m * s
            windows.append(window_glyph(x, sill, lintel, depth=0.65 * (lintel - sill),
                                        wall=house["wall"] * s, inward=inward, color=P_CYAN))
    material = section_assembly(*material)
    group = VGroup(ground, hatch, material, construction, *[win["group"] for win in windows])
    return {"outline": outline, "inner": inner, "eaves": eaves, "material": material,
            "ground": VGroup(ground, hatch), "windows": windows, "construction": construction, "group": group,
            "x_l": o[0], "x_r": o[0] + w * s}


def _furnish_pf_house(house, origin, scale: float, *, inset_m: float = 0.1):
    """🛋️ Furnishing of the ``_pf_house`` section at its own metre: a sofa and a worker at the desk on the ground floor, a bookshelf and a reader on a chair upstairs, each flush to a wall or inset from it; returns the pieces and their keep-out boxes.

    @see ../../../../🏗️authoring/🎨️visuals/🐍️.py — ``furnish`` and ``footprint``
    """
    o, w, wall = np.array(origin, dtype=float), house["w"], house["wall"]
    left, right = o[0] + (wall + inset_m) * scale, o[0] + (w - wall - inset_m) * scale
    eg, og = o[1] + house["slab"] * scale, o[1] + house["pieces"]["decke"][2][1] * scale
    pieces = [furnish("ventilation-furnishing-sofa", scale, eg, left=left),
              furnish("heating-internal-gains-office-worker", scale, eg, right=right),
              furnish("ventilation-furnishing-bookshelf", scale, og, left=left),
              furnish("ventilation-need-reader-upright", scale, og, left=o[0] + 3.3 * scale, mirror=True)]
    return {"group": VGroup(*pieces), "pieces": pieces, "boxes": [footprint(piece) for piece in pieces]}


def _open_sash(window, *, run_time: float = 0.9, close: bool = False):
    """🚪 Project the shared sash open or closed around its recessed hinge."""
    return open_window(window, run_time=run_time, close=close)
#endregion


#region People, rooms and hand-over chips
def _dim(mob, factor: float, **kwargs):
    """🌘 Animation that fades everything in ``mob`` to ``factor`` of its current opacity — context stays, focus moves on."""
    parts = [(m, m.get_fill_opacity(), m.get_stroke_opacity()) for m in mob.get_family() if not m.submobjects]
    scale = lambda a: 1.0 - a * (1.0 - factor)
    return UpdateFromAlphaFunc(mob, lambda _, a: [(m.set_fill(opacity=fo * scale(a)), m.set_stroke(opacity=so * scale(a)))
                                                 for m, fo, so in parts], **kwargs)


def _handover_chip(src: str, color, size: float = BODY_FONT_SIZE):
    """🔖 Hand-over chip with a typeset quantity — names what the next video takes from this chapter."""
    label = math_label(src, size=size, color=color)
    return window_chip(label, color=color)


def _amount(value: float) -> str:
    """🔢 German number with as many decimals as the magnitude needs to stay readable."""
    return label_number(value, 0 if value >= 10 else 1 if value >= 1 else 3)
#endregion




#region Air change scale
def _n_scale(x: float, y_lo: float, y_hi: float, *, lo: float = 0.1, hi: float = 30.0, zero_drop: float = 0.45):
    """📶 Vertical log scale of the air change rate n in 1/h with a broken-off "≈ 0" end below 0,1."""
    span = np.log10(hi) - np.log10(lo)

    def y_of(value: float) -> float:
        if value <= 0:
            return y_lo - zero_drop
        return y_lo + (np.log10(value) - np.log10(lo)) / span * (y_hi - y_lo)

    axis = Line([x, y_lo, 0], [x, y_hi, 0], color=P_PRIMARY, stroke_width=3)
    stub = Line([x, y_lo - zero_drop, 0], [x, y_lo - 0.55 * zero_drop, 0], color=P_PRIMARY, stroke_width=3)
    gap = y_lo - 0.36 * zero_drop
    brk = VGroup(*[Line([x - 0.11, gap + dy - 0.05, 0], [x + 0.11, gap + dy + 0.05, 0], color=P_PRIMARY, stroke_width=2)
                   for dy in (-0.05, 0.05)])
    ticks, labels = VGroup(), VGroup()
    values = [d * 10.0 ** e for e in (-1, 0, 1) for d in range(1, 10)] + [20.0, 30.0]
    for v in sorted(set(v for v in values if lo <= v <= hi)):
        y = y_of(v)
        major = v in (0.1, 1.0, 10.0)
        ticks.add(Line([x - (0.17 if major else 0.08), y, 0], [x, y, 0], color=P_WHITE,
                       stroke_width=2.0 if major else 1.1))
        if major:
            labels.add(math_label(label_number(v, 1 if v < 1 else 0), np.array([x - 0.26, y - 0.07, 0]),
                                  size=LABEL_FONT_SIZE, edge="right"))
    ticks.add(Line([x - 0.17, y_of(0), 0], [x, y_of(0), 0], color=P_WHITE, stroke_width=2.0))
    labels.add(math_label("0", np.array([x - 0.26, y_of(0) - 0.07, 0]), size=LABEL_FONT_SIZE, edge="right"))
    title = math_label(r"n\;\text{in}\;\mathrm{h^{-1}}", np.array([x + 0.1, y_hi + 0.22, 0]), size=LABEL_FONT_SIZE,
                       color=P_PRIMARY, edge="right")
    return {"y_of": y_of, "x": x, "group": VGroup(axis, stub, brk, ticks, labels, title)}


def _scale_marks(scale, entries, *, x_text: float, gap: float = 0.08, bottom: float = -1.72, top: float = 2.32):
    """🏷️ Markers on the n scale with labels dodged apart so neighbouring uses stay readable."""
    x = scale["x"]
    dots, labels, leaders, ys = [], [], [], []
    for value, src, color in entries:
        y = scale["y_of"](value)
        dots.append(Dot([x, y, 0], radius=0.075, color=color))
        label = math_label(src, size=BODY_FONT_SIZE, color=color)
        if label.width > config.frame_width / 2 - 0.3 - x_text:
            label.scale_to_fit_width(config.frame_width / 2 - 0.3 - x_text)
        labels.append(label)
        ys.append(y)
    placed = list(ys)
    order = sorted(range(len(placed)), key=lambda i: -placed[i])
    for a, b in zip(order, order[1:]):
        placed[b] = min(placed[b], placed[a] - (labels[a].height + labels[b].height) / 2 - gap)
    under = bottom - (placed[order[-1]] - labels[order[-1]].height / 2)
    if under > 0:
        placed = [p + under for p in placed]
    over = placed[order[0]] + labels[order[0]].height / 2 - top
    if over > 0:
        placed = [p - over for p in placed]
    for i, label in enumerate(labels):
        label.move_to([x_text + label.width / 2, placed[i], 0])
        leaders.append(Line([x + 0.09, ys[i], 0], [x_text - 0.08, placed[i], 0], color=entries[i][2],
                            stroke_width=1.3, stroke_opacity=0.6))
    return dots, labels, leaders


def _mini_room(color, w: float = 1.6, h: float = 1.1, t: float = 0.1):
    """🏛️ Physical Fundamentals room in miniature — ceiling and floor slabs between two side walls."""
    style = dict(color=color, stroke_width=1.8, fill_color=color, fill_opacity=1)
    return VGroup(*[Rectangle(width=w + 2 * t, height=t, **style).move_to([0, sy * (h + t) / 2, 0]) for sy in (1, -1)],
                  *[Rectangle(width=t, height=h, **style).move_to([sx * (w + t) / 2, 0, 0]) for sx in (-1, 1)])


def _still(mob):
    """🧊 Frame-frozen copy of an animated staffage figure — safe as the source of a morph."""
    frozen = mob.copy()
    for part in frozen.get_family():
        part.clear_updaters()
    return frozen


_USE_UNIT = 0.44


def _use_cast(cast: str, x: float, floor_y: float, rate: float = 1.0, mirror: bool = False):
    """🎭 Staffage clip standing on ``floor_y`` at the one metre of every mini room (``_USE_UNIT``), so all people of the series share a scale."""
    return staffage_motion(cast, unit=_USE_UNIT, anchor=np.array([x, floor_y, 0.0]), rate=rate, mirror=mirror)


def _use_glyph(kind: str, color):
    """🏢 Small room for one use — storage, passive house, office, classroom, kitchen, operating room — drawn with the
    Physical Fundamentals people, lamp and slabs; ``.air`` holds the paths its room air takes.
    """
    parts = VGroup(_mini_room(color))
    fy = -0.55

    def path(*pts):
        return smooth_path([np.array([x, y, 0.0]) for x, y in pts])

    air = []
    if kind == "lager":
        for cast, cx in (("ventilation-volume-crates-low", -0.45), ("ventilation-volume-crates-high", -0.05), ("ventilation-volume-crates-half", 0.35)):
            parts.add(staffage(cast, unit=_USE_UNIT, anchor=np.array([cx, fy, 0.0])))
    elif kind == "passiv":
        unit = staffage("shared-mvhr-normal", unit=_USE_UNIT).move_to([-0.2, 0.36, 0])
        parts.add(Line(unit.get_left(), [-0.8, 0.36, 0], color=P_BLUE, stroke_width=2.4),
                  Line(unit.get_right(), [0.8, 0.36, 0], color=P_ORANGE, stroke_width=2.4),
                  unit, _use_cast("shared-person-pathlines", 0.35, fy))
        air = [path((-0.3, 0.22), (-0.55, -0.05), (-0.35, -0.4)), path((0.65, -0.4), (0.62, 0.02), (0.1, 0.22))]
    elif kind == "buero":
        parts.add(_use_cast("shared-office-worker-pathlines", -0.1, fy))
        air = [path((-0.72, y), (0.0, y - 0.04), (0.72, y)) for y in (0.36, 0.46)]
    elif kind == "klasse":
        parts.add(staffage("ventilation-volume-blackboard", unit=_USE_UNIT, anchor=np.array([0.0, 0.17, 0.0])),
                  *[_use_cast("shared-office-worker-pathlines", cx, fy, 0.9 + 0.08 * i, mirror=True) for i, cx in enumerate((-0.35, 0.05, 0.45))])
        air = [path((-0.72, y), (0.0, y + 0.03), (0.72, y)) for y in (0.0, 0.08)]
    elif kind == "kueche":
        parts.add(_use_cast("ventilation-volume-cook", 0.3, fy),
                  staffage("ventilation-volume-hood-mirrored", unit=_USE_UNIT, anchor=np.array([0.58, 0.26, 0.0])))
        air = [path((x, -0.0), (x + 0.06, 0.14), (0.5, 0.26)) for x in (0.24, 0.34)]
    elif kind == "op":
        parts.add(staffage("ventilation-volume-operating-table", unit=_USE_UNIT, anchor=np.array([-0.12, fy, 0.0])),
                  _use_cast("shared-person-pathlines", 0.42, fy))
        air = [path((x, 0.5), (x, -0.12)) for x in (-0.66, -0.42, 0.34)]
    parts.air = air
    return parts
#endregion
#endregion


#region Shared numbers
# 🔢 Source of truth for V, n and V̇ of the running example — later chapters mirror these values from here.
HOUSE = _house_section()
V_NET = round(HOUSE["V"], -1)
N_RATE = 0.5
V_DOT = V_NET * N_RATE
V_DOT_S = V_DOT / 3600.0
PERSONS, PER_PERSON = 4, 30.0
ROOM_METRE = 0.8
#endregion


#region Beat1 – Gross volume V_e and net air volume V
class Beat1_Innenvolumen(Scene):
    """📦 Section of the example house: gross volume from outer dimensions, then construction subtracted to the net air volume."""

    NARRATION = [
        ("intro",
         "We draw the house in section: ten metres wide, six metres to the eaves, eight and a half to the ridge.",
         "Wir zeichnen das Haus im Schnitt: 10 m breit, 6 m bis zur Traufe, 8,5 m bis zum First."),
        ("gross",
         r"With outer dimensions the section is $72.5\,\mathrm{m^2}$; times $8\,\mathrm{m}$ depth gives the gross volume $V_{\mathrm{e}}$ of $580\,\mathrm{m^3}$.",
         r"Mit Außenmaßen hat der Schnitt $72{,}5\,\mathrm{m^2}$, mal $8\,\mathrm{m}$ Tiefe: das Bruttovolumen $V_{\mathrm{e}}$ mit $580\,\mathrm{m^3}$."),
        ("focus",
         "Only the air inside the house is exchanged. Walls, slabs and roof are not air, so they are marked and taken out.",
         "Getauscht wird nur die Luft innen im Haus. Wände, Decken und Dach sind keine Luft, darum werden sie markiert und herausgenommen."),
        ("subtract",
         r"Subtracting the construction leaves about $60\,\mathrm{m^2}$ of section and $7.3\,\mathrm{m}$ inner depth.",
         r"Ohne die Konstruktion bleiben rund $60\,\mathrm{m^2}$ Schnittfläche und $7{,}3\,\mathrm{m}$ Innentiefe."),
        ("fill",
         r"The two air spaces filled up are the net volume $V$ — about $440\,\mathrm{m^3}$.",
         r"Die beiden Lufträume ergeben das Nettovolumen $V$ — rund $440\,\mathrm{m^3}$."),
        ("ratio",
         r"So $V$ is about $0.76$ times $V_{\mathrm{e}}$ — the flat rate of DIN/TS 18599-1 and the GModG.",
         r"$V$ ist also rund $0{,}76$ mal $V_{\mathrm{e}}$ — so setzen es DIN/TS 18599-1 und GModG pauschal an."),
        ("label",
         r"$V$ is the net volume — the starting point of every ventilation heat flow, in winter and in summer.",
         r"$V$ ist das Nettovolumen — Ausgangspunkt jedes Lüftungswärmestroms, im Winter wie im Sommer."),
    ]

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION
        H = HOUSE

        subtitle = section_heading(tr("Gross volume and net volume", "Bruttovolumen und Nettovolumen"))
        din = _din_ref(_references.cite("din-ts-18599-1", "din-en-12831-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        S, O = 0.37, np.array([-5.75, -0.7, 0.0])
        depth_vec = np.array([0.44, 0.32, 0.0])
        outer_pts = _to_scene(H["outer"], O, S)
        pf = _pf_house(H, O, S)
        furniture = _furnish_pf_house(H, O, S)["group"]
        outline = pf["outline"]
        x_l, x_r = outer_pts[0][0], outer_pts[1][0]
        w_dim = dim_arrow([x_l, O[1] - 0.24, 0], [x_r, O[1] - 0.24, 0], color=P_YELLOW)
        w_lbl = math_label(rf"{label_number(H['w'])}\,\mathrm{{m}}", np.array([(x_l + x_r) / 2, O[1] - 0.52, 0]),
                           size=LABEL_FONT_SIZE, color=P_YELLOW)
        e_dim = dim_arrow([x_l - 0.3, O[1], 0], [x_l - 0.3, outer_pts[4][1], 0], color=P_YELLOW)
        e_lbl = math_label(rf"{label_number(H['eave'])}\,\mathrm{{m}}", size=LABEL_FONT_SIZE, color=P_YELLOW)
        e_lbl.next_to(e_dim, LEFT, buff=0.1)
        r_x = x_r + depth_vec[0] + 0.3
        r_dim = dim_arrow([r_x, O[1], 0], [r_x, outer_pts[3][1], 0], color=P_YELLOW)
        r_lbl = math_label(rf"{label_number(H['ridge'], 1)}\,\mathrm{{m}}", size=LABEL_FONT_SIZE, color=P_YELLOW)
        r_lbl.next_to(r_dim, RIGHT, buff=0.1)
        self.play(Create(pf["group"]), FadeIn(furniture), run_time=1.4)
        self.play(GrowFromCenter(w_dim), FadeIn(w_lbl), GrowFromCenter(e_dim), FadeIn(e_lbl),
                  GrowFromCenter(r_dim), FadeIn(r_lbl), run_time=1.2)
        hold_for(self, N, "intro", used=2.6)

        caption = swap_caption(self, caption, subtitle_text(N, "gross"))
        level = ValueTracker(0.001)
        depth = ValueTracker(0.0)
        x0 = 0.25

        def area_e():
            return _shoelace(_clip_below(H["outer"], level.get_value()))

        gross_fill = always_redraw(lambda: _poly(_clip_below(H["outer"], level.get_value()), O, S, stroke_width=0,
                                                 fill_color=P_TEAL, fill_opacity=0.28))
        a_read = math_readout(lambda: rf"A_{{\mathrm{{e}}}} = {label_number(area_e(), 1)}\,\mathrm{{m^{{2}}}}",
                              np.array([x0, 1.85, 0]), size=BODY_FONT_SIZE, color=P_TEAL)
        self.add(gross_fill, a_read)
        self.play(level.animate.set_value(H["ridge"]), run_time=2.0, rate_func=linear)

        def back():
            off = depth_vec * depth.get_value() / H["depth"]
            pts = [p + off for p in outer_pts]
            edges = [Line(outer_pts[i], pts[i], color=P_WHITE, stroke_width=1.4, stroke_opacity=0.45) for i in (1, 2, 3, 4)]
            return VGroup(Polygon(*pts, color=P_WHITE, stroke_width=1.4, stroke_opacity=0.45), *edges)

        back_mob = always_redraw(back)
        ve_read = math_readout(
            lambda: rf"V_{{\mathrm{{e}}}} = {label_number(H['A_e'], 1)}\,\mathrm{{m^{{2}}}} \cdot {label_number(depth.get_value(), 1)}\,\mathrm{{m}} = "
                    rf"{label_number(H['A_e'] * depth.get_value())}\,\mathrm{{m^{{3}}}}",
            np.array([x0, 1.28, 0]), size=BODY_FONT_SIZE, color=P_WHITE)
        self.add(back_mob, ve_read)
        self.play(depth.animate.set_value(H["depth"]), run_time=1.8, rate_func=linear)
        ve_read.clear_updaters()
        d_start = outer_pts[1] + RIGHT * 0.12 + DOWN * 0.1
        d_dim = dim_arrow(d_start, d_start + depth_vec, color=P_YELLOW)
        d_lbl = math_label(rf"{label_number(H['depth'])}\,\mathrm{{m}}", size=LABEL_FONT_SIZE, color=P_YELLOW)
        d_lbl.next_to(d_dim.get_center(), DR, buff=0.04)
        self.play(GrowFromCenter(d_dim), FadeIn(d_lbl), run_time=0.6)
        hold_for(self, N, "gross")

        caption = swap_caption(self, caption, subtitle_text(N, "focus"))
        pieces = {name: _poly(pts, O, S, stroke_width=1, color=P_YELLOW, fill_color=P_YELLOW, fill_opacity=0.0)
                  for name, pts in H["pieces"].items()}
        self.add(*pieces.values())
        self.play(gross_fill.animate.set_opacity(0.0), run_time=1.2)
        self.remove(gross_fill)
        self.play(*[p.animate.set_fill(P_YELLOW, opacity=0.75) for p in pieces.values()], run_time=1.0)
        hold_for(self, N, "focus")

        caption = swap_caption(self, caption, subtitle_text(N, "subtract"))
        removed = ValueTracker(0.0)
        a_net_read = math_readout(
            lambda: rf"A = {label_number(H['A_e'], 1)}\,\mathrm{{m^{{2}}}} - {label_number(removed.get_value(), 1)}\,\mathrm{{m^{{2}}}} = "
                    rf"{label_number(H['A_e'] - removed.get_value(), 1)}\,\mathrm{{m^{{2}}}}",
            np.array([x0, 0.62, 0]), size=BODY_FONT_SIZE, color=P_ORANGE)
        self.add(a_net_read)
        for group in (("wall_l", "wall_r"), ("slab", "decke"), ("roof_l", "roof_r")):
            share = sum(_shoelace(H["pieces"][g]) for g in group)
            self.play(*[Indicate(pieces[g], color=P_WHITE, scale_factor=1.0) for g in group], run_time=0.5)
            self.play(*[FadeOut(pieces[g], scale=0.8) for g in group],
                      removed.animate.increment_value(share), run_time=0.9)
        inner_d = ValueTracker(H["depth"])
        di_read = math_readout(
            lambda: rf"d_{{\mathrm{{i}}}} = {label_number(H['depth'])}\,\mathrm{{m}} - 2 \cdot {label_number(H['wall'], 2)}\,\mathrm{{m}} = "
                    rf"{label_number(inner_d.get_value(), 2)}\,\mathrm{{m}}",
            np.array([x0, 0.05, 0]), size=BODY_FONT_SIZE, color=P_WHITE)
        self.add(di_read)
        self.play(inner_d.animate.set_value(H["d_i"]), run_time=1.0)
        hold_for(self, N, "subtract")

        caption = swap_caption(self, caption, subtitle_text(N, "fill"))
        lvl = ValueTracker(H["slab"])
        rooms = H["rooms"]

        def net_area():
            return sum(_shoelace(_clip_below(r, lvl.get_value())) for r in rooms)

        off_front = depth_vec * H["wall"] / H["depth"]
        off_back = depth_vec * (H["depth"] - H["wall"]) / H["depth"]

        def prism(pts, *, fill: float, stroke: float):
            if len(pts) < 3:
                return VGroup()
            front = [p + off_front for p in _to_scene(pts, O, S)]
            back = [p + off_back for p in _to_scene(pts, O, S)]
            faces = VGroup(Polygon(*back, stroke_color=P_ORANGE, stroke_width=stroke, stroke_opacity=0.55,
                                   fill_color=P_ORANGE, fill_opacity=fill * 0.45))
            for a, b in zip(range(len(front)), list(range(1, len(front))) + [0]):
                faces.add(Polygon(front[a], front[b], back[b], back[a], stroke_width=0,
                                  fill_color=P_ORANGE, fill_opacity=fill * 0.35))
            faces.add(*[Line(f, k, color=P_ORANGE, stroke_width=stroke, stroke_opacity=0.7) for f, k in zip(front, back)])
            faces.add(Polygon(*front, stroke_color=P_ORANGE, stroke_width=stroke, fill_color=P_ORANGE, fill_opacity=fill))
            return faces

        room_fill = always_redraw(lambda: VGroup(*[
            prism(_clip_below(r, lvl.get_value()), fill=0.5, stroke=0.0) for r in rooms
        ]))
        room_edges = VGroup(*[prism(r, fill=0.0, stroke=1.6) for r in rooms])
        v_read = math_readout(
            lambda: rf"V = {label_number(net_area(), 1)}\,\mathrm{{m^{{2}}}} \cdot {label_number(H['d_i'], 2)}\,\mathrm{{m}} = {label_number(net_area() * H['d_i'])}\,\mathrm{{m^{{3}}}}",
            np.array([x0, -0.52, 0]), size=BODY_FONT_SIZE, color=P_ORANGE)
        self.add(room_fill, v_read)
        self.play(Create(room_edges), pf["group"].animate.set_stroke(opacity=0.5), run_time=0.6)
        self.play(lvl.animate.set_value(H["top_in"]), run_time=2.4, rate_func=linear)
        og_c = np.mean(_to_scene(rooms[1], O, S), axis=0)
        v_sym = math_label("V", np.array([og_c[0], og_c[1] - 0.12, 0]) + off_front, size=FORMULA_FONT_SIZE, color=P_WHITE)
        loops = []
        for r in rooms:
            pts = [p + off_front for p in _to_scene(r, O, S)]
            mid = np.mean(pts, axis=0)
            ring = [mid + 0.72 * (p - mid) for p in pts]
            loops.append(smooth_path(ring + ring[:1]))

        def warm_air(rt):
            return [_streams([(loops, P_ORANGE)], rt, speed=0.22, waves=5)]

        self.play(FadeIn(v_sym, scale=1.3), *warm_air(0.5), run_time=0.5)
        hold_for(self, N, "fill", during=warm_air)

        caption = swap_caption(self, caption, subtitle_text(N, "ratio"))
        ratio = H["V"] / H["V_e"]
        bx, blen = 1.05, 3.9
        bar_e = Rectangle(width=blen, height=0.22, color=semio_color("light-5-9"), stroke_width=1.6).set_fill(semio_color("light-5-9"), 0.25)
        bar_e.move_to([bx + blen / 2, -1.0, 0])
        bar_v = Rectangle(width=blen * ratio, height=0.22, color=P_ORANGE, stroke_width=1.6).set_fill(P_ORANGE, 0.6)
        bar_v.move_to([bx + blen * ratio / 2, -1.36, 0])
        lbl_e = math_label(r"V_{\mathrm{e}}", np.array([bx - 0.12, -1.07, 0]), size=LABEL_FONT_SIZE, edge="right")
        lbl_v = math_label("V", np.array([bx - 0.12, -1.43, 0]), size=LABEL_FONT_SIZE, color=P_ORANGE, edge="right")
        val_e = math_label(rf"{label_number(H['V_e'])}\,\mathrm{{m^{{3}}}}", np.array([bx + blen + 0.14, -1.07, 0]),
                           size=LABEL_FONT_SIZE, edge="left")
        val_v = math_label(rf"{label_number(H['V'])}\,\mathrm{{m^{{3}}}}", np.array([bx + blen * ratio + 0.14, -1.43, 0]),
                           size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        self.play(stage.transition("ventilation.volume.gross-net.bar-gross", source=outline, target=bar_e), FadeIn(lbl_e), FadeIn(val_e), *warm_air(1.0), run_time=1.0)
        self.play(stage.transition("ventilation.volume.gross-net.bar-net", source=room_edges, target=bar_v), FadeIn(lbl_v), FadeIn(val_v), *warm_air(1.0), run_time=1.0)
        row, box, items = math_panel([
            ("v", "V", P_ORANGE), (None, r"\approx", None),
            ("f", label_number(ratio, 2), P_YELLOW), (None, r"\cdot", None),
            ("ve", r"V_{\mathrm{e}}", P_WHITE), (None, r"=", None),
            ("num", rf"{label_number(ratio, 2)} \cdot {label_number(H['V_e'])}\,\mathrm{{m^{{3}}}} \approx {label_number(V_NET)}\,\mathrm{{m^{{3}}}}", P_WHITE),
        ])
        self.play(stage.transition("ventilation.volume.gross-net.formula-v", source=v_sym, target=items["v"]), stage.transition("ventilation.volume.gross-net.formula-ve", source=lbl_e, target=items["ve"]), *warm_air(0.8), run_time=0.8)
        self.play(FadeIn(VGroup(*[m for m in row if m is not items["v"] and m is not items["ve"]])),
                  Create(box), *warm_air(0.7), run_time=0.7)
        ring = highlight_param(items, "f", color=P_YELLOW)
        self.play(Create(ring), *warm_air(0.4), run_time=0.4)
        hold_for(self, N, "ratio", during=warm_air)
        self.play(FadeOut(ring), *warm_air(0.2), run_time=0.2)

        caption = swap_caption(self, caption, subtitle_text(N, "label"))
        ring = highlight_param(items, "v", color=P_ORANGE)
        self.play(Create(ring), Indicate(v_sym, color=P_ORANGE), *warm_air(0.6), run_time=0.6)
        hold_for(self, N, "label", during=warm_air)
        self.play(FadeOut(ring), FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Air change rate n: animated exchange and a scale of uses
AIR_CHANGE_USES = [
    ("lager", 0.0, r"\text{Lagerraum ohne Nutzung}", GREY_B),
    ("passiv", 0.3, r"\text{Passivhaus mit Lüftungsanlage}", P_GREEN),
    ("buero", 2.0, r"\text{Büro}", P_CYAN),
    ("klasse", 4.0, r"\text{Klassenzimmer}", P_YELLOW),
    ("kueche", 15.0, r"\text{Gewerbeküche}", P_ORANGE),
    ("op", 20.0, r"\text{Operationssaal}", P_RED),
]
_USE_EN = {
    r"\text{Lagerraum ohne Nutzung}": r"\text{Unused storage room}",
    r"\text{Passivhaus mit Lüftungsanlage}": r"\text{Passive house with ventilation system}",
    r"\text{Büro}": r"\text{Office}",
    r"\text{Klassenzimmer}": r"\text{Classroom}",
    r"\text{Gewerbeküche}": r"\text{Commercial kitchen}",
    r"\text{Operationssaal}": r"\text{Operating theatre}",
}


class Beat2_Luftwechselrate(Scene):
    """🔄 Fresh air replaces room air at the rate n; typical uses morph onto a logarithmic n scale."""

    NARRATION = [
        ("volume",
         r"Start again from the air volume $V$ inside the house: $440\,\mathrm{m^3}$.",
         r"Wieder vom Luftvolumen $V$ im Haus ausgehen: $440\,\mathrm{m^3}$."),
        ("rate",
         r"The air change rate $n$ tells how often that volume is exchanged per hour.",
         r"Die Luftwechselrate $n$ sagt, wie oft dieses Volumen pro Stunde ausgetauscht wird."),
        ("hour",
         r"At $n = 0.5\,\mathrm{h^{-1}}$, $220\,\mathrm{m^3}$ of fresh air flow in during one hour.",
         r"Bei $n = 0{,}5\,\mathrm{h^{-1}}$ strömen in einer Stunde $220\,\mathrm{m^3}$ frische Luft herein."),
        ("one_change",
         "One air change means the entire volume is replaced — here after two hours.",
         "Ein Luftwechsel heißt: das ganze Volumen ist ersetzt — hier nach zwei Stunden."),
        ("product",
         r"Volume times air change rate — $V \cdot n$ — sets the ventilation airflow $\dot{V}$, in both seasons.",
         r"Volumen mal Luftwechselrate — $V \cdot n$ — bestimmt den Lüftungsvolumenstrom $\dot{V}$, in beiden Jahreszeiten."),
        ("home",
         r"Our $0.5\,\mathrm{h^{-1}}$ is the minimum air change for dwellings in DIN EN 12831-1.",
         r"Unsere $0{,}5\,\mathrm{h^{-1}}$ sind der Mindestluftwechsel für Wohnungen nach DIN EN 12831-1."),
        ("low",
         r"An unheated storeroom without use needs almost no air change; a passive house with ventilation unit about $0.3\,\mathrm{h^{-1}}$.",
         r"Ein unbeheizter Lagerraum ohne Nutzung braucht kaum Luftwechsel, ein Passivhaus mit Lüftungsanlage etwa $0{,}3\,\mathrm{h^{-1}}$."),
        ("mid",
         r"An office needs about $2\,\mathrm{h^{-1}}$, a classroom about $4\,\mathrm{h^{-1}}$.",
         r"Ein Büro braucht etwa $2\,\mathrm{h^{-1}}$, ein Klassenzimmer etwa $4\,\mathrm{h^{-1}}$."),
        ("high",
         r"A commercial kitchen about $15\,\mathrm{h^{-1}}$, an operating room about $20\,\mathrm{h^{-1}}$ per DIN 1946-4 — its air is renewed every $3\,\mathrm{min}$.",
         r"Eine Gewerbeküche etwa $15\,\mathrm{h^{-1}}$, ein Operationssaal nach DIN 1946-4 etwa $20\,\mathrm{h^{-1}}$ — dort ist die Luft alle $3\,\mathrm{min}$ neu."),
    ]


    def construct(self):
        apply_scene_style(self)
        morphs = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Air change rate n", "Luftwechselrate n"))
        din = _din_ref(_references.cite("din-en-12831-1", "din-1946-4"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "volume"))
        self.play(FadeIn(caption), run_time=0.3)

        S, O = 0.36, np.array([-6.3, -1.3, 0.0])
        outer = HOUSE["outer"]
        pf = _pf_house(HOUSE, O, S)
        furniture = _furnish_pf_house(HOUSE, O, S)["group"]
        win_in, win_out = pf["windows"][0], pf["windows"][3]
        frac = ValueTracker(0.0)

        def fill_y():
            return _level_for([outer], frac.get_value()) if frac.get_value() > 1e-3 else -1.0

        warm = always_redraw(lambda: _poly(_clip_above(outer, fill_y()), O, S, stroke_width=0, fill_color=P_ORANGE,
                                           fill_opacity=0.32).set_z_index(-1))
        fresh = always_redraw(lambda: _poly(_clip_below(outer, fill_y()), O, S, stroke_width=0, fill_color=P_BLUE,
                                            fill_opacity=0.45).set_z_index(-1))
        v_lbl = math_label(rf"V = {label_number(V_NET)}\,\mathrm{{m^{{3}}}}", np.array([O[0] + 5 * S, O[1] + 6.1 * S, 0]),
                           size=BODY_FONT_SIZE, color=P_WHITE)
        self.add(fresh)
        self.play(Create(pf["group"]), FadeIn(furniture), FadeIn(warm), FadeIn(v_lbl), run_time=1.6)
        hold_for(self, N, "volume", used=1.6)

        caption = swap_caption(self, caption, subtitle_text(N, "rate"))
        hours = ValueTracker(0.0)
        minutes = ValueTracker(0.0)
        clock = tracked_clock([-1.0, 0.95, 0], 0.62, minutes)
        t_read = math_readout(lambda: rf"t = {label_number(hours.get_value(), 1)}\,\mathrm{{h}}", np.array([-1.0, 0.0, 0]),
                              size=BODY_FONT_SIZE, color=P_CYAN, edge="center")
        x0 = 0.55
        n_lbl = math_label(rf"n = {label_number(N_RATE, 1)}\,\mathrm{{h^{{-1}}}}", np.array([x0, 1.75, 0]),
                           size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        x_i, y_i = win_in["x"], win_in["center"][1]
        x_o, y_o = win_out["x"], win_out["center"][1]
        in_paths = [smooth_path([np.array([x_i + dx, y_i + dy, 0]) for dx, dy in ((-0.8, -0.08), (0.0, -0.04), (0.9, -0.28))]
                                + [np.array([x_i + 2.2, O[1] + 0.25, 0])])]
        out_paths = [smooth_path([np.array([x_o + dx, y_o + dy, 0]) for dx, dy in ((-1.4, -0.22), (0.0, 0.02), (0.8, 0.37))])]
        streams = [(in_paths, P_BLUE), (out_paths, P_ORANGE)]
        guides = VGroup(flow_guides(in_paths, P_BLUE, opacity=0.22), flow_guides(out_paths, P_ORANGE, opacity=0.22))

        def exchange(rt):
            return [_streams(streams, rt, speed=0.6, waves=4)]

        self.play(FadeIn(clock["group"]), FadeIn(t_read), FadeIn(n_lbl), _open_sash(win_in, run_time=1.0),
                  _open_sash(win_out, run_time=1.0), run_time=1.0)
        self.play(FadeIn(guides), *exchange(0.8), run_time=0.8)
        hold_for(self, N, "rate", during=exchange)

        caption = swap_caption(self, caption, subtitle_text(N, "hour"))
        fresh_read = math_readout(
            lambda: rf"V_{{\mathrm{{frisch}}}} = V \cdot n \cdot t = {label_number(V_NET * N_RATE * hours.get_value())}\,\mathrm{{m^{{3}}}}",
            np.array([x0, 1.05, 0]), size=BODY_FONT_SIZE, color=P_BLUE)
        pct_read = math_readout(lambda: tr(rf"{label_number(100 * frac.get_value())}\,\%\;\text{{of the room air exchanged}}", rf"{label_number(100 * frac.get_value())}\,\%\;\text{{der Raumluft getauscht}}"),
                                np.array([x0, 0.45, 0]), size=LABEL_FONT_SIZE, color=P_BLUE)
        self.add(fresh_read, pct_read)

        def run_hour(h_to: float):
            rt = 3.2 * (h_to - hours.get_value())
            self.play(_streams(streams, rt, speed=0.75, waves=6), hours.animate.set_value(h_to),
                      minutes.animate.set_value(60.0 * h_to), frac.animate.set_value(min(1.0, N_RATE * h_to)),
                      run_time=rt, rate_func=linear)

        run_hour(1.0)
        flow_read = math_label(rf"\dot{{V}} = \frac{{{label_number(V_NET * N_RATE)}\,\mathrm{{m^{{3}}}}}}{{1\,\mathrm{{h}}}} = "
                               rf"{label_number(V_NET * N_RATE)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", np.array([x0, -0.35, 0]),
                               size=BODY_FONT_SIZE, color=P_TEAL, edge="left")
        snap = math_label(rf"V_{{\mathrm{{frisch}}}} = V \cdot n \cdot t = {label_number(V_NET * N_RATE)}\,\mathrm{{m^{{3}}}}",
                          np.array([x0, 1.05, 0]), size=BODY_FONT_SIZE, color=P_BLUE, edge="left")
        self.play(morphs.transition("ventilation.volume.air-change.flow-reading", source=snap, target=flow_read), *exchange(0.9), run_time=0.9)
        self.remove(snap)
        hold_for(self, N, "hour", during=exchange)

        caption = swap_caption(self, caption, subtitle_text(N, "one_change"))
        run_hour(2.0)
        full = math_label(rf"t = \frac{{1}}{{n}} = \frac{{1}}{{{label_number(N_RATE, 1)}\,\mathrm{{h^{{-1}}}}}} = {label_number(1 / N_RATE)}\,\mathrm{{h}}", np.array([-1.0, -0.65, 0]),
                          size=BODY_FONT_SIZE, color=P_CYAN)
        self.play(FadeIn(full, shift=UP * 0.1), Indicate(fresh, color=P_CYAN, scale_factor=1.0), *exchange(0.8),
                  run_time=0.8)
        hold_for(self, N, "one_change", during=exchange)

        caption = swap_caption(self, caption, subtitle_text(N, "product"))
        row, box, items = math_panel([
            ("v", "V", P_ORANGE), (None, r"\cdot", None), ("n", "n", P_CYAN), (None, "=", None),
            ("vd", r"\dot{V}", P_TEAL), (None, r"\;\text{in}\;\frac{\mathrm{m^{3}}}{\mathrm{h}}", None),
        ])
        self.play(morphs.transition("ventilation.volume.air-change.formula-v", source=v_lbl, target=items["v"]), morphs.transition("ventilation.volume.air-change.formula-n", source=n_lbl, target=items["n"]),
                  morphs.transition("ventilation.volume.air-change.formula-flow", source=flow_read, target=items["vd"]), *exchange(1.0), run_time=1.0)
        self.play(FadeIn(row), Create(box), *exchange(0.5), run_time=0.5)
        hold_for(self, N, "product", during=exchange)

        caption = swap_caption(self, caption, subtitle_text(N, "home"))
        self.remove(fresh)
        fresh_static = _poly(outer, O, S, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.45)
        self.add(fresh_static)
        self.play(*[FadeOut(m) for m in (fresh_read, pct_read, flow_read, full, t_read, n_lbl, guides, warm, clock["group"], furniture)],
                  run_time=0.6)
        scale = _n_scale(0.6, -0.62, 2.0, zero_drop=0.4)
        stage = np.array([-3.0, 0.4, 0.0])
        clock_pos = np.array([-5.6, 0.4, 0.0])
        house = VGroup(pf["group"], fresh_static, v_lbl)
        hours.set_value(0.0)
        minutes.set_value(0.0)
        clock["group"].scale(0.62).move_to(clock_pos)
        self.play(FadeIn(scale["group"]), house.animate.scale_to_fit_height(1.35).move_to(stage), run_time=1.2)
        self.play(FadeIn(clock["group"]), run_time=0.4)

        entries = [(N_RATE, tr(r"\text{Dwelling} \approx 0.5", r"\text{Wohnung} \approx 0{,}5"), P_ORANGE)] + [
            (n, rf"{tr(_USE_EN[name], name)} \approx {label_number(n, 1) if 0 < n < 1 else label_number(n)}", c) for _k, n, name, c in AIR_CHANGE_USES
        ]
        dots, labels, leaders = _scale_marks(scale, entries, x_text=1.2, bottom=-1.15)
        count = ValueTracker(0.0)

        def stage_label(name, color):
            top = math_label(name, size=BODY_FONT_SIZE, color=color).move_to(stage + UP * 0.95)
            val = math_readout(lambda: rf"n = {label_number(count.get_value(), 1)}\,\mathrm{{h^{{-1}}}}",
                               stage + DOWN * 1.05, size=BODY_FONT_SIZE, color=color, edge="center")
            return top, val

        def show_use(glyph, name, value, color, idx):
            count.set_value(0.0)
            minutes.set_value(0.0)
            top, val = stage_label(name, color)
            paths = []
            if glyph is not house:
                d = stage - glyph.get_center()
                glyph.shift(d)
                paths = [p.copy().shift(d) for p in glyph.air]

            def room_air(rt):
                return [_streams([(paths, color)], rt, speed=0.3 + 0.25 * np.sqrt(value), waves=3)] if paths else []

            if glyph is not house:
                self.play(FadeIn(glyph, scale=0.8), FadeIn(top), *room_air(0.6), run_time=0.6)
            else:
                self.play(FadeIn(top), run_time=0.4)
            self.add(val)
            self.play(count.animate.set_value(value), minutes.animate.set_value(60.0), *room_air(1.2), run_time=1.2,
                      rate_func=linear)
            glyph.clear_updaters()
            val.clear_updaters()
            name_val = VGroup(top, val)
            self.remove(top, val)
            self.add(name_val)
            self.play(morphs.transition(f"ventilation.volume.air-change.use-{idx}-dot", source=glyph, target=dots[idx]), morphs.transition(f"ventilation.volume.air-change.use-{idx}-label", source=name_val, target=labels[idx]),
                      Create(leaders[idx]), run_time=1.0)

        show_use(house, tr(r"\text{Dwelling}", r"\text{Wohnung}"), N_RATE, P_ORANGE, 0)
        hold_for(self, N, "home")
        for key, idxs in (("low", (0, 1)), ("mid", (2, 3)), ("high", (4, 5))):
            caption = swap_caption(self, caption, subtitle_text(N, key))
            for i in idxs:
                kind, value, name, color = AIR_CHANGE_USES[i]
                show_use(_use_glyph(kind, color), tr(_USE_EN[name], name), value, color, i + 1)
            if key == "high":
                renew = math_label(rf"\frac{{60\,\frac{{\mathrm{{min}}}}{{\mathrm{{h}}}}}}{{{label_number(20.0)}\,\mathrm{{h^{{-1}}}}}} = {label_number(60 / 20.0)}\,\mathrm{{min}}",
                                   stage + DOWN * 0.1, size=BODY_FONT_SIZE, color=P_RED)
                self.wait(1.0)
                self.play(morphs.transition("ventilation.volume.air-change.renew-minutes", source=labels[6], target=renew), run_time=1.5)
                self.play(Indicate(renew, color=P_RED, scale_factor=1.12), run_time=0.8)
            hold_for(self, N, key)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Volume flow V̇ in two spellings
class Beat3_Volumenstrom(Scene):
    """🌀 V · n as an area, per hour and per second — one airflow that Heating writes V · n and Cooling writes q_v,R."""

    NARRATION = [
        ("area",
         r"Volume times air change rate: $440\,\mathrm{m^3}$ high, $0.5\,\mathrm{h^{-1}}$ wide — the area is the volume flow $\dot{V}$, $220\,\mathrm{m^3/h}$.",
         r"Volumen mal Luftwechselrate: $440\,\mathrm{m^3}$ hoch, $0{,}5\,\mathrm{h^{-1}}$ breit — die Fläche ist der Volumenstrom $\dot{V}$, $220\,\mathrm{m^3/h}$."),
        ("hour",
         r"Those $220\,\mathrm{m^3}$ flow through the house within one hour — $3600\,\mathrm{s}$.",
         r"Diese $220\,\mathrm{m^3}$ strömen in einer Stunde durch das Haus — das sind $3600\,\mathrm{s}$."),
        ("second",
         r"Divided by $3600\,\mathrm{s/h}$, $0.061\,\mathrm{m^3/s}$ remain — about $61\,\mathrm{l/s}$.",
         r"Geteilt durch $3600\,\mathrm{s/h}$ bleiben $0{,}061\,\mathrm{m^3/s}$ — rund $61\,\mathrm{l/s}$."),
        ("spell",
         r"One airflow, two spellings: Heating writes $V \cdot n$ in $\mathrm{m^3/h}$, Cooling writes $q_{v,\mathrm{R}}$ in $\mathrm{m^3/s}$.",
         r"Ein Luftstrom, zwei Schreibweisen: Die Heizung schreibt $V \cdot n$ in $\mathrm{m^3/h}$, die Kühltechnik $q_{v,\mathrm{R}}$ in $\mathrm{m^3/s}$."),
        ("people",
         r"Cross-check by hygiene: four people need about $30\,\mathrm{m^3/h}$ each — $120\,\mathrm{m^3/h}$ in total.",
         r"Gegenprobe Hygiene: Vier Personen brauchen je etwa $30\,\mathrm{m^3/h}$, zusammen $120\,\mathrm{m^3/h}$."),
        ("cover",
         r"That is below $220\,\mathrm{m^3/h}$ — the minimum air change $n = 0.5\,\mathrm{h^{-1}}$ covers the hygiene demand, in winter and in summer.",
         r"Das liegt unter $220\,\mathrm{m^3/h}$ — der Mindestluftwechsel $n = 0{,}5\,\mathrm{h^{-1}}$ deckt den Hygienebedarf ab, im Winter wie im Sommer."),
    ]

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Volume flow: one airflow, two notations", "Volumenstrom: ein Luftstrom, zwei Schreibweisen"))
        din = _din_ref(_references.cite("din-en-12831-1", "din-en-16798-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "area"))
        self.play(FadeIn(caption), run_time=0.3)

        ox, oy, ux, uy = -5.0, -0.6, 3.4, 0.0040
        v_tr, n_tr = ValueTracker(0.0), ValueTracker(0.0)
        x_end, y_end = ox + 1.08 * ux, oy + 640 * uy
        axes = VGroup(
            Arrow([ox, oy, 0], [x_end, oy, 0], buff=0, color=P_WHITE, stroke_width=2.4, tip_length=0.16),
            Arrow([ox, oy, 0], [ox, y_end, 0], buff=0, color=P_WHITE, stroke_width=2.4, tip_length=0.16),
            *[Line([ox + n * ux, oy, 0], [ox + n * ux, oy - 0.1, 0], color=P_WHITE, stroke_width=2) for n in (0.5, 1.0)],
            math_label(label_number(0.5, 1), np.array([ox + 0.5 * ux, oy - 0.3, 0]), size=LABEL_FONT_SIZE),
            math_label("1", np.array([ox + ux, oy - 0.3, 0]), size=LABEL_FONT_SIZE),
            math_label(r"n\;\text{in}\;\mathrm{h^{-1}}", np.array([x_end + 0.2, oy - 0.07, 0]), size=LABEL_FONT_SIZE, edge="left"),
            math_label(r"V\;\text{in}\;\mathrm{m^{3}}", np.array([ox, y_end + 0.3, 0]), size=LABEL_FONT_SIZE),
        )

        def area_rect():
            w, h = max(0.12, n_tr.get_value() * ux), max(0.004, v_tr.get_value() * uy)
            return Rectangle(width=w, height=h, color=P_TEAL, stroke_width=2, fill_color=P_TEAL,
                             fill_opacity=0.4).move_to([ox + w / 2, oy + h / 2, 0])

        v_slide = always_redraw(lambda: Line([ox, oy, 0], [ox, oy + max(0.004, v_tr.get_value() * uy), 0],
                                             color=P_ORANGE, stroke_width=7))
        n_slide = always_redraw(lambda: Line([ox, oy, 0], [ox + max(0.004, n_tr.get_value() * ux), oy, 0],
                                             color=P_CYAN, stroke_width=7))
        area = always_redraw(area_rect)
        v_read = math_readout(lambda: rf"V = {label_number(v_tr.get_value())}\,\mathrm{{m^{{3}}}}",
                              lambda: [ox - 0.2, oy + max(0.15, v_tr.get_value() * uy), 0],
                              size=BODY_FONT_SIZE, color=P_ORANGE, edge="right")
        n_read = math_readout(lambda: rf"n = {label_number(n_tr.get_value(), 1)}\,\mathrm{{h^{{-1}}}}",
                              [ox + 0.5 * ux, oy - 0.68, 0], size=BODY_FONT_SIZE, color=P_CYAN, edge="center")
        a_read = math_readout(lambda: rf"\dot{{V}} = {label_number(v_tr.get_value() * n_tr.get_value())}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}",
                              [ox + 0.5 * ux + 0.4, oy + 440 * uy / 2, 0], size=BODY_FONT_SIZE, color=P_TEAL)
        self.play(FadeIn(axes), run_time=0.8)
        self.add(area, v_slide, n_slide, v_read, n_read, a_read)
        self.play(v_tr.animate.set_value(V_NET), run_time=1.8, rate_func=linear)
        self.play(n_tr.animate.set_value(N_RATE), run_time=1.8, rate_func=linear)
        row, box, items = math_panel([
            ("v", "V", P_ORANGE), (None, r"\cdot", None), ("n", "n", P_CYAN), (None, "=", None),
            ("vd", r"\dot{V}", P_TEAL), (None, "=", None),
            ("num", rf"{label_number(V_NET)}\,\mathrm{{m^{{3}}}} \cdot {label_number(N_RATE, 1)}\,\mathrm{{h^{{-1}}}} = {label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_WHITE),
        ])
        self.play(stage.transition("ventilation.volume.flow.formula-v", source=v_read, target=items["v"]), stage.transition("ventilation.volume.flow.formula-n", source=n_read, target=items["n"]),
                  stage.transition("ventilation.volume.flow.formula-flow", source=a_read, target=items["vd"]), run_time=1.0)
        self.play(FadeIn(VGroup(*[m for m in row if m not in (items["v"], items["n"], items["vd"])])), Create(box),
                  run_time=0.6)
        hold_for(self, N, "area")

        caption = swap_caption(self, caption, subtitle_text(N, "hour"))
        x0, width, sy = 1.3, 5.0, 0.95
        t_tr = ValueTracker(0.0)
        track = Rectangle(width=width, height=0.5, color=P_WHITE, stroke_width=2).set_fill(P_DEEP_DARK, 1.0)
        track.move_to([x0 + width / 2, sy, 0])
        minute_ticks = VGroup(*[Line([x0 + width * i / 12, sy - 0.25, 0], [x0 + width * i / 12, sy - 0.15, 0],
                                     color=P_WHITE, stroke_width=1.4) for i in range(1, 12)])
        flow_fill = always_redraw(lambda: Rectangle(
            width=max(0.025, width * t_tr.get_value() / 3600.0), height=0.42, stroke_width=0, fill_color=P_BLUE,
            fill_opacity=0.85).move_to([x0 + max(0.025, width * t_tr.get_value() / 3600.0) / 2, sy, 0]))
        hour_dim = dim_arrow([x0, sy + 0.55, 0], [x0 + width, sy + 0.55, 0], color=P_YELLOW)
        hour_lbl = math_label(r"1\,\mathrm{h} = 3600\,\mathrm{s}", np.array([x0 + width / 2, sy + 0.9, 0]),
                              size=BODY_FONT_SIZE, color=P_YELLOW)
        t_read = math_readout(lambda: rf"t = {label_number(t_tr.get_value())}\,\mathrm{{s}}", [x0, sy - 0.65, 0],
                              size=BODY_FONT_SIZE, color=P_YELLOW)
        dv_read = math_readout(
            lambda: rf"\Delta V = \dot{{V}} \cdot t = {_amount(V_DOT_S * t_tr.get_value())}\,\mathrm{{m^{{3}}}}",
            [x0, sy - 1.15, 0], size=BODY_FONT_SIZE, color=P_BLUE)
        self.play(FadeIn(track), FadeIn(minute_ticks), GrowFromCenter(hour_dim), FadeIn(hour_lbl), run_time=0.8)
        self.add(flow_fill, t_read, dv_read)
        self.play(t_tr.animate.set_value(3600.0), run_time=2.4, rate_func=linear)
        hold_for(self, N, "hour")

        caption = swap_caption(self, caption, subtitle_text(N, "second"))
        self.play(t_tr.animate.set_value(1.0), run_time=3.0)
        per_s = math_label(
            rf"\frac{{{label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}}}{{3600\,\frac{{\mathrm{{s}}}}{{\mathrm{{h}}}}}} = {label_number(V_DOT_S, 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}"
            rf" \approx {label_number(V_DOT_S * 1000)}\,\frac{{\mathrm{{l}}}}{{\mathrm{{s}}}}",
            np.array([x0 + width / 2, -1.0, 0]), size=BODY_FONT_SIZE, color=P_TEAL)
        self.play(stage.transition("ventilation.volume.flow.per-second", source=a_read, target=per_s), run_time=1.0)
        hold_for(self, N, "second")

        caption = swap_caption(self, caption, subtitle_text(N, "spell"))
        live = [area, v_slide, n_slide, v_read, n_read, a_read, flow_fill, t_read, dv_read]
        for m in live:
            m.clear_updaters()
        old_panel = VGroup(row, box)
        self.play(*[FadeOut(m) for m in (axes, track, minute_ticks, hour_dim, hour_lbl, area, v_slide, n_slide, v_read,
                                         n_read, flow_fill, t_read, dv_read, old_panel)], run_time=0.8)

        def card(head: str, symbol: str, value: str, color, cx: float):
            frame = RoundedRectangle(width=4.4, height=2.5, corner_radius=0, color=color, stroke_width=2)
            lines = VGroup(body_text(head, font_size=LABEL_FONT_SIZE, color=color),
                           math_label(symbol, size=FORMULA_FONT_SIZE + 6, color=P_WHITE),
                           math_label(value, size=BODY_FONT_SIZE, color=color)).arrange(DOWN, buff=0.3)
            return VGroup(frame, lines).move_to([cx, 0.35, 0])

        card_h = card(tr("Heating · Winter", "Heizung · Winter"), r"V \cdot n", rf"{label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_ORANGE, -3.4)
        card_k = card(tr("Cooling · Summer", "Kühltechnik · Sommer"), r"q_{v,\mathrm{R}}", rf"{label_number(V_DOT_S, 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}", P_CYAN, 3.4)
        to_s = Arrow([-1.05, 0.65, 0], [1.05, 0.65, 0], buff=0, color=P_WHITE, stroke_width=2.4, tip_length=0.16)
        to_h = Arrow([1.05, 0.0, 0], [-1.05, 0.0, 0], buff=0, color=P_WHITE, stroke_width=2.4, tip_length=0.16)
        to_s_lbl = math_label(r"÷\,3600", np.array([0, 1.0, 0]), size=BODY_FONT_SIZE)
        to_h_lbl = math_label(r"\cdot\,3600", np.array([0, -0.35, 0]), size=BODY_FONT_SIZE)
        self.play(FadeIn(card_h[0]), FadeIn(card_h[1][0]), FadeIn(card_h[1][1]), stage.transition("ventilation.volume.flow.card-heating", source=a_read, target=card_h[1][2]),
                  run_time=0.9)
        self.play(FadeIn(card_k[0]), FadeIn(card_k[1][0]), FadeIn(card_k[1][1]), stage.transition("ventilation.volume.flow.card-cooling", source=per_s, target=card_k[1][2]),
                  GrowArrow(to_s), FadeIn(to_s_lbl), GrowArrow(to_h), FadeIn(to_h_lbl), run_time=1.2)
        row2, box2, items2 = math_panel([
            ("vd", r"\dot{V}", P_TEAL), (None, "=", None), ("vn", r"V \cdot n", P_ORANGE), (None, "=", None),
            ("h", rf"{label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_ORANGE), (None, "=", None),
            ("s", rf"{label_number(V_DOT_S, 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}", P_CYAN), (None, "=", None),
            ("q", r"q_{v,\mathrm{R}}", P_CYAN),
        ])
        self.play(stage.transition("ventilation.volume.flow.spell-vn", source=card_h[1][1], target=items2["vn"]), stage.transition("ventilation.volume.flow.spell-h", source=card_h[1][2], target=items2["h"]),
                  stage.transition("ventilation.volume.flow.spell-q", source=card_k[1][1], target=items2["q"]), stage.transition("ventilation.volume.flow.spell-s", source=card_k[1][2], target=items2["s"]),
                  FadeIn(items2["vd"]), Create(box2), FadeIn(VGroup(*[m for m in row2 if m not in items2.values()])),
                  run_time=1.2)
        hold_for(self, N, "spell")

        caption = swap_caption(self, caption, subtitle_text(N, "people"))
        metre = ROOM_METRE
        wall_t, floor_t, ceil_t = _manim_module.ROOM_WALL_M * metre, _manim_module.ROOM_FLOOR_M * metre, _manim_module.ROOM_CEILING_M * metre
        clear_w, clear_h = _manim_module.ROOM_CLEAR_M[0] * metre, _manim_module.ROOM_CLEAR_M[1] * metre
        room_c = np.array([-3.95, 0.74, 0.0])
        floor_top = float(room_c[1] - clear_h / 2)
        room = _manim_module.room_shell(room_c, clear_w, clear_h, wall=wall_t, slab=floor_t, ceiling=ceil_t)
        occupants = _manim_module.room_occupants(floor_top, room_c[0] - clear_w / 2, metre, rate=0.0)
        persons = list(occupants["group"])
        assert len(persons) == PERSONS
        breaths = _manim_module.breath_paths(occupants["mouths"], metre)

        def breath(rt):
            return [flow_animation([(breaths, P_WHITE)], waves=3, radius=0.035, cycles=0.45 * rt)]

        room_lbl = math_label(tr(rf"{PERSONS}\;\text{{people}}", rf"{PERSONS}\;\text{{Personen}}"), np.array([room_c[0], room_c[1] + clear_h / 2 + ceil_t + 0.38, 0]),
                              size=BODY_FONT_SIZE, color=P_ORANGE)
        bx, unit, row_h = -0.15, 5.4 / V_DOT, 0.45
        bar_n = Rectangle(width=V_DOT * unit, height=row_h, color=P_TEAL, stroke_width=1.6, fill_color=P_TEAL,
                          fill_opacity=0.5).move_to([bx + V_DOT * unit / 2, 1.2, 0])
        lbl_n = math_label(rf"V \cdot n = {label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", np.array([bx, 1.75, 0]),
                           size=BODY_FONT_SIZE, color=P_TEAL, edge="left")
        count = ValueTracker(0.0)
        lbl_p = math_readout(lambda: rf"{PERSONS} \cdot {label_number(PER_PERSON)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}} = {label_number(count.get_value())}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}",
                             [bx, 0.55, 0], size=BODY_FONT_SIZE, color=P_BLUE)
        value_h, value_k = card_h[1][2], card_k[1][2]
        card_h[1].remove(value_h)
        card_k[1].remove(value_k)
        self.play(FadeOut(VGroup(card_h, card_k, to_s, to_h, to_s_lbl, to_h_lbl, value_k, VGroup(row2, box2))),
                  stage.transition("ventilation.volume.flow.bar-people-total", source=value_h, target=bar_n), run_time=0.9)
        self.play(Create(room), FadeIn(room_lbl), FadeIn(lbl_n), *[FadeIn(p) for p in persons], *breath(1.0), run_time=1.0)
        self.add(lbl_p)
        for i, person in enumerate(persons):
            seg = Rectangle(width=PER_PERSON * unit, height=row_h, color=P_BLUE, stroke_width=1.6,
                            fill_color=P_BLUE, fill_opacity=0.6)
            seg.move_to([bx + (i + 0.5) * PER_PERSON * unit, 0.1, 0])
            seg_lbl = math_label(label_number(PER_PERSON), seg.get_center() + DOWN * 0.07, size=LABEL_FONT_SIZE, color=P_WHITE)
            self.play(stage.transition(f"ventilation.volume.flow.person-{i}", source=_still(person), target=seg), FadeIn(seg_lbl, scale=0.8, rate_func=rush_from),
                      count.animate.set_value(PER_PERSON * (i + 1)), run_time=0.8)
        count.set_value(PER_PERSON * PERSONS)
        lbl_p.clear_updaters()
        hold_for(self, N, "people", during=breath)

        caption = swap_caption(self, caption, subtitle_text(N, "cover"))
        x_a, x_b = bx + PERSONS * PER_PERSON * unit, bx + V_DOT * unit
        reserve = dim_arrow([x_a, -0.2, 0], [x_b, -0.2, 0], color=P_YELLOW)
        reserve_lbl = math_label(tr(rf"\mathrm{{reserve}}\;{label_number(V_DOT - PERSONS * PER_PERSON)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", rf"\mathrm{{Reserve}}\;{label_number(V_DOT - PERSONS * PER_PERSON)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}"),
                                 np.array([(x_a + x_b) / 2, -0.52, 0]), size=LABEL_FONT_SIZE, color=P_YELLOW)
        row3, box3, items3 = math_panel([
            ("p", rf"{PERSONS} \cdot {label_number(PER_PERSON)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}} = {label_number(PERSONS * PER_PERSON)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_BLUE),
            (None, "<", None),
            ("n", rf"V \cdot n = {label_number(V_DOT)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_TEAL),
        ], edge_buff=1.7)
        self.play(stage.transition("ventilation.volume.flow.cover-people", source=lbl_p, target=items3["p"]), stage.transition("ventilation.volume.flow.cover-total", source=lbl_n, target=items3["n"]),
                  FadeIn(VGroup(*[m for m in row3 if m not in items3.values()])), Create(box3), run_time=1.0)
        self.play(GrowFromCenter(reserve), FadeIn(reserve_lbl), FadeOut(lbl_n), FadeOut(lbl_p),
                  _dim(VGroup(room_lbl, *persons), 0.25), run_time=0.8)
        chip_h = _handover_chip(tr(r"\to\;\text{Heating:}\;V \cdot n", r"\to\;\text{Heizung:}\;V \cdot n"), P_ORANGE, LABEL_FONT_SIZE)
        chip_k = _handover_chip(tr(r"\to\;\text{Cooling:}\;q_{v,\mathrm{R}}", r"\to\;\text{Kühltechnik:}\;q_{v,\mathrm{R}}"), P_CYAN, LABEL_FONT_SIZE)
        # lbl_n has just faded — park the hand-over stack in that free slot above the V·n bar
        # (never right of the bar: that clips the frame edge).
        chips = VGroup(chip_h, chip_k).arrange(DOWN, buff=0.18, aligned_edge=LEFT)
        room_right = float(room_c[0] + clear_w / 2 + wall_t)
        right_limit = 6.15
        chips.next_to(bar_n, UP, buff=0.18)
        chips.align_to(bar_n, LEFT)
        if chips.get_right()[0] > right_limit:
            chips.shift(LEFT * (chips.get_right()[0] - right_limit))
        if chips.get_left()[0] < room_right + 0.3:
            max_w = max(2.0, right_limit - (room_right + 0.3))
            if chips.width > max_w:
                chips.scale(max_w / chips.width)
            chips.next_to(bar_n, UP, buff=0.18)
            chips.align_to(bar_n, LEFT)
            if chips.get_right()[0] > right_limit:
                chips.shift(LEFT * (chips.get_right()[0] - right_limit))
        self.play(FadeIn(chips, shift=UP * 0.08), run_time=0.6)
        hold_for(self, N, "cover")
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
        #endregion
#endregion
