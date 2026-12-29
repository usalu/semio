

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))
_theme_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")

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
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
NOTE_BAND_Y = _manim_module.NOTE_BAND_Y
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
cross_mark = _manim_module.cross_mark
dim_arrow = _manim_module.dim_arrow
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
highlight_param = _manim_module.highlight_param
in_place = _manim_module.in_place
fitted_staffage = _manim_module.fitted_staffage
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
furnish = _manim_module.furnish
SAFE_LEFT = _manim_module.SAFE_LEFT
SAFE_RIGHT = _manim_module.SAFE_RIGHT
sun_glyph = _manim_module.sun_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
pulse_flashes = _manim_module.pulse_flashes
thermometer_glyph = _manim_module.thermometer_glyph
window_opening = _manim_module.window_opening
_scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
daylight, glow, warm_top, ground_band = _scenery.daylight, _scenery.glow, _scenery.warm_top, _scenery.ground_band
energy_tank = _manim_module.energy_tank

_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Bedarf vs. Leistung"

POWER = P_RED
ENERGY = P_CYAN
TIME = P_YELLOW
H_T = P_ORANGE
H_V = P_BLUE
DELTA_T = P_YELLOW

PROFILE_N = 8760
PLOT_N = 365
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
H_T_VAL, H_V_VAL = _example.H_T_W_K, _example.H_V_W_K
THETA_I = _example.THETA_I_WINTER_C
THETA_E = _example.THETA_E_DESIGN_C
DESIGN_DT = _example.D_THETA_DESIGN_K
PEAK_KW = (H_T_VAL + H_V_VAL) * DESIGN_DT / 1000.0
GAIN_LIMIT = 11.85

BASE_Y = -1.05
WIDE_ORIGIN = np.array([-4.5, -0.75, 0.0])
WIDE_W, WIDE_H = 10.4, 2.8
READ_X = 0.6
#region DIN citation
def _din_ref(text: str, title=None):
    """📖 Standards citation for the beat in the top-right corner, flowed into lines that stay right of the beat title."""
    room = config.frame_width / 2 - 0.30 - (title.get_right()[0] + 0.30) if title is not None else 9.0
    room = min(room, 8.4)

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
# The whole chapter is told on one dataset: a synthetic year of heating power.
# Beat 1 reads its height and its area, Beat 2 names its peak, Beat 3 sorts it
# into a load-duration curve, Beat 4 draws candidate plant capacities across it.
# The curves use the full screen; the house appears only where its flows are the
# subject (Beat 2), and every explained object fades before the next one enters.

#region Data
def _annual_load(n: int = PROFILE_N, seed: int = 5) -> np.ndarray:
    """📉 Synthetic annual heating-power profile, normalised to its own peak.

    Shape only — a cosine season plus multi-day weather driving ``θ_i − θ_e``
    below the building heating limit that the free gains lower to ``GAIN_LIMIT`` — set so that the year sums up to the 11 500 kWh/a of the running example —, one sample per hour of the year. It is deliberately
    not measured data; multiplying by ``PEAK_KW`` is what gives the beats real
    kW/kWh.
    """
    rng = np.random.default_rng(seed)
    t = np.linspace(0.0, 1.0, n)
    window = 240
    noise = np.convolve(rng.normal(0.0, 1.0, n + 2 * window), np.ones(window) / window, "same")[window:window + n]
    theta_e = 9.0 - 9.5 * np.cos(2 * np.pi * t) + 3.0 * noise / noise.std()
    load = np.maximum(0.0, GAIN_LIMIT - theta_e)
    return load / load.max()


def _plot_samples(values: np.ndarray, n: int = PLOT_N) -> np.ndarray:
    """🎯 Evenly spaced picks of an hourly series — what the chart actually draws; the pick nearest to the coldest hour is that hour itself, so the drawn peak is the peak of the series."""
    picks = np.linspace(0, len(values) - 1, n).round().astype(int)
    picks[np.argmin(np.abs(picks - int(np.argmax(values))))] = int(np.argmax(values))
    return values[picks]


def _cumulative(load: np.ndarray) -> np.ndarray:
    """∑ Energy in kWh after each hour — the rectangle rule with Δt = 1 h."""
    return np.concatenate([[0.0], np.cumsum(load) * PEAK_KW])


def _energy_at(cum: np.ndarray, frac: float) -> float:
    """🔢 Energy collected up to a fraction of the year, in kWh."""
    return float(np.interp(frac * (len(cum) - 1), np.arange(len(cum)), cum))
#endregion


#region Stage
def _wide_chart(y_src: str = r"\dot{Q}\;\mathrm{in}\;\mathrm{kW}"):
    """🖼️ Full-width chart on the shared baseline — the curve is the subject, nothing shares its screen."""
    return _chart(WIDE_ORIGIN, WIDE_W, WIDE_H, r"t", y_src)


def _wide_tank(color=ENERGY):
    """🔋 Abstract energy-quantity gauge (the accumulated kWh, not a physical store) left of the wide chart, as tall as its plot area."""
    height = WIDE_H - 0.2
    return energy_tank(np.array([-6.0, WIDE_ORIGIN[1] + height / 2, 0.0]), height=height, width=0.7, color=color, level=0.0)


def _card(name: str, src: str, color: str, at, *, filled: bool):
    """🪪 Titled quantity card — the same small year curve read as a height at one moment (``filled`` false) or as the area under it (``filled`` true), with the name above and the typeset symbol with its unit below."""
    x_len, y_len = 2.6, 1.0
    xs = np.linspace(0.0, 1.0, 60)
    ys = 0.28 + 0.62 * np.cos(np.pi * xs) ** 2 * (0.85 + 0.15 * np.cos(9.0 * np.pi * xs))
    at_ = lambda x, y: np.array([x * x_len, y * y_len, 0.0])
    curve = VMobject(color=P_WHITE if filled else color, stroke_width=2.6).set_points_as_corners([at_(x, y) for x, y in zip(xs, ys)])
    base = Line(at_(0.0, 0.0), at_(1.0, 0.0), color=P_WHITE, stroke_width=2.0)
    k = 52
    mark = Polygon(*[at_(x, y) for x, y in zip(xs, ys)], at_(1.0, 0.0), at_(0.0, 0.0), fill_color=color, fill_opacity=0.5, stroke_width=0) if filled else \
        VGroup(Line(at_(xs[k], 0.0), at_(xs[k], ys[k]), color=color, stroke_width=5.0), Dot(at_(xs[k], ys[k]), radius=0.08, color=color))
    picture = VGroup(mark, curve, base)
    inner = VGroup(body_text(name, font_size=BODY_FONT_SIZE + 2, color=color), picture,
                   math_label(src, size=FORMULA_FONT_SIZE, color=color)).arrange(DOWN, buff=0.3)
    frame = RoundedRectangle(width=4.0, height=3.0, corner_radius=0,
                             color=color, stroke_width=_theme_module.CHROME_BORDER)
    return VGroup(frame, inner).move_to(at)


def _hide(scene, *mobs, run_time: float = 0.5):
    """🫥 Fade out what has been explained so the next step starts on a clean screen; live readouts stop first."""
    for mob in mobs:
        for part in mob.get_family():
            part.clear_updaters()
    scene.play(*[FadeOut(m) for m in mobs], run_time=run_time)
#endregion


#region Chart
def _chart(origin, x_len: float, y_len: float, x_src: str, y_src: str):
    """📐 Axis cross with arrow tips, typeset axis names and a unit-square mapper."""
    o = np.array(origin, dtype=float)
    x_ax = Arrow(o, o + RIGHT * x_len, buff=0, stroke_width=2.4, color=P_WHITE,
                 tip_length=0.15, max_tip_length_to_length_ratio=0.06)
    y_ax = Arrow(o, o + UP * y_len, buff=0, stroke_width=2.4, color=P_WHITE,
                 tip_length=0.15, max_tip_length_to_length_ratio=0.08)
    xl = math_label(x_src, size=LABEL_FONT_SIZE, color=P_WHITE).next_to(x_ax.get_end(), RIGHT, buff=0.14)
    yl = math_label(y_src, size=LABEL_FONT_SIZE, color=P_WHITE).next_to(y_ax.get_end(), UP, buff=0.22)

    def pt(fx: float, fy: float):
        return o + RIGHT * float(fx) * x_len + UP * float(fy) * y_len

    return {"o": o, "x": x_ax, "y": y_ax, "xl": xl, "yl": yl, "pt": pt, "x_len": x_len, "y_len": y_len,
            "group": VGroup(x_ax, y_ax, xl, yl)}


def _kw_ticks(chart, y_max_kw: float, values=None):
    """📏 Power ticks on the y axis — the height of the curve read off in kW."""
    group = VGroup()
    for v in values or range(2, int(y_max_kw - 0.5) + 1, 2):
        f = v / y_max_kw
        group.add(Line(chart["pt"](0, f) + LEFT * 0.07, chart["pt"](0, f) + RIGHT * 0.07, color=P_WHITE, stroke_width=2))
        group.add(math_label(rf"{v}", chart["pt"](0, f) + LEFT * 0.20 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right"))
    return group


def _month_labels(chart):
    """🗓️ Twelve month names under the year axis."""
    names = ("Jan", "Feb", tr("Mar", "Mär"), "Apr", tr("May", "Mai"), "Jun", "Jul", "Aug", "Sep", tr("Oct", "Okt"), "Nov", tr("Dec", "Dez"))
    return VGroup(*[
        math_label(rf"\text{{{m}}}", chart["pt"]((i + 0.5) / 12, 0) + DOWN * 0.31, size=LABEL_FONT_SIZE - 3, color=P_WHITE)
        for i, m in enumerate(names)
    ])


def _hour_labels(chart, values=(0, 2000, 4000, 6000, 8760)):
    """⏱️ Hour ticks under the sorted axis."""
    group = VGroup()
    for h in values:
        f = h / PROFILE_N
        group.add(Line(chart["pt"](f, 0) + DOWN * 0.06, chart["pt"](f, 0) + UP * 0.06, color=P_WHITE, stroke_width=2))
        group.add(math_label(rf"{label_number(h)}\,\mathrm{{h}}" if h == values[-1] else label_number(h), chart["pt"](f, 0) + DOWN * 0.34, size=LABEL_FONT_SIZE - 2))
    return group


def _partial(chart, ys, frac: float, *, color=POWER, width: float = 3.0):
    """📈 The series drawn up to a fraction of the axis."""
    xs = np.linspace(0.0, 1.0, len(ys))
    k = int(np.searchsorted(xs, frac, side="right"))
    pts = [chart["pt"](x, float(y)) for x, y in zip(xs[:k], ys[:k])]
    if k < len(ys):
        pts.append(chart["pt"](frac, float(np.interp(frac, xs, ys))))
    if len(pts) < 2:
        pts = [chart["pt"](0, float(ys[0])), chart["pt"](0, float(ys[0])) + RIGHT * 0.001]
    return VMobject(color=color, stroke_width=width).set_points_as_corners(pts)


def _partial_area(chart, ys, frac: float, *, color=ENERGY, opacity: float = 0.24):
    """🟦 The area under the series up to a fraction of the axis."""
    xs = np.linspace(0.0, 1.0, len(ys))
    k = int(np.searchsorted(xs, frac, side="right"))
    pts = [chart["pt"](x, float(y)) for x, y in zip(xs[:k], ys[:k])]
    if k < len(ys):
        pts.append(chart["pt"](frac, float(np.interp(frac, xs, ys))))
    pts += [chart["pt"](max(frac, 0.0005), 0.0), chart["pt"](0.0, 0.0)]
    return Polygon(*pts, fill_color=color, fill_opacity=opacity, stroke_width=0)
#endregion


#region House and flow
def _heated_house(center, scale: float):
    """🏠 Physical-Fundamentals house with a side-view radiator hung on the inner wall under each window and three heat-loss paths.

    Two wall paths and one roof path start in the room air; no air-movement arrows are drawn.
    ``spots`` are the warm points that radiate long-wave heat.
    """
    hs = detail_house_windows(house_section(center, scale))
    bl, br = hs["bottom_left"], hs["bottom_right"]
    top_y = float(hs["top_left"][1])
    storey = hs["w_height"] / 2
    floors = (float(bl[1]), float(hs["level_1"].get_center()[1]))
    metre = room_metre(storey)
    cast = "shared-radiator-winter"
    cast_h = staffage_height(cast)
    rads = VGroup()
    for w in hs["windows"]:
        sill = float(w["sill"])
        fy = max((f for f in floors if f < sill - 1e-6), default=floors[0])
        unit = metre
        anchor = np.array([float(hs["x_l"]) + 0.02, fy, 0.0])
        rads.add(staffage(cast, unit=unit, anchor=anchor))
    wall_paths = [
        smooth_path([np.array([br[0] - 0.85 * scale - 0.2, fy + 0.4 * storey, 0.0]),
                     np.array([br[0] - 0.1, fy + 0.4 * storey + 0.02, 0.0]),
                     np.array([br[0] + 0.2, fy + 0.4 * storey + 0.12, 0.0]),
                     np.array([br[0] + 0.42, fy + 0.4 * storey + 0.52, 0.0])])
        for fy in floors
    ]
    cx = float(hs["center"][0])
    roof_x = cx + 0.8 * scale
    roof_y = top_y + 1.1 * scale * (1 - (0.8 * scale) / (1.8 * scale))
    roof_path = smooth_path([np.array([roof_x, top_y - 0.28 * scale, 0.0]), np.array([roof_x, top_y - 0.02, 0.0]),
                             np.array([roof_x + 0.03, roof_y + 0.2, 0.0]), np.array([roof_x + 0.07, roof_y + 0.5, 0.0])])
    return {
        "hs": hs, "rads": rads, "floors": floors, "storey": storey,
        "wall_paths": wall_paths, "roof_path": roof_path,
        "paths": [*wall_paths, roof_path],
        "guides": flow_guides([*wall_paths, roof_path], POWER, opacity=0.22),
        "spots": [warm_top(r) for r in rads],
    }


def _furniture(house):
    """🛋️ Catalog sofa downstairs and bookshelf with a reader upstairs at the house metre, left of where the wall heat-loss paths enter the rooms."""
    hs = house["hs"]
    unit = room_metre(house["storey"])
    edge = float(house["wall_paths"][0].get_start()[0]) - 0.2 * unit
    sofa = furnish("ventilation-furnishing-sofa", unit, house["floors"][0], right=edge)
    shelf = furnish("ventilation-furnishing-bookshelf", unit, float(hs["level_1"].get_top()[1]), right=edge)
    reader = furnish("ventilation-need-reader-upright", unit, float(hs["level_1"].get_top()[1]), right=float(shelf.get_left()[0]) - 0.4 * unit, mirror=True)
    return VGroup(sofa, shelf, reader)


def _left_note(mob, hs, y: float):
    """📝 Centre a label in the free band left of the house — fitted between the frame limit and the eave so it never touches a wall or window."""
    left, right = SAFE_LEFT + 0.1, float(hs["eave_left"][0]) - 0.15
    if mob.width > right - left:
        mob.scale_to_fit_width(right - left)
    return mob.move_to(np.array([(left + right) / 2, y, 0.0]))


def _verdict(name: str, color, counts: bool, at):
    """☑️ One line of the checklist beside the house — a tick or a cross in front of what the standard counts or ignores."""
    mark = cross_mark(size=0.11) if not counts else VGroup(
        Line(np.array([-0.13, 0.0, 0.0]), np.array([-0.04, -0.11, 0.0]), color=P_GREEN, stroke_width=3),
        Line(np.array([-0.04, -0.11, 0.0]), np.array([0.14, 0.13, 0.0]), color=P_GREEN, stroke_width=3))
    text = body_text(name, font_size=BODY_FONT_SIZE, color=color)
    mark.move_to(np.array([at[0] + 0.14, at[1], 0.0]))
    return VGroup(mark, text.next_to(mark, RIGHT, buff=0.22))


def _stand(floor_y: float, x: float, storey: float):
    """🧍 Breathing thermal occupant at true scale — 70 % of the room height, feet on the floor line at ``x``."""
    cast = "shared-person-winter"
    return staffage_motion(cast, unit=room_metre(storey), anchor=np.array([x, floor_y + 0.015, 0.0]))


def _lamp(top, height: float):
    """💡 Thermal pendant lamp hanging from ``top`` and ``height`` long, with its bulb point for the heat ripples."""
    cast = "shared-lamp-winter"
    group = staffage(cast, unit=height / staffage_height(cast))
    group.shift(top - group.get_top())
    return {"group": group, "bulb": Point(group.get_bottom() + UP * 0.2 * height)}


def _rate_stream(paths, level, rt: float, *, speed: float = 0.8, per_path: int = 8, color=POWER, color_end=P_ORANGE,
                 radius: float = 0.075):
    """💨 Particle stream whose density is the rate — ``level()`` in 0–1 decides how many particles run.

    Every particle moves at one speed, so a thicker stream means more energy per second, never a faster one.
    """
    start_c, end_c = ManimColor(color), ManimColor(color_end)
    parts, meta = VGroup(), []
    for i, path in enumerate(paths):
        for k in range(per_path):
            p = Ellipse(width=radius * 2.8, height=radius * 1.15, color=color, stroke_width=0, fill_opacity=0.0)
            p.move_to(path.point_from_proportion(0.0))
            parts.add(p)
            meta.append((path, k, (0.618 * k + 0.31 * i) % 1.0))
    cycles = speed * rt

    def update(group, alpha):
        lv = float(np.clip(level(), 0.0, 1.0)) * per_path
        for p, (path, k, off) in zip(group, meta):
            t = (alpha * cycles + off) % 1.0
            p.move_to(path.point_from_proportion(t))
            t0, t1 = max(0.0, t - 0.02), min(1.0, t + 0.02)
            tangent = path.point_from_proportion(t1) - path.point_from_proportion(t0)
            p.set_angle(float(np.arctan2(tangent[1], tangent[0])))
            fade = min(1.0, t / 0.08, (1.0 - t) / 0.10) * float(np.clip(lv - k, 0.0, 1.0))
            p.set_fill(interpolate_color(start_c, end_c, t), opacity=max(0.0, 0.92 * fade))

    return UpdateFromAlphaFunc(parts, update, remover=True, rate_func=linear)


def _strip(chart, ys, *, color=P_WHITE, width: float = 0.035):
    """🔦 A bright slice that runs through the area under the series hour by hour — the energy is read as the sum of slices."""
    xs = np.linspace(0.0, 1.0, len(ys))
    height = lambda f: float(np.interp(f, xs, ys))

    def outline(f):
        side = np.linspace(f, min(1.0, f + width), 5)
        return [*[chart["pt"](x, height(x)) for x in side], chart["pt"](side[-1], 0.0), chart["pt"](f, 0.0)]

    return UpdateFromAlphaFunc(Polygon(*outline(0.0), stroke_width=0, fill_color=color, fill_opacity=0.45),
                               lambda mob, alpha: mob.set_points_as_corners([*outline(alpha * 0.8), outline(alpha * 0.8)[0]]), rate_func=linear, remover=True)


def _life(house, level, rt: float, *, paths=None, speed: float = 0.8):
    """🔥 The losses of the house at work for ``rt`` seconds — one stream per loss path."""
    return [_rate_stream(house["paths"] if paths is None else paths, level, rt, speed=speed)]


def _ramp(tracker, to: float, *, rate_func=smooth):
    """⏩ Move a tracker to ``to`` — pass ``linear`` where the movement itself must stay proportional to time."""
    start = tracker.get_value()
    return UpdateFromAlphaFunc(tracker, lambda m, a: m.set_value(start + (to - start) * a), rate_func=rate_func)
#endregion


#region Formula panel
def _snap(mob):
    """📸 Static copy of a live readout — safe to fly into a formula slot."""
    snap = mob.copy()
    snap.clear_updaters()
    for m in snap.get_family():
        m.clear_updaters()
    return snap


def _twin(scene, src):
    """👯 Static on-screen copy of a readout (or of a list of readouts) that flies into a formula slot while the readout stays."""
    twin = VGroup(*[_snap(m) for m in src]) if isinstance(src, (list, tuple)) else _snap(src)
    scene.add(twin)
    return twin


def _fill_panel(scene, stage, prefix, panel, sources, *, later=(), run_time: float = 2.0):
    """🧲 Every named formula slot is fed by the drawn quantity it stands for, then the rest of the formula appears.

    ``sources`` maps a slot key to the on-screen readout it is read from; a copy of the readout lights up
    and reappears in its slot through the declared transition ``prefix.key``, so no number flies across the picture.
    The slots named in ``later`` stay empty until the scene fills them itself.
    """
    row, box, items = panel
    targets = [items[key] for key in (*sources, *later)]
    rest = VGroup(*[m for m in row.submobjects if all(m is not t for t in targets)])
    for part in row.get_family():
        part._layout_zone = "formula"
    scene.play(*[in_place(stage.transition(f"{prefix}.{key}", source=_twin(scene, src), target=items[key])) for key, src in sources.items()], run_time=run_time * 0.75)
    scene.play(FadeIn(rest), Create(box), run_time=1.0)


def _clear_stage(scene, keep, run_time: float = 0.6):
    """🧹 Fade out everything but the persistent title block, stopping the live updaters first."""
    leaving = [m for m in scene.mobjects if all(m is not k for k in keep)]
    for m in leaving:
        m.clear_updaters()
    scene.play(*[FadeOut(m) for m in leaving], run_time=run_time)
#endregion
#endregion


#region Beat 1 – Leistung ist eine Rate, Energie eine Menge

class Beat1_LeistungUndEnergie(Scene):
    NARRATION = [
        ("zahlen",
         "Let us turn to the heating itself. We describe it with two numbers: with the power and with the energy.",
         "Kommen wir zur Heizung selbst. Wir beschreiben sie mit zwei Zahlen: mit der Leistung und mit der Energie."),
        ("fehler",
         "Mixing them up is the classic beginner's mistake, so now we separate them cleanly.",
         "Beide zu verwechseln ist der klassische Anfängerfehler, deshalb trennen wir sie jetzt sauber."),
        ("jahr",
         "Here we plot the heating power of our building for a whole year: January on the left, December on the right.",
         "Hier zeichnen wir die Heizleistung unseres Gebäudes auf, ein ganzes Jahr lang: links der Januar, rechts der Dezember."),
        ("saison",
         "On cold days it is high, and all summer long it stays at zero.",
         "An kalten Tagen ist sie hoch, und den ganzen Sommer über liegt sie bei null."),
        ("hoehe",
         r"If we pick out one moment, the height of the curve is the power $\dot{Q}$. On another day we read off another value.",
         r"Greifen wir einen Moment heraus, dann ist die Höhe der Kurve die Leistung $\dot{Q}$. An einem anderen Tag lesen wir einen anderen Wert ab."),
        ("rate",
         "Power tells us how fast energy is flowing right now. Its unit is the kilowatt: the more kilowatts, the denser the flow.",
         "Die Leistung sagt uns, wie schnell Energie gerade fließt. Ihre Einheit ist das Kilowatt: Je mehr Kilowatt, desto dichter der Strom."),
        ("summe",
         "If we add up the power over time, we get the energy $Q$. Winter adds a lot, summer nothing.",
         "Zählen wir die Leistung über die Zeit zusammen, erhalten wir die Energie $Q$. Im Winter kommt viel dazu, im Sommer nichts."),
        ("kwh",
         "This sum is the area under the curve. Its unit is the kilowatt-hour.",
         "Diese Summe ist die Fläche unter der Kurve. Ihre Einheit ist die Kilowattstunde."),
        ("produkt",
         "We can see this on a small scale: power times time gives energy. One kilowatt for one hour is exactly one kilowatt-hour.",
         "Das sehen wir schon im Kleinen: Leistung mal Zeit ergibt Energie. Ein Kilowatt, eine Stunde lang, ist genau eine Kilowattstunde."),
        ("trennung",
         "This relation from the fundamentals also separates the two terms: the load is a power, the demand is an energy.",
         "Diese Beziehung aus den Grundlagen trennt auch die beiden Begriffe: Die Last ist eine Leistung, der Bedarf eine Energie."),
    ]
    TOPIC_ENDS = ("hoehe", "trennung")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Power is a rate, energy is an amount", "Leistung ist eine Rate, Energie eine Menge"))
        din = _din_ref(_references.cite(("din-v-4108-6", "symbole")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "zahlen"))
        self.play(FadeIn(caption), run_time=0.3)

        load = _annual_load()
        ys = _plot_samples(load)
        xs = np.linspace(0.0, 1.0, len(ys))
        cum = _cumulative(load)
        q_year = round(float(cum[-1]), -2)
        year, drawn = ValueTracker(0.0), ValueTracker(0.0)

        def p_frac():
            return float(np.interp(year.get_value(), xs, ys))

        chart = _wide_chart()
        kw_ticks = _kw_ticks(chart, PEAK_KW)
        months = _month_labels(chart)
        tank = _wide_tank()
        q_tag = math_label(r"Q\;\mathrm{in}\;\mathrm{kWh}", tank["cap"].get_top() + UP * 0.28, size=LABEL_FONT_SIZE, color=ENERGY)
        p_card = _card(tr("Power", "Leistung"), r"\dot{Q}\;\mathrm{in}\;\mathrm{kW}", POWER, np.array([-2.9, 0.25, 0.0]), filled=False)
        q_card = _card(tr("Energy", "Energie"), r"Q\;\mathrm{in}\;\mathrm{kWh}", ENERGY, np.array([2.9, 0.25, 0.0]), filled=True)
        neq = math_label("≠", np.array([0.0, 0.15, 0.0]), size=FORMULA_FONT_SIZE + 12, color=P_WHITE)

        curve = always_redraw(lambda: _partial(chart, ys, max(drawn.get_value(), year.get_value())))
        knob = always_redraw(lambda: Dot(chart["pt"](year.get_value(), p_frac()), radius=0.07, color=POWER))
        p_read = math_readout(lambda: rf"\dot{{Q}} = {label_number(p_frac() * PEAK_KW, 1)}\,\mathrm{{kW}}",
                              np.array([-1.0, 1.30, 0.0]), color=POWER)
        stem = always_redraw(lambda: DashedLine(chart["pt"](year.get_value(), 0), chart["pt"](year.get_value(), p_frac()),
                                                color=P_YELLOW, stroke_width=2.4))
        peak_i = int(np.argmax(ys))
        peak_pt = chart["pt"](peak_i / (len(ys) - 1), 1.0)
        tag_cold = math_label(tr(r"\text{cold: high}", r"\text{kalt: hoch}"), peak_pt + LEFT * 0.18 + DOWN * 0.1, size=LABEL_FONT_SIZE, color=POWER, edge="right")
        tag_warm = math_label(tr(r"\text{Summer: zero}", r"\text{Sommer: null}"), chart["pt"](0.5, 0.0) + UP * 0.45, size=LABEL_FONT_SIZE, color=P_WHITE)

        said = lambda card: FadeIn(VGroup(card[1][0], card[1][1][0], card[1][2]))
        self.play(FadeIn(p_card[0]), FadeIn(q_card[0]), run_time=1.2)
        self.play(*[Create(line) for card in (p_card, q_card) for line in card[1][1][1:]], run_time=1.8)
        self.wait(0.3)
        self.play(said(p_card), run_time=1.0)
        self.wait(0.2)
        self.play(said(q_card), run_time=1.0)
        hold_for(self, N, "zahlen", used=0.3 + 1.2 + 1.8 + 0.3 + 1.0 + 0.2 + 1.0)

        caption = swap_caption(self, caption, subtitle_text(N, "fehler"))
        self.play(FadeIn(neq, scale=1.6), run_time=1.2)
        self.play(Indicate(p_card[1][1][0], color=P_WHITE, scale_factor=1.0), Indicate(q_card[1][1][0], color=P_WHITE, scale_factor=1.0),
                  run_time=1.4)
        hold_for(self, N, "fehler")
        _hide(self, p_card, q_card, neq)

        caption = swap_caption(self, caption, subtitle_text(N, "jahr"))
        self.play(Create(chart["group"]), FadeIn(kw_ticks), FadeIn(months), run_time=1.6)
        self.add(curve, knob)
        self.play(_ramp(year, 1.0, rate_func=linear), run_time=4.8)
        drawn.set_value(1.0)
        hold_for(self, N, "jahr")

        caption = swap_caption(self, caption, subtitle_text(N, "saison"))
        self.play(FadeIn(tag_cold, shift=LEFT * 0.2), Indicate(knob, color=POWER, scale_factor=1.5), run_time=1.4)
        self.play(FadeIn(tag_warm, shift=UP * 0.2), run_time=1.4)
        hold_for(self, N, "saison")
        _hide(self, tag_cold, tag_warm)

        caption = swap_caption(self, caption, subtitle_text(N, "hoehe"))
        self.add(stem)
        p_read.update()
        self.play(FadeIn(p_read), run_time=0.6)
        self.play(_ramp(year, 0.06), run_time=1.8)
        self.play(Indicate(stem, color=P_YELLOW, scale_factor=1.0), run_time=1.2)
        self.wait(0.6)
        self.play(_ramp(year, 0.94), run_time=2.8)
        hold_for(self, N, "hoehe")

        caption = swap_caption(self, caption, subtitle_text(N, "rate"))
        rate_path = smooth_path([np.array([-1.0, 0.35, 0.0]), np.array([0.0, 0.42, 0.0]), np.array([1.1, 0.28, 0.0]),
                                 np.array([2.2, 0.35, 0.0])])
        rate_guides = flow_guides([rate_path], POWER, opacity=0.3)
        self.play(FadeIn(rate_guides), run_time=0.8)
        self.play(_ramp(year, 0.06), _rate_stream([rate_path], p_frac, 3.0, per_path=14, speed=0.5), run_time=3.0)
        self.play(_ramp(year, 0.94), _rate_stream([rate_path], p_frac, 3.0, per_path=14, speed=0.5), run_time=3.0)
        hold_for(self, N, "rate", during=lambda rt: [_rate_stream([rate_path], p_frac, rt, per_path=14, speed=0.5)])
        _hide(self, rate_guides, stem, p_read)

        caption = swap_caption(self, caption, subtitle_text(N, "summe"))
        area = always_redraw(lambda: _partial_area(chart, ys, year.get_value()))
        q_read = math_readout(lambda: rf"Q = {label_number(round(_energy_at(cum, year.get_value()), -2))}\,\mathrm{{kWh}}",
                              np.array([-1.0, 1.30, 0.0]), color=ENERGY)
        tank["level"].add_updater(lambda m: m.set_value(_energy_at(cum, year.get_value()) / cum[-1]))
        self.play(_ramp(year, 0.0), run_time=0.8)
        self.add(area, tank["level"])
        self.play(FadeIn(tank["group"]), FadeIn(tank["fill"]), FadeIn(q_tag), FadeIn(q_read), run_time=1.0)
        self.play(_ramp(year, 1.0, rate_func=linear), run_time=5.0)
        hold_for(self, N, "summe")

        caption = swap_caption(self, caption, subtitle_text(N, "kwh"))
        q_final = math_label(rf"Q \approx {label_number(q_year)}\,\frac{{\mathrm{{kWh}}}}{{\mathrm{{a}}}}", np.array([-1.0, 1.30, 0.0]),
                             size=BODY_FONT_SIZE, color=ENERGY, edge="left")
        self.play(in_place(stage.transition("demand.power.energy.readout-to-annual-sum", source=q_read, target=q_final)), run_time=1.2)
        self.play(Indicate(q_final, color=P_WHITE, scale_factor=1.0), run_time=1.4)
        hold_for(self, N, "kwh")
        _hide(self, tank["group"], tank["fill"], q_tag, knob)

        caption = swap_caption(self, caption, subtitle_text(N, "produkt"))
        cell = Rectangle(width=0.95, height=0.62, color=ENERGY, stroke_width=2, fill_color=ENERGY, fill_opacity=0.30)
        cell.move_to(np.array([2.7, 1.2, 0.0]))
        cell_h = math_label(r"1\,\mathrm{h}", cell.get_top() + UP * 0.30, size=LABEL_FONT_SIZE, color=TIME)
        cell_p = math_label(r"1\,\mathrm{kW}", cell.get_left() + LEFT * 0.12 + DOWN * 0.07, size=LABEL_FONT_SIZE,
                            color=POWER, edge="right")
        cell_q = math_label(r"1\,\mathrm{kWh}", cell.get_center() + DOWN * 0.07, size=LABEL_FONT_SIZE, color=ENERGY)
        self.play(FadeIn(cell), run_time=0.8)
        self.wait(1.2)
        self.play(FadeIn(cell_p), run_time=1.2)
        self.wait(0.4)
        self.play(FadeIn(cell_h), run_time=0.8)
        self.play(FadeIn(cell_q), run_time=0.8)
        panel = math_panel([
            ("q", "Q", ENERGY), (None, "=", P_WHITE), (None, r"\Sigma", P_WHITE), ("p", "\\dot{Q}_{i}", POWER),
            (None, r"\cdot", P_WHITE), ("dt", r"\Delta t", TIME), (None, r"\;\;\to\;\;", P_WHITE),
            ("u1", r"1\,\mathrm{kW}", POWER), (None, r"\cdot", P_WHITE), ("u2", r"1\,\mathrm{h}", TIME),
            (None, "=", P_WHITE), ("u3", r"1\,\mathrm{kWh}", ENERGY),
        ])
        _fill_panel(self, stage, "demand.power.energy.fill", panel, {"q": q_final, "p": cell_p, "dt": cell_h, "u1": cell_p, "u2": cell_h, "u3": cell_q})
        hold_for(self, N, "produkt")

        caption = swap_caption(self, caption, subtitle_text(N, "trennung"))
        tag_load = math_label(tr(r"\text{Load}", r"\text{Last}"), peak_pt + LEFT * 0.18 + DOWN * 0.1, size=LABEL_FONT_SIZE, color=POWER, edge="right")
        tag_demand = math_label(tr(r"\text{Demand}", r"\text{Bedarf}"), chart["pt"](0.952, 0.12), size=LABEL_FONT_SIZE - 3, color=P_WHITE)
        self.wait(2.4)
        self.play(Create(highlight_param(panel[2], "p", color=POWER)), FadeIn(tag_load), run_time=1.4)
        self.play(Create(highlight_param(panel[2], "q", color=ENERGY)), FadeIn(tag_demand), run_time=1.4)
        hold_for(self, N, "trennung")

        _clear_stage(self, (subtitle, din))
        self.wait(0.4)

#endregion


#region Beat 2 – Die Normheizlast nach DIN EN 12831-1

def _lvl(temp: float) -> float:
    """🌡️ Thermometer fill for a temperature on the −25…25 °C scale shared by both glyphs."""
    return float(np.clip((temp + 25.0) / 50.0, 0.0, 1.0))


def _liquid(glyph) -> float:
    """🌡️ Height at which the liquid column of a thermometer ends in the picture."""
    return float(glyph["column"].get_top()[1])


def _norm_thermometers(theta_e, x_i: float, x_e: float, arrow_x: float, bulb_y: float, height: float):
    """🌡️ Indoor and outdoor thermometer of the design day, whose Δθ line spans exactly their two liquid levels."""
    th_i = thermometer_glyph(np.array([x_i, bulb_y, 0.0]), height=height, color=P_RED, level=_lvl(THETA_I))
    th_e = thermometer_glyph(np.array([x_e, bulb_y, 0.0]), height=height, color=P_BLUE, level=_lvl(theta_e.get_value()))
    th_e["level"].add_updater(lambda m: m.set_value(_lvl(theta_e.get_value())))

    def guide(glyph, x):
        return always_redraw(lambda: DashedLine(np.array([x + 0.14, _liquid(glyph), 0.0]), np.array([arrow_x, _liquid(glyph), 0.0]),
                                                color=P_YELLOW, stroke_width=1.4, stroke_opacity=0.6))

    span = always_redraw(lambda: dim_arrow(np.array([arrow_x, _liquid(th_e), 0.0]), np.array([arrow_x, _liquid(th_i), 0.0]), color=DELTA_T))
    return th_i, th_e, guide(th_i, x_i), guide(th_e, x_e), span


def _signed(value: float, digits: int = 0) -> str:
    """➖ German signed number for ``math_text`` — a real minus sign for negatives."""
    return ("−" if round(value, digits) < 0 else "") + label_number(abs(value), digits)


def _fact(name: str, value):
    """📋 One line of the standard's identity card — a label and its typeset or plain value."""
    return VGroup(body_text(name, font_size=LABEL_FONT_SIZE, color=P_PRIMARY), value).arrange(RIGHT, buff=0.2)


class Beat2_Normheizlast(Scene):
    NARRATION = [
        ("spitze",
         r"Let us stay with the power over the whole year. Its peak has a name of its own: the design heat load $\dot{Q}_H$.",
         r"Bleiben wir bei der Leistung über das ganze Jahr. Ihre Spitze hat einen eigenen Namen: die Norm-Heizlast $\dot{Q}_H$."),
        ("regeln",
         "It also has a standard of its own, DIN EN 12831-1, a symbol of its own and rules of its own.",
         "Sie hat auch eine eigene Norm, die DIN EN 12831 Teil 1, ein eigenes Formelzeichen und eigene Regeln."),
        ("extremfall",
         "It is not calculated for an ordinary day but for an artificial extreme case. Inside it stays warm, while outside it gets colder and colder.",
         "Berechnet wird sie für einen künstlichen Extremfall: Drinnen bleibt es warm, während es draußen immer kälter wird."),
        ("normtemperatur",
         r"On the design day the design outdoor temperature applies, $\theta_e = -12\;^{\circ}\mathrm{C}$. This also fixes the temperature difference, $\Delta\theta = 32\;\mathrm{K}$.",
         r"Am Auslegungstag gilt die Norm-Außentemperatur, $\theta_e = -12\;^{\circ}\mathrm{C}$. Damit steht auch die Temperaturdifferenz fest, $\Delta\theta = 32\;\mathrm{K}$."),
        ("beispieltag",
         r"The example winter day of the earlier videos is milder. There we had $\theta_e = 0\;^{\circ}\mathrm{C}$ and $\Delta\theta = 20\;\mathrm{K}$.",
         r"Der Beispiel-Wintertag aus den früheren Videos ist dagegen milder. Dort waren es $\theta_e = 0\;^{\circ}\mathrm{C}$ und $\Delta\theta = 20\;\mathrm{K}$."),
        ("raumweise",
         "For the design we go back to the coldest day and calculate the building room by room.",
         "Für die Auslegung gehen wir wieder zum kältesten Tag zurück und rechnen das Gebäude Raum für Raum durch."),
        ("verluste",
         "What matters is what counts here. It is only the losses under these design conditions.",
         "Entscheidend ist, was dabei zählt. Es sind nur die Verluste unter diesen Normbedingungen."),
        ("solar",
         "We do not rely on the sun, even if it shines into the house. Solar gains do not count as dependable heating power.",
         "Auf die Sonne verlassen wir uns nicht, auch wenn sie ins Haus scheint. Solare Gewinne gelten nicht als verlässliche Heizleistung."),
        ("intern",
         "Nor do we count what people and lamps give off. Internal gains are left out as well.",
         "Ebenso wenig rechnen wir an, was Personen und Lampen abgeben. Auch interne Gewinne bleiben außen vor."),
        ("transmission",
         r"The losses take two paths. The envelope supplies, in simplified form, the transmission heat transfer coefficient $H_T = 115\;\mathrm{W/K}$.",
         r"Die Verluste nehmen zwei Wege. Die Hülle liefert, vereinfacht gerechnet, den Transmissions-Wärmetransferkoeffizienten $H_T = 115\;\mathrm{W/K}$."),
        ("lueftung",
         r"The air exchange supplies the ventilation heat transfer coefficient $H_V = 75\;\mathrm{W/K}$.",
         r"Der Luftaustausch liefert den Lüftungs-Wärmetransferkoeffizienten $H_V = 75\;\mathrm{W/K}$."),
        ("summe",
         r"We add both and multiply by $\Delta\theta = 32\;\mathrm{K}$. This gives the design heat load $\dot{Q}_H = 6.08\;\mathrm{kW}$.",
         r"Wir zählen beide zusammen und multiplizieren mit $\Delta\theta = 32\;\mathrm{K}$. So erhalten wir die Norm-Heizlast $\dot{Q}_H = 6{,}08\;\mathrm{kW}$."),
        ("kilowatt",
         "In the annual curve this is the peak, and we measure it in kilowatts. Kilowatt-hours belong to the area below it.",
         "In der Jahreskurve ist das die Spitze, und die messen wir in Kilowatt. Kilowattstunden gehören dagegen zur Fläche darunter."),
        ("auslegung",
         "This peak is an important basis when we size the heating system.",
         "Diese Spitze ist eine wichtige Grundlage, wenn wir die Heizungsanlage auslegen."),
    ]
    TOPIC_ENDS = ("beispieltag", "verluste", "auslegung")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("The standard heating load per DIN EN 12831-1:2017-09", "Die Norm-Heizlast nach DIN EN 12831-1:2017-09"))
        din = _din_ref(_references.cite(("din-en-12831-1", "abschn6"), "din-ts-12831-1"), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "spitze"))
        self.play(FadeIn(caption), run_time=0.3)

        load = _annual_load()
        ys = _plot_samples(load)
        chart = _wide_chart()
        kw_ticks = _kw_ticks(chart, PEAK_KW)
        months = _month_labels(chart)
        peak_i = int(np.argmax(ys))
        peak_x = peak_i / (len(ys) - 1)
        year_curve = _partial(chart, ys, 1.0)
        peak_dot = Dot(chart["pt"](peak_x, 1.0), radius=0.08, color=POWER)
        peak_name = VGroup(math_label(r"\dot{Q}_{H}", size=BODY_FONT_SIZE, color=POWER),
                           body_text(tr("Standard heating load", "Norm-Heizlast"), font_size=LABEL_FONT_SIZE, color=POWER)).arrange(RIGHT, buff=0.18)
        peak_name.next_to(peak_dot, LEFT if peak_x > 0.5 else RIGHT, buff=0.25).shift(UP * 0.12)
        facts = VGroup(
            _fact(tr("Standard:", "Norm:"), body_text("DIN EN 12831-1:2017-09", font_size=LABEL_FONT_SIZE, color=P_WHITE)),
            _fact(tr("Symbol:", "Formelzeichen:"), math_label(r"\dot{Q}_{H}", size=LABEL_FONT_SIZE, color=POWER)),
            _fact(tr("Rules:", "Regeln:"), body_text(tr("Standard conditions", "Normbedingungen"), font_size=LABEL_FONT_SIZE, color=P_WHITE)),
        ).arrange(DOWN, buff=0.3, aligned_edge=LEFT).move_to(np.array([0.0, 1.0, 0.0]))

        scale = 1.0
        house = _heated_house(np.array([-2.25, BASE_Y + 1.2 * scale, 0.0]), scale)
        hs, storey = house["hs"], house["storey"]
        furniture = _furniture(house)
        house["spots"].append(warm_top(furniture[2]))
        ground = ground_band(float(hs["bottom_left"][0]) - 0.75, 1.55, float(hs["floor"].get_bottom()[1]), 0.14)
        floor0, floor1 = house["floors"]
        walls_t = house["paths"]
        every = walls_t
        guides = flow_guides(every, POWER, opacity=0.22)

        theta_e = ValueTracker(8.0)
        d_theta = lambda: THETA_I - theta_e.get_value()
        phi_kw = lambda: d_theta() / DESIGN_DT * PEAK_KW
        level = lambda: d_theta() / DESIGN_DT

        bulb_y = floor0 + 0.17
        th_h = 0.9
        wall_r = float(hs["bottom_right"][0])
        th_i_x = wall_r + 0.72
        th_e_x = wall_r + 1.38
        arrow_x = th_e_x + 0.62
        row_x = arrow_x + 0.32
        th_i, th_e, guide_i, guide_e, span = _norm_thermometers(theta_e, th_i_x, th_e_x, arrow_x, bulb_y, th_h)
        row_i = math_readout(lambda: rf"\theta_{{i}} = {label_number(THETA_I)}\,\mathrm{{°C}}",
                             np.array([row_x, 0.08, 0.0]), size=BODY_FONT_SIZE, color=P_RED)
        row_e = math_readout(lambda: rf"\theta_{{e}} = {_signed(theta_e.get_value())}\,\mathrm{{°C}}",
                             np.array([row_x, -0.38, 0.0]), size=BODY_FONT_SIZE, color=P_BLUE)
        row_d = math_readout(lambda: rf"\Delta\theta = {label_number(d_theta())}\,\mathrm{{K}}",
                             np.array([row_x, -0.88, 0.0]), size=BODY_FONT_SIZE + 3, color=DELTA_T)
        load_symbol = lambda: r"\dot{Q}_{H}" if theta_e.get_value() < THETA_E + 0.05 else r"\dot{Q}"
        phi_read = math_readout(lambda: rf"{load_symbol()} = {label_number(phi_kw(), 1)}\,\mathrm{{kW}}",
                                np.array([row_x, 0.62, 0.0]), size=BODY_FONT_SIZE + 3, color=POWER)
        peak_line = always_redraw(lambda: DashedLine(chart["pt"](0, min(level(), 1.0)), chart["pt"](1, min(level(), 1.0)),
                                                     color=POWER, stroke_width=2.0, stroke_opacity=0.85))

        self.play(Create(chart["group"]), FadeIn(kw_ticks), FadeIn(months), run_time=1.4)
        self.play(Create(year_curve), run_time=2.4)
        self.play(FadeIn(peak_dot, scale=2.0), FadeIn(peak_name), Indicate(peak_dot, color=POWER, scale_factor=1.4),
                  run_time=1.4)
        hold_for(self, N, "spitze", used=0.3 + 1.4 + 2.4 + 1.4)

        caption = swap_caption(self, caption, subtitle_text(N, "regeln"))
        for fact, pause in zip(facts, (1.4, 1.8, 0.4)):
            self.wait(pause)
            self.play(FadeIn(fact, shift=RIGHT * 0.2), run_time=1.3)
        hold_for(self, N, "regeln")
        _hide(self, chart["group"], kw_ticks, months, year_curve, peak_dot, peak_name, facts)

        caption = swap_caption(self, caption, subtitle_text(N, "extremfall"))
        self.play(Create(hs["group"]), Create(ground), run_time=1.2)
        person = _stand(floor0, (float(house["rads"][0].get_right()[0]) + float(furniture[0].get_left()[0])) / 2, storey)
        lamp = _lamp(np.array([hs["center"][0], float(hs["roof_peak"][1]) - 0.14 * hs["w_height"] / 2.4 - 0.01, 0.0]), 0.3)
        warm, warm_person, warm_lamp = [ValueTracker(0.0) for _ in range(3)]
        self.add(glow(hs, house["spots"], reach=0.36, level=warm.get_value), glow(hs, [warm_top(person)], reach=0.36, level=warm_person.get_value),
                 glow(hs, (), [lamp["bulb"].get_center() + DOWN * 0.1], reach=0.36, level=warm_lamp.get_value))
        self.play(FadeIn(house["rads"]), FadeIn(furniture), FadeIn(guides), warm.animate.set_value(1.0), run_time=0.6)
        self.play(FadeIn(th_i["group"]), FadeIn(row_i), *_life(house, level, 1.0, paths=every), run_time=1.0)
        self.add(th_i["column"])
        self.play(FadeIn(th_e["group"]), FadeIn(row_e), *_life(house, level, 0.8, paths=every), run_time=0.8)
        self.add(th_e["level"], th_e["column"])
        self.play(_ramp(theta_e, THETA_E), *_life(house, level, 2.6, paths=every), run_time=2.6)
        hold_for(self, N, "extremfall", during=lambda rt: _life(house, level, rt, paths=every))

        caption = swap_caption(self, caption, subtitle_text(N, "normtemperatur"))
        day_note = VGroup(math_label(_example.design_day_label(_manim_module.language()), np.array([row_x, 1.55, 0.0]), size=LABEL_FONT_SIZE + 2, color=P_BLUE, edge="left"),
                          math_label(_example.design_day_source(_manim_module.language()), np.array([row_x, 1.15, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="left"))
        for line in day_note:
            if line.width > SAFE_RIGHT - row_x:
                line.scale((SAFE_RIGHT - row_x) / line.width, about_edge=LEFT)
        self.play(FadeIn(day_note), *_life(house, level, 2.8, paths=every), run_time=2.8)
        self.play(Indicate(row_e, color=P_WHITE, scale_factor=1.0), *_life(house, level, 1.4, paths=every), run_time=1.4)
        self.play(*_life(house, level, 2.2, paths=every), run_time=2.2)
        for live in (guide_i, guide_e, span, row_d, phi_read):
            live.update()
        self.play(FadeIn(guide_i), FadeIn(guide_e), FadeIn(span), FadeIn(row_d), *_life(house, level, 1.6, paths=every), run_time=1.6)
        self.play(FadeIn(phi_read), *_life(house, level, 1.4, paths=every), run_time=1.4)
        hold_for(self, N, "normtemperatur", during=lambda rt: _life(house, level, rt, paths=every))

        caption = swap_caption(self, caption, subtitle_text(N, "beispieltag"))
        self.play(day_note.animate.set_opacity(0.0), run_time=0.6)
        self.play(*_life(house, level, 1.8, paths=every), run_time=1.8)
        self.play(_ramp(theta_e, 0.0), *_life(house, level, 3.0, paths=every), run_time=3.0)
        hold_for(self, N, "beispieltag", during=lambda rt: _life(house, level, rt, paths=every))

        caption = swap_caption(self, caption, subtitle_text(N, "raumweise"))
        self.play(_ramp(theta_e, THETA_E), day_note.animate.set_opacity(1.0), *_life(house, level, 2.2, paths=every), run_time=2.2)
        rooms = [Rectangle(width=hs["w_width"] - 0.2, height=storey - 0.06, color=P_PRIMARY, stroke_width=2.6)
                 .move_to(np.array([hs["center"][0], fy + storey / 2, 0.0])) for fy in (floor0, floor1)]
        self.play(Create(rooms[0]), run_time=1.2)
        self.play(in_place(stage.transition("demand.power.heat-load.room-frame-up", source=rooms[0], target=rooms[1])), run_time=1.6)
        both = rooms[0].copy()
        self.play(FadeIn(both), run_time=0.6)
        hold_for(self, N, "raumweise")
        _hide(self, rooms[1], both, th_i["group"], th_i["column"], th_e["group"], th_e["column"], row_i, row_e, row_d, phi_read,
              guide_i, guide_e, span, day_note)

        caption = swap_caption(self, caption, subtitle_text(N, "verluste"))
        checklist_head = body_text(tr("What the standard counts", "Was die Norm zählt"), font_size=LABEL_FONT_SIZE, color=P_WHITE)
        checklist_head.move_to(np.array([row_x, 1.35, 0.0]), aligned_edge=LEFT)
        counted = _verdict(tr("losses", "Verluste"), P_RED, True, (row_x, 0.80))
        no_sun = _verdict(tr("solar gains", "solare Gewinne"), P_YELLOW, False, (row_x, 0.25))
        no_people = _verdict(tr("internal gains", "interne Gewinne"), P_ORANGE, False, (row_x, -0.30))
        self.play(FadeIn(checklist_head), *_life(house, level, 2.2, paths=every), run_time=2.2)
        self.play(FadeIn(counted), *_life(house, level, 1.4, paths=every), run_time=1.4)
        hold_for(self, N, "verluste", during=lambda rt: _life(house, level, rt, paths=every))

        caption = swap_caption(self, caption, subtitle_text(N, "solar"))
        rays = daylight(hs, _scenery.SEASON_ELEVATION["spring"], (0.17, 0.05, -0.07), reach=2.15, boxes=[(float(r.get_left()[0]), float(r.get_right()[0]), float(r.get_bottom()[1]), float(r.get_top()[1])) for r in house["rads"]])
        sun, ray_paths = sun_glyph(rays["sun_c"]).scale(0.6), rays["paths"]
        self.play(FadeIn(sun), run_time=1.0)
        self.play(shine(rays), run_time=1.8)
        self.wait(0.8)
        self.play(FadeIn(no_sun), pulse_flashes(ray_paths, P_YELLOW, repeats=2, width=4.0), run_time=1.6)
        hold_for(self, N, "solar", during=lambda rt: [pulse_flashes(ray_paths, P_YELLOW, repeats=2, width=4.0)])
        _hide(self, sun, rays["group"])

        caption = swap_caption(self, caption, subtitle_text(N, "intern"))
        self.wait(1.2)
        self.play(FadeIn(person), warm_person.animate.set_value(1.0), run_time=1.2)
        self.play(FadeIn(lamp["group"]), warm_lamp.animate.set_value(1.0), run_time=1.2)
        self.wait(0.6)
        self.play(FadeIn(no_people), run_time=1.6)
        hold_for(self, N, "intern")
        warm_lamp.set_value(0.0)
        _hide(self, lamp["group"])

        caption = swap_caption(self, caption, subtitle_text(N, "transmission"))
        t_lbl = math_label(rf"H_{{T}} = {label_number(H_T_VAL)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}", np.array([float(hs["eave_right"][0]) + 0.1, 1.82, 0.0]),
                           size=LABEL_FONT_SIZE, color=H_T, edge="left")
        v_lbl = _left_note(math_label(rf"H_{{V}} = {label_number(H_V_VAL)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}", size=LABEL_FONT_SIZE, color=H_V), hs, 0.0)
        note = VGroup(*[math_label(rf"\text{{{line}}}", size=LABEL_FONT_SIZE, color=P_PRIMARY) for line in (
            tr("simplified schematic —", "schematisch vereinfacht —"),
            tr("the standard contains further terms", "die Norm enthält weitere Terme"))]).arrange(DOWN, buff=0.1, aligned_edge=LEFT)
        note.move_to(np.array([row_x, 1.5, 0.0]), aligned_edge=LEFT)
        guides_t = flow_guides(walls_t, H_T, opacity=0.3)

        def stream_t(rt):
            return [_rate_stream(walls_t, level, rt, color=H_T, color_end=H_T)]

        self.play(FadeOut(guides), FadeIn(guides_t), FadeOut(VGroup(no_sun, no_people)), run_time=1.0)
        self.play(*stream_t(5.0), run_time=5.0)
        self.play(FadeIn(t_lbl), *stream_t(1.6), run_time=1.6)
        hold_for(self, N, "transmission", during=stream_t)

        caption = swap_caption(self, caption, subtitle_text(N, "lueftung"))
        tilted = [window_opening(window, tilt=True).set_z_index(max(4, window["group"].z_index)) for window in hs["windows"]]
        self.play(*[FadeOut(window["sash"]) for window in hs["windows"]], *[FadeIn(sash) for sash in tilted], run_time=1.6)
        self.wait(1.8)
        self.play(FadeIn(v_lbl), run_time=1.2)
        hold_for(self, N, "lueftung")

        caption = swap_caption(self, caption, subtitle_text(N, "summe"))
        row_d = math_label(rf"\Delta\theta = {label_number(DESIGN_DT)}\,\mathrm{{K}}", np.array([row_x, -0.97, 0.0]),
                           size=BODY_FONT_SIZE, color=DELTA_T, edge="left")
        phi_read = math_label(rf"\dot{{Q}}_{{H}} = {label_number(PEAK_KW, 2)}\,\mathrm{{kW}}", np.array([row_x, 0.55, 0.0]),
                              size=BODY_FONT_SIZE, color=POWER, edge="left")
        self.play(FadeOut(checklist_head), FadeOut(counted), run_time=0.4)
        self.play(FadeIn(note), run_time=0.8)
        self.wait(1.4)
        self.play(FadeIn(row_d), run_time=1.2)
        panel = math_panel([
            (None, r"\dot{Q}_{H}", POWER), (None, "=", P_WHITE), (None, "(", P_WHITE),
            (None, "H_{T}", H_T), (None, "+", P_WHITE), (None, "H_{V}", H_V), (None, ")", P_WHITE),
            (None, r"\cdot", P_WHITE), (None, r"\Delta\theta", DELTA_T), (None, "=", P_WHITE),
            (None, "(", P_WHITE), ("t", rf"{label_number(H_T_VAL)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}", H_T), (None, "+", P_WHITE),
            ("v", rf"{label_number(H_V_VAL)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}}", H_V),
            (None, ")", P_WHITE), (None, r"\cdot", P_WHITE),
            ("d", rf"{label_number(DESIGN_DT)}\,\mathrm{{K}}", DELTA_T), (None, "=", P_WHITE),
            ("phi", rf"{label_number(PEAK_KW, 2)}\,\mathrm{{kW}}", POWER),
        ], size=FORMULA_FONT_SIZE - 5)
        _fill_panel(self, stage, "demand.power.heat-load.fill", panel, {"t": t_lbl, "v": v_lbl, "d": row_d}, later=("phi",))
        self.wait(1.0)
        self.play(FadeIn(phi_read), run_time=1.0)
        self.play(in_place(stage.transition("demand.power.heat-load.fill.phi", source=_twin(self, phi_read), target=panel[2]["phi"])), run_time=1.5)
        hold_for(self, N, "summe")

        caption = swap_caption(self, caption, subtitle_text(N, "kilowatt"))
        area = _partial_area(chart, ys, 1.0)
        kwh_tag = VGroup(math_label(tr(r"\text{Area} = Q_h", r"\text{Fläche} = Q_h"), size=LABEL_FONT_SIZE, color=ENERGY),
                         cross_mark(size=0.11)).arrange(RIGHT, buff=0.2)
        kwh_tag.move_to(chart["pt"](0.5, 0.55))
        ring = highlight_param(panel[2], "phi", color=POWER)
        warm.set_value(0.0)
        warm_person.set_value(0.0)
        _hide(self, hs["group"], *tilted, ground, person, house["rads"], furniture, guides_t, t_lbl, v_lbl, note, row_d, phi_read)
        self.play(Create(chart["group"]), FadeIn(kw_ticks), FadeIn(months), Create(year_curve), run_time=1.6)
        self.play(Create(peak_line), Create(ring), run_time=1.4)
        self.wait(0.6)
        self.play(FadeIn(area), FadeIn(kwh_tag), run_time=1.4)
        hold_for(self, N, "kilowatt")

        caption = swap_caption(self, caption, subtitle_text(N, "auslegung"))
        kw_tag = math_label(tr(r"\text{System size}", r"\text{Anlagengröße}"), chart["pt"](0.5, 0.86), size=LABEL_FONT_SIZE, color=POWER)
        self.play(FadeOut(area), FadeOut(kwh_tag), run_time=0.8)
        self.play(FadeIn(kw_tag), Indicate(ring, color=P_WHITE, scale_factor=1.0), run_time=1.4)
        hold_for(self, N, "auslegung")

        _clear_stage(self, (subtitle, din))
        self.wait(0.4)

#endregion


#region Beat 3 – Die Jahresdauerlinie

class Beat3_Jahresdauerlinie(Scene):
    NARRATION = [
        ("kurve",
         "Load and demand are both contained in this one curve. We follow it through the year: its peak is the load, the area below is the demand.",
         "Last und Bedarf stecken beide in dieser einen Kurve. Wir folgen ihr durch das Jahr: Ihre Spitze ist die Last, die Fläche darunter ist der Bedarf."),
        ("bild",
         "A second picture shows both even more clearly. For it we sort the year by size.",
         "Noch deutlicher zeigt ein zweites Bild beides. Dafür sortieren wir das Jahr nach der Größe."),
        ("aufreihen",
         "We line up every hour of the year again, from the coldest to the mildest. The zigzag becomes a line that only goes down.",
         "Wir reihen jede Stunde des Jahres neu auf, von der kältesten bis zur mildesten. So entsteht eine Linie, die nur noch fällt."),
        ("dauerlinie",
         "This sorted line is called the annual load duration curve.",
         "Diese sortierte Linie heißt Jahresdauerlinie."),
        ("hoehe",
         r"On the far left it starts at its highest point. That is the design heat load $\dot{Q}_H$.",
         r"Ganz links beginnt sie an ihrem höchsten Punkt. Das ist die Norm-Heizlast $\dot{Q}_H$."),
        ("wenige",
         "We need this much power only for a few hours, yet the system still has to cover them.",
         "So viel Leistung brauchen wir nur in wenigen Stunden, doch auch diese muss die Anlage noch abdecken."),
        ("flaeche_bedarf",
         "The area under the line is the annual heating demand $Q_h$. It grows quickly at first, to the right less and less is added.",
         "Die Fläche unter der Linie ist der Jahres-Heizwärmebedarf $Q_h$. Anfangs wächst er schnell, nach rechts kommt immer weniger dazu."),
        ("nutzenergie",
         "This means the useful energy in the room. It is neither the final energy at the meter nor the billed consumption.",
         "Gemeint ist die Nutzenergie am Raum. Das ist weder die Endenergie am Zähler noch der abgerechnete Verbrauch."),
        ("rechteck",
         "The same area also fits into a rectangle as high as the peak. It is then much narrower than the whole year.",
         "Dieselbe Fläche passt auch in ein Rechteck, das so hoch ist wie die Spitze. Es ist dann viel schmaler als das ganze Jahr."),
        ("vollstunden",
         r"Its width is the area divided by the peak, that is the annual demand divided by the design heat load: $t_{VL} = Q_h / \dot{Q}_H$.",
         r"Seine Breite ist die Fläche geteilt durch die Spitze, also der Jahresbedarf geteilt durch die Norm-Heizlast: $t_{VL} = Q_h / \dot{Q}_H$."),
        ("bedeutung",
         "These are the full-load hours: that is how long the system would have to run at full power to supply the whole annual demand.",
         "Das sind die Vollbenutzungsstunden: So lange müsste die Anlage mit voller Leistung laufen, um den ganzen Jahresbedarf zu liefern."),
        ("bruchteil",
         "It is only a fraction of the year, because we rarely need the full power.",
         "Es ist nur ein Bruchteil des Jahres, denn die volle Leistung brauchen wir selten."),
    ]
    TOPIC_ENDS = ("flaeche_bedarf",)

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("The annual load duration curve", "Die Jahresdauerlinie"))
        din = _din_ref(_references.cite(("din-en-12831-1", "abschn6"), ("din-v-4108-6", "bilanz")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "kurve"))
        self.play(FadeIn(caption), run_time=0.3)

        load = _annual_load()
        ordered = np.sort(load)[::-1]
        ys_year, ys_sorted = _plot_samples(load), _plot_samples(ordered)
        xs = np.linspace(0.0, 1.0, PLOT_N)
        cum = _cumulative(ordered)
        q_year = round(float(cum[-1]), -2)
        t_vl = q_year / PEAK_KW
        full = t_vl / PROFILE_N
        few = 0.05
        series = {"ys": ys_year}
        x = ValueTracker(0.0)

        def p_frac():
            return float(np.interp(x.get_value(), xs, series["ys"]))

        chart = _wide_chart()
        kw_ticks = _kw_ticks(chart, PEAK_KW)
        months = _month_labels(chart)
        hours = _hour_labels(chart)
        tank = _wide_tank()
        q_tag = math_label(r"Q_{h}\;\mathrm{in}\;\mathrm{kWh}", tank["cap"].get_top() + UP * 0.28, size=LABEL_FONT_SIZE, color=ENERGY)

        curve = always_redraw(lambda: _partial(chart, ys_year, x.get_value()))
        knob = always_redraw(lambda: Dot(chart["pt"](x.get_value(), p_frac()), radius=0.07, color=POWER))
        peak_i = int(np.argmax(ys_year))
        tag_load = math_label(tr(r"\text{Load}", r"\text{Last}"), chart["pt"](peak_i / (PLOT_N - 1), 1.0) + LEFT * 0.18 + DOWN * 0.1,
                              size=LABEL_FONT_SIZE, color=POWER, edge="right")
        tag_demand = math_label(tr(r"\text{Demand}", r"\text{Bedarf}"), chart["pt"](0.952, 0.12), size=LABEL_FONT_SIZE - 3, color=P_WHITE)
        tag_curve = math_label(tr(r"\text{Load duration curve}", r"\text{Jahresdauerlinie}"), chart["pt"](0.5, 0.45), size=BODY_FONT_SIZE, color=P_WHITE)

        self.play(Create(chart["group"]), FadeIn(kw_ticks), FadeIn(months), run_time=1.6)
        self.add(curve, knob)
        self.play(_ramp(x, 1.0, rate_func=linear), run_time=3.4)
        curve.clear_updaters()
        area = _partial_area(chart, ys_year, 1.0, opacity=0.14)
        self.play(FadeOut(knob), FadeIn(tag_load), run_time=1.2)
        self.play(FadeIn(area), FadeIn(tag_demand), run_time=1.4)
        hold_for(self, N, "kurve", used=0.3 + 1.6 + 3.4 + 1.2 + 1.4)

        caption = swap_caption(self, caption, subtitle_text(N, "bild"))
        self.play(Indicate(tag_load, color=P_WHITE, scale_factor=1.0), run_time=1.4)
        self.play(Indicate(tag_demand, color=ENERGY, scale_factor=1.0), run_time=1.4)
        hold_for(self, N, "bild")
        _hide(self, tag_load, tag_demand)

        caption = swap_caption(self, caption, subtitle_text(N, "aufreihen"))
        sorted_curve = _partial(chart, ys_sorted, 1.0, width=3.0)
        sorted_area = _partial_area(chart, ys_sorted, 1.0, opacity=0.14)
        self.play(FadeOut(months), run_time=0.5)
        self.play(stage.transition("demand.power.duration.curve-sorted", source=curve, target=sorted_curve),
                  stage.transition("demand.power.duration.area-sorted", source=area, target=sorted_area), FadeIn(hours),
                  run_time=4.0)
        curve, area = sorted_curve, sorted_area
        series["ys"] = ys_sorted
        x.set_value(0.0)
        knob = always_redraw(lambda: Dot(chart["pt"](x.get_value(), p_frac()), radius=0.07, color=POWER))
        self.add(knob)
        self.play(_ramp(x, 1.0, rate_func=linear), run_time=3.0)
        hold_for(self, N, "aufreihen")

        caption = swap_caption(self, caption, subtitle_text(N, "dauerlinie"))
        self.play(FadeIn(tag_curve, shift=UP * 0.2), _ramp(x, 0.0), run_time=1.6)
        hold_for(self, N, "dauerlinie")
        _hide(self, tag_curve)

        caption = swap_caption(self, caption, subtitle_text(N, "hoehe"))
        peak_line = DashedLine(chart["pt"](0, 1.0), chart["pt"](1, 1.0), color=POWER, stroke_width=2.2, stroke_opacity=0.8)
        phi_read = math_label(rf"\dot{{Q}}_{{H}} = {label_number(PEAK_KW, 2)}\,\mathrm{{kW}}", np.array([READ_X, 1.62, 0.0]),
                              size=BODY_FONT_SIZE, color=POWER, edge="left")
        self.play(Create(peak_line), run_time=1.6)
        self.wait(1.2)
        self.play(FadeIn(phi_read, shift=UP * 0.2), Indicate(knob, color=POWER, scale_factor=1.5), run_time=1.4)
        hold_for(self, N, "hoehe")

        caption = swap_caption(self, caption, subtitle_text(N, "wenige"))
        sliver = _partial_area(chart, ys_sorted, few, color=P_RED, opacity=0.4)
        tag_few = math_label(tr(r"\text{few hours}", r"\text{wenige Stunden}"), chart["pt"](few + 0.03, 0.88), size=LABEL_FONT_SIZE, color=P_RED,
                             edge="left")
        self.play(FadeIn(sliver), run_time=1.4)
        self.play(FadeIn(tag_few, shift=LEFT * 0.2), run_time=1.4)
        hold_for(self, N, "wenige")
        _hide(self, sliver, tag_few, peak_line, knob)

        caption = swap_caption(self, caption, subtitle_text(N, "flaeche_bedarf"))
        x.set_value(0.0)
        sweep = always_redraw(lambda: _partial_area(chart, ys_sorted, x.get_value()))
        q_read = math_readout(lambda: rf"Q_{{h}} = {label_number(round(_energy_at(cum, x.get_value()), -2))}\,\mathrm{{kWh}}",
                              np.array([READ_X, 1.08, 0.0]), size=BODY_FONT_SIZE, color=ENERGY)
        tank["level"].add_updater(lambda m: m.set_value(_energy_at(cum, x.get_value()) / cum[-1]))
        self.add(sweep, tank["level"])
        self.wait(1.4)
        self.play(FadeOut(area), FadeIn(tank["group"]), FadeIn(tank["fill"]), FadeIn(q_tag), FadeIn(q_read), run_time=1.4)
        self.play(_ramp(x, 1.0, rate_func=linear), run_time=4.2)
        q_final = math_label(rf"Q_{{h}} \approx {label_number(q_year)}\,\frac{{\mathrm{{kWh}}}}{{\mathrm{{a}}}}", np.array([READ_X, 1.08, 0.0]),
                             size=BODY_FONT_SIZE, color=ENERGY, edge="left")
        self.play(in_place(stage.transition("demand.power.duration.readout-to-annual-demand", source=q_read, target=q_final)), run_time=1.0)
        hold_for(self, N, "flaeche_bedarf")

        caption = swap_caption(self, caption, subtitle_text(N, "nutzenergie"))
        use = body_text(tr("Useful energy", "Nutzenergie"), font_size=LABEL_FONT_SIZE, color=ENERGY)
        billed = VGroup(body_text(tr("billed consumption", "abgerechneter Verbrauch"), font_size=LABEL_FONT_SIZE, color=P_ORANGE),
                        cross_mark(size=0.11)).arrange(RIGHT, buff=0.2)
        rows = VGroup(use, billed).arrange(DOWN, buff=0.3, aligned_edge=LEFT).move_to(np.array([READ_X, 0.35, 0.0]), aligned_edge=LEFT)
        self.play(FadeIn(use, shift=RIGHT * 0.2), run_time=1.4)
        self.wait(1.0)
        self.play(FadeIn(billed, shift=RIGHT * 0.2), run_time=1.4)
        hold_for(self, N, "nutzenergie", during=lambda rt: [_strip(chart, ys_sorted)])
        _hide(self, rows, tank["group"], tank["fill"], q_tag)

        caption = swap_caption(self, caption, subtitle_text(N, "rechteck"))
        rect = Polygon(*[chart["pt"](full * i / (PLOT_N - 1), 1.0) for i in range(PLOT_N)], chart["pt"](full, 0), chart["pt"](0, 0),
                       fill_color=P_YELLOW, fill_opacity=0.24, stroke_color=P_YELLOW, stroke_width=2.2)
        sweep.clear_updaters()
        run = ValueTracker(0.0)
        width = always_redraw(lambda: Line(chart["pt"](0, 0), chart["pt"](max(run.get_value(), 0.002), 0), color=TIME, stroke_width=7.0).set_z_index(5))
        t_read = math_readout(lambda: rf"t_{{VL}} = {label_number(run.get_value() * PROFILE_N, 0)}\,\mathrm{{h}}",
                              np.array([READ_X, 0.55, 0.0]), size=BODY_FONT_SIZE, color=TIME)
        self.play(stage.transition("demand.power.duration.sweep-to-rectangle", source=sweep, target=rect), run_time=2.0)
        self.add(run, width, t_read)
        self.play(_ramp(run, full), run_time=3.0)
        hold_for(self, N, "rechteck")

        caption = swap_caption(self, caption, subtitle_text(N, "vollstunden"))
        panel = math_panel([
            ("t", r"t_{VL}", TIME), (None, "=", P_WHITE),
            (None, r"\frac{Q_{h}}{\dot{Q}_{H}}", P_WHITE), (None, "=", P_WHITE),
            ("f", rf"\frac{{\textcolor{{{ENERGY}}}{{{label_number(q_year)}\,\mathrm{{kWh/a}}}}}}"
                  rf"{{\textcolor{{{POWER}}}{{{label_number(PEAK_KW, 2)}\,\mathrm{{kW}}}}}}", P_WHITE),
            (None, "=", P_WHITE), ("res", rf"{label_number(t_vl)}\,\mathrm{{h/a}}", TIME),
        ], size=FORMULA_FONT_SIZE - 7)
        self.wait(2.0)
        _fill_panel(self, stage, "demand.power.duration.fill", panel, {"f": [q_final, phi_read], "res": t_read, "t": t_read})
        hold_for(self, N, "vollstunden")

        caption = swap_caption(self, caption, subtitle_text(N, "bedeutung"))
        term = body_text(tr("Full-load hours", "Vollbenutzungsstunden"), font_size=LABEL_FONT_SIZE, color=TIME).move_to(np.array([READ_X, 0.12, 0.0]), aligned_edge=LEFT)
        self.play(FadeIn(term), run_time=1.0)
        self.wait(0.8)
        self.play(Indicate(rect, color=P_WHITE, scale_factor=1.0), run_time=1.6)
        hold_for(self, N, "bedeutung")

        caption = swap_caption(self, caption, subtitle_text(N, "bruchteil"))
        share = math_label(tr(rf"\approx {label_number(100 * t_vl / PROFILE_N)}\,\%\;\text{{of the year}}", rf"\approx {label_number(100 * t_vl / PROFILE_N)}\,\%\;\text{{des Jahres}}"),
                           np.array([READ_X + 1.75, 0.55, 0.0]), size=BODY_FONT_SIZE, color=TIME, edge="left")
        self.play(FadeIn(share, shift=UP * 0.2), Indicate(rect, color=P_WHITE, scale_factor=1.0), run_time=1.6)
        hold_for(self, N, "bruchteil")

        _clear_stage(self, (subtitle, din))
        self.wait(0.4)

#endregion


#region Beat 4 – Auslegen auf die Spitze, nicht auf den Mittelwert

class Beat4_RichtigAuslegen(Scene):
    NARRATION = [
        ("kurve",
         "With this annual load duration curve we can now size a system.",
         "Mit dieser Jahresdauerlinie können wir nun eine Anlage auslegen."),
        ("falsch",
         "It shows us directly what happens when a system is chosen too small or too large.",
         "An ihr sehen wir unmittelbar, was passiert, wenn eine Anlage zu klein oder zu groß gewählt wird."),
        ("mittelwert",
         "Let us first size it for the mean value. Then it covers only the part of the curve that lies below this line.",
         "Legen wir sie zuerst auf den Mittelwert aus. Dann deckt sie nur den Teil der Kurve, der unter dieser Linie liegt."),
        ("defizit",
         "At high load its power is not sufficient. From the coldest hour on, a power deficit remains above it.",
         "Bei hoher Last reicht ihre Leistung nicht aus. Von der kältesten Stunde an bleibt darüber ein Leistungsdefizit."),
        ("temperatur",
         r"We soon notice this in the room. Without a reserve the room temperature $\theta_i$ drops below its setpoint and cannot be held.",
         r"Im Raum merken wir das bald. Ohne Reserve sinkt die Raumtemperatur $\theta_i$ unter ihren Sollwert und lässt sich nicht halten."),
        ("reserve",
         "Now we go to the other extreme and size the system far above the peak. This creates a large reserve.",
         "Nun gehen wir ins andere Extrem und legen die Anlage weit über die Spitze aus. Dabei entsteht eine große Reserve."),
        ("ueberdimensioniert",
         "Almost all year this reserve stays unused. We call such a system oversized.",
         "Fast das ganze Jahr bleibt diese Reserve ungenutzt. Wir nennen eine solche Anlage überdimensioniert."),
        ("takten",
         "It also has a limit at the lower end. If its minimum output is too high, it switches on and off more often, it cycles.",
         "Auch nach unten hat sie eine Grenze. Liegt ihre Mindestleistung zu hoch, schaltet sie häufiger ein und aus, sie taktet."),
        ("auslegungspunkt",
         r"That is why the design heat load $\dot{Q}_H$ supplies the central design point. At this height the whole curve lies below the line.",
         r"Den zentralen Auslegungspunkt liefert deshalb die Norm-Heizlast $\dot{Q}_H$. Auf dieser Höhe liegt die ganze Kurve unter der Linie."),
        ("anlage",
         "The real system also depends on the heat generator, the controls and the storage.",
         "Die reale Anlage hängt außerdem vom Erzeuger, von der Regelung und vom Speicher ab."),
        ("bedarf",
         "Here too the area under the curve is the heating demand $Q_h$. Over the year it adds up to the useful energy needed in the room.",
         "Die Fläche unter der Kurve ist auch hier der Heizwärmebedarf $Q_h$. Über das Jahr sammelt sich so die Nutzenergie, die am Raum gebraucht wird."),
        ("kosten",
         "The heating system turns this useful energy into final energy $Q_E$, and only from that do costs arise.",
         "Aus dieser Nutzenergie macht das Heizsystem Endenergie $Q_E$, und erst daraus entstehen Kosten."),
    ]
    TOPIC_ENDS = ("falsch", "auslegungspunkt")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION
        PEAK_F = 0.68

        subtitle = section_heading(tr("Size for the peak, not for the mean", "Auslegen auf die Spitze, nicht auf den Mittelwert"))
        din = _din_ref(_references.cite(("din-en-12831-1", "abschn6"), "vdi-4645"), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "kurve"))
        self.play(FadeIn(caption), run_time=0.3)

        load = _annual_load()
        ordered = np.sort(load)[::-1]
        ys = _plot_samples(ordered) * PEAK_F
        xs = np.linspace(0.0, 1.0, PLOT_N)
        cum = _cumulative(ordered)
        q_year = round(float(cum[-1]), -2)
        mean_f = float(np.mean(ordered)) * PEAK_F
        big = PEAK_F * 1.42
        kw_of = lambda f: f / PEAK_F * PEAK_KW
        cap = ValueTracker(mean_f)
        x = ValueTracker(0.0)

        def demand():
            return float(np.interp(x.get_value(), xs, ys))

        def cycled():
            d, c = demand(), cap.get_value()
            floor_out = 0.3 * c
            if d >= floor_out:
                return d
            on = ((self.time % 1.2) / 1.2) < d / floor_out
            return floor_out if on else 0.0

        chart = _wide_chart()
        kw_ticks = _kw_ticks(chart, PEAK_KW / PEAK_F)
        hours = _hour_labels(chart)
        curve = _partial(chart, ys, 1.0, width=3.0)
        knob = always_redraw(lambda: Dot(chart["pt"](x.get_value(), demand()), radius=0.07, color=POWER))
        cap_line = always_redraw(lambda: DashedLine(chart["pt"](0.0, cap.get_value()), chart["pt"](1.0, cap.get_value()),
                                                    color=P_GREEN, stroke_width=2.6))
        cap_read = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{Anl}}}} = {label_number(kw_of(cap.get_value()), 1)}\,\mathrm{{kW}}",
                                lambda: chart["pt"](1.0, cap.get_value()) + UP * 0.2, size=LABEL_FONT_SIZE, color=P_GREEN,
                                edge="right")
        above = [i for i, v in enumerate(ys) if v > mean_f]
        gap = Polygon(*[chart["pt"](xs[i], float(ys[i])) for i in above], *[chart["pt"](xs[i], mean_f) for i in reversed(above)],
                      fill_color=P_RED, fill_opacity=0.22, stroke_width=0)
        gap_tag = math_label(tr(r"\text{Deficit}", r"\text{Defizit}"), chart["pt"](0.06, (float(np.interp(0.1, xs, ys)) + mean_f) / 2 - 0.03), size=LABEL_FONT_SIZE,
                             color=P_RED)

        bulb = np.array([-6.0, WIDE_ORIGIN[1] + 0.17, 0.0])
        th_h = 1.6
        th = thermometer_glyph(bulb, height=th_h, color=P_RED, level=0.8)
        th["level"].add_updater(lambda m: m.set_value(0.8 - 0.4 * float(np.clip((demand() - cap.get_value()) / PEAK_F, 0.0, 1.0))))
        soll_y = _liquid(th)
        soll = Line(np.array([bulb[0] - 0.16, soll_y, 0.0]), np.array([bulb[0] + 0.16, soll_y, 0.0]), color=P_GREEN, stroke_width=1.8)
        soll_lbl = math_label(rf"{label_number(THETA_I)}\,\mathrm{{°C}}", np.array([bulb[0] + 0.22, soll_y - 0.07, 0.0]),
                              size=LABEL_FONT_SIZE - 2, color=P_GREEN, edge="left")
        th_lbl = body_text(tr("Room temperature", "Raumtemperatur"), font_size=LABEL_FONT_SIZE - 3, color=P_WHITE).move_to(bulb + UP * (th_h + 0.3))

        reserve = Polygon(
            *[chart["pt"](xs[i], float(ys[i])) for i in range(PLOT_N)],
            *[chart["pt"](xs[i], big) for i in reversed(range(PLOT_N))],
            fill_color=P_ORANGE, fill_opacity=0.2, stroke_width=0)
        reserve_tag = math_label(r"\text{Reserve}", chart["pt"](0.55, 0.62), size=BODY_FONT_SIZE, color=P_ORANGE)
        floor_line = DashedLine(chart["pt"](0.0, 0.3 * big), chart["pt"](1.0, 0.3 * big), color=P_ORANGE, stroke_width=2.0)
        floor_lbl = math_label(tr(r"\text{Minimum output}", r"\text{Mindestleistung}"), chart["pt"](0.98, 0.3 * big) + UP * 0.2, size=LABEL_FONT_SIZE,
                               color=P_ORANGE, edge="right")
        sup_dot = always_redraw(lambda: Dot(chart["pt"](x.get_value(), cycled()), radius=0.09, color=P_GREEN))
        taktet = math_label(tr(r"\text{cycles}", r"\text{taktet}"), chart["pt"](0.5, 0.55 * big), size=BODY_FONT_SIZE, color=P_ORANGE)

        self.play(FadeIn(chart["group"]), FadeIn(kw_ticks), FadeIn(hours), FadeIn(curve), run_time=1.6)
        self.play(FadeIn(knob), run_time=0.6)
        hold_for(self, N, "kurve", used=0.3 + 1.6 + 0.6)

        caption = swap_caption(self, caption, subtitle_text(N, "falsch"))
        trials = [VGroup(DashedLine(chart["pt"](0.0, f), chart["pt"](1.0, f), color=P_GREEN, stroke_width=2.2, stroke_opacity=0.7),
                         body_text(text, font_size=LABEL_FONT_SIZE, color=P_GREEN).move_to(chart["pt"](1.0, f) + UP * 0.2, aligned_edge=RIGHT))
                  for f, text in ((mean_f, tr("plant too small?", "Anlage zu klein?")), (big, tr("plant too large?", "Anlage zu groß?")))]
        self.wait(2.2)
        for trial in trials:
            self.play(FadeIn(trial), run_time=1.3)
        hold_for(self, N, "falsch")

        caption = swap_caption(self, caption, subtitle_text(N, "mittelwert"))
        self.play(*[FadeOut(trial) for trial in trials], run_time=0.5)
        self.add(cap_line)
        self.play(Create(cap_line), FadeIn(cap_read), run_time=1.8)
        hold_for(self, N, "mittelwert")

        caption = swap_caption(self, caption, subtitle_text(N, "defizit"))
        self.play(FadeIn(gap), FadeIn(gap_tag), run_time=1.6)
        self.play(_ramp(x, 0.3, rate_func=linear), run_time=3.0)
        hold_for(self, N, "defizit")

        caption = swap_caption(self, caption, subtitle_text(N, "temperatur"))
        self.add(th["level"])
        self.play(_ramp(x, 0.0), FadeIn(th["group"]), FadeIn(soll), FadeIn(soll_lbl), FadeIn(th_lbl), run_time=1.6)
        self.add(th["column"])
        self.wait(1.0)
        self.play(_ramp(x, 0.06), run_time=2.0)
        self.play(_ramp(x, 0.25, rate_func=linear), run_time=2.0)
        hold_for(self, N, "temperatur")
        _hide(self, gap, gap_tag, th["group"], th["column"], soll, soll_lbl, th_lbl)

        caption = swap_caption(self, caption, subtitle_text(N, "reserve"))
        self.wait(1.4)
        self.play(_ramp(cap, big), _ramp(x, 0.0), run_time=2.4)
        self.wait(0.6)
        self.add(reserve)
        self.play(FadeIn(reserve), run_time=1.4)
        hold_for(self, N, "reserve")

        caption = swap_caption(self, caption, subtitle_text(N, "ueberdimensioniert"))
        self.play(FadeIn(reserve_tag), _ramp(x, 1.0, rate_func=linear), run_time=5.0)
        hold_for(self, N, "ueberdimensioniert")
        _hide(self, reserve_tag)

        caption = swap_caption(self, caption, subtitle_text(N, "takten"))
        self.add(sup_dot)
        self.wait(1.4)
        self.play(_ramp(x, 0.35), FadeIn(floor_line), FadeIn(floor_lbl), run_time=1.6)
        self.play(FadeIn(taktet), _ramp(x, 0.62, rate_func=linear), run_time=4.4)
        hold_for(self, N, "takten")
        _hide(self, reserve, floor_line, floor_lbl, taktet, sup_dot)

        caption = swap_caption(self, caption, subtitle_text(N, "auslegungspunkt"))
        self.wait(1.4)
        self.play(_ramp(cap, PEAK_F), _ramp(x, 0.0), run_time=2.0)
        self.play(_ramp(x, 1.0, rate_func=linear), run_time=4.0)
        hold_for(self, N, "auslegungspunkt")

        caption = swap_caption(self, caption, subtitle_text(N, "anlage"))
        self.play(FadeOut(cap_line), FadeOut(cap_read), run_time=0.6)
        self.wait(0.6)
        parts = []
        for name, cast, px in ((tr("Generator", "Erzeuger"), None, 0.3), (tr("Control", "Regelung"), "heating-calculation-thermostat", 2.7), (tr("Storage", "Speicher"), "shared-tank-charge-up", 5.0)):
            picture = (fitted_staffage(cast, height=0.95) if cast else _scenery.outdoor_unit(ORIGIN, 1.0)).move_to(np.array([px, 1.2, 0.0]))
            parts.append(Group(picture, body_text(name, font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(np.array([px, 0.42, 0.0]))))
        for part in parts:
            self.play(FadeIn(part, shift=UP * 0.15), run_time=1.3)
        hold_for(self, N, "anlage")
        _hide(self, *parts, knob)

        caption = swap_caption(self, caption, subtitle_text(N, "bedarf"))
        tank = _wide_tank()
        q_tag = math_label(r"Q_{h}\;\mathrm{in}\;\mathrm{kWh}", tank["cap"].get_top() + UP * 0.28, size=LABEL_FONT_SIZE, color=ENERGY)
        sweep = always_redraw(lambda: _partial_area(chart, ys, x.get_value()))
        q_read = math_readout(lambda: rf"Q_{{h}} = {label_number(round(_energy_at(cum, x.get_value()), -2))}\,\mathrm{{kWh}}",
                              np.array([READ_X, 1.08, 0.0]), size=BODY_FONT_SIZE, color=ENERGY)
        tank["level"].add_updater(lambda m: m.set_value(_energy_at(cum, x.get_value()) / cum[-1]))
        x.set_value(0.0)
        self.add(sweep, tank["level"])
        q_read.update()
        self.play(FadeIn(tank["group"]), FadeIn(tank["fill"]), FadeIn(q_tag), FadeIn(q_read), run_time=1.4)
        self.play(_ramp(x, 1.0, rate_func=linear), run_time=5.2)
        q_final = math_label(rf"Q_{{h}} \approx {label_number(q_year)}\,\frac{{\mathrm{{kWh}}}}{{\mathrm{{a}}}}", np.array([READ_X, 1.08, 0.0]),
                             size=BODY_FONT_SIZE, color=ENERGY, edge="left")
        self.play(in_place(stage.transition("demand.power.sizing.readout-to-annual-demand", source=q_read, target=q_final)), run_time=1.0)
        hold_for(self, N, "bedarf")

        caption = swap_caption(self, caption, subtitle_text(N, "kosten"))
        _hide(self, tank["group"], tank["fill"], q_tag)
        panel = math_panel([
            ("q", r"Q_{h}", ENERGY), (None, tr(r"\text{useful energy}", r"\text{Nutzenergie}"), P_WHITE), (None, r"\to", P_WHITE),
            (None, r"Q_{E}", P_ORANGE), (None, tr(r"\text{final energy}", r"\text{Endenergie}"), P_WHITE),
            (None, r"\to", P_WHITE), (None, tr(r"\text{costs}", r"\text{Kosten}"), P_WHITE),
        ])
        _fill_panel(self, stage, "demand.power.sizing.fill", panel, {"q": q_final})
        hold_for(self, N, "kosten")

        _clear_stage(self, (subtitle, din))
        self.wait(0.4)

#endregion
