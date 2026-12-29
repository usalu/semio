"""🌬️ Ventilation Chapter 6 — Übergabe an Heizung und Kühltechnik.

Beat 1 collects the seven quantities of the video (V, n, V̇ = q_v,R, c_Luft, Δθ, Δx, η_WRG) on one board
and lets the formula chain grow out of the cards; Beat 2 hands the result over: Heizung takes the winter
sensible flow as Q̇_V, Kühltechnik takes sensible plus latent flow, the airflow, the night purge and the cold recovery.

The numbers are the running example of the whole video — source of truth: Ch 2 (V, n, V̇), Ch 3 (c_Luft, Δθ, Δx,
Q̇_V,sens, Q̇_V,lat), Ch 5 (η_WRG, duct).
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
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
body_text = _manim_module.body_text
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
smooth_path = _manim_module.smooth_path
def flow_guides(*args, visible: bool = False, **kwargs):
    """🧭 Particle-path guides — kept, temporarily hidden; particles stay visible."""
    return _manim_module.flow_guides(*args, visible=visible, **kwargs)
flow_animation = _manim_module.flow_animation
chip = _manim_module.chip
dim_chip = _manim_module.dim_chip
math_label = _manim_module.math_label
math_row = _manim_module.math_row
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
highlight_param = _manim_module.highlight_param
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
carry_caption = _manim_module.carry_caption
fade_through = _manim_module.fade_through
window_opening = _manim_module.window_opening
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
furnish_house = _manim_module.furnish_house
house_ground = _manim_module.house_ground
room_metre = _manim_module.room_metre
fitted_staffage = _manim_module.fitted_staffage
tracked_clock = _manim_module.tracked_clock
droplets = _manim_module.droplets
ripples = _manim_module.ripples
sun_glyph = _manim_module.sun_glyph
moon_glyph = _manim_module.moon_glyph
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = _Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"

_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Übergabe an Heizung und Kühltechnik"

#region Running example
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
V_NET, N_RATE = _example.V_NET_M3, _example.N_AIR_PER_H
V_DOT = V_NET * N_RATE
C_LUFT = _example.C_LUFT_WH_M3_K
DT_WINTER, DT_SUMMER = _example.D_THETA_WINTER_K, _example.D_THETA_SUMMER_K
DX_WINTER_GKG, DX_SUMMER_GKG = _example.D_X_WINTER_G_KG, _example.D_X_G_KG
R_KJKG, RHO_AIR = _example.R_LAT_KJ_KG, _example.RHO_AIR_KG_M3
ETA_WRG = _example.ETA_WRG
Q_WINTER = round(_example.Q_SENS_WINTER_W, -1)
Q_SUMMER = round(_example.Q_SENS_SUMMER_W, -1)
Q_LAT_WINTER = round(_example.Q_LAT_WINTER_W, -1)
Q_LAT_SUMMER = round(_example.Q_LAT_SUMMER_W, -1)
Q_WINTER_WRG = round(Q_WINTER * (1.0 - ETA_WRG), -1)
Q_SUMMER_WRG = round(Q_SUMMER * (1.0 - ETA_WRG), -1)
Q_SUM_WINTER, Q_SUM_SUMMER = Q_WINTER + Q_LAT_WINTER, Q_SUMMER + Q_LAT_SUMMER
Q_SUM_WINTER_WRG, Q_SUM_SUMMER_WRG = Q_WINTER_WRG + Q_LAT_WINTER, Q_SUMMER_WRG + Q_LAT_SUMMER

VENT_BLUE = semio_color("secondary")
COL_V, COL_N, COL_VDOT, COL_C = P_ORANGE, P_CYAN, VENT_BLUE, P_GREEN
COL_DT, COL_DX, COL_ETA = P_YELLOW, P_BLUE, semio_color("info")
COL_HEAT, COL_COOL = P_ORANGE, P_CYAN
COL_SENS = P_RED
COL_RHO, COL_R0 = P_WHITE, P_ORANGE
CARD_W, CARD_H = 1.42, 1.62
#endregion


#region DIN citation
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner."""
    ref = body_text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs

def _streams(streams, rt: float, *, speed: float = 0.45, waves: int = 3, radius: float = 0.065):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, radius=radius, cycles=speed * rt)


def _pipes(lines, width: float):
    """🚰 Ducts of one constant width along ``lines`` of corner points: white walls around a dark bore, so branches join without a seam."""
    stroke = lambda points, w, colour: VMobject(stroke_color=colour, stroke_width=100 * w, fill_opacity=0).set_points_as_corners([np.array([x, y, 0.0]) for x, y in points])
    return VGroup(*[stroke(line, width + 0.04, P_WHITE) for line in lines], *[stroke(line, width, P_DEEP_DARK) for line in lines]).set_z_index(5)


def _airing(hs, scale: float):
    """🪟 Single-sided airing of both storeys: air enters low through each open window, turns in front of the occupants and leaves high."""
    f = scale / 0.62
    return [smooth_path([np.array([float(w["x"]) + dx * f, float(w["center"][1]) + dy * f, 0.0]) for dx, dy in (
        (-0.55, -0.20), (-0.10, -0.15), (0.34, -0.16), (0.58, 0.0), (0.34, 0.15), (-0.10, 0.14), (-0.55, 0.20))]) for w in hs["windows"]]


def _recovery_unit(hs, scale: float):
    """♻️ The heat-recovery unit of the mechanical chapter under the ridge of a ``house_section``: outdoor air and exhaust pass through the roof, supply air reaches both storeys on the window side, extract air leaves them on the far side.

    ``flows(season, seconds)`` runs the four air streams, the room air and the impeller.

    @see ../⚙️mechanical/🐍️.py
    """
    s, cx, y_c = scale, float(hs["roof_peak"][0]), float(hs["y_c"])
    unit = fitted_staffage("ventilation-mechanical-mvhr", height=0.42 * s, rate=0.0, loop=True).move_to(np.array([cx, y_c + 0.30 * s, 0.0])).set_z_index(6)
    left, right, bottom, y_side = float(unit.get_left()[0]), float(unit.get_right()[0]), float(unit.get_bottom()[1]), float(unit.get_center()[1]) + 0.04 * s
    x_s, x_e, y_run = float(hs["x_l"]) + 0.36 * s, float(hs["x_r"]) - 0.12 * s, y_c - 0.05 * s
    y_up, y_low = y_c - 0.22 * s, float(hs["level_1"].get_bottom()[1]) - 0.10 * s
    fresh, exhaust = [(cx - 2.05 * s, y_side), (left + 0.02, y_side)], [(right - 0.02, y_side), (cx + 2.05 * s, y_side)]
    supply = [(cx - 0.12 * s, bottom + 0.02), (cx - 0.12 * s, y_run), (x_s, y_run), (x_s, y_low)]
    extract = [(x_e, y_low), (x_e, y_run), (cx + 0.12 * s, y_run), (cx + 0.12 * s, bottom + 0.02)]
    stubs = [[(x_s, y_up), (x_s + 0.16 * s, y_up)], [(x_e - 0.16 * s, y_up), (x_e, y_up)]]
    line = lambda points: VMobject().set_points_as_corners([np.array([x, y, 0.0]) for x, y in points])
    rooms = []
    for x0, x1, y_open, floor in ((x_s + 0.16 * s, x_e - 0.16 * s, y_up, float(hs["level_1"].get_top()[1])), (x_s, x_e, y_low, float(hs["y_f"]))):
        rise = y_open - floor
        rooms.append(smooth_path([np.array([x, y, 0.0]) for x, y in ((x0, y_open), (x0 + 0.14 * s, floor + 0.55 * rise), (x0 + 0.42 * s, floor + 0.42 * rise), (x0 + 0.72 * s, floor + 0.86 * rise), (x1 - 0.2 * s, y_open - 0.03 * s), (x1, y_open))]))
    paths = {"fresh": [line(fresh)], "exhaust": [line(exhaust)], "extract": [line(extract), line([(x_e - 0.16 * s, y_up), (x_e, y_up), *extract[1:]])],
             "supply": [line(supply), line([*supply[:3], (x_s, y_up), (x_s + 0.16 * s, y_up)])]}

    def flows(season, rt):
        cold, out, back = (P_BLUE, P_ORANGE, P_WHITE) if season == "winter" else (P_RED, P_CYAN, P_ORANGE)
        ducted = _streams([(paths["fresh"], cold), (paths["supply"], P_GREEN), (paths["extract"], out), (paths["exhaust"], back)], rt, speed=0.45, waves=4, radius=0.032)
        ducted.mobject.set_z_index(7)
        unit.rate = 1.0
        return [ducted, _streams([(rooms, P_GREEN, out)], rt, speed=0.3, waves=5, radius=0.04), Wait(rt)]

    return {"group": VGroup(_pipes([fresh, exhaust, supply, extract, *stubs], 0.085 * s), unit), "unit": unit, "flows": flows}


def _sym_card(sym_src, name, fmt, color, at, *, width: float = CARD_W, height: float = CARD_H):
    """🪪 Symbol card — the quantity's symbol, its name and its running-example value counted up by ``tracker``.

    The frame stays on the board as a dim slot until the narration names the quantity.
    """
    at = np.array(at, dtype=float)
    frame = RoundedRectangle(width=width, height=height, corner_radius=0, color=color, stroke_width=_theme_module.CHROME_BORDER,
                             fill_color=_theme_module.CHROME_FILL, fill_opacity=0.82).move_to(at)
    frame.set_stroke(opacity=0.28).set_z_index(-1)
    sym = math_label(sym_src, at + UP * 0.47, size=26, color=color)
    label = VGroup(*[body_text(line, font_size=LABEL_FONT_SIZE - 4, color=color) for line in name.split("|")]).arrange(DOWN, buff=0.05)
    label.scale(min(1.0, (width - 0.2) / label.width)).move_to(at + UP * 0.01)
    tracker = ValueTracker(0.0)
    value = math_readout(lambda: fmt(tracker.get_value()), at + DOWN * 0.55, size=LABEL_FONT_SIZE - 2, color=P_WHITE,
                         edge="center")
    return {"frame": frame, "sym": sym, "name": label, "value": value, "tracker": tracker,
            "static": VGroup(sym, label), "color": color}


def _place_row(parts, baseline_y, x_left, *, size: float = 24):
    """📝 Typeset row whose left edge sits on ``x_left`` and whose baseline is ``baseline_y``."""
    row, items = math_row(parts, font_size=size)
    row.shift(np.array([x_left - row.get_left()[0], baseline_y - row.base.get_center()[1], 0.0]))
    return row, items


def _unkeyed(row, items):
    """🧩 Everything in a typeset row that is not a named card term — operators, equals sign, result symbol."""
    named = [id(m) for m in items.values()]
    return VGroup(*[m for m in row if id(m) not in named])


def _hand_over(prefix, quantity_src, color):
    """🔖 Hand-over chip naming the quantity the later video takes over."""
    label = body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=color)
    quantity = math_label(quantity_src, size=BODY_FONT_SIZE, color=color)
    content = VGroup(label, quantity).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=color)


def _bar_stack(x, base_y, colours, *, unit, width: float = 0.55, opacities=None):
    """📊 Vertical stack whose segment heights follow value trackers in watts — a heat flow as a drawn length."""
    values = [ValueTracker(0.0) for _ in colours]
    opacities = opacities or [0.8] * len(colours)

    def build():
        out, cursor = VGroup(), base_y
        for v, colour, opacity in zip(values, colours, opacities):
            h = v.get_value() * unit
            if h > 0.004:
                out.add(Rectangle(width=width, height=h, color=colour, stroke_width=1.4, fill_color=colour,
                                  fill_opacity=opacity).move_to(np.array([x, cursor + h / 2, 0.0])))
            cursor += h
        return out

    return {"mob": always_redraw(build), "values": values,
            "total": lambda: float(sum(v.get_value() for v in values)),
            "top": lambda: base_y + sum(v.get_value() for v in values) * unit}


def _series_chain(y):
    """⛓️ The five videos of the series as chips on one line — Lüftung is the stop we are at."""
    entries = ((tr("Physical fundamentals", "Physikalische Grundlagen"), P_YELLOW), (tr("Ventilation", "Lüftung"), VENT_BLUE), (tr("Heating", "Heizung"), COL_HEAT),
               (tr("Cooling", "Kühltechnik"), COL_COOL), (tr("Energy balance", "Energiebilanz"), P_TEAL))
    chips = VGroup(*[chip(text, colour, font_size=LABEL_FONT_SIZE) for text, colour in entries])
    chips.arrange(RIGHT, buff=0.62)
    chips.move_to(np.array([0.0, y, 0.0]))
    arrows = VGroup(*[Arrow(a.get_right() + RIGHT * 0.04, b.get_left() + LEFT * 0.04, buff=0, color=P_WHITE,
                            stroke_width=2.2, max_tip_length_to_length_ratio=0.5, tip_length=0.14)
                      for a, b in zip(chips[:-1], chips[1:])])
    return chips, arrows

#endregion


#region Beat 1 – Zusammenfassung

CARD_Y, CARD_STEP = 2.22, 1.5
# The house stands left under the cards, the table right of it; values travel along the lane between cards and heads.
STAGE_AT, STAGE_SCALE = np.array([-4.65, -1.13, 0.0]), 0.74
CUBE_AT, MIST_AT = np.array([1.2, -1.2, 0.0]), np.array([-0.6, -1.45, 0.0])
X_FORMULA, X_WINTER, X_SUMMER, ROW_SIZE = -1.98, 2.72, 5.12, 19
LANE_Y, Y_HEAD, RULE_Y = 1.18, 0.79, 0.57
Y_ROWS = (0.18, -0.38, -0.92, -1.46, -2.0)
BAR_FROM, BAR_UNIT_H, BAR_HEIGHT = 0.60, 0.00048, 0.22

_CARD_EN = {"Volumen": "Volume", "Luft-|wechsel": "Air|change", "Volumen-|strom": "Volume|flow", "Dichte": "Density",
            "Wärme-|kapazität": "Heat|capacity", "Winter /|Sommer": "Winter /|Summer", "Feuchte-|differenz": "Humidity|difference",
            "Verdampfungs-|wärme": "Heat of|vaporisation", "Rück-|gewinnung": "Recovery"}
CARD_SPECS = (
    ("v", r"V", "Volumen", lambda k: rf"{label_number(V_NET * k)}\,\mathrm{{m^{{3}}}}", COL_V),
    ("n", r"n", "Luft-|wechsel", lambda k: rf"{label_number(N_RATE * k, 1)}\,\mathrm{{h^{{-1}}}}", COL_N),
    ("vdot", r"\dot{V}", "Volumen-|strom", lambda k: rf"{label_number(V_DOT * k)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", COL_VDOT),
    ("rho", r"\rho", "Dichte", lambda k: rf"{label_number(RHO_AIR * k, 1)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}}", COL_RHO),
    ("c", r"c_{\mathrm{Luft}}", "Wärme-|kapazität", lambda k: rf"{label_number(C_LUFT * k, 2)}\,\frac{{\mathrm{{Wh}}}}{{\mathrm{{m^{{3}}K}}}}", COL_C),
    ("dt", r"\Delta\theta", "Winter /|Sommer",
     lambda k: rf"{label_number(DT_WINTER * k)}\,/\,{label_number(DT_SUMMER * k)}\,\mathrm{{K}}", COL_DT),
    ("dx", r"\Delta x", "Feuchte-|differenz",
     lambda k: rf"{label_number(DX_WINTER_GKG * k, 1)}\,/\,{label_number(DX_SUMMER_GKG * k, 1)}\,\frac{{\mathrm{{g}}}}{{\mathrm{{kg}}}}", COL_DX),
    ("r0", "r", "Verdampfungs-|wärme", lambda k: rf"{label_number(R_KJKG * k)}\,\frac{{\mathrm{{kJ}}}}{{\mathrm{{kg}}}}", COL_R0),
    ("eta", r"\eta_{\mathrm{WRG}}", "Rück-|gewinnung", lambda k: label_number(ETA_WRG * k, 1), COL_ETA),
)


class Beat1_Zusammenfassung(Scene):
    NARRATION = [
        ("intro",
         r"Let us now sum everything up on the house: nine quantities carry the whole ventilation topic, and here is a free place for each.",
         r"Fassen wir nun alles am Haus zusammen: Neun Größen tragen das ganze Thema Lüftung, und für jede ist hier ein Platz frei."),
        ("v",
         r"First comes the volume $V$: the house contains $440\,\mathrm{m^3}$ of room air.",
         r"Am Anfang steht das Volumen $V$: Das Haus enthält $440\,\mathrm{m^3}$ Raumluft."),
        ("n",
         r"How often it is renewed is told by the air change rate $n$. At $0.5\,\mathrm{h^{-1}}$ it is half the volume every hour.",
         r"Wie oft sie erneuert wird, sagt die Luftwechselrate $n$. Mit $0{,}5\,\mathrm{h^{-1}}$ ist es in jeder Stunde das halbe Volumen."),
        ("vdot",
         r"Together they give the volume flow $\dot{V} = V \cdot n$ of $220\,\mathrm{m^3/h}$. Cooling writes $q_{v,R}$ for it.",
         r"Beide zusammen ergeben den Volumenstrom $\dot{V} = V \cdot n$, das sind $220\,\mathrm{m^3/h}$. Die Kühltechnik schreibt dafür $q_{v,R}$."),
        ("rho",
         r"This air also has a mass: at $20\,\mathrm{°C}$ its density $\rho$ is about $1.2\,\mathrm{kg/m^3}$.",
         r"Diese Luft hat auch eine Masse: Bei $20\,\mathrm{°C}$ beträgt ihre Dichte $\rho$ rund $1{,}2\,\mathrm{kg/m^3}$."),
        ("c",
         r"That is why every cubic metre carries heat. Density times specific heat capacity gives $c_{\mathrm{Luft}}$ of about $0.34\,\mathrm{Wh/(m^3K)}$.",
         r"Deshalb trägt jeder Kubikmeter Wärme. Dichte mal spezifische Wärmekapazität ergibt $c_{\mathrm{Luft}}$ mit rund $0{,}34\,\mathrm{Wh/(m^3K)}$."),
        ("dt",
         r"For this heat to flow it takes a temperature difference $\Delta\theta$: $20\,\mathrm{K}$ on the example winter day, $6\,\mathrm{K}$ on the example summer day.",
         r"Damit diese Wärme strömt, braucht es eine Temperaturdifferenz $\Delta\theta$: $20\,\mathrm{K}$ am Beispiel-Wintertag, $6\,\mathrm{K}$ am Beispiel-Sommertag."),
        ("sens",
         r"Volume flow, heat capacity and $\Delta\theta$ give the sensible heat flow $\dot{Q}_{V,sens}$: $1500\,\mathrm{W}$ in winter, $450\,\mathrm{W}$ in summer.",
         r"Aus Volumenstrom, Wärmekapazität und $\Delta\theta$ folgt der fühlbare Wärmestrom $\dot{Q}_{V,sens}$: $1500\,\mathrm{W}$ im Winter, $450\,\mathrm{W}$ im Sommer."),
        ("dx",
         r"But the same air also carries moisture. The humidity difference $\Delta x$ is $4.3\,\mathrm{g/kg}$ in winter and $4.5\,\mathrm{g/kg}$ in summer.",
         r"Dieselbe Luft trägt aber auch Feuchte. Die Feuchtedifferenz $\Delta x$ beträgt $4{,}3\,\mathrm{g/kg}$ im Winter und $4{,}5\,\mathrm{g/kg}$ im Sommer."),
        ("r0",
         r"There is energy in this water vapour: its heat of vaporisation $r$ is about $2450\,\mathrm{kJ/kg}$.",
         r"In diesem Wasserdampf steckt Energie: Seine Verdampfungswärme $r$ beträgt rund $2450\,\mathrm{kJ/kg}$."),
        ("lat",
         r"Together with volume flow and density this gives the latent heat flow $\dot{Q}_{V,lat}$: $770\,\mathrm{W}$ in winter, $810\,\mathrm{W}$ in summer.",
         r"Zusammen mit Volumenstrom und Dichte wird daraus der latente Wärmestrom $\dot{Q}_{V,lat}$: $770\,\mathrm{W}$ im Winter, $810\,\mathrm{W}$ im Sommer."),
        ("sum",
         r"Adding the sensible and the latent part we get $\dot{Q}_V$: $2270\,\mathrm{W}$ in winter and $1260\,\mathrm{W}$ in summer.",
         r"Zählen wir den fühlbaren und den latenten Teil zusammen, erhalten wir $\dot{Q}_V$: $2270\,\mathrm{W}$ im Winter und $1260\,\mathrm{W}$ im Sommer."),
        ("eta",
         r"We recover a part of it: the plate exchanger with $\eta = 0.8$ returns four fifths of the sensible part, but only of that.",
         r"Einen Teil davon holen wir zurück: Der Plattenübertrager mit $\eta = 0{,}8$ liefert vier Fünftel des fühlbaren Anteils, aber nur diesen."),
        ("wrg",
         r"So in winter $300\,\mathrm{W}$ plus $770\,\mathrm{W}$ remain, which is $1070\,\mathrm{W}$. In summer it is $90\,\mathrm{W}$ plus $810\,\mathrm{W}$, together $900\,\mathrm{W}$.",
         r"Im Winter bleiben also $300\,\mathrm{W}$ plus $770\,\mathrm{W}$, das sind $1070\,\mathrm{W}$. Im Sommer sind es $90\,\mathrm{W}$ plus $810\,\mathrm{W}$, zusammen $900\,\mathrm{W}$."),
        ("conv",
         r"By convention only the sensible part $\dot{Q}_{V,sens}$ counts for the heating load. The latent one costs energy only when we humidify.",
         r"Für die Heizlast zählt nach Konvention nur der fühlbare Teil $\dot{Q}_{V,sens}$. Der latente kostet erst Energie, wenn wir befeuchten."),
        ("close",
         r"This completes the board: heating takes the sensible winter values, cooling technology the sums $\dot{Q}_V$ of the summer values.",
         r"Damit ist die Tafel vollständig: Die Heizung übernimmt die fühlbaren Winterwerte, die Kühltechnik die Summen $\dot{Q}_V$ der Sommerwerte."),
    ]
    TOPIC_ENDS = ("vdot", "sens", "lat", "wrg")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Nine quantities, one chain", "Neun Größen, eine Kette"))
        din = _din_ref(_references.cite("din-en-12831-1", "vdi-2078"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        #region Board: cards above, table on the right
        xs = [-6.0 + CARD_STEP * i for i in range(len(CARD_SPECS))]
        cards = {key: _sym_card(sym, tr(_CARD_EN[name], name), fmt, colour, np.array([x, CARD_Y, 0.0]))
                 for (key, sym, name, fmt, colour), x in zip(CARD_SPECS, xs)}
        frames = VGroup(*[c["frame"] for c in cards.values()])
        head_w = body_text(tr("Winter · Heating", "Winter · Heizung"), font_size=LABEL_FONT_SIZE - 2, color=COL_HEAT).move_to(np.array([X_WINTER + 0.45, Y_HEAD, 0.0]))
        head_s = body_text(tr("Summer · Cooling", "Sommer · Kühltechnik"), font_size=LABEL_FONT_SIZE - 2, color=COL_COOL).move_to(np.array([X_SUMMER + 0.45, Y_HEAD, 0.0]))
        rule = Line(np.array([X_WINTER - 0.45, RULE_Y, 0.0]), np.array([6.72, RULE_Y, 0.0]), color=P_WHITE, stroke_width=1.2, stroke_opacity=0.35)

        def watts(amount, tracker, x, y, color):
            return math_readout(lambda: rf"{label_number(amount * tracker.get_value())}\,\mathrm{{W}}",
                                np.array([x, y, 0.0]), size=ROW_SIZE, color=color, edge="center")

        def power_bar(parts, tracker, x, y):
            """📏 Heat flow as a drawn length beside its number: ``parts`` are (watts, colour, opacity) laid end to end."""
            def build():
                bar, cursor = VGroup(), x + BAR_FROM
                for amount, color, opacity in parts:
                    width = max(0.004, amount * BAR_UNIT_H * tracker.get_value())
                    bar.add(Rectangle(width=width, height=BAR_HEIGHT, color=color, stroke_width=1.4, fill_color=color, fill_opacity=opacity).move_to(np.array([cursor + width / 2, y + 0.07, 0.0])))
                    cursor += width
                return bar
            return always_redraw(build)

        def result(y, color, winter, summer):
            """🧾 Winter and summer value of one table row, each with its bar and its own tracker."""
            out = []
            for x, parts, tint in ((X_WINTER, winter, color[0]), (X_SUMMER, summer, color[1])):
                tracker = ValueTracker(0.0)
                read = watts(sum(p[0] for p in parts), tracker, x, y, tint)
                out.append({"tracker": tracker, "read": read, "mob": [read, power_bar(parts, tracker, x, y)]})
            return out
        #endregion

        #region The known house: every quantity is seen here first
        s = STAGE_SCALE
        hs = house_section(STAGE_AT, scale=s)
        hs["group"].add(furnish_house(hs)["group"])
        cx, y_c, x_l, x_r = float(STAGE_AT[0]), float(hs["y_c"]), float(hs["x_l"]), float(hs["x_r"])
        spot, side = np.array([cx, y_c + 0.24 * s, 0.0]), np.array([cx + 2.72 * s, y_c - 0.62 * s, 0.0])
        band = {"left": cx - 2.95 * s, "right": cx + 2.2 * s}
        grounds = {"neutral": house_ground(hs, summer=False, snow=False, **band), "winter": house_ground(hs, summer=False, **band), "summer": house_ground(hs, summer=True, **band)}
        circuit, recovery = _airing(hs, s), _recovery_unit(hs, s)
        opened = [window_opening(w).set_z_index(w["group"].z_index) for w in hs["windows"]]
        x_out = cx - 2.64 * s

        def degrees_label(value, color, at):
            return math_label(rf"{label_number(value)}\,°\mathrm{{C}}", at, size=LABEL_FONT_SIZE, color=color)

        tags = {"winter": VGroup(degrees_label(20, P_ORANGE, spot), degrees_label(0, P_BLUE, np.array([x_out, y_c - 0.02, 0.0]))),
                "summer": VGroup(degrees_label(26, P_CYAN, spot), degrees_label(32, P_RED, np.array([x_out, y_c - 0.02, 0.0])), sun_glyph(np.array([x_out, y_c + 0.72 * s, 0.0])).scale(0.24))}
        state = {"season": "neutral", "mode": "window", "wet": False, "column": None}

        def vapour(rt):
            """💧 Water vapour carried by the air: out of the house in winter, into it in summer."""
            half = [VMobject().set_points_as_corners([path.point_from_proportion(t) for t in (np.linspace(0.5, 1.0, 14) if state["season"] == "winter" else np.linspace(0.0, 0.5, 14))]) for path in circuit]
            drops = [(path, k / 3) for path in half for k in range(3)]
            mob = VGroup(*[Ellipse(width=0.06, height=0.09, stroke_width=0, fill_color=COL_DX, fill_opacity=0.0) for _ in drops]).set_z_index(5)

            def move(group, alpha):
                for dot, (path, offset) in zip(group, drops):
                    t = (alpha * 0.5 * rt + offset) % 1.0
                    dot.move_to(path.point_from_proportion(t)).set_fill(COL_DX, opacity=min(1.0, t / 0.12, (1.0 - t) / 0.12))

            return UpdateFromAlphaFunc(mob, move, remover=True, rate_func=linear)

        def air(rt):
            if state["mode"] == "unit":
                return recovery["flows"](state["season"], rt)
            colours = {"neutral": (VENT_BLUE, VENT_BLUE), "winter": (P_BLUE, COL_HEAT), "summer": (P_RED, COL_COOL)}[state["season"]]
            return [_streams([(circuit, *colours)], rt, speed=0.35, waves=5, radius=0.05)] + ([vapour(rt)] if state["wet"] else [])

        def wait(rt):
            self.play(*air(rt), run_time=rt)

        def turn(season, rt=0.8, *also):
            """🔁 Change ground, temperatures and air of the house to ``season``, together with ``also``."""
            old = state["season"]
            if old == season:
                return
            state["season"] = season
            shown = tags[season] if state["mode"] == "window" else tags[season][1:]
            hidden = VGroup(*[tags[old]] if old in tags else [])
            self.play(FadeOut(grounds[old]), FadeIn(grounds[season]), *([FadeOut(hidden)] if len(hidden) else []), FadeIn(shown), *also, *air(rt), run_time=rt)

        def rooms(level, colour):
            """📦 Room air of both storeys filled up to ``level`` (0 floor … 1 ridge)."""
            deck_lo, deck_hi = float(hs["level_1"].get_bottom()[1]), float(hs["level_1"].get_top()[1])
            y_f, eave, peak = float(hs["y_f"]), float(hs["roof_wall_top"]), float(hs["roof_peak"][1]) - 0.17 * s

            def build():
                y = y_f + (peak - y_f) * level.get_value()
                out, low = VGroup(), min(y, deck_lo)
                style = dict(stroke_width=0, fill_color=colour, fill_opacity=0.34 * wash.get_value())
                out.add(Polygon([x_l, y_f, 0], [x_r, y_f, 0], [x_r, low + 1e-3, 0], [x_l, low + 1e-3, 0], **style))
                if y > deck_hi:
                    pts = [[x_l, deck_hi, 0], [x_r, deck_hi, 0], [x_r, min(y, eave), 0]]
                    if y > eave:
                        half = (x_r - x_l) / 2 * (peak - y) / (peak - eave)
                        pts += [[cx + half, y, 0], [cx - half, y, 0]]
                    out.add(Polygon(*pts, [x_l, min(y, eave), 0], **style))
                return out.set_z_index(-1)

            return always_redraw(build)

        def reading(src, at, color, *, size=BODY_FONT_SIZE):
            """📟 Value counted up in the picture at the thing it belongs to."""
            tracker = ValueTracker(0.0)
            return tracker, math_readout(lambda: src(tracker.get_value()), at, size=size, color=color, edge="center")

        def send(key, src, at, *leaving, place=None, moving=air, run_time=1.6, size=BODY_FONT_SIZE, symbol=True):
            """✈️ The value ``place`` (``src`` unless given) fades where it stands and comes back in the free lane under the cards, runs below its card and gives way to the value in it: nothing crosses roof, wall, table or card frame."""
            card = cards[key]
            here = math_label(place or src, at, size=size, color=leaving[0].family_members_with_points()[0].get_fill_color())
            token = math_label(src, at, size=LABEL_FONT_SIZE - 4, color=card["color"]).set_z_index(9).set_opacity(0.0)
            card["tracker"].set_value(1.0)
            landed = card["value"].update().copy().clear_updaters()
            origin, goal = np.array([at[0], LANE_Y, 0.0]), np.array([card["frame"].get_center()[0], LANE_Y, 0.0])
            leave, travel, land = squish_rate_func(smooth, 0.0, 0.25), squish_rate_func(smooth, 0.25, 0.8), squish_rate_func(smooth, 0.8, 1.0)

            def fly(m, alpha):
                m.move_to(origin + (goal - origin) * travel(alpha)).set_opacity(min(1.0, max(0.0, (alpha - 0.22) / 0.12)) * (1.0 - land(alpha)))

            self.remove(*leaving)
            lit = [card["frame"].animate.set_stroke(opacity=1.0), FadeIn(card["static"])] if symbol else []
            self.play(FadeOut(here, rate_func=leave), UpdateFromAlphaFunc(token, fly, rate_func=linear), FadeIn(landed, rate_func=land), *lit, *moving(run_time), run_time=run_time)
            self.remove(token, landed)
            self.add(card["value"])

        columns = {name: VGroup(Rectangle(width=2.36, height=2.79, stroke_width=0, fill_color=colour, fill_opacity=0.16).move_to(np.array([x + 0.6, RULE_Y - 1.395, 0.0])).set_z_index(-2),
                                Line(np.array([x - 0.58, RULE_Y, 0.0]), np.array([x + 1.78, RULE_Y, 0.0]), color=colour, stroke_width=4.0))
                   for name, x, colour in (("winter", X_WINTER, COL_HEAT), ("summer", X_SUMMER, COL_COOL))}

        def light(name=None):
            """💡 Light the table column of the season being named; the house keeps its season."""
            old, state["column"] = state["column"], name
            return [] if old == name else [*([FadeOut(columns[old])] if old else []), *([FadeIn(columns[name])] if name else [])]

        def name_season(name, rt=0.8):
            self.play(*light(name), *air(rt), run_time=rt)

        def count(cell, rt=1.1):
            self.add(*cell["mob"])
            self.play(cell["tracker"].animate.set_value(1.0), *air(rt), run_time=rt)

        still = lambda rt: []
        #endregion

        self.play(LaggedStart(*[FadeIn(f, shift=DOWN * 0.1) for f in frames], lag_ratio=0.1), run_time=1.6)
        self.play(Create(hs["group"]), FadeIn(grounds["neutral"]), run_time=1.6)
        hold_for(self, N, "intro", used=0.3 + 1.6 + 1.6)

        caption = swap_caption(self, caption, subtitle_text(N, "v"))
        wash, filled, fresh = ValueTracker(1.0), ValueTracker(0.0), ValueTracker(0.0)
        volume, renewed = rooms(filled, COL_V), rooms(fresh, COL_N)
        k_v, v_read = reading(lambda k: rf"{label_number(V_NET * k)}\,\mathrm{{m^{{3}}}}", spot, P_WHITE)
        self.add(volume, v_read)
        self.play(filled.animate.set_value(1.0), k_v.animate.set_value(1.0), run_time=2.9)
        send("v", rf"{label_number(V_NET)}\,\mathrm{{m^{{3}}}}", spot, v_read, moving=still)
        hold_for(self, N, "v")

        caption = swap_caption(self, caption, subtitle_text(N, "n"))
        minutes = ValueTracker(0.0)
        clock = tracked_clock(side + UP * 0.62 * s, 0.30, minutes, color=COL_N)
        hour = math_label(r"1\,\mathrm{h}", side + DOWN * 0.14, size=LABEL_FONT_SIZE, color=COL_N)
        self.play(*[FadeOut(w["sash"]) for w in hs["windows"]], *[FadeIn(o) for o in opened], FadeIn(clock["group"]), FadeIn(hour), run_time=0.8)
        self.add(renewed)
        wait(0.6)
        half = (float(hs["level_1"].get_bottom()[1]) - float(hs["y_f"])) / (float(hs["roof_peak"][1]) - 0.17 * s - float(hs["y_f"]))
        rate_src = rf"{label_number(N_RATE, 1)}\,\mathrm{{h^{{-1}}}}"
        rate_lbl = math_label(rate_src, spot, size=BODY_FONT_SIZE, color=COL_N)
        self.play(fresh.animate.set_value(half), minutes.animate.set_value(60.0), *air(3.4), run_time=3.4, rate_func=linear)
        self.play(FadeIn(rate_lbl), *air(0.5), run_time=0.5)
        send("n", rate_src, spot, rate_lbl)
        hold_for(self, N, "n", during=air)

        row1, it1 = _place_row([("vdot", r"\dot{V}", COL_VDOT), (None, "=", None), ("v", "V", COL_V), (None, r"\cdot", None),
                                ("n", "n", COL_N)], Y_ROWS[0], X_FORMULA, size=ROW_SIZE)
        k1, flow_src = ValueTracker(0.0), lambda k: rf"{label_number(V_DOT * k)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}"
        res1 = math_readout(lambda: "=\\;" + flow_src(k1.get_value()), np.array([row1.get_right()[0] + 0.12, Y_ROWS[0], 0.0]), size=ROW_SIZE, color=COL_VDOT, edge="left")
        full1 = math_label("=\\;" + flow_src(1.0), np.array([row1.get_right()[0] + 0.12, Y_ROWS[0], 0.0]), size=ROW_SIZE, color=COL_VDOT, edge="left")
        alias, alias_items = _place_row([(None, "=", None), ("qv", r"q_{v,\mathrm{R}}", COL_VDOT)], Y_ROWS[0], float(full1.get_right()[0]) + 0.14, size=ROW_SIZE)
        caption = carry_caption(self, caption, subtitle_text(N, "vdot"), air)
        self.play(fade_through(stage.transition("ventilation.handoff.summary.vdot-v", source=cards["v"]["sym"], target=it1["v"]), near=0.12), fade_through(stage.transition("ventilation.handoff.summary.vdot-n", source=cards["n"]["sym"], target=it1["n"]), near=0.12),
                  FadeIn(it1["vdot"]), FadeIn(_unkeyed(row1, it1)), FadeOut(clock["group"]), FadeOut(hour), wash.animate.set_value(0.0), *air(1.6), run_time=1.6)
        self.remove(volume, renewed)
        wait(1.4)
        k_flow, flow_read = reading(flow_src, spot, COL_VDOT)
        self.add(res1, flow_read)
        self.play(cards["vdot"]["frame"].animate.set_stroke(opacity=1.0), fade_through(stage.transition("ventilation.handoff.summary.card-vdot", source=it1["vdot"], target=cards["vdot"]["sym"]), near=0.12),
                  FadeIn(cards["vdot"]["name"]), k1.animate.set_value(1.0), k_flow.animate.set_value(1.0), *air(1.2), run_time=1.2)
        wait(0.6)
        send("vdot", flow_src(1.0), spot, flow_read, symbol=False)
        wait(0.4)
        self.play(FadeIn(alias), *air(0.6), run_time=0.6)
        hold_for(self, N, "vdot", during=air)

        #region One cubic metre, taken out of the room
        caption = carry_caption(self, caption, subtitle_text(N, "rho"), air)
        metre, edge = room_metre(hs["storey_height"]), 0.95
        origin = np.array([cx - 0.28 * s, float(hs["level_1"].get_top()[1]) + 0.72 * metre, 0.0])
        cut = Square(side_length=metre, color=P_CYAN, stroke_width=2.4, fill_color=P_CYAN, fill_opacity=0.25).move_to(origin).set_z_index(6)
        front = Square(side_length=edge, color=P_CYAN, stroke_width=2.6, fill_color=P_CYAN, fill_opacity=0.16).move_to(CUBE_AT)
        a, b, c, d = front.get_corner(UL), front.get_corner(UR), front.get_corner(DR), np.array([0.3, 0.2, 0.0])
        sides = VGroup(*[Polygon(*pts, color=P_CYAN, stroke_width=2.0, fill_color=P_CYAN, fill_opacity=0.08) for pts in ((a, b, b + d, a + d), (b, c, c + d, b + d))])
        zoom = VGroup(*[Line(cut.get_corner(k), front.get_corner(k), color=P_CYAN, stroke_width=1.3, stroke_opacity=0.5) for k in (UR, DR)])
        self.play(Create(cut), *air(0.6), run_time=0.6)
        self.play(Create(zoom), FadeIn(front), FadeIn(sides), *air(1.0), run_time=1.0)
        size_lbl = math_label(r"1\,\mathrm{m^{3}}", front.get_center() + DOWN * 0.06, size=LABEL_FONT_SIZE, color=P_WHITE)
        warm_lbl = math_label(r"20\,°\mathrm{C}", front.get_center() + np.array([1.25, -0.06, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        self.play(FadeIn(size_lbl), FadeIn(warm_lbl), *air(0.6), run_time=0.6)
        beside = front.get_center() + np.array([2.5, -0.06, 0.0])
        k_m, m_read = reading(lambda k: rf"{label_number(RHO_AIR * k, 1)}\,\mathrm{{kg}}", beside, COL_RHO)
        self.add(m_read)
        self.play(k_m.animate.set_value(1.0), *air(1.4), run_time=1.4)
        wait(1.0)
        send("rho", rf"{label_number(RHO_AIR, 1)}\,\mathrm{{kg}}", beside, m_read)
        hold_for(self, N, "rho", during=air)

        caption = carry_caption(self, caption, subtitle_text(N, "c"), air)
        coil = VGroup(*[Line(front.get_corner(DL) + np.array([0.1 + 0.25 * i, -0.17, 0.0]), front.get_corner(DL) + np.array([0.25 + 0.25 * i, -0.17, 0.0]), color=P_RED, stroke_width=5) for i in range(4)])
        warm_wash = Square(side_length=edge, stroke_width=0, fill_color=P_RED, fill_opacity=0.0).move_to(front)
        plus_lbl = math_label(r"+1\,\mathrm{K}", front.get_center() + np.array([1.25, -0.42, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        self.add(warm_wash)
        self.play(FadeIn(coil), *air(0.6), run_time=0.6)
        self.play(warm_wash.animate.set_fill(P_RED, opacity=0.38), FadeIn(plus_lbl), ripples([coil.get_center()], r_max=0.4, cycles=1.6, color=P_RED), *air(2.0), run_time=2.0)
        k_c, c_read = reading(lambda k: rf"{label_number(C_LUFT * k, 2)}\,\mathrm{{Wh}}", beside, COL_C)
        wait(1.4)
        self.add(c_read)
        self.play(k_c.animate.set_value(1.0), *air(1.6), run_time=1.6)
        wait(0.4)
        send("c", rf"{label_number(C_LUFT, 2)}\,\mathrm{{Wh}}", beside, c_read)
        hold_for(self, N, "c", during=air)
        #endregion

        caption = carry_caption(self, caption, subtitle_text(N, "dt"), air)
        self.play(FadeOut(VGroup(cut, zoom, front, sides, size_lbl, warm_lbl, coil, warm_wash, plus_lbl)), *air(0.5), run_time=0.5)
        turn("winter", 1.0)
        wait(2.4)
        difference = lambda value: (lambda k: rf"{label_number(value * k)}\,\mathrm{{K}}")
        k_dw, dt_read = reading(difference(DT_WINTER), side, COL_DT)
        self.add(dt_read)
        self.play(k_dw.animate.set_value(1.0), *air(1.4), run_time=1.4)
        wait(1.0)
        self.remove(dt_read)
        turn("summer")
        dt_summer = math_label(rf"{label_number(DT_SUMMER)}\,\mathrm{{K}}", side, size=BODY_FONT_SIZE, color=COL_DT)
        self.play(FadeIn(dt_summer), *air(0.5), run_time=0.5)
        send("dt", rf"{label_number(DT_WINTER)}\,/\,{label_number(DT_SUMMER)}\,\mathrm{{K}}", side, dt_summer, place=rf"{label_number(DT_SUMMER)}\,\mathrm{{K}}")
        hold_for(self, N, "dt", during=air)

        row2, it2 = _place_row([("q", r"\dot{Q}_{\mathrm{V,sens}}", P_WHITE), (None, "=", None), ("vdot", r"\dot{V}", COL_VDOT),
                                (None, r"\cdot", None), ("c", r"c_{\mathrm{Luft}}", COL_C), (None, r"\cdot", None),
                                ("dt", r"\Delta\theta", COL_DT)], Y_ROWS[1], X_FORMULA, size=ROW_SIZE)
        sens_w, sens_s = result(Y_ROWS[1], (COL_SENS, COL_SENS), [(Q_WINTER, COL_SENS, 0.8)], [(Q_SUMMER, COL_SENS, 0.8)])
        caption = carry_caption(self, caption, subtitle_text(N, "sens"), air)
        self.play(*[fade_through(stage.transition(f"ventilation.handoff.summary.sens-{k}", source=cards[k]["sym"], target=it2[k]), near=0.12) for k in ("vdot", "c", "dt")], FadeIn(it2["q"]),
                  FadeIn(_unkeyed(row2, it2)), FadeIn(rule), FadeIn(head_w), FadeIn(head_s), *air(1.8), run_time=1.8)
        wait(3.4)
        turn("winter", 0.8, *light("winter"))
        count(sens_w)
        name_season("summer")
        count(sens_s)
        hold_for(self, N, "sens", during=air)

        caption = carry_caption(self, caption, subtitle_text(N, "dx"), air)
        state["wet"] = True
        name_season(None)
        wait(3.0)
        moisture = lambda value: (lambda k: rf"{label_number(value * k, 1)}\,\frac{{\mathrm{{g}}}}{{\mathrm{{kg}}}}")
        k_xw, dx_read = reading(moisture(DX_WINTER_GKG), side, COL_DX)
        self.add(dx_read)
        self.play(k_xw.animate.set_value(1.0), *air(1.4), run_time=1.4)
        wait(1.0)
        self.remove(dx_read)
        turn("summer")
        k_xs, dx_summer = reading(moisture(DX_SUMMER_GKG), side, COL_DX)
        self.add(dx_summer)
        self.play(k_xs.animate.set_value(1.0), *air(1.0), run_time=1.0)
        send("dx", rf"{label_number(DX_WINTER_GKG, 1)}\,/\,{label_number(DX_SUMMER_GKG, 1)}\,\frac{{\mathrm{{g}}}}{{\mathrm{{kg}}}}", side, dx_summer, place=moisture(DX_SUMMER_GKG)(1.0))
        hold_for(self, N, "dx", during=air)

        #region One kilogram of vapour condenses
        caption = carry_caption(self, caption, subtitle_text(N, "r0"), air)
        mist = droplets(MIST_AT, n=16, spread=(0.55, 0.36), seed=5, color=COL_DX)
        drop_c = MIST_AT + RIGHT * 2.0
        drop = VMobject(color=COL_DX, stroke_width=2.4, fill_color=COL_DX, fill_opacity=0.75).set_points_smoothly([drop_c + np.array(p) for p in ((0.0, 0.34, 0.0), (0.2, 0.0, 0.0), (0.15, -0.22, 0.0), (0.0, -0.29, 0.0), (-0.15, -0.22, 0.0), (-0.2, 0.0, 0.0), (0.0, 0.34, 0.0))])
        kilo = math_label(r"1\,\mathrm{kg}", MIST_AT + DOWN * 0.72, size=LABEL_FONT_SIZE, color=COL_DX)
        kilo_drop = math_label(r"1\,\mathrm{kg}", drop_c + DOWN * 0.72, size=LABEL_FONT_SIZE, color=COL_DX)
        self.play(FadeIn(mist), FadeIn(kilo), *air(0.8), run_time=0.8)
        wait(0.8)
        self.play(*[m.animate.move_to(drop_c + 0.18 * (m.get_center() - MIST_AT)) for m in mist], FadeOut(kilo), *air(1.6), run_time=1.6)
        self.play(FadeIn(drop), FadeOut(mist), FadeIn(kilo_drop), *air(0.5), run_time=0.5)
        heat_at = drop_c + np.array([1.45, -0.06, 0.0])
        k_r, r_read = reading(lambda k: rf"{label_number(R_KJKG * k)}\,\mathrm{{kJ}}", heat_at, COL_R0)
        self.add(r_read)
        self.play(k_r.animate.set_value(1.0), ripples([drop_c], r_max=0.62, cycles=1.6, color=COL_R0), *air(2.0), run_time=2.0)
        send("r0", rf"{label_number(R_KJKG)}\,\mathrm{{kJ}}", heat_at, r_read)
        hold_for(self, N, "r0", during=air)
        #endregion

        row3, it3 = _place_row([("q", r"\dot{Q}_{\mathrm{V,lat}}", P_WHITE), (None, "=", None), ("rho", r"\rho", COL_RHO), (None, r"\cdot", None), ("r0", "r", COL_R0),
                                (None, r"\cdot", None), ("dx", r"\Delta x", COL_DX), (None, r"\cdot", None), ("vdot", r"q_{v,\mathrm{R}}", COL_VDOT)], Y_ROWS[2], X_FORMULA, size=ROW_SIZE)
        lat_w, lat_s = result(Y_ROWS[2], (COL_DX, COL_DX), [(Q_LAT_WINTER, COL_DX, 0.8)], [(Q_LAT_SUMMER, COL_DX, 0.8)])
        caption = carry_caption(self, caption, subtitle_text(N, "lat"), air)
        self.play(FadeOut(drop), FadeOut(kilo_drop), *air(0.4), run_time=0.4)
        sources = {"vdot": alias_items["qv"], "rho": cards["rho"]["sym"], "r0": cards["r0"]["sym"], "dx": cards["dx"]["sym"]}
        self.play(*[fade_through(stage.transition(f"ventilation.handoff.summary.lat-{k}", source=sources[k], target=it3[k]), near=0.12) for k in ("vdot", "rho", "r0", "dx")], FadeIn(it3["q"]),
                  FadeIn(_unkeyed(row3, it3)), *air(1.8), run_time=1.8)
        wait(2.2)
        name_season("winter")
        count(lat_w, 1.0)
        name_season("summer")
        count(lat_s, 1.0)
        hold_for(self, N, "lat", during=air)

        row4, it4 = _place_row([("q", r"\dot{Q}_{\mathrm{V}}", P_WHITE), (None, "=", None), ("sens", r"\dot{Q}_{\mathrm{V,sens}}", P_WHITE),
                                (None, "+", None), ("lat", r"\dot{Q}_{\mathrm{V,lat}}", P_WHITE)], Y_ROWS[3], X_FORMULA, size=ROW_SIZE)
        sum_w, sum_s = result(Y_ROWS[3], (COL_HEAT, COL_COOL), [(Q_WINTER, COL_SENS, 0.8), (Q_LAT_WINTER, COL_DX, 0.8)], [(Q_SUMMER, COL_SENS, 0.8), (Q_LAT_SUMMER, COL_DX, 0.8)])
        caption = carry_caption(self, caption, subtitle_text(N, "sum"), air)
        self.play(FadeIn(row4), *air(1.2), run_time=1.2)
        wait(2.8)
        name_season("winter")
        count(sum_w, 1.4)
        name_season("summer")
        count(sum_s, 1.4)
        hold_for(self, N, "sum", during=air)

        caption = carry_caption(self, caption, subtitle_text(N, "eta"), air)
        state["wet"] = False
        turn("winter", 0.8, *light())
        indoor = tags["winter"][0]
        self.play(*[FadeOut(o) for o in opened], *[FadeIn(w["sash"]) for w in hs["windows"]], FadeOut(indoor), run_time=0.6)
        self.play(FadeIn(recovery["group"]), run_time=0.8)
        state["mode"] = "unit"
        wait(0.6)
        k_eta, eta_read = reading(lambda k: label_number(ETA_WRG * k, 1), side, COL_ETA)
        self.add(eta_read)
        self.play(k_eta.animate.set_value(1.0), *air(1.2), run_time=1.2)
        send("eta", label_number(ETA_WRG, 1), side, eta_read, run_time=1.8)
        hold_for(self, N, "eta", during=air)

        row5, it5 = _place_row([("q", r"\dot{Q}_{\mathrm{V,WRG}}", P_WHITE), (None, "=", None),
                                (None, r"\dot{Q}_{\mathrm{V,sens}}", P_WHITE), (None, r"\cdot", None),
                                ("eta", r"(1-\eta_{\mathrm{WRG}})", COL_ETA), (None, "+", None),
                                (None, r"\dot{Q}_{\mathrm{V,lat}}", P_WHITE)], Y_ROWS[4], X_FORMULA, size=ROW_SIZE)
        wrg_w, wrg_s = result(Y_ROWS[4], (COL_HEAT, COL_COOL), [(Q_WINTER_WRG, COL_SENS, 0.8), (Q_LAT_WINTER, COL_DX, 0.8)], [(Q_SUMMER_WRG, COL_SENS, 0.8), (Q_LAT_SUMMER, COL_DX, 0.8)])
        caption = carry_caption(self, caption, subtitle_text(N, "wrg"), air)
        self.play(fade_through(stage.transition("ventilation.handoff.summary.wrg-eta", source=cards["eta"]["sym"], target=it5["eta"]), near=0.12), FadeIn(it5["q"]), FadeIn(_unkeyed(row5, it5)),
                  *air(1.8), run_time=1.8)
        name_season("winter")
        wait(0.8)
        count(wrg_w, 1.6)
        wait(0.8)
        name_season("summer")
        wait(2.4)
        count(wrg_s, 1.6)
        hold_for(self, N, "wrg", during=air)

        ring_sens = SurroundingRectangle(sens_w["read"], color=COL_HEAT, buff=0.06, corner_radius=0, stroke_width=3)
        ring_lat = DashedVMobject(SurroundingRectangle(lat_w["read"], color=COL_DX, buff=0.06, corner_radius=0, stroke_width=3), num_dashes=24)
        caption = carry_caption(self, caption, subtitle_text(N, "conv"), air)
        name_season("winter")
        wait(0.8)
        self.play(Create(ring_sens), *air(1.0), run_time=1.0)
        wait(2.0)
        self.play(Create(ring_lat), *air(1.0), run_time=1.0)
        hold_for(self, N, "conv", during=air)

        rings_sum = VGroup(*[SurroundingRectangle(cell["read"], color=COL_COOL, buff=0.06, corner_radius=0, stroke_width=3) for cell in (sum_s, wrg_s)])
        caption = carry_caption(self, caption, subtitle_text(N, "close"), air)
        self.play(FadeOut(ring_lat), *air(0.6), run_time=0.6)
        wait(1.0)
        self.play(Indicate(ring_sens, color=COL_HEAT, scale_factor=1.12), *air(1.2), run_time=1.2)
        name_season("summer")
        self.play(Create(rings_sum), *air(1.2), run_time=1.2)
        hold_for(self, N, "close", during=air)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.6)

#endregion


#region Beat 2 – Übergabe an Heizung und Kühltechnik

HOUSE_AT, HOUSE_SCALE = np.array([0.0, -0.30, 0.0]), 0.92
BAR_UNIT = 0.00128
X_BAR_W, X_BAR_S = -2.95, 2.75
X_COL_W, X_COL_S = -6.70, 3.32
Y_HAND = 2.12
ROW_Y = (1.30, 0.80, 0.30, -0.20, -0.70, -1.20)
Y_CHAIN = -2.16


class Beat2_UebergabeHeizungKuehlung(Scene):
    NARRATION = [
        ("intro",
         "Let us look at the hand-over on the house. It is ventilated all year, with one airflow but two different calculations.",
         "Sehen wir uns die Übergabe am Haus an. Gelüftet wird das ganze Jahr, mit einem Luftstrom, aber zwei verschiedenen Rechnungen."),
        ("winter",
         r"On the example winter day $\Delta\theta = 20\,\mathrm{K}$. The exhaust air carries out $1500\,\mathrm{W}$ of sensible heat, and with the moisture another $770\,\mathrm{W}$ latent.",
         r"Am Beispiel-Wintertag ist $\Delta\theta = 20\,\mathrm{K}$. Die Abluft trägt $1500\,\mathrm{W}$ fühlbare Wärme hinaus, und mit der Feuchte noch $770\,\mathrm{W}$ latent."),
        ("heizung",
         r"Heating takes the sensible flow of this as the ventilation term $\dot{Q}_V$ of its load. By convention the latent one does not count.",
         r"Die Heizung übernimmt davon den fühlbaren Strom als Lüftungsterm $\dot{Q}_V$ ihrer Heizlast. Der latente zählt nach Konvention nicht."),
        ("wrg_winter",
         r"If we recover heat, this bar shrinks: of the sensible part only $300\,\mathrm{W}$ then remain to be covered.",
         r"Gewinnen wir Wärme zurück, schrumpft dieser Balken: Vom fühlbaren Teil sind dann nur noch $300\,\mathrm{W}$ zu decken."),
        ("summer",
         r"In summer the direction reverses: $450\,\mathrm{W}$ of sensible heat come in, and with the moisture another $810\,\mathrm{W}$ latent.",
         r"Im Sommer kehrt sich die Richtung um: $450\,\mathrm{W}$ fühlbare Wärme kommen herein, und mit der Feuchte zusätzlich $810\,\mathrm{W}$ latent."),
        ("kuehlung",
         r"Cooling technology takes both parts as ventilation load, together $\dot{Q}_V = 1260\,\mathrm{W}$. The airflow also sizes its system.",
         r"Die Kühltechnik übernimmt beide Anteile als Lüftungslast, zusammen $\dot{Q}_V = 1260\,\mathrm{W}$. Außerdem dimensioniert der Luftstrom ihre Anlage."),
        ("extras",
         r"Two things relieve it: night ventilation discharges the storage mass, and cold recovery cuts the sensible part from $450\,\mathrm{W}$ to $90\,\mathrm{W}$.",
         r"Zwei Dinge entlasten sie dabei: Nachtlüftung entlädt die Speichermasse, und Kälterückgewinnung senkt den fühlbaren Anteil von $450\,\mathrm{W}$ auf $90\,\mathrm{W}$."),
        ("serie",
         "That completes ventilation. Heating and cooling technology follow, and in the end the energy balance closes the series.",
         "Damit ist die Lüftung erklärt. Es folgen die Heizung und die Kühltechnik, und am Ende schließt die Energiebilanz die Serie."),
    ]
    TOPIC_ENDS = ("wrg_winter", "kuehlung")

    def construct(self):
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("What heating and cooling technology take over", "Was Heizung und Kühltechnik übernehmen"))
        din = _din_ref(_references.cite("din-en-12831-1", "vdi-2078"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        hs = house_section(HOUSE_AT, scale=HOUSE_SCALE)
        hs["group"].add(furnish_house(hs)["group"])
        ground = house_ground(hs, summer=False, snow=False, left=float(hs["bottom_left"][0]) - 0.45, right=float(hs["bottom_right"][0]) + 0.45)
        base_y = float(hs["bottom_left"][1])
        lo_win, up_win = hs["windows"]
        x_w = float(lo_win["x"])
        y_lo, y_up = float(lo_win["center"][1]), float(up_win["center"][1])
        f = HOUSE_SCALE / 0.62
        # Single-sided airing: air enters low through each open window, turns in front of the occupants and leaves high.
        circuit = [smooth_path([np.array([x_w + dx * f, y + dy * f, 0.0]) for dx, dy in (
            (-0.55, -0.20), (-0.10, -0.15), (0.34, -0.16), (0.58, 0.0), (0.34, 0.15), (-0.10, 0.14), (-0.55, 0.20))])
            for y in (y_lo, y_up)]
        guides = flow_guides(circuit, VENT_BLUE, opacity=0.22)

        recovery, state = _recovery_unit(hs, HOUSE_SCALE), {"mode": "window"}
        sky = np.array([-1.72, 1.64, 0.0])
        sun, moon = sun_glyph(sky).scale(0.3), moon_glyph(sky).scale(0.8)

        def breeze(season):
            colours = {"neutral": (VENT_BLUE, VENT_BLUE), "winter": (P_BLUE, COL_HEAT), "summer": (P_RED, COL_COOL), "night": (P_BLUE, P_ORANGE)}[season]

            def build(rt):
                if state["mode"] == "unit":
                    return recovery["flows"](season, rt)
                return [_streams([(circuit, *colours)], rt, speed=0.35, waves=5)]
            return build

        winter = _bar_stack(X_BAR_W, base_y, [COL_SENS, COL_SENS, COL_DX], unit=BAR_UNIT, opacities=[0.8, 0.22, 0.8])
        summer = _bar_stack(X_BAR_S, base_y, [COL_SENS, COL_SENS, COL_DX], unit=BAR_UNIT, opacities=[0.8, 0.22, 0.8])
        w0, w1, w2 = winter["values"]
        s0, s1, s2 = summer["values"]
        bases = [VGroup(Line(np.array([x - 0.42, base_y, 0.0]), np.array([x + 0.42, base_y, 0.0]), color=P_WHITE, stroke_width=2.2),
                        body_text(name, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([x, base_y - 0.26, 0.0])))
                 for x, name, color in ((X_BAR_W, tr("Winter", "Winter"), COL_HEAT), (X_BAR_S, tr("Summer", "Sommer"), COL_COOL))]

        hand_w = _hand_over(tr("→ Heating:", "→ Heizung:"), r"\dot{Q}_{\mathrm{V,sens}}", COL_HEAT).move_to(np.array([X_COL_W + 1.55, Y_HAND, 0.0]))
        hand_s = _hand_over(tr("→ Cooling:", "→ Kühltechnik:"), r"\dot{Q}_{\mathrm{V}}", COL_COOL).move_to(np.array([X_COL_S + 1.55, Y_HAND, 0.0]))
        hand_w.align_to(np.array([X_COL_W, 0.0, 0.0]), LEFT)
        hand_s.align_to(np.array([X_COL_S, 0.0, 0.0]), LEFT)

        def row(src, y, x_left, color, *, size: float = 25):
            return math_label(src, np.array([x_left, y, 0.0]), size=size, color=color, edge="left")

        def live(fn, y, x_left, color, *, size: float = 25):
            return math_readout(fn, np.array([x_left, y, 0.0]), size=size, color=color, edge="left")

        w_dt = row(r"\Delta\theta=20\,\mathrm{K}", ROW_Y[0], X_COL_W, COL_DT)
        w_flow = live(lambda: rf"\dot{{Q}}_{{\mathrm{{V,sens}}}}={label_number(w0.get_value() + w1.get_value())}\,\mathrm{{W}}",
                      ROW_Y[1], X_COL_W, COL_SENS)
        w_lat = live(lambda: rf"\dot{{Q}}_{{\mathrm{{V,lat}}}}={label_number(w2.get_value())}\,\mathrm{{W}}", ROW_Y[2], X_COL_W, COL_DX)
        w_term = row(tr(r"\text{heating load: only}\;\dot{Q}_{\mathrm{V,sens}}", r"\text{Heizlast: nur}\;\dot{Q}_{\mathrm{V,sens}}"), ROW_Y[3], X_COL_W, P_WHITE)
        w_wrg = live(lambda: tr(rf"\text{{with HRV:}}\;{label_number(w0.get_value())}\,\mathrm{{W}}", rf"\text{{mit WRG:}}\;{label_number(w0.get_value())}\,\mathrm{{W}}"), ROW_Y[4], X_COL_W, COL_ETA)

        s_dt = row(r"\Delta\theta=6\,\mathrm{K}", ROW_Y[0], X_COL_S, COL_DT)
        s_sens = live(lambda: rf"\dot{{Q}}_{{\mathrm{{V,sens}}}}={label_number(s0.get_value() + s1.get_value())}\,\mathrm{{W}}",
                      ROW_Y[1], X_COL_S, COL_SENS)
        s_lat = live(lambda: rf"\dot{{Q}}_{{\mathrm{{V,lat}}}}={label_number(s2.get_value())}\,\mathrm{{W}}", ROW_Y[2], X_COL_S, COL_DX)
        s_sum = row(rf"\dot{{Q}}_{{\mathrm{{V}}}}={label_number(Q_SUM_SUMMER)}\,\mathrm{{W}}", ROW_Y[3], X_COL_S, P_WHITE)
        s_air = row(tr(r"\text{Design:}\;q_{v,\mathrm{R}}=0.061\,\frac{\mathrm{m^{3}}}{\mathrm{s}}", r"\text{Auslegung:}\;q_{v,\mathrm{R}}=0{,}061\,\frac{\mathrm{m^{3}}}{\mathrm{s}}"), ROW_Y[4], X_COL_S, COL_VDOT, size=20)
        s_rec = live(lambda: tr(rf"\text{{with HRV:}}\;{label_number(s0.get_value())}\,\mathrm{{W}}", rf"\text{{mit WRG:}}\;{label_number(s0.get_value())}\,\mathrm{{W}}"),
                     ROW_Y[5], X_COL_S, COL_ETA)
        mass = VGroup(*[slab.copy().set_fill(COL_COOL, opacity=0.75).set_stroke(COL_COOL, width=2.0, opacity=1.0).set_z_index(3) for slab in (hs["level_1"], hs["floor"])])
        mass_tag = body_text(tr("Storage mass", "Speichermasse"), font_size=LABEL_FONT_SIZE, color=COL_COOL)
        mass_tag.move_to(np.array([0.0, base_y - 0.42, 0.0]))

        self.play(Create(hs["group"]), FadeIn(ground), run_time=1.2)
        opened = [window_opening(w).set_z_index(w["group"].z_index) for w in hs["windows"]]

        def windows(shut):
            closed = [w["sash"] for w in hs["windows"]]
            return [*[FadeOut(m) for m in (opened if shut else closed)], *[FadeIn(m) for m in (closed if shut else opened)]]

        self.play(*windows(False), FadeIn(guides), run_time=0.8)
        self.play(*breeze("neutral")(1.0), run_time=1.0)
        hold_for(self, N, "intro", used=0.3 + 1.2 + 0.8 + 1.0, during=breeze("neutral"))

        caption = carry_caption(self, caption, subtitle_text(N, "winter"), breeze("neutral"))
        self.play(FadeIn(hand_w), FadeIn(w_dt), FadeIn(bases[0]), *breeze("winter")(1.6), run_time=1.6)
        self.play(*breeze("winter")(2.4), run_time=2.4)
        self.add(winter["mob"], w_flow)
        self.play(w0.animate.set_value(Q_WINTER), *breeze("winter")(2.0), run_time=2.0)
        self.play(*breeze("winter")(2.0), run_time=2.0)
        self.add(w_lat)
        self.play(w2.animate.set_value(Q_LAT_WINTER), *breeze("winter")(1.4), run_time=1.4)
        hold_for(self, N, "winter", during=breeze("winter"))

        caption = carry_caption(self, caption, subtitle_text(N, "heizung"), breeze("winter"))
        ring = SurroundingRectangle(hand_w, color=COL_HEAT, buff=_theme_module.UI_SPACING, corner_radius=0, stroke_width=3)
        self.play(Create(ring), FadeIn(w_term), *breeze("winter")(0.8), run_time=0.8)
        hold_for(self, N, "heizung", during=breeze("winter"))

        caption = carry_caption(self, caption, subtitle_text(N, "wrg_winter"), breeze("winter"))
        self.play(FadeOut(ring), *windows(True), run_time=0.6)
        self.play(FadeIn(recovery["group"]), run_time=0.6)
        state["mode"] = "unit"
        self.play(*breeze("winter")(0.8), run_time=0.8)
        self.add(w_wrg)
        self.play(w0.animate.set_value(Q_WINTER_WRG), w1.animate.set_value(Q_WINTER - Q_WINTER_WRG),
                  *breeze("winter")(1.6), run_time=1.6)
        hold_for(self, N, "wrg_winter", during=breeze("winter"))

        caption = carry_caption(self, caption, subtitle_text(N, "summer"), breeze("winter"))
        state["mode"] = "window"
        self.play(FadeOut(recovery["group"]), *windows(False), FadeIn(sun), run_time=0.7)
        self.play(FadeIn(hand_s), FadeIn(s_dt), FadeIn(bases[1]), *breeze("summer")(0.7), run_time=0.7)
        self.play(*breeze("summer")(0.6), run_time=0.6)
        self.add(summer["mob"], s_sens)
        self.play(s0.animate.set_value(Q_SUMMER), *breeze("summer")(1.8), run_time=1.8)
        self.play(*breeze("summer")(1.2), run_time=1.2)
        self.add(s_lat)
        self.play(s2.animate.set_value(Q_LAT_SUMMER), *breeze("summer")(1.4), run_time=1.4)
        hold_for(self, N, "summer", during=breeze("summer"))

        caption = carry_caption(self, caption, subtitle_text(N, "kuehlung"), breeze("summer"))
        ring = SurroundingRectangle(hand_s, color=COL_COOL, buff=_theme_module.UI_SPACING, corner_radius=0, stroke_width=3)
        self.play(Create(ring), *breeze("summer")(0.8), run_time=0.8)
        self.play(*breeze("summer")(2.8), run_time=2.8)
        self.play(FadeIn(s_sum), *breeze("summer")(0.8), run_time=0.8)
        self.play(*breeze("summer")(2.6), run_time=2.6)
        self.play(FadeIn(s_air), *breeze("summer")(0.8), run_time=0.8)
        hold_for(self, N, "kuehlung", during=breeze("summer"))

        caption = carry_caption(self, caption, subtitle_text(N, "extras"), breeze("summer"))
        self.play(FadeOut(ring), *breeze("summer")(0.6), run_time=0.6)
        self.play(*breeze("summer")(0.8), run_time=0.8)
        self.play(FadeOut(sun), FadeIn(moon), *breeze("night")(0.6), run_time=0.6)
        self.play(FadeIn(mass), FadeIn(mass_tag), *breeze("night")(0.8), run_time=0.8)
        self.play(*breeze("night")(1.2), run_time=1.2)
        self.play(FadeOut(moon), FadeOut(mass), FadeOut(mass_tag), FadeIn(sun), *windows(True), run_time=0.5)
        self.play(FadeIn(recovery["group"]), run_time=0.5)
        state["mode"] = "unit"
        self.add(s_rec)
        self.play(s0.animate.set_value(Q_SUMMER_WRG), s1.animate.set_value(Q_SUMMER - Q_SUMMER_WRG), *breeze("summer")(1.6),
                  run_time=1.6)
        hold_for(self, N, "extras", during=breeze("summer"))

        chips, arrows = _series_chain(Y_CHAIN)
        caption = carry_caption(self, caption, subtitle_text(N, "serie"), breeze("summer"))
        self.play(LaggedStart(*[FadeIn(c, shift=RIGHT * 0.1) for c in chips], lag_ratio=0.2),
                  LaggedStart(*[FadeIn(a) for a in arrows], lag_ratio=0.2), run_time=1.6)
        dims = [a for i, c in enumerate(chips) if i != 1 for a in dim_chip(c, 0.55)]
        self.play(*dims, chips[1][0].animate.set_fill(VENT_BLUE, opacity=0.22).set_stroke(width=3.2), *breeze("summer")(1.0),
                  run_time=1.0)
        hold_for(self, N, "serie", during=breeze("summer"))

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.6)

#endregion
