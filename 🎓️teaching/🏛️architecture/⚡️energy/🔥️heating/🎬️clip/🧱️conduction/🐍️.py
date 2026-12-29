"""🔥 Heating — Transmission (opaque envelope).

Six beats on the generate-manim-tutorial template: two bricks reaching
equilibrium, the R-value read off a stretching insulation slab, the U-value as
watts through one square metre that tiles into a wall, a watt comparison of
three wall standards against everyday devices, the envelope sum with animated
heat flows, and thermal bridges from the "walls as paper" abstraction. Every
formula is typeset with ``math_panel`` / ``math_label``, every shown value is
counted from zero and read from the drawing.

https://www.din.de/de/mitwirken/normenausschuesse/nabau/veroeffentlichungen/wdc-beuth:din21:283203567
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
_clock = importlib.import_module("🎓️teaching.🧰️interop.🕐️clock.🐍️")



_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
body_text = _manim_module.body_text
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
PASTEL_PURPLE = _manim_module.PASTEL_PURPLE
PASTEL_WHITE = _manim_module.PASTEL_WHITE
PASTEL_CYAN = _manim_module.PASTEL_CYAN
PASTEL_ORANGE = _manim_module.PASTEL_ORANGE
PASTEL_YELLOW = _manim_module.PASTEL_YELLOW
PASTEL_RED = _manim_module.PASTEL_RED
PASTEL_BLUE = _manim_module.PASTEL_BLUE
PASTEL_GREEN = _manim_module.PASTEL_GREEN
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
highlight_param = _manim_module.highlight_param
dim_arrow = _manim_module.dim_arrow
flow_animation = _manim_module.flow_animation
flow_guides = _manim_module.flow_guides
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
ripples = _manim_module.ripples
house_section = _manim_module.house_section
window_glyph = _manim_module.window_glyph
emphasize_casement = _manim_module.emphasize_casement
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
thermometer_glyph = _manim_module.thermometer_glyph
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
in_place = _manim_module.in_place
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
load_vo_timing = _manim_module.load_vo_timing
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
label_number = _manim_module.label_number
TOASTER_RATE = 8.0
TOASTER_WARM_S = 60.0

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent topic title — Write once on Beat1, self.add() on later beats.
TITLE_DE = "Transmission"


#region Shared numbers
UNIT_R = r"\frac{\mathrm{m^{2}\,K}}{\mathrm{W}}"
UNIT_U = r"\frac{\mathrm{W}}{\mathrm{m^{2}\,K}}"
UNIT_LAM = r"\frac{\mathrm{W}}{\mathrm{m\,K}}"
UNIT_PSI = r"\frac{\mathrm{W}}{\mathrm{m\,K}}"
UNIT_H = r"\frac{\mathrm{W}}{\mathrm{K}}"
#region Wall build-ups
R_SI, R_SE = 0.13, 0.04
LAMBDA_INSULATION = 0.035
DT_DESIGN = 20.0
WALL_AREA = 25.0
BRICK = PASTEL_ORANGE
PLASTER = semio_color("light-5-7")
INSULATION = PASTEL_YELLOW


def _wall_layers(insulation_d: float) -> list[tuple[str, float, float, str]]:
    """🧱 Layers of the 1960 brick wall from inside to outside, optionally with an ETICS insulation layer."""
    layers = [("Innenputz", 0.015, 0.70, PLASTER), ("Vollziegel", 0.365, 0.75, BRICK)]
    if insulation_d > 0:
        layers.append((tr("Insulation", "Dämmung"), insulation_d, LAMBDA_INSULATION, INSULATION))
    layers.append(("Außenputz", 0.02, 0.87, PLASTER))
    return layers


def _r_total(layers) -> float:
    """➕ R_T = R_si + Σ d/λ + R_se (DIN EN ISO 6946)."""
    return R_SI + sum(d / lam for _n, d, lam, _c in layers) + R_SE


def _u_value(layers) -> float:
    """🔁 U-value rounded to the two decimals shown on screen."""
    return round(1.0 / _r_total(layers), 2)


WALLS = [
    ("Ungedämmt (Ziegel 1960)", _wall_layers(0.0)),
    (r"Gedämmt (12 cm)", _wall_layers(0.12)),
    (r"Hochgedämmt (30 cm)", _wall_layers(0.30)),
]
_WALL_EN = {"Ungedämmt (Ziegel 1960)": "Uninsulated (1960 brick)", "Gedämmt (12 cm)": "Insulated (12 cm)", "Hochgedämmt (30 cm)": "Highly insulated (30 cm)"}
U_INSULATED = _u_value(WALLS[1][1])
R_INSULATED = round(_r_total(WALLS[1][1]), 2)
D_INSULATED = round(sum(d for _n, d, _l, _c in WALLS[1][1]), 2)
#endregion

#region Envelope of the example house
_ENVELOPE_COLORS = (PASTEL_ORANGE, PASTEL_RED, PASTEL_CYAN, PASTEL_YELLOW, PASTEL_GREEN)
ENVELOPE = [(name, area, u, delta, color) for (name, area, u, delta), color in zip(_example.ENVELOPE, _ENVELOPE_COLORS)]
ENVELOPE_EN = _example.ENVELOPE_EN
ENVELOPE_AREA = sum(a for _n, a, _u, _t, _c in ENVELOPE)
PHI_T = sum(a * u * t for _n, a, u, t, _c in ENVELOPE)
H_T = PHI_T / DT_DESIGN
#endregion

#region Envelope house layout
ENVELOPE_HOUSE = (np.array([-4.35, 0.3325, 0.0]), 0.975)
ENVELOPE_SLIDE = 4.35
SOIL_LABEL_W = 1.95
SOIL_DEPTH, SOIL_FLOW = 0.26, 0.22
ENVELOPE_HEAD_Y, ENVELOPE_ROW_YS, ENVELOPE_SUM_Y = 2.25, [1.46, 0.95, 0.44, -0.07, -0.58], -1.06
ENVELOPE_STACK_BASE = -1.18
ENVELOPE_PANEL_BUFF = 1.85
COMPARE_PANEL_BUFF = 1.84
#endregion

#region Thermal bridge example
CORNER_D, CORNER_LEG, CORNER_H, PSI_E = 0.40, 2.0, 6.0, -0.08
BALCONY_PSI, BALCONY_L = 0.5, 8.0
DU_WB = (0.10, 0.05)
#endregion
#endregion


#region Beat helpers
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Part 2 rests on the same norms the conduction beats of the fundamentals clip cite, so this
    mirrors ``_din_ref`` in ``1_introduction/scene_1.py`` exactly (same size,
    colour, opacity, corner): DIN EN ISO 6946 for the R- and U-value of a
    building component, DIN EN ISO 13789 for the envelope-wide transmission
    coefficient, DIN 4108-2 for the envelope insulation requirement the
    air-pocket beat is really about. Dim so it reads as a footnote, never
    competing with the diagram. The formula panel sits on the bottom edge, so
    this corner is clear in every beat.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref


#region Formula panel morphs
def _formula_zone(mob):
    """🏷️ Mark a flying copy as formula content so the layout guard treats it like the panel."""
    for part in mob.get_family():
        part._layout_zone = "formula"
    return mob


def _fly_into(scene, stage, prefix, panel, sources: dict, *, run_time: float = 1.2, arc: float | dict = 0.0):
    """🧲 Copies of drawn values fly into their empty panel slots (on an ``arc``, one for all or one per key, where the straight way would cross a label), then the rest of the formula and its box appear."""
    row, box, items = panel
    targets = [items[key] for key in sources]
    rest = VGroup(*[m for m in row.submobjects if all(m is not t for t in targets)])
    copies = {key: _formula_zone(src.copy().clear_updaters()) for key, src in sources.items()}
    scene.play(*[copies[key].animate(path_arc=arc.get(key, 0.0) if isinstance(arc, dict) else arc).move_to(items[key]) for key in sources], run_time=run_time * 0.6)
    scene.play(*[stage.transition(f"{prefix}.{key}", source=copies[key], target=items[key]) for key in sources], FadeIn(rest), Create(box),
               run_time=run_time * 0.4)


def _drop_panel(scene, panel, *, run_time: float = 0.4):
    """🧹 Clear the formula panel before the next one is filled."""
    scene.play(FadeOut(panel[0]), FadeOut(panel[1]), run_time=run_time)
#endregion


#region Geometry glyphs
def _flow_lines(segments):
    """➡️ Straight tracks for heat particles — one ``Line`` per ``(start, end)``."""
    return VGroup(*[Line(np.array(a, dtype=float), np.array(b, dtype=float)) for a, b in segments])


def _span(a, b, color: str = PASTEL_ORANGE):
    """📏 Measured span with end ticks that tolerates zero length while it is drawn out."""
    a, b = np.array(a, dtype=float), np.array(b, dtype=float)
    v = b - a
    length = float(np.linalg.norm(v))
    n = np.array([-v[1], v[0], 0.0]) / length if length > 1e-6 else np.array([0.0, 1.0, 0.0])
    end = b if length > 1e-4 else a + np.array([1e-4, 0.0, 0.0])
    tick = 0.12
    return VGroup(
        Line(a, end, color=color, stroke_width=3),
        Line(a - n * tick, a + n * tick, color=color, stroke_width=2),
        Line(b - n * tick, b + n * tick, color=color, stroke_width=2),
    )


def _temp_color(theta: float):
    """🌡️ Block colour from its temperature: blue at 0 °C, violet at 20 °C, red at 40 °C."""
    t = float(np.clip(theta / 40.0, 0.0, 1.0))
    if t < 0.5:
        return interpolate_color(ManimColor(PASTEL_BLUE), ManimColor(PASTEL_PURPLE), t * 2)
    return interpolate_color(ManimColor(PASTEL_PURPLE), ManimColor(PASTEL_RED), (t - 0.5) * 2)


DIFFUSION_RATE = 5.5
HALF_MODES = np.arange(1, 401, 2)


def _brick_theta(x, s: float):
    """🧮 Temperature across two bricks of equal width touching at ``x = 1`` (positions ``x`` in 0…2, ends insulated), started at 40 °C and 0 °C and conducting for the dimensionless time ``s`` — the cosine series of the heat equation, a step at ``s = 0``.

    https://en.wikipedia.org/wiki/Heat_equation
    """
    x = np.asarray(x, dtype=float)
    if s <= 1e-9:
        return np.where(x < 1.0, 40.0, 0.0)
    n = HALF_MODES
    c = 80.0 * np.sin(n * np.pi / 2) / (n * np.pi) * np.exp(-DIFFUSION_RATE * s * n ** 2)
    return 20.0 + (c[None, :] * np.cos(np.outer(x, n) * np.pi / 2)).sum(axis=1)


def _brick_mean(s: float) -> float:
    """📊 Mean temperature of the initially hot brick at time ``s``; the cold brick has ``40 − mean``."""
    n = HALF_MODES
    return float(20.0 + (160.0 / (n * np.pi) ** 2 * np.exp(-DIFFUSION_RATE * s * n ** 2)).sum())


def _brick_pair(center, w: float, h: float, tau, *, strips: int = 14):
    """🚧 Two solid bodies in contact, end to end: the pair's temperature field as colour strips that follow ``tau`` and the outline of each body — nothing else, so the colour is the only thing that changes."""
    cx, cy = float(center[0]), float(center[1])
    sw = w / strips
    cells = VGroup(*[Rectangle(width=sw * 1.04, height=h, stroke_width=0, fill_opacity=1.0).move_to(np.array([cx - w + sw * (k + 0.5), cy, 0.0])) for k in range(2 * strips)])
    positions = (np.arange(2 * strips) + 0.5) / strips

    def paint(group):
        for cell, theta in zip(group, _brick_theta(positions, tau.get_value())):
            cell.set_fill(_temp_color(float(theta)), opacity=1.0)

    cells.add_updater(paint)
    paint(cells)
    outlines = VGroup(*[Rectangle(width=w, height=h, stroke_color=PASTEL_WHITE, stroke_width=2.6, fill_opacity=0).move_to(np.array([cx + dx, cy, 0.0])) for dx in (-w / 2, w / 2)])
    return {"cells": cells, "outlines": outlines, "group": VGroup(cells, outlines), "x0": cx - w, "span": 2 * w, "y": cy}


def _pair_profile(pair, y_low: float, y_high: float, tau):
    """📉 Live temperature profile θ(x) under a ``_brick_pair`` over the same x-extent, coloured by its own temperature, with the 0, 20 and 40 °C ticks at the left, the dashed 20 °C equilibrium line and the joint of the two bodies; returns ``frame`` and ``line``."""
    x0, span = pair["x0"], pair["span"]
    point = lambda x, v: np.array([x0 + span * x / 2.0, y_low + (y_high - y_low) * v / 40.0, 0.0])
    xs = np.linspace(0.0, 2.0, 49)
    line = VGroup(*[Line(point(a, 0), point(b, 0), stroke_width=4.2) for a, b in zip(xs, xs[1:])])

    def redraw(group):
        theta = _brick_theta(xs, tau.get_value())
        for k, piece in enumerate(group):
            piece.put_start_and_end_on(point(xs[k], float(theta[k])), point(xs[k + 1], float(theta[k + 1])))
            piece.set_stroke(_temp_color(float(theta[k] + theta[k + 1]) / 2))

    line.add_updater(redraw)
    redraw(line)
    ticks = VGroup(*[VGroup(Line(point(0, v) + LEFT * 0.09, point(0, v), color=PASTEL_WHITE, stroke_width=1.6),
                            math_label(rf"{v}", point(0, v) + LEFT * 0.2 + DOWN * 0.07, size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="right")) for v in (0, 20, 40)])
    frame = VGroup(Line(point(0, 0), point(2, 0), color=PASTEL_WHITE, stroke_width=1.6), Line(point(0, 0), point(0, 40), color=PASTEL_WHITE, stroke_width=1.6),
                   DashedLine(point(0, 20), point(2, 20), color=PASTEL_WHITE, stroke_width=1.2, stroke_opacity=0.55, dash_length=0.08),
                   DashedLine(point(1, 0), point(1, 40), color=PASTEL_WHITE, stroke_width=1.0, stroke_opacity=0.35, dash_length=0.06), ticks,
                   math_label(r"\theta\;\text{in}\;\mathrm{°C}", point(0, 40) + LEFT * 0.75 + DOWN * 0.07, size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right"))
    return {"frame": frame, "line": line}


def _pore_pair():
    """🫧 The two kinds of air in a wall side by side between a warm and a cold face: many small pores whose air stands still, and one large cavity whose air turns and carries the heat across."""
    y, h, w = 0.55, 2.5, 3.0
    boxes, faces, names, notes = VGroup(), VGroup(), VGroup(), VGroup()
    centres = (-3.3, 3.3)
    for cx, name, note, color in ((centres[0], tr("small air pores", "kleine Luftporen"), tr("air stands still", "Luft steht still"), PASTEL_GREEN),
                                  (centres[1], tr("large cavity", "großer Hohlraum"), tr("air circulates and carries heat", "Luft strömt und trägt Wärme"), PASTEL_RED)):
        boxes.add(Rectangle(width=w, height=h, stroke_width=0, fill_color=INSULATION, fill_opacity=0.12).move_to(np.array([cx, y, 0.0])))
        faces.add(Line(np.array([cx - w / 2, y - h / 2, 0.0]), np.array([cx - w / 2, y + h / 2, 0.0]), color=PASTEL_RED, stroke_width=6),
                  Line(np.array([cx + w / 2, y - h / 2, 0.0]), np.array([cx + w / 2, y + h / 2, 0.0]), color=PASTEL_BLUE, stroke_width=6))
        names.add(body_text(name, font_size=BODY_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([cx, y + h / 2 + 0.32, 0.0])))
        notes.add(body_text(note, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([cx, y - h / 2 - 0.32, 0.0])))
    pores = _wool(_wool_layout(w - 0.24, h - 0.24, seed=11, pocket=(0.08, 0.17), pockets=4.0), (centres[0] - w / 2 + 0.12, y - h / 2 + 0.12), w - 0.24, h - 0.24)
    cavity = RoundedRectangle(corner_radius=0.2, width=2.3, height=2.05, stroke_color=PASTEL_CYAN, stroke_width=2.0, fill_color=semio_color("dark"), fill_opacity=0.9).move_to(np.array([centres[1], y, 0.0]))
    roll = Ellipse(width=1.75, height=1.5).move_to(cavity).rotate(PI).flip(RIGHT)
    small = _flow_lines([((centres[0] - w / 2 + 0.1, y + dy, 0.0), (centres[0] - w / 2 + 0.95, y + dy, 0.0)) for dy in (-0.75, 0.0, 0.75)])
    return {"group": VGroup(boxes, faces, names, notes, pores, cavity), "still": VGroup(boxes[0], faces[0], faces[1], names[0], pores, notes[0]),
            "moving": VGroup(boxes[1], faces[2], faces[3], names[1], cavity, notes[1]), "small": small, "roll": roll}


def _roll_flow(path, rt: float, *, n: int = 12, period: float = 4.0, start: float = 0.0):
    """🔁 Air particles on a closed roll, warm on the side of the warm face and cold on the other; ``start`` hands the phase of one play to the next."""
    dots = VGroup(*[Ellipse(width=0.17, height=0.075, stroke_width=0, fill_opacity=0.9) for _ in range(n)])
    warm, cold, left, width = ManimColor(PASTEL_RED), ManimColor(PASTEL_BLUE), float(path.get_left()[0]), float(path.width)

    def update(group, alpha):
        for k, dot in enumerate(group):
            t = (start + alpha * rt / period + k / n) % 1.0
            at, ahead = path.point_from_proportion(t), path.point_from_proportion((t + 0.01) % 1.0)
            dot.move_to(at).set_angle(float(np.arctan2(ahead[1] - at[1], ahead[0] - at[0])))
            dot.set_fill(interpolate_color(warm, cold, float(np.clip((at[0] - left) / width, 0.0, 1.0))), opacity=0.9)

    return UpdateFromAlphaFunc(dots, update, remover=True, rate_func=linear)


def _spread(xs, gap: float):
    """↔️ Label positions as close as possible to ``xs`` (ascending) with at least ``gap`` between neighbours."""
    at = [float(x) for x in xs]
    for _ in range(400):
        for i in range(len(at) - 1):
            lack = gap - (at[i + 1] - at[i])
            if lack > 1e-6:
                at[i] -= lack / 2
                at[i + 1] += lack / 2
    return at


def _resistance_wall(layers, center, per_metre: float, height: float, *, film: float = 0.3):
    """🧅 A wall section to scale with its two air films (illustrative width), plain tinted layers, air pockets in the insulation only and above every station the resistance it adds: R_si, each d / λ, R_se."""
    cx, cy = float(center[0]), float(center[1])
    widths = [film, *[d * per_metre for _n, d, _l, _c in layers], film]
    edges = cx - sum(widths) / 2 + np.concatenate([[0.0], np.cumsum(widths)])
    colors = [PASTEL_GREEN, *[c for _n, _d, _l, c in layers], PASTEL_GREEN]
    parts, tags = VGroup(), VGroup()
    top = cy + height / 2
    centres = [(a + b) / 2 for a, b in zip(edges, edges[1:])]
    sources = [r"R_{\mathrm{si}}", *[rf"\frac{{d_{{{k + 1}}}}}{{\lambda_{{{k + 1}}}}}" for k in range(len(layers))], r"R_{\mathrm{se}}"]
    for k, (a, b, color, at, spot, source) in enumerate(zip(edges, edges[1:], colors, centres, _spread(centres, 0.78), sources)):
        outer = k in (0, len(colors) - 1)
        rect = Rectangle(width=b - a, height=height, stroke_width=0 if outer else 1.5, stroke_color=color, fill_color=color, fill_opacity=0.18 if outer else 0.3).move_to(np.array([at, cy, 0.0]))
        part = VGroup(rect)
        if not outer and layers[k - 1][2] == LAMBDA_INSULATION:
            part.add(_wool(_wool_layout(b - a - 0.1, height - 0.1, seed=8, pocket=(0.03, 0.07), pockets=9.0), (a + 0.05, cy - height / 2 + 0.05), b - a - 0.1, height - 0.1))
        parts.add(part)
        tags.add(VGroup(Line(np.array([at, top + 0.03, 0.0]), np.array([spot, top + 0.24, 0.0]), color=color, stroke_width=1.5),
                        math_label(source, np.array([spot, top + (0.4 if outer else 0.52), 0.0]), size=BODY_FONT_SIZE, color=color)))
    span = _span((edges[0], cy - height / 2 - 0.22, 0.0), (edges[-1], cy - height / 2 - 0.22, 0.0), color=P_PRIMARY)
    return {"parts": parts, "tags": tags, "span": span, "group": VGroup(parts, tags, span), "edges": edges}


def _rate_flow(paths, strength, rt: float, *, waves: int = 4, radius: float = 0.09, period: float = 2.0):
    """🔥 Particles drifting warm → cold along ``paths`` whose visibility follows the live ``strength()`` in 0…1, so the stream thins out and stops as the driving temperature difference vanishes."""
    dots, meta = VGroup(), []
    for path in paths:
        for w in range(waves):
            dots.add(Ellipse(width=radius * 2.8, height=radius * 1.15, stroke_width=0, fill_opacity=0.0))
            meta.append((path, w / waves))
    warm, cold = ManimColor(PASTEL_YELLOW), ManimColor(PASTEL_WHITE)

    def update(group, alpha):
        k, base = float(np.clip(strength(), 0.0, 1.0)), alpha * rt / period
        for particle, (path, offset) in zip(group, meta):
            t = (base + offset) % 1.0
            particle.move_to(path.point_from_proportion(t))
            tangent = path.point_from_proportion(min(1.0, t + 0.02)) - path.point_from_proportion(max(0.0, t - 0.02))
            particle.set_angle(float(np.arctan2(tangent[1], tangent[0])))
            particle.set_fill(interpolate_color(warm, cold, t), opacity=max(0.0, min(1.0, t / 0.08, (1.0 - t) / 0.10) * 0.92 * k))

    return UpdateFromAlphaFunc(dots, update, remover=True, rate_func=linear)


def _slab(origin, side: float, depth, layers):
    """🟨 Oblique 1 m × 1 m wall tile — the front face is the area, the receding top and side faces show the real layer build-up of ``layers`` (inside to outside) in proportion to its thickness d, separated by layer lines."""
    o = np.array(origin, dtype=float)
    dv = np.array(depth, dtype=float)
    r, u = RIGHT * side, UP * side
    front = Polygon(o, o + r, o + r + u, o + u, color=PASTEL_WHITE, stroke_width=2.2, fill_color=PLASTER, fill_opacity=0.22)
    total = sum(d for _n, d, _l, _c in layers)
    edges = np.concatenate([[0.0], np.cumsum([d for _n, d, _l, _c in layers])]) / total
    top, flank, lines = VGroup(), VGroup(), VGroup()
    for (_n, _d, _l, color), a, b in zip(layers, edges[:-1], edges[1:]):
        style = dict(stroke_width=0, fill_color=color, fill_opacity=0.5)
        top.add(Polygon(o + u + dv * a, o + r + u + dv * a, o + r + u + dv * b, o + u + dv * b, **style))
        flank.add(Polygon(o + r + dv * a, o + r + dv * b, o + r + u + dv * b, o + r + u + dv * a, **style))
    for e in edges[1:-1]:
        lines.add(Line(o + u + dv * e, o + r + u + dv * e, color=PASTEL_WHITE, stroke_width=1.0, stroke_opacity=0.6),
                  Line(o + r + dv * e, o + r + u + dv * e, color=PASTEL_WHITE, stroke_width=1.0, stroke_opacity=0.6))
    outline = VGroup(Polygon(o + u, o + r + u, o + r + u + dv, o + u + dv, color=PASTEL_WHITE, stroke_width=2.2, fill_opacity=0),
                     Polygon(o + r, o + r + dv, o + r + u + dv, o + r + u, color=PASTEL_WHITE, stroke_width=2.2, fill_opacity=0))
    return VGroup(front, top, flank, lines, outline)


TRUE_METRE = 0.85
ZOOM_RADIUS = 0.7
ZOOM = {"toaster": 3.0, "tealight": 14.0}


def _person_at_rest(metre: float):
    """📖 Adult sitting at rest with a book in the animated thermal view at true scale — the 1.0 met person whose body gives off about 100 W.

    https://de.wikipedia.org/wiki/Metabolisches_%C3%84quivalent
    """
    return staffage_motion("ventilation-need-reader-upright", unit=metre)


def _toaster(color: str = PASTEL_ORANGE, fill: float = 0.0, metre: float = TRUE_METRE):
    """🍞 Handcrafted toaster at true scale whose body is filled to ``fill`` — 0,7 means seventy percent of one toaster's watts."""
    body = staffage_motion("shared-toaster-winter", unit=metre, rate=TOASTER_RATE)
    level = Rectangle(width=0.72 * body.width, height=max(0.01, 0.5 * fill * body.height), stroke_width=0,
                      fill_color=color, fill_opacity=0.4)
    level.move_to(body.get_bottom() + UP * (0.16 * body.height + level.height / 2))
    return VGroup(level, body)


def _tealight(metre: float = TRUE_METRE):
    """🕯️ Handcrafted tealight at true scale in the animated thermal view — the flame flickers while the cup warms."""
    light = staffage_motion("heating-conduction-tealight", unit=metre, rate=1.0)
    light.loops = True
    return light


def _zoom_inset(kind: str, fill: float, source, color: str):
    """🔍 Magnifier disc that shows one device of a true-scale row enlarged, tied to the real item by a leader line."""
    factor = ZOOM[kind]
    side = RIGHT if kind == "toaster" else LEFT
    item = _toaster(color, fill, TRUE_METRE * factor) if kind == "toaster" else _tealight(TRUE_METRE * factor)
    disc = Circle(radius=ZOOM_RADIUS, stroke_color=PASTEL_WHITE, stroke_width=1.6, fill_color=PASTEL_WHITE, fill_opacity=0.06)
    disc.move_to(source.get_center() + side * (1.45 + ZOOM_RADIUS) + UP * (0.12 + ZOOM_RADIUS - source.height / 2))
    item.move_to(disc)
    leader = DashedLine(source.get_edge_center(side) + side * 0.05, disc.get_edge_center(-side), color=PASTEL_WHITE, stroke_width=1.4, dash_length=0.06)
    tag = body_text(f"{int(factor)}×", font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE)
    tag.next_to(disc, UP, buff=0.08)
    return VGroup(leader, disc, item, tag)


def _devices(kind: str, count: int, x: float, ground_y: float, fill: float = 1.0):
    """🔌 Row of everyday power references at one shared true scale standing on a common ground line, with a magnifier for the small ones."""
    if kind == "toaster":
        items = [_toaster(PASTEL_ORANGE, fill)]
    elif kind == "person":
        items = [_person_at_rest(TRUE_METRE) for _ in range(count)]
    else:
        items = [_tealight() for _ in range(count)]
    real = VGroup(*items).arrange(RIGHT, buff=0.14 if kind == "tealight" else 0.3, aligned_edge=DOWN)
    real.move_to(np.array([x, ground_y + real.height / 2, 0.0]))
    parts = [real]
    if kind in ZOOM:
        parts.append(_zoom_inset(kind, fill, real, PASTEL_ORANGE))
    return VGroup(*parts)


def _ground_line(y: float):
    """🟫 Shared ground line every true-scale device stands on."""
    return Line(np.array([-6.3, y, 0.0]), np.array([6.3, y, 0.0]), color=PASTEL_WHITE, stroke_width=1.6, stroke_opacity=0.7)


def _sections_to_devices(stage, sections, details, reads, devices, ground):
    """🔁 The wall sections with their pores and readouts fade out where they stand, and only then the devices and their ground line fade in — both halves within one registered transition. The toasters arrive already warm."""
    for motion in devices.get_family():
        if getattr(motion, "duration", 0.0) > TOASTER_WARM_S:
            motion.seek(TOASTER_WARM_S)
    walls = [VGroup(rects, detail) for rects, detail in zip(sections, details)]
    stage.scene.add(*walls)
    swap = in_place(stage.transition("heating.conduction.compare.sections-to-devices", source=walls, target=devices))
    leave, arrive = squish_rate_func(smooth, 0.0, 0.5), squish_rate_func(smooth, 0.5, 1.0)
    return [swap, FadeIn(ground, rate_func=arrive, run_time=swap.run_time), *[FadeOut(read, rate_func=leave, run_time=swap.run_time) for read in reads]]


def _emitters(kind: str, group) -> list:
    """🎯 Points a device row gives its heat off from — toaster slots, a person's chest, tealight flames."""
    row = group[0]
    if kind == "toaster":
        top = row[0][1].get_top()
        return [top + RIGHT * dx * row[0][1].width + DOWN * 0.01 for dx in (-0.2, 0.2)]
    if kind == "person":
        return [p.get_center() + UP * p.height * 0.18 for p in row]
    return [t.get_top() for t in row]


def _envelope_house(center, scale: float, col: dict) -> dict:
    """🏠 Furnished section house with a 2.1 m front door in the right wall, a radiator under the lower window, soil with two horizontal layer lines (right of its label) below the floor and each envelope element in its colour.

    @see ../../../../🏗️authoring/🎨️visuals/🐍️.py — ``house_section`` and ``furnish_house`` that this assembles
    """
    h = house_section(center, scale)
    metre = room_metre(h["storey_height"])
    br, bl, t = h["bottom_right"], h["bottom_left"], h["wall"]
    door_top = br[1] + 2.1 * metre
    inner_top, outer_top = h["roof_wall_tops"]["right"]
    h["wall_right"].become(section_material(Polygon(np.array([br[0] - t, door_top, 0.0]), np.array([br[0], door_top, 0.0]),
                                    outer_top, inner_top)))
    h["construction"].submobjects[3] = _manim_module.wall_polygon_layers(
        br[0] - t, br[0], door_top, float(inner_top[1]), float(outer_top[1]), _manim_module.WALL_LAYERS)
    door = emphasize_casement(window_glyph(br[0] - t / 2, br[1], door_top, depth=0.85 * (door_top - br[1]),
                                           color=col["Haustür"], wall=t, inward=-1),
                              color=col["Haustür"])
    door["sash"][1].set_opacity(0)
    door["sash"][2:].set_opacity(0)
    door["rails"].set_opacity(0)
    for w in h["windows"]:
        w["sash"].set_color(col["Fenster"])
        emphasize_casement(w, color=col["Fenster"])
    parts = {"Dach": h["roof"].copy(), "Außenwand": VGroup(h["walls"][0], h["wall_right"]).copy(),
             "Fenster": VGroup(*[VGroup(w["sash"], w["joinery"]) for w in h["windows"]]),
             "Haustür": VGroup(door["sash"], door["joinery"]), "Boden": h["floor"].copy()}
    overlays = VGroup(*[parts[name].set_fill(col[name], opacity=0.35).set_stroke(width=0, opacity=0)
                        for name in ("Dach", "Außenwand", "Boden")])
    pieces = _manim_module.furnish_house(h, rate=1.0)["pieces"]
    radiator = staffage_motion("shared-radiator-thermostat", unit=metre, rate=1.0)
    radiator.move_to(np.array([h["x_l"] + radiator.width / 2, h["y_f"] + radiator.height / 2, 0.0]))
    soil_top = float(h["floor"].get_bottom()[1])
    depth = SOIL_DEPTH
    soil = Rectangle(width=h["w_width"] + 0.9, height=depth, stroke_width=0, fill_color=PASTEL_PURPLE, fill_opacity=0.2)
    soil.move_to(np.array([float(center[0]), soil_top - depth / 2, 0.0]))
    soil_left, soil_right = float(soil.get_left()[0]), float(soil.get_right()[0])
    soil_edge = Line(soil.get_corner(UL), soil.get_corner(UR), color=PASTEL_PURPLE, stroke_width=1.4, stroke_opacity=0.7)
    soil_layers = VGroup(*[Line(np.array([soil_left + SOIL_LABEL_W, soil_top - depth * f, 0.0]), np.array([soil_right, soil_top - depth * f, 0.0]), color=PASTEL_PURPLE,
                                stroke_width=1.1, stroke_opacity=0.5) for f in (1 / 3, 2 / 3)])
    air = Polygon(bl + RIGHT * t + UP * 0.02, br + LEFT * t + UP * 0.02, h["top_right"] + LEFT * t + DOWN * 0.06,
                  h["roof_peak"] + DOWN * 0.16, h["top_left"] + RIGHT * t + DOWN * 0.06,
                  stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.1).set_z_index(-1)
    return {**h, "door": door, "door_top": door_top, "parts": parts, "metre": metre, "pieces": pieces, "radiator": radiator,
            "soil": VGroup(soil, soil_edge, soil_layers), "air": air,
            "furniture": VGroup(radiator, *pieces), "group": VGroup(h["group"], overlays, door["group"], soil, soil_edge, soil_layers)}

#endregion


#region Mineral wool and lattice glyphs
def _wool_layout(width: float, height: float, *, seed: int = 7, pocket=(0.035, 0.09), pockets: float = 9.0):
    """🧶 Random non-touching air pockets of a mineral-wool section of ``width`` × ``height`` as (centre, radius); ``pockets`` is a count per square unit.

    https://www.detail.de/de_en/baukonstruktion
    """
    rng = np.random.default_rng(seed)
    voids = []
    for _ in range(int(width * height * pockets) * 8):
        if len(voids) >= int(width * height * pockets):
            break
        r = rng.uniform(*pocket)
        c = rng.uniform((r, r), (max(r, width - r), max(r, height - r)))
        if all(np.hypot(*(c - q)) > r + rq + 0.03 for q, rq in voids):
            voids.append((c, r))
    return voids


def _wool(voids, origin, width: float, height: float, *, air=PASTEL_CYAN):
    """🧶 The air pockets of ``_wool_layout`` cut to ``width`` × ``height`` from ``origin`` (lower left) as small hollow circles that grow in at a moving right edge; no fibre lines are drawn."""
    o = np.array([origin[0], origin[1], 0.0])
    holes = VGroup()
    for c, r in voids:
        grown = r * float(np.clip((width - (c[0] - r)) / (2 * r), 0.0, 1.0))
        if grown > 0.004:
            holes.add(Circle(radius=grown, stroke_color=air, stroke_width=1.1, stroke_opacity=0.85,
                             fill_color=semio_color("dark"), fill_opacity=0.9).move_to(o + np.array([c[0], c[1], 0.0])))
    return holes


def _spring_points(a, b, coils: int = 4, amp: float = 0.05):
    """🌀 Cubic Bézier rows of one zigzag spring per ``a[i]``→``b[i]``, one subpath each, ready for ``VMobject.set_points``."""
    m = 2 * coils + 1
    t = np.linspace(0.0, 1.0, m)[None, :, None]
    side = np.array([0.0] + [(-1.0) ** k for k in range(m - 2)] + [0.0])[None, :, None]
    d = (b - a)[:, None, :]
    n = np.concatenate([-d[..., 1:2], d[..., 0:1], np.zeros_like(d[..., 0:1])], axis=-1)
    n = n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    p = a[:, None, :] + d * t + n * side * amp
    p0, p1 = p[:, :-1], p[:, 1:]
    return np.stack([p0, p0 + (p1 - p0) / 3, p0 + 2 * (p1 - p0) / 3, p1], axis=2).reshape(-1, 3)


def _lattice(xs, ys, clock, cuts):
    """⚛️ Atoms on a grid joined by zigzag bond springs; each atom vibrates with an amplitude and rate that grow with its heat.

    ``cuts`` = column indices splitting hot, middle and cold part. Returns ``atoms`` and ``bonds`` as one group per part, the ``driver`` mobject to add to the scene, and ``state["heat"]``, a function of the atom's x that gives its heat 0…1.
    """
    cols, rows = len(xs), len(ys)
    grid = np.array([[x, y, 0.0] for y in ys for x in xs])
    part = np.array([int(np.searchsorted(cuts, c, side="right")) for _ in ys for c in range(cols)])
    phase = np.array([r * 1.3 + c * 2.7 for r in range(rows) for c in range(cols)])
    pairs = [(r * cols + c, r * cols + c + 1) for r in range(rows) for c in range(cols - 1)] + \
            [(r * cols + c, (r + 1) * cols + c) for r in range(rows - 1) for c in range(cols)]
    kinds = [max(part[i], part[j]) if part[i] == part[j] else 1 for i, j in pairs]
    dots = [Dot(p, radius=0.1, color=PASTEL_CYAN) for p in grid]
    atoms = [VGroup(*[d for d, k in zip(dots, part) if k == s]) for s in range(3)]
    bonds = [VMobject(stroke_color=PASTEL_WHITE, stroke_width=1.5, stroke_opacity=0.5, fill_opacity=0) for _ in range(3)]
    links = [np.array([pr for pr, k in zip(pairs, kinds) if k == s]).reshape(-1, 2) for s in range(3)]
    state = {"heat": lambda x: np.zeros_like(x)}
    cool, warm = ManimColor(PASTEL_CYAN), ManimColor(PASTEL_ORANGE)

    def step(_mob=None, _dt=0.0):
        t = clock.get_value()
        heat = np.clip(state["heat"](grid[:, 0]), 0.0, 1.0)
        amp, freq = 0.012 + 0.065 * heat, 8.0 + 16.0 * heat
        cur = grid + np.stack([amp * np.sin(freq * t + phase), amp * np.cos(freq * t * 1.3 + phase * 0.7), np.zeros(len(grid))], axis=1)
        for dot, p, h in zip(dots, cur, heat):
            dot.move_to(p).set_color(interpolate_color(cool, warm, float(h)))
        for s, mob in enumerate(bonds):
            if len(links[s]):
                mob.set_points(_spring_points(cur[links[s][:, 0]], cur[links[s][:, 1]]))
                level = float(heat[part == s].mean()) if (part == s).any() else 0.0
                mob.set_stroke(color=interpolate_color(ManimColor(PASTEL_WHITE), warm, 0.7 * level))

    driver = Mobject()
    driver.add_updater(step)
    step()
    return {"atoms": atoms, "bonds": bonds, "driver": driver, "state": state}
def _layer_detail(name: str, bounds, per_metre: float):
    """🪨 What a wall layer of ``name`` shows in section besides its tint and its layer lines: air pockets for insulation, nothing for every other material."""
    x0, x1, y0, y1 = bounds
    detail = VGroup()
    if name == tr("Insulation", "Dämmung"):
        rim = 0.05
        detail.add(_wool(_wool_layout(x1 - x0 - 2 * rim, y1 - y0 - 2 * rim, seed=8, pocket=(0.03, 0.08), pockets=12.0), (x0 + rim, y0 + rim), x1 - x0 - 2 * rim, y1 - y0 - 2 * rim))
    return detail


def _l_line(o, leg: float, off: float, **style):
    """⌐ L-shaped polyline ``off`` away from the outer corner ``o`` of a wall corner whose legs are ``leg`` long."""
    return VMobject(**style).set_points_as_corners([o + RIGHT * leg + UP * off, o + RIGHT * off + UP * off, o + RIGHT * off + UP * leg])


def _l_band(o, leg: float, near: float, far: float, color, opacity: float):
    """⌐ Filled L-shaped layer of a wall corner between the offsets ``near`` and ``far`` from the outer corner ``o``, as the upright leg (with the corner square) and the flat leg."""
    upright = Rectangle(width=far - near, height=leg - near, stroke_width=0, fill_color=color, fill_opacity=opacity).move_to(o + RIGHT * (near + far) / 2 + UP * (near + leg) / 2)
    flat = Rectangle(width=leg - far, height=far - near, stroke_width=0, fill_color=color, fill_opacity=opacity).move_to(o + RIGHT * (far + leg) / 2 + UP * (near + far) / 2)
    return VGroup(upright, flat)


def _l_wool(o, leg: float, near: float, far: float, seed: int = 21):
    """🧶 Air pockets filling the L-shaped insulation layer of a wall corner: its two legs and the corner square."""
    t = far - near
    pieces = ((o + RIGHT * far + UP * near, leg - far, t), (o + RIGHT * near + UP * near, t, leg - near))
    return VGroup(*[_wool(_wool_layout(w, h, seed=seed + i, pocket=(0.012, 0.026), pockets=25.0), at, w, h)
                    for i, (at, w, h) in enumerate(pieces)])
#endregion


#region Heat motion
def _cycles(rt: float, period: float, waves: int) -> float:
    """🔂 Whole particle spacings per play, so back-to-back flow plays hand over without a jump."""
    return round(rt * waves / period) / waves


def _heat_flow(streams, rt: float, *, period: float = 2.0, waves: int = 4, radius: float = 0.07):
    """🧊 Conducted heat as particles drifting warm → cold along tracks, one crossing every ``period`` seconds."""
    return flow_animation(streams, waves=waves, radius=radius, cycles=_cycles(rt, period, waves))


def _warmth(centers, rt: float, *, r_max: float = 0.4, color=PASTEL_ORANGE, facing=None, period: float = 1.4):
    """♨️ Long-wave heat ripples off warm points with a steady ring spacing across plays."""
    return ripples(centers, r_max=r_max, rings=2, color=color, facing=facing, cycles=_cycles(rt, period, 2))
def _temperature_bands(rect, bands: int = 16):
    """🌈 Temperature across a layer drawn as ``bands`` strips that run from the warm inner to the cold outer colour over the current width of ``rect``."""
    warm, cold = ManimColor(PASTEL_RED), ManimColor(PASTEL_BLUE)
    w = rect.width / bands
    return VGroup(*[Rectangle(width=w, height=rect.height, stroke_width=0, fill_color=interpolate_color(warm, cold, (k + 0.5) / bands), fill_opacity=0.16)
                    .move_to(np.array([rect.get_left()[0] + w * (k + 0.5), rect.get_center()[1], 0.0])) for k in range(bands)])


def _r_graph(origin, x_len: float, y_len: float, *, d_max: float = 0.16, r_max: float = 4.6):
    """📈 Linear R = d / λ graph with ticks at one and two insulation thicknesses; ``curve(d)`` draws the line up to ``d``, ``marker(d, r)`` the point with its guides, ``slope`` the 1 / λ label."""
    axes = _manim_module.labeled_axes(origin, x_len=x_len, y_len=y_len)
    pt = lambda d, r: axes["pt"](d / d_max, r / r_max)
    ticks = VGroup()
    for d, r in ((0.07, 2.0), (0.14, 4.0)):
        ticks.add(Line(pt(d, 0) + DOWN * 0.07, pt(d, 0) + UP * 0.07, color=PASTEL_WHITE, stroke_width=1.6),
                  math_label(rf"{label_number(d, 2)}", pt(d, 0) + DOWN * 0.3, size=LABEL_FONT_SIZE - 3, color=PASTEL_ORANGE),
                  Line(pt(0, r) + LEFT * 0.07, pt(0, r) + RIGHT * 0.07, color=PASTEL_WHITE, stroke_width=1.6),
                  math_label(rf"{label_number(r, 1)}", pt(0, r) + LEFT * 0.32, size=LABEL_FONT_SIZE - 3, color=PASTEL_YELLOW))
    titles = VGroup(math_label(r"d\;\text{in}\;\mathrm{m}", pt(d_max, 0) + DOWN * 0.64 + LEFT * 0.4, size=LABEL_FONT_SIZE - 2, color=PASTEL_ORANGE),
                    math_label(rf"R\;\text{{in}}\;{UNIT_R}", pt(0, r_max) + UP * 0.3 + RIGHT * 0.45, size=LABEL_FONT_SIZE - 2, color=PASTEL_YELLOW))
    ends = VGroup(math_label(r"0", pt(0, 0) + DOWN * 0.3, size=LABEL_FONT_SIZE - 3, color=PASTEL_WHITE))

    def curve(d: float):
        top = max(d, 1e-4)
        return Line(pt(0, 0), pt(top, top / LAMBDA_INSULATION), color=PASTEL_YELLOW, stroke_width=3.2)

    def marker(d: float, r: float):
        dot = Dot(pt(d, r), radius=0.09, color=PASTEL_YELLOW)
        guides = VGroup(DashedLine(pt(d, 0), pt(d, r), color=PASTEL_ORANGE, stroke_width=1.4, dash_length=0.07),
                        DashedLine(pt(0, r), pt(d, r), color=PASTEL_YELLOW, stroke_width=1.4, dash_length=0.07))
        return VGroup(guides, dot)

    slope = math_label(tr(r"\text{slope}\;\frac{1}{\lambda}", r"\text{Steigung}\;\frac{1}{\lambda}"), pt(0.034, 2.75), size=LABEL_FONT_SIZE, color=PASTEL_CYAN)
    return {"frame": VGroup(axes["group"], ticks, titles, ends), "curve": curve, "marker": marker, "slope": slope, "pt": pt}
#endregion
#endregion


class Beat1_MakroUndMikro(Scene):
    NARRATION = [
        ("macro",
         "Let us look deeper into conduction: from the brick at 40 °C heat flows into the brick at 0 °C, until both are equally warm.",
         "Gehen wir der Wärmeleitung auf den Grund: Vom 40 °C warmen Ziegel fließt Wärme in den 0 °C kalten, bis beide gleich warm sind."),
        ("equilibrium",
         "At 20 °C they reach thermal equilibrium. Energy still moves in both directions, but the net flow is zero.",
         "Bei 20 °C ist das thermische Gleichgewicht erreicht. Energie wandert weiter in beide Richtungen, aber der Nettostrom ist null."),
        ("micro",
         "If we zoom in, we see a lattice of molecules. Here heat is just kinetic energy: a vibration that travels from neighbour to neighbour.",
         "Zoomen wir hinein, sehen wir ein Molekülgitter. Wärme ist hier nur Bewegungsenergie, eine Schwingung von Nachbar zu Nachbar."),
        ("insulation",
         "An insulation layer full of air pockets breaks this chain. The vibration only reaches its edge, and conduction nearly stops.",
         "Eine Dämmschicht mit Lufteinschlüssen unterbricht diese Kette. Die Schwingung kommt nur bis an ihren Rand, und die Leitung stoppt fast."),
        ("blocked",
         "Small air pockets slow conduction, in large cavities the air circulates. DIN 4108-2 requires a minimum thermal protection.",
         "Kleine Luftporen bremsen die Leitung, in großen Hohlräumen strömt dagegen die Luft. DIN 4108 Teil 2 verlangt einen Mindestwärmeschutz."),
    ]
    TOPIC_ENDS = ("equilibrium", "insulation")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Macroscopic and microscopic", "Makroskopisch und mikroskopisch"))
        din = _din_ref(_references.cite("din-4108-2"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "macro"))
        self.play(FadeIn(caption), run_time=0.3)

        tau = ValueTracker(0.0)
        t_left, t_right = ValueTracker(40.0), ValueTracker(0.0)
        w_b, h_b, y_c = 3.6, 1.5, 1.35
        pair = _brick_pair(np.array([0.0, y_c, 0.0]), w_b, h_b, tau)
        profile = _pair_profile(pair, -2.05, -0.45, tau)
        left_read = math_readout(lambda: rf"\theta_{{1}} = {label_number(t_left.get_value())}\,\mathrm{{°C}}",
                                 np.array([-w_b / 2, y_c + 1.05, 0.0]), color=PASTEL_WHITE, edge="center")
        right_read = math_readout(lambda: rf"\theta_{{2}} = {label_number(t_right.get_value())}\,\mathrm{{°C}}",
                                  np.array([w_b / 2, y_c + 1.05, 0.0]), color=PASTEL_WHITE, edge="center")
        wall_note = VGroup(*[body_text(text, font_size=LABEL_FONT_SIZE, color=semio_color("light-5-9")).move_to(np.array([x, y_c - h_b / 2 - 0.28, 0.0]))
                             for text, x in ((tr("brick 1", "Ziegel 1"), -w_b / 2), (tr("brick 2", "Ziegel 2"), w_b / 2))])
        therms, therm_marks = [], VGroup()
        t_bottom, t_height = y_c - 0.62, 1.4
        for x, trk, side in ((-4.6, t_left, -1), (4.6, t_right, 1)):
            level = ValueTracker(trk.get_value() / 40.0)
            level.add_updater(lambda m, trk=trk: m.set_value(trk.get_value() / 40.0))
            th = thermometer_glyph(np.array([x, t_bottom, 0.0]), height=t_height, tracker=level, ramp=lambda v: _temp_color(40.0 * v))
            therms.append(th)
            for v in (0, 20, 40):
                y = t_bottom + 0.033 * t_height + 0.826 * t_height * v / 40.0
                therm_marks.add(Line(np.array([x + side * 0.14, y, 0.0]), np.array([x + side * 0.26, y, 0.0]), color=P_PRIMARY, stroke_width=1.6),
                                math_label(rf"{v}", np.array([x + side * 0.5, y - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY))

        self.play(
            FadeIn(pair["group"]), FadeIn(left_read), FadeIn(right_read), FadeIn(wall_note),
            *[FadeIn(th["group"]) for th in therms], FadeIn(therm_marks),
            run_time=1.2,
        )
        self.add(*[th["level"] for th in therms], *[th["column"] for th in therms])
        self.play(FadeIn(profile["frame"]), FadeIn(profile["line"]), run_time=0.8)
        lanes = _flow_lines([((-w_b + 0.2, y_c + dy, 0.0), (w_b - 0.2, y_c + dy, 0.0)) for dy in (-0.45, 0.0, 0.45)])

        def conduct(a):
            tau.set_value(a)
            t_left.set_value(_brick_mean(a))
            t_right.set_value(40.0 - _brick_mean(a))

        hold_for(self, self.NARRATION, "macro", used=2.0 + 0.35, during=lambda rt: [
            _rate_flow(lanes, lambda: (t_left.get_value() - t_right.get_value()) / 40.0, rt, waves=5),
            UpdateFromAlphaFunc(tau, lambda _m, a: conduct(a), rate_func=linear),
        ])

        pair["cells"].clear_updaters()
        profile["line"].clear_updaters()
        left_read.clear_updaters()
        right_read.clear_updaters()
        eq_label = math_label(tr(r"\text{Equilibrium:}\;\theta = 20\,\mathrm{°C}", r"\text{Gleichgewicht:}\;\theta = 20\,\mathrm{°C}"), np.array([0.0, y_c + 1.05, 0.0]), color=PASTEL_WHITE)
        merged_outline = Rectangle(width=2 * w_b, height=h_b, stroke_color=PASTEL_WHITE, stroke_width=2.6, fill_opacity=0).move_to(np.array([0.0, y_c, 0.0]))
        exchange = [_flow_lines([((-w_b + 0.2, y_c + dy, 0.0), (w_b - 0.2, y_c + dy, 0.0)) for dy in (-0.25, 0.25)]),
                    _flow_lines([((w_b - 0.2, y_c + dy, 0.0), (-w_b + 0.2, y_c + dy, 0.0)) for dy in (-0.0, 0.5)])]

        def balanced(rt):
            return [_heat_flow([(p, semio_color("dark-5-7")) for p in exchange], rt, period=2.6, waves=2, radius=0.08)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "equilibrium"))
        self.play(
            pair["outlines"].animate.set_stroke(width=0),
            FadeIn(merged_outline),
            FadeOut(VGroup(left_read, right_read)),
            *balanced(0.55),
            run_time=0.55,
        )
        self.play(
            stage.transition("heating.conduction.equilibrium.readouts-to-label", target=eq_label),
            *balanced(0.7),
            run_time=0.7,
        )
        hold_for(self, self.NARRATION, "equilibrium", during=balanced)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "micro"))
        micro_sub = section_heading(tr("Microscopic lattice & thermal barrier", "Mikroskopisches Gitter & Wärmebarriere"))
        self.play(
            FadeOut(pair["group"]), FadeOut(eq_label), FadeOut(merged_outline), FadeOut(wall_note), FadeOut(profile["frame"]), FadeOut(profile["line"]),
            *[FadeOut(VGroup(th["group"], th["column"])) for th in therms], FadeOut(therm_marks),
            stage.transition("heating.conduction.micro.subtitle-to-micro", source=subtitle, target=micro_sub),
            run_time=1.0,
        )
        subtitle = micro_sub

        xs, ys = -5.5 + np.arange(12.0), [1.25 - 0.62 * i for i in range(6)]
        bx0, bx1, by0, by1 = -2.0, 2.0, -2.15, 1.65
        gap_x = (-2.5 + bx0) / 2
        time_tracker = _clock.scene_timer()
        self.add(time_tracker)
        lat = _lattice(xs, ys, time_tracker, cuts=[4, 8])
        atoms_hot, atoms_mid, atoms_cold = lat["atoms"]
        bonds_hot, bonds_mid, bonds_cold = lat["bonds"]
        pulse = ValueTracker(-6.5)
        lat["state"]["heat"] = lambda x: np.exp(-(((x - pulse.get_value()) / 0.9) ** 2))
        micro_marks = VGroup(
            body_text("Atom", font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([xs[0], -2.35, 0.0])),
            Line(np.array([xs[0], -2.22, 0.0]), np.array([xs[0], -1.96, 0.0]), color=PASTEL_WHITE, stroke_width=1.2, stroke_opacity=0.7),
            body_text(tr("Bond spring", "Bindungsfeder"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([(xs[1] + xs[2]) / 2, -2.35, 0.0])),
            Line(np.array([(xs[1] + xs[2]) / 2, -2.22, 0.0]), np.array([(xs[1] + xs[2]) / 2, -1.9, 0.0]), color=PASTEL_WHITE, stroke_width=1.2, stroke_opacity=0.7),
        )

        self.add(lat["driver"], bonds_hot, bonds_mid, bonds_cold, atoms_hot, atoms_mid, atoms_cold)
        self.play(FadeIn(VGroup(bonds_hot, bonds_mid, bonds_cold)), FadeIn(VGroup(atoms_hot, atoms_mid, atoms_cold)), FadeIn(micro_marks), run_time=1.0)
        hold_for(self, self.NARRATION, "micro", during=lambda rt: [
            UpdateFromAlphaFunc(lat["driver"], lambda m, a: pulse.set_value(-6.5 + 13.0 * a), rate_func=linear)])

        rim = 0.12
        layout = _wool_layout(bx1 - bx0 - 2 * rim, by1 - by0 - 2 * rim, seed=11, pocket=(0.06, 0.17), pockets=3.0)
        wool = _wool(layout, (bx0 + rim, by0 + rim), bx1 - bx0 - 2 * rim, by1 - by0 - 2 * rim)
        wool_frame = Rectangle(width=bx1 - bx0, height=by1 - by0, stroke_color=PASTEL_YELLOW, stroke_width=1.8, fill_color=INSULATION,
                               fill_opacity=0.07).move_to(np.array([(bx0 + bx1) / 2, (by0 + by1) / 2, 0.0]))
        air_c, air_r = min(((c, r) for c, r in layout if 0.9 < c[0] < 1.8 and r > 0.1), key=lambda v: v[0][1])
        air_at = np.array([bx0 + rim + air_c[0], by0 + rim + air_c[1] - air_r, 0.0])
        wool_marks = VGroup(
            body_text(tr("Air", "Luft"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(np.array([air_at[0], -2.35, 0.0])),
            Line(np.array([air_at[0], -2.22, 0.0]), air_at, color=PASTEL_CYAN, stroke_width=1.2, stroke_opacity=0.8),
            body_text(tr("Mineral wool", "Mineralwolle"), font_size=LABEL_FONT_SIZE, color=PASTEL_YELLOW).move_to(np.array([0.0, 1.98, 0.0])),
            body_text(tr("hot: strong vibration", "warm: starke Schwingung"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([-4.0, 2.4, 0.0])),
            body_text(tr("cold: weak vibration", "kalt: schwache Schwingung"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(np.array([4.0, 1.98, 0.0])),
            body_text(tr("Chain broken", "Kette unterbrochen"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([-2.2, 1.98, 0.0]), aligned_edge=RIGHT),
            Line(np.array([gap_x, 1.68, 0.0]), np.array([gap_x, ys[0] + 0.14, 0.0]), color=PASTEL_RED, stroke_width=1.2, stroke_opacity=0.8),
        )
        breaks = VGroup(*[_manim_module.cross_mark(PASTEL_RED, 0.1).move_to(np.array([gap_x, y, 0.0])) for y in ys])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "insulation"))
        pulse.set_value(-6.5)
        lat["state"]["heat"] = lambda x: np.zeros_like(x)
        self.play(FadeOut(VGroup(atoms_mid, bonds_mid)), FadeOut(micro_marks), FadeIn(wool_frame), FadeIn(wool), run_time=1.1)
        self.play(FadeIn(wool_marks), LaggedStart(*[GrowFromCenter(m) for m in breaks], lag_ratio=0.1), run_time=0.7)

        sweep_x = ValueTracker(-6.2)
        sweep_line = Line(np.array([0.0, 1.55, 0.0]), np.array([0.0, -2.1, 0.0]), color=PASTEL_ORANGE, stroke_width=5)
        sweep_line.add_updater(lambda m: m.set_x(sweep_x.get_value()))
        self.add(sweep_line)
        lat["state"]["heat"] = lambda x: np.clip((sweep_x.get_value() - x) / 0.5, 0.0, 1.0) * (x < -2.2)
        chain_paths = _flow_lines([((-5.9, ys[i], 0.0), (-2.3, ys[i], 0.0)) for i in (0, 2, 4, 5)])
        wool_path = _flow_lines([((bx0 + 0.05, ys[2], 0.0), (bx0 + 1.3, ys[2], 0.0))])

        def chain_heat(rt):
            return [_heat_flow([(chain_paths, PASTEL_RED, PASTEL_ORANGE), (wool_path, PASTEL_ORANGE, PASTEL_ORANGE)], rt, period=1.6, waves=3, radius=0.075)]

        self.play(sweep_x.animate.set_value(-2.2), run_time=3.6, rate_func=linear)
        sweep_line.clear_updaters()
        self.play(FadeOut(sweep_line), run_time=0.4)
        hold_for(self, self.NARRATION, "insulation", during=chain_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "blocked"))
        lat["driver"].clear_updaters()
        pores = _pore_pair()
        self.play(FadeOut(VGroup(atoms_hot, atoms_cold, bonds_hot, bonds_cold, wool, wool_frame, wool_marks, breaks)), run_time=0.5)
        self.remove(lat["driver"])
        turned = {"at": 0.0}

        def pore_heat(rt):
            anims = [_heat_flow([(pores["small"], PASTEL_RED, PASTEL_ORANGE)], rt, period=2.6, waves=2, radius=0.07), _roll_flow(pores["roll"], rt, start=turned["at"])]
            turned["at"] += rt / 4.0
            return anims

        self.play(FadeIn(pores["still"]), run_time=0.8)
        self.play(_heat_flow([(pores["small"], PASTEL_RED, PASTEL_ORANGE)], 1.3, period=2.6, waves=2, radius=0.07), run_time=1.3)
        self.play(FadeIn(pores["moving"]), _heat_flow([(pores["small"], PASTEL_RED, PASTEL_ORANGE)], 1.3, period=2.6, waves=2, radius=0.07), run_time=1.3)
        self.play(*pore_heat(2.6), run_time=2.6)
        self.play(Indicate(din, color=PASTEL_YELLOW, scale_factor=1.15), *pore_heat(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "blocked", during=pore_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


class Beat2_RWert(Scene):
    NARRATION = [
        ("intro",
         "If we zoom back out, the whole insulating slab lies before us. It too has a thermal resistance $R$, and we now work it out.",
         "Zoomen wir wieder heraus, liegt die ganze Dämmplatte vor uns. Auch sie hat einen Wärmedurchlasswiderstand $R$, und den rechnen wir jetzt aus."),
        ("formula",
         r"Again we divide the thickness $d$ by the conductivity $\lambda$. The unit of $R$ is therefore square metres times kelvin per watt.",
         r"Wir teilen wieder die Dicke $d$ durch die Wärmeleitfähigkeit $\lambda$. Die Einheit von $R$ ist deshalb Quadratmeter mal Kelvin pro Watt."),
        ("d",
         r"We measure the thickness on the slab, here $d = 0.07\,\mathrm{m}$. From this follows a resistance of $R = 2.0\,\mathrm{m^{2}K/W}$.",
         r"Die Dicke messen wir an der Platte ab, hier ist $d = 0{,}07\,\mathrm{m}$. Daraus folgt ein Widerstand von $R = 2{,}0\,\mathrm{m^{2}K/W}$."),
        ("lam",
         r"The second value comes from the material: for this insulation $\lambda = 0.035\,\mathrm{W/(mK)}$. It decides how steeply the line rises.",
         r"Der zweite Wert kommt vom Material: Für diese Dämmung ist $\lambda = 0{,}035\,\mathrm{W/(mK)}$. Er bestimmt, wie steil die Gerade steigt."),
        ("stretch",
         r"If we double the thickness to $0.14\,\mathrm{m}$, $R$ doubles as well, to $4.0\,\mathrm{m^{2}K/W}$. So the resistance grows linearly with $d$.",
         r"Verdoppeln wir die Dicke auf $0{,}14\,\mathrm{m}$, verdoppelt sich auch $R$ auf $4{,}0\,\mathrm{m^{2}K/W}$. Der Widerstand wächst also linear mit $d$."),
    ]
    TOPIC_ENDS = ("formula", "lam")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Thermal resistance R", "Wärmedurchlasswiderstand R"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        left_x, w0, d0 = -4.2, 2.0, 0.07
        scale = w0 / d0
        slab_h = 2.0
        slab_c = np.array([left_x + w0 / 2, 0.9, 0.0])
        rect = Rectangle(width=w0, height=slab_h, stroke_color=PASTEL_YELLOW, stroke_width=2, fill_opacity=0.0).move_to(slab_c)
        rim = 0.09
        layout = _wool_layout(2 * w0 - 2 * rim, slab_h - 2 * rim, seed=5, pocket=(0.045, 0.12), pockets=4.0)
        wool_start = _wool(layout, (left_x + rim, slab_c[1] - slab_h / 2 + rim), w0 - 2 * rim, slab_h - 2 * rim)
        wool = always_redraw(lambda: _wool(layout, (rect.get_left()[0] + rim, rect.get_bottom()[1] + rim), rect.width - 2 * rim, rect.height - 2 * rim))
        gradient = always_redraw(lambda: _temperature_bands(rect))
        faces = always_redraw(lambda: VGroup(
            Line(rect.get_corner(UL), rect.get_corner(DL), color=PASTEL_RED, stroke_width=5),
            Line(rect.get_corner(UR), rect.get_corner(DR), color=PASTEL_BLUE, stroke_width=5)))
        face_in = math_label(r"\theta_{\mathrm{i}} = 20\,\mathrm{°C}", np.array([left_x - 0.3, slab_c[1] + 0.8, 0.0]), size=LABEL_FONT_SIZE,
                             color=PASTEL_RED, edge="right")
        face_out = math_readout(lambda: r"\theta_{\mathrm{e}} = 0\,\mathrm{°C}", lambda: np.array([rect.get_right()[0] + 0.3, slab_c[1] + 0.8, 0.0]),
                                size=LABEL_FONT_SIZE, color=PASTEL_BLUE, edge="left")
        lam_label = math_label(tr(rf"\lambda = 0.035\,{UNIT_LAM}", rf"\lambda = 0{{,}}035\,{UNIT_LAM}"), color=PASTEL_CYAN)
        lam_label.next_to(rect, LEFT, buff=0.3).shift(DOWN * 0.1)
        rect_label = VGroup(
            body_text(tr("Mineral wool", "Mineralwolle"), font_size=LABEL_FONT_SIZE, color=PASTEL_YELLOW),
            body_text(tr("still air", "ruhende"), font_size=LABEL_FONT_SIZE - 2, color=PASTEL_CYAN),
            body_text(tr("in pores", "Luftporen"), font_size=LABEL_FONT_SIZE - 2, color=PASTEL_CYAN),
        ).arrange(DOWN, buff=0.08, aligned_edge=RIGHT)
        rect_label.next_to(lam_label, DOWN, buff=0.22, aligned_edge=RIGHT)

        def slab_heat(rt):
            x0, x1, yc = rect.get_left()[0] + 0.06, rect.get_right()[0] - 0.06, rect.get_center()[1]
            paths = _flow_lines([((x0, yc + dy, 0.0), (x1, yc + dy, 0.0)) for dy in (-0.7, -0.23, 0.23, 0.7)])
            return [_heat_flow([(paths, PASTEL_RED, PASTEL_BLUE)], rt, period=1.8 * rect.width / w0, waves=3, radius=0.075)]

        zoom = 1.7
        inside = VGroup(gradient.copy().clear_updaters(), wool_start, faces.copy().clear_updaters()).scale(zoom, about_point=slab_c)
        close_up = rect.copy().scale(zoom, about_point=slab_c)
        self.play(FadeIn(inside), FadeIn(close_up), run_time=1.0)
        self.play(stage.transition("heating.conduction.slab.lattice-dots-to-slab", source=close_up, target=rect), inside.animate.scale(1 / zoom, about_point=slab_c),
                  *[FadeIn(m, rate_func=squish_rate_func(smooth, 0.5, 1.0)) for m in (rect_label, lam_label, face_in, face_out)], run_time=1.6)
        self.remove(inside)
        self.add(gradient, wool, rect, faces)
        hold_for(self, N, "intro", used=2.6 + 0.3, during=slab_heat)

        panel = math_panel([
            ("r", "R", P_PRIMARY), (None, "=", PASTEL_WHITE),
            ("frac", rf"\frac{{\textcolor{{{PASTEL_ORANGE}}}{{d}}}}{{\textcolor{{{PASTEL_CYAN}}}{{\lambda}}}}", PASTEL_WHITE),
            (None, rf"\quad[R] = {UNIT_R}", PASTEL_WHITE),
        ], edge_buff=1.79)
        row, box, items = panel
        frac = items["frac"][0]
        graph = _r_graph(np.array([2.2, -0.28, 0.0]), 4.3, 2.4)
        caption = swap_caption(self, caption, subtitle_text(N, "formula"))
        self.play(FadeIn(row), Create(box), FadeIn(graph["frame"]), *slab_heat(1.0), run_time=1.0)
        hold_for(self, N, "formula", during=slab_heat)

        meas = ValueTracker(0.0)
        y_dim = rect.get_bottom()[1] - 0.25

        def d_now() -> float:
            return meas.get_value() / scale

        d_span = always_redraw(lambda: _span((left_x, y_dim, 0.0), (left_x + meas.get_value(), y_dim, 0.0)))
        d_read = math_readout(lambda: rf"d = {label_number(d_now(), 2)}\,\mathrm{{m}}",
                              lambda: np.array([left_x + max(meas.get_value(), 1.0) / 2, y_dim - 0.45, 0.0]),
                              color=PASTEL_ORANGE, edge="center")
        r_read = math_readout(
            lambda: (rf"R = \frac{{d}}{{\lambda}} = \frac{{{label_number(d_now(), 2)}\,\mathrm{{m}}}}{{{label_number(LAMBDA_INSULATION, 3)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m\,K}}}}}}"
                     rf" = {label_number(d_now() / LAMBDA_INSULATION, 1)}\,{UNIT_R}"),
            np.array([left_x, rect.get_top()[1] + 0.72, 0.0]), color=PASTEL_YELLOW, edge="left")
        curve = always_redraw(lambda: graph["curve"](d_now()))
        marker = always_redraw(lambda: graph["marker"](d_now(), d_now() / LAMBDA_INSULATION))
        ring_d = highlight_param({"d": frac[0]}, "d", color=PASTEL_ORANGE)
        self.add(d_span, d_read, r_read, curve, marker)
        caption = swap_caption(self, caption, subtitle_text(N, "d"))
        self.play(meas.animate.set_value(w0), Create(ring_d), *slab_heat(1.6), run_time=1.6)
        hold_for(self, N, "d", during=slab_heat)

        ring_l = highlight_param({"lam": frac[2]}, "lam", color=PASTEL_CYAN)
        caption = swap_caption(self, caption, subtitle_text(N, "lam"))
        self.play(FadeOut(ring_d), Create(ring_l), Indicate(lam_label, color=PASTEL_CYAN), *slab_heat(0.8), run_time=0.8)
        self.play(*slab_heat(6.0), run_time=6.0)
        self.play(Create(graph["slope"]), *slab_heat(1.0), run_time=1.0)
        hold_for(self, N, "lam", during=slab_heat)

        width = ValueTracker(w0)
        rect.add_updater(lambda m: m.stretch_to_fit_width(width.get_value()).align_to(np.array([left_x, 0.0, 0.0]), LEFT))
        caption = swap_caption(self, caption, subtitle_text(N, "stretch"))
        self.play(FadeOut(ring_l), FadeOut(graph["slope"]), run_time=0.4)
        self.play(width.animate.set_value(2 * w0), meas.animate.set_value(2 * w0), run_time=3.2, rate_func=smooth)
        rect.clear_updaters()
        r_read.clear_updaters()
        for m in (curve, marker):
            m.clear_updaters()

        highlight_box = SurroundingRectangle(r_read, color=PASTEL_YELLOW, buff=_theme_module.UI_SPACING, corner_radius=0, stroke_width=_theme_module.CHROME_BORDER)
        double_text = math_label(r"2 \times d \;\Rightarrow\; 2 \times R", color=PASTEL_GREEN)
        double_text.move_to(np.array([4.75, 0.12, 0.0]))
        self.play(Create(highlight_box), FadeIn(double_text), *slab_heat(1.0), run_time=1.0)
        hold_for(self, N, "stretch", during=slab_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


U_TILE_ORIGIN = np.array([-1.6, -0.18, 0.0])
U_TILE_LABEL_DROP = 0.62


def _u_panel():
    """🧾 The formula of the U-value in its box, raised so that the tallest caption of its clauses stays 0.2 below it in both languages."""
    return math_panel([
        ("u", "U", PASTEL_ORANGE), (None, "=", PASTEL_WHITE),
        ("frac", rf"\frac{{1}}{{\textcolor{{{P_PRIMARY}}}{{R_{{\mathrm{{T}}}}}}}}", PASTEL_WHITE),
        (None, rf"\quad[U] = {UNIT_U}", PASTEL_WHITE),
    ], edge_buff=1.96)


class Beat3_UWertUndGradient(Scene):
    NARRATION = [
        ("u_intro",
         r"In the wall such resistances add up to $R_{\mathrm{T}}$. If we invert this sum, we get the heat flow per area and kelvin.",
         r"In der Wand addieren sich solche Widerstände zu $R_{\mathrm{T}}$. Kehren wir diese Summe um, erhalten wir den Wärmestrom pro Fläche und Kelvin."),
        ("u_formula",
         r"This is the U-value, $U = 1/R_{\mathrm{T}}$. In $R_{\mathrm{T}}$ are the air film inside, every layer of the wall and the air film outside.",
         r"Das ist der U-Wert, $U = 1/R_{\mathrm{T}}$. In $R_{\mathrm{T}}$ stecken die Luftschicht innen, alle Schichten der Wand und die Luftschicht außen."),
        ("tile",
         "For this we cut a piece out of the wall: $U$ is the heat flow in watts through exactly one square metre, for one kelvin of difference.",
         "Schneiden wir dafür ein Stück aus der Wand: $U$ ist der Wärmestrom in Watt durch genau einen Quadratmeter, bei einem Kelvin Unterschied."),
        ("thick",
         r"We no longer have to consider the thickness separately. Through $R = d/\lambda$ it is already inside $U$, so $U$ applies per square metre of area.",
         r"Die Dicke müssen wir dabei nicht mehr extra beachten. Sie steckt über $R = d/\lambda$ schon in $U$, darum gilt $U$ je Quadratmeter Fläche."),
        ("area",
         r"A real wall consists of many such square metres, here there are 25. Each of them carries its $U$, and together that is $U \cdot A$.",
         r"Eine echte Wand besteht aus vielen solchen Quadratmetern, hier sind es 25. Jeder davon trägt sein $U$, und zusammen ergibt das $U \cdot A$."),
        ("profile",
         r"Now only the driver is missing. Through the wall the temperature drops from inside to outside, and this gap is the temperature difference $\Delta\theta$.",
         r"Jetzt fehlt nur noch der Antrieb. Durch die Wand fällt die Temperatur von innen nach außen, und dieser Abstand ist die Temperaturdifferenz $\Delta\theta$."),
        ("steeper",
         r"If it gets colder outside, the line falls more steeply. The larger driving force $\Delta\theta$ also sends a higher heat flow $\dot{Q}$ through the wall.",
         r"Wird es draußen kälter, fällt die Linie steiler ab. Der größere Antrieb $\Delta\theta$ schickt auch einen höheren Wärmestrom $\dot{Q}$ durch die Wand."),
    ]
    TOPIC_ENDS = ("u_formula", "thick", "area")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("U-value and temperature gradient", "U-Wert und Temperaturgradient"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "u_intro"))
        self.play(FadeIn(caption), run_time=0.3)

        recall = _resistance_wall(WALLS[1][1], np.array([0.0, 1.22, 0.0]), 11.0, 1.9)
        r_lbl = math_label(r"R_{\mathrm{T}}", np.array([0.0, -0.51, 0.0]), size=FORMULA_FONT_SIZE, color=P_PRIMARY)
        self.play(LaggedStart(*[FadeIn(part, shift=DOWN * 0.1) for part in recall["parts"]], lag_ratio=0.2), run_time=1.6)
        self.play(LaggedStart(*[FadeIn(tag) for tag in recall["tags"]], lag_ratio=0.25), run_time=1.6)
        self.play(GrowFromCenter(recall["span"]), FadeIn(r_lbl), run_time=0.8)
        hold_for(self, N, "u_intro", used=4.0 + 0.3)

        p_u = _u_panel()
        r_def = math_label(r"R_{\mathrm{T}} = R_{\mathrm{si}} + \Sigma\,\frac{d}{\lambda} + R_{\mathrm{se}}", np.array([0.0, -0.51, 0.0]),
                           size=FORMULA_FONT_SIZE, color=PASTEL_YELLOW)
        caption = swap_caption(self, caption, subtitle_text(N, "u_formula"))
        _fly_into(self, stage, "heating.conduction.u.fly", p_u, {"frac": r_lbl}, run_time=1.0)
        ring = highlight_param(p_u[2], "u", color=PASTEL_ORANGE)
        self.play(FadeOut(r_lbl), Create(ring), run_time=0.5)
        self.wait(0.9)
        self.play(FadeIn(r_def), LaggedStart(*[Indicate(tag[1], color=PASTEL_YELLOW, scale_factor=1.2) for tag in recall["tags"]], lag_ratio=0.3), run_time=3.6)
        hold_for(self, N, "u_formula")

        side = 2.1
        depth = np.array([0.95, 0.55, 0.0]) * (D_INSULATED / 0.52)
        o = U_TILE_ORIGIN
        tile = _slab(o, side, depth, WALLS[1][1])
        w_dim = dim_arrow(o + DOWN * 0.25, o + RIGHT * side + DOWN * 0.25, color=PASTEL_WHITE)
        w_lbl = math_label(r"1\,\mathrm{m}", o + RIGHT * side / 2 + DOWN * U_TILE_LABEL_DROP, size=LABEL_FONT_SIZE)
        h_dim = dim_arrow(o + LEFT * 0.25, o + LEFT * 0.25 + UP * side, color=PASTEL_WHITE)
        h_lbl = math_label(r"1\,\mathrm{m}", o + LEFT * 0.38 + UP * (side / 2 - 0.07), size=LABEL_FONT_SIZE, edge="right")
        top_right = o + RIGHT * side + UP * side
        d_dim = dim_arrow(top_right + UP * 0.12 + LEFT * 0.12, top_right + depth + UP * 0.12 + LEFT * 0.12, color=PASTEL_ORANGE)
        d_lbl = math_label("d", top_right + depth + RIGHT * 0.15 + DOWN * 0.05, size=BODY_FONT_SIZE,
                           color=PASTEL_ORANGE, edge="left")
        total_d = sum(d for _n, d, _l, _c in WALLS[1][1])
        edges_d = np.concatenate([[0.0], np.cumsum([d for _n, d, _l, _c in WALLS[1][1]])]) / total_d
        layer_tags = VGroup()
        for k, text, color, dy in ((1, tr("Brick", "Ziegel"), BRICK, -0.2), (2, tr("Insulation", "Dämmung"), PASTEL_YELLOW, 0.35)):
            target = o + RIGHT * side + depth * (edges_d[k] + edges_d[k + 1]) / 2 + UP * 0.1
            at = o + RIGHT * (side + depth[0]) + RIGHT * 0.95 + UP * (0.35 + dy + 0.5)
            layer_tags.add(body_text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(at, aligned_edge=LEFT),
                           Line(at + LEFT * 0.06, target, color=color, stroke_width=1.1, stroke_opacity=0.85), Dot(target, radius=0.03, color=color))
        kelvin = math_label(r"\Delta\theta = 1\,\mathrm{K}", o + RIGHT * (side + depth[0] + 0.9) + UP * 2.0, size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="left")
        dims = VGroup(w_dim, w_lbl, h_dim, h_lbl, d_dim, d_lbl, layer_tags, kelvin)
        u_tile = math_label("U", size=FORMULA_FONT_SIZE, color=PASTEL_ORANGE).move_to(o + (RIGHT + UP) * side / 2)

        caption = swap_caption(self, caption, subtitle_text(N, "tile"))
        self.play(FadeOut(ring), FadeOut(r_def), FadeOut(recall["group"]), run_time=0.3)
        self.play(Create(tile), run_time=0.8)
        self.play(LaggedStart(*[GrowFromCenter(m) for m in dims], lag_ratio=0.12), run_time=0.8)
        self.play(stage.transition("heating.conduction.tile.u-label-to-tile", source=p_u[2]["u"], target=u_tile), run_time=0.9)
        starts = [o + RIGHT * side * fx + UP * side * fy for fx, fy in ((0.6, 0.1), (0.85, 0.3), (0.12, 0.66), (0.32, 0.86))]
        tile_paths = _flow_lines([(p - depth * 0.3, p + depth * 1.0) for p in starts])

        def tile_heat(rt):
            return [_heat_flow([(tile_paths, PASTEL_RED, PASTEL_BLUE)], rt, period=2.0, waves=3, radius=0.09)]

        hold_for(self, N, "tile", during=tile_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "thick"))
        d_copy = d_lbl.copy()
        self.play(Indicate(d_dim, color=PASTEL_ORANGE), d_copy.animate.move_to(u_tile).scale(0.6).set_opacity(0), *tile_heat(1.2), run_time=1.2)
        self.remove(d_copy)
        self.play(Indicate(u_tile, color=PASTEL_ORANGE, scale_factor=1.3), *tile_heat(0.6), run_time=0.6)
        hold_for(self, N, "thick", during=tile_heat)

        cols = 5
        cell = 0.6
        g_center = np.array([-1.0, 1.05, 0.0])
        g_origin = g_center + LEFT * cell * cols / 2 + DOWN * cell * cols / 2
        tiles = VGroup()
        for r in range(cols):
            for c in range(cols):
                sq = Square(side_length=cell * 0.94, color=PASTEL_WHITE, stroke_width=1.5, fill_color=PLASTER, fill_opacity=0.22)
                sq.move_to(g_origin + RIGHT * cell * (c + 0.5) + UP * cell * (cols - r - 0.5))
                tag = math_label("U", size=16, color=PASTEL_ORANGE).move_to(sq.get_center())
                tiles.add(VGroup(sq, tag))
        seed = tiles[0].copy().scale(0.1).set_opacity(0.0)
        gx0, gx1 = g_origin[0], g_origin[0] + cell * cols
        gy0, gy1 = g_origin[1], g_origin[1] + cell * cols
        gw_dim = dim_arrow((gx0, gy0 - 0.22, 0.0), (gx1, gy0 - 0.22, 0.0), color=PASTEL_WHITE)
        gw_lbl = math_label(rf"{cols}\,\mathrm{{m}}", np.array([(gx0 + gx1) / 2, gy0 - 0.52, 0.0]), size=LABEL_FONT_SIZE)
        gh_dim = dim_arrow((gx0 - 0.22, gy0, 0.0), (gx0 - 0.22, gy1, 0.0), color=PASTEL_WHITE)
        gh_lbl = math_label(rf"{cols}\,\mathrm{{m}}", np.array([gx0 - 0.38, (gy0 + gy1) / 2 - 0.07, 0.0]),
                            size=LABEL_FONT_SIZE, edge="right")
        a_frame = SurroundingRectangle(VGroup(*[t[0] for t in tiles]), color=PASTEL_CYAN, buff=0.06, stroke_width=3)
        a_lbl = math_label("A", np.array([1.4, 1.1, 0.0]), size=FORMULA_FONT_SIZE, color=PASTEL_CYAN, edge="left")
        a_val = math_label(rf"A = {cols * cols}\,\mathrm{{m^{{2}}}}", np.array([1.4, 1.1, 0.0]), size=FORMULA_FONT_SIZE, color=PASTEL_CYAN, edge="left")
        a_note = body_text(tr("25 tiles of 1 m²", "25 Felder je 1 m²"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([1.4, 1.68, 0.0]), aligned_edge=LEFT)

        caption = swap_caption(self, caption, subtitle_text(N, "area"))
        self.play(FadeOut(dims), FadeOut(u_tile), stage.transition("heating.conduction.tile.tile-to-first", source=tile, target=tiles[0]), run_time=1.0)
        self.play(stage.transition("heating.conduction.tile.first-to-grid", source=[seed], target=list(tiles[1:])[::-1]),
                  run_time=2.4, rate_func=linear)
        _drop_panel(self, p_u)
        self.play(GrowFromCenter(gw_dim), FadeIn(gw_lbl), GrowFromCenter(gh_dim), FadeIn(gh_lbl), run_time=0.7)
        self.play(Create(a_frame), FadeIn(a_val), FadeIn(a_note), run_time=0.8)
        p_h = math_panel([
            ("h", "H", PASTEL_YELLOW), (None, "=", PASTEL_WHITE), ("u", "U", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", PASTEL_CYAN), (None, rf"\quad[H] = {UNIT_H}", PASTEL_WHITE),
        ], edge_buff=1.93)
        _fly_into(self, stage, "heating.conduction.h.fly", p_h, {"u": tiles[24][1], "a": a_lbl}, run_time=1.2, arc={"a": -0.4 * PI})
        hold_for(self, N, "area")

        caption = swap_caption(self, caption, subtitle_text(N, "profile"))
        self.play(FadeOut(VGroup(tiles, gw_dim, gw_lbl, gh_dim, gh_lbl, a_frame, a_val, a_note)),
                  FadeOut(p_h[0]), FadeOut(p_h[1]), run_time=0.6)
        layers = WALLS[1][1]
        total_d = sum(d for _n, d, _l, _c in layers)
        x_edges = [1.0 + sum(d for _n, d, _l, _c in layers[:k]) / total_d for k in range(len(layers) + 1)]
        axes = Axes(
            x_range=[0, 3, 1], y_range=[-20, 35, 10],
            x_length=9.4, y_length=3.4, tips=False,
            axis_config={"include_numbers": False, "color": GREY},
        ).move_to(np.array([-0.3, 0.84, 0.0]))
        y_top, y_bottom = axes.c2p(0, 35)[1], axes.c2p(0, -20)[1]
        wool_h = y_top - y_bottom
        x_labels = VGroup(*[
            body_text(text, font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(axes.c2p(x, -20) + DOWN * 0.24)
            for x, text in ((0.5, tr("Inside", "Innen")), (1.5, tr("Wall", "Wand")), (2.5, tr("Outside", "Außen")))
        ])
        bands, ins_wool = VGroup(), VGroup()
        for k, (_n, _d, _l, col) in enumerate(layers):
            xa, xb = axes.c2p(x_edges[k], 0)[0], axes.c2p(x_edges[k + 1], 0)[0]
            bands.add(Rectangle(width=xb - xa, height=y_top - y_bottom, stroke_width=0, fill_color=col, fill_opacity=0.2)
                      .move_to(np.array([(xa + xb) / 2, (y_top + y_bottom) / 2, 0.0])))
            if k == 2:
                ins_wool.add(_wool(_wool_layout(xb - xa - 0.12, wool_h - 0.12, seed=3, pocket=(0.03, 0.07), pockets=8.0),
                                   (xa + 0.06, y_bottom + 0.06), xb - xa - 0.12, wool_h - 0.12))
        edges = VGroup(*[Line(axes.c2p(x, -20), axes.c2p(x, 35), color=PASTEL_WHITE, stroke_width=1.1, stroke_opacity=0.5) for x in x_edges])
        layer_names = VGroup(*[
            body_text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(axes.c2p((x_edges[k] + x_edges[k + 1]) / 2, 35) + UP * 0.22)
            for k, text, color in ((1, tr("Brick", "Ziegel"), BRICK), (2, tr("Insulation", "Dämmung"), PASTEL_YELLOW))
        ])
        axis_title = math_label(r"\theta\;\text{in}\;\mathrm{°C}", axes.c2p(0.03, 32) + RIGHT * 0.15, size=LABEL_FONT_SIZE - 2, color=P_PRIMARY, edge="left")
        zero_lbl = math_label(r"0\,\mathrm{°C}", axes.c2p(0, 0) + LEFT * 0.15 + DOWN * 0.04, size=LABEL_FONT_SIZE - 2, color=PASTEL_WHITE, edge="right")
        t_in_lbl = math_label(r"\theta_{\mathrm{i}} = 20\,\mathrm{°C}", axes.c2p(0, 20) + LEFT * 0.15 + DOWN * 0.07, size=LABEL_FONT_SIZE,
                              color=PASTEL_RED, edge="right")
        t_out = ValueTracker(-5.0)

        def profile_points(te, tail: bool = True):
            q = (20.0 - te) / _r_total(layers)
            theta = 20.0 - q * R_SI
            pts = [(0.45, 20.0), (0.8, 20.0), (1.0, theta)]
            for k, (_n, d, lam, _c) in enumerate(layers):
                theta -= q * d / lam
                pts.append((x_edges[k + 1], theta))
            return [axes.c2p(x, v) for x, v in pts + [(2.2, te)] + ([(2.55, te)] if tail else [])]

        def profile():
            pts = profile_points(t_out.get_value())
            values = [axes.p2c(point)[1] for point in pts]
            warmth = lambda v: interpolate_color(ManimColor(PASTEL_BLUE), ManimColor(PASTEL_RED), float(np.clip((v + 15.0) / 35.0, 0.0, 1.0)))
            line = VGroup()
            for a, b, va, vb in zip(pts, pts[1:], values, values[1:]):
                cuts = max(1, int(abs(va - vb) / 2.5))
                for i in range(cuts):
                    f, g = i / cuts, (i + 1) / cuts
                    line.add(Line(a + (b - a) * f, a + (b - a) * g, color=warmth(va + (vb - va) * (f + g) / 2), stroke_width=4.2))
            marks = [Dot(pts[i], color=c, radius=r) for i, c, r in ((0, PASTEL_RED, 0.07), (2, PASTEL_WHITE, 0.045), (len(pts) - 3, PASTEL_WHITE, 0.045),
                                                                    (len(pts) - 1, PASTEL_BLUE, 0.07))]
            return VGroup(line, *marks)

        prof = always_redraw(profile)
        isotherms = VGroup(DashedLine(axes.c2p(0, 20), axes.c2p(3, 20), color=PASTEL_RED, stroke_width=1.2, stroke_opacity=0.35, dash_length=0.1),
                           always_redraw(lambda: DashedLine(axes.c2p(0, t_out.get_value()), axes.c2p(3, t_out.get_value()), color=PASTEL_BLUE,
                                                            stroke_width=1.2, stroke_opacity=0.35, dash_length=0.1)))
        film_lbls = VGroup(math_label(r"R_{\mathrm{si}}", axes.c2p(0.9, 20) + UP * 0.2, size=LABEL_FONT_SIZE - 4, color=PASTEL_WHITE),
                           always_redraw(lambda: math_label(r"R_{\mathrm{se}}", axes.c2p(2.1, t_out.get_value()) + DOWN * 0.22, size=LABEL_FONT_SIZE - 4,
                                                            color=PASTEL_WHITE)))
        span_x = axes.get_right()[0] + 0.3
        dt_span = always_redraw(lambda: _span((span_x, axes.c2p(0, 20)[1], 0.0), (span_x, axes.c2p(0, t_out.get_value())[1], 0.0),
                                              color=PASTEL_YELLOW))
        t_out_lbl = math_readout(lambda: rf"\theta_{{\mathrm{{e}}}} = {label_number(t_out.get_value())}\,\mathrm{{°C}}",
                                 lambda: axes.c2p(2.83, t_out.get_value()) + DOWN * 0.3, size=LABEL_FONT_SIZE,
                                 color=PASTEL_BLUE, edge="center")
        dt_lbl = always_redraw(lambda: math_label(r"\Delta\theta", size=FORMULA_FONT_SIZE, color=PASTEL_YELLOW).move_to(
            np.array([span_x + 0.45, (axes.c2p(0, 20)[1] + axes.c2p(0, t_out.get_value())[1]) / 2 + 0.2, 0.0])))
        dt_val = math_readout(lambda: rf"{label_number(20.0 - t_out.get_value())}\,\mathrm{{K}}",
                              lambda: np.array([span_x + 0.45, (axes.c2p(0, 20)[1] + axes.c2p(0, t_out.get_value())[1]) / 2 - 0.25, 0.0]),
                              size=LABEL_FONT_SIZE, color=PASTEL_YELLOW, edge="center")
        flow_lo = _flow_lines([(axes.c2p(0.3, y), axes.c2p(2.75, y)) for y in (6, 11)])
        flow_hi = _flow_lines([(axes.c2p(0.3, y), axes.c2p(2.75, y)) for y in (3.5, 6, 8.5, 11)])

        def band_heat(rt, dense=False):
            drive = max(0.2, (20.0 - t_out.get_value()) / 25.0)
            return [_heat_flow([(flow_hi if dense else flow_lo, PASTEL_RED, PASTEL_BLUE)], rt, period=2.4 / drive, waves=3, radius=0.075)]

        self.play(Create(axes), FadeIn(bands), FadeIn(ins_wool), FadeIn(edges), FadeIn(x_labels), FadeIn(layer_names), FadeIn(axis_title), FadeIn(zero_lbl),
                  FadeIn(t_in_lbl), FadeIn(isotherms), FadeIn(film_lbls), run_time=1.0)
        first = profile()
        self.play(FadeIn(first[1]), run_time=0.3)
        self.play(LaggedStart(*[Create(piece) for piece in first[0]], lag_ratio=1.0), run_time=2.0, rate_func=linear)
        self.play(FadeIn(first[2:]), run_time=0.3)
        self.remove(first, *first.get_family())
        self.add(prof)
        self.play(FadeIn(t_out_lbl), Create(dt_span), run_time=0.7)
        self.play(FadeIn(dt_lbl), FadeIn(dt_val), run_time=0.6)
        p_q = math_panel([
            ("q", r"\dot{Q}", PASTEL_RED), (None, "=", PASTEL_WHITE), ("u", "U", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", PASTEL_CYAN), (None, r"\cdot", PASTEL_WHITE), ("dt", r"\Delta\theta", PASTEL_YELLOW),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", PASTEL_WHITE),
        ], edge_buff=1.83)
        _fly_into(self, stage, "heating.conduction.q.fly", p_q, {"dt": dt_lbl.copy().clear_updaters()}, run_time=1.0, arc=-0.68 * PI)
        hold_for(self, N, "profile", during=band_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "steeper"))
        ghost = DashedVMobject(VMobject().set_points_as_corners(profile_points(t_out.get_value(), False)).set_stroke(PASTEL_WHITE, width=2, opacity=0.55), num_dashes=70)
        self.add(ghost)
        self.play(t_out.animate.set_value(-15.0), *band_heat(1.5, True), run_time=1.5)
        ring = highlight_param(p_q[2], "dt", color=PASTEL_YELLOW)
        self.play(Create(ring), *band_heat(0.4, True), run_time=0.4)
        hold_for(self, N, "steeper", during=lambda rt: band_heat(rt, True))

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


class Beat4_WattVergleich(Scene):
    NARRATION = [
        ("intro",
         "From the last video we know some values to compare: a toaster gives about 900 W, a person sitting at rest about 100 W, a tealight about 40 W.",
         "Zum Vergleich aus dem letzten Video: Ein Toaster leistet rund 900 W, ein ruhig sitzender Mensch rund 100 W, ein Teelicht rund 40 W."),
        ("walls",
         "Now we build the same wall three times: uninsulated, with 12 cm and 30 cm of insulation. It has 25 m², 20 °C inside and 0 °C outside.",
         "Nun bauen wir dreimal dieselbe Wand: ungedämmt, mit 12 cm und mit 30 cm Dämmung. Sie hat 25 m², innen sind es 20 °C, außen 0 °C."),
        ("u",
         r"Each layer adds its $d/\lambda$ to the total resistance. This gives U-values of 1.43, then 0.24 and finally $0.11\,\mathrm{W/(m^{2}K)}$.",
         r"Jede Schicht bringt ihr $d/\lambda$ in den Gesamtwiderstand ein. Daraus ergeben sich U-Werte von 1,43, dann 0,24 und zuletzt $0{,}11\,\mathrm{W/(m^{2}K)}$."),
        ("q",
         r"Times $25\,\mathrm{m^{2}}$ and $20\,\mathrm{K}$, about $715\,\mathrm{W}$ flow through the first wall, about $120\,\mathrm{W}$ through the second and only about $55\,\mathrm{W}$ through the third.",
         r"Mal $25\,\mathrm{m^{2}}$ und $20\,\mathrm{K}$ fließen durch die erste Wand rund $715\,\mathrm{W}$, durch die zweite rund $120\,\mathrm{W}$ und durch die dritte nur rund $55\,\mathrm{W}$."),
        ("compare",
         "Uninsulated the wall loses 0.8 toasters, insulated about one person sitting at rest, highly insulated just under one and a half tealights.",
         "Ungedämmt verliert die Wand so viel wie 0,8 Toaster, gedämmt etwa wie ein ruhig sitzender Mensch, hochgedämmt wie 1,4 Teelichter."),
    ]
    TOPIC_ENDS = ("intro", "q")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("How many watts pass through the wall?", "Wie viel Watt gehen durch die Wand?"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        xs = (-4.5, 0.0, 4.5)
        refs = [("toaster", 900.0, r"\text{Toaster} \approx 900\,\mathrm{W}", PASTEL_ORANGE),
                ("person", 100.0, rf"\text{{{tr('Person sitting at rest', 'Mensch, ruhig sitzend')}}} \approx 100\,\mathrm{{W}}", PASTEL_RED),
                ("tealight", 40.0, rf"\text{{{tr('Tealight', 'Teelicht')}}} \approx 40\,\mathrm{{W}}", PASTEL_ORANGE)]
        intro, watts, intro_heat = VGroup(), VGroup(), []
        ground = -0.9
        for x, (kind, _w, tex, color) in zip(xs, refs):
            glyph = _devices(kind, 1, x, ground)
            label = math_label(tex, np.array([x, ground - 0.35, 0.0]), color=color)
            intro.add(glyph)
            watts.add(label)
            intro_heat += _emitters(kind, glyph)
        intro.add(_ground_line(ground))
        self.play(LaggedStart(*[FadeIn(g, shift=UP * 0.2) for g in intro], lag_ratio=0.25), run_time=1.4)
        for idle, label in zip((1.4, 1.7, 1.5), watts):
            self.play(_warmth(intro_heat, idle, r_max=0.4), run_time=idle)
            self.play(FadeIn(label, shift=UP * 0.1), _warmth(intro_heat, 0.6, r_max=0.4), run_time=0.6)
        hold_for(self, N, "intro", used=8.1, during=lambda rt: [_warmth(intro_heat, rt, r_max=0.4)])

        scale = 4.0
        y0, wall_h = 0.3, 1.6
        legend = math_label(tr(r"\text{inside}\;\theta_{\mathrm{i}} = 20\,\mathrm{°C} \;\to\; A = 25\,\mathrm{m^{2}} \;\to\; \text{outside}\;\theta_{\mathrm{e}} = 0\,\mathrm{°C}", r"\text{innen}\;\theta_{\mathrm{i}} = 20\,\mathrm{°C} \;\to\; A = 25\,\mathrm{m^{2}} \;\to\; \text{außen}\;\theta_{\mathrm{e}} = 0\,\mathrm{°C}"),
                            np.array([0.0, 2.62, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY)
        sections, titles, data, details = [], VGroup(), [], VGroup(*[VGroup() for _ in WALLS])
        for detail, x, (name, layers) in zip(details, xs, WALLS):
            total = sum(d for _n, d, _l, _c in layers)
            cursor = x - total * scale / 2
            rects = VGroup()
            for _n, d, _l, color in layers:
                rect = Rectangle(width=d * scale, height=wall_h, stroke_color=PASTEL_WHITE, stroke_width=1.2,
                                 fill_color=color, fill_opacity=0.3 if color == INSULATION else 0.45)
                rect.move_to(np.array([cursor + d * scale / 2, y0 + wall_h / 2, 0.0]))
                rects.add(rect)
                detail.add(_layer_detail(_n, (cursor, cursor + d * scale, y0, y0 + wall_h), scale))
                cursor += d * scale
            sections.append(rects)
            titles.add(body_text(tr(_WALL_EN[name], name), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([x, 2.2, 0.0])))
            r_tot = _r_total(layers)
            u = _u_value(layers)
            data.append({"x": x, "layers": layers, "r": r_tot, "u": u, "q": u * WALL_AREA * DT_DESIGN,
                         "left": x - total * scale / 2, "right": x + total * scale / 2})
        caption = swap_caption(self, caption, subtitle_text(N, "walls"))
        self.play(FadeOut(intro), FadeOut(watts), FadeIn(legend), FadeIn(titles), run_time=0.7)
        self.wait(1.5)
        r_trk = [ValueTracker(0.0) for _ in data]
        r_reads = [
            math_readout(lambda t=t: rf"R_{{\mathrm{{T}}}} = {label_number(t.get_value(), 2)}\,{UNIT_R}",
                         np.array([d["x"], -0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_YELLOW, edge="center")
            for t, d in zip(r_trk, data)
        ]
        for rects, tracker, d, detail, read in zip(sections, r_trk, data, details, r_reads):
            self.add(read)
            self.play(LaggedStart(*[GrowFromEdge(rect, LEFT) for rect in rects], lag_ratio=0.5), tracker.animate.set_value(d["r"]), run_time=1.3)
            self.play(FadeIn(detail), run_time=0.3)
        hold_for(self, N, "walls", used=0.6)

        caption = swap_caption(self, caption, subtitle_text(N, "u"))
        p_r = math_panel([
            ("r", r"R_{\mathrm{T}}", PASTEL_YELLOW), (None, "=", PASTEL_WHITE), (None, r"R_{\mathrm{si}}", PASTEL_WHITE),
            (None, "+", PASTEL_WHITE), ("sum", r"\Sigma\,\frac{d}{\lambda}", PASTEL_ORANGE), (None, "+", PASTEL_WHITE),
            (None, r"R_{\mathrm{se}}", PASTEL_WHITE), (None, r"\quad", PASTEL_WHITE),
            ("u", r"U = \frac{1}{R_{\mathrm{T}}}", PASTEL_ORANGE),
        ], edge_buff=COMPARE_PANEL_BUFF)
        self.play(FadeIn(p_r[0]), Create(p_r[1]), run_time=0.8)
        u_trk = [ValueTracker(0.0) for _ in data]
        u_reads = [
            math_readout(lambda t=t: rf"U = {label_number(t.get_value(), 2)}\,{UNIT_U}",
                         np.array([d["x"], -0.62, 0.0]), color=PASTEL_ORANGE, edge="center")
            for t, d in zip(u_trk, data)
        ]
        self.play(Indicate(p_r[2]["sum"], color=PASTEL_YELLOW, scale_factor=1.15), run_time=1.0)
        self.play(LaggedStart(*[Indicate(VGroup(rects, detail), color=PASTEL_YELLOW, scale_factor=1.03) for rects, detail in zip(sections, details)], lag_ratio=0.6), run_time=2.4)
        for idle, grow, read, tracker, d in zip((1.4, 0.8, 0.3), (1.4, 1.1, 1.1), u_reads, u_trk, data):
            self.wait(idle)
            self.add(read)
            self.play(tracker.animate.set_value(d["u"]), run_time=grow)
        hold_for(self, N, "u")

        caption = swap_caption(self, caption, subtitle_text(N, "q"))
        _drop_panel(self, p_r)
        p_q = math_panel([
            ("q", r"\dot{Q}", PASTEL_RED), (None, "=", PASTEL_WHITE), ("u", "U", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE),
            ("a", r"25\,\mathrm{m^{2}}", PASTEL_CYAN), (None, r"\cdot", PASTEL_WHITE), ("dt", r"20\,\mathrm{K}", PASTEL_BLUE),
        ], edge_buff=1.77)
        _fly_into(self, stage, "heating.conduction.compare.fly", p_q, {"u": u_reads[0]}, run_time=1.0)
        q_trk = [ValueTracker(0.0) for _ in data]
        q_reads = [
            math_readout(lambda t=t: rf"\dot{{Q}} = {label_number(t.get_value())}\,\mathrm{{W}}",
                         np.array([d["x"], -1.17, 0.0]), color=PASTEL_RED, edge="center")
            for t, d in zip(q_trk, data)
        ]
        streams = []
        for d in data:
            n_paths = max(1, int(round(d["q"] / 55.0)))
            ys = [y0 + wall_h * (k + 0.5) / n_paths for k in range(n_paths)]
            paths = _flow_lines([((d["left"] - 0.55, y, 0.0), (d["right"] + 0.55, y, 0.0)) for y in ys])
            streams.append((paths, PASTEL_RED, PASTEL_BLUE))

        def wall_heat(rt):
            return [_heat_flow(streams, rt, period=2.0, waves=3, radius=0.085)]

        for idle, grow, read, tracker, d in zip((2.0, 0.9, 0.9), (2.2, 1.7, 1.6), q_reads, q_trk, data):
            self.play(*wall_heat(idle), run_time=idle)
            self.add(read)
            self.play(*wall_heat(grow), tracker.animate.set_value(d["q"]), run_time=grow)
        hold_for(self, N, "q", during=wall_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "compare"))
        for read in (*r_reads, *q_reads):
            read.clear_updaters()
        kinds = [("toaster", 900.0, "Toaster", PASTEL_ORANGE), ("person", 100.0, tr("person sitting at rest", "Mensch, ruhig sitzend"), PASTEL_RED),
                 ("tealight", 40.0, tr("Tealight", "Teelicht"), PASTEL_ORANGE)]
        devices, hints, device_heat = VGroup(), VGroup(), []
        for d, (kind, watts, name, color) in zip(data, kinds):
            ratio = d["q"] / watts
            glyph = _devices(kind, max(1, int(round(ratio))), d["x"], y0, fill=min(1.0, ratio))
            devices.add(glyph)
            device_heat += _emitters(kind, glyph)
            hints.add(math_label(rf"\approx {label_number(ratio, 1)} \times \text{{{name}}}\;({label_number(watts)}\,\mathrm{{W}})",
                                 np.array([d["x"], -0.07, 0.0]), size=LABEL_FONT_SIZE, color=color))

        def device_warmth(rt):
            return [_warmth(device_heat, rt, r_max=0.32)]

        ground = _ground_line(y0)
        self.play(*_sections_to_devices(stage, sections, details, r_reads, devices, ground))
        devices.add(ground)
        for idle, hint in zip((0.1, 0.1, 0.8), hints):
            self.play(*device_warmth(idle), run_time=idle)
            self.play(FadeIn(hint, shift=UP * 0.1), *device_warmth(0.6), run_time=0.6)
            self.play(Indicate(hint, color=PASTEL_YELLOW), *device_warmth(0.8), run_time=0.8)
        hold_for(self, N, "compare", during=device_warmth)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


def _envelope_panel():
    """🧾 The formula of the transmission load in its box, raised so that the tallest caption of the scene stays 0.2 below it."""
    return math_panel([
        ("phi", r"\dot{Q}_{\mathrm{T}}", PASTEL_WHITE), (None, "=", PASTEL_WHITE), (None, r"\Sigma\,\dot{Q}", PASTEL_WHITE),
        (None, "=", PASTEL_WHITE), (None, r"\Sigma\,(", PASTEL_WHITE),
        ("u", r"U_{i}", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE), ("a", r"A_{i}", PASTEL_CYAN), (None, r"\cdot", PASTEL_WHITE),
        ("dt", r"\Delta\theta_{i}", PASTEL_BLUE), (None, ")", PASTEL_WHITE), (None, r"\quad\dot{Q}_{\mathrm{T}}\;\text{in}\;\mathrm{W}", PASTEL_WHITE),
    ], edge_buff=ENVELOPE_PANEL_BUFF)


class Beat5_Gebaeudehuelle(Scene):
    NARRATION = [
        ("intro",
         "For the whole house we add up all parts of the envelope: first the roof, then wall, windows and door, and finally the floor.",
         "Beim ganzen Haus addieren wir alle Teile der Hülle: zuerst das Dach, dann Außenwand, Fenster und Haustür und schließlich den Boden."),
        ("formula",
         r"Each part gets a row, and in each we multiply $U$, $A$ and $\Delta\theta$ to get the heat flow. Their sum is the transmission load $\dot{Q}_{\mathrm{T}}$ at the room.",
         r"Jedes Teil bekommt eine Zeile, und in jeder multiplizieren wir $U$, $A$ und $\Delta\theta$ zum Wärmestrom. Ihre Summe ist die Transmissionslast $\dot{Q}_{\mathrm{T}}$ am Raum."),
        ("paths",
         r"Heat leaves through the roof. The wall with its $209\,\mathrm{m^{2}}$ loses most, even more than the windows, and the front door loses least.",
         r"Durch das Dach geht Wärme hinaus. Die Außenwand mit $209\,\mathrm{m^{2}}$ verliert am meisten, noch mehr als die Fenster, und die Haustür am wenigsten."),
        ("ground",
         r"At the floor the driver is smaller: it borders soil at about $10\,\mathrm{°C}$, so only $\Delta\theta = 10\,\mathrm{K}$ remain there.",
         r"Beim Boden ist der Antrieb kleiner: Er grenzt an Erdreich mit rund $10\,\mathrm{°C}$, und so bleiben dort nur $\Delta\theta = 10\,\mathrm{K}$."),
        ("outro",
         r"If we add up all the rows, we arrive at a transmission load of about $2\,311\,\mathrm{W}$. The thermal bridges, however, still come on top.",
         r"Zählen wir alle Zeilen zusammen, kommen wir auf eine Transmissionslast von rund $2\,311\,\mathrm{W}$. Dazu kommen allerdings noch die Wärmebrücken."),
    ]
    TOPIC_ENDS = ("formula", "paths")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("The thermal building envelope", "Die thermische Gebäudehülle"))
        din = _din_ref(_references.cite(("din-en-iso-13789", "transmission")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        col = {name: color for name, _a, _u, _t, color in ENVELOPE}
        hs = _envelope_house(*ENVELOPE_HOUSE, col)
        house = hs["parts"]
        bl, br, top_r, roof_peak = hs["bottom_left"], hs["bottom_right"], hs["top_right"], hs["roof_peak"]
        eave_l, eave_r = hs["roof"][0].get_vertices()[0], hs["roof"][0].get_vertices()[2]
        heater = hs["radiator"]
        th_i = math_label(r"\theta_{\mathrm{i}} = 20\,\mathrm{°C}", np.array([-4.35, 1.78, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_RED)
        th_e = math_label(r"\theta_{\mathrm{e}} = 0\,\mathrm{°C}", np.array([-6.2, 2.88, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_BLUE)
        soil_lbl = body_text(tr("Soil ≈ 10 °C", "Erdreich ≈ 10 °C"), font_size=LABEL_FONT_SIZE - 3, color=PASTEL_PURPLE).move_to(
            np.array([-6.5, float(hs["soil"][0].get_center()[1]) - 0.02, 0.0]), aligned_edge=LEFT)

        def room_warmth(rt):
            return [_warmth([heater.get_top() + UP * 0.04, *[piece.get_center() + UP * 0.3 for piece in hs["pieces"]]], rt, r_max=0.34, color=PASTEL_RED)]

        def roof_normal(a, b):
            u = (b - a) / np.linalg.norm(b - a)
            nrm = np.array([-u[1], u[0], 0.0])
            return nrm if nrm[1] > 0 else -nrm

        y_level = bl[1] + hs["w_height"] / 2
        anchors = {
            "Dach": [((eave_l + roof_peak) / 2, roof_normal(eave_l, roof_peak)), ((roof_peak + eave_r) / 2, roof_normal(roof_peak, eave_r))],
            "Außenwand": [((bl[0], y_level, 0.0), LEFT), ((br[0], (y_level + top_r[1]) / 2, 0.0), RIGHT),
                          ((br[0], (hs["door_top"] + y_level) / 2, 0.0), RIGHT)],
            "Fenster": [(w["center"], LEFT) for w in hs["windows"]],
            "Haustür": [((br[0], (bl[1] + hs["door_top"]) / 2, 0.0), RIGHT)],
            "Boden": [((bl[0] + (br[0] - bl[0]) * f) * RIGHT + bl[1] * UP + DOWN * 0.1, DOWN) for f in (0.45, 0.65, 0.85)],
        }
        loss_paths, loss_guides, loss_waves = {}, {}, {}
        for name, a, u, dt, color in ENVELOPE:
            phi = a * u * dt / len(anchors[name])
            loss_paths[name] = _flow_lines([(np.array(p) - np.array(d) * 0.08, np.array(p) + np.array(d) * (SOIL_FLOW if name == "Boden" else 0.58)) for p, d in anchors[name]])
            loss_guides[name] = flow_guides(loss_paths[name], color, opacity=0.35, width=1.2 + 3.0 * phi / 334.0)
            loss_waves[name] = max(1, round(5 * phi / 334.0))
        leaking = []

        def losses(rt):
            return [_heat_flow([(loss_paths[n], col[n])], rt, period=1.4, waves=loss_waves[n], radius=0.065) for n in leaking]

        stage_group = VGroup(hs["group"], hs["air"], hs["furniture"], th_e, th_i, soil_lbl)
        slide = ENVELOPE_SLIDE
        stage_group.shift(RIGHT * slide)
        self.play(Create(hs["group"]), FadeIn(th_e), run_time=1.6)
        self.add(hs["air"])
        self.play(FadeIn(hs["furniture"]), FadeIn(th_i), FadeIn(soil_lbl), *room_warmth(0.6), run_time=0.6)
        callouts = VGroup()
        for name, target, at, side in (("Dach", (roof_peak + eave_r) / 2 + RIGHT * slide, (2.75, 2.35), LEFT), ("Außenwand", np.array([br[0] + slide - 0.05, (y_level + top_r[1]) / 2, 0.0]), (2.75, 1.1), LEFT),
                                       ("Fenster", max((w["center"] for w in hs["windows"]), key=lambda c: c[1]) + RIGHT * (slide - 0.08), (-2.75, 0.95), RIGHT), ("Haustür", np.array([br[0] + slide, (bl[1] + hs["door_top"]) / 2, 0.0]), (2.75, -0.45), LEFT),
                                       ("Boden", np.array([bl[0] + slide + 0.25, bl[1] - 0.06, 0.0]), (-2.75, -0.55), RIGHT)):
            label = body_text(tr(ENVELOPE_EN[name], name), font_size=BODY_FONT_SIZE, color=col[name]).move_to(np.array([*at, 0.0]), aligned_edge=side)
            start = label.get_edge_center(side) + side * 0.1
            callouts.add(VGroup(label, Line(start, target, color=col[name], stroke_width=1.6, stroke_opacity=0.85), Dot(target, radius=0.045, color=col[name])))
        for name, callout in zip(("Dach", "Außenwand", "Fenster", "Haustür", "Boden"), callouts):
            glow = house[name].copy().set_stroke(width=4.0)
            self.play(FadeIn(callout), FadeIn(glow), *room_warmth(0.7), run_time=0.7)
            self.play(FadeOut(glow), *room_warmth(0.4), run_time=0.4)
        hold_for(self, N, "intro", used=2.2 + 5.5 + 0.3, during=room_warmth)

        row, box, items = _envelope_panel()
        caption = swap_caption(self, caption, subtitle_text(N, "formula"))
        self.play(FadeOut(callouts), run_time=0.4)
        self.play(FadeIn(row), Create(box), _manim_module.slide_animation(stage_group, LEFT * slide), run_time=1.2)

        x_name, x_a, x_u, x_t, x_phi, x_bar = -1.7, 0.35, 1.35, 2.25, 3.5, 3.65
        bar_k = 0.00105
        y_head, y_rows = ENVELOPE_HEAD_Y, ENVELOPE_ROW_YS
        heads = VGroup(
            body_text(tr("Component", "Bauteil"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([x_name, y_head, 0.0]), aligned_edge=LEFT),
            math_label(r"A_{i}", np.array([x_a, y_head - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_CYAN),
            math_label(r"U_{i}", np.array([x_u, y_head - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_ORANGE),
            math_label(r"\Delta\theta_{i}", np.array([x_t, y_head - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_BLUE),
            math_label(r"\dot{Q}", np.array([x_phi, y_head - 0.07, 0.0]), size=LABEL_FONT_SIZE, edge="right"),
        )
        units = VGroup(
            math_label(r"\text{in}\;\mathrm{m^{2}}", np.array([x_a, y_head - 0.42, 0.0]), size=17, color=PASTEL_CYAN),
            math_label(r"\text{in}\;\mathrm{W/(m^{2}K)}", np.array([x_u, y_head - 0.42, 0.0]), size=17, color=PASTEL_ORANGE),
            math_label(r"\text{in}\;\mathrm{K}", np.array([x_t, y_head - 0.42, 0.0]), size=17, color=PASTEL_BLUE),
            math_label(r"\text{in}\;\mathrm{W}", np.array([x_phi, y_head - 0.42, 0.0]), size=17, edge="right"),
        )
        rule = Line(np.array([x_name, y_head - 0.55, 0.0]), np.array([x_bar + 1.5, y_head - 0.55, 0.0]),
                    color=P_PRIMARY, stroke_width=1.2)

        rows, bars, fracs = [], [], []
        for (name, a, u, dt, color), y in zip(ENVELOPE, y_rows):
            f = ValueTracker(0.0)
            fracs.append(f)
            label = body_text(tr(ENVELOPE_EN[name], name), font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([x_name, y, 0.0]), aligned_edge=LEFT)
            b = y - 0.07
            reads = VGroup(
                math_readout(lambda f=f, a=a: label_number(f.get_value() * a), np.array([x_a, b, 0.0]), size=LABEL_FONT_SIZE,
                             color=PASTEL_CYAN, edge="center"),
                math_readout(lambda f=f, u=u: label_number(f.get_value() * u, 2), np.array([x_u, b, 0.0]), size=LABEL_FONT_SIZE,
                             color=PASTEL_ORANGE, edge="center"),
                math_readout(lambda f=f, dt=dt: label_number(f.get_value() * dt), np.array([x_t, b, 0.0]), size=LABEL_FONT_SIZE,
                             color=PASTEL_BLUE, edge="center"),
                math_readout(lambda f=f, a=a, u=u, dt=dt: label_number(f.get_value() ** 3 * a * u * dt), np.array([x_phi, b, 0.0]),
                             size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="right"),
            )
            bar = always_redraw(lambda f=f, a=a, u=u, dt=dt, y=y, color=color: Rectangle(
                width=max(0.001, bar_k * f.get_value() ** 3 * a * u * dt), height=0.26, stroke_width=0,
                fill_color=color, fill_opacity=0.8).move_to(np.array([x_bar, y, 0.0]), aligned_edge=LEFT))
            rows.append((label, reads))
            bars.append(bar)

        def heat(rt):
            return room_warmth(rt) + losses(rt)

        self.play(FadeIn(heads), FadeIn(units), Create(rule), *room_warmth(0.8), run_time=0.8)
        self.play(LaggedStart(*[FadeIn(label.set_opacity(0.4), shift=RIGHT * 0.1) for label, _reads in rows], lag_ratio=0.2), *room_warmth(1.2), run_time=1.2)
        for key, column in (("u", 2), ("a", 1), ("dt", 3)):
            self.play(Indicate(items[key], scale_factor=1.12, color=PASTEL_WHITE), Indicate(heads[column], scale_factor=1.15, color=PASTEL_WHITE), Indicate(units[column - 1], scale_factor=1.0, color=PASTEL_WHITE),
                      *room_warmth(1.0), run_time=1.0)
        hold_for(self, N, "formula", during=room_warmth)

        def element_step(i: int, run_time: float = 2.0):
            name, *_rest, color = ENVELOPE[i]
            label, reads = rows[i]
            glow = house[name].copy().set_stroke(width=4.5)
            self.play(label.animate.set_opacity(1.0), FadeIn(glow), *heat(0.3), run_time=0.3)
            self.add(reads, bars[i])
            leaking.append(name)
            self.play(LaggedStart(*[Create(g) for g in loss_guides[name]], lag_ratio=0.15),
                      fracs[i].animate.set_value(1.0), *heat(run_time), run_time=run_time)
            self.play(FadeOut(glow), *heat(0.3), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "paths"))
        for i in range(4):
            element_step(i, 1.7)
        hold_for(self, N, "paths", during=heat)

        caption = swap_caption(self, caption, subtitle_text(N, "ground"))
        ring = highlight_param(items, "dt", color=PASTEL_BLUE)
        self.play(Create(ring), *heat(0.3), run_time=0.3)
        element_step(4)
        hold_for(self, N, "ground", during=heat)
        self.play(FadeOut(ring), *heat(0.3), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "outro"))
        for bar in bars:
            bar.clear_updaters()
        for _label, reads in rows:
            for read in reads:
                read.clear_updaters()
        y_sum = ENVELOPE_SUM_Y
        sum_rule = Line(np.array([x_name, y_sum + 0.26, 0.0]), np.array([x_bar + 1.5, y_sum + 0.26, 0.0]), color=P_PRIMARY, stroke_width=1.2)
        total = ValueTracker(0.0)
        sum_label = body_text(tr("Sum", "Summe"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([x_name, y_sum, 0.0]), aligned_edge=LEFT)
        sum_a = math_label(label_number(ENVELOPE_AREA), np.array([x_a, y_sum - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_CYAN)
        sum_phi = math_readout(lambda: label_number(total.get_value()), np.array([x_phi, y_sum - 0.07, 0.0]), size=LABEL_FONT_SIZE,
                               color=PASTEL_YELLOW, edge="right")
        stack_x, stack_base = 5.95, ENVELOPE_STACK_BASE
        segs, cursor = VGroup(), stack_base
        for (name, a, u, dt, color) in ENVELOPE:
            h = bar_k * a * u * dt
            segs.add(Rectangle(width=0.5, height=h, stroke_width=1, stroke_color=PASTEL_WHITE, fill_color=color, fill_opacity=0.8)
                     .move_to(np.array([stack_x, cursor + h / 2, 0.0])))
            cursor += h
        stack_lbl = math_label(r"\dot{Q}_{\mathrm{T}}", np.array([stack_x, cursor + 0.2, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_YELLOW)
        self.play(Create(sum_rule), FadeIn(sum_label), FadeIn(sum_a), *heat(0.5), run_time=0.5)
        self.add(sum_phi)
        self.play(stage.transition("heating.conduction.sum.bars-to-stack", source=bars, target=segs),
                  total.animate.set_value(PHI_T), *heat(2.6), run_time=2.6)
        sum_phi.clear_updaters()
        self.play(FadeIn(stack_lbl), Indicate(sum_phi, color=PASTEL_YELLOW), *heat(0.6), run_time=0.6)
        hold_for(self, N, "outro", during=heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


class Beat6_Waermebruecken(Scene):
    NARRATION = [
        ("paper",
         r"We look at a corner of the house. In the calculation each wall is a sheet of paper without thickness, with its U-value, here $0.24\,\mathrm{W/(m^{2}K)}$.",
         r"Dafür sehen wir uns eine Hausecke an. In der Rechnung wird jede Wand zu einem Blatt Papier ohne Dicke, mit ihrem U-Wert, hier $0{,}24\,\mathrm{W/(m^{2}K)}$."),
        ("choice",
         "We can place this sheet outside, in the middle or inside. So we have to decide, and how much area we count depends on it.",
         "Dieses Blatt können wir außen, in der Mitte oder innen anlegen. Wir müssen uns also entscheiden, denn davon hängt die Fläche ab."),
        ("outer",
         r"With outside dimensions the square in the corner counts twice, and the area becomes too large. So $\psi$ is negative: a deduction of $0.48\,\mathrm{W/K}$.",
         r"Nehmen wir die Außenmaße, zählt das Quadrat in der Ecke doppelt, und die Fläche wird zu groß. $\psi$ ist deshalb negativ: ein Abschlag von $0{,}48\,\mathrm{W/K}$."),
        ("inner",
         r"With inside dimensions the corner is missing instead, and the area becomes too small. Now $\psi$ is positive: a surcharge of $0.67\,\mathrm{W/K}$.",
         r"Mit den Innenmaßen fehlt die Ecke dagegen, und die Fläche wird zu klein. Nun ist $\psi$ positiv: ein Zuschlag von $0{,}67\,\mathrm{W/K}$."),
        ("diff",
         r"The two calculations differ by exactly this corner. That is two strips of width $d$, so $U \cdot 2 \cdot d$ or $0.19\,\mathrm{W/(mK)}$.",
         r"Beide Rechnungen unterscheiden sich genau um diese Ecke. Das sind zwei Streifen von der Breite $d$, also $U \cdot 2 \cdot d$ oder $0{,}19\,\mathrm{W/(mK)}$."),
        ("balcony",
         r"Real thermal bridges appear where material pierces the insulation, for example at a balcony slab. With $\psi = 0.5\,\mathrm{W/(mK)}$ and $l = 8\,\mathrm{m}$ that is $4\,\mathrm{W/K}$.",
         r"Echte Wärmebrücken entstehen, wo Material die Dämmung durchstößt, etwa bei einer Balkonplatte. Mit $\psi = 0{,}5\,\mathrm{W/(mK)}$ und $l = 8\,\mathrm{m}$ sind das $4\,\mathrm{W/K}$."),
        ("methods",
         r"If we calculate in detail, every $\psi \cdot l$ counts on its own, here balcony and four outer corners. Together that is about $2.1\,\mathrm{W/K}$ on top of the area.",
         r"Rechnen wir genau, zählt jedes $\psi \cdot l$ einzeln, hier Balkon und vier Außenecken. Zusammen sind das rund $2{,}1\,\mathrm{W/K}$ zusätzlich zur Fläche."),
        ("pauschal",
         r"As a flat rate we add $\Delta U_{\mathrm{WB}}$ on the whole envelope: 0.10 without proof, only $0.05\,\mathrm{W/(m^{2}K)}$ with details after DIN 4108 Beiblatt 2.",
         r"Pauschal schlagen wir $\Delta U_{\mathrm{WB}}$ auf die ganze Hülle auf: ohne Nachweis 0,10, mit Details nach DIN 4108 Beiblatt 2 nur $0{,}05\,\mathrm{W/(m^{2}K)}$."),
        ("result",
         r"On $410\,\mathrm{m^{2}}$ that is $41\,\mathrm{W/K}$ or $20.5\,\mathrm{W/K}$, on top of the $115.6\,\mathrm{W/K}$ that our house already loses through its surfaces.",
         r"Auf $410\,\mathrm{m^{2}}$ sind das $41\,\mathrm{W/K}$ oder $20{,}5\,\mathrm{W/K}$. Sie kommen zu den $115{,}6\,\mathrm{W/K}$ hinzu, die unser Haus schon durch seine Flächen verliert."),
    ]
    TOPIC_ENDS = ("choice", "diff", "balcony", "pauschal")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Thermal bridges", "Wärmebrücken"))
        din = _din_ref(_references.cite("din-4108-beiblatt-2", "din-ts-18599-2"))
        s = 1.5
        D, L = CORNER_D * s, CORNER_LEG * s
        O = np.array([-5.6, -0.5, 0.0])
        k_zoom = 3.0
        u_plan = s / k_zoom
        house_w, house_h = 9.0 * u_plan, 6.0 * u_plan
        P = np.array([-house_w / 2, -0.45, 0.0])
        house_c = P + np.array([house_w / 2, house_h / 2, 0.0])
        house_out = Rectangle(width=house_w, height=house_h, stroke_color=PASTEL_WHITE, stroke_width=1.6, fill_color=BRICK, fill_opacity=0.5).move_to(house_c)
        house_in = Rectangle(width=house_w - 2 * CORNER_D * u_plan, height=house_h - 2 * CORNER_D * u_plan, stroke_color=PASTEL_WHITE, stroke_width=1.2,
                             fill_color=semio_color("dark"), fill_opacity=1.0).move_to(house_c)
        focus = Circle(radius=0.65, color=PASTEL_ORANGE, stroke_width=3).move_to(P + np.array([0.45, 0.45, 0.0]))
        house_lbl = body_text(tr("House, plan view", "Wohnhaus im Grundriss"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([0.0, P[1] - 0.4, 0.0]))
        zoom_plan = VGroup(house_out, house_in, focus)
        thumb = VGroup(house_out.copy(), house_in.copy(), focus.copy()).scale(0.8).move_to(np.array([3.3, 0.45, 0.0]))
        t_in = CORNER_D * u_plan * 0.8
        thumb_lines = VGroup(*[Rectangle(width=thumb[0].width - 2 * inset, height=thumb[0].height - 2 * inset, stroke_color=c, stroke_width=3.2, fill_opacity=0).move_to(thumb[0])
                               for inset, c in ((0.0, PASTEL_BLUE), (t_in / 2, PASTEL_YELLOW), (t_in, PASTEL_RED))])
        thumb_tags = VGroup(*[body_text(text, font_size=LABEL_FONT_SIZE - 3, color=c).move_to(thumb[0].get_top() + UP * (0.22 + 0.26 * k))
                              for k, (text, c) in enumerate(((tr("outside", "Außenmaß"), PASTEL_BLUE), (tr("centreline", "Achsmaß"), PASTEL_YELLOW), (tr("inside", "Innenmaß"), PASTEL_RED)))])
        thumb_lbl = body_text(tr("House, plan view", "Wohnhaus im Grundriss"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(thumb[0].get_bottom() + DOWN * 0.35)

        wall_kinds, wall_shares = zip(*_manim_module.WALL_LAYERS[::-1])
        edges_c = np.concatenate([[0.0], np.cumsum(wall_shares)]) * D
        tint = {"render": (PLASTER, 0.3), "insulation": (INSULATION, 0.35), "masonry": (BRICK, 0.45), "plaster": (PLASTER, 0.3)}
        corner = Polygon(O, O + RIGHT * L, O + RIGHT * L + UP * D, O + RIGHT * D + UP * D, O + RIGHT * D + UP * L, O + UP * L,
                         color=PASTEL_WHITE, stroke_width=2.2, fill_color=PASTEL_WHITE, fill_opacity=0.05)
        layer_fills = VGroup(*[_l_band(O, L, a, b, *tint[kind]) for kind, a, b in zip(wall_kinds, edges_c[:-1], edges_c[1:])])
        layer_lines = VGroup(*[_l_line(O, L, off, color=PASTEL_WHITE, stroke_width=1.1, stroke_opacity=0.55) for off in edges_c[1:-1]])
        corner_wool = _l_wool(O, L, edges_c[1], edges_c[2])
        label_rows = [(tr("Interior plaster", "Innenputz"), PASTEL_WHITE, 2.0, 3), (tr("Masonry", "Mauerwerk"), BRICK, 1.7, 2),
                      (tr("Insulation", "Dämmung"), PASTEL_YELLOW, 1.4, 1), (tr("Render", "Außenputz"), PASTEL_WHITE, 1.1, 0)]
        layer_tags = VGroup()
        for text, color, y, i in label_rows:
            target = np.array([O[0] + (edges_c[i] + edges_c[i + 1]) / 2, y, 0.0])
            layer_tags.add(body_text(text, font_size=LABEL_FONT_SIZE - 3, color=color).move_to(np.array([-4.6, y, 0.0]), aligned_edge=LEFT),
                           Line(np.array([-4.66, y, 0.0]), target, color=color, stroke_width=1.1, stroke_opacity=0.8), Dot(target, radius=0.03, color=color))
        inside_lbl = body_text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([-2.7, 1.75, 0.0]))
        outside_lbl = body_text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([-6.3, 1.2, 0.0]))
        t_dim = dim_arrow(O + UP * (L + 0.2), O + UP * (L + 0.2) + RIGHT * D, color=PASTEL_ORANGE)
        t_lbl = math_label(rf"d = {label_number(CORNER_D, 2)}\,\mathrm{{m}}", O + UP * (L + 0.2) + RIGHT * (D + 0.18) + DOWN * 0.07,
                           size=LABEL_FONT_SIZE, color=PASTEL_ORANGE, edge="left")
        u_tag = math_label(rf"U = {label_number(U_INSULATED, 2)}\,{UNIT_U}", np.array([-3.4, 0.62, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_ORANGE)
        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(zoom_plan), FadeIn(house_lbl), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "paper"))
        self.play(FadeIn(caption), run_time=0.3)
        self.play(Indicate(house_lbl, color=PASTEL_WHITE, scale_factor=1.04), run_time=0.8)
        self.play(Create(focus), run_time=0.5)
        self.play(zoom_plan.animate.scale(0.8).move_to(thumb), house_lbl.animate.move_to(thumb_lbl),
                  FadeIn(VGroup(corner, layer_fills, layer_lines, corner_wool), target_position=focus.get_center(), scale=1 / k_zoom), run_time=1.4)
        self.remove(zoom_plan, house_lbl)
        self.add(thumb, thumb_lbl)
        self.play(GrowFromCenter(t_dim), FadeIn(t_lbl), FadeIn(u_tag), FadeIn(inside_lbl), FadeIn(outside_lbl), FadeIn(layer_tags), run_time=0.7)

        offsets = {"e": 0.0, "a": D / 2, "i": D}
        colors = {"e": PASTEL_BLUE, "a": PASTEL_YELLOW, "i": PASTEL_RED}
        lines = {k: _l_line(O, L, v, color=colors[k], stroke_width=4) for k, v in offsets.items()}
        legs = np.linspace(D + 0.4, L - 0.35, 4)
        corner_paths = _flow_lines([(O + RIGHT * x + UP * (D + 0.14), O + RIGHT * x + UP * 0.03) for x in legs] +
                                   [(O + UP * y + RIGHT * (D + 0.14), O + UP * y + RIGHT * 0.03) for y in legs])

        def corner_heat(rt):
            return [_heat_flow([(corner_paths, PASTEL_ORANGE, PASTEL_BLUE)], rt, period=1.6, waves=2, radius=0.065)]

        self.play(corner.animate.set_fill(opacity=0.1), layer_fills.animate.set_fill(opacity=0.12), FadeOut(layer_tags),
                  stage.transition("heating.conduction.corner.corner-to-line", source=corner, target=lines["a"]), *corner_heat(1.4), run_time=1.4)
        hold_for(self, N, "paper", used=0.8 + 0.5 + 1.4 + 0.7 + 1.4 + 0.3, during=corner_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "choice"))
        tags = VGroup(*[
            body_text(text, font_size=LABEL_FONT_SIZE, color=colors[k]).move_to(O + RIGHT * (L + 0.15) + UP * offsets[k], aligned_edge=LEFT)
            for k, text in (("e", tr("outside", "außen")), ("a", tr("centre", "Mitte")), ("i", tr("inside", "innen")))
        ])
        self.play(stage.transition("heating.conduction.corner.line-to-outside", source=lines["a"], target=lines["e"]), FadeIn(tags[0]), FadeIn(thumb_lines[0]), FadeIn(thumb_tags[0]),
                  *corner_heat(1.2), run_time=1.2)
        self.play(FadeIn(tags[1]), FadeIn(thumb_lines[1]), FadeIn(thumb_tags[1]), Indicate(lines["a"], color=PASTEL_YELLOW, scale_factor=1.0), *corner_heat(1.0), run_time=1.0)
        self.play(stage.transition("heating.conduction.corner.line-to-inside", source=lines["a"], target=lines["i"]), FadeIn(tags[2]), FadeIn(thumb_lines[2]), FadeIn(thumb_tags[2]),
                  *corner_heat(1.2), run_time=1.2)
        hold_for(self, N, "choice", during=corner_heat)

        lengths = {k: 2 * (CORNER_LEG - off / s) for k, off in offsets.items()}
        hu = {k: U_INSULATED * l * CORNER_H for k, l in lengths.items()}
        real = hu["e"] + PSI_E * CORNER_H
        psi = {k: (real - v) / CORNER_H for k, v in hu.items()}
        x_name, x_l, x_bar, k_bar = -1.0, 1.1, 1.8, 0.556
        x_value = x_bar + k_bar * hu["e"] + 0.25
        y_rows = {"e": 1.35, "a": 0.75, "i": 0.15}
        names = {"e": tr("Outside", "Außenmaß"), "a": tr("Centreline", "Achsmaß"), "i": tr("Inside", "Innenmaß")}
        heads = VGroup(
            math_label(r"l\;\text{in}\;\mathrm{m}", np.array([x_l, 2.0, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="center"),
            math_label(rf"U \cdot l \cdot h\;\text{{in}}\;{UNIT_H}\quad(h = {label_number(CORNER_H)}\,\mathrm{{m}})",
                       np.array([x_bar, 2.0, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="left"),
        )
        grow = {k: ValueTracker(0.0) for k in offsets}

        def row_parts(k: str):
            y = y_rows[k]
            name = body_text(names[k], font_size=LABEL_FONT_SIZE, color=colors[k]).move_to(np.array([x_name, y, 0.0]), aligned_edge=LEFT)
            l_read = math_readout(lambda: label_number(grow[k].get_value() * lengths[k], 2), np.array([x_l, y - 0.07, 0.0]),
                                  size=LABEL_FONT_SIZE, color=colors[k], edge="center")
            bar = always_redraw(lambda: Rectangle(width=max(0.001, k_bar * grow[k].get_value() * hu[k]), height=0.3, stroke_width=0,
                                                  fill_color=colors[k], fill_opacity=0.75).move_to(np.array([x_bar, y, 0.0]), aligned_edge=LEFT))
            v_read = math_readout(lambda: label_number(grow[k].get_value() * hu[k], 2),
                                  np.array([x_value, y - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="left")
            return name, VGroup(l_read, bar, v_read)

        def strips(k: str):
            off = offsets[k]
            a = Rectangle(width=L - off, height=D, stroke_width=0, fill_color=colors[k], fill_opacity=0.35)
            a.move_to(O + RIGHT * (off + (L - off) / 2) + UP * D / 2)
            b = Rectangle(width=D, height=L - off, stroke_width=0, fill_color=colors[k], fill_opacity=0.35)
            b.move_to(O + RIGHT * D / 2 + UP * (off + (L - off) / 2))
            return VGroup(a, b)

        def fade_lines(keep: str):
            return [lines[k].animate.set_stroke(opacity=1.0 if k == keep else 0.25) for k in lines] + \
                   [tags[i].animate.set_opacity(1.0 if k == keep else 0.35) for i, k in enumerate(("e", "a", "i"))]

        real_x = x_bar + k_bar * real
        real_line = DashedLine(np.array([real_x, 1.72, 0.0]), np.array([real_x, -0.15, 0.0]), color=PASTEL_GREEN, stroke_width=2.8, dash_length=0.09).set_z_index(3)
        real_lbl = math_label(tr(rf"\text{{actual}}\;{label_number(real, 2)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}", rf"\text{{tatsächlich}}\;{label_number(real, 2)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}"), np.array([real_x + 0.4, -0.45, 0.0]),
                              size=LABEL_FONT_SIZE, color=PASTEL_GREEN, edge="center")

        caption = swap_caption(self, caption, subtitle_text(N, "outer"))
        self.play(FadeOut(VGroup(u_tag, thumb, thumb_lbl, thumb_lines, thumb_tags)), *fade_lines("e"), *corner_heat(0.4), run_time=0.4)
        self.play(FadeIn(heads), *corner_heat(0.4), run_time=0.4)
        st_e = strips("e")
        twice = math_label(r"2\times", O + RIGHT * D / 2 + UP * (D / 2 - 0.07), size=BODY_FONT_SIZE, color=PASTEL_WHITE).set_z_index(6)
        twice = VGroup(BackgroundRectangle(twice, color=semio_color("dark"), fill_opacity=0.7, buff=0.06).set_z_index(5), twice)
        name_e, parts_e = row_parts("e")
        self.play(FadeIn(st_e), FadeIn(name_e), *corner_heat(0.6), run_time=0.6)
        self.add(parts_e)
        self.play(grow["e"].animate.set_value(1.0), FadeIn(twice), *corner_heat(1.4), run_time=1.4)
        self.play(Create(real_line), FadeIn(real_lbl), *corner_heat(0.8), run_time=0.8)
        psi_e = math_label(rf"\psi_{{\mathrm{{e}}}} = \frac{{{label_number(real - hu['e'], 2)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}}}{{{label_number(CORNER_H)}\,\mathrm{{m}}}}"
                           rf" = {label_number(psi['e'], 3)}\,{UNIT_PSI}", np.array([x_name, -1.15, 0.0]),
                           size=BODY_FONT_SIZE, color=colors["e"], edge="left")
        cut_e = Arrow(np.array([x_bar + k_bar * hu["e"], y_rows["e"] + 0.3, 0.0]), np.array([real_x, y_rows["e"] + 0.3, 0.0]),
                      buff=0, color=PASTEL_RED, stroke_width=5, max_tip_length_to_length_ratio=0.6, tip_length=0.16)
        self.play(*corner_heat(1.9), run_time=1.9)
        self.play(GrowArrow(cut_e), FadeIn(psi_e, shift=RIGHT * 0.1), *corner_heat(0.8), run_time=0.8)
        hold_for(self, N, "outer", during=corner_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "inner"))
        st_i = strips("i")
        gap = DashedVMobject(Square(side_length=D, color=PASTEL_WHITE, stroke_width=2).move_to(O + RIGHT * D / 2 + UP * D / 2), num_dashes=16)
        name_a, parts_a = row_parts("a")
        name_i, parts_i = row_parts("i")
        self.play(FadeOut(st_e), FadeOut(twice), *fade_lines("i"), *corner_heat(0.5), run_time=0.5)
        self.play(FadeIn(st_i), Create(gap), FadeIn(name_a), FadeIn(name_i), *corner_heat(0.6), run_time=0.6)
        self.add(parts_a, parts_i)
        self.play(grow["a"].animate.set_value(1.0), grow["i"].animate.set_value(1.0), *corner_heat(1.4), run_time=1.4)
        add_i = Arrow(np.array([x_bar + k_bar * hu["i"], y_rows["i"] - 0.3, 0.0]), np.array([real_x, y_rows["i"] - 0.3, 0.0]),
                      buff=0, color=PASTEL_GREEN, stroke_width=5, max_tip_length_to_length_ratio=0.6, tip_length=0.16)
        psi_i = math_label(rf"\psi_{{\mathrm{{i}}}} = \frac{{+{label_number(real - hu['i'], 2)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}}}{{{label_number(CORNER_H)}\,\mathrm{{m}}}}"
                           rf" = +{label_number(psi['i'], 3)}\,{UNIT_PSI}", np.array([x_name, -1.15, 0.0]),
                           size=BODY_FONT_SIZE, color=colors["i"], edge="left")
        self.play(*corner_heat(1.8), run_time=1.8)
        self.play(FadeOut(VGroup(psi_e, cut_e)), GrowArrow(add_i), *corner_heat(0.35), run_time=0.35)
        self.play(FadeIn(psi_i, shift=RIGHT * 0.1), *corner_heat(0.45), run_time=0.45)
        hold_for(self, N, "inner", during=corner_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "diff"))
        for _n, parts in ((name_e, parts_e), (name_a, parts_a), (name_i, parts_i)):
            for m in parts:
                m.clear_updaters()
        ext_a = _span(O + RIGHT * 0.0 + DOWN * 0.22, O + RIGHT * D + DOWN * 0.22, color=PASTEL_ORANGE)
        ext_b = _span(O + LEFT * 0.22, O + LEFT * 0.22 + UP * D, color=PASTEL_ORANGE)
        ext_lbl = math_label("d", O + LEFT * 0.45 + UP * (D / 2 - 0.07), size=LABEL_FONT_SIZE, color=PASTEL_ORANGE, edge="right")
        ext_twin = math_label("d", O + RIGHT * (D + 0.2) + DOWN * 0.29, size=LABEL_FONT_SIZE, color=PASTEL_ORANGE, edge="left")
        self.play(FadeOut(st_i), FadeOut(gap), *[l.animate.set_stroke(opacity=1.0) for l in lines.values()],
                  *[t.animate.set_opacity(1.0) for t in tags], *corner_heat(0.5), run_time=0.5)
        self.play(*corner_heat(2.9), run_time=2.9)
        self.play(GrowFromCenter(ext_a), GrowFromCenter(ext_b), FadeIn(ext_lbl), FadeIn(ext_twin), *corner_heat(0.8), run_time=0.8)
        self.play(FadeOut(VGroup(psi_i, add_i)), run_time=0.35)
        p_diff = math_panel([
            ("psi", r"\psi_{\mathrm{i}} - \psi_{\mathrm{e}}", PASTEL_WHITE), (None, "=", PASTEL_WHITE), ("u", "U", PASTEL_WHITE),
            (None, r"\cdot", PASTEL_WHITE), ("d", r"2\,d", PASTEL_ORANGE), (None, "=", PASTEL_WHITE),
            (None, rf"{label_number(U_INSULATED, 2)}\,{UNIT_U} \cdot {label_number(2 * CORNER_D, 2)}\,\mathrm{{m}}", PASTEL_WHITE), (None, "=", PASTEL_WHITE),
            (None, rf"{label_number(U_INSULATED * 2 * CORNER_D, 2)}\,{UNIT_PSI}", PASTEL_YELLOW),
        ], edge_buff=1.95)
        self.play(*corner_heat(1.4), run_time=1.4)
        _fly_into(self, stage, "heating.conduction.bridge.fly", p_diff, {"d": ext_lbl}, run_time=1.2)
        hold_for(self, N, "diff", during=corner_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "balcony"))
        plan = VGroup(corner, layer_fills, layer_lines, corner_wool, lines["e"], lines["a"], lines["i"], tags, inside_lbl, outside_lbl, t_dim, t_lbl,
                      ext_a, ext_b, ext_lbl, ext_twin, heads, name_e, name_a, name_i, parts_e, parts_a, parts_i,
                      real_line, real_lbl)
        self.play(FadeOut(plan), FadeOut(p_diff[0]), FadeOut(p_diff[1]), run_time=0.6)

        u_house = 0.45
        k_balcony = 4.0 / u_house
        xi, xo, y_lo, y_hi, y_s0, y_s1 = -4.2, -2.6, -1.9, 2.3, 0.4, 1.2
        slab_x0, slab_x1, air_x0, air_x1 = -6.4, -0.4, -6.4, -0.2
        floor_h = 2.8 * u_house
        house_x1, house_y0, wall_t = 4.0 * u_house, -1.2, 0.4 * u_house
        junction = np.array([house_x1, house_y0 + floor_h, 0.0])
        ridge = house_y0 + 2 * floor_h
        shell = Rectangle(width=2 * house_x1, height=2 * floor_h, stroke_color=PASTEL_WHITE, stroke_width=1.6, fill_color=BRICK, fill_opacity=0.5)
        shell.move_to(np.array([0.0, house_y0 + floor_h, 0.0]))
        rooms = Rectangle(width=2 * house_x1 - 2 * wall_t, height=2 * floor_h - 2 * wall_t, stroke_color=PASTEL_WHITE, stroke_width=1.2,
                          fill_color=semio_color("dark"), fill_opacity=1.0).move_to(shell)
        floor_slab = Rectangle(width=2 * house_x1 - wall_t + 0.6, height=0.08, stroke_color=PASTEL_WHITE, stroke_width=1.2, fill_color=PASTEL_WHITE,
                               fill_opacity=0.5).move_to(np.array([(-house_x1 + wall_t + house_x1 + 0.6) / 2, junction[1], 0.0]))
        roof = Polygon(np.array([-house_x1 - 0.2, ridge, 0.0]), np.array([0.0, ridge + 0.8, 0.0]), np.array([house_x1 + 0.2, ridge, 0.0]),
                       color=PASTEL_WHITE, stroke_width=1.6, fill_opacity=0)
        focus_b = Circle(radius=0.42, color=PASTEL_ORANGE, stroke_width=3).move_to(junction)
        house_b = body_text(tr("House, section", "Wohnhaus im Schnitt"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([0.0, house_y0 - 0.4, 0.0]))
        zoom_b = VGroup(shell, rooms, floor_slab, roof, focus_b)

        t_wall = xo - xi
        edges_b = xi + np.concatenate([[0.0], np.cumsum([share for _n, share in _manim_module.WALL_LAYERS])]) * t_wall
        fill_b = {"plaster": (PLASTER, 0.3), "masonry": (BRICK, 0.45), "insulation": (INSULATION, 0.3), "render": (PLASTER, 0.3)}
        air_in = Rectangle(width=xi - air_x0, height=y_hi - y_lo, stroke_width=0, fill_color=PASTEL_RED, fill_opacity=0.07).move_to(np.array([(xi + air_x0) / 2, (y_hi + y_lo) / 2, 0.0]))
        air_out = Rectangle(width=air_x1 - xo, height=y_hi - y_lo, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.07).move_to(np.array([(xo + air_x1) / 2, (y_hi + y_lo) / 2, 0.0]))
        wall_b = VGroup(*[Rectangle(width=b - a, height=y_hi - y_lo, stroke_width=0, fill_color=fill_b[kind][0], fill_opacity=fill_b[kind][1])
                          .move_to(np.array([(a + b) / 2, (y_hi + y_lo) / 2, 0.0]))
                          for (kind, _share), a, b in zip(_manim_module.WALL_LAYERS, edges_b[:-1], edges_b[1:])])
        wall_lines_b = VGroup(*[Line(np.array([x, y_lo, 0.0]), np.array([x, y_hi, 0.0]), color=PASTEL_WHITE, stroke_width=1.1, stroke_opacity=0.55) for x in edges_b[1:-1]])
        wool_b = _wool(_wool_layout(edges_b[3] - edges_b[2], y_hi - y_lo, seed=9, pocket=(0.03, 0.075), pockets=9.0),
                       (edges_b[2], y_lo), edges_b[3] - edges_b[2], y_hi - y_lo)
        slab_c = np.array([(slab_x0 + slab_x1) / 2, (y_s0 + y_s1) / 2, 0.0])
        slab_base = Rectangle(width=slab_x1 - slab_x0, height=y_s1 - y_s0, stroke_width=0, fill_color=semio_color("dark"), fill_opacity=1.0).move_to(slab_c)
        slab_b = Rectangle(width=slab_x1 - slab_x0, height=y_s1 - y_s0, stroke_color=PASTEL_WHITE, stroke_width=1.4, fill_color=PASTEL_WHITE,
                           fill_opacity=0.22).move_to(slab_c)
        sec_in = body_text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([(air_x0 + xi) / 2, 2.54, 0.0]))
        sec_out = body_text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([(xo + air_x1) / 2, 2.54, 0.0]))
        slab_name = VGroup(body_text(tr("Balcony slab", "Balkonplatte"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE),
                           body_text(tr("reinforced concrete", "Stahlbeton"), font_size=LABEL_FONT_SIZE - 3, color=PASTEL_WHITE)).arrange(DOWN, buff=0.06).move_to(np.array([-1.45, 1.8, 0.0]))
        slab_tag = VGroup(slab_name, Line(np.array([-1.45, 1.55, 0.0]), np.array([-1.45, y_s1 + 0.02, 0.0]), color=PASTEL_WHITE, stroke_width=1.1, stroke_opacity=0.8))
        detail_b = VGroup(air_in, air_out, wall_b, wall_lines_b, wool_b, slab_base, slab_b, sec_in, sec_out, slab_tag)
        tag_rows = [(tr("Interior plaster", "Innenputz"), PASTEL_WHITE, -0.55, 0, -1), (tr("Masonry", "Mauerwerk"), BRICK, -1.0, 1, -1),
                    (tr("Insulation", "Dämmung"), PASTEL_YELLOW, -0.55, 2, 1), (tr("Render", "Außenputz"), PASTEL_WHITE, -1.0, 3, 1)]
        detail_tags = VGroup()
        for text, color, y, i, side in tag_rows:
            target = np.array([(edges_b[i] + edges_b[i + 1]) / 2, y, 0.0])
            at = np.array([xi - 0.35 if side < 0 else xo + 0.35, y, 0.0])
            detail_tags.add(body_text(text, font_size=LABEL_FONT_SIZE - 3, color=color).move_to(at + side * RIGHT * 0.05, aligned_edge=RIGHT if side < 0 else LEFT),
                            Line(at, target, color=color, stroke_width=1.1, stroke_opacity=0.8), Dot(target, radius=0.03, color=color))

        def isotherm(x0: float, color):
            ys = np.linspace(y_lo, y_hi, 48)
            bulge = 0.5 * np.exp(-(((ys - (y_s0 + y_s1) / 2) / 0.55) ** 2))
            return DashedVMobject(VMobject(stroke_width=1.8, stroke_opacity=0.9, color=color).set_points_smoothly(
                [np.array([x0 + b, y, 0.0]) for y, b in zip(ys, bulge)]), num_dashes=40)

        isotherms_b = VGroup(*[isotherm(x0, c) for x0, c in zip((-3.9, -3.5, -3.2, -3.0, -2.8), (PASTEL_RED, PASTEL_ORANGE, PASTEL_YELLOW, PASTEL_CYAN, PASTEL_BLUE))])
        legend = VGroup(
            DashedLine(np.array([-2.3, -1.36, 0.0]), np.array([-1.95, -1.36, 0.0]), color=PASTEL_YELLOW, stroke_width=1.8, dash_length=0.08),
            body_text(tr("Isotherms", "Isothermen"), font_size=LABEL_FONT_SIZE - 3, color=PASTEL_YELLOW).move_to(np.array([-1.85, -1.36, 0.0]), aligned_edge=LEFT),
            Arrow(np.array([-2.3, -1.67, 0.0]), np.array([-1.95, -1.67, 0.0]), buff=0, color=PASTEL_ORANGE, stroke_width=3, tip_length=0.12),
            body_text(tr("Heat flow", "Wärmestrom"), font_size=LABEL_FONT_SIZE - 3, color=PASTEL_ORANGE).move_to(np.array([-1.85, -1.67, 0.0]), aligned_edge=LEFT),
        )

        def curve(points):
            return VMobject().set_points_smoothly([np.array([x, y, 0.0]) for x, y in points])

        wall_paths = _flow_lines([((-5.5, y, 0.0), (-2.4, y, 0.0)) for y in (1.85, -1.55)])
        slab_paths = VGroup(curve([(-6.0, 1.7), (-5.0, 1.15), (-3.5, 1.1), (-2.0, 1.12), (-0.9, 1.1)]), curve([(-6.0, 1.0), (-3.5, 1.0), (-0.8, 1.0)]),
                            curve([(-6.0, 0.8), (-3.5, 0.8), (-0.8, 0.8)]), curve([(-6.0, 0.6), (-3.5, 0.6), (-0.8, 0.6)]),
                            curve([(-6.0, -0.1), (-5.0, 0.5), (-3.5, 0.5), (-2.0, 0.48), (-0.9, 0.5)]))
        l_trk = ValueTracker(0.0)
        bx0, by, k_plan = 0.6, 1.62, 0.7
        grown = lambda: max(0.001, k_plan * l_trk.get_value())
        strip = always_redraw(lambda: VGroup(
            Rectangle(width=grown(), height=1.3 * k_plan, stroke_width=1.4, stroke_color=PASTEL_WHITE, fill_color=PASTEL_WHITE, fill_opacity=0.22).move_to(np.array([bx0 + grown() / 2, by - 0.65 * k_plan, 0.0])),
            Line(np.array([bx0, by, 0.0]), np.array([bx0 + grown(), by, 0.0]), color=PASTEL_ORANGE, stroke_width=7)))
        plan_wall = VGroup(Rectangle(width=6.05, height=0.3, stroke_width=1.2, stroke_color=PASTEL_WHITE, fill_color=BRICK, fill_opacity=0.4).move_to(np.array([bx0 + 2.85, by + 0.16, 0.0])),
                           body_text(tr("Exterior wall", "Außenwand"), font_size=LABEL_FONT_SIZE - 3, color=PASTEL_WHITE).move_to(np.array([bx0 + 2.85, by + 0.16, 0.0])))
        strip_lbl = VGroup(body_text(tr("Balcony, plan view", "Balkon, Draufsicht"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([bx0 - 0.17, by + 0.62, 0.0]), aligned_edge=LEFT), plan_wall)
        l_span = always_redraw(lambda: _span((bx0, by - 1.2, 0.0), (bx0 + grown(), by - 1.2, 0.0), color=PASTEL_ORANGE))
        l_read = math_readout(lambda: rf"l = {label_number(l_trk.get_value(), 1)}\,\mathrm{{m}}",
                              lambda: np.array([bx0 + 0.5 * k_plan * max(l_trk.get_value(), 2.0), by - 1.68, 0.0]),
                              size=BODY_FONT_SIZE, color=PASTEL_ORANGE, edge="center")
        chi_read = math_readout(lambda: rf"\psi \cdot l = {label_number(BALCONY_PSI, 1)}\,{UNIT_PSI} \cdot "
                                        rf"{label_number(l_trk.get_value(), 1)}\,\mathrm{{m}} = {label_number(BALCONY_PSI * l_trk.get_value(), 1)}\,{UNIT_H}",
                                np.array([bx0, -0.95, 0.0]), color=PASTEL_YELLOW, edge="left")

        def bridge_heat(rt):
            return [_heat_flow([(slab_paths, PASTEL_ORANGE, PASTEL_BLUE), (wall_paths, PASTEL_ORANGE, PASTEL_BLUE)], rt, period=1.9, waves=4, radius=0.065)]

        self.play(FadeIn(zoom_b), FadeIn(house_b), run_time=0.8)
        self.play(Create(focus_b), run_time=0.5)
        self.play(FadeOut(house_b, rate_func=squish_rate_func(smooth, 0.0, 0.4)), FadeOut(zoom_b, rate_func=squish_rate_func(smooth, 0.1, 0.6)),
                  FadeIn(detail_b, target_position=junction, scale=1 / k_balcony), run_time=1.4)
        self.remove(zoom_b)
        self.play(FadeIn(detail_tags), FadeIn(isotherms_b), FadeIn(legend), FadeIn(strip_lbl), *bridge_heat(0.7), run_time=0.7)
        self.play(*bridge_heat(3.0), run_time=3.0)
        self.add(strip, l_span, l_read, chi_read)
        self.play(l_trk.animate.set_value(BALCONY_L), *bridge_heat(3.0), run_time=3.0)
        hold_for(self, N, "balcony", during=bridge_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "methods"))
        for m in (strip, l_span, l_read, chi_read):
            m.clear_updaters()
        n_corners = 4
        corner_sum = n_corners * CORNER_H * PSI_E
        psi_sum = corner_sum + BALCONY_PSI * BALCONY_L
        x_t, x_v = 1.0, 6.6
        entry = lambda text, src, value, y, color: VGroup(body_text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([x_t, y + 0.44, 0.0]), aligned_edge=LEFT),
                                                         math_label(src, np.array([x_t, y - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="left"),
                                                         math_label(value, np.array([x_v, y - 0.07, 0.0]), size=BODY_FONT_SIZE, color=color, edge="right"))
        corners_row = entry(tr("four outer corners", "vier Außenecken"), rf"{n_corners} \cdot {label_number(CORNER_H)}\,\mathrm{{m}} \cdot \left({label_number(PSI_E, 2)}\,{UNIT_PSI}\right)",
                            rf"{label_number(corner_sum, 1)}\,{UNIT_H}", 1.75, PASTEL_BLUE)
        balcony_row = entry(tr("balcony slab", "Balkonplatte"), rf"{label_number(BALCONY_PSI, 1)}\,{UNIT_PSI} \cdot {label_number(BALCONY_L)}\,\mathrm{{m}}",
                            rf"+{label_number(BALCONY_PSI * BALCONY_L, 1)}\,{UNIT_H}", 0.75, PASTEL_ORANGE)
        sum_rule = Line(np.array([x_t, 0.3, 0.0]), np.array([x_v, 0.3, 0.0]), color=P_PRIMARY, stroke_width=1.4)
        sum_line = math_label(rf"\Sigma\,\psi_{{k}}\,l_{{k}} = {label_number(psi_sum, 1)}\,{UNIT_H}", np.array([x_v, -0.15, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="right")
        self.play(FadeOut(VGroup(detail_b, detail_tags, isotherms_b, legend, strip, strip_lbl, l_span, l_read)),
                  stage.transition("heating.conduction.psi.chi-to-sum", source=chi_read, target=balcony_row), run_time=0.9)
        self.play(Indicate(balcony_row[1], color=PASTEL_YELLOW, scale_factor=1.05), run_time=1.0)
        self.wait(1.3)
        self.play(FadeIn(corners_row, shift=DOWN * 0.1), run_time=0.8)
        self.wait(0.9)
        self.play(Create(sum_rule), FadeIn(sum_line), run_time=0.7)
        p_det = math_panel([
            ("h", r"H_{\mathrm{T}}", PASTEL_WHITE), (None, "=", PASTEL_WHITE), ("ua", r"\Sigma\,U_{i}A_{i}", PASTEL_ORANGE),
            (None, "+", PASTEL_WHITE), ("psi", r"\Sigma\,\psi_{k}\,l_{k}", PASTEL_YELLOW), (None, rf"\quad[H_{{\mathrm{{T}}}}] = {UNIT_H}", PASTEL_WHITE),
        ], edge_buff=1.96)
        sum_term = math_label(r"\Sigma\,\psi_{k}\,l_{k}", np.array([sum_line.get_left()[0], -0.15, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="left")
        _fly_into(self, stage, "heating.conduction.psi.fly", p_det, {"psi": sum_term}, run_time=1.2)
        base_y, k_h = 0.0, 0.0162
        cols_x = (-5.1, -1.7, 1.7, 5.1)
        adds = (0.0, psi_sum, DU_WB[0] * ENVELOPE_AREA, DU_WB[1] * ENVELOPE_AREA)
        heads_b = [tr(r"\text{without thermal bridges}", r"\text{ohne Wärmebrücken}"), r"+\,\Sigma\,\psi_{k}\,l_{k}",
                   rf"+\,{label_number(DU_WB[0], 2)}\,{UNIT_U} \cdot A", rf"+\,{label_number(DU_WB[1], 2)}\,{UNIT_U} \cdot A"]
        notes_b = ["", tr("detailed", "detailliert"), tr("flat rate, no proof", "pauschal, ohne Nachweis"), tr("flat rate, Suppl. 2", "pauschal, nach Bbl. 2")]
        grow_b = [ValueTracker(0.0) for _ in cols_x]
        add_b = [ValueTracker(0.0) for _ in cols_x]
        labels_b = VGroup(*[math_label(tex, np.array([x, base_y - 0.32, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_WHITE)
                            for x, tex in zip(cols_x, heads_b)])
        notes_vg = VGroup(*[body_text(t, font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY).move_to(np.array([x, base_y - 0.8, 0.0]))
                            for x, t in zip(cols_x, notes_b) if t])

        def col_height(i: int) -> float:
            return k_h * (H_T * grow_b[i].get_value() + adds[i] * add_b[i].get_value())

        base_bars = [always_redraw(lambda i=i, x=x: Rectangle(width=1.1, height=max(0.001, k_h * H_T * grow_b[i].get_value()),
                                                              stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.75)
                                   .move_to(np.array([x, base_y, 0.0]), aligned_edge=DOWN)) for i, x in enumerate(cols_x)]
        add_bars = [always_redraw(lambda i=i, x=x: Rectangle(width=1.1, height=max(0.001, k_h * adds[i] * add_b[i].get_value()),
                                                             stroke_width=0, fill_color=PASTEL_YELLOW, fill_opacity=0.85)
                                  .move_to(np.array([x, base_y + k_h * H_T * grow_b[i].get_value(), 0.0]), aligned_edge=DOWN))
                    for i, x in enumerate(cols_x) if adds[i] > 0]
        tops = [math_readout(lambda i=i: (r"\left(" if adds[i] > 0 else "") + rf"{label_number(H_T * grow_b[i].get_value(), 1)}"
                                         + (rf" + {label_number(adds[i] * add_b[i].get_value(), 1)}\right)" if adds[i] > 0 else "")
                                         + r"\,\frac{\mathrm{W}}{\mathrm{K}}",
                             lambda i=i, x=x: np.array([x, base_y + col_height(i) + 0.27, 0.0]),
                             size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="center")
                for i, x in enumerate(cols_x)]
        self.play(FadeIn(labels_b[:2]), FadeIn(notes_vg[0]), run_time=0.5)
        self.add(base_bars[0], base_bars[1], add_bars[0], tops[0], tops[1])
        self.play(grow_b[0].animate.set_value(1.0), grow_b[1].animate.set_value(1.0), run_time=1.2)
        self.play(add_b[1].animate.set_value(1.0), run_time=0.8)
        hold_for(self, N, "methods")

        caption = swap_caption(self, caption, subtitle_text(N, "pauschal"))
        p_flat = math_panel([
            ("h", r"H_{\mathrm{T}}", PASTEL_WHITE), (None, "=", PASTEL_WHITE), ("ua", r"\Sigma\,U_{i}A_{i}", PASTEL_ORANGE),
            (None, "+", PASTEL_WHITE), ("du", r"\Delta U_{\mathrm{WB}} \cdot A", PASTEL_YELLOW), (None, rf"\quad[H_{{\mathrm{{T}}}}] = {UNIT_H}", PASTEL_WHITE),
        ], edge_buff=1.96)
        self.play(FadeOut(VGroup(corners_row, balcony_row, sum_rule, sum_line)), run_time=0.35)
        _drop_panel(self, p_det, run_time=0.35)
        self.play(FadeIn(p_flat[0]), Create(p_flat[1]), FadeIn(labels_b[2:]), FadeIn(notes_vg[1:]), run_time=0.55)
        self.add(base_bars[2], base_bars[3], add_bars[1], add_bars[2], tops[2], tops[3])
        self.play(grow_b[2].animate.set_value(1.0), grow_b[3].animate.set_value(1.0), run_time=1.2)
        ring = highlight_param(p_flat[2], "du", color=PASTEL_YELLOW)
        self.play(Create(ring), run_time=0.5)
        self.wait(1.5)
        self.play(add_b[2].animate.set_value(1.0), run_time=1.4)
        self.wait(0.5)
        self.play(add_b[3].animate.set_value(1.0), run_time=1.4)
        hold_for(self, N, "pauschal")

        caption = swap_caption(self, caption, subtitle_text(N, "result"))
        level = DashedLine(np.array([cols_x[0] - 0.75, base_y + k_h * H_T, 0.0]), np.array([cols_x[-1] + 0.75, base_y + k_h * H_T, 0.0]), color=PASTEL_WHITE, stroke_width=1.8, dash_length=0.1).set_z_index(4)
        self.wait(1.4)
        self.play(LaggedStart(*[Indicate(bar.copy(), color=PASTEL_WHITE, scale_factor=1.0, remover=True) for bar in add_bars[1:]], lag_ratio=0.9), run_time=3.2)
        self.wait(1.0)
        self.play(Create(level), run_time=1.6)
        hold_for(self, N, "result")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
