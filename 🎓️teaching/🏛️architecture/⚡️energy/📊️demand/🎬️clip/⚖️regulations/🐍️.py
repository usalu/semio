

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
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
body_text = _manim_module.body_text
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
window_card = _manim_module.window_card
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
chip = _manim_module.chip
note_line = _manim_module.note_line
labeled_axes = _manim_module.labeled_axes
stacked_bar = _manim_module.stacked_bar
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
cross_mark = _manim_module.cross_mark
dim_arrow = _manim_module.dim_arrow
smooth_path = _manim_module.smooth_path
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
highlight_param = _manim_module.highlight_param
in_place = _manim_module.in_place
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
window_glyph = _manim_module.window_glyph
emphasize_casement = _manim_module.emphasize_casement
staffage = _manim_module.staffage
furnish = _manim_module.furnish
furnish_house = _manim_module.furnish_house
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
sun_glyph = _manim_module.sun_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
thermometer_glyph = _manim_module.thermometer_glyph
clock_glyph = _manim_module.clock_glyph
cloud_glyph = _manim_module.cloud_glyph
weather_cloud = _manim_module.weather_cloud
card_grid = _manim_module.card_grid
stat_card = _manim_module.stat_card
_scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
daylight, glow, warm_top, border_pulse, ground_band = _scenery.daylight, _scenery.glow, _scenery.warm_top, _scenery.border_pulse, _scenery.ground_band

_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
_recap = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🔁️recap.🐍️")
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Regelwerk & Klimadaten"

LOSS_BLUE = semio_color("secondary")
SOLAR_YELLOW = semio_color("warning")
ETA_GREEN = semio_color("success")
DEMAND_RED = semio_color("primary")
SURPLUS_TAN = semio_color("info")

MONTHS = ("J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D")


#region Climate model
# One schematic year drives every beat of this chapter, so the same weather that
# fills the monthly balance in Beat 2 is what Beat 3 draws and Beat 4 integrates.
# Monthly mean outdoor temperature and relative global irradiation, DWD
# test-reference-year shape for a central-German site — the shape, not a
# certified data row; it reproduces G_{t,20/15} = 3500 Kd/a of the running example.
THETA_E = (0.00, 2.40, 5.15, 9.65, 13.85, 17.05, 18.65, 18.25, 14.45, 9.85, 5.05, 1.85)
IRRADIATION = (0.10, 0.18, 0.33, 0.50, 0.66, 0.70, 0.68, 0.60, 0.42, 0.25, 0.12, 0.08)
IRRADIATION_PEAK = 0.70
IRRADIATION_FULL_KWH = 220.0
# Irradiation of one heating period on a vertical façade in kWh/m², the reference
# values of the heating-period method of DIN V 4108-6 (south 270, north 100).
HEATING_PERIOD_SUN = {"south": 270.0, "north": 100.0}
# Heating months October to April of the schematic year: the horizontal irradiation
# scaled so that every façade reaches its heating-period value.
FACADE_SHARE = {key: total / (IRRADIATION_FULL_KWH * sum(IRRADIATION[i] for i in (9, 10, 11, 0, 1, 2, 3))) for key, total in HEATING_PERIOD_SUN.items()}
# Annual heating demand of the running example, the value the 🧮️calculation clip of the heating video arrives at.
ANNUAL_DEMAND = 11500

THETA_I = 20.0
THETA_HG = 15.0
THETA_LO, THETA_HI = -4.0, 22.0
DAYS_PER_MONTH = 365.0 / 12.0

# Monthly irradiation on the example façade in kWh/m²: January, April and July are the
# values of the recap clip, the months between them are schematic.
FACADE_SUN = (_recap.I_S_JAN, 38.0, 55.0, _recap.I_S, 66.0, 64.0, _recap.I_S_JUL, 52.0, 50.0, 42.0, 28.0, 20.0)
# Losses and gains of the recap house at 20 °C indoors, all relative to the losses of January.
LOSS_SHAPE = tuple(_recap.loss_kwh(THETA_I - t) / _recap.Q_L_JAN for t in THETA_E)
GAIN_SHAPE = tuple((_recap.solar_kwh(i) + _recap.Q_INTERN) / _recap.Q_L_JAN for i in FACADE_SUN)


def _usable(gain: float, loss: float, theta: float) -> float:
    """🔋 Usable gains η · Q_g (DIN V 4108-6, 6.5); above the heating limit there is no heating and the gains cover the whole loss."""
    return min(gain, loss) if theta >= THETA_HG else _recap.eta_heat(gain / loss) * gain


USABLE_SHAPE = tuple(map(_usable, GAIN_SHAPE, LOSS_SHAPE, THETA_E))
ETA_SHAPE = tuple(u / g for u, g in zip(USABLE_SHAPE, GAIN_SHAPE))
REST_SHAPE = tuple(l - u for l, u in zip(LOSS_SHAPE, USABLE_SHAPE))
UNUSED_SHAPE = tuple(g - u for g, u in zip(GAIN_SHAPE, USABLE_SHAPE))
REST_MONTHS = tuple(i for i, t in enumerate(THETA_E) if t < THETA_HG)


def _catmull(series, m: float) -> float:
    """〰️ Smooth periodic value of a monthly series at month position ``m`` (month ``i`` is centred on ``i + 0.5``)."""
    n = len(series)
    u = (m - 0.5) % n
    i = int(np.floor(u))
    f = u - i
    p0, p1, p2, p3 = (series[(i + k) % n] for k in (-1, 0, 1, 2))
    return float(0.5 * (2 * p1 + (p2 - p0) * f + (2 * p0 - 5 * p1 + 4 * p2 - p3) * f ** 2
                        + (3 * p1 - p0 - 3 * p2 + p3) * f ** 3))


def _theta_norm(theta: float) -> float:
    return (theta - THETA_LO) / (THETA_HI - THETA_LO)


def _degree_days(reach: float, shift: float = 0.0) -> float:
    """🌡️ Gradtagszahl G_{t,20/15} in Kd/a: the sum of θ_i − θ_e over the days below the heating limit, swept up to ``reach`` months."""
    xs = np.linspace(0.0, reach, max(3, int(reach * 40) + 1))
    deficit = np.array([THETA_I - t if (t := _catmull(THETA_E, x) + shift) < THETA_HG else 0.0 for x in xs])
    return float(np.sum(0.5 * (deficit[1:] + deficit[:-1]) * np.diff(xs)) * DAYS_PER_MONTH)
#endregion


#region DIN citation
def _din_ref(text: str, title=None):
    """📖 Standards citation for the beat in the top-right corner, flowed into lines that stay right of the beat title."""
    room = config.frame_width / 2 - 0.30 - (title.get_right()[0] + 0.30) if title is not None else 9.0

    def line(content: str):
        return body_text(content, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)

    lines = []
    for part in text.replace("\n", " · ").split(" · "):
        if lines and line(f"{lines[-1]} · {part}").width <= room:
            lines[-1] += f" · {part}"
        else:
            lines.append(part)
    ref = VGroup(*[line(content) for content in lines]).arrange(DOWN, buff=0.06, aligned_edge=RIGHT)
    if ref.width > room:
        ref.scale_to_fit_width(room)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs

CHART_ORIGIN = (-1.70, -0.95, 0.0)
CHART_W, CHART_H = 7.00, 3.05
HOUSE_S = 0.84
HOUSE_C = np.array([-3.95, CHART_ORIGIN[1] + 1.32 * HOUSE_S, 0.0])
SUN_C = np.array([-6.45, 1.62, 0.0])
SUN_LOW_X = -6.72
LANE_OPACITY = 0.045
SUN_LOW_ELEVATION = 20.0
THERMO_X = -6.75
CLOCK_C = np.array([-2.62, 2.22, 0.0])
CLOCK_R = 0.30
LEGEND_Y = 2.34
NOTE_Y = -1.85
LAW_X, LAW_W = -3.38, 6.85
SUB_W = 0.20
SUB_DX = 0.105
CHART_BAR_INSET = 0.10
CHART_Y_SCALE = 0.90
CENTER_DX = -1.8


#region Climate chart
class BarPulse(Indicate):
    """📶 ``Indicate`` for bars standing on an axis — the bars light up with a bright edge and a fuller colour while every corner stays on its month and on the baseline, so a pulse never changes a value.

    @see https://docs.manim.community/en/stable/reference/manim.animation.indication.Indicate.html
    """

    def create_target(self):
        target = self.mobject.copy()
        for bar in target.family_members_with_points():
            bar.set_fill(self.color, opacity=max(0.6, float(bar.get_fill_opacity())))
            bar.set_stroke(P_WHITE, width=3.0, opacity=1.0)
        return target


def _credit(bar, goal):
    """🏦 Credit an upright bar to another month: it goes out where it stands before ``goal`` lights up in its place, so nothing crosses the months between."""
    return Succession(FadeOut(bar), FadeIn(goal))


def _month_ticks(axes, *, color=P_WHITE, y_offset=-0.28):
    """🗓️ Twelve single-letter month labels under an axis, evenly spaced."""
    labels = VGroup()
    for i, name in enumerate(MONTHS):
        label = body_text(name, font_size=LABEL_FONT_SIZE - 3, color=color)
        label.set_opacity(0.8)
        label.move_to(axes["pt"](_month_center_fx(i), 0) + UP * y_offset)
        labels.add(label)
    return labels


def _chart(y_latex: str, *, ticks=(), color=P_WHITE, dx: float = 0.0):
    """📐 Month axes with a typeset unit label, optional tick numerals and faint level lines.

    ``ticks`` are ``(axis fraction, numeral)``; ``dx`` places the chart left of its house position, and
    ``chart["pt"]`` follows every later ``_slide`` so new marks always land on the moved axes.
    """
    axes = labeled_axes((CHART_ORIGIN[0] + dx, CHART_ORIGIN[1], 0.0), x_len=CHART_W, y_len=CHART_H, color=P_WHITE)
    months = _month_ticks(axes)
    lanes = VGroup(*[Rectangle(width=0.94 * CHART_W * (_month_fx(1.0) - _month_fx(0.0)), height=CHART_H, stroke_width=0, fill_color=P_WHITE,
                               fill_opacity=LANE_OPACITY).move_to(axes["pt"](_month_center_fx(i), 0.5)) for i in range(12)]).set_z_index(-3)
    numerals = VGroup()
    levels = VGroup()
    for frac, text in ticks:
        n = math_label(text, size=LABEL_FONT_SIZE, color=color)
        n.next_to(axes["pt"](0.0, frac), LEFT, buff=0.12)
        numerals.add(n)
        levels.add(DashedLine(axes["pt"](0.0, frac), axes["pt"](1.0, frac), color=P_WHITE, stroke_width=1.2,
                              stroke_opacity=0.16, dash_length=0.12))
    unit = math_label(y_latex, size=LABEL_FONT_SIZE, color=color)
    unit.move_to(np.array([axes["origin"][0], LEGEND_Y, 0.0]), aligned_edge=LEFT)
    group = VGroup(lanes, axes["group"], levels, numerals, unit)
    chart = {"axes": axes, "months": months, "group": group, "levels": levels, "numerals": numerals,
             "unit": unit, "lanes": lanes, "offset": np.zeros(3)}
    chart["pt"] = lambda fx, fy: axes["pt"](fx, fy) + chart["offset"]
    return chart


def _slide(scene, chart, mobs, dx: float):
    """↔️ Slide the chart and all its finished marks sideways as one picture; marks not on screen yet are moved unseen, and marks built afterwards follow the new axes.

    A group counts as on screen as soon as one of its parts is, because a highlight of single bars leaves the bars in the scene and their group out of it.
    """
    chart["offset"] = chart["offset"] + RIGHT * dx
    present = set(map(id, scene.get_mobject_family_members()))
    shown = [m for m in mobs if any(id(part) in present for part in m.get_family())]
    for m in mobs:
        if all(m is not seen for seen in shown):
            m.shift(RIGHT * dx)
    scene.add(*shown)
    return [m.animate.shift(RIGHT * dx) for m in shown]


def _right_axis(chart, y_latex: str, ticks, color):
    """➡️ Second value axis on the right edge of the chart, in its own colour."""
    pt = chart["pt"]
    line = Line(pt(1.0, 0.0), pt(1.0, 1.0), color=color, stroke_width=2.0, stroke_opacity=0.7)
    numerals = VGroup(*[math_label(text, size=LABEL_FONT_SIZE, color=color).next_to(pt(1.0, frac), RIGHT, buff=0.12)
                        for frac, text in ticks])
    unit = math_label(y_latex, size=LABEL_FONT_SIZE, color=color)
    unit.move_to(np.array([pt(1.0, 0.0)[0] + 0.55, LEGEND_Y, 0.0]), aligned_edge=RIGHT)
    return VGroup(line, numerals, unit)


def _month_fx(x: float) -> float:
    """📍 Axis fraction of month position ``x`` in 0…12 — bars, curve points, cursor and month letters all share this one inset time axis."""
    half = max(SUB_DX + SUB_W / 2, 0.21)
    pad = (half + CHART_BAR_INSET) / CHART_W
    return pad + (1.0 - 2.0 * pad) * x / 12.0


def _month_center_fx(i: int) -> float:
    """📍 Axis fraction of month ``i``'s column centre — inset so paired half-bars stay inside the axes."""
    return _month_fx(i + 0.5)


def _cell(chart, i: int, side: int, lo: float, hi: float, color, *, opacity=0.85, fill=True, stroke=1.0):
    """▮ One month column between two axis fractions; ``side`` −1 / +1 picks the sink / source half, 0 the full slot.

    Heights are scaled by ``CHART_Y_SCALE`` and centres by ``_month_center_fx`` so every bar corner stays inside the
    white L-axes.
    """
    width = SUB_W if side else 0.42
    base = chart["pt"](_month_center_fx(i), lo * CHART_Y_SCALE)
    height = max(0.01, (hi - lo) * CHART_H * CHART_Y_SCALE)
    rect = Rectangle(width=width, height=height, color=color, fill_color=color,
                     fill_opacity=opacity if fill else 0.10, stroke_width=stroke)
    return rect.move_to(base + RIGHT * side * SUB_DX + UP * height / 2)


def _layer(chart, month, base: float, cells, *, side: int, color, opacity=0.85, fill=True, stroke=1.0):
    """📊 Month columns that rise as the year cursor passes them — a layer of ``(lo, hi)`` cells, one per month or ``None``."""
    def build():
        reach = month.get_value() - base
        group = VGroup()
        for i, cell in enumerate(cells):
            f = float(np.clip(reach - i, 0.0, 1.0))
            if cell is None or f <= 0.0:
                continue
            lo, hi = cell
            group.add(_cell(chart, i, side, lo, lo + (hi - lo) * f, color, opacity=opacity, fill=fill, stroke=stroke))
        return group

    return always_redraw(build)


def _trace(chart, month, base: float, fn, color, *, width=3.0, dots=False):
    """✏️ Curve ``fn(month position) → axis fraction`` drawn up to the year cursor, with a dot per month once passed."""
    def build():
        reach = float(np.clip(month.get_value() - base, 0.0, 12.0))
        group = VGroup()
        if reach > 0.02:
            xs = np.linspace(0.0, reach, max(3, int(reach * 10) + 1))
            line = VMobject(color=color, stroke_width=width)
            line.set_points_as_corners([chart["pt"](_month_fx(x), fn(x)) for x in xs])
            group.add(line)
        if dots:
            for i in range(12):
                if reach >= i + 0.5:
                    group.add(Dot(chart["pt"](_month_center_fx(i), fn(i + 0.5)), radius=0.055, color=color))
        return group

    return always_redraw(build)


def _curve(chart, fn, color, *, width=3.0, opacity=1.0):
    """📈 Finished smooth curve ``fn(month position) → axis fraction`` over the whole year."""
    xs = np.linspace(0.0, 12.0, 121)
    line = VMobject(color=color, stroke_width=width, stroke_opacity=opacity)
    line.set_points_as_corners([chart["pt"](_month_fx(x), fn(x)) for x in xs])
    return line


def _shade(trace, level: float):
    """🌗 Dim or restore a finished trace — its line by stroke, its month dots as a whole."""
    return [part.animate.set_opacity(level) if isinstance(part, Dot) else part.animate.set_stroke(opacity=level) for part in trace]


def _cursor(chart, month, base: float):
    """📍 Dashed year cursor on the chart, following the month tracker."""
    def build():
        x = _month_fx(float(np.clip(month.get_value() - base, 0.0, 12.0)))
        return DashedLine(chart["pt"](x, 0.0), chart["pt"](x, 1.0), color=P_WHITE, stroke_width=1.6,
                          stroke_opacity=0.5, dash_length=0.1)

    return always_redraw(build)


def _legend(entries, dx: float = 0.0, instead=None):
    """🗝️ Colour swatch plus typeset symbol per entry, laid out on one row above the chart, right of the unit; shown entry by entry. ``instead`` maps an entry to the one whose place it takes over, so the row never shows a colour that is not in the chart."""
    instead = instead or {}
    items = {}
    shared = {}
    for key, color, latex, filled in entries:
        swatch = Square(side_length=0.17, color=color, stroke_width=2.0, fill_color=color,
                        fill_opacity=0.85 if filled else 0.10)
        label = body_text(latex[1:], font_size=LABEL_FONT_SIZE, color=color) if latex.startswith("=") \
            else math_label(latex, size=LABEL_FONT_SIZE, color=color)
        items[key] = VGroup(swatch, label.next_to(swatch, RIGHT, buff=0.10))
        if key in instead:
            shared[instead[key]] = key
    slots = [VGroup(item, items[shared[key]].move_to(item, aligned_edge=LEFT)) if key in shared else item
             for key, item in items.items() if key not in instead]
    row = VGroup(*slots).arrange(RIGHT, buff=0.32, center=False)
    row.move_to(np.array([CHART_ORIGIN[0] + dx + CHART_W, LEGEND_Y, 0.0]), aligned_edge=RIGHT)
    return items


def _gauge(symbol: str, *, color, length=1.9, thickness=0.32):
    """📏 0–1 gauge driven by a tracker, with a typeset symbol instead of plain text."""
    g = meter("x", length=length, thickness=thickness, color=color, vertical=True)
    g["group"].remove(g["label"])
    tracker = ValueTracker(0.0)
    bind_meter(g, tracker)
    tag = math_label(symbol, size=BODY_FONT_SIZE, color=color)
    g["tracker"] = tracker
    g["tag"] = tag
    g["group"] = VGroup(g["track"], g["fill"], tag)
    return g
#endregion


#region House stage
def _stand(floor_y: float, room_h: float, x: float):
    """🧍 Breathing thermal occupant at true scale — 1.75 m in a 2.5 m storey is 70 % of the clear height, feet on the slab's top edge."""
    cast = "shared-person-winter"
    return staffage_motion(cast, unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]))


def _lamp(top, height: float):
    """💡 Thermal pendant lamp hanging from ``top`` and ``height`` long, with its bulb point for the heat ripples."""
    cast = "shared-lamp-winter"
    group = staffage(cast, unit=height / staffage_height(cast))
    group.shift(top - group.get_top())
    return {"group": group, "bulb": Point(group.get_bottom() + UP * 0.2 * height)}


def _loss_arrows(anchors, level_fn, *, reach: float = 0.8):
    """🔵 Heat-loss arrows through the envelope — each starts just inside the element it crosses and its length follows ``level_fn() ∈ [0, 1]``, so a cold month reads as long arrows and a warm one as none."""
    def build():
        level = float(np.clip(level_fn(), 0.0, 1.0))
        if level < 0.06:
            return VGroup()
        return VGroup(*[Arrow(at - out * 0.24, at + out * (0.14 + reach * level), buff=0, color=LOSS_BLUE, stroke_width=4.0,
                              tip_length=0.14, max_tip_length_to_length_ratio=1.0, max_stroke_width_to_length_ratio=100)
                        for at, out in anchors])

    return always_redraw(build)


def _north_window(hs):
    """🧭 Cut a north-facing aperture through the solid exterior wall."""
    br, t = hs["bottom_right"], hs["wall"]
    sill, lintel = hs["windows"][1]["sill"], hs["windows"][1]["lintel"]
    inner_top, outer_top = hs["roof_wall_tops"]["right"]
    lower = section_material(Rectangle(width=t, height=sill - br[1])).move_to(
        np.array([br[0] - t / 2, (br[1] + sill) / 2, 0.0]))
    upper = section_material(Polygon(np.array([br[0] - t, lintel, 0.0]), np.array([br[0], lintel, 0.0]), outer_top, inner_top))
    pieces = VGroup(lower, upper)
    hs["wall_right"].become(pieces)
    hs["construction"].submobjects[3] = VGroup(
        _manim_module.construction_layers((br[0] - t, br[0], br[1], sill), _manim_module.WALL_LAYERS, "left"),
        _manim_module.wall_polygon_layers(br[0] - t, br[0], lintel, float(inner_top[1]), float(outer_top[1]), _manim_module.WALL_LAYERS))
    glass = emphasize_casement(window_glyph(float(br[0] - t / 2), sill, lintel, depth=0.42 * HOUSE_S, wall=t, inward=-1),
                               color=P_CYAN)
    hs["windows"].append(glass)
    hs["window_group"].add(glass["group"])
    return glass


def _ground(hs, reach: float = 0.34):
    """🟫 Set the house on a strip of ground that is drawn and leaves together with it."""
    hs["group"].add(ground_band(float(hs["bottom_left"][0]) - reach, float(hs["bottom_right"][0]) + reach, float(hs["floor"].get_bottom()[1]), 0.14))


def _stage(*, north=False, with_radiator=False):
    """🏠 The Physical Fundamentals house with its weather: sun and straight rays, outdoor thermometer, loss streams,
    occupant, lamp and — for the heating limit — a radiator.

    Every effect follows one of the ``lvl`` trackers and starts switched off (``k`` scales the loss streams, ``sk``
    the sun), so a beat brings in exactly the effect the current clause explains.
    """
    hs = detail_house_windows(house_section(HOUSE_C, HOUSE_S))
    _ground(hs)
    bl = hs["bottom_left"]
    lo, up = hs["windows"]
    floor_y, level_y = float(bl[1]), float(hs["level_1"].get_center()[1])
    x0 = float(bl[0])
    glass_n = _north_window(hs) if north else None

    person = _stand(floor_y, hs["w_height"] / 2, x0 + 1.75)
    lamp = _lamp(np.array([x0 + 1.05, float(hs["level_1"].get_bottom()[1]), 0.0]), 0.26)
    unit = room_metre(hs["w_height"] / 2)
    edge = float(hs["x_r"]) - (0.42 * HOUSE_S + 0.1 if north else 0.1 * unit)
    shelf = furnish("ventilation-furnishing-bookshelf", unit, float(hs["level_1"].get_top()[1]), right=edge)
    reader = furnish("ventilation-need-reader-upright", unit, float(hs["level_1"].get_top()[1]), right=float(shelf.get_left()[0]) - 0.45 * unit, mirror=True)
    upstairs = VGroup(shelf, reader)
    sun = sun_glyph(SUN_C).scale(0.42)
    therm = thermometer_glyph(np.array([THERMO_X, -0.80, 0.0]), height=1.30, color=P_BLUE, level=0.4)
    target = np.mean([[w["outer"], w["center"][1], 0.0] for w in (lo, up)], axis=0)
    beams = lambda sky: daylight(hs, _sun_at(target, sky)[1], (0.05, -0.05, -0.15), reach=float(np.linalg.norm(target - _sun_at(target, sky)[0])))
    rays = [beams(1.0)]

    left, up_out = np.array([-1.0, 0.0, 0.0]), np.array([hs["roof_peak"][1] - hs["eave_left"][1], hs["roof_peak"][0] - hs["eave_left"][0], 0.0])
    out = np.array([-up_out[0], up_out[1], 0.0]) / np.linalg.norm(up_out)
    slope = [hs["eave_left"] + (hs["roof_peak"] - hs["eave_left"]) * u for u in (0.45, 0.78)]
    faces = [(np.array([x0, y, 0.0]), left) for y in (lo["center"][1], up["center"][1], HOUSE_C[1] - 0.19 * HOUSE_S)]
    lvl = {k: ValueTracker(v) for k, v in
           (("loss", 0.0), ("sun", 0.0), ("heat", 0.0), ("eta", 1.0), ("k", 0.0), ("sk", 0.0), ("sky", 1.0))}
    flows = [_loss_arrows([*faces, *[(at, out) for at in slope]], lambda: lvl["loss"].get_value()),
             glow(hs, [warm_top(person), warm_top(reader)], [lamp["bulb"].get_center() + DOWN * 0.04], reach=0.34)]

    drawn = {"sun": 1.0, "rays": rays[0], "sky": 1.0}

    def sun_tick(g):
        sky = lvl["sky"].get_value()
        g.shift(_sun_at(target, sky)[0] - _sun_at(target, drawn["sun"])[0])
        drawn["sun"] = sky
        g[0].set_fill(opacity=0.35 + 0.65 * lvl["sun"].get_value())

    def ray_tick(line, part, k, share):
        sky = lvl["sky"].get_value()
        if sky != drawn["sky"]:
            drawn.update(rays=beams(sky), sky=sky)
        line.set_points(drawn["rays"][part][k].points).set_stroke(opacity=share * (0.45 + 0.55 * lvl["sun"].get_value()))

    sun.add_updater(sun_tick)
    for part, share in (("out", 0.95), ("in", 0.5)):
        for k, ray in enumerate(rays[0][part]):
            ray.add_updater(lambda line, part=part, k=k, share=share: ray_tick(line, part, k, share))

    stage = {"hs": hs, "person": person, "upstairs": upstairs, "lamp": lamp, "sun": sun, "therm": therm, "rays": rays, "flows": flows,
             "lvl": lvl, "glass_n": glass_n, "x0": x0, "floor_y": floor_y, "level_y": level_y,
             "lo": lo, "up": up}
    if with_radiator:
        metre = room_metre(hs["w_height"] / 2)
        under_window = float(hs["x_l"]) + 0.03
        rad = staffage("shared-radiator-winter", unit=metre, anchor=np.array([under_window, floor_y, 0.0]))
        flows.append(glow(hs, [warm_top(rad)], reach=0.34, level=lambda: lvl["heat"].get_value()))
        stage["radiator"] = rad
    return stage


def _sun_at(target, sky: float):
    """🌄 Place and elevation in degrees of the sun over the window middle ``target``: ``sky`` = 0 is the low winter noon of about 20°, 1 the high summer noon at ``SUN_C``.

    https://en.wikipedia.org/wiki/Solar_zenith_angle
    """
    if sky == 1.0:
        aim = target - SUN_C
        return SUN_C, float(np.degrees(np.arctan2(-aim[1], aim[0])))
    x, top = SUN_LOW_X + (SUN_C[0] - SUN_LOW_X) * sky, _sun_at(target, 1.0)[1]
    elevation = SUN_LOW_ELEVATION + (top - SUN_LOW_ELEVATION) * sky
    return np.array([x, target[1] + (target[0] - x) * np.tan(np.radians(elevation)), 0.0]), elevation


def _season(month: float) -> float:
    """🗓️ Height of the sun over the year between its lowest noon in late December (0) and its highest in late June (1), ``month`` counted from January."""
    return 0.5 - 0.5 * float(np.cos(TAU * (month + 0.8) / 12))


def _enter_house(scene, st, run_time=1.4, extra=()):
    """🏡 Draw the house section, then bring in its occupants, lamp and radiator, which start to ripple; the loss streams idle at zero until ``k`` rises."""
    scene.play(Create(st["hs"]["group"]), *extra, run_time=run_time)
    glyphs = [st["person"], st["upstairs"], st["lamp"]["group"], *([st["radiator"]] if "radiator" in st else [])]
    scene.play(*[FadeIn(g) for g in glyphs], run_time=0.8)
    scene.add(*st["flows"])


def _enter_therm(scene, st, run_time=0.8, extra=()):
    """🥶 Bring in the outdoor thermometer; its column follows the level tracker."""
    scene.play(FadeIn(st["therm"]["group"]), *extra, run_time=run_time)
    scene.add(st["therm"]["column"])


def _enter_sun(scene, st, run_time=0.8, extra=()):
    """🌞 Fade the sun in at full strength, then draw its rays through the glazing."""
    st["sun"].update(0)
    st["sun"].suspend_updating()
    for ray in (*st["rays"][0]["out"], *st["rays"][0]["in"]):
        ray.update(0)
    scene.play(FadeIn(st["sun"]), *extra, run_time=run_time)
    st["sun"].resume_updating()
    scene.play(*[shine(r) for r in st["rays"]], run_time=1.4)


def _leave_stage(scene, st, *extra, anims=(), run_time=1.0):
    """🚪 Fade out whatever of the stage is on screen — house, sun, rays, thermometer, radiator — plus ``extra``, then play ``anims`` on the cleared place.

    The caller removes the month driver first; the loss and heat streams fade with the picture.
    """
    lvl, therm = st["lvl"], st["therm"]
    scene.remove(*st["flows"])
    parts = [st["hs"]["group"], st["person"], st["upstairs"], st["lamp"]["group"], st["sun"], therm["group"], therm["column"],
             *([st["radiator"]] if "radiator" in st else []),
             *[ray for r in st["rays"] for ray in (*r["out"], *r["in"])]]
    present = set(map(id, scene.get_mobject_family_members()))
    shown = [m for m in (*parts, *extra) if id(m) in present]
    for m in shown:
        m.clear_updaters()
    scene.play(*[FadeOut(m) for m in shown], run_time=0.8)
    if anims:
        scene.play(*anims, run_time=run_time)
    for key in ("loss", "heat", "k", "sk", "sun"):
        lvl[key].set_value(0.0)


def _year_clock(month):
    """🕐 Year dial — one turn of the hand is the twelve ticks of the twelve months."""
    clock = clock_glyph(CLOCK_C, r=CLOCK_R)
    dial = VGroup(clock["face"], clock["group"][1])

    def hand():
        a = TAU * (month.get_value() % 12) / 12
        return Line(CLOCK_C, CLOCK_C + CLOCK_R * 0.78 * np.array([np.sin(a), np.cos(a), 0.0]), color=P_CYAN,
                    stroke_width=3)

    return dial, always_redraw(hand)


def _drive(st, month):
    """⚙️ Let the month tracker set the stage's weather effects: loss, sun, heating, η_h and the thermometer."""
    lvl, therm = st["lvl"], st["therm"]

    def tick(_m):
        m = month.get_value()
        theta = _catmull(THETA_E, m)
        lvl["loss"].set_value(float(np.clip(lvl["k"].get_value() * (THETA_I - theta) / (THETA_I - THETA_E[0]), 0, 1)))
        lvl["sun"].set_value(float(np.clip(lvl["sk"].get_value() * _catmull(IRRADIATION, m) / IRRADIATION_PEAK, 0, 1)))
        lvl["sky"].set_value(_season(m))
        lvl["heat"].set_value(float(np.clip((THETA_HG - theta) / 3.0, 0, 1)))
        lvl["eta"].set_value(float(np.clip(_catmull(ETA_SHAPE, m), 0, 1)))
        therm["level"].set_value(float(np.clip(_theta_norm(theta), 0, 1)))

    driver = Mobject()
    driver.add_updater(tick)
    return driver


def _wrap_up(scene, keep, run_time=0.6):
    """🧹 Stop every live effect, then fade the whole beat out except the chapter header."""
    for mob in scene.mobjects:
        mob.clear_updaters()
    scene.play(*[FadeOut(m) for m in scene.mobjects if m not in keep], run_time=run_time)
    scene.wait(0.4)
#endregion

#endregion


#region Beat 1 – Vom Gesetz zur Rechenmethode

class Beat1_GEGundNormen(Scene):
    NARRATION = [
        ("intro",
         "We do not calculate this balance just for ourselves. In Germany it is required by law.",
         "Diese Bilanz rechnen wir nicht nur für uns selbst. In Deutschland ist sie gesetzlich vorgeschrieben."),
        ("geg",
         "Since July 2026 the Buildings Energy Act has been continued as the Building Modernisation Act. It sets the goal.",
         "Das Gebäudeenergiegesetz wird seit Juli 2026 als Gebäudemodernisierungsgesetz fortgeführt. Es setzt das Ziel."),
        ("grenze",
         "It limits the primary energy demand $Q_P$ of a building, which must not rise above this line.",
         "Es begrenzt den Primärenergiebedarf $Q_P$ eines Gebäudes, über diese Linie darf er nicht steigen."),
        ("offen",
         "How this demand is calculated, however, the act itself does not say.",
         "Wie dieser Bedarf berechnet wird, steht im Gesetz selbst aber nicht."),
        ("din",
         "For that it refers to a standard, DIN TS 18599.",
         "Dafür verweist es auf eine Norm, die DIN TS 18599."),
        ("methode",
         "It supplies the calculation method: the energy flows of the building become the demand $Q_P$. In October 2025 it was revised.",
         "Sie liefert die Berechnungsmethodik: Aus den Energieflüssen des Gebäudes wird der Bedarf $Q_P$. Im Oktober 2025 wurde sie überarbeitet."),
        ("nachbarn",
         "Next to it stand the standards we already know from the earlier videos.",
         "Neben ihr stehen die Normen, die wir aus den früheren Videos schon kennen."),
        ("heizlast",
         r"We calculate the heating load $\dot{Q}_H$ to DIN EN 12831-1. It tells us how much power the coldest days need.",
         r"Die Heizlast $\dot{Q}_H$ berechnen wir nach DIN EN 12831 Teil 1. Sie sagt, wie viel Leistung die kältesten Tage verlangen."),
        ("kuehllast",
         r"For the cooling load $\dot{Q}_C$ we calculate to VDI 2078.",
         r"Für die Kühllast $\dot{Q}_C$ rechnen wir nach VDI 2078."),
        ("sommer",
         "And summer heat protection we verify to DIN 4108-2.",
         "Und den sommerlichen Wärmeschutz weisen wir nach DIN 4108 Teil 2 nach."),
    ]
    TOPIC_ENDS = ("intro", "methode")

    @staticmethod
    def _norm_card(lines, norm, picture, color, size):
        """🪧 Standard card — topic in the cap, below it the quantity as a small picture and the number of the standard, all in one shared card frame."""
        topic = VGroup(*[line if isinstance(line, Mobject) else body_text(line, font_size=LABEL_FONT_SIZE, color=P_PRIMARY)
                         for line in lines]).arrange(DOWN, buff=0.04)
        topic.add(Rectangle(width=0.01, height=0.3, stroke_width=0, fill_opacity=0).move_to(topic))
        value = VGroup(picture, body_text(norm, font_size=LABEL_FONT_SIZE, color=color)).arrange(DOWN, buff=0.18)
        return window_card(topic, value, color=color, width=size[0], height=size[1])

    @staticmethod
    def _law_card():
        return VGroup(stat_card(tr("Law: Building Modernisation Act", "Gesetz: Gebäudemodernisierungsgesetz"), _references.cite("gmodg") + tr(" — formerly GEG", " — vormals GEG"), color=P_PRIMARY, value_size=LABEL_FONT_SIZE, width=LAW_W))

    @staticmethod
    def _method_card():
        return VGroup(stat_card(tr("Calculation method", "Rechenverfahren"), tr("DIN/TS 18599:2025-10 — Energy performance assessment", "DIN/TS 18599:2025-10 — Energetische Bewertung"),
                                color=P_CYAN, value_size=LABEL_FONT_SIZE, width=LAW_W))

    @staticmethod
    def _topic(word, symbol):
        return VGroup(body_text(word, font_size=LABEL_FONT_SIZE, color=P_PRIMARY),
                      math_label(symbol + r"\;\mathrm{in}\;\mathrm{kW}", size=LABEL_FONT_SIZE, color=P_PRIMARY)).arrange(RIGHT, buff=0.1)

    def construct(self):
        apply_scene_style(self)
        t0 = self.renderer.time

        subtitle = section_heading(tr("From law to calculation method", "Vom Gesetz zur Rechenmethode"))
        din = _din_ref(_references.cite(("gmodg", "p15-20")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        floor = CHART_ORIGIN[1]
        home = detail_house_windows(house_section(np.array([2.45, floor + 1.32 * HOUSE_S, 0.0]), HOUSE_S))
        _ground(home)
        furnished = furnish_house(home)
        people = furnished["group"]
        y_mid, x_out, x_right = float(home["level_1"].get_center()[1]), float(home["bottom_left"][0]), float(home["bottom_right"][0])
        balance = _loss_arrows([(np.array([x, y_mid + dy, 0.0]), np.array([side, 0.0, 0.0])) for x, side in ((x_out, -1.0), (x_right, 1.0)) for dy in ((-0.24,) if side < 0 else (-0.5, 0.5))], lambda: 0.5, reach=0.6)
        warm = glow(home, [warm_top(piece) for piece in furnished["pieces"]], reach=0.34)
        law = self._law_card().move_to(np.array([LAW_X, 1.35, 0.0]))
        self.play(Create(home["group"]), run_time=1.4)
        self.play(FadeIn(people), run_time=0.8)
        self.add(warm)
        self.play(FadeIn(balance), run_time=0.8)
        self.wait(0.4)
        self.play(FadeIn(law, shift=DOWN * 0.15), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=self.renderer.time - t0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "geg"))
        goal = body_text(tr("Goal: limit the primary energy demand", "Ziel: den Primärenergiebedarf begrenzen"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY)
        goal.move_to(np.array([LAW_X, 0.45, 0.0]))
        self.play(border_pulse(law), run_time=1.6)
        self.wait(5.0)
        self.play(FadeIn(goal, shift=DOWN * 0.1), run_time=0.8)
        hold_for(self, self.NARRATION, "geg")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "grenze"))
        gauge = _gauge(r"Q_P", color=P_PRIMARY, length=2.8, thickness=0.6)
        gauge["group"][0].move_to(np.array([5.3, floor + 1.4, 0.0]))
        gauge["fill"].move_to(gauge["track"].get_center())
        gauge["tag"].next_to(gauge["track"], UP, buff=0.16)
        cap_y = gauge["track"].get_bottom()[1] + 0.04 + 0.8 * gauge["span"]
        cap_line = DashedLine(np.array([5.3 - 0.45, cap_y, 0.0]), np.array([5.3 + 0.45, cap_y, 0.0]),
                              color=P_RED, stroke_width=3)
        cap_name = body_text("max.", font_size=LABEL_FONT_SIZE, color=P_RED).next_to(cap_line, RIGHT, buff=0.1)
        self.play(Create(gauge["track"]), FadeIn(gauge["tag"]), FadeIn(gauge["fill"]), run_time=1.4)
        self.wait(2.0)
        self.play(Create(cap_line), FadeIn(cap_name), run_time=1.2)
        self.play(Indicate(VGroup(cap_line, cap_name), color=P_WHITE, scale_factor=1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "grenze")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "offen"))
        unknown = body_text("?", font_size=52, color=P_ORANGE).move_to(gauge["track"].get_center() + DOWN * 0.35)
        self.play(FadeIn(unknown, scale=0.6), run_time=1.2)
        self.play(Indicate(unknown, color=P_ORANGE, scale_factor=1.15), run_time=1.0)
        hold_for(self, self.NARRATION, "offen")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "din"))
        method = self._method_card().move_to(np.array([LAW_X, -0.55, 0.0]))
        link = Arrow(law.get_bottom(), method.get_top(), buff=0.10, color=P_WHITE, stroke_width=3,
                     max_tip_length_to_length_ratio=0.22)
        self.play(FadeOut(goal), run_time=0.6)
        self.wait(2.2)
        self.play(GrowArrow(link), FadeIn(method, shift=DOWN * 0.15), run_time=1.4)
        hold_for(self, self.NARRATION, "din")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "methode"))
        revision = note_line(tr("The standard series was revised in 10/2025 as DIN/TS 18599:2025-10.", "Die Normenreihe wurde 10/2025 als DIN/TS 18599:2025-10 überarbeitet."), color=P_CYAN, y=NOTE_Y)
        reach = np.array([method.get_right()[0], method[0].get_bottom()[1] + 0.25, 0.0])
        compute = Arrow(reach, np.array([float(home["bottom_left"][0]), reach[1], 0.0]), buff=0.08, color=P_CYAN,
                        stroke_width=3, max_tip_length_to_length_ratio=0.2)
        result = Arrow(np.array([float(home["bottom_right"][0]), reach[1], 0.0]), np.array([float(gauge["track"].get_left()[0]), reach[1], 0.0]), buff=0.08,
                       color=P_CYAN, stroke_width=3, max_tip_length_to_length_ratio=0.2)
        self.wait(2.2)
        self.play(FadeOut(unknown), GrowArrow(compute), run_time=0.9)
        self.play(GrowArrow(result), run_time=0.7)
        self.play(gauge["tracker"].animate.set_value(0.62), run_time=2.4)
        self.play(FadeIn(revision), run_time=0.8)
        hold_for(self, self.NARRATION, "methode")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nachbarn"))
        self.remove(warm)
        self.play(*[FadeOut(m) for m in (balance, law, link, compute, result, home["group"], people, gauge["track"], gauge["fill"],
                                         gauge["tag"], cap_line, cap_name, revision)], run_time=0.8)
        self.play(method.animate.move_to(np.array([0.0, 1.75, 0.0])), run_time=1.2)
        size = (3.9, 2.35)
        cold = thermometer_glyph(ORIGIN, height=0.95, color=LOSS_BLUE, level=0.12)
        hot = thermometer_glyph(ORIGIN, height=0.95, color=P_RED, level=0.85)
        for glyph in (cold, hot):
            glyph["column"].clear_updaters()
        glare = sun_glyph(ORIGIN).scale_to_fit_height(0.95)
        cards = VGroup(
            self._norm_card([self._topic(tr("Heating load", "Heizlast"), r"\dot{Q}_{H}")], "DIN EN 12831-1:2017-09", VGroup(cold["group"], cold["column"]), LOSS_BLUE, size),
            self._norm_card([self._topic(tr("Cooling load", "Kühllast"), r"\dot{Q}_{C}")], "VDI 2078:2015-06", VGroup(hot["group"], hot["column"]), P_RED, size),
            self._norm_card([tr("Summer thermal protection", "Sommerlicher Wärmeschutz")], "DIN 4108-2:2026-05", glare, SOLAR_YELLOW, size),
        ).arrange(RIGHT, buff=0.35)
        cards.move_to(np.array([0.0, -0.75, 0.0]))
        places = VGroup(*[card[0].copy().set_fill(opacity=0.0).set_stroke(opacity=0.35) for card in cards])
        self.play(LaggedStart(*[FadeIn(place) for place in places], lag_ratio=0.3), run_time=1.4)
        hold_for(self, self.NARRATION, "nachbarn")

        for key, card in zip(("heizlast", "kuehllast", "sommer"), cards):
            caption = swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            self.play(FadeIn(card), run_time=1.4)
            self.wait(1.6)
            self.play(Indicate(card[1][1][1], color=P_WHITE, scale_factor=1.0), run_time=1.0)
            hold_for(self, self.NARRATION, key)

        _wrap_up(self, keep=[subtitle, din], run_time=0.6)

#endregion


#region Beat 2 – Warum Monat für Monat bilanziert wird

class Beat2_Monatsbilanz(Scene):
    NARRATION = [
        ("intro",
         "So how does the standard proceed? It sets up the balance for every single month, from January to December.",
         "Wie geht die Norm nun vor? Sie stellt die Bilanz für jeden Monat einzeln auf, von Januar bis Dezember."),
        ("warum",
         "Why is one mean value for the year not enough? Then every month would be the same, although the weather keeps changing. That would be wrong.",
         "Warum genügt kein Mittelwert für das ganze Jahr? Dann wäre jeder Monat gleich, obwohl sich das Wetter draußen ständig ändert. Das wäre falsch."),
        ("verluste",
         "If we calculate month by month, it looks different. The losses $Q_l$ follow the outdoor temperature: the colder it is, the higher the bar.",
         "Rechnen wir Monat für Monat, sieht es anders aus. Die Verluste $Q_l$ folgen der Außentemperatur: Je kälter es ist, desto höher wird der Balken."),
        ("winter",
         "In winter, from December to February, they are therefore high. In summer, from June to August, they stay small.",
         "Im Winter, von Dezember bis Februar, sind sie deshalb hoch. Im Sommer, von Juni bis August, bleiben sie klein."),
        ("gewinne",
         "Next to each loss we place the gains $Q_g$ from sun and internal loads. They are low in winter and grow far beyond the losses in summer.",
         "Dazu kommen Gewinne $Q_g$ aus Sonne und internen Lasten. Im Winter sind sie niedrig, im Sommer wachsen sie weit über die Verluste hinaus."),
        ("nutzbar",
         r"Only a part of them is usable, and how much, the utilisation factor $\eta$ tells us. In winter it is almost one, in summer it drops sharply.",
         r"Nur ein Teil davon ist nutzbar, und wie viel, sagt der Ausnutzungsgrad $\eta$. Im Winter ist er fast eins, im Sommer fällt er stark ab."),
        ("deckt",
         "Where green covers the blue, sun and internal loads have already paid the bill.",
         "Wo Grün das Blau deckt, haben Sonne und interne Lasten die Rechnung schon bezahlt."),
        ("rest",
         "Above it a red rest remains in winter, the heating demand $Q_h$. Only this is what we have to heat, month by month.",
         "Darüber bleibt im Winter ein roter Rest, der Heizwärmebedarf $Q_h$. Nur ihn müssen wir beheizen, Monat für Monat."),
        ("sommer",
         "In summer no heating rest remains, because there the gains are sufficient.",
         "Im Sommer bleibt kein Heizrest, denn dort reichen die Gewinne aus."),
        ("ungenutzt",
         "What remains unused of the gains belongs in the cooling balance and not in January.",
         "Was von den Gewinnen ungenutzt bleibt, gehört in die Kühlbilanz und nicht in den Januar."),
        ("jahr",
         "But an annual mean would do exactly that: it would credit the summer surplus to January.",
         "Ein Jahresmittel würde aber genau das tun: Es würde dem Januar den Überschuss aus dem Sommer gutschreiben."),
        ("klein",
         "The red rest would shrink, and the demand would appear too small.",
         "Der rote Rest würde schrumpfen, und der Bedarf erschiene zu klein."),
        ("summe",
         "That is why we balance twelve months separately. Only their sum is the annual heating demand, never a mean value.",
         "Deshalb bilanzieren wir zwölf Monate getrennt. Erst ihre Summe ist der Jahresheizwärmebedarf, niemals ein Mittelwert."),
        ("formel",
         r"So the annual demand is a sum over twelve months: each time the losses $Q_l$, and from them we subtract the usable gains $\eta \cdot Q_g$.",
         r"Der Jahresbedarf ist also eine Summe über zwölf Monate: jedes Mal die Verluste $Q_l$, und davon ziehen wir die nutzbaren Gewinne $\eta \cdot Q_g$ ab."),
    ]
    TOPIC_ENDS = ("warum", "nutzbar", "klein")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        t0 = self.renderer.time

        subtitle = section_heading(tr("Why the balance is done month by month", "Warum Monat für Monat bilanziert wird"))
        din = _din_ref(_references.cite(("din-v-4108-6", "heizperiode"), ("din-ts-18599-2", "nutzenergie")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        month = ValueTracker(0.0)
        st = _stage()
        lvl, therm = st["lvl"], st["therm"]
        chart = _chart(r"Q\;\mathrm{in}\;\mathrm{kWh/Monat}", dx=CENTER_DX)
        dial, hand = _year_clock(month)
        driver = _drive(st, month)
        legend = _legend([
            ("sink", LOSS_BLUE, r"Q_{l}", False),
            ("src", SOLAR_YELLOW, r"Q_{g}", True),
            ("use", ETA_GREEN, r"\eta\cdot Q_{g}", True),
            ("rest", DEMAND_RED, r"Q_h", True),
            ("unused", SURPLUS_TAN, tr(r"=unused", r"=ungenutzt"), True),
        ], dx=CENTER_DX, instead={"unused": "src"})
        frame = [chart["group"], chart["months"], *legend.values()]
        lanes = chart["lanes"]
        chart["group"].remove(lanes)
        schematic = body_text(tr("schematic diagram", "schematische Darstellung"), font_size=LABEL_FONT_SIZE - 4, color=P_PRIMARY)
        chart["group"].add(schematic.next_to(chart["unit"], UP, buff=0.1, aligned_edge=LEFT))

        self.play(Create(chart["group"]), run_time=1.8, rate_func=smooth)
        lanes.set_fill(opacity=0.0)
        light = lambda lane, alpha: lane.set_fill(opacity=LANE_OPACITY * min(1.0, 2.0 * alpha) + 0.3 * there_and_back(alpha))
        self.play(LaggedStart(*[AnimationGroup(UpdateFromAlphaFunc(lane, light, introducer=True), FadeIn(letter)) for lane, letter in zip(lanes, chart["months"])], lag_ratio=0.35), run_time=3.6)
        chart["group"].add_to_back(lanes)
        self.add(chart["group"], chart["months"])
        hold_for(self, self.NARRATION, "intro", used=self.renderer.time - t0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "warum"))
        self.play(*_slide(self, chart, frame, -CENTER_DX), run_time=1.0)
        _enter_house(self, st, 1.0)
        _enter_therm(self, st, 0.8, extra=[FadeIn(dial)])
        mean_loss = sum(LOSS_SHAPE) / 12
        flat = VGroup(*[_cell(chart, i, 0, 0.0, mean_loss, P_WHITE, opacity=0.24) for i in range(12)])
        flat_tag = body_text(tr("Annual average: every month alike", "Jahresmittel: jeder Monat gleich"), font_size=LABEL_FONT_SIZE, color=P_WHITE)
        flat_tag.move_to(chart["pt"](0.5, mean_loss * CHART_Y_SCALE) + UP * 0.25)
        self.add(driver, hand)
        self.play(LaggedStart(*[GrowFromEdge(bar, DOWN) for bar in flat], lag_ratio=0.08), FadeIn(flat_tag), run_time=1.4)
        self.play(month.animate.set_value(12.0), run_time=3.2, rate_func=smooth)
        hold_for(self, self.NARRATION, "warum")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verluste"))
        sink = _layer(chart, month, base, [(0.0, v) for v in LOSS_SHAPE], side=-1, color=LOSS_BLUE, fill=False, stroke=2.0)
        cursor = _cursor(chart, month, base)
        self.play(FadeOut(flat), FadeOut(flat_tag), lvl["k"].animate.set_value(1.0), FadeIn(legend["sink"]), run_time=1.2, rate_func=smooth)
        self.add(sink, cursor)
        self.play(month.animate.set_value(base + 12), run_time=6.5, rate_func=linear)
        sink.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "verluste")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "winter"))
        self.remove(driver)
        cells = list(sink)
        self.wait(0.6)
        self.play(BarPulse(VGroup(cells[11], cells[0], cells[1]), color=LOSS_BLUE), run_time=1.8)
        self.wait(1.4)
        self.play(BarPulse(VGroup(cells[5], cells[6], cells[7]), color=LOSS_BLUE),
                  lvl["loss"].animate.set_value(0.2), therm["level"].animate.set_value(_theta_norm(THETA_E[6])),
                  run_time=2.0)
        self.play(lvl["loss"].animate.set_value(0.0), run_time=1.2)
        lvl["k"].set_value(0.0)
        hold_for(self, self.NARRATION, "winter")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gewinne"))
        therm["column"].clear_updaters()
        lvl["sk"].set_value(1.0)
        lvl["sun"].set_value(_catmull(IRRADIATION, 0.0) / IRRADIATION_PEAK)
        lvl["sky"].set_value(_season(0.0))
        self.play(FadeOut(therm["group"]), FadeOut(therm["column"]), run_time=0.6, rate_func=smooth)
        _enter_sun(self, st)
        src = _layer(chart, month, base, [(0.0, v) for v in GAIN_SHAPE], side=1, color=SOLAR_YELLOW, opacity=0.6)
        cursor = _cursor(chart, month, base)
        self.add(src, cursor, driver)
        self.play(FadeIn(legend["src"]), run_time=0.6)
        self.play(month.animate.set_value(base + 12), run_time=5.0, rate_func=linear)
        src.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "gewinne")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nutzbar"))
        use_src = _layer(chart, month, base, [(0.0, v) for v in USABLE_SHAPE], side=1, color=ETA_GREEN, opacity=0.95)
        use_snk = _layer(chart, month, base, [(0.0, v) for v in USABLE_SHAPE], side=-1, color=ETA_GREEN, opacity=0.95)
        cursor = _cursor(chart, month, base)
        eta = _gauge(r"\eta", color=ETA_GREEN, length=2.6, thickness=0.30)
        eta["group"][0].move_to(np.array([6.1, CHART_ORIGIN[1] + 1.3, 0.0]))
        eta["fill"].move_to(eta["track"].get_center())
        eta["tag"].next_to(eta["track"], UP, buff=0.14)
        eta["fill"].add_updater(lambda _f: eta["tracker"].set_value(lvl["eta"].get_value()))
        self.add(use_src, use_snk, cursor)
        self.play(FadeIn(eta["track"]), FadeIn(eta["fill"]), FadeIn(eta["tag"]), FadeIn(legend["use"]), run_time=1.4, rate_func=smooth)
        self.play(month.animate.set_value(base + 12), run_time=7.0, rate_func=linear)
        for layer in (use_src, use_snk):
            layer.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "nutzbar")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "deckt"))
        self.remove(driver)
        eta["fill"].clear_updaters()
        _leave_stage(self, st, eta["track"], eta["fill"], eta["tag"], dial, hand,
                     anims=_slide(self, chart, [*frame, sink, src, use_src, use_snk], CENTER_DX), run_time=1.8)
        summer_pairs = VGroup(*[m[i] for m in (sink, use_snk) for i in range(5, 8)])
        self.play(BarPulse(summer_pairs, color=ETA_GREEN), run_time=2.0)
        hold_for(self, self.NARRATION, "deckt")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rest"))
        rest = _layer(chart, month, base, [(USABLE_SHAPE[i], LOSS_SHAPE[i]) if i in REST_MONTHS else None
                                           for i in range(12)], side=-1, color=DEMAND_RED, opacity=0.92)
        cursor = _cursor(chart, month, base)
        sink.set_z_index(3)
        for cell in sink:
            cell.set_fill(opacity=0.0)
        use_snk.set_z_index(1)
        rest.set_z_index(2)
        self.play(FadeIn(legend["rest"]), run_time=0.5)
        self.add(rest, cursor)
        self.play(month.animate.set_value(base + 12), run_time=6.0, rate_func=linear)
        rest.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "rest")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sommer"))
        dry = [i for i in range(12) if i not in REST_MONTHS]
        lo_pt = chart["pt"](_month_fx(dry[0]), 0.0)
        hi_pt = chart["pt"](_month_fx(dry[-1] + 1), CHART_Y_SCALE)
        zone = Rectangle(width=hi_pt[0] - lo_pt[0], height=hi_pt[1] - lo_pt[1], color=P_TEAL, stroke_width=1.6,
                         stroke_opacity=0.55, fill_color=P_TEAL, fill_opacity=0.06).move_to((lo_pt + hi_pt) / 2)
        zone.set_z_index(-1)
        none_tag = body_text(tr("no residual heating", "kein Heizrest"), font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(
            chart["pt"](_month_fx((dry[0] + dry[-1] + 1) / 2), CHART_Y_SCALE + 0.06))
        self.play(FadeIn(zone), FadeIn(none_tag), run_time=1.8, rate_func=smooth)
        hold_for(self, self.NARRATION, "sommer")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ungenutzt"))
        idle = [i for i in range(12) if UNUSED_SHAPE[i] > 0.02]
        surplus = lambda: VGroup(*[_cell(chart, i, 1, USABLE_SHAPE[i], GAIN_SHAPE[i], SURPLUS_TAN, opacity=0.8) for i in idle]).set_z_index(1)
        unused = surplus()
        use_src.set_z_index(2)
        cool_tag = body_text(tr("counts for cooling", "zählt zur Kühlbilanz"), font_size=LABEL_FONT_SIZE, color=SURPLUS_TAN).move_to(none_tag)
        self.play(FadeOut(zone), FadeOut(none_tag), FadeOut(legend["src"]), run_time=0.6)
        self.play(FadeOut(src), FadeIn(unused), FadeIn(legend["unused"]), FadeIn(cool_tag), run_time=1.8, rate_func=smooth)
        self.play(BarPulse(unused, color=SURPLUS_TAN), run_time=1.6)
        hold_for(self, self.NARRATION, "ungenutzt")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "jahr"))
        kept = max(0.0, sum(REST_SHAPE) - sum(UNUSED_SHAPE)) / sum(REST_SHAPE)
        shrunk = VGroup(*[_cell(chart, i, -1, USABLE_SHAPE[i], USABLE_SHAPE[i] + REST_SHAPE[i] * kept, DEMAND_RED,
                                opacity=0.92) for i in REST_MONTHS])
        credit = [_cell(chart, i, -1, USABLE_SHAPE[i] + REST_SHAPE[i] * kept, LOSS_SHAPE[i], SURPLUS_TAN, opacity=1.0)
                  for i in REST_MONTHS]
        for block in credit:
            block.set_z_index(4)
        unused.set_z_index(4)
        order = sorted(range(len(idle)), key=lambda k: idle[k])
        late = sorted(range(len(credit)), key=lambda k: (REST_MONTHS[k] + 6) % 12)
        landing = {k: credit[late[len(late) - 1 - j]] for j, k in enumerate(order)}
        extra = VGroup(*[block for block in credit if all(block is not used for used in landing.values())])
        summer = dict(zip(range(len(idle)), list(unused)))
        self.play(FadeOut(cool_tag), run_time=0.5)
        self.wait(1.4)
        self.play(LaggedStart(*[_credit(summer[k], landing[k]) for k in order], lag_ratio=0.12), run_time=3.4)
        self.play(FadeIn(extra), run_time=0.5)
        hold_for(self, self.NARRATION, "jahr")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "klein"))
        wrong = VGroup(cross_mark(P_RED, 0.24), body_text(tr("too small", "zu klein"), font_size=BODY_FONT_SIZE, color=P_RED)).arrange(RIGHT, buff=0.2)
        wrong.move_to(chart["pt"](_month_fx(6.5), 0.55))
        self.play(stage.transition("demand.regulations.balance.rest-shrinks-by-credit", source=rest, target=shrunk), run_time=1.6)
        self.play(*[FadeOut(block) for block in landing.values()], FadeOut(extra), FadeOut(legend["unused"]), run_time=1.0)
        self.play(FadeIn(wrong, scale=0.8), run_time=0.8, rate_func=smooth)
        hold_for(self, self.NARRATION, "klein")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "summe"))
        full = VGroup(*[_cell(chart, i, -1, USABLE_SHAPE[i], LOSS_SHAPE[i], DEMAND_RED, opacity=0.92)
                        for i in REST_MONTHS]).set_z_index(2)
        months_rest = VGroup(*[_cell(chart, i, -1, USABLE_SHAPE[i], LOSS_SHAPE[i], DEMAND_RED, opacity=0.4)
                               for i in REST_MONTHS]).set_z_index(2)
        unused = surplus()
        bar_x = 6.1 + CENTER_DX
        bar = stacked_bar([(None, REST_SHAPE[i], DEMAND_RED) for i in REST_MONTHS],
                          base=np.array([bar_x, CHART_ORIGIN[1], 0.0]),
                          width=0.6, unit=0.6)
        total = VGroup(math_label(r"Q_{h,a}", size=BODY_FONT_SIZE, color=DEMAND_RED), math_label(rf"\approx {label_number(ANNUAL_DEMAND)}\,\mathrm{{kWh/a}}", size=LABEL_FONT_SIZE, color=DEMAND_RED)).arrange(DOWN, buff=0.12)
        total.next_to(bar["top"], UP, buff=0.14)
        own_scale = body_text(tr("own scale", "eigener Maßstab"), font_size=LABEL_FONT_SIZE - 4, color=P_PRIMARY).move_to(np.array([bar_x, CHART_ORIGIN[1] - 0.28, 0.0]))
        self.play(FadeOut(wrong), run_time=0.4)
        self.play(FadeIn(unused), FadeIn(legend["unused"]), stage.transition("demand.regulations.balance.rest-restores-full", source=shrunk, target=full), run_time=1.4)
        self.wait(0.8)
        self.play(in_place(stage.transition("demand.regulations.balance.months-into-annual-bar", source=full, target=bar["bars"])),
                  FadeIn(VGroup(total, own_scale), rate_func=lambda t: smooth(max(0.0, 3.0 * t - 2.0))), run_time=3.2)
        self.play(FadeIn(months_rest), run_time=0.6)
        hold_for(self, self.NARRATION, "summe")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formel"))
        row, box, items = math_panel([
            ("qh", r"Q_{h,a}", DEMAND_RED), (None, "=", P_WHITE),
            ("sum", tr(r"\Sigma_{\text{12 months}}", r"\Sigma_{\text{12 Monate}}"), P_WHITE),
            (None, "(", P_WHITE), ("sink", r"Q_{l}", LOSS_BLUE), (None, "-", P_WHITE),
            ("eta", r"\eta", ETA_GREEN), (None, r"\cdot", P_WHITE), ("src", r"Q_{g}", SOLAR_YELLOW),
            (None, ")", P_WHITE), (None, r"\quad Q\;\mathrm{in}\;\frac{\mathrm{kWh}}{\mathrm{a}}", P_PRIMARY),
        ], size=FORMULA_FONT_SIZE - 3, buff=0.2)
        items["usable"] = VGroup(items["eta"], items["src"])
        self.play(Create(box), FadeIn(row), run_time=1.8, rate_func=smooth)
        rings = [highlight_param(items, key, color=P_ORANGE) for key in ("qh", "sum", "sink", "usable")]
        self.play(Create(rings[0]), BarPulse(bar["bars"], color=DEMAND_RED), run_time=1.5)
        self.play(in_place(stage.transition("demand.regulations.balance.ring-to-sum", source=rings[0], target=rings[1])), BarPulse(months_rest, color=DEMAND_RED), run_time=1.5)
        self.play(in_place(stage.transition("demand.regulations.balance.ring-to-sink", source=rings[1], target=rings[2])), BarPulse(sink, color=LOSS_BLUE), run_time=1.5)
        self.play(in_place(stage.transition("demand.regulations.balance.ring-to-eta", source=rings[2], target=rings[3])), BarPulse(use_snk, color=ETA_GREEN), run_time=1.5)
        hold_for(self, self.NARRATION, "formel", min_wait=1.6)

        self.play(FadeOut(box), FadeOut(row), FadeOut(rings[-1]), run_time=0.8, rate_func=smooth)
        _wrap_up(self, keep=[subtitle, din])

#endregion


#region Beat 3 – Klimadaten: das Testreferenzjahr

class Beat3_Klimadaten(Scene):
    NARRATION = [
        ("intro",
         "For each of these twelve balances we need two quantities from outside: the temperature and the sun.",
         "Für jede dieser zwölf Bilanzen brauchen wir zwei Größen von draußen: die Temperatur und die Sonne."),
        ("temperatur",
         r"The mean outdoor temperature $\theta_e$ of each month drives the losses. From January it rises into summer, then it falls again.",
         r"Die mittlere Außentemperatur $\theta_e$ jedes Monats treibt die Verluste. Vom Januar an steigt sie bis in den Sommer, dann fällt sie wieder."),
        ("delta",
         r"What matters is its distance to the indoor temperature $\theta_i$. This difference $\Delta\theta = \theta_i - \theta_e$ enters every transmission term.",
         r"Entscheidend ist ihr Abstand zur Innentemperatur $\theta_i$. Diese Differenz $\Delta\theta = \theta_i - \theta_e$ geht in jeden Transmissionsterm ein."),
        ("strahlung",
         "The second quantity is the sun. The monthly irradiation $I_s$ drives the solar gains, and we need it for every orientation, here for south and for north.",
         "Die zweite Größe ist die Sonne. Ihre monatliche Einstrahlung $I_s$ treibt die solaren Gewinne, und zwar je nach Orientierung, hier für Süd und für Nord."),
        ("orientierung",
         r"That is why a south window counts more than a north window, which gets hardly any direct sun. In the heating period it is $270$ against $100\,\mathrm{kWh/m^2}$.",
         r"Deshalb zählt ein Südfenster mehr als ein Nordfenster, das kaum direkte Sonne bekommt. In der Heizperiode sind es $270$ gegen $100\,\mathrm{kWh/m^2}$."),
        ("try",
         "Temperature and radiation are supplied by the German Weather Service, as a test reference year.",
         "Temperatur und Strahlung liefert uns der Deutsche Wetterdienst, und zwar als Testreferenzjahr."),
        ("zwoelf",
         "Out of many measured years come twelve months that are synthetic, but representative.",
         "Aus vielen gemessenen Jahren entstehen dabei zwölf Monate, die synthetisch sind, aber repräsentativ."),
        ("geg",
         "For certain verifications under the Building Modernisation Act it is even laid down which climate applies: a standardised reference climate.",
         "Für bestimmte Nachweise nach dem Gebäudemodernisierungsgesetz ist sogar festgelegt, welches Klima gilt: ein standardisiertes Referenzklima."),
        ("potsdam",
         "The central role is played by the reference climate zone Potsdam.",
         "Die zentrale Rolle spielt dabei die Referenzklimazone Potsdam."),
    ]
    TOPIC_ENDS = ("intro", "delta", "orientierung")

    @staticmethod
    def _source_card():
        return card_grid([(tr("Data source", "Datenquelle"), tr("DWD · Test Reference Year, TRY 2017", "DWD · Testreferenzjahr, TRY 2017"), P_PRIMARY)], rows=1, value_size=LABEL_FONT_SIZE + 1)

    @staticmethod
    def _delta(chart, month, base, theta_fn):
        """🔺 Δθ between the indoor line and the outdoor curve at the year cursor."""
        x = float(np.clip(month.get_value() - base, 0.0, 12.0))
        lo_pt = chart["pt"](_month_fx(x), theta_fn(x))
        hi_pt = chart["pt"](_month_fx(x), _theta_norm(THETA_I))
        arrow = dim_arrow(lo_pt, hi_pt, P_ORANGE) if hi_pt[1] - lo_pt[1] > 0.3 else VGroup()
        tag = math_label(r"\Delta\theta", size=LABEL_FONT_SIZE, color=P_ORANGE)
        tag.next_to(hi_pt, RIGHT if x < 10.5 else LEFT, buff=0.12)
        tag.set_y(hi_pt[1] + 0.22)
        return VGroup(arrow, tag)

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        t0 = self.renderer.time

        subtitle = section_heading(tr("Climate data: the test reference year", "Klimadaten: das Testreferenzjahr"))
        din = _din_ref(_references.cite(("din-v-4108-6", "klima"), "dwd-try-2017"), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        month = ValueTracker(0.0)
        st = _stage(north=True)
        lvl, therm, sun = st["lvl"], st["therm"], st["sun"]
        theta_fn = lambda x: _theta_norm(_catmull(THETA_E, x))
        chart = _chart(r"\theta_e\;\mathrm{in}\;\mathrm{°C}", ticks=[(_theta_norm(v), str(v)) for v in (0, 10, 20)], color=P_BLUE)
        right = _right_axis(chart, r"I_s\;\mathrm{in}\;\mathrm{kWh/m^2}",
                            [(v / IRRADIATION_FULL_KWH * CHART_Y_SCALE, str(v)) for v in (0, 100, 200)], SOLAR_YELLOW)
        dial, hand = _year_clock(month)
        driver = _drive(st, month)
        theta_tag = math_label(r"\theta_e", size=BODY_FONT_SIZE, color=P_BLUE).move_to(np.array([THERMO_X + 0.02, 0.80, 0.0]))
        sun_tag = math_label(r"I_s", size=BODY_FONT_SIZE, color=SOLAR_YELLOW).move_to(np.array([SUN_C[0], SUN_C[1] + 0.58, 0.0]))
        lvl["sk"].set_value(1.0)
        lvl["sun"].set_value(_catmull(IRRADIATION, 0.0) / IRRADIATION_PEAK)

        _enter_house(self, st, 1.4)
        _enter_therm(self, st, 1.2, extra=[FadeIn(theta_tag, shift=DOWN * 0.1), Create(chart["group"]), FadeIn(chart["months"])])
        lvl["sun"].set_value(1.0)
        sun.update(0)
        sun.suspend_updating()
        self.play(FadeIn(sun), FadeIn(sun_tag, shift=DOWN * 0.1), FadeIn(right), run_time=1.2)
        sun.resume_updating()
        self.play(*[shine(r) for r in st["rays"]], run_time=1.0)
        hold_for(self, self.NARRATION, "intro", used=self.renderer.time - t0)

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "temperatur"))
        beams = [ray for r in st["rays"] for ray in (*r["out"], *r["in"])]
        sun.suspend_updating()
        self.play(FadeOut(sun), FadeOut(sun_tag), FadeOut(right), *[FadeOut(ray) for ray in beams], run_time=0.8)
        sun.resume_updating()
        lvl["sk"].set_value(0.0)
        self.play(FadeIn(dial), run_time=0.6)
        theta = _trace(chart, month, base, theta_fn, P_BLUE, dots=True)
        cursor = _cursor(chart, month, base)
        self.add(theta, cursor, driver, hand)
        self.play(lvl["k"].animate.set_value(1.0), run_time=0.8)
        self.wait(1.6)
        self.play(month.animate.set_value(base + 12), run_time=4.4, rate_func=linear)
        theta.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "temperatur")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "delta"))
        indoor = DashedLine(chart["pt"](0.0, _theta_norm(THETA_I)), chart["pt"](1.0, _theta_norm(THETA_I)),
                            color=P_ORANGE, stroke_width=2.0, stroke_opacity=0.8)
        indoor_tag = math_label(r"\theta_i", size=BODY_FONT_SIZE, color=P_ORANGE).next_to(indoor, RIGHT, buff=0.14)
        self.wait(1.0)
        self.play(Create(indoor), FadeIn(indoor_tag), run_time=1.2)
        spread = always_redraw(lambda: self._delta(chart, month, base, theta_fn))
        cursor = _cursor(chart, month, base)
        self.add(spread, cursor)
        self.play(month.animate.set_value(base + 12), run_time=6.0, rate_func=linear)
        self.remove(cursor, spread, driver)
        hold_for(self, self.NARRATION, "delta")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "strahlung"))
        therm["column"].clear_updaters()
        lvl["k"].set_value(0.0)
        self.play(FadeOut(indoor), FadeOut(indoor_tag), FadeOut(theta_tag), FadeOut(therm["group"]),
                  FadeOut(therm["column"]), lvl["loss"].animate.set_value(0.0), *_shade(theta, 0.3), run_time=1.0)
        self.play(FadeIn(right), run_time=0.6)
        lvl["sk"].set_value(1.0)
        lvl["sun"].set_value(_catmull(IRRADIATION, 0.0) / IRRADIATION_PEAK)
        lvl["sky"].set_value(_season(0.0))
        for mob in (sun, *beams):
            mob.update(0)
        sun_tag.next_to(sun, UP, buff=0.12)
        sun.suspend_updating()
        self.play(FadeIn(sun), FadeIn(sun_tag, shift=DOWN * 0.1), run_time=0.8)
        sun.resume_updating()
        sun_tag.add_updater(lambda tag: tag.next_to(sun, UP, buff=0.12))
        self.play(*[shine(r) for r in st["rays"]], run_time=1.4)
        sun_cols = VGroup(*[_layer(chart, month, base, [(0.0, FACADE_SHARE[key] * v) for v in IRRADIATION], side=side, color=color, opacity=0.7)
                            for key, side, color in (("south", -1, SOLAR_YELLOW), ("north", 1, P_BLUE))])
        cursor = _cursor(chart, month, base)
        facade_key = VGroup(*[VGroup(Square(side_length=0.17, color=color, stroke_width=2.0, fill_color=color, fill_opacity=0.85), body_text(name, font_size=LABEL_FONT_SIZE, color=color)).arrange(RIGHT, buff=0.10)
                              for name, color in ((tr("South", "Süd"), SOLAR_YELLOW), (tr("North", "Nord"), P_BLUE))],
                            body_text(tr("(schematic)", "(schematisch)"), font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)).arrange(RIGHT, buff=0.3)
        facade_key.move_to(np.array([chart["pt"](0.5, 0.0)[0], LEGEND_Y, 0.0]))
        self.add(sun_cols, cursor, driver)
        self.play(FadeIn(facade_key), run_time=0.6)
        self.play(month.animate.set_value(base + 12), run_time=4.9, rate_func=linear)
        for layer in sun_cols:
            layer.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "strahlung")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "orientierung"))
        self.remove(hand)
        orient = self._orientation(st, month, month.get_value() + 1.0,
                                   [chart["group"], chart["months"], right, theta, sun_cols, facade_key, dial])
        hold_for(self, self.NARRATION, "orientierung")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "try"))
        self.remove(driver, hand)
        source = self._source_card().move_to(np.array([0.0, -1.95, 0.0]))
        frame = [chart["group"], chart["months"], right, theta, sun_cols, facade_key]
        _leave_stage(self, st, sun_tag, *orient,
                     anims=[*_slide(self, chart, frame, CENTER_DX), *[FadeIn(m) for m in frame]], run_time=1.4)
        self.play(FadeIn(source, shift=UP * 0.12), *_shade(theta, 1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "try")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zwoelf"))
        years = VGroup(*[
            _curve(chart, lambda x, k=k: _theta_norm(_catmull(THETA_E, x) + 2.6 * np.sin(1.7 * x + 1.9 * k)),
                   P_BLUE, width=2.0, opacity=0.55)
            for k in range(4)
        ])
        mean = VGroup(*[_curve(chart, theta_fn, P_BLUE, width=3.0) for _ in range(4)])
        self.play(FadeOut(source), FadeOut(sun_cols), FadeOut(facade_key), FadeOut(right), run_time=0.8)
        self.play(FadeIn(years), run_time=1.2)
        self.play(stage.transition("demand.regulations.climate.years-to-mean", source=years, target=mean), run_time=3.0)
        self.remove(mean)
        hold_for(self, self.NARRATION, "zwoelf")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "geg"))
        ref_note = note_line(tr("GModG proof: standardised reference climate", "GModG-Nachweis: standardisiertes Referenzklima"), color=P_CYAN, y=NOTE_Y)
        self.wait(2.0)
        self.play(FadeIn(ref_note), run_time=1.2)
        self.wait(2.2)
        self.play(Indicate(theta, color=P_WHITE, scale_factor=1.0), run_time=1.6)
        hold_for(self, self.NARRATION, "geg")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "potsdam"))
        peak = chart["pt"](_month_fx(6.5), theta_fn(6.5))
        pin = chip("Potsdam", P_CYAN, font_size=BODY_FONT_SIZE).move_to(np.array([peak[0], 0.55, 0.0]))
        leader = Line(pin.get_top(), peak + DOWN * 0.08, color=P_CYAN, stroke_width=1.6, stroke_opacity=0.8)
        self.wait(1.6)
        self.play(FadeIn(pin), Create(leader), run_time=1.2)
        self.play(Indicate(theta, color=P_WHITE, scale_factor=1.0), run_time=1.4)
        hold_for(self, self.NARRATION, "potsdam")

        self.play(FadeOut(ref_note), FadeOut(pin), FadeOut(leader), run_time=0.4)
        _wrap_up(self, keep=[subtitle, din])

    def _orientation(self, st, month, target, clear):
        """🌇 The low sun of the heating period on two façades: the south window takes the rays, the north one only the diffuse sky."""
        hs = st["hs"]
        br = hs["bottom_right"]
        glass_n = st["glass_n"]
        sky_c = np.array([float(br[0]) + 1.05, float(glass_n["center"][1]) + 0.35, 0.0])
        sky = weather_cloud(sky_c, width=0.95, color=P_WHITE)
        diffuse = sun_rays(sky_c, float(glass_n["outer"]),
                           [float(glass_n["center"][1]) + 0.08, float(glass_n["center"][1]) - 0.08],
                           st["level_y"], gap=0.35)
        shelf = float(st["upstairs"][0].get_right()[0])
        for ray, hit, land in zip(diffuse["in"], diffuse["hits"], diffuse["lands"]):
            ray.scale(min(1.0, (hit[0] - shelf) / (hit[0] - land[0])), about_point=hit)
        diffuse["out"].set_stroke(opacity=0.38)
        diffuse["in"].set_stroke(opacity=0.3)
        south = body_text(tr("South", "Süd"), font_size=LABEL_FONT_SIZE, color=SOLAR_YELLOW).move_to(
            np.array([float(hs["bottom_left"][0]) + 0.1, CHART_ORIGIN[1] - 0.3, 0.0]))
        north = body_text(tr("North", "Nord"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(
            np.array([float(br[0]) - 0.1, CHART_ORIGIN[1] - 0.3, 0.0]))
        self.play(month.animate.set_value(target), st["lvl"]["sk"].animate.set_value(4.0), *[FadeOut(m) for m in clear], run_time=1.4, rate_func=linear)
        self.play(FadeIn(south), run_time=1.0)
        self.play(FadeIn(north), FadeIn(sky), run_time=1.0)
        self.play(Create(diffuse["out"]), run_time=1.2)
        self.play(Create(diffuse["in"]), *[shine(r) for r in st["rays"]], run_time=1.2)
        compare = self._facades()
        self.play(FadeIn(compare["frame"]), run_time=0.6)
        self.wait(0.4)
        for key, bar, read, seconds in zip(("south", "north"), compare["bars"], compare["reads"], (1.4, 1.0)):
            self.add(bar, read)
            self.play(compare[key].animate.set_value(HEATING_PERIOD_SUN[key]), run_time=seconds)
        return [sky, south, north, diffuse["out"], diffuse["in"], compare["frame"], *compare["bars"], *compare["reads"]]

    @staticmethod
    def _facades():
        """🧭 One square metre of south glazing beside one of north glazing: the irradiation of a heating period counted up as two bars on one baseline."""
        floor, unit = CHART_ORIGIN[1], 2.5 / HEATING_PERIOD_SUN["south"]
        spots = {"south": (2.1, SOLAR_YELLOW, tr("South", "Süd")), "north": (4.3, P_BLUE, tr("North", "Nord"))}
        trackers = {key: ValueTracker(0.0) for key in spots}
        base = Line(np.array([1.2, floor, 0.0]), np.array([5.2, floor, 0.0]), color=P_WHITE, stroke_width=2.0)
        head = VGroup(math_label(r"I_s", size=BODY_FONT_SIZE, color=SOLAR_YELLOW), body_text(tr("per heating period", "je Heizperiode"), font_size=BODY_FONT_SIZE, color=P_WHITE)).arrange(RIGHT, buff=0.15)
        head.move_to(np.array([3.2, LEGEND_Y, 0.0]))
        names = VGroup(*[body_text(name, font_size=BODY_FONT_SIZE, color=color).move_to(np.array([x, floor - 0.3, 0.0])) for x, color, name in spots.values()])

        def column(key):
            x, color, _name = spots[key]
            height = max(0.02, trackers[key].get_value() * unit)
            return Rectangle(width=1.0, height=height, color=color, fill_color=color, fill_opacity=0.75, stroke_width=1.2).move_to(np.array([x, floor + height / 2, 0.0]))

        bars = [always_redraw(lambda key=key: column(key)) for key in spots]
        reads = [math_readout(lambda key=key: rf"{label_number(trackers[key].get_value())}\,\mathrm{{kWh/m^{{2}}}}",
                              lambda key=key: np.array([spots[key][0], floor + trackers[key].get_value() * unit + 0.18, 0.0]),
                              size=BODY_FONT_SIZE, color=spots[key][1], edge="center") for key in spots]
        return {"frame": VGroup(base, head, names), "bars": bars, "reads": reads, **trackers}

#endregion


#region Beat 4 – Heizgrenze & Gradtagszahl

class Beat4_Gradtagszahl(Scene):
    NARRATION = [
        ("intro",
         "The twelve monthly values become one whole curve. It starts in cold January, rises into summer and falls again towards winter.",
         "Aus den zwölf Monatswerten wird eine ganze Kurve. Sie beginnt im kalten Januar, steigt bis in den Sommer und fällt zum Winter hin wieder ab."),
        ("kennzahl",
         r"A single number can sum up this year: the degree-day figure $G_{t,20/15}$. It always refers to an indoor temperature $\theta_i$.",
         r"Eine einzige Zahl kann dieses Jahr zusammenfassen: die Gradtagszahl $G_{t,20/15}$. Sie bezieht sich immer auf eine Innentemperatur $\theta_i$."),
        ("heizgrenze",
         r"Only heating days count. Above the heating limit $\theta_{HG} = 15\;^{\circ}\mathrm{C}$ the free gains cover the losses, and the heating stays off.",
         r"Dabei zählen nur Heiztage. Oberhalb der Heizgrenze $\theta_{HG} = 15\;^{\circ}\mathrm{C}$ decken die freien Gewinne die Verluste, und die Heizung bleibt aus."),
        ("konvention",
         "This limit is a convention for the calculation, not a physical limit.",
         "Diese Grenze ist eine Rechenkonvention, keine physikalische Grenze."),
        ("flaeche",
         r"Below it, the distance to the indoor temperature $\theta_i = 20\;^{\circ}\mathrm{C}$ counts on every heating day. So the area grows, rests in summer and grows on in autumn.",
         r"Darunter zählt an jedem Heiztag der Abstand zu $\theta_i = 20\;^{\circ}\mathrm{C}$ innen. So wächst die Fläche, ruht im Sommer und wächst im Herbst weiter."),
        ("prinzip",
         r"The area shows the principle of $G_{t,20/15}$: the 20 stands for the indoor temperature $\theta_i$, the 15 for the heating limit $\theta_{HG}$.",
         r"Die Fläche zeigt das Prinzip von $G_{t,20/15}$: Die 20 steht für die Innentemperatur $\theta_i$, die 15 für die Heizgrenze $\theta_{HG}$."),
        ("tageswerte",
         r"In reality the weather changes from day to day. That is why we sum the daily differences $\theta_i - \theta_e$ over all heating days.",
         r"In Wirklichkeit schwankt das Wetter von Tag zu Tag. Darum summieren wir die Tagesdifferenzen $\theta_i - \theta_e$ über alle Heiztage."),
        ("kalt",
         "If the winter is cold, the area grows and with it the degree-day figure.",
         "Ist der Winter kalt, wird die Fläche größer und damit auch die Gradtagszahl."),
        ("mild",
         "If it is mild, both stay small.",
         "Ist er mild, bleiben beide klein."),
        ("nutzen",
         r"This makes winters comparable. And with $F_{Gt} = 0.024 \cdot G_{t,20/15}$ we get the transmission loss $Q_T = F_{Gt} \cdot H_T$.",
         r"So werden Winter vergleichbar. Und mit $F_{Gt} = 0{,}024 \cdot G_{t,20/15}$ erhalten wir den Transmissionsverlust $Q_T = F_{Gt} \cdot H_T$."),
    ]
    TOPIC_ENDS = ("kennzahl", "prinzip", "mild")

    def construct(self):
        apply_scene_style(self)
        t0 = self.renderer.time

        subtitle = section_heading(tr("Heating limit & degree days", "Heizgrenze & Gradtagszahl"))
        din = _din_ref(_references.cite(("din-v-4108-6", "heizperiode")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        month = ValueTracker(0.0)
        st = _stage(with_radiator=True)
        lvl, therm = st["lvl"], st["therm"]
        theta_fn = lambda x: _theta_norm(_catmull(THETA_E, x))
        limit_f = _theta_norm(THETA_HG)
        chart = _chart(r"\theta_e\;\mathrm{in}\;\mathrm{°C}", ticks=[(_theta_norm(v), str(v)) for v in (0, 10, 20)], color=P_BLUE,
                       dx=CENTER_DX)
        dial, hand = _year_clock(month)
        driver = _drive(st, month)
        readout_x = 0.85 + CENTER_DX
        indoor_f = _theta_norm(THETA_I)
        indoor = DashedLine(chart["pt"](0.0, indoor_f), chart["pt"](1.0, indoor_f), color=P_RED, stroke_width=2.4)
        indoor_tag = math_label(r"\theta_i=20\,\mathrm{°C}", size=LABEL_FONT_SIZE, color=P_RED)
        indoor_tag.next_to(chart["pt"](1.0, indoor_f), RIGHT, buff=0.12)

        self.play(Create(chart["group"]), FadeIn(chart["months"]), run_time=1.2)
        base = month.get_value()
        theta = _trace(chart, month, base, theta_fn, P_BLUE, dots=True)
        cursor = _cursor(chart, month, base)
        self.add(theta, cursor)
        self.wait(0.8)
        self.play(month.animate.set_value(base + 12), run_time=5.7, rate_func=linear)
        theta.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "intro", used=self.renderer.time - t0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kennzahl"))
        teaser = math_label(r"G_{t,20/15}=\,?", size=BODY_FONT_SIZE + 4, color=P_ORANGE).move_to(
            np.array([readout_x + 0.9, LEGEND_Y, 0.0]))
        self.play(self._day_sweep(chart), run_time=2.8)
        self.play(FadeIn(teaser, shift=DOWN * 0.1), run_time=1.0)
        self.play(Indicate(teaser, color=P_ORANGE, scale_factor=1.15), run_time=1.0)
        self.wait(1.8)
        self.play(Create(indoor), FadeIn(indoor_tag), run_time=1.4)
        hold_for(self, self.NARRATION, "kennzahl")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "heizgrenze"))
        frame = [chart["group"], chart["months"], theta, indoor, indoor_tag]
        self.play(*_slide(self, chart, frame, -CENTER_DX), FadeOut(teaser), run_time=1.0)
        _enter_house(self, st, 1.0)
        _enter_therm(self, st, 0.8, extra=[FadeIn(dial)])
        self.add(hand)
        limit = DashedLine(chart["pt"](0.0, limit_f), chart["pt"](1.0, limit_f), color=P_ORANGE, stroke_width=2.5)
        limit_tag = math_label(r"\theta_{HG}=15\,\mathrm{°C}", size=LABEL_FONT_SIZE, color=P_ORANGE)
        limit_tag.next_to(chart["pt"](1.0, limit_f), RIGHT, buff=0.12)
        mark_y = float(thermometer_glyph(therm["top"] + DOWN * 1.30, height=1.30, level=limit_f)["column"].get_top()[1])
        therm_mark = Line(np.array([THERMO_X - 0.2, mark_y, 0.0]), np.array([THERMO_X + 0.2, mark_y, 0.0]),
                          color=P_ORANGE, stroke_width=3)
        self.play(Create(limit), FadeIn(limit_tag), Create(therm_mark), run_time=1.2)
        base = month.get_value()
        strips = always_redraw(lambda: self._heating_strips(chart, month, base))
        cursor = _cursor(chart, month, base)
        self.add(strips, cursor, driver)
        self.play(month.animate.set_value(base + 12), run_time=3.8, rate_func=linear)
        strips.clear_updaters()
        self.remove(cursor, driver)
        warm = [x for x in np.linspace(0.0, 12.0, 241) if _catmull(THETA_E, x) >= THETA_HG]
        free = body_text(tr("heating off", "Heizung aus"), font_size=LABEL_FONT_SIZE, color=SOLAR_YELLOW).move_to(
            chart["pt"](_month_fx((warm[0] + warm[-1]) / 2), 0.0) + UP * 0.28)
        self.play(FadeIn(free), run_time=0.6)
        hold_for(self, self.NARRATION, "heizgrenze")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "konvention"))
        self.play(Indicate(limit, color=P_WHITE, scale_factor=1.0), Indicate(limit_tag, color=P_WHITE, scale_factor=1.0),
                  lvl["heat"].animate.set_value(0.0), run_time=1.6)
        hold_for(self, self.NARRATION, "konvention")

        base = month.get_value()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "flaeche"))
        area = self._degree_area(chart, month, base, shift=0.0, color=P_ORANGE, opacity=0.34)
        gt = math_readout(lambda: rf"G_{{t,20/15}}={label_number(round(_degree_days(float(np.clip(month.get_value() - base, 0, 12))), -1))}"
                                  r"\;\frac{\mathrm{Kd}}{\mathrm{a}}",
                          np.array([readout_x, LEGEND_Y - 0.08, 0.0]), size=BODY_FONT_SIZE, color=P_ORANGE, edge="left")
        cursor = _cursor(chart, month, base)
        _leave_stage(self, st, therm_mark, strips, free, dial, hand,
                     anims=_slide(self, chart, [*frame, limit, limit_tag], CENTER_DX), run_time=1.4)
        self.wait(1.4)
        self.add(area, cursor, gt)
        self.play(month.animate.set_value(base + 12), run_time=5.4, rate_func=linear)
        area.clear_updaters()
        self.remove(cursor)
        hold_for(self, self.NARRATION, "flaeche")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "prinzip"))
        self.play(Indicate(area, color=P_WHITE, scale_factor=1.0), run_time=1.6)
        self.play(self._day_sweep(chart), run_time=2.4)
        self.play(Indicate(VGroup(indoor, indoor_tag), color=P_WHITE, scale_factor=1.0), run_time=1.4)
        self.wait(1.4)
        self.play(Indicate(VGroup(limit, limit_tag), color=P_WHITE, scale_factor=1.0), run_time=1.4)
        hold_for(self, self.NARRATION, "prinzip")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "tageswerte"))
        daily = self._daily_values(chart)
        daily_note = note_line(tr("Principle diagram — real degree-day figures come from daily values", "Prinzipdarstellung — reale Gradtagszahlen aus Tageswerten"), color=P_ORANGE, y=NOTE_Y)
        self.play(Create(daily, run_time=1.6, rate_func=linear), FadeIn(daily_note), run_time=1.6)
        hold_for(self, self.NARRATION, "tageswerte", during=lambda rt: [self._day_sweep(chart)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kalt"))
        g_cold, g_mild = (round(_degree_days(12.0, shift), -1) for shift in (-2.0, 2.0))
        cold = _curve(chart, lambda x: _theta_norm(_catmull(THETA_E, x) - 2.0), P_BLUE, width=3.0)
        mild = _curve(chart, lambda x: _theta_norm(_catmull(THETA_E, x) + 2.0), P_ORANGE, width=3.0)
        cold_area = self._degree_area(chart, ValueTracker(12.0), 0.0, shift=-2.0, color=P_BLUE, opacity=0.22)
        mild_area = self._degree_area(chart, ValueTracker(12.0), 0.0, shift=2.0, color=P_ORANGE, opacity=0.45)
        cold_area.clear_updaters()
        mild_area.clear_updaters()
        cold_gt = math_label(tr(rf"G_{{t,\mathrm{{cold}}}}={label_number(g_cold, 0)}\,\frac{{\mathrm{{Kd}}}}{{\mathrm{{a}}}}", rf"G_{{t,\mathrm{{kalt}}}}={label_number(g_cold, 0)}\,\frac{{\mathrm{{Kd}}}}{{\mathrm{{a}}}}"), size=BODY_FONT_SIZE,
                             color=P_BLUE).move_to(np.array([-0.7, LEGEND_Y, 0.0]))
        mild_gt = math_label(rf"G_{{t,\mathrm{{mild}}}}={label_number(g_mild, 0)}\,\frac{{\mathrm{{Kd}}}}{{\mathrm{{a}}}}", size=BODY_FONT_SIZE,
                             color=P_ORANGE).move_to(np.array([2.5, LEGEND_Y, 0.0]))
        self.remove(gt)
        self.play(FadeOut(daily), FadeOut(daily_note), FadeOut(area), FadeOut(gt), *_shade(theta, 0.3), run_time=0.8)
        self.play(Create(cold), FadeIn(cold_area), FadeIn(cold_gt), run_time=2.0)
        hold_for(self, self.NARRATION, "kalt")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "mild"))
        self.play(Create(mild), FadeIn(mild_area), FadeIn(mild_gt), run_time=2.0)
        hold_for(self, self.NARRATION, "mild")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nutzen"))
        g_year = round(_degree_days(12.0), -2)
        row, box, items = math_panel([
            ("f", r"F_{Gt}", LOSS_BLUE), (None, "=", P_WHITE),
            (None, rf"{label_number(0.024, 3)}\,\frac{{\mathrm{{kKh}}}}{{\mathrm{{Kd}}}}", P_WHITE), (None, r"\cdot", P_WHITE),
            ("gt", rf"G_{{t,20/15}}={label_number(g_year)}\,\frac{{\mathrm{{Kd}}}}{{\mathrm{{a}}}}", P_ORANGE), (None, "=", P_WHITE),
            (None, rf"{label_number(0.024 * g_year)}\,\frac{{\mathrm{{kKh}}}}{{\mathrm{{a}}}}", P_WHITE),
            ("qt", r"\quad Q_{T}=F_{Gt}\cdot H_{T}", P_PRIMARY),
        ], size=FORMULA_FONT_SIZE - 8, edge_buff=1.76)
        self.wait(1.6)
        self.play(Create(box), FadeIn(VGroup(*[part for part in row if part is not items["qt"]])), run_time=1.2)
        ring = highlight_param(items, "gt", color=P_ORANGE)
        self.wait(1.2)
        self.play(Create(ring), Indicate(VGroup(cold_gt, mild_gt), color=P_WHITE, scale_factor=1.0), run_time=1.2)
        self.wait(1.0)
        self.play(FadeIn(items["qt"]), run_time=1.0)
        hold_for(self, self.NARRATION, "nutzen")

        self.play(FadeOut(box), FadeOut(row), FadeOut(ring), run_time=0.4)
        _wrap_up(self, keep=[subtitle, din])

    @staticmethod
    def _day_sweep(chart):
        """📏 The daily difference θ_i − θ_e as a white gauge line that runs over the heating days of the year and skips the days without heating."""
        days = [x for x in np.linspace(0.0, 12.0, 241) if _catmull(THETA_E, x) < THETA_HG]
        ends = lambda x: (chart["pt"](_month_fx(x), _theta_norm(_catmull(THETA_E, x))), chart["pt"](_month_fx(x), _theta_norm(THETA_I)))
        gauge = VGroup(Line(*ends(days[0]), color=P_WHITE, stroke_width=4), Dot(ends(days[0])[0], radius=0.07, color=P_WHITE), Dot(ends(days[0])[1], radius=0.07, color=P_WHITE))

        def step(mob, alpha):
            low, high = ends(days[min(len(days) - 1, int(alpha * len(days)))])
            mob[0].put_start_and_end_on(low, high)
            mob[1].move_to(low)
            mob[2].move_to(high)

        return UpdateFromAlphaFunc(gauge, step, rate_func=linear, remover=True)

    @staticmethod
    def _degree_area(chart, month, base, *, shift, color, opacity):
        """🟧 Area between the indoor temperature θ_i and the outdoor curve on the heating days, filled up to the year cursor."""
        indoor_f = _theta_norm(THETA_I)

        def build():
            reach = float(np.clip(month.get_value() - base, 0.0, 12.0))
            group = VGroup()
            if reach <= 0.02:
                return group
            run = []

            def flush():
                if len(run) > 1:
                    pts = [chart["pt"](_month_fx(x), _theta_norm(t)) for x, t in run]
                    pts += [chart["pt"](_month_fx(x), indoor_f) for x, _t in reversed(run)]
                    group.add(Polygon(*pts, fill_color=color, fill_opacity=opacity, stroke_width=0))
                run.clear()

            for x in np.linspace(0.0, reach, max(3, int(reach * 24) + 1)):
                t = _catmull(THETA_E, x) + shift
                if t < THETA_HG:
                    run.append((float(x), t))
                else:
                    flush()
            flush()
            return group

        return always_redraw(build)

    @staticmethod
    def _heating_strips(chart, month, base):
        """🔥 The heating season marked on the time axis as far as the year cursor has come."""
        reach = float(np.clip(month.get_value() - base, 0.0, 12.0))
        group = VGroup()
        run = []

        def flush():
            if len(run) > 1:
                line = Line(chart["pt"](_month_fx(run[0]), 0.0), chart["pt"](_month_fx(run[-1]), 0.0), color=P_ORANGE,
                            stroke_width=7, stroke_opacity=0.85)
                group.add(line.set_cap_style(CapStyleType.ROUND))
            run.clear()

        for x in np.linspace(0.0, reach, max(3, int(reach * 12) + 1)):
            if _catmull(THETA_E, x) < THETA_HG:
                run.append(float(x))
            else:
                flush()
        flush()
        return group

    @staticmethod
    def _daily_values(chart):
        """📆 Daily outdoor temperatures scatter around the monthly mean — the basis of the real G_{t,20/15}."""
        rng = np.random.default_rng(11)
        xs = np.linspace(0.0, 12.0, 183)
        walk = np.cumsum(rng.normal(0.0, 1.0, xs.size))
        walk -= np.linspace(walk[0], walk[-1], xs.size)
        walk = 2.2 * walk / max(1e-6, float(np.abs(walk).max())) + rng.normal(0.0, 0.9, xs.size)
        month_of = np.minimum(xs.astype(int), 11)
        walk -= np.array([walk[month_of == i].mean() for i in range(12)])[month_of]
        line = VMobject(color=P_BLUE, stroke_width=1.3, stroke_opacity=0.5)
        line.set_points_as_corners([chart["pt"](_month_fx(x), float(np.clip(_theta_norm(_catmull(THETA_E, x) + w), 0.0, 1.0)))
                                    for x, w in zip(xs, walk)])
        return line

#endregion
