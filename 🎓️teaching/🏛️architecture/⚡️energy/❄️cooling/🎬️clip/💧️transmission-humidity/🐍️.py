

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
math_panel = _manim_module.math_panel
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
ABSORPTION, IRRADIANCE, H_EXTERNAL = 0.9, 800.0, 25.0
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

HOUSE_SCALE_B1, HOUSE_SCALE_B3 = 1.05, 1.1
B1_GROUND_Y = -1.45
B1_HOUSE_X = 0.55
B3_HOUSE_X = -3.3
#endregion


#region Shared visual motifs

def _build_house(center=ORIGIN, scale: float = 1.0):
    """🏠 The Physical Fundamentals section house, keyed for the opaque-envelope beats.

    ``envelope`` is a separate wall and roof heat overlay; ``air`` tints the interior.
    """
    h = detail_house_windows(house_section(np.array(center, dtype=float) + UP * 0.05, scale))
    t = 0.1
    air = Polygon(
        h["bottom_left"] + RIGHT * t + UP * 0.02, h["bottom_right"] + LEFT * t + UP * 0.02,
        h["top_right"] + LEFT * t + DOWN * 0.06, h["roof_peak"] + DOWN * 0.16, h["top_left"] + RIGHT * t + DOWN * 0.06,
        stroke_width=0, fill_color=P_RED, fill_opacity=0.0,
    )
    air.set_z_index(-1)
    envelope = VGroup(h["walls"][0], h["wall_right"], h["roof"][0]).copy().set_fill(P_RED, opacity=0)
    h["group"].add(envelope)
    return {
        "house": h["group"], "air": air, "windows": h["windows"],
        "envelope": envelope, "material": h["material"], "roof": h["roof"][0],
        "bl": h["bottom_left"], "br": h["bottom_right"], "tl": h["top_left"], "tr": h["top_right"],
        "roof_peak": h["roof_peak"], "center": h["center"], "section": h,
        "occupants": furnish_house(h, occupants=HOUSE_OCCUPANTS_SUMMER)["group"],
    }


def _house_at_ground(x: float, ground_y: float, scale: float):
    """🏠 ``_build_house`` standing on ``ground_y``: the floor slab's underside sits on the ground line."""
    probe = house_section(ORIGIN, scale)
    lift = float(probe["center"][1] - probe["floor"].get_bottom()[1])
    return _build_house(np.array([x, ground_y + lift - 0.05, 0.0]), scale)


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
    """🧭 Summer air tracks of the two openings — hot outdoor air in above, cooled room air out below, moisture in."""
    lo, up = h["windows"]
    return {"hot": [_through(up, scale, reach, inward=True)], "cool": [_through(lo, scale, reach, inward=False)],
            "wet": [_through(up, scale, reach, inward=True, dy=0.1)]}


def _summer_air(tracks, rt: float, *, speed: float = 0.6):
    """💨 Summer streams for ``rt`` seconds — the openings of Lüftung Kapitel 1 with the direction reversed."""
    return [flow_animation([(tracks["hot"], P_RED, P_ORANGE)], waves=3, cycles=speed * rt),
            flow_animation([(tracks["cool"], P_CYAN, P_BLUE)], waves=3, cycles=speed * rt),
            flow_animation([(tracks["wet"], LATENT)], waves=4, radius=0.05, cycles=speed * rt, streak=False)]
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
         "Next we look at the opaque envelope. In summer the heat flow reverses: hot surfaces drive heat inward.",
         "Als Nächstes die opake Hülle. Im Sommer kehrt sich der Wärmestrom um: heiße Oberflächen treiben Wärme nach innen."),
        ("sun",
         "A dark roof under midday sun absorbs solar radiation and heats the outer surface.",
         "Ein dunkles Dach absorbiert unter der Mittagssonne Strahlung und heizt die Außenfläche auf."),
        ("formula",
         r"The heat flow $\Phi$ through the opaque envelope, as a load on the room $\dot{Q}_{\mathrm{T}}$, is $U\cdot A\cdot\Delta\theta_{\mathrm{eq}}$, in $\mathrm{W}$.",
         r"Der Wärmestrom $\Phi$ durch die opake Hülle, als Last am Raum $\dot{Q}_{\mathrm{T}}$, ist $U\cdot A\cdot\Delta\theta_{\mathrm{eq}}$ — in $\mathrm{W}$."),
        ("u",
         r"$U$ is the thermal transmittance in $\mathrm{W/(m^2K)}$. On the design day a lower $U$ cuts the inward heat flow.",
         r"$U$ ist der Wärmedurchgangskoeffizient in $\mathrm{W/(m^2K)}$. Am Auslegungstag senkt ein niedrigeres $U$ den Wärmestrom nach innen."),
        ("a",
         r"$A$ is the opaque surface area in $\mathrm{m^2}$.",
         r"$A$ ist die opake Bauteilfläche in $\mathrm{m^2}$."),
        ("dt",
         r"Sunlit walls and roofs run hotter than the air — we use $\Delta\theta_{\mathrm{eq}}$ instead of $\Delta\theta$.",
         r"Besonnte Wände und Dächer sind heißer als die Luft — wir rechnen mit $\Delta\theta_{\mathrm{eq}}$ statt $\Delta\theta$."),
    ]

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
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.5)

        sun_pos = RIGHT * 5.0 + UP * 1.55
        sun_group = _build_sun(sun_pos)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sun"))
        self.play(FadeIn(sun_group, scale=0.7), run_time=1.2)

        opaque_left = Line(h["bl"], h["tl"], color=P_ORANGE, stroke_width=6)
        opaque_right = Line(h["br"], h["tr"], color=P_ORANGE, stroke_width=6)
        opaque_roof_l = Line(h["tl"], h["roof_peak"], color=P_ORANGE, stroke_width=6)
        opaque_roof_r = Line(h["tr"], h["roof_peak"], color=P_ORANGE, stroke_width=6)
        opaque_borders = VGroup(opaque_left, opaque_right, opaque_roof_l, opaque_roof_r)
        self.play(Create(opaque_borders), run_time=1.0)

        targets = [
            h["roof_peak"] + (h["tr"] - h["roof_peak"]) * 0.3,
            h["roof_peak"] + (h["tr"] - h["roof_peak"]) * 0.7,
            h["tr"] + (h["br"] - h["tr"]) * 0.3,
            h["tr"] + (h["br"] - h["tr"]) * 0.65,
        ]
        rays, ray_paths = _parallel_rays(sun_pos, targets)
        slope = h["tr"] - h["roof_peak"]
        roof_in = float(np.arctan2(-slope[0], slope[1]))
        hot_spots = [(t + np.array([0.0, -0.06, 0.0]), roof_in) for t in targets[:2]] + [(t + LEFT * 0.08, PI) for t in targets[2:]]

        def surface_heat(rt):
            cyc = max(1.0, rt / 1.3)
            return [pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.5)), width=4.0),
                    *[ripples([c], r_max=0.45, rings=2, color=P_RED, facing=f, cycles=cyc) for c, f in hot_spots]]

        roof_t = ValueTracker(THETA_E)
        roof_at = h["roof_peak"] + (h["tr"] - h["roof_peak"]) * 0.12
        roof_live = math_readout(lambda: rf"\theta_{{\mathrm{{s}}}} = {label_number(roof_t.get_value())}\,\mathrm{{°C}}", np.array([h["roof_peak"][0] - 1.35, h["roof_peak"][1] + 0.05, 0.0]),
                                 size=LABEL_FONT_SIZE + 1, color=P_RED, edge="right")
        roof_lead = VGroup(Line(np.array([h["roof_peak"][0] - 1.25, h["roof_peak"][1] + 0.1, 0.0]), roof_at + UP * 0.03, color=P_RED, stroke_width=1.4, stroke_opacity=0.65), Dot(roof_at + UP * 0.03, radius=0.035, color=P_RED))
        th_lo, th_hi = 24.0, 64.0
        therm_air = thermometer_glyph(np.array([-5.45, -0.95, 0.0]), height=2.1, color=P_ORANGE, level=(THETA_E - th_lo) / (th_hi - th_lo))
        therm_roof = thermometer_glyph(np.array([-4.15, -0.95, 0.0]), height=2.1, color=P_RED, level=(THETA_E - th_lo) / (th_hi - th_lo))
        therm_cards = VGroup(therm_air["group"], therm_air["column"], therm_roof["group"], therm_roof["column"])
        air_live = math_label(rf"\theta_{{\mathrm{{e}}}} = {label_number(THETA_E)}\,\mathrm{{°C}}", np.array([-5.45, 1.4, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_ORANGE, edge="center")
        roof_card = math_readout(lambda: rf"\theta_{{\mathrm{{s}}}} = {label_number(roof_t.get_value())}\,\mathrm{{°C}}", np.array([-4.15, 1.4, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED, edge="center")
        air_name = Text(tr("air", "Luft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(np.array([-5.45, -1.3, 0.0]))
        roof_name = Text(tr("roof surface", "Dachfläche"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([-4.15, -1.3, 0.0]))
        sol_air = math_label(r"\theta_{\mathrm{s}} = \theta_{\mathrm{e}} + \alpha \cdot I / h_{\mathrm{e}}", np.array([-4.45, 2.3, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_WHITE, edge="center")
        sol_num = math_label(rf"\alpha = {label_number(ABSORPTION, 1)},\; I = {label_number(IRRADIANCE)}\,\mathrm{{W/m^2}},\; h_{{\mathrm{{e}}}} = {label_number(H_EXTERNAL)}\,\mathrm{{W/(m^2K)}}",
                             np.array([-4.45, 1.88, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_PRIMARY, edge="center")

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

        area_band = 0.18
        area_fill = VGroup(
            Polygon(h["bl"], h["tl"], h["tl"] + RIGHT * area_band, h["bl"] + RIGHT * area_band, fill_color=P_CYAN, fill_opacity=0.3, stroke_width=0),
            Polygon(h["br"], h["tr"], h["tr"] + LEFT * area_band, h["br"] + LEFT * area_band, fill_color=P_CYAN, fill_opacity=0.3, stroke_width=0),
            Polygon(h["tl"], h["roof_peak"], h["roof_peak"] + DOWN * area_band, h["tl"] + DOWN * area_band, fill_color=P_CYAN, fill_opacity=0.3, stroke_width=0),
            Polygon(h["tr"], h["roof_peak"], h["roof_peak"] + DOWN * area_band, h["tr"] + DOWN * area_band, fill_color=P_CYAN, fill_opacity=0.3, stroke_width=0),
        )
        a_token.move_to((h["tl"] + h["bl"]) / 2 + RIGHT * 0.55 + DOWN * 0.5)
        rest = VGroup(*[m for m in row.submobjects if m is not items["u"] and m is not items["a"]])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.play(LaggedStart(*[FadeIn(p) for p in area_fill], lag_ratio=0.12), run_time=0.8)
        self.play(
            stage.transition("cooling.transmission-humidity.formula.borders-to-u", source=opaque_borders, target=u_token),
            stage.transition("cooling.transmission-humidity.formula.area-to-a", source=area_fill, target=a_token),
            run_time=1.4,
        )
        self.play(Create(box), FadeIn(rest), run_time=0.6)
        self.play(
            stage.transition("cooling.transmission-humidity.formula.u-into-slot", source=u_token, target=items["u"]),
            stage.transition("cooling.transmission-humidity.formula.a-into-slot", source=a_token, target=items["a"]),
            run_time=1.2,
        )
        hold_for(self, self.NARRATION, "formula", during=surface_heat)

        d_ins, theta_d = ValueTracker(D_INSULATION_BASE), ValueTracker(D_THETA_EQ)
        sun_card = VGroup(therm_cards, air_live, roof_card, air_name, roof_name, sol_air, sol_num)
        card_title = Text(tr("Outer wall in section", "Außenwand im Schnitt"), font_size=LABEL_FONT_SIZE + 1, color=P_WHITE).move_to(np.array([CARD_X0 + 1.1, 2.3, 0.0]))
        strip = always_redraw(lambda: _wall_strip(d_ins.get_value())[0])
        profile = always_redraw(lambda: _profile_line(d_ins.get_value())[0])
        arrows = always_redraw(lambda: _heat_arrows(d_ins.get_value(), wall_u(d_ins.get_value()) * D_THETA_EQ))
        end_x = lambda: CARD_X0 + sum((d_ins.get_value() if d is None else d) * CARD_SCALE for _k, d, _l in WALL_BUILDUP)
        t_out = math_readout(lambda: rf"{label_number(wall_profile(d_ins.get_value())[0])}\,\mathrm{{°C}}", lambda: np.array([end_x() + 0.18, 0.62, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_RED)
        t_in = math_readout(lambda: rf"{label_number(THETA_I)}\,\mathrm{{°C}}", np.array([CARD_X0 - 0.45, -0.05, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_CYAN)
        u_live = math_readout(lambda: rf"U = {label_number(wall_u(d_ins.get_value()), 2)}\,\mathrm{{W/(m^2K)}}", np.array([CARD_X0 + 1.75, -0.15, 0.0]), size=BODY_FONT_SIZE, color=P_ORANGE, edge="center")
        q_live = math_readout(lambda: rf"q = U \cdot \Delta\theta_{{\mathrm{{eq}}}} = {label_number(wall_u(d_ins.get_value()) * D_THETA_EQ, 1)}\,\mathrm{{W/m^2}}", np.array([CARD_X0 + 1.75, -0.62, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_RED, edge="center")
        d_live = math_readout(lambda: rf"d_{{\mathrm{{D}}}} = {label_number(d_ins.get_value() * 100, 1)}\,\mathrm{{cm}}", np.array([CARD_X0 + 1.75, -1.05, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_PRIMARY, edge="center")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "u"))
        ring = highlight_param(items, "u", color=P_ORANGE)
        self.play(Create(ring), FadeOut(sun_card), *surface_heat(0.5), run_time=0.5)
        self.add(strip, profile, arrows, t_out, t_in, u_live, q_live, d_live)
        self.play(FadeIn(card_title), *surface_heat(0.7), run_time=0.7)
        self.play(_ramp(d_ins, D_INSULATION_LOW_U), *surface_heat(2.6), run_time=2.6)
        hold_for(self, self.NARRATION, "u", used=1.2 + 2.6, during=surface_heat)
        self.play(FadeOut(ring), run_time=0.3)

        scale_a = 3.3 / A_WALL
        rows = ((tr("roof", "Dach"), A_ROOF, 1.55), (tr("wall", "Wand"), A_WALL, 0.55))
        card_a = VGroup(*[Rectangle(width=area * scale_a, height=0.38, color=P_CYAN, stroke_width=1.6, fill_color=P_CYAN, fill_opacity=0.3).move_to(np.array([CARD_X0 + area * scale_a / 2, y, 0.0])) for _n, area, y in rows])
        a_names = VGroup(*[math_label(rf"A_{{\mathrm{{{name}}}}} = {label_number(area)}\,\mathrm{{m^2}}", np.array([CARD_X0, y + 0.42, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_CYAN, edge="left") for name, area, y in rows])
        a_sum = math_label(rf"A = {label_number(A_ROOF + A_WALL)}\,\mathrm{{m^2}}", np.array([CARD_X0, -0.2, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        ua_live = VGroup(math_label(rf"\sum U \cdot A = {label_number(U_ROOF, 2)} \cdot {label_number(A_ROOF)} + {label_number(U_WALL, 2)} \cdot {label_number(A_WALL)}", np.array([CARD_X0, -0.7, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="left"),
                         math_label(rf"= {label_number(UA_OPAQUE)}\,\mathrm{{W/K}}", np.array([CARD_X0, -1.08, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_YELLOW, edge="left"))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a"))
        card_u = VGroup(strip, profile, arrows, t_out, t_in, u_live, q_live, d_live, card_title)
        ring = highlight_param(items, "a", color=P_CYAN)
        self.play(FadeOut(card_u), Create(ring), run_time=0.5)
        self.play(FadeIn(card_a, lag_ratio=0.3), FadeIn(a_names), run_time=0.8)
        self.play(FadeIn(a_sum), FadeIn(ua_live), *surface_heat(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "a", used=0.5 + 0.8 + 0.8, during=surface_heat)
        self.play(FadeOut(ring), run_time=0.3)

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
                             np.array([CARD_X0 + 1.75, -0.95, 0.0]), size=LABEL_FONT_SIZE + 1, color=OPAQUE, edge="center")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dt"))
        ring = highlight_param(items, "dt", color=P_BLUE)
        self.add(marker, eq_live)
        self.play(FadeOut(VGroup(card_a, a_names, a_sum, ua_live)), Create(ring), FadeIn(axis), FadeIn(marks), run_time=0.8)
        self.play(FadeIn(br_air), FadeIn(lbl_air), *surface_heat(0.8), run_time=0.8)
        self.play(_ramp(eq_t, THETA_EQ), FadeIn(br_eq), FadeIn(lbl_eq), *surface_heat(2.0), run_time=2.0)
        self.play(FadeIn(qt_live), *surface_heat(0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "dt", used=0.8 + 0.8 + 2.0 + 0.6, during=surface_heat)
        self.play(FadeOut(ring), run_time=0.3)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Psychrometric chart
CHART_O = np.array([0.0, -0.9, 0.0])
CHART_W, CHART_H = 2.6, 2.6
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
         r"Opaque envelope: $68\,\mathrm{W/K}\cdot 10\,\mathrm{K}\approx 680\,\mathrm{W}$. Summer airflow adds another load, covered in the ventilation video.",
         r"Die opake Hülle liefert hier rund $680\,\mathrm{W}$ ($68\,\mathrm{W/K}\cdot 10\,\mathrm{K}$). Im Sommer kommt die Luft als zweite Last hinzu."),
        ("sens",
         r"From ventilation: $220\,\mathrm{m^3/h}\cdot 0.34\,\mathrm{Wh/(m^3K)}\cdot\Delta\theta$ with $\Delta\theta=6\,\mathrm{K}$ between outdoor and room air adds about $450\,\mathrm{W}$ of sensible heat.",
         r"Aus dem Lüftungsvideo: $220\,\mathrm{m^3/h}\cdot 0{,}34\,\mathrm{Wh/(m^3K)}\cdot\Delta\theta$ mit $\Delta\theta=6\,\mathrm{K}$ zwischen Außen- und Raumluft — rund $450\,\mathrm{W}$ sensible Wärme."),
        ("lat",
         r"The moisture of the outdoor air adds about $810\,\mathrm{W}$ of latent load $\dot{Q}_{\mathrm{V,lat}}$.",
         r"Die Feuchte der Außenluft bringt rund $810\,\mathrm{W}$ latente Last $\dot{Q}_{\mathrm{V,lat}}$ dazu."),
        ("sum",
         r"Sensible and latent part add up to the ventilation load $\dot{Q}_{\mathrm{V}}\approx 1260\,\mathrm{W}$, almost twice $\dot{Q}_{\mathrm{T}}=680\,\mathrm{W}$. Together $1940\,\mathrm{W}$.",
         r"Sensibler und latenter Anteil ergeben die Lüftungslast $\dot{Q}_{\mathrm{V}}\approx 1260\,\mathrm{W}$ — fast doppelt so viel wie $\dot{Q}_{\mathrm{T}}=680\,\mathrm{W}$. Zusammen $1940\,\mathrm{W}$."),
        ("close",
         r"A plate heat exchanger recovers mainly sensible heat — at the dew point, condensation exchanges latent heat too.",
         r"Ein Plattenwärmetauscher holt vor allem sensible Wärme zurück — am Taupunkt tauscht Kondensation auch latent."),
        ("windows",
         "Window, cross and night ventilation follow in chapter 4.",
         "Fenster-, Quer- und Nachtlüftung folgen in Kapitel 4."),
    ]

    def construct(self):
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Air as the second load", "Die Luft als zweite Last"))
        din = _din_ref(_references.cite(("vdi-2078", "aussenluft")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        scale, reach = HOUSE_SCALE_B3, 1.2
        h = _house_at_ground(B3_HOUSE_X, -1.45, scale)
        ground = _ground(-1.45, x1=-0.95)
        sun_pos = np.array([-6.2, 1.75, 0.0])
        sun = _build_sun(sun_pos)
        tracks = _summer_tracks(h, scale, reach)
        guides = VGroup(flow_guides(tracks["hot"], P_RED, opacity=0.3), flow_guides(tracks["cool"], P_CYAN, opacity=0.3))
        drops = droplets(np.array([h["bl"][0] - 0.5, h["windows"][1]["center"][1] + 0.3, 0.0]), n=5, spread=(0.4, 0.05), seed=11)

        roof_spots = [h["roof_peak"] + (h["tl"] - h["roof_peak"]) * f for f in (0.35, 0.7)]
        rays, ray_paths = _parallel_rays(sun_pos, roof_spots)
        s = h["tl"] - h["roof_peak"]
        roof_in = float(np.arctan2(s[0], -s[1]))
        warm = [(p + np.array([0.0, -0.06, 0.0]), roof_in) for p in roof_spots]

        def roof_heat(rt):
            return [pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.5)), width=4.0),
                    *[ripples([c], r_max=0.4, rings=2, color=P_RED, facing=f, cycles=max(1.0, rt / 1.3)) for c, f in warm]]

        def air(rt):
            return _summer_air(tracks, rt)

        t_op, t_s, t_l = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        bars = (t_op, t_s, t_l)
        bar_x, bar_y0, bar_w, unit = 4.0, -1.25, 0.8, 2.85 / (W_OPAQUE + W_SENS + W_LAT)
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
        tag_r = _tag(tr("Room", "Raum"), P_CYAN, (pt_r[0] - 0.05, pt_r[1] - 0.5), [pt_r])
        tag_e = _tag(tr("Outdoor", "Außen"), P_RED, (pt_e[0] - 0.55, pt_e[1] + 0.3), [pt_e])
        arrow_sens = Arrow(pt_e + DOWN * 0.1, pt_s + UP * 0.05, buff=0, color=SENS, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        arrow_lat = Arrow(pt_s + LEFT * 0.08, pt_r + RIGHT * 0.1, buff=0, color=LATENT, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        lbl_sens = math_label(rf"\Delta\theta = {label_number(D_THETA)}\,\mathrm{{K}}", (pt_e + pt_s) / 2 + np.array([0.12, 0.0, 0.0]), size=LABEL_FONT_SIZE - 1, color=SENS, edge="left")
        lbl_lat = math_label(rf"\Delta x = {label_number(D_X, 1)}\,\mathrm{{g/kg}}", (pt_s + pt_r) / 2 + np.array([-0.3, 0.3, 0.0]), size=LABEL_FONT_SIZE - 1, color=LATENT, edge="center")
        chart_live = VGroup(chart, dot_r, dot_e, tag_r, tag_e, arrow_sens, arrow_lat, lbl_sens, lbl_lat)
        dew = Dot(_psy(X_E, THETA_DEW), radius=0.08, color=P_BLUE)
        dew_tag = _tag(tr("dew point", "Taupunkt"), P_BLUE, (0.85, _psy(X_E, THETA_DEW)[1] + 0.14), [_psy(X_E, THETA_DEW)])
        dew_val = math_label(rf"\tau = {label_number(THETA_DEW, 1)}\,\mathrm{{°C}}", np.array([0.85, _psy(X_E, THETA_DEW)[1] - 0.22, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_BLUE, edge="center")
        wrg_to = _psy(X_E, THETA_WRG)
        arrow_wrg = Arrow(pt_e + DOWN * 0.1, wrg_to, buff=0, color=P_ORANGE, stroke_width=4, max_tip_length_to_length_ratio=0.2, tip_length=0.14)
        wrg_val = math_label(rf"{label_number(THETA_WRG, 1)}\,\mathrm{{°C}}", wrg_to + np.array([0.15, 0.0, 0.0]), size=LABEL_FONT_SIZE - 1, color=P_ORANGE, edge="left")

        chip_y = 2.3

        #region envelope load and sun
        self.play(FadeIn(ground), Create(h["house"]), FadeIn(h["occupants"]), FadeIn(sun, scale=0.7), run_time=1.4)
        self.add(h["air"], bar)
        self.play(
            LaggedStart(*[Create(r, rate_func=linear) for r in rays], lag_ratio=0.2),
            h["envelope"].animate.set_fill(P_RED, opacity=0.35), h["air"].animate.set_fill(P_RED, opacity=0.12),
            _ramp(t_op, 0.4 * W_OPAQUE, rate_func=rush_into), *roof_heat(2.2), run_time=2.2,
        )
        self.add(read_op)
        self.play(_ramp(t_op, W_OPAQUE, rate_func=rush_from), *roof_heat(1.0), run_time=1.0)
        self.play(FadeIn(sub_op), *roof_heat(0.4), run_time=0.4)
        hold_for(self, N, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 2.2 + 1.0 + 0.4, during=roof_heat)
        #endregion

        #region sensible load — reminder from the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "sens"))
        chip_now = _back_chip(tr("← Ventilation · Chapter 3:", "← Lüftung · Kapitel 3:"), r"\dot{Q}_{\mathrm{V,sens}}")
        chip_now.move_to(np.array([6.7 - chip_now.width / 2, chip_y, 0.0]))
        open_sashes = [window_opening(w, fraction=0.7) for w in h["windows"]]
        self.play(*[FadeOut(w["sash"]) for w in h["windows"]], *[FadeIn(o) for o in open_sashes], Create(guides), FadeIn(drops), FadeIn(chip_now), FadeIn(chart),
                  *roof_heat(0.9), run_time=0.9)
        self.play(FadeIn(dot_r), FadeIn(dot_e), FadeIn(tag_r), FadeIn(tag_e), _ramp(t_s, 0.4 * W_SENS, rate_func=rush_into), *air(0.9), run_time=0.9)
        self.add(read_s)
        self.play(Create(arrow_sens), FadeIn(lbl_sens), _ramp(t_s, W_SENS, rate_func=rush_from), *air(1.1), run_time=1.1)
        hold_for(self, N, "sens", used=0.9 + 0.9 + 1.1, during=air)
        #endregion

        #region latent load — reminder from the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "lat"))
        new_chip = _back_chip(tr("← Ventilation · Chapter 3:", "← Lüftung · Kapitel 3:"), r"\dot{Q}_{\mathrm{V,lat}}")
        new_chip.move_to(np.array([6.7 - new_chip.width / 2, chip_y, 0.0]))
        self.play(FadeOut(chip_now), FadeIn(new_chip), *air(0.6), run_time=0.6)
        chip_now = new_chip
        self.play(Create(arrow_lat), FadeIn(lbl_lat), _ramp(t_l, 0.4 * W_LAT, rate_func=rush_into), *air(0.9), run_time=0.9)
        self.add(read_l)
        self.play(_ramp(t_l, W_LAT, rate_func=rush_from), *air(1.1), run_time=1.1)
        hold_for(self, N, "lat", used=0.6 + 0.9 + 1.1, during=air)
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
        self.play(FadeIn(sum_row), Create(sum_box), FadeOut(chip_now), FadeIn(new_chip), FadeOut(chart_live), *air(0.8), run_time=0.8)
        chip_now = new_chip
        self.play(Create(brace), FadeIn(ql), FadeIn(ratio), FadeIn(total), *air(1.0), run_time=1.0)
        hold_for(self, N, "sum", used=0.8 + 1.0, during=air)
        #endregion

        #region recovery and window strategies
        caption = swap_caption(self, caption, subtitle_text(N, "close"))
        chip_wrg = _back_chip(tr("← Ventilation · Chapter 5:", "← Lüftung · Kapitel 5:"), r"\eta_{\mathrm{WRG}}")
        chip_win = _back_chip(tr("← Ventilation · Chapter 4: Windows · Cross · Night", "← Lüftung · Kapitel 4: Fenster · Quer · Nacht"))
        chip_wrg.move_to(np.array([6.7 - chip_wrg.width / 2, chip_y, 0.0]))
        chip_win.move_to(np.array([6.7 - chip_win.width / 2, chip_y, 0.0]))
        self.play(FadeOut(brace), FadeOut(ql), FadeOut(ratio), FadeOut(total), FadeOut(chip_now), FadeIn(VGroup(chart, dot_r, dot_e, tag_r, tag_e)), FadeIn(chip_wrg), *air(0.6), run_time=0.6)
        self.play(_ramp(t_s, W_SENS_WRG), Create(arrow_wrg), FadeIn(wrg_val), FadeIn(dew), FadeIn(dew_tag), FadeIn(dew_val), *air(2.0), run_time=2.0)
        hold_for(self, N, "close", used=0.6 + 2.0, during=air)
        caption = swap_caption(self, caption, subtitle_text(N, "windows"))
        self.play(FadeOut(chip_wrg), FadeIn(chip_win), *air(0.5), run_time=0.5)
        hold_for(self, N, "windows", used=0.5, during=air)
        #endregion

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion
