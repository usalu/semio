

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
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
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
PASTEL_GREY = _manim_module.PASTEL_GREY
fit_band = _manim_module.fit_band
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
chip = _manim_module.chip
cross_mark = _manim_module.cross_mark
dim_chip = _manim_module.dim_chip
math_label = _manim_module.math_label
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
unit_text = _manim_module.unit_text
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
window_blind = _manim_module.window_blind
furnish_house = _manim_module.furnish_house
HOUSE_OCCUPANTS_SUMMER = _manim_module.HOUSE_OCCUPANTS_SUMMER
sun_glyph = _manim_module.sun_glyph
ripples = _manim_module.ripples
flow_animation = _manim_module.flow_animation
droplets = _manim_module.droplets
window_frame = _manim_module.window_frame
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
house_ground = _manim_module.house_ground
house_air = _manim_module.house_air
heat_haze = _manim_module.heat_haze
sun_beams = _manim_module.sun_beams
sun_beams_pulses = _manim_module.sun_beams_pulses
sun_beams_stopped = _manim_module.sun_beams_stopped
sun_corona = _manim_module.sun_corona
shine = _manim_module.shine
lower_blinds = _manim_module.lower_blinds
blind_lowering = _manim_module.blind_lowering
moon_glyph = _manim_module.moon_glyph
pulse_flashes = _manim_module.pulse_flashes
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Sommerstrategie"

AIR = semio_color("secondary")

HOUSE_SCALE = 1.1
HOUSE_CENTER = np.array([-2.95, -0.97, 0.0])
PERSON_DX = -0.35
ELEV_SUMMER = 52.0
SUN_REACH = 2.2
SHARES = (1.0, 0.55, 0.40, 0.25, 0.12)
ROW_X0, ROW_LEN = -0.3, 3.8
ROW_YS = (1.97, 1.09, 0.21, -0.67, -1.55)
ROW_BAR_H = 0.24
ROW_COLORS = (P_RED, P_YELLOW, P_CYAN, P_ORANGE, P_RED)
BADGE_COLORS = (P_WHITE, P_PRIMARY, P_CYAN, P_ORANGE, P_RED)
CHIP_Y = -2.12
ETA_WRG = float(_example.ETA_WRG)
OUTDOOR_MEAN_C, OUTDOOR_AMP_K, OUTDOOR_PEAK_H = 23.5, 8.5, 15.0
ROOM_LIMIT_C = float(_example.THETA_I_SUMMER_C)
DEC_STATES = ((float(_example.THETA_E_SUMMER_C), float(_example.X_OUT_SUMMER_G_KG)), (48.0, 8.6), (24.0, 8.6), (18.0, 11.0))
STATION_X = (-4.1, -1.5, 0.95, 3.6)
PROFILE_BOTTOM, PROFILE_HEIGHT = -2.38, 0.85
ROOM_RESPONSE = {"bare": {"gain": 1.0, "tau_h": 2.0, "offset_k": 4.0}, "managed": {"gain": 0.5, "tau_h": 10.0, "offset_k": 1.0}}

# ⏩ The sorption wheel clip runs in real time at 12 revolutions per hour (5 minutes per turn): the scene plays it 30 times faster, one turn in 10 s.
WHEEL_TIMELAPSE = 30.0
# ⏩ The collector clip start-up takes 300 s of sun and pump; the scene plays it 60 times faster, the absorber settles within the regeneration step.
COLLECTOR_RATE = 60.0


#region DIN citation
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Exact size, colour, opacity and corner of ``_din_ref`` in the Heating
    series (``3_heating/2_conduction/scene_2.py``): a dim ``P_PRIMARY`` footnote
    that never competes with the diagram. The formula panel sits on the
    bottom edge, so this corner is clear in every beat.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs

def _person(house, x):
    """🧍 Handcrafted thermal occupant fanning herself, feet on the ground-floor slab."""
    cast = "shared-person-fanning"
    unit = room_metre(house["storey_height"])
    return staffage_motion(cast, unit=unit, anchor=np.array([x, house["bottom_left"][1], 0.0]))


def _blind_set(house):
    """🪟 One ``window_blind`` per window at the house metre, raised (head box and rail only) until it is lowered."""
    metre = room_metre(house["storey_height"])
    blinds = [window_blind(win, metre) for win in house["windows"]]
    for blind in blinds:
        blind_lowering(blind, 0.0)
    return blinds


def _blinds(house):
    """🕶️ External Raffstore on the outer face of each window at the house metre — head box on the lintel, real lamella pitch, never stretched to the window."""
    metre = room_metre(house["storey_height"])
    return VGroup(*[window_blind(win, metre)["group"] for win in house["windows"]])


def _streams(streams, rt: float, *, speed: float = 0.85, waves: int = 3):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt)


def _through(win, *, inward: bool = False):
    """➡️ Particle track through one opening of the section house — from the room out, or reversed from outside in; it clears the blind that hangs on the outer face."""
    x, y, k = win["outer"], win["center"][1], HOUSE_SCALE
    pts = [(x + 1.15 * k, y - 0.12 * k), (x + 0.35 * k, y - 0.04 * k), (x - 0.18 * k, y + 0.02 * k), (x - 1.15 * k, y + 0.16 * k)]
    if inward:
        pts = pts[::-1]
    return smooth_path([np.array([px, py, 0.0]) for px, py in pts])


def _park(node, buff=0.28):
    """🅿️ Point just outside a node's left edge — where a travelling token waits without covering the label."""
    return node.get_left() + LEFT * buff


def _back_chip(prefix: str, src: str | None = None):
    """🔗 Back-link chip in the Lüftung blue — names the chapter of the Lüftung video the tool is explained in."""
    parts = [body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=AIR)]
    if src:
        parts.append(math_label(src, size=LABEL_FONT_SIZE + 1, color=AIR))
    content = VGroup(*parts).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=AIR)

def _rows():
    """📶 The staircase of the strategy, one row per step: badge and name above a bar track whose fill is the cooling load still left after that step, a dashed ghost of what the step removed, the live percentage and the step's tag; row 0 is the load without any measure.

    The shares are schematic (``SHARES``); every ``fill`` and ``pct`` follows its ``tracker``, so the bar a step plays shrinks from the share before it to its own.
    """
    spec = ((None, tr("Cooling load without measures", "Kühllast ohne Maßnahmen"), tr("schematic", "schematisch")),
            ("1", tr("Envelope + sun shading", "Hülle + Sonnenschutz"), tr("load falls", "Last sinkt")),
            ("2", tr("Window · cross · night", "Fenster · Quer · Nacht"), tr("free cooling", "freie Kühlung")),
            ("3", tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), tr("planned path", "geplanter Weg")),
            ("4", tr("Active cooling system", "Aktive Kühlanlage"), tr("final measure", "letzte Maßnahme")))
    rows = []
    for i, ((idx, name, tag), y, color, badge_color) in enumerate(zip(spec, ROW_YS, ROW_COLORS, BADGE_COLORS)):
        tracker = ValueTracker(SHARES[max(0, i - 1)])
        head = Text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([ROW_X0 + 0.38, y + 0.4, 0.0]), aligned_edge=LEFT)
        badge = VGroup()
        if idx is not None:
            disc = Circle(radius=0.14, color=badge_color, stroke_width=2, fill_color=badge_color, fill_opacity=1.0).move_to(np.array([ROW_X0 + 0.14, y + 0.4, 0.0]))
            badge = VGroup(disc, Text(idx, font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(disc))
        track = Rectangle(width=ROW_LEN, height=ROW_BAR_H, color=P_WHITE, stroke_width=1.6, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([ROW_X0 + ROW_LEN / 2, y, 0.0]))
        ghost = VGroup()
        if i:
            lo, hi = SHARES[i] * ROW_LEN, SHARES[i - 1] * ROW_LEN
            ghost = DashedVMobject(Rectangle(width=hi - lo, height=ROW_BAR_H - 0.04, color=color, stroke_width=1.6), num_dashes=24).move_to(np.array([ROW_X0 + (lo + hi) / 2, y, 0.0]))
        fill = always_redraw(lambda t=tracker, y=y, c=color: Rectangle(width=max(1e-3, t.get_value() * ROW_LEN - 0.06), height=ROW_BAR_H - 0.06, stroke_width=0, fill_color=c, fill_opacity=0.9).move_to(
            np.array([ROW_X0 + 0.03 + max(1e-3, t.get_value() * ROW_LEN - 0.06) / 2, y, 0.0])))
        pct = math_readout(lambda t=tracker: rf"{label_number(round(t.get_value() * 100))}\,\%", np.array([ROW_X0 + ROW_LEN + 0.15, y, 0.0]), size=LABEL_FONT_SIZE, color=color, edge="left")
        tag_text = Text(tag, font_size=LABEL_FONT_SIZE, color=color if i else PASTEL_GREY).move_to(np.array([ROW_X0 + ROW_LEN + 0.95, y, 0.0]), aligned_edge=LEFT)
        rows.append({"tracker": tracker, "static": VGroup(head, badge, track, ghost, tag_text), "live": VGroup(fill, pct), "fill": fill, "pct": pct,
                     "head": head, "tag": tag_text, "track": track, "y": y, "color": color})
    return rows


def _hrv(house):
    """🌀 Ventilation unit with heat recovery hung under the ridge, with a supply duct (cool) running left under the roof slope and an extract duct (warm) coming from the room on the right; both follow the roof underside, clear of the occupants.

    Returns the unit cast, the two duct paths, their drawn bodies and the point of the heat exchange; the unit comes from the catalog (``shared-mvhr-normal``) at the house metre.
    """
    metre = room_metre(house["storey_height"])
    k = HOUSE_SCALE
    corner = np.array([house["x_l"], float(house["top_left"][1]) - 0.06 * k, 0.0])
    peak = house["roof_peak"] + DOWN * 0.14 * k
    under = lambda x: corner[1] + (peak[1] - corner[1]) * (1.0 - abs(x - peak[0]) / (peak[0] - corner[0]))
    unit = staffage("shared-mvhr-normal", unit=metre, anchor=ORIGIN)
    unit.move_to(np.array([peak[0], peak[1] - 0.05 - unit.height / 2, 0.0]))
    x_in, x_out = house["x_l"] + 0.55, house["x_r"] - 0.55
    drop = 0.14
    supply = smooth_path([unit.get_left() + LEFT * 0.0, np.array([peak[0] - 0.6, under(peak[0] - 0.6) - drop, 0.0]),
                          np.array([x_in + 0.2, under(x_in + 0.2) - drop, 0.0]), np.array([x_in, under(x_in) - drop - 0.12, 0.0]), np.array([x_in, under(x_in) - drop - 0.42, 0.0])])
    extract = smooth_path([np.array([x_out, under(x_out) - drop - 0.42, 0.0]), np.array([x_out, under(x_out) - drop - 0.12, 0.0]),
                           np.array([x_out - 0.2, under(x_out - 0.2) - drop, 0.0]), np.array([peak[0] + 0.6, under(peak[0] + 0.6) - drop, 0.0]), unit.get_right()])
    bodies = VGroup(supply.copy().set_stroke(P_CYAN, width=7, opacity=0.3), extract.copy().set_stroke(P_RED, width=7, opacity=0.3))
    return {"unit": unit, "supply": supply, "extract": extract, "bodies": bodies, "centre": unit.get_center()}


def _cooler(house):
    """🧊 Ceiling-hung cooling unit (catalog split indoor unit, front view) in the ground-floor room and the two cold air jets it blows to either side, falling towards the floor."""
    metre = room_metre(house["storey_height"])
    deck_bottom = float(house["level_1"].get_bottom()[1])
    unit = staffage("optimization-extrema-cooler", unit=metre, anchor=ORIGIN)
    unit.move_to(np.array([house["center"][0] + 0.15, deck_bottom - 0.03 - unit.height / 2, 0.0]))
    base = unit.get_bottom()
    jets = VGroup(*[smooth_path([base + RIGHT * 0.2 * side + DOWN * 0.02, base + np.array([0.45 * side, -0.18, 0.0]), base + np.array([0.75 * side, -0.55, 0.0]), base + np.array([0.9 * side, -1.0, 0.0])])
                    for side in (-1.0, 1.0)])
    return {"unit": unit, "jets": jets}


def _night_sky(house):
    """🌙 Moon and a handful of stars over the left of the house for the night purge; the stars keep to a strip above the roof line and left of the ridge."""
    rng = np.random.default_rng(11)
    moon = moon_glyph(np.array([-6.1, 1.5, 0.0])).scale(1.6)
    stars = VGroup(*[Dot(np.array([rng.uniform(-6.6, -1.2), rng.uniform(1.85, 2.45), 0.0]), radius=0.025, color=P_WHITE, fill_opacity=0.7) for _ in range(14)])
    return VGroup(moon, stars)


def moist_air_enthalpy(theta_c: float, x_g_kg: float) -> float:
    """💧 Specific enthalpy of moist air in kJ/kg dry air: ``1.006·θ + x·(2501 + 1.86·θ)`` with ``x`` in kg/kg — what the desiccant wheel and the evaporative cooler conserve."""
    return 1.006 * theta_c + x_g_kg / 1000.0 * (2501.0 + 1.86 * theta_c)


def _profile():
    """📉 Live air-state profile under the sorption plant: the temperature (orange) and the humidity ratio (blue) at the four stations — outdoor air, behind the wheel, behind the exchanger, behind the evaporative cooler — as dots joined by segments that appear station by station; the heights share the baseline and are scaled to °C (10-50) and g/kg (8-16).

    The wheel and the evaporative cooler move along constant enthalpy (``moist_air_enthalpy``), the exchanger along constant humidity.
    """
    t_at = lambda t: PROFILE_BOTTOM + (t - 10.0) / 40.0 * PROFILE_HEIGHT
    x_at = lambda x: PROFILE_BOTTOM + (x - 8.0) / 8.0 * 0.9 * PROFILE_HEIGHT
    pts_t = [np.array([x, t_at(t), 0.0]) for x, (t, _x) in zip(STATION_X, DEC_STATES)]
    pts_x = [np.array([x, x_at(xx), 0.0]) for x, (_t, xx) in zip(STATION_X, DEC_STATES)]
    legend = VGroup(Text("θ °C", font_size=LABEL_FONT_SIZE - 3, color=P_ORANGE), Text("x g/kg", font_size=LABEL_FONT_SIZE - 3, color=P_BLUE)).arrange(DOWN, buff=0.08, aligned_edge=LEFT)
    legend.move_to(np.array([-5.55, PROFILE_BOTTOM + 0.45, 0.0]), aligned_edge=LEFT)
    theta = [Line(a, b, color=P_ORANGE, stroke_width=2.4) for a, b in zip(pts_t[:-1], pts_t[1:])]
    humid = [Line(a, b, color=P_BLUE, stroke_width=2.4) for a, b in zip(pts_x[:-1], pts_x[1:])]
    dots_t = [Dot(p, radius=0.055, color=P_ORANGE) for p in pts_t]
    dots_x = [Dot(p, radius=0.055, color=P_BLUE) for p in pts_x]
    return {"static": VGroup(legend), "theta": theta, "humid": humid, "dots_t": dots_t, "dots_x": dots_x,
            "group": VGroup(legend, *theta, *humid, *dots_t, *dots_x), "pts_t": pts_t, "pts_x": pts_x}


def _outdoor_c(hours):
    """🌡️ Outdoor air temperature over a summer day in °C: a sine with mean ``OUTDOOR_MEAN_C``, amplitude ``OUTDOOR_AMP_K`` and its peak at ``OUTDOOR_PEAK_H`` — 32 °C at 15 h, 15 °C at 3 h."""
    return OUTDOOR_MEAN_C + OUTDOOR_AMP_K * np.sin(2 * np.pi * (np.asarray(hours, dtype=float) - OUTDOOR_PEAK_H + 6.0) / 24.0)


def _room_c(hours, kind: str):
    """🏠 Steady-state room temperature over the day for a first-order room: the outdoor swing damped by ``1 / sqrt(1 + (ωτ)²)`` and delayed by ``atan(ωτ) / ω`` — a light room with solar gains (``bare``) against a shaded, heavy room opened at night (``managed``)."""
    r = ROOM_RESPONSE[kind]
    omega = 2 * np.pi / 24.0
    damping = r["gain"] / np.sqrt(1 + (omega * r["tau_h"]) ** 2)
    delay = np.arctan(omega * r["tau_h"]) / omega
    return OUTDOOR_MEAN_C + r["offset_k"] + damping * OUTDOOR_AMP_K * np.sin(omega * (np.asarray(hours, dtype=float) - OUTDOOR_PEAK_H + 6.0 - delay))


def _cross_hours() -> tuple[float, float]:
    """⏱️ The two hours at which the outdoor air crosses the room limit: it is cooler than the room before the first and after the second."""
    phase = np.arcsin((ROOM_LIMIT_C - OUTDOOR_MEAN_C) / OUTDOOR_AMP_K)
    return (OUTDOOR_PEAK_H - 6.0 + 24.0 * phase / (2 * np.pi), OUTDOOR_PEAK_H - 6.0 + 24.0 * (np.pi - phase) / (2 * np.pi))


def _day_axes(left, bottom, width, height, y_range, title, ticks=(0, 6, 12, 18, 24)):
    """📈 Small day chart frame: axes, hour ticks with numbers, the room-limit dashed line and a title; returns the mapper ``at(hour, °C)`` and the static group."""
    y0, y1 = y_range
    at = lambda h, t: np.array([left + h / 24.0 * width, bottom + (t - y0) / (y1 - y0) * height, 0.0])
    axes = VGroup(Line(at(0, y0), at(24, y0), color=P_WHITE, stroke_width=1.6), Line(at(0, y0), at(0, y1), color=P_WHITE, stroke_width=1.6))
    marks = VGroup(*[Line(at(h, y0), at(h, y0) + DOWN * 0.05, color=P_WHITE, stroke_width=1.4) for h in ticks],
                   *[Text(str(h), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE).move_to(at(h, y0) + DOWN * 0.17) for h in ticks])
    limit = DashedLine(at(0, ROOM_LIMIT_C), at(24, ROOM_LIMIT_C), color=P_GREEN, stroke_width=1.8, dash_length=0.07)
    limit_tag = Text(f"{label_number(ROOM_LIMIT_C)}", font_size=LABEL_FONT_SIZE - 3, color=P_GREEN).move_to(at(0, ROOM_LIMIT_C) + LEFT * 0.17)
    head = Text(title, font_size=LABEL_FONT_SIZE - 2, color=P_WHITE).move_to(np.array([left + width / 2, bottom + height + 0.2, 0.0]))
    unit = VGroup(Text("h", font_size=LABEL_FONT_SIZE - 4, color=PASTEL_GREY).move_to(at(24, y0) + DOWN * 0.17 + RIGHT * 0.34),
                  Text("°C", font_size=LABEL_FONT_SIZE - 4, color=PASTEL_GREY).move_to(at(0, y1) + LEFT * 0.2 + UP * 0.02))
    return at, VGroup(axes, marks, limit, limit_tag, head, unit)


def _fill_between(at, hours, values, level, color, above: bool):
    """🎨 Translucent polygon between a curve and the horizontal ``level``, over the stretches where the curve is above (``above``) or below it; one polygon per stretch."""
    out, run = VGroup(), []
    flags = (values > level) if above else (values < level)
    for h, v, ok in zip(hours, values, flags):
        if ok:
            run.append((h, v))
        elif run:
            out.add(_poly(at, run, level, color))
            run = []
    if run:
        out.add(_poly(at, run, level, color))
    return out


def _poly(at, run, level, color):
    """🖍️ One closed stretch of ``_fill_between``: the curve points followed by the level line back."""
    pts = [at(h, v) for h, v in run] + [at(run[-1][0], level), at(run[0][0], level)]
    return Polygon(*pts, stroke_width=0, fill_color=color, fill_opacity=0.28)


def _outdoor_chart():
    """🌤️ Day profile of the outdoor air against the room limit at the top left of the decision chart: cyan where the air is cooler than the room (open), orange where it is warmer (close and shade); ``cursor(hour)`` builds the moving marker for the question."""
    at, frame = _day_axes(-6.45, 1.0, 2.95, 1.2, (14, 34), tr("Outdoor air over the day", "Außenluft über den Tag"))
    hours = np.linspace(0, 24, 97)
    values = _outdoor_c(hours)
    curve = VMobject(color=P_YELLOW, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, values)])
    fills = VGroup(_fill_between(at, hours, values, ROOM_LIMIT_C, P_CYAN, above=False), _fill_between(at, hours, values, ROOM_LIMIT_C, P_ORANGE, above=True))

    def cursor(hour: ValueTracker):
        def build():
            h = hour.get_value()
            v = float(_outdoor_c(h))
            col = P_CYAN if v < ROOM_LIMIT_C else P_ORANGE
            return VGroup(Line(at(h, 14), at(h, v), color=col, stroke_width=1.6), Dot(at(h, v), radius=0.06, color=col))

        return always_redraw(build)

    return {"frame": frame, "curve": curve, "fills": fills, "cursor": cursor, "static": VGroup(frame, fills, curve), "at": at}


def _mass_chart():
    """🧱 Room temperature over the day without measures (red, light room with sun) and with shading, thermal mass and night ventilation (cyan): the damped and delayed swing stays at the limit while the bare room reaches 35 °C — the picture behind \"close, shade, let the mass buffer\"."""
    at, frame = _day_axes(3.7, 1.0, 2.6, 1.2, (20, 38), tr("Room temperature", "Raumtemperatur"))
    hours = np.linspace(0, 24, 97)
    bare = VMobject(color=P_RED, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, _room_c(hours, "bare"))])
    managed = VMobject(color=P_CYAN, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, _room_c(hours, "managed"))])
    legend = VGroup(Text(tr("without", "ohne"), font_size=LABEL_FONT_SIZE - 3, color=P_RED), Text(tr("shading + mass", "Verschattung + Masse"), font_size=LABEL_FONT_SIZE - 3, color=P_CYAN)).arrange(RIGHT, buff=0.25)
    legend.move_to(np.array([3.7 + 2.6 / 2, 0.58, 0.0]))
    return {"frame": frame, "bare": bare, "managed": managed, "legend": legend, "static": VGroup(frame, bare, managed, legend), "at": at}


#endregion


#region Beat1 – Load first: shrink cooling before moving air
class Beat1_LastZuerstSenken(Scene):
    NARRATION = [
        ("intro",
         "Plan summer comfort as an architectural sequence: first reduce the load, then ventilate, machines last.",
         "Sommerkomfort architektonisch planen: zuerst die Last senken,\ndann lüften, Technik zuletzt."),
        ("envelope",
         "Start from the cooling load. A heavily insulated, airtight envelope with external shading removes the largest share before any air is moved at all.",
         "Start bei der Kühllast: eine gedämmte, dichte Hülle mit\naußenliegendem Sonnenschutz nimmt den größten Anteil weg."),
        ("natural",
         "What remains is ventilated with the measures of the ventilation video: window, cross and stack ventilation and the night purge from chapter 4.",
         "Den Rest lüften die Maßnahmen aus dem Lüftungsvideo: Fenster-,\nQuer-, Auftriebs- und Nachtlüftung, Kapitel 4."),
        ("reserve",
         "Next plan supply and exhaust air with heat recovery — chapter 5.",
         "Danach Zu- und Abluft mit Wärmerückgewinnung planen — Kapitel 5."),
        ("ducts",
         "Open windows recover nothing; in a Passivhaus the ducts are the main path.",
         "Offene Fenster gewinnen nichts; im Passivhaus sind die Kanäle der Hauptweg."),
        ("cooling",
         "Only what architecture and ventilation cannot remove needs an active cooling system last.",
         "Nur was Architektur und Lüftung nicht schaffen, braucht zuletzt eine aktive Kühlanlage."),
    ]

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Reduce the load first, then ventilate", "Erst die Last senken, dann lüften"))
        din = _din_ref(_references.cite(("din-4108-2", "abschn8")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        hs = detail_house_windows(house_section(HOUSE_CENTER, scale=HOUSE_SCALE))
        lo_win, up_win = hs["windows"]
        ground = house_ground(hs, summer=True)
        haze = heat_haze(hs, left=-6.7, right=-5.5)
        air = house_air(hs)
        air.set_fill(P_RED, opacity=0.22)
        person = _person(hs, HOUSE_CENTER[0] + PERSON_DX * HOUSE_SCALE)
        occupants = furnish_house(hs, occupants=HOUSE_OCCUPANTS_SUMMER)["group"]
        beams = sun_beams(hs, ELEV_SUMMER, per_window=3, reach=SUN_REACH, hot=True)
        sun = sun_corona(beams["sun_c"], color=P_ORANGE, scale=0.45)
        blinds = _blind_set(hs)
        shade = VGroup(*[blind["group"] for blind in blinds])
        stops = sun_beams_stopped(beams, blinds)
        envelope = VMobject(color=P_PRIMARY, stroke_width=5, stroke_opacity=0.95).set_points_as_corners(hs["outer"]).set_z_index(5)
        warm_spots = [person.get_top() + UP * 0.05, *[piece.get_center() for piece in occupants]]
        rows = _rows()
        load = [row["tracker"] for row in rows]
        scale_r = ValueTracker(1.0)

        def heat(rt, r_max=0.45):
            return [ripples(warm_spots, r_max=r_max * scale_r.get_value(), cycles=rt / 1.4)]

        def sunny(rt, r_max=0.45):
            return [*heat(rt, r_max), sun_beams_pulses(beams, rt)]

        chip_nat = _back_chip(tr("← Ventilation · Chapter 4: Window · Cross · Stack · Night", "← Lüftung · Kapitel 4: Fenster · Quer · Auftrieb · Nacht"))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5: Supply/exhaust air · heat recovery", "← Lüftung · Kapitel 5: Zu-/Abluft · Wärmerückgewinnung"))
        chip_nat.move_to(np.array([2.9, CHIP_Y, 0.0]))
        chip_mech.move_to(chip_nat)

        self.add(air)
        self.play(Create(hs["group"]), FadeIn(ground), run_time=1.5)
        self.play(FadeIn(person), FadeIn(occupants), FadeIn(sun, scale=0.7), shine(beams, lag=0.15), FadeIn(beams["patches"]), FadeIn(haze), run_time=1.6)
        self.play(FadeIn(rows[0]["static"]), FadeIn(rows[0]["live"]), *sunny(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.5 + 1.6 + 0.8, during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "envelope"))
        heat_out = [np.array([b["head"].get_center()[0] - 0.05, w["center"][1], 0.0]) for b, w in zip(blinds, hs["windows"])]
        self.play(Create(envelope), FadeIn(shade), FadeIn(rows[1]["static"]), FadeIn(rows[1]["live"]), run_time=0.9)
        self.play(
            lower_blinds(blinds, run_time=1.8), Transform(beams["out"], stops), FadeOut(beams["in"]), FadeOut(beams["patches"]),
            ripples(heat_out, r_max=0.4, color=P_ORANGE, facing=PI, cycles=1.5),
            load[1].animate.set_value(SHARES[1]), air.animate.set_fill(P_RED, opacity=0.12), scale_r.animate.set_value(0.7), *heat(1.8, 0.45),
            run_time=1.8,
        )
        hold_for(self, self.NARRATION, "envelope", during=lambda rt: heat(rt, 0.3))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "natural"))
        night = _night_sky(hs)
        cool_in = _through(lo_win, inward=True)
        warm_out = _through(up_win)
        lanes = VGroup(cool_in, warm_out)
        lane_guides = VGroup(flow_guides(VGroup(cool_in), P_CYAN), flow_guides(VGroup(warm_out), P_ORANGE))

        def purge(rt):
            return [_streams([([cool_in], P_CYAN, P_BLUE), ([warm_out], P_ORANGE, P_RED)], rt, speed=1.05), *heat(rt, 0.28)]

        self.play(FadeOut(sun), FadeOut(beams["out"]), FadeIn(night), lower_blinds(blinds, run_time=1.0, raise_up=True), FadeOut(haze),
                  air.animate.set_fill(P_CYAN, opacity=0.08), run_time=1.0)
        self.play(FadeIn(rows[2]["static"]), FadeIn(rows[2]["live"]), FadeIn(chip_nat), Create(lane_guides), run_time=0.7)
        self.play(load[2].animate.set_value(SHARES[2]), scale_r.animate.set_value(0.5), *purge(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "natural", during=purge)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        hrv = _hrv(hs)
        wlabel = Text(tr(f"Heat recovery η = {label_number(ETA_WRG * 100)} %", f"Wärmerückgewinnung η = {label_number(ETA_WRG * 100)} %"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            np.array([hs["center"][0], hs["roof_peak"][1] + 0.55, 0.0]))
        wleader = Line(wlabel.get_bottom() + DOWN * 0.04, hrv["centre"] + UP * 0.2, color=P_ORANGE, stroke_width=1.3, stroke_opacity=0.8)
        duct_flows = [([hrv["supply"]], P_ORANGE, P_CYAN), ([hrv["extract"]], P_RED, P_ORANGE)]

        def ducts(rt):
            return [_streams(duct_flows, rt, speed=0.9, waves=4), *heat(rt, 0.18)]

        crosses = VGroup(*[cross_mark(size=0.3).move_to(np.array([w["outer"] - 0.85 * HOUSE_SCALE, w["center"][1] + 0.09 * HOUSE_SCALE, 0.0])) for w in (lo_win, up_win)])
        self.play(FadeOut(night), FadeOut(lane_guides), FadeIn(crosses), air.animate.set_fill(P_RED, opacity=0.08), run_time=0.7)
        self.play(FadeIn(hrv["unit"]), FadeIn(hrv["bodies"]), FadeIn(wlabel), Create(wleader), FadeIn(rows[3]["static"]), FadeIn(rows[3]["live"]),
                  stage.transition("cooling.summer-strategy.reserve.natural-to-mechanical-chip", source=chip_nat, target=chip_mech), *ducts(1.4), run_time=1.4)
        self.play(load[3].animate.set_value(SHARES[3]), scale_r.animate.set_value(0.35), *ducts(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "reserve", during=ducts)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ducts"))
        self.play(Indicate(hrv["unit"], color=P_ORANGE, scale_factor=1.15), *ducts(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "ducts", used=1.0, during=ducts)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        cooler = _cooler(hs)
        badge = Circle(radius=0.14, color=BADGE_COLORS[4], stroke_width=2, fill_color=BADGE_COLORS[4], fill_opacity=1.0).move_to(cooler["unit"].get_right() + RIGHT * 0.22)
        clabel = VGroup(badge, Text("4", font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(badge))
        jet_flows = [(cooler["jets"], P_CYAN, P_BLUE)]

        def chill(rt):
            return [*ducts(rt)[:1], _streams(jet_flows, rt, speed=0.9, waves=3), *heat(rt, 0.12)]

        self.play(FadeOut(wlabel), FadeOut(wleader), FadeIn(cooler["unit"]), FadeIn(clabel), FadeIn(rows[4]["static"]), FadeIn(rows[4]["live"]),
                  air.animate.set_fill(P_CYAN, opacity=0.05), *chill(1.0), run_time=1.0)
        self.play(load[4].animate.set_value(SHARES[4]), scale_r.animate.set_value(0.25), *chill(1.2), run_time=1.2)
        self.play(Indicate(rows[4]["head"], color=P_RED), *chill(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "cooling", during=chill)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat2 – Sorption-assisted cooling: engineering with material physics
class Beat2_SorptionsKuehlung(Scene):
    """🌞 Sorptionsgestützte Kühlung (DEC): Entfeuchten → Wärmetausch →
    Verdunsten, solar regeneriert — und ihr mikrobieller Preis.

    https://de.wikipedia.org/wiki/Sorptionsgestützte_Klimatisierung
    """

    NARRATION = [
        ("intro",
         "Side note: sorption-assisted cooling is one of many methods — drying, heat exchange and evaporation without a chiller.",
         "Nebenbemerkung: Sorptionskühlung ist eine unter vielen Methoden — Trocknen, Wärmetausch, Verdunstung ohne Kältemaschine."),
        ("entfeuchten",
         "A desiccant wheel first dries the humid outdoor air — adsorption releases heat, so the dry air leaves warmer than it came.",
         "Das Sorptionsrad entfeuchtet zuerst die schwüle Außenluft —\ndie Sorptionswärme macht die trockene Luft zunächst wärmer."),
        ("tauscher",
         "The plate heat exchanger hands that heat to the exhaust stream and precools the dry air.",
         "Der Plattenwärmetauscher gibt diese Wärme an die Abluft ab\nund kühlt die trockene Luft vor."),
        ("verdunsten",
         "Because the air is now dry, water may evaporate into it: evaporative cooling takes it down to supply temperature.",
         "Weil die Luft jetzt trocken ist, darf Wasser verdunsten:\nVerdunstungskühlung senkt sie auf Zulufttemperatur."),
        ("regeneration",
         "Solar heat regenerates the wheel: it drives the stored moisture out into the exhaust air, so the sun itself powers the cycle.",
         "Solarwärme regeneriert das Rad: sie treibt die gespeicherte\nFeuchte in die Fortluft aus — die Sonne treibt den Kreislauf."),
        ("nachteil",
         "Sharp temperature and humidity swings stress germs, causing mutations; harmful strains preferentially survive.",
         "Starke Temperatur- und Feuchtewechsel stressen Keime. Sie mutieren; bevorzugt überleben die schädlichen."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Side note: sorption-assisted cooling (DEC)", "Nebenbemerkung: Sorptionsgestützte Kühlung (DEC)"))
        din = _din_ref(_references.cite(("vdi-6022-1", "hygiene")).replace(" · ", "\n", 1))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        aside = chip(tr("One of many methods", "Eine unter vielen Methoden"), P_YELLOW, font_size=LABEL_FONT_SIZE)
        aside.move_to(np.array([4.2, 2.35, 0.0]))
        self.play(FadeIn(caption), FadeIn(aside), run_time=0.3)

        y_sup, y_exh = 1.05, -0.25

        wheel_c = np.array([-2.9, 0.4, 0.0])
        wheel = fitted_staffage("cooling-summer-strategy-wheel", width=1.9, height=1.9, rate=0.0, loop=True).move_to(wheel_c)
        wheel_tag = Text(tr("Desiccant wheel", "Sorptionsrad"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        wheel_tag.move_to(np.array([-3.1, -1.05, 0.0]))

        hx = fitted_staffage("cooling-summer-strategy-exchanger", width=1.5, height=1.9).move_to(np.array([-0.3, 0.4, 0.0])).set_z_index(-1)
        hx_tag = Text(tr("Plate heat exchanger", "Plattenwärmetauscher"), font_size=LABEL_FONT_SIZE, color=P_TEAL)
        hx_tag.move_to(np.array([-0.1, -1.05, 0.0]))

        def _humidifier(pos):
            return fitted_staffage("cooling-summer-strategy-humidifier", width=0.9, height=1.05, rate=1.0, loop=True).move_to(pos)

        hum_sup = _humidifier(np.array([2.0, y_sup, 0.0]))
        hum_exh = _humidifier(np.array([2.0, y_exh, 0.0]))
        hum_tag = Text(tr("Evaporative\ncooling", "Verdunstungs-\nkühlung"), font_size=LABEL_FONT_SIZE, color=P_BLUE, line_spacing=0.8)
        hum_tag.move_to(np.array([2.9, -1.2, 0.0]))

        heater_c = np.array([-1.5, y_exh, 0.0])
        heater = fitted_staffage("cooling-summer-strategy-heater", width=0.72, height=1.05, rate=0.0).move_to(heater_c)

        sun = sun_glyph(np.array([-5.0, -1.8, 0.0])).scale(0.34)
        collector = fitted_staffage("cooling-summer-strategy-collector", width=1.6, height=0.75, rate=0.0).move_to(np.array([-3.6, -1.8, 0.0]))
        sun_rays = VGroup(*[
            Arrow(np.array([-4.72, -1.87 - 0.1 * k, 0.0]), np.array([-4.35, -2.1 - 0.12 * k, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=2.4, max_tip_length_to_length_ratio=0.3)
            for k in (0, 1)
        ])
        solar_flow = smooth_path([collector.get_corner(UR) + LEFT * 0.1 + DOWN * 0.05, np.array([-1.7, -2.0, 0.0]),
                                  heater.get_bottom() + LEFT * 0.2 + DOWN * 0.04])
        solar_duct = flow_guides(VGroup(solar_flow), P_YELLOW, opacity=0.5)
        collector_tag = Text(tr("Solar collector", "Solarkollektor"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        collector_tag.next_to(collector, DOWN, buff=0.08)
        solar_tag = Text(tr("Solar heat → heating coil", "Solarwärme → Heizregister"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        solar_tag.move_to(np.array([0.0, -2.3, 0.0]))
        regen_read = math_label(r"70\,\mathrm{°C}", at=np.array([-1.5, 0.58, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        profile = _profile()
        solar_all = VGroup(sun, sun_rays, collector, collector_tag, solar_tag, solar_duct, regen_read)

        t_reads = VGroup(
            math_label(rf"32\,\mathrm{{°C}}\;\text{{{tr('humid', 'feucht')}}}", at=np.array([-4.1, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_ORANGE),
            math_label(rf"48\,\mathrm{{°C}}\;\text{{{tr('dry', 'trocken')}}}", at=np.array([-1.5, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_RED),
            math_label(r"24\,\mathrm{°C}", at=np.array([0.95, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_YELLOW),
            math_label(r"18\,\mathrm{°C}", at=np.array([3.6, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_CYAN),
        )
        x_reads = VGroup(*[math_label(rf"{label_number(x_value, 1 if x_value % 1 else 0)}\,\mathrm{{g/kg}}", at=np.array([x - (0.45 if i == 0 else 0.0), y_sup + 0.28, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_BLUE)
                           for i, (x, (_t, x_value)) in enumerate(zip(STATION_X, DEC_STATES))])
        end_tags = VGroup(
            Text(tr("Outdoor air", "Außenluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to([-5.9, y_sup + 0.55, 0.0]),
            Text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to([5.0, y_sup + 0.55, 0.0]),
            Text(tr(f"Extract air {unit_text('26', '°C')}", "Abluft 26 °C"), font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to([5.0, y_exh - 0.62, 0.0]),
            Text(tr("Exhaust air\nhumid · warm", "Fortluft\nfeucht · warm"), font_size=LABEL_FONT_SIZE, color=P_ORANGE, line_spacing=0.8).move_to([-5.55, y_exh - 0.62, 0.0]),
        )

        def _lane(x0, x1, y):
            return VGroup(smooth_path([np.array([x0, y, 0.0]), np.array([(x0 + x1) / 2, y, 0.0]),
                                       np.array([x1, y, 0.0])]))

        sup_seg1 = _lane(-5.3, -2.0, y_sup)
        sup_seg2 = _lane(-2.0, 1.45, y_sup)
        sup_seg3 = _lane(1.45, 4.9, y_sup)
        exh_seg1 = _lane(4.9, 0.5, y_exh)
        exh_seg2 = _lane(0.5, -2.1, y_exh)
        exh_seg3 = _lane(-2.1, -5.3, y_exh)

        self.play(
            FadeIn(wheel), FadeIn(wheel_tag),
            FadeIn(hx), FadeIn(hx_tag),
            FadeIn(hum_sup), FadeIn(hum_exh), FadeIn(hum_tag),
            FadeIn(heater),
            Create(flow_guides(VGroup(*sup_seg1, *sup_seg2, *sup_seg3), P_CYAN, opacity=0.2)),
            Create(flow_guides(VGroup(*exh_seg1, *exh_seg2, *exh_seg3), P_TEAL, opacity=0.2)),
            FadeIn(end_tags[0]), FadeIn(end_tags[2]),
            run_time=2.6,
        )
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.6)

        def _spin(run_time):
            wheel.rate = WHEEL_TIMELAPSE
            return Wait(run_time)

        running = []

        def dec(rt):
            return [_streams(running, rt, speed=0.75, waves=5), _spin(rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "entfeuchten"))
        self.play(FadeIn(t_reads[0]), FadeIn(x_reads[0]), FadeIn(profile["static"]), FadeIn(profile["dots_t"][0]), FadeIn(profile["dots_x"][0]), run_time=0.4)
        running.append((sup_seg1, P_ORANGE, P_RED))
        self.play(*dec(2.6), run_time=2.6)
        self.play(FadeIn(t_reads[1]), FadeIn(x_reads[1]), Create(profile["theta"][0]), Create(profile["humid"][0]), FadeIn(profile["dots_t"][1]), FadeIn(profile["dots_x"][1]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "entfeuchten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "tauscher"))
        heat_down = VGroup(*[
            Arrow(np.array([x, y_sup - 0.25, 0.0]), np.array([x, y_exh + 0.25, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=3, max_tip_length_to_length_ratio=0.3)
            for x in (-0.8, -0.3, 0.2)
        ])
        running.append((sup_seg2, P_RED, P_YELLOW))
        self.play(LaggedStart(*[GrowArrow(a) for a in heat_down], lag_ratio=0.3), *dec(2.4), run_time=2.4)
        self.play(FadeIn(t_reads[2]), FadeIn(x_reads[2]), Create(profile["theta"][1]), Create(profile["humid"][1]), FadeIn(profile["dots_t"][2]), FadeIn(profile["dots_x"][2]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "tauscher", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verdunsten"))
        running.append((sup_seg3, P_YELLOW, P_CYAN))
        self.play(Indicate(hum_sup, color=P_BLUE, scale_factor=1.12), *dec(2.4), run_time=2.4)
        self.play(FadeIn(t_reads[3]), FadeIn(x_reads[3]), FadeIn(end_tags[1]), Create(profile["theta"][2]), Create(profile["humid"][2]), FadeIn(profile["dots_t"][3]), FadeIn(profile["dots_x"][3]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "verdunsten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "regeneration"))
        heater.rate = 3.0
        collector.rate = COLLECTOR_RATE
        self.play(FadeOut(profile["group"]), FadeIn(sun, scale=0.7), FadeIn(sun_rays), FadeIn(collector), FadeIn(collector_tag), *dec(1.0), run_time=1.0)
        running.append(([solar_flow], P_YELLOW, P_ORANGE))
        self.play(Create(solar_duct), FadeIn(solar_tag), Indicate(collector, color=P_YELLOW, scale_factor=1.1), *dec(1.4), run_time=1.4)
        running.extend([(exh_seg1, P_TEAL, P_BLUE), (exh_seg2, P_BLUE, P_ORANGE), (exh_seg3, P_ORANGE, P_RED)])
        self.play(Indicate(heater, color=P_RED, scale_factor=1.1), FadeIn(regen_read), *dec(1.6), run_time=1.6)
        self.play(FadeIn(end_tags[3]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "regeneration", during=dec)

        def _microbe(pos, color):
            return VGroup(_manim_module.icon_glyph("microbe", color=color, width=0.3)).move_to(pos)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nachteil"))
        strip_y = -2.0
        panel = RoundedRectangle(
            width=10.0, height=1.0, corner_radius=0,
            color=P_RED, stroke_width=_theme_module.CHROME_BORDER, fill_color=_theme_module.CHROME_FILL, fill_opacity=0.94,
        ).move_to(np.array([0.0, strip_y, 0.0]))
        normal = VGroup(*[
            _microbe([-3.3 + i * 0.55, strip_y - 0.08, 0.0], P_TEAL) for i in range(4)
        ])
        survivors = (normal[2], normal[3])
        cycle_tag = math_label(r"\Delta\theta\!\uparrow\;\;\Delta x\!\uparrow", at=np.array([-4.75, strip_y - 0.08, 0.0]),
                               size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        verdict = Text(tr("Mutation:\nthe harmful survive", "Mutation:\ndie Schädlichen überleben"),
                       font_size=LABEL_FONT_SIZE, color=P_RED, line_spacing=0.8)
        verdict.move_to(np.array([2.9, strip_y, 0.0]))
        self.play(FadeOut(solar_all), *dec(0.4), run_time=0.4)
        self.play(FadeIn(panel), FadeIn(normal), FadeIn(cycle_tag), *dec(0.9), run_time=0.9)
        for flash in (P_RED, P_CYAN):
            self.play(panel.animate.set_stroke(color=flash), *dec(0.35), run_time=0.35)
        self.play(
            *[m.animate.scale(1.2).set_color(P_RED) for m in normal],
            *dec(1.0),
            run_time=1.0,
        )
        self.play(
            LaggedStart(*[FadeOut(m, scale=0.4) for m in normal[:2]], lag_ratio=0.15),
            *[m[0].animate.set_fill(opacity=0.65) for m in survivors], *dec(1.0),
            run_time=1.0,
        )
        clones = VGroup(_microbe([0.1, strip_y - 0.08, 0.0], P_RED), _microbe([0.65, strip_y - 0.08, 0.0], P_RED))
        self.play(FadeIn(clones, scale=0.5), FadeIn(verdict), *dec(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "nachteil", during=dec)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – The operating rule: natural first, machines last
class Beat3_KomfortStrategie(Scene):
    NARRATION = [
        ("intro",
         "Put the levers together and they become one operating rule you can follow every day.",
         "Zusammen ergeben die Stellgrößen eine Betriebsregel, der man täglich folgen kann."),
        ("question",
         "Every decision starts with the same question: is the outdoor air cooler than the room?",
         "Am Anfang steht immer dieselbe Frage: ist die Außenluft kühler als der Raum?"),
        ("yes",
         "Usable outdoor air? As in ventilation chapter 4, set openings for cross or stack flow to carry heat away freely.",
         "Wenn ja: natürlich lüften (Lüftung Kapitel 4) — Öffnung einstellen,\nQuer- oder Auftriebsweg wählen, die Außenluft trägt die Wärme ab."),
        ("no",
         "If it is not, close and shade, and let the thermal mass buffer the day until the night window opens again.",
         "Wenn nein: schließen und verschatten — die Speichermasse\npuffert, bis das Nachtfenster wieder aufgeht."),
        ("reserve",
         "Only the small remainder uses chapter 5’s supply and exhaust air with heat recovery, as planned in the first beat.",
         "Nur was diese Schritte nicht schaffen, geht an Zu- und Abluft\nmit Wärmerückgewinnung (Lüftung Kapitel 5)."),
        ("cooling",
         "If that still is not enough, plan an active cooling system as the final measure.",
         "Reicht auch das nicht, plane als letzte Maßnahme eine aktive Kühlanlage."),
        ("close",
         "Architecture first, outdoor air second, active cooling last.",
         "Architektur zuerst, Außenluft danach, aktive Kühlung zuletzt."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Strategy: free cooling first", "Strategie: freie Kühlung zuerst"))
        din = _din_ref(_references.cite(("din-en-16798-1", "kategorien")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        start = chip(tr("Summer day", "Sommertag"), P_WHITE).move_to(np.array([0.0, 2.28, 0.0]))

        q_text = Text(tr("Outdoor air cooler\nthan the room?", "Außenluft kühler\nals der Raum?"), font_size=LABEL_FONT_SIZE,
                      color=P_YELLOW, line_spacing=0.7)
        diamond = Polygon(
            np.array([0.0, 0.66, 0.0]), np.array([2.6, 0.0, 0.0]),
            np.array([0.0, -0.66, 0.0]), np.array([-2.6, 0.0, 0.0]),
            color=P_YELLOW, stroke_width=2.2,
        )
        q_text.move_to(diamond.get_center())
        question = VGroup(diamond, q_text).move_to(np.array([0.0, 1.22, 0.0]))

        yes_box = chip(tr("Ventilate naturally", "Natürlich lüften"), P_CYAN).move_to(np.array([-3.45, 0.02, 0.0]))
        yes_sub = chip(tr("Opening · air path · schedule", "Öffnung · Luftweg · Zeitplan"), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        yes_sub.move_to(np.array([-3.45, -0.78, 0.0]))
        no_box = chip(tr("Close + shade", "Schließen + verschatten"), P_ORANGE).move_to(np.array([3.45, 0.02, 0.0]))
        no_sub = chip(tr("Thermal mass buffers", "Speichermasse puffert"), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        no_sub.move_to(np.array([3.45, -0.78, 0.0]))

        mech = chip(tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), P_ORANGE).move_to(np.array([0.0, -1.35, 0.0]))
        cool = chip(tr("Active cooling system", "Aktive Kühlanlage"), P_RED).move_to(np.array([0.0, -1.95, 0.0]))
        goal = chip(tr("Comfort", "Komfort"), P_GREEN).move_to(np.array([0.0, -2.55, 0.0]))

        def _link(a, b, color=P_WHITE):
            return Arrow(a, b, buff=0.10, color=color, stroke_width=3,
                         max_tip_length_to_length_ratio=0.10)

        links = VGroup(
            _link(start.get_bottom(), question.get_top()),
            _link(diamond.get_left(), yes_box.get_top(), P_CYAN),
            _link(diamond.get_right(), no_box.get_top(), P_ORANGE),
            _link(yes_box.get_bottom(), yes_sub.get_top(), P_CYAN),
            _link(no_box.get_bottom(), no_sub.get_top(), P_ORANGE),
            _link(yes_sub.get_bottom(), mech.get_left(), P_PRIMARY),
            _link(no_sub.get_bottom(), mech.get_right(), P_PRIMARY),
            _link(mech.get_bottom(), cool.get_top(), P_ORANGE),
            _link(cool.get_bottom(), goal.get_top(), P_GREEN),
        )
        yes_lbl = Text(tr("yes", "ja"), font_size=LABEL_FONT_SIZE, color=P_CYAN).next_to(links[1].get_center(), RIGHT, buff=0.14)
        no_lbl = Text(tr("no", "nein"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(links[2].get_center(), LEFT, buff=0.14)

        chart = VGroup(start, question, yes_box, yes_sub, no_box, no_sub,
                       mech, cool, goal, links, yes_lbl, no_lbl)
        fit_band(chart, top=2.35, bottom=-2.55)

        token = Dot(radius=0.11, color=P_YELLOW, fill_opacity=1.0).move_to(_park(start))
        day = _outdoor_chart()
        mass = _mass_chart()
        hour = ValueTracker(0.0)
        cursor = day["cursor"](hour)
        first_cross, second_cross = _cross_hours()
        chip_nat = _back_chip(tr("← Ventilation · Chapter 4", "← Lüftung · Kapitel 4")).move_to(np.array([-4.9, -1.6, 0.0]))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5", "← Lüftung · Kapitel 5")).move_to(np.array([4.9, -1.6, 0.0]))

        self.play(FadeIn(start), Create(question), run_time=1.2)
        self.play(
            LaggedStart(
                *[Create(link) for link in links],
                FadeIn(yes_box), FadeIn(no_box), FadeIn(yes_sub), FadeIn(no_sub),
                FadeIn(mech), FadeIn(cool), FadeIn(goal), FadeIn(yes_lbl), FadeIn(no_lbl),
                lag_ratio=0.10,
            ),
            run_time=2.6,
        )
        self.play(FadeIn(day["static"]), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.2 + 2.6 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "question"))
        self.play(FadeIn(token), FadeIn(cursor), run_time=0.4)
        self.play(token.animate.move_to(_park(question)), Indicate(question, color=P_YELLOW), hour.animate.set_value(24.0), run_time=1.6, rate_func=linear)
        hold_for(self, self.NARRATION, "question", used=0.4 + 1.6 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "yes"))
        self.play(
            token.animate.set_color(P_CYAN).move_to(_park(yes_box)),
            Indicate(yes_box, color=P_CYAN),
            *dim_chip(no_box, 0.3), *dim_chip(no_sub, 0.3),
            FadeIn(chip_nat), hour.animate.set_value((first_cross + 0.0) / 2 + 0.0),
            run_time=1.2,
        )
        self.play(token.animate.move_to(_park(yes_sub)), Indicate(yes_sub, color=P_PRIMARY), run_time=1.1)
        hold_for(self, self.NARRATION, "yes", used=1.2 + 1.1 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "no"))
        self.play(
            *dim_chip(no_box, 1.0), *dim_chip(no_sub, 1.0),
            token.animate.set_color(P_ORANGE).move_to(_park(no_box)), hour.animate.set_value(15.0),
            run_time=0.9,
        )
        self.play(FadeIn(mass["static"]), run_time=0.8)
        self.play(Indicate(no_box, color=P_ORANGE), run_time=0.7)
        self.play(token.animate.move_to(_park(no_sub)), Indicate(no_sub, color=P_PRIMARY), run_time=1.0)
        hold_for(self, self.NARRATION, "no", used=0.9 + 0.8 + 0.7 + 1.0 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        self.play(token.animate.move_to(_park(mech)), Indicate(mech, color=P_ORANGE), FadeIn(chip_mech), run_time=1.2)
        hold_for(self, self.NARRATION, "reserve", used=1.2 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        self.play(token.animate.set_color(P_RED).move_to(_park(cool)), Indicate(cool, color=P_RED), run_time=1.1)
        hold_for(self, self.NARRATION, "cooling", used=1.1 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "close"))
        self.play(
            token.animate.set_color(P_GREEN).move_to(_park(goal)),
            Indicate(goal, color=P_GREEN),
            run_time=1.2,
        )
        self.play(FadeOut(token), run_time=0.3)
        hold_for(self, self.NARRATION, "close", used=1.2 + 0.3 + 0.35)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
