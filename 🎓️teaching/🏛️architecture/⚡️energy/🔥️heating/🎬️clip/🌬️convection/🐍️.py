"""🔥 Heating — Lüftung im Winter (bridge to the Lüftung video).

Ventilation is explained once, season-neutral, in ``tutorial/energy/demand/2_ventilation``. This module plugs the
winter into it with one short reminder: the airflow V · n (Lüftung Kapitel 2), c_Luft and Δθ = 20 K (Kapitel 3) give
the ventilation load Q̇_V = V · n · c_Luft · Δθ ≈ 1500 W, which stands next to the transmission load Q̇_T ≈ 2300 W of the transmission clip; a heat
exchanger (Kapitel 5) leaves Q̇_V · (1 − η_WRG) ≈ 300 W. Every shown quantity counts up from 0 and every result is
read from the drawn bar.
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
P_DEEP_DARK = _manim_module.P_DEEP_DARK
PASTEL_WHITE = _manim_module.PASTEL_WHITE
PASTEL_CYAN = _manim_module.PASTEL_CYAN
PASTEL_ORANGE = _manim_module.PASTEL_ORANGE
PASTEL_YELLOW = _manim_module.PASTEL_YELLOW
PASTEL_RED = _manim_module.PASTEL_RED
PASTEL_BLUE = _manim_module.PASTEL_BLUE
PASTEL_GREEN = _manim_module.PASTEL_GREEN
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
label_number = _manim_module.label_number
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
ripples = _manim_module.ripples
house_ground = _manim_module.house_ground
house_air = _manim_module.house_air
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
load_vo_timing = _manim_module.load_vo_timing
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
house_section = _manim_module.house_section
furnish_house = _manim_module.furnish_house
room_metre = _manim_module.room_metre
emphasize_casement = _manim_module.emphasize_casement
window_opening = _manim_module.window_opening
slide_animation = _manim_module.slide_animation
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent topic title — written once on Beat1.
TITLE_DE = "Lüftung im Winter"


#region Beat helpers
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Same size, colour, opacity and corner as ``_din_ref`` in ``1_introduction/scene_1.py`` and
    ``2_conduction/scene_2.py`` so every module footnotes its norm identically. The winter ventilation loss is the
    chain of DIN EN 12831-1 (Q̇_V = V · n · c_Luft · Δθ).
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Moving air
def _streams(streams, rt: float, *, speed: float = 0.8, waves: int = 3, radius: float = 0.065):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, radius=radius, cycles=speed * rt)


def _open_window(window, *, run_time: float = 1.0, close: bool = False, tilt: bool = False):
    """🚪 Swing the sash of a house window open (or back to ``close``, or into its ``tilt``): every part of the sash interpolates from the pose it has to the pose it gets, so the casement visibly turns.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html
    """
    sash = window["sash"]
    goal = window_opening(window, fraction=0.0 if close else 1.0, tilt=tilt)
    start = sash.copy()
    sash.align_data(goal)
    start.align_data(goal)
    return UpdateFromAlphaFunc(sash, lambda m, alpha: [part.interpolate(a, b, alpha) for part, a, b in zip(m.get_family(), start.get_family(), goal.get_family())],
                               run_time=run_time)


def _window_loop(window, floor: float, ceiling: float, house, reach: float, dy: float):
    """🪁 Single-sided winter ventilation of one storey through its open window: cold outside air enters low, sinks to the floor, warms, rises and leaves high, all within ``reach`` of the left wall so the furnished right side of the room stays clear.

    https://www.detail.de/de_en/fenster
    """
    metre = room_metre(house["storey_height"])
    sill, lintel, x_in = window["sill"], window["lintel"], float(house["x_l"])
    x_out, span, run = x_in - float(house["wall"]), lintel - sill, 1.7 * metre * 2.0 * reach
    points = [(x_out - 0.48, sill + 0.14 * span), (x_out - 0.1, sill + 0.1 * span), (x_in + 0.3, sill + 0.05 * span),
              (x_in + 0.65, floor + 0.2), (x_in + 0.55 * run, floor + 0.07), (x_in + run, floor + 0.4),
              (x_in + 0.95 * run, (floor + ceiling) / 2), (x_in + 0.65 * run, ceiling - 0.2), (x_in + 0.35, ceiling - 0.2),
              (x_in + 0.2, lintel - 0.1 * span), (x_out - 0.1, lintel - 0.14 * span), (x_out - 0.48, lintel + 0.12 * span)]
    return smooth_path([np.array([x, y + dy, 0.0]) for x, y in points])
def _envelope_lanes(house, *, inside: float = 0.32, outside: float = 0.5):
    """🧱 Straight heat-loss lanes through the right wall (one per storey), both roof slopes and the floor slab: warm room air inside, cold outside.

    https://www.detail.de/de_en/baukonstruktion
    """
    x_r, floor = float(house["bottom_right"][0]), float(house["y_f"])
    lanes = [Line([x_r - float(house["wall"]) - inside, y, 0], [x_r + outside, y, 0])
             for y in (floor + 0.72 * house["storey_height"], float(house["level_1"].get_top()[1]) + 0.72 * house["storey_height"])]
    for eave in (house["eave_left"], house["eave_right"]):
        along = house["roof_peak"] - eave
        normal = np.array([-along[1], along[0], 0.0]) / np.linalg.norm(along)
        normal = normal if normal[1] > 0 else -normal
        foot = eave + 0.46 * along
        lanes.append(Line(foot - normal * (inside + 0.1), foot + normal * outside))
    return lanes


def _arrow_guides(lanes, color: str):
    """➡️ Faint arrow under every heat-loss lane so the direction reads even between two particles."""
    return VGroup(*[Arrow(l.get_start(), l.get_end(), buff=0, color=color, stroke_width=3.2, tip_length=0.15, max_tip_length_to_length_ratio=0.4,
                          max_stroke_width_to_length_ratio=100).set_opacity(0.55) for l in lanes])
#endregion


#region Running example
# 🧮 One house, one set of numbers. V, n and V̇ come from the Lüftung video (Kapitel 2), c_Luft and Δθ from Kapitel 3,
# η_WRG from Kapitel 5; Q̇_T is the transmission load of the conduction clip. All values come from the shared running example.
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
C_LUFT = _example.C_LUFT_WH_M3_K
V_NET, N_RATE, D_THETA = _example.V_NET_M3, _example.N_AIR_PER_H, _example.D_THETA_WINTER_K
V_DOT = _example.V_DOT_M3_H
Q_V_W = _example.PHI_V_W
Q_T_W = _example.PHI_T_W
ETA_WRG = _example.ETA_WRG
VENT_BLUE = semio_color("secondary")
UNIT_C = r"\frac{\mathrm{Wh}}{\mathrm{m^{3}\,K}}"
UNIT_V_DOT = r"\frac{\mathrm{m^{3}}}{\mathrm{h}}"
#endregion


#region Layout
# 📐 The house stands left, its ground ends above the formula panel; cards, bars and the exchanger share the free band on the right.
HOUSE_AT, HOUSE_SCALE = (-3.9, 0.23, 0.0), 1.02
PANEL_SIZE, PANEL_EDGE = 26, 1.86
CARD_X, CARD_Y, CARD_W, CARD_H, CARD_GAP = -0.02, 1.25, 2.4, 1.85, 0.15
#endregion


#region Back-link chip
def _backlink(origin: str, src: str | None = None, *, color: str = VENT_BLUE):
    """🔗 Chip that names where a reused value comes from — a Lüftung chapter or the transmission clip; a typeset quantity is optional."""
    parts = VGroup(body_text(f"← {origin}" + (":" if src else ""), font_size=LABEL_FONT_SIZE, color=color))
    if src:
        parts.add(math_label(src, size=LABEL_FONT_SIZE + 1, color=color))
    parts.arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(parts, color=color)


def _outlook_card(source: str, chapter: str, line: str, *, color: str = VENT_BLUE, width: float = 3.3):
    """➡️ Card that points forward to one chapter of the Lüftung video: every card has the same width and the same three rows."""
    rows = VGroup(body_text(source, font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY), body_text(chapter, font_size=BODY_FONT_SIZE, color=PASTEL_WHITE),
                  body_text(line, font_size=LABEL_FONT_SIZE, color=color)).arrange(DOWN, buff=0.12, aligned_edge=LEFT)
    frame = Rectangle(width=width, height=rows.height + 0.36, color=color, stroke_width=_theme_module.CHROME_BORDER, fill_color=P_DEEP_DARK, fill_opacity=0.82)
    rows.move_to(frame.get_center()).align_to(frame.get_left() + RIGHT * 0.2, LEFT)
    return VGroup(frame, rows)
#endregion


#region Bar segments
def _segment(x: float, bottom, height, color: str, *, width: float = 1.3, opacity: float = 0.78):
    """📊 Bar segment redrawn every frame from ``bottom()`` and ``height()`` so it grows and shrinks with its tracker."""
    def build():
        h = max(0.004, float(height()))
        return Rectangle(width=width, height=h, color=color, fill_color=color, fill_opacity=opacity,
                         stroke_width=1.2).move_to([x, float(bottom()) + h / 2, 0.0])
    return always_redraw(build)
#endregion


#region Heat exchanger
EXCHANGER_C = np.array([5.0, 0.62, 0.0])
EXCHANGER_W, EXCHANGER_H = 1.55, 1.35


def _exchanger(theta_i: float, theta_e: float):
    """♻️ Counterflow plate exchanger in section: warm exhaust air runs from the room (left) to the outside (right) above the plate, as through the right wall of the house, cold outside air runs back below it, and the plate hands the heat down — ``warm`` and ``cold`` are the two air paths, ``heat`` the points where heat crosses.

    https://www.detail.de/de_en/lueftung
    """
    x, y = EXCHANGER_C[0], EXCHANGER_C[1]
    half_w, half_h = EXCHANGER_W / 2, EXCHANGER_H / 2
    casing = Rectangle(width=EXCHANGER_W, height=EXCHANGER_H, color=PASTEL_WHITE, stroke_width=2.4, fill_color=P_DEEP_DARK, fill_opacity=0.9).move_to(EXCHANGER_C)
    plates = VGroup(*[Line([x - half_w + 0.08, y + dy, 0], [x + half_w - 0.08, y + dy, 0], color=PASTEL_GREEN, stroke_width=w)
                      for dy, w in ((half_h * 0.5, 1.2), (0.0, 3.0), (-half_h * 0.5, 1.2))])
    lanes_warm = [Line([x - half_w - 0.5, y + dy, 0], [x + half_w + 0.5, y + dy, 0]) for dy in (0.75 * half_h, 0.25 * half_h)]
    lanes_cold = [Line([x + half_w + 0.5, y - dy, 0], [x - half_w - 0.5, y - dy, 0]) for dy in (0.25 * half_h, 0.75 * half_h)]
    heat = [np.array([x + dx, y - 0.02, 0.0]) for dx in (-0.4, 0.0, 0.4)]
    names = VGroup(body_text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to([x + half_w + 0.38, y + half_h + 0.28, 0]),
                   body_text(tr("room", "Raum"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to([x - half_w - 0.42, y + half_h + 0.28, 0]))
    title = body_text(tr("Heat recovery", "Wärmerückgewinnung"), font_size=LABEL_FONT_SIZE, color=PASTEL_GREEN).move_to([x, y + half_h + 0.66, 0])
    return {"group": VGroup(casing, plates, names, title), "warm": lanes_warm, "cold": lanes_cold, "heat": heat,
            "intake_at": np.array([x + half_w + 0.12, y - half_h - 0.3, 0.0]), "supply_at": np.array([x - half_w - 0.62, y - half_h - 0.3, 0.0]),
            "theta_i": theta_i, "theta_e": theta_e}


def _house_unit(house):
    """🌀 Ventilation unit with heat recovery on the upper right wall: exhaust duct above, intake duct below, both through the wall, and one pair of ducts down to the ground floor; ``warm`` and ``cold`` are the air paths, those of the ground floor begin and end at the duct opening so that they never meet the heat-loss arrow below it.

    https://www.detail.de/de_en/lueftung
    """
    storey, duct, lane = float(house["storey_height"]), 0.075, 0.09
    inner, outer = float(house["x_r"]), float(house["bottom_right"][0])
    x, y = inner - 0.27, float(house["level_1"].get_top()[1]) + 0.4 * storey
    low = float(house["level_1"].get_bottom()[1]) - 0.1
    half_w, half_h, out = 0.19, 0.19, outer + 0.24
    pipe = lambda x0, x1, y0, y1: Rectangle(width=x1 - x0, height=y1 - y0, color=PASTEL_WHITE, stroke_width=1.3, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0.0])
    ducts = VGroup(*[pipe(x + half_w, out, y + dy - duct / 2, y + dy + duct / 2) for dy in (lane, -lane)],
                   *[pipe(x + dx - duct / 2, x + dx + duct / 2, low, y - half_h) for dx in (-lane, lane)])
    casing = Rectangle(width=2 * half_w, height=2 * half_h, color=PASTEL_GREEN, stroke_width=2.2, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to([x, y, 0.0])
    cross = VGroup(*[Line([x - half_w, y - s * half_h, 0.0], [x + half_w, y + s * half_h, 0.0], color=PASTEL_GREEN, stroke_width=1.4) for s in (1, -1)])
    track = lambda *points: VMobject().set_points_as_corners([np.array([px, py, 0.0]) for px, py in points])
    end = out + 0.3
    warm = [track((x - 0.62, y + lane), (end, y + lane)), track((x - lane, low), (x - lane, y + lane), (end, y + lane))]
    cold = [track((end, y - lane), (x - 0.62, y - lane)), track((end, y - lane), (x + lane, y - lane), (x + lane, low))]
    return {"group": VGroup(ducts, casing, cross), "warm": warm, "cold": cold, "center": np.array([x, y, 0.0])}


def _supply_temperature(eta: float) -> float:
    """🌡️ Temperature of the supply air behind the exchanger, ``θ_e + η · (θ_i − θ_e)``."""
    return _example.THETA_E_WINTER_C + eta * D_THETA
#endregion


#region Beat1 – Ventilation in winter
class Beat1_LueftungImWinter(Scene):
    """🌬️ Q̇_V = V · n · c_Luft · Δθ ≈ 1500 W next to Q̇_T ≈ 2300 W, then ·(1 − η_WRG) ≈ 300 W."""

    NARRATION = [
        ("intro",
         "But the envelope is only one of two paths on which the house loses heat in winter. The other is the air that ventilation exchanges.",
         "Die Hülle ist nur einer von zwei Wegen, auf denen das Haus im Winter Wärme verliert. Der zweite ist die Luft, die wir beim Lüften tauschen."),
        ("formula",
         r"This ventilation heat flow is a load at the room too. It grows with the volume $V$, the air change $n$, the heat capacity and $\Delta\theta$.",
         r"Auch dieser Lüftungswärmestrom ist eine Last am Raum. Er wächst mit dem Volumen $V$, dem Luftwechsel $n$, der Wärmekapazität und $\Delta\theta$."),
        ("recap",
         r"We know the values: a volume flow of $220\,\mathrm{m^{3}/h}$, $c_{\mathrm{Luft}} = 0.34\,\mathrm{Wh/(m^{3}K)}$ and in winter $20\,\mathrm{K}$. Together they give about $1500\,\mathrm{W}$.",
         r"Die Werte kennen wir schon: ein Volumenstrom von $220\,\mathrm{m^{3}/h}$, dazu $c_{\mathrm{Luft}} = 0{,}34\,\mathrm{Wh/(m^{3}K)}$ und im Winter $20\,\mathrm{K}$. Das ergibt rund $1500\,\mathrm{W}$."),
        ("bars",
         r"About $2300\,\mathrm{W}$ leave through the envelope as transmission load. The $1500\,\mathrm{W}$ of ventilation come on top, together that is $3800\,\mathrm{W}$.",
         r"Durch die Hülle gehen rund $2300\,\mathrm{W}$ als Transmissionslast hinaus. Darauf kommen die $1500\,\mathrm{W}$ der Lüftung, zusammen sind das $3800\,\mathrm{W}$."),
        ("wrg",
         r"If we close the windows and ventilate with a heat recovery of $\eta_{\mathrm{WRG}} = 0.8$, only $300\,\mathrm{W}$ of the $1500\,\mathrm{W}$ remain.",
         r"Schließen wir die Fenster und lüften mit einer Wärmerückgewinnung von $\eta_{\mathrm{WRG}} = 0{,}8$, bleiben von den $1500\,\mathrm{W}$ nur noch $300\,\mathrm{W}$ übrig."),
        ("link",
         "How burst ventilation and a tilted window differ, and how the systems compare, is shown in the ventilation video.",
         "Wie sich Stoßlüftung und Kipplüftung unterscheiden und wie die Anlagen im Vergleich stehen, zeigt das Lüftungsvideo."),
    ]
    TOPIC_ENDS = ("intro", "bars", "wrg")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Ventilation loss in winter", "Lüftungsverlust im Winter"))
        din = _din_ref(_references.cite("din-en-12831-1"))
        #region winter house
        hs = house_section(np.array(HOUSE_AT), scale=HOUSE_SCALE)
        furniture = furnish_house(hs, rate=1.0)["group"]
        metre = room_metre(hs["storey_height"])
        for w in hs["windows"]:
            emphasize_casement(w, color=PASTEL_CYAN)
        centre_x, x_out, x_right = float(hs["center"][0]), float(hs["bottom_left"][0]), float(hs["bottom_right"][0])
        ground = house_ground(hs, summer=False, left=x_out - 0.75, right=x_right + 0.75)
        air = house_air(hs, PASTEL_ORANGE)
        low, high = hs["windows"]
        storeys = ((low, hs["y_f"], float(hs["level_1"].get_bottom()[1])), (high, float(hs["level_1"].get_top()[1]), hs["y_c"]))
        flow = [[_window_loop(w, floor, ceiling, hs, reach, dy) for reach, dy in ((1.0, 0.0), (0.82, 0.05))] for w, floor, ceiling in storeys]
        for path in (p for pair in flow for p in pair):
            path.set_stroke(opacity=0)
        lanes = _envelope_lanes(hs)
        lane_guides = _arrow_guides(lanes, PASTEL_ORANGE)
        th_i = math_label(r"\theta_{\mathrm{i}} = 20\,°\mathrm{C}", np.array([centre_x, hs["y_c"] + 0.18, 0.0]), size=LABEL_FONT_SIZE + 1, color=PASTEL_RED)
        th_e = math_label(r"\theta_{\mathrm{e}} = 0\,°\mathrm{C}", np.array([x_out - 0.38, 2.18, 0.0]), size=LABEL_FONT_SIZE + 1, color=PASTEL_BLUE)
        air_tags = VGroup(*[body_text(text, font_size=LABEL_FONT_SIZE - 1, color=color).move_to([x_out - 0.86, y, 0.0]) for w, _f, _c in storeys
                            for text, color, y in ((tr("warm", "warm"), PASTEL_ORANGE, w["lintel"] + 0.04), (tr("cold", "kalt"), PASTEL_BLUE, w["sill"] + 0.08))])
        stage_group = VGroup(ground, hs["group"], furniture, air, th_i, th_e, air_tags, *lanes, *[p for pair in flow for p in pair])
        slide = -centre_x
        VGroup(*lanes).set_stroke(opacity=0)
        stage_group.shift(RIGHT * slide)
        lane_guides.shift(RIGHT * slide)
        envelope_tag = body_text(tr("1  through the envelope", "1  durch die Hülle"), font_size=BODY_FONT_SIZE, color=PASTEL_ORANGE).move_to([4.55, 0.75, 0.0])
        air_tag = body_text(tr("2  with the air", "2  mit der Luft"), font_size=BODY_FONT_SIZE, color=PASTEL_BLUE).move_to([-4.45, 0.75, 0.0])

        def breeze(rt):
            return [_streams([(pair, PASTEL_BLUE, PASTEL_ORANGE)], rt, speed=0.35, waves=13, radius=0.06) for pair in flow]

        def leaking(rt):
            return [_streams([(lanes, PASTEL_ORANGE, PASTEL_BLUE)], rt, speed=0.6, waves=4, radius=0.05)]

        def both(rt):
            return [*breeze(rt), *leaking(rt)]

        self.add(air)
        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(hs["group"]), FadeIn(ground), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        self.play(FadeIn(furniture), FadeIn(th_i), FadeIn(th_e), air.animate.set_fill(PASTEL_ORANGE, opacity=0.14), run_time=1.2)
        self.play(FadeIn(lane_guides), FadeIn(envelope_tag), *leaking(2.2), run_time=2.2)
        self.play(*[_open_window(w) for w in hs["windows"]], FadeIn(air_tag), FadeIn(air_tags), *both(1.2), run_time=1.2)
        hold_for(self, N, "intro", used=0.3 + 1.2 + 2.2 + 1.2, during=both)
        #endregion

        #region formula
        caption = swap_caption(self, caption, subtitle_text(N, "formula"))
        parts = [
            ("phi", r"\dot{Q}_{\mathrm{V}}", PASTEL_WHITE), ("eq", "=", None),
            ("v", "V", PASTEL_ORANGE), ("dot_v", r"\cdot", None), ("n", "n", PASTEL_CYAN), ("dot_n", r"\cdot", None),
            ("c", r"c_{\mathrm{Luft}}", PASTEL_GREEN), ("dot_c", r"\cdot", None), ("dt", r"\Delta\theta", PASTEL_YELLOW),
        ]
        row, box, items = math_panel(parts, size=PANEL_SIZE, edge_buff=PANEL_EDGE)
        self.play(FadeOut(envelope_tag), FadeOut(air_tag), FadeOut(lane_guides), *breeze(0.4), run_time=0.4)
        lane_guides.shift(LEFT * slide)
        self.play(slide_animation(stage_group, LEFT * slide), *breeze(1.2), run_time=1.2)
        self.play(FadeIn(items["phi"]), FadeIn(items["eq"]), Create(box), *breeze(0.7), run_time=0.7)
        cube = Square(side_length=metre, color=PASTEL_GREEN, stroke_width=2.2, fill_color=PASTEL_GREEN, fill_opacity=0.16).move_to(
            [centre_x + 0.12, hs["y_f"] + 0.62 * hs["storey_height"], 0.0])
        cube_tag = math_label(r"1\,\mathrm{m^{3}}", cube.get_center() + DOWN * 0.07, size=LABEL_FONT_SIZE - 1, color=PASTEL_GREEN)
        meanings = {
            "v": (tr("air in the house", "Luft im Haus"), PASTEL_ORANGE, [air.animate(rate_func=there_and_back).set_fill(PASTEL_ORANGE, opacity=0.42)]),
            "n": (tr("air changes per hour", "Luftwechsel pro Stunde"), PASTEL_CYAN, [Indicate(air_tags, color=PASTEL_CYAN, scale_factor=1.12)]),
            "c": (tr("heat carried by 1 m³ and 1 K", "Wärme je m³ und Kelvin"), PASTEL_GREEN, [FadeIn(VGroup(cube, cube_tag), rate_func=there_and_back_with_pause)]),
            "dt": (tr("indoor minus outdoor", "innen minus außen"), PASTEL_YELLOW, [Indicate(th_i, color=PASTEL_YELLOW, scale_factor=1.1), Indicate(th_e, color=PASTEL_YELLOW, scale_factor=1.1)]),
        }
        words = {}
        self.play(*breeze(0.9), run_time=0.9)
        for k, (key, (text, color, picture)) in enumerate(meanings.items()):
            y = 1.75 - 0.72 * k
            words[key] = VGroup(items[key].copy().move_to([0.1, y, 0.0]), body_text(text, font_size=BODY_FONT_SIZE, color=color).move_to([0.75, y, 0.0], aligned_edge=LEFT))
            for part in words[key].get_family():
                part._layout_zone = ""
            glue = [items[f"dot_{key}"]] if f"dot_{key}" in items else []
            self.play(FadeIn(words[key], shift=RIGHT * 0.12), FadeIn(items[key]), *[FadeIn(g) for g in glue], *picture, *breeze(1.4), run_time=1.4)
        self.remove(cube, cube_tag)
        hold_for(self, N, "formula", used=0.4 + 1.2 + 0.7 + 6.0, during=breeze)
        #endregion

        #region factor cards
        specs = [
            ("vn", r"\dot{V} = V \cdot n", tr("Volume flow", "Volumenstrom"), V_DOT, 0, UNIT_V_DOT, PASTEL_ORANGE, tr("Vent. · Ch. 2", "Lüftung · Kap. 2"), ("v", "n")),
            ("c", r"c_{\mathrm{Luft}}", tr("Heat capacity", "Wärmekapazität"), C_LUFT, 2, UNIT_C, PASTEL_GREEN, tr("Vent. · Ch. 3", "Lüftung · Kap. 3"), ("c",)),
            ("dt", r"\Delta\theta", tr("Indoor − outdoor", "innen − außen"), D_THETA, 0, r"\mathrm{K}", PASTEL_YELLOW, tr("Vent. · Ch. 3", "Lüftung · Kap. 3"), ("dt",)),
        ]
        trackers = {spec[0]: ValueTracker(0.0) for spec in specs}
        cards = {}
        for i, (key, sym, name, value, digits, unit, color, chapter, _keys) in enumerate(specs):
            x = CARD_X + i * (CARD_W + CARD_GAP)
            frame = Rectangle(width=CARD_W, height=CARD_H, color=color, stroke_width=_theme_module.CHROME_BORDER)
            frame.set_fill(P_DEEP_DARK, 0.82).move_to([x, CARD_Y, 0])
            head = math_label(sym, np.array([x, CARD_Y + 0.38, 0]), size=FORMULA_FONT_SIZE, color=color)
            cap = body_text(name, font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([x, CARD_Y + 0.0, 0])
            val = math_readout(lambda key=key, digits=digits, unit=unit: rf"{label_number(trackers[key].get_value(), digits)}\,{unit}",
                               np.array([x, CARD_Y - 0.55, 0]), size=BODY_FONT_SIZE, color=color, edge="center")
            link = _backlink(chapter).scale_to_fit_width(CARD_W).move_to([x, CARD_Y - CARD_H / 2 - 0.32, 0])
            cards[key] = (VGroup(frame, head, cap), val, link, value)
        #endregion

        #region recap — one factor after the other, each counted from 0
        caption = swap_caption(self, caption, subtitle_text(N, "recap"))
        self.play(*[FadeOut(w) for w in words.values()], *breeze(0.4), run_time=0.4)
        for idle, (key, _sym, _name, _value, _digits, _unit, color, _chapter, keys) in zip((1.9, 1.2, 3.0), specs):
            static, val, link, value = cards[key]
            self.play(*breeze(idle), run_time=idle)
            rings = [highlight_param(items, k, color=color) for k in keys]
            self.play(FadeIn(static), FadeIn(link), *[Create(r) for r in rings], *breeze(0.6), run_time=0.6)
            self.add(val)
            self.play(trackers[key].animate.set_value(value), *breeze(1.1), run_time=1.1)
            self.play(*[FadeOut(r) for r in rings], *breeze(0.3), run_time=0.3)
        k = ValueTracker(0.0)
        phi_read = math_readout(
            lambda: rf"\dot{{Q}}_{{\mathrm{{V}}}} = {label_number(V_DOT)}\,{UNIT_V_DOT} \cdot "
                    rf"{label_number(C_LUFT, 2)}\,{UNIT_C} \cdot {label_number(D_THETA)}\,\mathrm{{K}}"
                    rf" \approx {label_number(round(Q_V_W * k.get_value(), -1))}\,\mathrm{{W}}",
            np.array([CARD_X + CARD_W + CARD_GAP, -0.72, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_BLUE, edge="center")
        self.add(phi_read)
        ring = highlight_param(items, "phi", color=PASTEL_BLUE)
        self.play(k.animate.set_value(1.0), Create(ring), *breeze(1.6), run_time=1.6)
        hold_for(self, N, "recap", used=0.35 + 0.4 + 3 * 2.0 + 1.6, during=breeze)
        self.play(FadeOut(ring), *breeze(0.2), run_time=0.2)
        #endregion

        #region next to transmission
        caption = swap_caption(self, caption, subtitle_text(N, "bars"))
        for mob in (phi_read, *[c[1] for c in cards.values()]):
            mob.clear_updaters()
        self.play(FadeOut(phi_read), *[FadeOut(VGroup(c[0], c[1], c[2])) for c in cards.values()], *breeze(0.7), run_time=0.7)

        unit, base_y, bar_x, col_x = 2.75 / (Q_T_W + Q_V_W), -0.95, 0.05, 0.9
        k_t, k_v, eta = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        cut = lambda: Q_V_W * (1.0 - ETA_WRG * eta.get_value())
        seg_t = _segment(bar_x, lambda: base_y, lambda: Q_T_W * unit * k_t.get_value(), PASTEL_ORANGE)
        seg_v = _segment(bar_x, lambda: base_y + Q_T_W * unit * k_t.get_value(),
                         lambda: cut() * unit * k_v.get_value(), PASTEL_BLUE)
        t_mid = lambda: [col_x, base_y + 0.5 * Q_T_W * unit * k_t.get_value(), 0.0]
        v_mid = lambda: [col_x, base_y + Q_T_W * unit * k_t.get_value() + 0.5 * cut() * unit * k_v.get_value() - 0.08, 0.0]
        t_read = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{T}}}} \approx {label_number(round(Q_T_W * k_t.get_value(), -1))}\,\mathrm{{W}}",
                              t_mid, size=BODY_FONT_SIZE, color=PASTEL_ORANGE, edge="left")
        v_read = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{V}}}} \approx {label_number(round(cut() * k_v.get_value(), -1))}\,\mathrm{{W}}",
                              v_mid, size=BODY_FONT_SIZE, color=PASTEL_BLUE, edge="left")
        total = math_readout(
            lambda: rf"\dot{{Q}}_{{\mathrm{{T}}}} + \dot{{Q}}_{{\mathrm{{V}}}} \approx "
                    rf"{label_number(round(Q_T_W * k_t.get_value() + cut() * k_v.get_value(), -1))}\,\mathrm{{W}}",
            [bar_x + 0.25, 2.08, 0.0],
            size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="center")
        t_link = _backlink("Transmission", color=PASTEL_ORANGE)
        v_link = _backlink(tr("Vent. · Ch. 3", "Lüftung · Kap. 3"))
        sheet = Line(np.array([bar_x - 0.9, base_y, 0]), np.array([bar_x + 0.9, base_y, 0]), color=PASTEL_WHITE, stroke_width=2)
        self.add(seg_t, t_read)
        self.play(Create(sheet), FadeIn(lane_guides), k_t.animate.set_value(1.0), *leaking(1.6), run_time=1.6)
        self.play(*leaking(2.7), run_time=2.7)
        self.add(seg_v, v_read, total)
        self.play(k_v.animate.set_value(1.0), *both(1.6), run_time=1.6)
        t_link.move_to([col_x + t_link.width / 2, t_mid()[1] - 0.42, 0.0])
        v_link.move_to([col_x + v_link.width / 2, v_mid()[1] - 0.42, 0.0])
        self.play(FadeIn(t_link), FadeIn(v_link), *both(0.5), run_time=0.5)
        self.play(*both(1.2), run_time=1.2)
        self.play(Indicate(total, color=PASTEL_YELLOW, scale_factor=1.1), *both(1.0), run_time=1.0)
        hold_for(self, N, "bars", used=0.35 + 0.7 + 1.6 + 1.6 + 0.5, during=both)
        #endregion

        #region heat recovery
        caption = swap_caption(self, caption, subtitle_text(N, "wrg"))
        unit_wrg = _exchanger(_example.THETA_I_WINTER_C, _example.THETA_E_WINTER_C)
        plant = _house_unit(hs)
        eta_read = math_readout(lambda: rf"\eta_{{\mathrm{{WRG}}}} = {label_number(ETA_WRG * eta.get_value(), 2)}",
                                np.array([EXCHANGER_C[0], EXCHANGER_C[1] - EXCHANGER_H / 2 - 0.86, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_GREEN, edge="center")
        intake = math_label(rf"{label_number(_example.THETA_E_WINTER_C)}\,\mathrm{{°C}}", unit_wrg["intake_at"], size=LABEL_FONT_SIZE, color=PASTEL_BLUE)
        supply = math_readout(lambda: rf"{label_number(_supply_temperature(ETA_WRG * eta.get_value()))}\,\mathrm{{°C}}", unit_wrg["supply_at"],
                              size=LABEL_FONT_SIZE, color=PASTEL_ORANGE, edge="left")
        ghost = always_redraw(lambda: Rectangle(
            width=1.3, height=max(0.004, Q_V_W * ETA_WRG * eta.get_value() * unit), color=PASTEL_GREEN, stroke_width=1.6,
            fill_opacity=0.0).move_to([bar_x, base_y + (Q_T_W + Q_V_W) * unit - Q_V_W * ETA_WRG * eta.get_value() * unit / 2, 0.0])
            .set_stroke(opacity=1.0 if eta.get_value() > 0.001 else 0.0))
        saved = math_label(rf"-{label_number(Q_V_W * ETA_WRG)}\,\mathrm{{W}}", [col_x, base_y + (Q_T_W + Q_V_W * (1 - ETA_WRG / 2)) * unit + 0.06, 0.0],
                           size=BODY_FONT_SIZE, color=PASTEL_GREEN, edge="left")
        row2, box2, items2 = math_panel(parts + [
            ("dot2", r"\cdot", None), ("eta", r"(1 - \eta_{\mathrm{WRG}})", PASTEL_GREEN)], size=PANEL_SIZE, edge_buff=PANEL_EDGE)
        dx = items2["phi"].get_left()[0] - items["phi"].get_left()[0]
        tail = VGroup(items2["dot2"], items2["eta"])

        def recovering(rt):
            return [*leaking(rt), _streams([(unit_wrg["warm"], PASTEL_ORANGE, PASTEL_BLUE)], rt, speed=0.45, waves=6, radius=0.05),
                    _streams([(unit_wrg["cold"], PASTEL_BLUE, PASTEL_ORANGE)], rt, speed=0.45, waves=6, radius=0.05),
                    _streams([(plant["warm"], PASTEL_ORANGE, PASTEL_BLUE)], rt, speed=0.35, waves=7, radius=0.03),
                    _streams([(plant["cold"], PASTEL_BLUE, PASTEL_ORANGE)], rt, speed=0.35, waves=7, radius=0.03),
                    ripples(unit_wrg["heat"], r_max=0.24, rings=2, color=PASTEL_GREEN, cycles=max(1.0, rt / 1.3), down=True)]

        self.play(*[_open_window(w, close=True) for w in hs["windows"]], FadeOut(air_tags), FadeOut(v_link), *leaking(0.8), run_time=0.8)
        self.play(FadeIn(plant["group"]), FadeIn(unit_wrg["group"], scale=0.6), FadeIn(intake), *leaking(0.8), run_time=0.8)
        self.play(*recovering(1.2), run_time=1.2)
        self.add(eta_read, supply, ghost)
        self.play(eta.animate.set_value(1.0), *recovering(2.6), run_time=2.6)
        self.play(row.animate.shift(RIGHT * dx), stage.transition("heating.convection.wrg.formula-box-widens", source=box, target=box2), FadeIn(saved), *recovering(0.6), run_time=0.6)
        ring = highlight_param(items2, "eta", color=PASTEL_GREEN)
        self.play(FadeIn(tail), Create(ring), *recovering(0.6), run_time=0.6)
        hold_for(self, N, "wrg", used=0.35 + 0.8 + 0.8 + 2.6 + 0.6 + 0.6, during=recovering)
        self.play(FadeOut(ring), *recovering(0.2), run_time=0.2)
        #endregion

        #region hand back to the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "link"))
        for mob in (eta_read, supply, ghost):
            mob.clear_updaters()
        outlooks = VGroup(*[_outlook_card(tr("→ Ventilation video", "→ Lüftungsvideo"), chapter, line) for chapter, line in (
            (tr("Chapter 4", "Kapitel 4"), tr("Burst ventilation or tilted window", "Stoß- oder Kipplüftung")), (tr("Chapter 5", "Kapitel 5"), tr("System comparison", "Anlagenvergleich")))])
        outlooks.arrange(DOWN, buff=0.3).move_to([2.9, 0.65, 0.0])
        for mob in (seg_t, seg_v, t_read, v_read, total):
            mob.clear_updaters()
        self.play(FadeOut(VGroup(unit_wrg["group"], intake, supply, eta_read, plant["group"], seg_t, seg_v, t_read, v_read, total, t_link, sheet, ghost, saved, row, tail, box2)), *leaking(0.5), run_time=0.5)
        self.play(LaggedStart(*[FadeIn(card, shift=LEFT * 0.2) for card in outlooks], lag_ratio=0.5), _open_window(high), _open_window(low, tilt=True),
                  *leaking(3.0), run_time=3.0)
        hold_for(self, N, "link", used=0.35 + 0.5 + 1.4, during=leaking)
        #endregion

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
