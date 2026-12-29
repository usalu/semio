

import functools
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
import sys as _sys


_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
body_text = _manim_module.body_text
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
window_chip = _manim_module.window_chip
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_DEEP_DARK = _manim_module.P_DEEP_DARK
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
PANEL_EDGE = 1.8
math_panel = functools.partial(_manim_module.math_panel, edge_buff=PANEL_EDGE)
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
furnish_house = _manim_module.furnish_house
HOUSE_OCCUPANTS_SUMMER = _manim_module.HOUSE_OCCUPANTS_SUMMER
section_material = _manim_module.section_material
thermometer_glyph = _manim_module.thermometer_glyph
construction_layers = _manim_module.construction_layers
window_opening = _manim_module.window_opening
house_interior = _manim_module.house_interior
sun_glyph = _manim_module.sun_glyph
radiation_ray = _manim_module.radiation_ray
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
droplets = _manim_module.droplets
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
dim_arrow = _manim_module.dim_arrow
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
in_place = _manim_module.in_place
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
load_vo_timing = _manim_module.load_vo_timing

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module titles — animated once, self.add()'ed on later beats.
TITLE_OPAQUE_DE = "Transmissionswärme: Opake Bauteile"
TITLE_LAST_DE = "Lüftungslast im Sommer"


#region Speech pace
def _until(scene, second: float, during=None):
    """⏳ Keep the picture until this second of the running clause, so that the next reveal meets its spoken word; ``during`` builds the motion for the seconds left."""
    left = second - (float(scene.renderer.time) - scene._vo_caption_t0)
    if left <= 0.05:
        return
    if during:
        scene.play(*during(left), run_time=left)
    else:
        scene.wait(left, frozen_frame=False)


def _squished(kind, mob, run_time: float, **kw):
    """🎯 A reveal of 0.6 s at the start of a longer play, so that the motion around it keeps its rhythm."""
    return kind(mob, rate_func=squish_rate_func(smooth, 0.0, min(1.0, 0.6 / run_time)), **kw)


def _speak_formula(scene, row, box, steps, during=None):
    """🧮 Let a formula arrive with its words: ``steps`` are ``(second, part indices)`` of the running clause, and the empty frame never stands alone."""
    for k, (second, parts) in enumerate(steps):
        _until(scene, second, during)
        now = float(scene.renderer.time) - scene._vo_caption_t0
        left = max(0.6, steps[k + 1][0] - now if k + 1 < len(steps) else 0.9)
        frame = [_squished(Create, box, left)] if k == 0 and box is not None else []
        scene.play(*[_squished(FadeIn, row[i], left) for i in parts], *frame, *(during(left) if during else []), run_time=left)
#endregion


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


#region Running example
# 🧮 The numbers of Beat 3 are read from the Lüftung video, never redefined: q_v,R from chapter 2
# (``2_ventilation/2_luftmenge``), c_Luft, Δθ, Δx and r from chapter 3 (``2_ventilation/3_waermestrom_luft``), η_WRG from
# chapter 5 (``2_ventilation/5_mechanische_lueftung``). The opaque load is Beat 1's U · A · Δθ_eq on the roof and
# the outer wall of the Heating example house (Heating Modul 2: 89 m² · 0,20 and 209 m² · 0,24 W/(m²·K)).
V_DOT = 220.0
Q_V_R = V_DOT / 3600.0
RHO_AIR, C_LUFT, R_LAT = 1.2, 0.34, 2450.0
D_THETA, D_X = 6.0, 4.5
ETA_WRG = 0.8
A_ROOF, U_ROOF, A_WALL, U_WALL = 89.0, 0.20, 209.0, 0.24
UA_OPAQUE = A_ROOF * U_ROOF + A_WALL * U_WALL
D_THETA_EQ = 10.0
Q_SENS = V_DOT * C_LUFT * D_THETA
Q_LAT = RHO_AIR * R_LAT * D_X * Q_V_R
W_OPAQUE, W_SENS, W_LAT = (round(v, -1) for v in (UA_OPAQUE * D_THETA_EQ, Q_SENS, Q_LAT))
W_SENS_WRG = round(Q_SENS * (1.0 - ETA_WRG), -1)

THETA_I, THETA_E = 26.0, 32.0
THETA_EQ = THETA_I + D_THETA_EQ
_solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")
ABSORPTION, IRRADIANCE, H_EXTERNAL = 0.9, _solar.clear_day_peak("roof")[1], 25.0
THETA_ROOF = THETA_E + ABSORPTION * IRRADIANCE / H_EXTERNAL
PRESSURE_KPA = 101.325
WALL_BUILDUP = (("plaster", 0.015, 0.70), ("masonry", 0.175, 0.50), ("insulation", None, 0.035), ("render", 0.020, 0.87))
R_SI, R_SE = 0.13, 0.04
D_INSULATION_LOW_U = 0.20

AIR = semio_color("secondary")
SENS = P_RED
LATENT = P_CYAN
OPAQUE = P_YELLOW


def saturation_kpa(theta: float) -> float:
    """💧 Saturation vapour pressure of water over a flat surface in kPa (Magnus form of Alduchov and Eskridge, valid for −40 to 50 °C).

    https://doi.org/10.1175/1520-0450(1996)035<0601:IMFAOS>2.0.CO;2
    """
    return 0.61094 * float(np.exp(17.625 * theta / (theta + 243.04)))


def humidity_ratio(theta: float, phi: float) -> float:
    """💧 Humidity ratio x in g/kg of air at ``theta`` in °C and relative humidity ``phi`` (0–1), at 101,325 kPa."""
    vapour = phi * saturation_kpa(theta)
    return 1000.0 * 0.622 * vapour / (PRESSURE_KPA - vapour)


def dew_point(x: float) -> float:
    """💧 Dew point in °C of air with humidity ratio ``x`` in g/kg: the temperature whose saturation pressure equals the vapour pressure."""
    vapour = PRESSURE_KPA * (x / 1000.0) / (0.622 + x / 1000.0)
    ln = float(np.log(vapour / 0.61094))
    return 243.04 * ln / (17.625 - ln)


X_I = humidity_ratio(THETA_I, 0.5)
X_E = X_I + D_X
THETA_DEW = dew_point(X_E)
THETA_WRG = THETA_E - ETA_WRG * (THETA_E - THETA_I)
THETA_EXHAUST = THETA_I + ETA_WRG * (THETA_E - THETA_I)


def wall_u(d_insulation: float) -> float:
    """🧱 U value in W/(m²K) of the example wall from its layers and the films: 1 / (R_si + Σ d/λ + R_se)."""
    resistance = R_SI + R_SE + sum((d_insulation if d is None else d) / lam for _k, d, lam in WALL_BUILDUP)
    return 1.0 / resistance


def wall_profile(d_insulation: float, d_theta: float = D_THETA_EQ):
    """🌡️ Temperatures in °C at the nodes of the wall from the outer equivalent temperature to the room air: outer air, outer surface, the three layer joints, inner surface, inner air."""
    layers = [(d_insulation if d is None else d) / lam for _k, d, lam in WALL_BUILDUP][::-1]
    q = wall_u(d_insulation) * d_theta
    t, nodes = THETA_I + d_theta, []
    nodes.append(t)
    for r in (R_SE, *layers, R_SI):
        t -= q * r
        nodes.append(t)
    return nodes


D_INSULATION_BASE = (1.0 / U_WALL - R_SI - R_SE - sum(d / lam for _k, d, lam in WALL_BUILDUP if d is not None)) * 0.035

HOUSE_SCALE_B1, HOUSE_SCALE_B3 = 0.96, 0.96
B1_GROUND_Y = B3_GROUND_Y = -1.08
B1_HOUSE_X = 0.55
B3_HOUSE_X = -3.3
NOON_ELEVATION = np.radians(60.0)
NOON_SUN_Y = 2.72
#endregion


#region Shared visual motifs

def _build_house(center=ORIGIN, scale: float = 1.0, *, sunlit: str = "right"):
    """🏠 The Physical Fundamentals section house, keyed for the opaque-envelope beats.

    ``envelope`` is a separate heat overlay of the roof and the wall on the ``sunlit`` side; ``air`` tints the interior.
    ``roof_l`` and ``roof_r`` are the points of the outer roof face above the outer wall faces, ``roof_drop`` is the roof thickness downwards.
    """
    h = detail_house_windows(house_section(np.array(center, dtype=float) + UP * 0.05, scale))
    air = house_interior(h)
    envelope = VGroup(h["wall_right"] if sunlit == "right" else h["walls"][0], h["roof"][0]).copy().set_fill(P_RED, opacity=0)
    h["group"].add(envelope)
    peak = h["roof_peak"]
    above = lambda x, eave: peak + (eave - peak) * (x - peak[0]) / (eave[0] - peak[0])
    return {
        "house": h["group"], "air": air, "windows": h["windows"],
        "envelope": envelope, "material": h["material"], "roof": h["roof"][0],
        "bl": h["bottom_left"], "br": h["bottom_right"], "tl": h["top_left"], "tr": h["top_right"],
        "roof_l": above(h["bottom_left"][0], h["eave_left"]), "roof_r": above(h["bottom_right"][0], h["eave_right"]), "roof_drop": h["outer"][2] - h["eave_left"],
        "roof_peak": peak, "center": h["center"], "section": h,
        "occupants": furnish_house(h, occupants=HOUSE_OCCUPANTS_SUMMER)["group"],
    }


def _opaque_area(h):
    """🟦 The opaque area A marked on the section itself: every wall piece without the windows, and both roof slopes between the outer wall faces."""
    walls = [piece.copy() for piece in (*h["section"]["walls"][0], h["section"]["wall_right"])]
    slopes = [Polygon(side, h["roof_peak"], h["roof_peak"] + h["roof_drop"], side + h["roof_drop"]) for side in (h["roof_l"], h["roof_r"])]
    return VGroup(*[part.set_fill(P_CYAN, opacity=0.55).set_stroke(width=0) for part in (*walls, *slopes)])


def _house_at_ground(x: float, ground_y: float, scale: float, *, sunlit: str = "right"):
    """🏠 ``_build_house`` standing on ``ground_y``: the floor slab's underside sits on the ground line."""
    probe = house_section(ORIGIN, scale)
    lift = float(probe["center"][1] - probe["floor"].get_bottom()[1])
    return _build_house(np.array([x, ground_y + lift - 0.05, 0.0]), scale, sunlit=sunlit)


def _inward_tracks(h):
    """↘️ Heat tracks through the opaque envelope from outside in: two through each roof slope and one through the sunlit right wall, every one square to the surface it passes. The wall track ends just inside the inner wall face, clear of people, slabs and windows."""
    tracks = []
    lower, _upper = h["windows"]
    wall_y = (float(lower["lintel"]) + float(h["section"]["level_1"].get_bottom()[1])) / 2
    reach = float(h["section"]["wall"]) + 0.12
    for eave in (h["roof_l"], h["roof_r"]):
        slope = h["roof_peak"] - eave
        normal = np.array([-slope[1], slope[0], 0.0]) / np.linalg.norm(slope)
        normal = normal if normal[1] > 0 else -normal
        tracks += [smooth_path([p + normal * d for d in (0.5, 0.1, -0.3, -0.6)]) for p in (eave + slope * f for f in (0.35, 0.72))]
    wall = np.array([h["tr"][0], wall_y, 0.0])
    tracks.append(smooth_path([wall + RIGHT * d for d in (0.55, 0.2, -0.1, -reach)]))
    return VGroup(*tracks)


def _ground(y: float, *, x0: float = -7.4, x1: float = 7.4):
    """🟫 Summer ground strip: a warm band under a ground line."""
    band = Rectangle(width=x1 - x0, height=0.16, stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.16).move_to(np.array([(x0 + x1) / 2, y - 0.08, 0.0]))
    line = Line(np.array([x0, y, 0.0]), np.array([x1, y, 0.0]), color=P_ORANGE, stroke_width=2.2, stroke_opacity=0.6)
    return VGroup(band, line)


def _build_sun(sun_pos):
    """☀️ Solar disc with a corona of twelve ray ticks."""
    pos = np.array(sun_pos, dtype=float)
    disc = sun_glyph(pos).scale(0.5)
    ticks = VGroup(*[Line(pos + 0.42 * np.array([np.cos(a), np.sin(a), 0.0]), pos + 0.56 * np.array([np.cos(a), np.sin(a), 0.0]), color=P_YELLOW, stroke_width=2.4, stroke_opacity=0.8)
                     for a in np.linspace(0, TAU, 12, endpoint=False)])
    return VGroup(ticks, disc)


def _noon_sun_at(targets, *, side: float):
    """☀️ Place of the summer noon sun on one ``side`` (-1 left, 1 right) from which the rays reach ``targets`` at 60°."""
    middle = np.mean([np.array(t, dtype=float) for t in targets], axis=0)
    rise = NOON_SUN_Y - middle[1]
    return middle + np.array([side * rise / np.tan(NOON_ELEVATION), rise, 0.0])


def _parallel_rays(sun_pos, targets, *, gap: float = 0.45):
    """━ Straight parallel sun rays ending on ``targets`` — one shared direction from the sun."""
    sun_pos = np.array(sun_pos, dtype=float)
    targets = [np.array(t, dtype=float) for t in targets]
    aim = np.mean(targets, axis=0) - sun_pos
    aim /= np.linalg.norm(aim)
    starts = [t - aim * (float(np.dot(t - sun_pos, aim)) - gap) for t in targets]
    return VGroup(*[radiation_ray(a, b) for a, b in zip(starts, targets)]), [[a, b] for a, b in zip(starts, targets)]


def _tag(text: str, color, at, anchors):
    """🏷️ Label with a thin leader and an anchor dot per source it names, in the source colour; each leader leaves the label where it faces its source."""
    label = Text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([*at, 0.0][:3], dtype=float))
    half = np.array([label.width, label.height, 0.0]) / 2 + 0.07
    starts = [label.get_center() + np.clip(np.array(a, dtype=float) - label.get_center(), -half, half) for a in anchors]
    leaders = VGroup(*[Line(s, np.array(a, dtype=float), color=color, stroke_width=1.4, stroke_opacity=0.65) for s, a in zip(starts, anchors)])
    dots = VGroup(*[Dot(np.array(a, dtype=float), radius=0.035, color=color) for a in anchors])
    return VGroup(label, leaders, dots)


#region Air through the openings
def _through(win, scale: float, reach: float, *, inward: bool, dy: float = 0.0):
    """➡️ Particle track through one opening — from the room out, or reversed from outside in."""
    x, y = float(win["outer"]), float(win["center"][1])
    pts = [(x + 1.05 * scale, y - 0.06 + dy), (x + 0.35 * scale, y + dy), (x - 0.18 * scale, y + 0.03 + dy),
           (x - reach, y + 0.2 + dy)]
    if inward:
        pts = pts[::-1]
    return smooth_path([np.array([px, py, 0.0]) for px, py in pts])


def _summer_tracks(h, scale: float, reach: float):
    """🧭 Summer air tracks of each storey on its own, because the slab between them is closed: hot humid outdoor air enters in the upper half of every opening, cooler and denser room air leaves in its lower half."""
    quarter = lambda win: 0.24 * (float(win["lintel"]) - float(win["sill"]))
    return {"hot": [_through(win, scale, reach, inward=True, dy=quarter(win)) for win in h["windows"]],
            "cool": [_through(win, scale, reach, inward=False, dy=-quarter(win)) for win in h["windows"]],
            "wet": [_through(win, scale, reach, inward=True, dy=quarter(win) + 0.07) for win in h["windows"]]}


def _summer_air(tracks, rt: float, *, speed: float = 0.6):
    """💨 Summer streams for ``rt`` seconds — the openings of Lüftung Kapitel 1 with the direction reversed."""
    return [flow_animation([(tracks["hot"], P_RED, P_ORANGE)], waves=3, cycles=speed * rt),
            flow_animation([(tracks["cool"], P_CYAN, P_BLUE)], waves=3, cycles=speed * rt),
            flow_animation([(tracks["wet"], LATENT)], waves=4, radius=0.05, cycles=speed * rt, streak=False)]
#endregion


#region Plate heat exchanger
EXCHANGER_C = np.array([-3.9, 0.55, 0.0])
EXCHANGER_REACH = 2.6
DUCT_W = 0.34


def _plate_exchanger(center=EXCHANGER_C):
    """🔀 Cross-flow plate heat exchanger in section: two air paths of one duct width cross between thin plates without mixing. The outdoor air gives ``ETA_WRG`` of its excess over the room to the extract air, so it enters at ``THETA_WRG`` and the exhaust air leaves with the heat it took up (``THETA_EXHAUST``).

    https://en.wikipedia.org/wiki/Plate_heat_exchanger
    """
    core, lane, reach = 0.95, 0.42, EXCHANGER_REACH
    at = lambda x, y: center + np.array([x, y, 0.0])
    tip = lambda k: at(*(core * np.array([(1, 0), (0, 1), (-1, 0), (0, -1)][k])))
    plates = VGroup(*[Line(tip(2) + (tip(1) - tip(2)) * f, tip(3) + (tip(0) - tip(3)) * f, color=P_WHITE, stroke_width=1.3, stroke_opacity=0.55) for f in np.linspace(0.1, 0.9, 9)])
    casing = Rectangle(width=2 * core, height=2 * core, color=P_WHITE, stroke_width=2.4, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(center)
    diamond = Polygon(*[tip(k) for k in range(4)], color=P_WHITE, stroke_width=2.0)
    walls = VGroup(*[Line(at(side * core, dy * lane + edge * DUCT_W / 2), at(side * reach, dy * lane + edge * DUCT_W / 2), color=P_WHITE, stroke_width=2.0) for side in (-1, 1) for dy in (-1, 1) for edge in (-1, 1)])
    route = lambda points: VMobject().set_points_as_corners([at(x, y) for x, y in points])
    lanes = (-0.07, 0.07)
    warm = VGroup(*[route([(-reach, lane + d), (-core / 2 - 0.05, lane + d), (core / 2 + 0.05, -lane + d), (reach, -lane + d)]) for d in lanes])
    cool = VGroup(*[route([(reach, lane + d), (core / 2 + 0.05, lane + d), (-core / 2 - 0.05, -lane + d), (-reach, -lane + d)]) for d in lanes])
    reading = lambda name, theta, digits, x, y, color: VGroup(
        Text(name, font_size=LABEL_FONT_SIZE, color=color), math_label(rf"{label_number(theta, digits)}\,\mathrm{{°C}}", size=LABEL_FONT_SIZE + 1, color=color)).arrange(DOWN, buff=0.08).move_to(at(x, y))
    labels = VGroup(reading(tr("Outdoor air", "Außenluft"), THETA_E, 0, -1.85, lane + 0.55, P_RED), reading(tr("Extract air", "Abluft"), THETA_I, 0, 1.85, lane + 0.55, P_CYAN),
                    reading(tr("Supply air", "Zuluft"), THETA_WRG, 1, 1.85, -lane - 0.55, P_ORANGE), reading(tr("Exhaust air", "Fortluft"), THETA_EXHAUST, 1, -1.85, -lane - 0.55, P_ORANGE))
    title = Text(tr("Plate heat exchanger", "Plattenwärmetauscher"), font_size=LABEL_FONT_SIZE + 1, color=P_WHITE).move_to(at(0.0, core + 0.56))
    eta = math_label(rf"\eta_{{\mathrm{{WRG}}}} = {label_number(ETA_WRG * 100)}\,\%", at(0.0, -core - 0.36), size=LABEL_FONT_SIZE + 1, color=P_WHITE, edge="center")
    return {"group": VGroup(walls, casing, plates, diamond, labels, title, eta), "warm": warm, "cool": cool, "labels": labels}


def _exchanger_air(exchanger, rt: float, *, speed: float = 0.35):
    """💨 The two crossing air streams of ``_plate_exchanger`` for ``rt`` seconds: the outdoor air cools down on its way, the extract air warms up."""
    return [flow_animation([(exchanger["warm"], P_RED, P_ORANGE)], waves=6, cycles=speed * rt), flow_animation([(exchanger["cool"], P_CYAN, P_ORANGE)], waves=6, cycles=speed * rt)]
#endregion


#region Trackers
def _ramp(tracker, to: float, *, rate_func=smooth):
    """⏩ Move a tracker to ``to`` — one animation, so it can run beside streams and ripples."""
    start = tracker.get_value()
    return UpdateFromAlphaFunc(tracker, lambda m, a: m.set_value(start + (to - start) * a), rate_func=rate_func)
#endregion


#region Chips
def _back_chip(prefix: str, src: str | None = None):
    """🔗 Back-link chip in the Lüftung blue — names the chapter and quantity a value is taken from."""
    parts = [body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=AIR)]
    if src:
        parts.append(math_label(src, size=LABEL_FONT_SIZE + 1, color=AIR))
    content = VGroup(*parts).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=AIR)
#endregion


#region Wall detail card
CARD_X0, CARD_W = -5.9, 3.6
CARD_SCALE = 8.0
LAYER_TINT = {"plaster": P_WHITE, "masonry": P_WHITE, "insulation": P_WHITE, "render": P_WHITE}


def _wall_strip(d_ins: float, *, x0: float = CARD_X0, y_top: float = 1.75, height: float = 0.7):
    """🧱 The example wall in section from the inner face (left) outward at ``CARD_SCALE`` drawing units per metre: plaster, masonry with its layer lines, the insulation drawn as air pockets in the cut material, render; layer joints are thin lines, no hatching."""
    layers = [(kind, d_ins if d is None else d) for kind, d, _lam in WALL_BUILDUP]
    drawing, x = VGroup(), x0
    for kind, d in layers:
        w = d * CARD_SCALE
        cell = section_material(Rectangle(width=w, height=height, stroke_width=0)).move_to(np.array([x + w / 2, y_top - height / 2, 0.0]))
        drawing.add(cell)
        if kind == "insulation":
            cols, rows = max(2, int(w / 0.16)), 3
            for i in range(cols):
                for j in range(rows):
                    pocket = Ellipse(width=min(0.1, w / cols * 0.62), height=0.1, stroke_width=1.0, stroke_color=P_DEEP_DARK, fill_color=P_DEEP_DARK, fill_opacity=0.55)
                    drawing.add(pocket.move_to(np.array([x + w * (i + 0.5) / cols, y_top - height * (j + 0.5) / rows, 0.0])))
        x += w
    joints = VGroup(*[Line(np.array([jx, y_top, 0.0]), np.array([jx, y_top - height, 0.0]), color=P_DEEP_DARK, stroke_width=1.1, stroke_opacity=0.7)
                      for jx in np.cumsum([d * CARD_SCALE for _k, d in layers])[:-1] + x0])
    return VGroup(drawing, joints), x0, x


def _profile_line(d_ins: float, *, x0: float = CARD_X0, y_lo: float = 0.2, y_hi: float = 0.95):
    """🌡️ Temperature profile through the wall as a polyline under the strip, from the outer air to the room air: kinks at every layer joint, steepest in the insulation."""
    widths = [(d_ins if d is None else d) * CARD_SCALE for _k, d, _l in WALL_BUILDUP]
    cum = x0 + np.cumsum(widths)
    xs = [cum[3] + 0.3, cum[3], cum[2], cum[1], cum[0], x0, x0 - 0.3]
    pts = [np.array([x, y_lo + (T - THETA_I) / D_THETA_EQ * (y_hi - y_lo), 0.0]) for x, T in zip(xs, wall_profile(d_ins))]
    return VMobject(color=P_RED, stroke_width=3).set_points_as_corners(pts), pts


def _heat_arrows(d_ins: float, q: float, *, x0: float = CARD_X0, y_top: float = 1.75, height: float = 0.7):
    """➡️ Three inward arrows across the strip whose weight follows the flux density q — a lower U draws thinner arrows."""
    end = x0 + sum((d_ins if d is None else d) * CARD_SCALE for _k, d, _l in WALL_BUILDUP)
    return VGroup(*[Arrow(np.array([end + 0.45, y_top - height * f, 0.0]), np.array([x0 - 0.45, y_top - height * f, 0.0]), buff=0, color=P_RED,
                          stroke_width=1.2 + 2.6 * q / (U_WALL * D_THETA_EQ), max_tip_length_to_length_ratio=0.1, tip_length=0.14) for f in (0.2, 0.5, 0.8)])
#endregion

#endregion


#region Beat 1 – Transmission through opaque surfaces

class Beat1_TransmissionOpaque(Scene):
    NARRATION = [
        ("intro",
         "After the internal sources comes the opaque envelope. In summer its heat flow reverses: hot surfaces drive heat inwards.",
         "Nach den inneren Quellen kommt nun die opake Hülle. Im Sommer kehrt sich ihr Wärmestrom um: Heiße Oberflächen treiben Wärme nach innen."),
        ("sun",
         "A dark roof shows this: under the midday sun it absorbs radiation, and its outer surface heats up.",
         "Das zeigt ein dunkles Dach: Unter der Mittagssonne absorbiert es Strahlung, und seine Außenfläche heizt sich auf."),
        ("formula",
         r"The heat flow through the opaque envelope, that is the load $\dot{Q}_{\mathrm{T}}$ on the room, is the product of $U$, $A$ and $\Delta\theta_{\mathrm{eq}}$, in watts.",
         r"Der Wärmestrom durch die opake Hülle, also die Last $\dot{Q}_{\mathrm{T}}$ am Raum, ist das Produkt aus $U$, $A$ und $\Delta\theta_{\mathrm{eq}}$, in Watt."),
        ("u",
         r"$U$ is the thermal transmittance in $\mathrm{W/(m^2K)}$. The lower it is, the smaller the heat flow inwards on the design day.",
         r"$U$ ist der Wärmedurchgangskoeffizient in $\mathrm{W/(m^2K)}$. Je niedriger er ist, desto kleiner ist am Auslegungstag der Wärmestrom nach innen."),
        ("a",
         "$A$ is the area of the opaque elements in square metres, here roof and wall together.",
         "$A$ ist die Fläche der opaken Bauteile in Quadratmetern, hier also Dach und Wand zusammen."),
        ("dt",
         r"That leaves the temperature: sunlit walls and roofs are hotter than the air, so we calculate with $\Delta\theta_{\mathrm{eq}}$ instead of $\Delta\theta$.",
         r"Bleibt die Temperatur: Besonnte Wände und Dächer sind heißer als die Luft, darum rechnen wir mit $\Delta\theta_{\mathrm{eq}}$ statt mit $\Delta\theta$."),
    ]
    TOPIC_ENDS = ("sun", "dt")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Opaque components under summer radiation", "Opake Bauteile unter Sommerstrahlung"))
        din = _din_ref(_references.cite(("vdi-2078", "opak")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        h = _house_at_ground(B1_HOUSE_X, B1_GROUND_Y, HOUSE_SCALE_B1)
        ground = _ground(B1_GROUND_Y)
        self.play(FadeIn(ground), Create(h["house"]), FadeIn(h["occupants"]), run_time=1.5)
        inward = _inward_tracks(h)
        inward_guides = flow_guides(inward, P_RED, opacity=0.35)
        self.wait(1.3, frozen_frame=False)
        self.play(Create(inward_guides), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 3.6, during=lambda rt: [flow_animation([(inward, P_ORANGE, P_RED)], waves=3, cycles=max(1.0, 0.6 * rt))])
        self.play(FadeOut(inward_guides), run_time=0.3)

        targets = [
            h["roof_peak"] + (h["roof_l"] - h["roof_peak"]) * 0.2,
            h["roof_peak"] + (h["roof_r"] - h["roof_peak"]) * 0.3,
            h["roof_peak"] + (h["roof_r"] - h["roof_peak"]) * 0.7,
            h["tr"] + (h["br"] - h["tr"]) * 0.35,
            h["tr"] + (h["br"] - h["tr"]) * 0.7,
        ]
        sun_pos = _noon_sun_at(targets, side=1.0)
        sun_group = _build_sun(sun_pos)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sun"))
        self.play(FadeIn(sun_group, scale=0.7), run_time=1.2)

        opaque_right = Line(h["br"], h["tr"], color=P_ORANGE, stroke_width=6)
        opaque_roof_l = Line(h["roof_l"], h["roof_peak"], color=P_ORANGE, stroke_width=6)
        opaque_roof_r = Line(h["roof_r"], h["roof_peak"], color=P_ORANGE, stroke_width=6)
        opaque_borders = VGroup(opaque_right, opaque_roof_l, opaque_roof_r)
        self.play(Create(opaque_borders), run_time=1.0)

        rays, ray_paths = _parallel_rays(sun_pos, targets)
        slope = h["roof_r"] - h["roof_peak"]
        roof_in = float(np.arctan2(-slope[0], slope[1]))
        hot_spots = [(t + np.array([0.0, -0.06, 0.0]), facing) for t, facing in zip(targets, (-PI - roof_in, roof_in, roof_in))] + [(t + LEFT * 0.08, PI) for t in targets[3:]]

        def surface_heat(rt):
            cyc = max(1.0, rt / 1.3)
            return [pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.5)), width=4.0),
                    *[ripples([c], r_max=0.45, rings=2, color=P_RED, facing=f, cycles=cyc) for c, f in hot_spots]]

        roof_t = ValueTracker(THETA_E)
        roof_at = h["roof_peak"] + (h["roof_l"] - h["roof_peak"]) * 0.45
        roof_live = math_readout(lambda: rf"\theta_{{\mathrm{{s}}}} = {label_number(roof_t.get_value())}\,\mathrm{{°C}}", np.array([h["roof_peak"][0] - 1.35, h["roof_peak"][1] + 0.05, 0.0]),
                                 size=LABEL_FONT_SIZE + 1, color=P_RED, edge="right")
        roof_lead = VGroup(Line(np.array([h["roof_peak"][0] - 1.25, h["roof_peak"][1] + 0.1, 0.0]), roof_at + UP * 0.03, color=P_RED, stroke_width=1.4, stroke_opacity=0.65), Dot(roof_at + UP * 0.03, radius=0.035, color=P_RED))
        th_lo, th_hi = 0.0, 70.0
        therm_air = thermometer_glyph(np.array([-5.45, -0.55, 0.0]), height=1.9, color=P_ORANGE, level=(THETA_E - th_lo) / (th_hi - th_lo))
        therm_roof = thermometer_glyph(np.array([-4.15, -0.55, 0.0]), height=1.9, color=P_RED, level=(THETA_E - th_lo) / (th_hi - th_lo))
        therm_cards = VGroup(therm_air["group"], therm_air["column"], therm_roof["group"], therm_roof["column"])
        air_live = math_label(rf"\theta_{{\mathrm{{e}}}} = {label_number(THETA_E)}\,\mathrm{{°C}}", np.array([-5.45, 1.5, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_ORANGE, edge="center")
        roof_card = math_readout(lambda: rf"\theta_{{\mathrm{{s}}}} = {label_number(roof_t.get_value())}\,\mathrm{{°C}}", np.array([-4.15, 1.5, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED, edge="center")
        air_name = Text(tr("air", "Luft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(np.array([-5.45, -0.9, 0.0]))
        roof_name = Text(tr("roof surface", "Dachfläche"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([-4.15, -0.9, 0.0]))
        sol_air = math_label(r"\theta_{\mathrm{s}} = \theta_{\mathrm{e}} + \alpha \cdot I / h_{\mathrm{e}}", np.array([-4.45, 2.3, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_WHITE, edge="center")
        sol_num = math_label(rf"\alpha = {label_number(ABSORPTION, 1)},\; I = {label_number(IRRADIANCE)}\,\mathrm{{W/m^2}},\; h_{{\mathrm{{e}}}} = {label_number(H_EXTERNAL)}\,\mathrm{{W/(m^2K)}}",
                             np.array([-4.45, 1.95, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_PRIMARY, edge="center")

        self.add(h["air"], therm_roof["level"])
        therm_roof["level"].add_updater(lambda m: m.set_value((roof_t.get_value() - th_lo) / (th_hi - th_lo)))
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in rays], lag_ratio=0.15), FadeIn(therm_cards), FadeIn(air_live), FadeIn(air_name), FadeIn(roof_name),
                  FadeIn(sol_air), FadeIn(sol_num), FadeIn(roof_lead), FadeIn(roof_live), FadeIn(roof_card), run_time=1.5)
        self.play(
            opaque_borders.animate.set_color(P_RED),
            h["envelope"].animate.set_fill(P_RED, opacity=0.35),
            h["air"].animate.set_fill(P_RED, opacity=0.12),
            _ramp(roof_t, THETA_ROOF),
            *surface_heat(2.0),
            run_time=2.0,
        )
        hold_for(self, self.NARRATION, "sun", during=surface_heat)

        row, box, items = math_panel([
            ("qt", r"\dot{Q}_{\mathrm{T}}", P_WHITE), (None, "=", P_WHITE),
            ("u", "U", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("a", "A", P_CYAN), (None, r"\cdot", P_WHITE),
            ("dt", r"\Delta\theta_{\mathrm{eq}}", P_BLUE),
            (None, r"\quad\dot{Q}_{\mathrm{T}}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])

        u_token = math_label("U", size=FORMULA_FONT_SIZE, color=P_ORANGE)
        u_token.move_to(h["tl"] + RIGHT * 0.7 + DOWN * 0.55)
        a_token = math_label("A", size=FORMULA_FONT_SIZE, color=P_CYAN)

        area_fill = _opaque_area(h)
        a_token.move_to((h["tl"] + h["bl"]) / 2 + RIGHT * 0.55 + DOWN * 0.5)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        _until(self, 0.9, surface_heat)
        self.play(LaggedStart(*[FadeIn(p) for p in area_fill], lag_ratio=0.12), run_time=0.8)
        self.add(area_fill)
        self.play(
            in_place(stage.transition("cooling.transmission-humidity.formula.borders-to-u", source=opaque_borders, target=u_token)),
            in_place(stage.transition("cooling.transmission-humidity.formula.area-to-a", source=area_fill, target=a_token)),
            run_time=1.4,
        )
        _speak_formula(self, row, box, ((3.3, (0, 1)),), surface_heat)
        _until(self, 4.6, surface_heat)
        self.play(stage.transition("cooling.transmission-humidity.formula.u-into-slot", source=u_token, target=items["u"]), run_time=0.8)
        self.play(FadeIn(row[3]), stage.transition("cooling.transmission-humidity.formula.a-into-slot", source=a_token, target=items["a"]), run_time=0.8)
        _speak_formula(self, row, None, ((6.2, (5, 6)), (7.7, (7,))), surface_heat)
        hold_for(self, self.NARRATION, "formula", during=surface_heat)

        d_ins, theta_d = ValueTracker(D_INSULATION_BASE), ValueTracker(D_THETA_EQ)
        sun_card = VGroup(therm_cards, air_live, roof_card, air_name, roof_name, sol_air, sol_num, roof_lead, roof_live)
        card_title = Text(tr("Outer wall in section", "Außenwand im Schnitt"), font_size=LABEL_FONT_SIZE + 1, color=P_WHITE).move_to(np.array([CARD_X0 + 1.1, 2.3, 0.0]))
        strip = always_redraw(lambda: _wall_strip(d_ins.get_value())[0])
        profile = always_redraw(lambda: _profile_line(d_ins.get_value())[0])
        arrows = always_redraw(lambda: _heat_arrows(d_ins.get_value(), wall_u(d_ins.get_value()) * D_THETA_EQ))
        end_x = lambda: CARD_X0 + sum((d_ins.get_value() if d is None else d) * CARD_SCALE for _k, d, _l in WALL_BUILDUP)
        t_out = math_readout(lambda: rf"{label_number(wall_profile(d_ins.get_value())[0])}\,\mathrm{{°C}}", lambda: np.array([end_x() + 0.18, 0.62, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_RED)
        t_in = math_readout(lambda: rf"{label_number(THETA_I)}\,\mathrm{{°C}}", np.array([CARD_X0 - 0.45, -0.12, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_CYAN)
        u_live = math_readout(lambda: rf"U = {label_number(wall_u(d_ins.get_value()), 2)}\,\mathrm{{W/(m^2K)}}", np.array([CARD_X0 + 1.75, -0.08, 0.0]), size=BODY_FONT_SIZE, color=P_ORANGE, edge="center")
        q_live = math_readout(lambda: rf"q = U \cdot \Delta\theta_{{\mathrm{{eq}}}} = {label_number(wall_u(d_ins.get_value()) * D_THETA_EQ, 1)}\,\mathrm{{W/m^2}}", np.array([CARD_X0 + 1.75, -0.42, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED, edge="center")
        d_live = math_readout(lambda: rf"d_{{\mathrm{{D}}}} = {label_number(d_ins.get_value() * 100, 1)}\,\mathrm{{cm}}", np.array([CARD_X0 + 1.75, -0.8, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_PRIMARY, edge="center")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "u"))
        ring = highlight_param(items, "u", color=P_ORANGE)
        self.play(Create(ring), FadeOut(sun_card), *surface_heat(0.5), run_time=0.5)
        self.add(strip, profile, arrows, t_out, t_in, u_live, q_live, d_live)
        self.play(FadeIn(card_title), *surface_heat(0.7), run_time=0.7)
        _until(self, 4.6, surface_heat)
        self.play(_ramp(d_ins, D_INSULATION_LOW_U), *surface_heat(2.0), run_time=2.0)
        _until(self, 8.8, surface_heat)
        self.play(_ramp(d_ins, D_INSULATION_BASE), *surface_heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "u", during=surface_heat)
        self.play(FadeOut(ring), run_time=0.3)

        scale_a = 3.3 / A_WALL
        rows = ((tr("roof", "Dach"), A_ROOF, 1.75), (tr("wall", "Wand"), A_WALL, 0.85))
        card_a = VGroup(*[Rectangle(width=area * scale_a, height=0.38, color=P_CYAN, stroke_width=1.6, fill_color=P_CYAN, fill_opacity=0.3).move_to(np.array([CARD_X0 + area * scale_a / 2, y, 0.0])) for _n, area, y in rows])
        a_names = VGroup(*[math_label(rf"A_{{\mathrm{{{name}}}}} = {label_number(area)}\,\mathrm{{m^2}}", np.array([CARD_X0, y + 0.42, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_CYAN, edge="left") for name, area, y in rows])
        a_sum = math_label(rf"A = {label_number(A_ROOF + A_WALL)}\,\mathrm{{m^2}}", np.array([CARD_X0, 0.15, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        ua_live = VGroup(math_label(rf"\sum U \cdot A = {label_number(U_ROOF, 2)} \cdot {label_number(A_ROOF)} + {label_number(U_WALL, 2)} \cdot {label_number(A_WALL)}", np.array([CARD_X0, -0.32, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="left"),
                         math_label(rf"= {label_number(UA_OPAQUE)}\,\mathrm{{W/K}}", np.array([CARD_X0, -0.75, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_YELLOW, edge="left"))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a"))
        area_mark = _opaque_area(h)
        card_u = VGroup(strip, profile, arrows, t_out, t_in, u_live, q_live, d_live, card_title)
        ring = highlight_param(items, "a", color=P_CYAN)
        self.play(FadeOut(card_u), Create(ring), run_time=0.5)
        self.play(FadeIn(card_a, lag_ratio=0.3), FadeIn(a_names), FadeIn(area_mark), run_time=0.8)
        _until(self, 3.9, surface_heat)
        self.play(FadeIn(a_sum), FadeIn(ua_live), *surface_heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "a", during=surface_heat)
        self.play(FadeOut(ring), FadeOut(area_mark), run_time=0.3)

        axis_x, y_lo, y_hi = CARD_X0 + 1.2, -0.55, 2.0
        t_to_y = lambda theta: y_lo + (theta - 24.0) / (40.0 - 24.0) * (y_hi - y_lo)
        axis = Line(np.array([axis_x, y_lo, 0.0]), np.array([axis_x, y_hi, 0.0]), color=P_WHITE, stroke_width=2)
        marks = VGroup(*[VGroup(Line(np.array([axis_x - 0.1, t_to_y(th), 0.0]), np.array([axis_x + 0.1, t_to_y(th), 0.0]), color=P_WHITE, stroke_width=2),
                                math_label(rf"{label_number(th)}\,\mathrm{{°C}}", np.array([axis_x - 0.2, t_to_y(th) - 0.05, 0.0]), size=LABEL_FONT_SIZE - 1, color=color, edge="right"))
                         for th, color in ((THETA_I, P_CYAN), (THETA_E, P_ORANGE), (THETA_EQ, P_RED))])
        eq_t = ValueTracker(THETA_E)
        marker = always_redraw(lambda: Dot(np.array([axis_x, t_to_y(eq_t.get_value()), 0.0]), radius=0.09, color=P_RED))
        eq_live = math_readout(lambda: rf"\theta_{{\mathrm{{eq}}}} = {label_number(eq_t.get_value())}\,\mathrm{{°C}}", lambda: np.array([axis_x + 0.3, t_to_y(eq_t.get_value()) - 0.05, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED)
        br_air = dim_arrow(np.array([axis_x - 1.35, t_to_y(THETA_I), 0.0]), np.array([axis_x - 1.35, t_to_y(THETA_E), 0.0]), color=P_ORANGE)
        br_eq = dim_arrow(np.array([axis_x - 1.35 - 0.55, t_to_y(THETA_I), 0.0]), np.array([axis_x - 1.35 - 0.55, t_to_y(THETA_EQ), 0.0]), color=P_RED)
        lbl_air = math_label(rf"\Delta\theta = {label_number(D_THETA)}\,\mathrm{{K}}", np.array([axis_x + 0.3, t_to_y(THETA_I) + 0.45, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_ORANGE, edge="left")
        lbl_eq = math_label(rf"\Delta\theta_{{\mathrm{{eq}}}} = {label_number(D_THETA_EQ)}\,\mathrm{{K}}", np.array([axis_x + 0.3, t_to_y(THETA_EQ) + 0.5, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED, edge="left")
        qt_live = math_label(rf"\dot{{Q}}_{{\mathrm{{T}}}} = {label_number(UA_OPAQUE)}\,\mathrm{{W/K}} \cdot {label_number(D_THETA_EQ)}\,\mathrm{{K}} = {label_number(W_OPAQUE)}\,\mathrm{{W}}",
                             np.array([CARD_X0 + 1.75, -0.8, 0.0]), size=LABEL_FONT_SIZE + 1, color=OPAQUE, edge="center")

        eq_note = VGroup(*[Text(line, font_size=LABEL_FONT_SIZE - 1, color=P_RED) for line in (tr("damped, mean of", "gedämpft, Mittel"), tr("roof and wall", "über Dach und Wand"))]).arrange(DOWN, buff=0.08, aligned_edge=LEFT)
        eq_note.move_to(np.array([axis_x + 0.3 + eq_note.width / 2, t_to_y(THETA_EQ) - 0.52, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dt"))
        ring = highlight_param(items, "dt", color=P_BLUE)
        self.play(FadeOut(VGroup(card_a, a_names, a_sum, ua_live)), Create(ring), run_time=0.4)
        self.add(marker, eq_live)
        self.play(FadeIn(axis), FadeIn(marks), run_time=0.4)
        self.play(FadeIn(br_air), FadeIn(lbl_air), *surface_heat(0.8), run_time=0.8)
        self.play(_ramp(eq_t, THETA_EQ), FadeIn(br_eq), *surface_heat(2.0), run_time=2.0)
        self.play(FadeIn(eq_note), *surface_heat(0.8), run_time=0.8)
        _until(self, 4.9, surface_heat)
        self.play(FadeIn(lbl_eq), *surface_heat(1.3), run_time=1.3)
        self.play(FadeIn(qt_live), *surface_heat(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "dt", during=surface_heat)
        self.play(FadeOut(ring), run_time=0.3)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Psychrometric chart
CHART_O = np.array([0.0, -0.68, 0.0])
CHART_W, CHART_H = 2.6, 2.45
CHART_X, CHART_T = (8.0, 18.0), (18.0, 34.0)


def _psy(x: float, theta: float) -> np.ndarray:
    """📍 Chart position of the air state ``x`` in g/kg and ``theta`` in °C."""
    return CHART_O + np.array([(x - CHART_X[0]) / (CHART_X[1] - CHART_X[0]) * CHART_W, (theta - CHART_T[0]) / (CHART_T[1] - CHART_T[0]) * CHART_H, 0.0])


def _psychrometric():
    """📈 Compact psychrometric chart: humidity ratio x to the right, temperature up, the saturation curve and its ticks."""
    thetas = np.linspace(CHART_T[0], 23.0, 40)
    curve_pts = [_psy(humidity_ratio(t, 1.0), t) for t in thetas if humidity_ratio(t, 1.0) <= CHART_X[1]]
    curve = VMobject(color=P_BLUE, stroke_width=2.6).set_points_as_corners(curve_pts)
    x_axis = Line(CHART_O, CHART_O + RIGHT * CHART_W, color=P_WHITE, stroke_width=2)
    y_axis = Line(CHART_O, CHART_O + UP * CHART_H, color=P_WHITE, stroke_width=2)
    ticks = VGroup()
    for x in (8, 12, 16):
        p = _psy(x, CHART_T[0])
        ticks.add(Line(p, p + DOWN * 0.08, color=P_WHITE, stroke_width=2), math_label(label_number(x), p + DOWN * 0.27, size=LABEL_FONT_SIZE - 3, color=P_PRIMARY))
    for th in (20, 26, 32):
        p = _psy(CHART_X[0], th)
        ticks.add(Line(p, p + LEFT * 0.08, color=P_WHITE, stroke_width=2), math_label(label_number(th), p + LEFT * 0.27, size=LABEL_FONT_SIZE - 3, color=P_PRIMARY))
    x_title = math_label(r"x\;\mathrm{in\;g/kg}", CHART_O + np.array([CHART_W / 2, -0.52, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_PRIMARY)
    y_title = math_label(r"\theta\;\mathrm{in\;°C}", CHART_O + np.array([0.0, CHART_H + 0.28, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_PRIMARY, edge="left")
    sat_tag = math_label(r"\varphi = 1", _psy(18.0, 23.0) + np.array([0.1, 0.12, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_BLUE, edge="left")
    return VGroup(x_axis, y_axis, ticks, x_title, y_title, curve, sat_tag)

#endregion


#region Beat 3 – Lüftungslast im Sommer (bridge to the Lüftung video)

class Beat3_LueftungslastImSommer(Scene):
    """🌬️ Bridge beat: a short reminder of the summer air load from the Lüftung video (chapter 3: 450 W sensible +
    810 W latent) stacked next to the opaque transmission load, then η_WRG (chapter 5) and the window strategies (chapter 4).

    https://de.wikipedia.org/wiki/Kühllast
    """

    NARRATION = [
        ("intro",
         r"About $680\,\mathrm{W}$ come through the opaque envelope here, that is $68\,\mathrm{W/K}$ times $10\,\mathrm{K}$. But in summer the air brings heat too, as a second load.",
         r"Durch die opake Hülle kommen hier rund $680\,\mathrm{W}$, nämlich $68\,\mathrm{W/K}$ mal $10\,\mathrm{K}$. Im Sommer bringt aber auch die Luft Wärme mit, als zweite Last."),
        ("sens",
         r"From the ventilation video: $220\,\mathrm{m^3/h}$ times $0.34\,\mathrm{Wh/(m^3K)}$ times $\Delta\theta=6\,\mathrm{K}$ between outdoor and room air is about $450\,\mathrm{W}$ of sensible heat.",
         r"Aus dem Lüftungsvideo: $220\,\mathrm{m^3/h}$ mal $0{,}34\,\mathrm{Wh/(m^3K)}$ mal $\Delta\theta=6\,\mathrm{K}$ zwischen Außen- und Raumluft sind rund $450\,\mathrm{W}$ sensible Wärme."),
        ("lat",
         r"The outdoor air is also humid. This adds about $810\,\mathrm{W}$ of latent load $\dot{Q}_{\mathrm{V,lat}}$.",
         r"Außerdem ist die Außenluft feucht. Das bringt rund $810\,\mathrm{W}$ latente Last $\dot{Q}_{\mathrm{V,lat}}$ dazu."),
        ("sum",
         r"Both parts give the ventilation load $\dot{Q}_{\mathrm{V}}$ of about $1260\,\mathrm{W}$, almost twice as much as $\dot{Q}_{\mathrm{T}}$ with $680\,\mathrm{W}$. Together this is $1940\,\mathrm{W}$.",
         r"Beide Anteile ergeben die Lüftungslast $\dot{Q}_{\mathrm{V}}$ mit rund $1260\,\mathrm{W}$, fast doppelt so viel wie $\dot{Q}_{\mathrm{T}}$ mit $680\,\mathrm{W}$. Zusammen sind es $1940\,\mathrm{W}$."),
        ("close",
         r"A plate heat exchanger lowers only the sensible part: at $26\,\mathrm{°C}$ the extract air is warmer than the dew point, nothing condenses.",
         r"Ein Plattenwärmetauscher mindert nur den sensiblen Teil: Mit $26\,\mathrm{°C}$ ist die Abluft wärmer als der Taupunkt, nichts kondensiert."),
        ("windows",
         "We know window, cross and night ventilation from the ventilation video.",
         "Die Fensterlüftung, die Querlüftung und die Nachtlüftung kennen wir aus dem Lüftungsvideo."),
    ]
    TOPIC_ENDS = ("sum", "close")

    def construct(self):
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Air as the second load", "Die Luft als zweite Last"))
        din = _din_ref(_references.cite(("vdi-2078", "aussenluft")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        scale, reach = HOUSE_SCALE_B3, 1.2
        h = _house_at_ground(B3_HOUSE_X, B3_GROUND_Y, scale, sunlit="left")
        ground = _ground(B3_GROUND_Y, x1=-0.95)
        tracks = _summer_tracks(h, scale, reach)
        guides = VGroup(flow_guides(tracks["hot"], P_RED, opacity=0.3), flow_guides(tracks["cool"], P_CYAN, opacity=0.3))
        drops = droplets(np.array([h["bl"][0] - 0.5, h["windows"][1]["center"][1] + 0.3, 0.0]), n=5, spread=(0.4, 0.05), seed=11)

        roof_spots = [h["roof_peak"] + (h["roof_l"] - h["roof_peak"]) * f for f in (0.5, 0.8)]
        sun_pos = _noon_sun_at(roof_spots, side=-1.0)
        sun = _build_sun(sun_pos)
        rays, ray_paths = _parallel_rays(sun_pos, roof_spots)
        s = h["roof_l"] - h["roof_peak"]
        roof_in = float(np.arctan2(s[0], -s[1]))
        warm = [(p + np.array([0.0, -0.06, 0.0]), roof_in) for p in roof_spots]

        def roof_heat(rt):
            return [pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.5)), width=4.0),
                    *[ripples([c], r_max=0.4, rings=2, color=P_RED, facing=f, cycles=max(1.0, rt / 1.3)) for c, f in warm]]

        def air(rt):
            return _summer_air(tracks, rt)

        t_op, t_s, t_l = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        bars = (t_op, t_s, t_l)
        bar_x, bar_y0, bar_w, unit = 4.0, -1.1, 0.8, 2.85 / (W_OPAQUE + W_SENS + W_LAT)
        label_x = bar_x + bar_w / 2 + 0.16

        def seg(k):
            lo = bar_y0 + sum(t.get_value() for t in bars[:k]) * unit
            return lo, lo + bars[k].get_value() * unit

        def stack():
            out = VGroup()
            for k, color in enumerate((OPAQUE, SENS, LATENT)):
                lo, hi = seg(k)
                if hi - lo > 0.004:
                    out.add(Rectangle(width=bar_w, height=hi - lo, color=color, stroke_width=1.4, fill_color=color, fill_opacity=0.8).move_to(np.array([bar_x, (lo + hi) / 2, 0.0])))
            return out

        def mid(k, dy=0.0):
            return lambda: np.array([label_x, (seg(k)[0] + seg(k)[1]) / 2 + dy, 0.0])

        bar = always_redraw(stack)
        read_op = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{T}}}} \approx {label_number(round(t_op.get_value(), -1))}\,\mathrm{{W}}", mid(0, 0.16), size=LABEL_FONT_SIZE + 1, color=OPAQUE)
        sub_op = math_label(rf"{label_number(UA_OPAQUE)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}} \cdot {label_number(D_THETA_EQ)}\,\mathrm{{K}}",
                            np.array([label_x, bar_y0 + W_OPAQUE * unit / 2 - 0.28, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_WHITE, edge="left")
        read_s = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{V,sens}}}} \approx {label_number(round(t_s.get_value(), -1))}\,\mathrm{{W}}", mid(1, 0.12), size=LABEL_FONT_SIZE + 1, color=SENS)
        read_l = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{V,lat}}}} \approx {label_number(round(t_l.get_value(), -1))}\,\mathrm{{W}}", mid(2), size=LABEL_FONT_SIZE + 1, color=LATENT)

        chart = _psychrometric()
        pt_r, pt_e, pt_s = _psy(X_I, THETA_I), _psy(X_E, THETA_E), _psy(X_E, THETA_I)
        dot_r = Dot(pt_r, radius=0.08, color=P_CYAN)
        dot_e = Dot(pt_e, radius=0.08, color=P_RED)
        tag_r = _tag(tr("Room", "Raum"), P_CYAN, (pt_r[0] - 0.05, pt_r[1] - 0.4), [pt_r])
        tag_r_above = _tag(tr("Room", "Raum"), P_CYAN, (pt_r[0] - 0.05, pt_r[1] + 0.34), [pt_r])
        tag_e = _tag(tr("Outdoor", "Außen"), P_RED, (pt_e[0] - 0.55, pt_e[1] + 0.3), [pt_e])
        arrow_sens = Arrow(pt_e + DOWN * 0.1, pt_s + UP * 0.05, buff=0, color=SENS, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        arrow_lat = Arrow(pt_s + LEFT * 0.08, pt_r + RIGHT * 0.1, buff=0, color=LATENT, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        lbl_sens = math_label(rf"\Delta\theta = {label_number(D_THETA)}\,\mathrm{{K}}", (pt_e + pt_s) / 2 + np.array([0.12, 0.0, 0.0]), size=LABEL_FONT_SIZE - 1, color=SENS, edge="left")
        lbl_lat = math_label(rf"\Delta x = {label_number(D_X, 1)}\,\mathrm{{g/kg}}", (pt_s + pt_r) / 2 + np.array([-0.3, 0.3, 0.0]), size=LABEL_FONT_SIZE - 1, color=LATENT, edge="center")
        chart_live = VGroup(chart, dot_r, dot_e, tag_r, tag_e, arrow_sens, arrow_lat, lbl_sens, lbl_lat)
        dew = Dot(_psy(X_E, THETA_DEW), radius=0.08, color=P_BLUE)
        dew_tag = _tag(tr("dew point", "Taupunkt"), P_BLUE, (0.85, _psy(X_E, THETA_DEW)[1] + 0.4), [_psy(X_E, THETA_DEW)])
        dew_val = math_label(rf"\tau = {label_number(THETA_DEW, 1)}\,\mathrm{{°C}}", np.array([0.85, _psy(X_E, THETA_DEW)[1] + 0.01, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_BLUE, edge="center")
        extract_line = DashedLine(pt_r + RIGHT * 0.12, pt_s, color=P_CYAN, stroke_width=2, dash_length=0.07)
        wrg_to = _psy(X_E, THETA_WRG)
        arrow_wrg = Arrow(pt_e + DOWN * 0.1, wrg_to, buff=0, color=P_ORANGE, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        wrg_val = math_label(rf"{label_number(THETA_WRG, 1)}\,\mathrm{{°C}}", wrg_to + np.array([0.15, 0.0, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_ORANGE, edge="left")

        chip_y = 2.55

        #region envelope load and sun
        self.play(FadeIn(ground), Create(h["house"]), FadeIn(h["occupants"]), FadeIn(sun, scale=0.7), run_time=1.4)
        self.add(h["air"], bar)
        self.play(
            LaggedStart(*[Create(r, rate_func=linear) for r in rays], lag_ratio=0.2),
            h["envelope"].animate.set_fill(P_RED, opacity=0.35), h["air"].animate.set_fill(P_RED, opacity=0.12),
            _ramp(t_op, 0.4 * W_OPAQUE, rate_func=rush_into), *roof_heat(1.5), run_time=1.5,
        )
        self.add(read_op)
        self.play(_ramp(t_op, W_OPAQUE, rate_func=rush_from), *roof_heat(0.7), run_time=0.7)
        opaque_sum = VGroup(*[math_label(src, np.array([-0.45, y, 0.0]), size=BODY_FONT_SIZE, color=color, edge="left") for src, y, color in (
            (r"\dot{Q}_{\mathrm{T}} = \sum U \cdot A \cdot \Delta\theta_{\mathrm{eq}}", 1.35, P_WHITE),
            (rf"= {label_number(UA_OPAQUE)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{K}}}} \cdot {label_number(D_THETA_EQ)}\,\mathrm{{K}}", 0.6, P_WHITE),
            (rf"\approx {label_number(W_OPAQUE)}\,\mathrm{{W}}", -0.1, OPAQUE))])
        for line, beside in zip(opaque_sum, ([], [FadeIn(sub_op)], [])):
            self.play(FadeIn(line), *beside, *roof_heat(1.0), run_time=1.0)
        hold_for(self, N, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.5 + 0.7 + 3.0, during=roof_heat)
        #endregion

        #region sensible load — reminder from the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "sens"))
        chip_now = _back_chip(tr("← Ventilation · Chapter 3:", "← Lüftung · Kapitel 3:"), r"\dot{Q}_{\mathrm{V,sens}}")
        chip_now.move_to(np.array([6.7 - chip_now.width / 2, chip_y, 0.0]))
        open_sashes = [window_opening(w, fraction=0.7) for w in h["windows"]]
        self.play(FadeOut(opaque_sum), *roof_heat(0.4), run_time=0.4)
        self.play(*[FadeOut(w["sash"]) for w in h["windows"]], *[FadeIn(o) for o in open_sashes], Create(guides), FadeIn(drops), FadeIn(chip_now), FadeIn(chart),
                  *roof_heat(0.9), run_time=0.9)
        for w in h["windows"]:
            w["sash"].set_opacity(0)
        self.play(FadeIn(dot_r), FadeIn(dot_e), FadeIn(tag_r), FadeIn(tag_e), *air(0.9), run_time=0.9)
        _until(self, 6.9, air)
        self.play(Create(arrow_sens), FadeIn(lbl_sens), *air(1.2), run_time=1.2)
        _until(self, 10.7, air)
        self.play(_ramp(t_s, 0.4 * W_SENS, rate_func=rush_into), *air(0.9), run_time=0.9)
        self.add(read_s)
        self.play(_ramp(t_s, W_SENS, rate_func=rush_from), *air(1.1), run_time=1.1)
        hold_for(self, N, "sens", during=air)
        #endregion

        #region latent load — reminder from the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "lat"))
        new_chip = _back_chip(tr("← Ventilation · Chapter 3:", "← Lüftung · Kapitel 3:"), r"\dot{Q}_{\mathrm{V,lat}}")
        new_chip.move_to(np.array([6.7 - new_chip.width / 2, chip_y, 0.0]))
        self.play(FadeOut(chip_now), *air(0.3), run_time=0.3)
        self.play(FadeIn(new_chip), *air(0.3), run_time=0.3)
        chip_now = new_chip
        _until(self, 1.4, air)
        self.play(Create(arrow_lat), FadeIn(lbl_lat), _ramp(t_l, 0.4 * W_LAT, rate_func=rush_into), *air(0.9), run_time=0.9)
        self.add(read_l)
        self.play(_ramp(t_l, W_LAT, rate_func=rush_from), *air(1.1), run_time=1.1)
        hold_for(self, N, "lat", during=air)
        #endregion

        #region ventilation load next to the opaque load
        caption = swap_caption(self, caption, subtitle_text(N, "sum"))
        sum_row, sum_box, sum_items = math_panel([
            ("l", r"\dot{Q}_{\mathrm{V}}", P_WHITE), (None, "=", P_WHITE),
            ("s", r"\dot{Q}_{\mathrm{V,sens}}", SENS), (None, "+", P_WHITE), ("lat", r"\dot{Q}_{\mathrm{V,lat}}", LATENT),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])
        lo_s, hi_l = seg(1)[0], seg(2)[1]
        brace = dim_arrow(np.array([bar_x - bar_w / 2 - 0.25, lo_s, 0.0]), np.array([bar_x - bar_w / 2 - 0.25, hi_l, 0.0]), color=P_WHITE)
        mid_y = (lo_s + hi_l) / 2
        ql = math_label(rf"\dot{{Q}}_{{\mathrm{{V}}}} \approx {label_number(W_SENS + W_LAT)}\,\mathrm{{W}}", np.array([bar_x - bar_w / 2 - 0.4, mid_y + 0.35, 0.0]), size=BODY_FONT_SIZE, color=P_WHITE, edge="right")
        ratio = math_label(rf"\dot{{Q}}_{{\mathrm{{V}}}} / \dot{{Q}}_{{\mathrm{{T}}}} \approx {label_number((W_SENS + W_LAT) / W_OPAQUE, 1)}", np.array([bar_x - bar_w / 2 - 0.4, mid_y - 0.05, 0.0]),
                           size=LABEL_FONT_SIZE + 1, color=P_WHITE, edge="right")
        total = math_label(rf"\dot{{Q}}_{{\mathrm{{T}}}} + \dot{{Q}}_{{\mathrm{{V}}}} \approx {label_number(W_OPAQUE + W_SENS + W_LAT)}\,\mathrm{{W}}", np.array([bar_x - bar_w / 2 - 0.4, mid_y - 0.5, 0.0]),
                           size=BODY_FONT_SIZE, color=P_YELLOW, edge="right")
        new_chip = _back_chip(tr("← Ventilation · Chapter 3:", "← Lüftung · Kapitel 3:"), r"\dot{Q}_{\mathrm{V,sens}} + \dot{Q}_{\mathrm{V,lat}}")
        new_chip.move_to(np.array([6.7 - new_chip.width / 2, chip_y, 0.0]))
        self.play(FadeOut(chip_now), FadeOut(chart_live), *air(0.4), run_time=0.4)
        _speak_formula(self, sum_row, sum_box, ((0.4, (2, 3, 4)), (2.6, (0, 1)), (3.4, (5,))), air)
        self.play(FadeIn(new_chip), Create(brace), FadeIn(ql), *air(1.2), run_time=1.2)
        chip_now = new_chip
        _until(self, 5.8, air)
        self.play(FadeIn(ratio), *air(1.2), run_time=1.2)
        _until(self, 10.2, air)
        self.play(FadeIn(total), *air(1.2), run_time=1.2)
        hold_for(self, N, "sum", during=air)
        #endregion

        #region recovery and window strategies
        caption = swap_caption(self, caption, subtitle_text(N, "close"))
        chip_wrg = _back_chip(tr("← Ventilation · Chapter 5:", "← Lüftung · Kapitel 5:"), r"\eta_{\mathrm{WRG}}")
        chip_win = _back_chip(tr("← Ventilation · Chapter 4", "← Lüftung · Kapitel 4"))
        paths = VGroup(*[window_chip(body_text(name, font_size=BODY_FONT_SIZE, color=AIR), color=AIR) for name in (tr("Window ventilation", "Fensterlüftung"), tr("Cross ventilation", "Querlüftung"), tr("Night ventilation", "Nachtlüftung"))])
        widest, tallest = max(p[0].width for p in paths), max(p[0].height for p in paths)
        for i, p in enumerate(paths):
            p[0].stretch_to_fit_width(widest).stretch_to_fit_height(tallest)
            p.move_to(np.array([2.6, 0.95 - i * (tallest + 0.35), 0.0]))
            p[1].move_to(p[0].get_center())
        chip_wrg.move_to(np.array([6.7 - chip_wrg.width / 2, chip_y, 0.0]))
        chip_win.move_to(np.array([2.6, 1.95, 0.0]))
        exchanger = _plate_exchanger()
        exchange = lambda rt: _exchanger_air(exchanger, rt)
        house_view = VGroup(h["house"], h["air"], h["occupants"], ground, sun, rays, *open_sashes, guides, drops)
        chart_wrg = VGroup(chart, dot_r, dot_e, tag_r_above, tag_e)
        self.play(FadeOut(brace), FadeOut(ql), FadeOut(ratio), FadeOut(total), FadeOut(chip_now), FadeOut(house_view), run_time=0.5)
        self.play(FadeIn(chart_wrg), FadeIn(chip_wrg), FadeIn(exchanger["group"]), run_time=0.6)
        _until(self, 2.0, exchange)
        self.play(_ramp(t_s, W_SENS_WRG), Create(arrow_wrg), FadeIn(wrg_val), *exchange(2.0), run_time=2.0)
        self.play(Create(extract_line), Flash(pt_r, color=P_CYAN, line_length=0.12, flash_radius=0.16), *exchange(0.8), run_time=0.8)
        _until(self, 5.2, exchange)
        self.play(FadeIn(dew), FadeIn(dew_tag), FadeIn(dew_val), *exchange(1.2), run_time=1.2)
        hold_for(self, N, "close", during=exchange)
        caption = swap_caption(self, caption, subtitle_text(N, "windows"))
        spent = [bar, read_op, sub_op, read_s, read_l]
        for m in spent:
            m.clear_updaters()
        self.play(*[FadeOut(m) for m in (*spent, chart_wrg, extract_line, arrow_wrg, wrg_val, dew, dew_tag, dew_val, chip_wrg, sum_row, sum_box, exchanger["group"])], run_time=0.4)
        self.play(FadeIn(house_view), FadeIn(paths[0]), run_time=0.8)
        for second, mob in ((1.3, paths[1]), (2.3, paths[2]), (3.4, chip_win)):
            _until(self, second, air)
            self.play(FadeIn(mob), *air(0.9), run_time=0.9)
        hold_for(self, N, "windows", during=air)
        #endregion

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion
