"""🔥 Heating Module 3 — Lüftung im Winter (bridge to the Lüftung video).

Ventilation is explained once, season-neutral, in ``tutorial/energy/demand/2_ventilation``. This module plugs the
winter into it with one short reminder: the airflow V · n (Lüftung Kapitel 2), c_Luft and Δθ = 20 K (Kapitel 3) give
the ventilation load Q̇_V = V · n · c_Luft · Δθ ≈ 1500 W, which stands next to the transmission load Q̇_T ≈ 2300 W of Modul 2; a heat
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
meter = _manim_module.meter
set_meter = _manim_module.set_meter
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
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
TITLE_DE = "Modul 3: Lüftung im Winter"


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


def _open_window(window, *, run_time: float = 1.0):
    """🚪 Swing the sash of a house window open: every part of the sash interpolates from its closed to its open pose, so the casement visibly turns into the room.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html
    """
    sash, goal = window["sash"], window_opening(window)
    closed = sash.copy()
    sash.align_data(goal)
    closed.align_data(goal)
    return UpdateFromAlphaFunc(sash, lambda m, alpha: [part.interpolate(a, b, alpha) for part, a, b in zip(m.get_family(), closed.get_family(), goal.get_family())],
                               run_time=run_time)


def _window_loop(window, floor: float, ceiling: float, house, reach: float, dy: float):
    """🪁 Single-sided winter ventilation of one storey through its open window: cold outside air enters low, sinks to the floor, warms, rises and leaves high, all within ``reach`` of the left wall so the furnished right side of the room stays clear.

    https://www.detail.de/de_en/fenster
    """
    metre = room_metre(house["storey_height"])
    sill, lintel, x_in = window["sill"], window["lintel"], float(house["x_l"])
    x_out, span, run = x_in - float(house["wall"]), lintel - sill, 1.7 * metre * 2.0 * reach
    points = [(x_out - 0.9, sill + 0.14 * span), (x_out - 0.1, sill + 0.1 * span), (x_in + 0.3, sill + 0.05 * span),
              (x_in + 0.65, floor + 0.2), (x_in + 0.55 * run, floor + 0.07), (x_in + run, floor + 0.4),
              (x_in + 0.95 * run, (floor + ceiling) / 2), (x_in + 0.65 * run, ceiling - 0.2), (x_in + 0.35, ceiling - 0.2),
              (x_in + 0.2, lintel - 0.1 * span), (x_out - 0.1, lintel - 0.14 * span), (x_out - 0.9, lintel + 0.12 * span)]
    return smooth_path([np.array([x, y + dy, 0.0]) for x, y in points])
#endregion


#region Running example
# 🧮 One house, one set of numbers. V, n and V̇ come from the Lüftung video (Kapitel 2), c_Luft and Δθ from Kapitel 3,
# η_WRG from Kapitel 5; Q̇_T is the transmission load of Modul 2. All values come from the shared running example.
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


#region Back-link chip
def _backlink(origin: str, src: str | None = None, *, color: str = VENT_BLUE):
    """🔗 Chip that names where a reused value comes from — a Lüftung chapter or Modul 2; a typeset quantity is optional."""
    parts = VGroup(body_text(f"← {origin}" + (":" if src else ""), font_size=LABEL_FONT_SIZE, color=color))
    if src:
        parts.add(math_label(src, size=LABEL_FONT_SIZE + 1, color=color))
    parts.arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(parts, color=color)


def _outlook_chip(text: str, *, color: str = VENT_BLUE):
    """➡️ Chip that points forward to a chapter of the Lüftung video."""
    label = body_text(text, font_size=LABEL_FONT_SIZE, color=color)
    return window_chip(label, color=color)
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


#region Beat1 – Ventilation in winter
class Beat1_LueftungImWinter(Scene):
    """🌬️ Q̇_V = V · n · c_Luft · Δθ ≈ 1500 W next to Q̇_T ≈ 2300 W, then ·(1 − η_WRG) ≈ 300 W."""

    NARRATION = [
        ("intro",
         "In winter the house loses heat on two paths: through the envelope and with the air that ventilation exchanges.",
         "Im Winter verliert das Haus Wärme auf zwei Wegen: durch die Hülle und mit der Luft, die die Lüftung austauscht."),
        ("formula",
         r"The ventilation heat flow, as a load at the room, is $\dot{Q}_{\mathrm{V}} = V \cdot n \cdot c_{\mathrm{Luft}} \cdot \Delta\theta$.",
         r"Der Lüftungswärmestrom, als Last am Raum, ist $\dot{Q}_{\mathrm{V}} = V \cdot n \cdot c_{\mathrm{Luft}} \cdot \Delta\theta$."),
        ("recap",
         r"A short reminder: $\dot{V} = V \cdot n = 220\,\mathrm{m^{3}/h}$, $c_{\mathrm{Luft}} = 0.34\,\mathrm{Wh/(m^{3}K)}$ and $\Delta\theta = 20\,\mathrm{K}$ in winter — about $1500\,\mathrm{W}$.",
         r"Kurz zur Erinnerung: $\dot{V} = V \cdot n = 220\,\mathrm{m^{3}/h}$, $c_{\mathrm{Luft}} = 0{,}34\,\mathrm{Wh/(m^{3}K)}$ und im Winter $\Delta\theta = 20\,\mathrm{K}$ — rund $1500\,\mathrm{W}$."),
        ("bars",
         r"Next to the transmission load $\dot{Q}_{\mathrm{T}} \approx 2300\,\mathrm{W}$ from module 2, ventilation adds $\dot{Q}_{\mathrm{V}} \approx 1500\,\mathrm{W}$: together $3800\,\mathrm{W}$.",
         r"Neben der Transmissionslast $\dot{Q}_{\mathrm{T}} \approx 2300\,\mathrm{W}$ aus Modul 2 kommt $\dot{Q}_{\mathrm{V}} \approx 1500\,\mathrm{W}$ Lüftung hinzu: zusammen $3800\,\mathrm{W}$."),
        ("wrg",
         r"With heat recovery $\eta_{\mathrm{WRG}} = 0.8$ from chapter 5 only $300\,\mathrm{W}$ remain.",
         r"Mit Wärmerückgewinnung $\eta_{\mathrm{WRG}} = 0{,}8$ aus Kapitel 5 bleiben nur $300\,\mathrm{W}$."),
        ("link",
         "Purge or tilted window and the system comparison stay in the ventilation video.",
         "Stoß- oder Kipplüftung und der Anlagenvergleich bleiben im Lüftungsvideo."),
    ]

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Ventilation loss in winter", "Lüftungsverlust im Winter"))
        din = _din_ref(_references.cite("din-en-12831-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        #region winter house
        hs = house_section(np.array([-4.4, -0.05, 0.0]), scale=1.1)
        furniture = furnish_house(hs, rate=1.0)["group"]
        for w in hs["windows"]:
            emphasize_casement(w, color=PASTEL_CYAN)
        bl, br, tl = hs["bottom_left"], hs["bottom_right"], hs["top_left"]
        t = 0.08
        air = Polygon(bl + RIGHT * t + UP * 0.02, br + LEFT * t + UP * 0.02, hs["top_right"] + LEFT * t + DOWN * 0.06,
                      hs["roof_peak"] + DOWN * 0.14, tl + RIGHT * t + DOWN * 0.06,
                      stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.0).set_z_index(-1)
        low, high = hs["windows"]
        storeys = ((low, hs["y_f"], float(hs["level_1"].get_bottom()[1])), (high, float(hs["level_1"].get_top()[1]), hs["y_c"]))
        flow = [_window_loop(w, floor, ceiling, hs, reach, dy) for w, floor, ceiling in storeys for reach, dy in ((1.0, 0.0), (0.82, 0.05))]
        slide = 4.4
        for path in flow:
            path.set_stroke(opacity=0)
        th_i = math_label(r"\theta_{\mathrm{i}} = 20\,°\mathrm{C}", np.array([-4.4, 1.82, 0.0]), size=LABEL_FONT_SIZE + 1,
                          color=PASTEL_RED)
        th_e = math_label(r"\theta_{\mathrm{e}} = 0\,°\mathrm{C}", np.array([-6.2, 2.3, 0.0]), size=LABEL_FONT_SIZE + 3,
                          color=PASTEL_BLUE)
        stage_group = VGroup(hs["group"], furniture, air, th_i, th_e, *flow)
        stage_group.shift(RIGHT * slide)
        guides = VGroup(flow_guides(flow[::2], PASTEL_BLUE, opacity=0.22, visible=False))

        def breeze(rt, waves=13):
            return [_streams([(flow, PASTEL_BLUE, PASTEL_ORANGE)], rt, speed=0.35, waves=waves, radius=0.07)]

        self.play(Create(hs["group"]), run_time=1.4)
        self.add(air)
        self.play(FadeIn(furniture), *[_open_window(w) for w in hs["windows"]], FadeIn(guides), FadeIn(th_i), FadeIn(th_e),
                  air.animate.set_fill(PASTEL_ORANGE, opacity=0.12), *breeze(1.0), run_time=1.0)
        hold_for(self, N, "intro", used=0.3 + 1.4 + 1.0, during=breeze)
        #endregion

        #region formula
        caption = swap_caption(self, caption, subtitle_text(N, "formula"))
        parts = [
            ("phi", r"\dot{Q}_{\mathrm{V}}", PASTEL_WHITE), (None, "=", None),
            ("v", "V", PASTEL_ORANGE), (None, r"\cdot", None), ("n", "n", PASTEL_CYAN), (None, r"\cdot", None),
            ("c", r"c_{\mathrm{Luft}}", PASTEL_GREEN), (None, r"\cdot", None), ("dt", r"\Delta\theta", PASTEL_YELLOW),
        ]
        row, box, items = math_panel(parts)
        self.play(FadeIn(row), Create(box), slide_animation(stage_group, LEFT * slide), *breeze(1.2), run_time=1.2)
        hold_for(self, N, "formula", used=1.2, during=breeze)
        #endregion

        #region factor cards
        specs = [
            ("vn", r"\dot{V} = V \cdot n", tr("Volume flow", "Volumenstrom"), V_DOT, 0, UNIT_V_DOT, PASTEL_ORANGE, tr("Vent. · Ch. 2", "Lüftung · Kap. 2"), ("v", "n")),
            ("c", r"c_{\mathrm{Luft}}", tr("Heat capacity", "Wärmekapazität"), C_LUFT, 2, UNIT_C, PASTEL_GREEN, tr("Vent. · Ch. 3", "Lüftung · Kap. 3"), ("c",)),
            ("dt", r"\Delta\theta", tr("Indoor − outdoor", "Innen − außen"), D_THETA, 0, r"\mathrm{K}", PASTEL_YELLOW, tr("Vent. · Ch. 3", "Lüftung · Kap. 3"), ("dt",)),
        ]
        trackers = {spec[0]: ValueTracker(0.0) for spec in specs}
        card_w, gap, cy = 2.45, 0.15, 0.95
        xs = [0.025 + i * (card_w + gap) for i in range(3)]
        cards = {}
        for (key, sym, name, value, digits, unit, color, chapter, _keys), x in zip(specs, xs):
            frame = RoundedRectangle(width=card_w, height=1.62, corner_radius=0, color=color, stroke_width=_theme_module.CHROME_BORDER)
            frame.set_fill(P_DEEP_DARK, 0.82).move_to([x, cy, 0])
            head = math_label(sym, np.array([x, cy + 0.32, 0]), size=FORMULA_FONT_SIZE, color=color)
            cap = body_text(name, font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([x, cy - 0.06, 0])
            val = math_readout(lambda key=key, digits=digits, unit=unit: rf"{label_number(trackers[key].get_value(), digits)}\,{unit}",
                               np.array([x, cy - 0.6, 0]), size=BODY_FONT_SIZE, color=color, edge="center")
            link = _backlink(chapter).move_to([x, cy - 1.2, 0])
            cards[key] = (VGroup(frame, head, cap), val, link, value)
        #endregion

        #region recap — all factors at once, counted from 0
        caption = swap_caption(self, caption, subtitle_text(N, "recap"))
        statics, vals, links, rings, rises = [], [], [], [], []
        for key, _sym, _name, _value, _digits, _unit, color, _chapter, keys in specs:
            static, val, link, value = cards[key]
            statics.append(static); vals.append(val); links.append(link)
            rings += [highlight_param(items, k, color=color) for k in keys]
            rises.append(trackers[key].animate.set_value(value))
        self.play(*[Create(r) for r in rings], *[FadeIn(m, shift=UP * 0.1) for m in statics + links], *breeze(0.5),
                  run_time=0.5)
        self.add(*vals)
        self.play(*rises, *breeze(1.0), run_time=1.0)
        self.play(*[FadeOut(r) for r in rings], *breeze(0.2), run_time=0.2)
        k = ValueTracker(0.0)
        phi_read = math_readout(
            lambda: rf"\dot{{Q}}_{{\mathrm{{V}}}} = {label_number(V_NET)}\,\mathrm{{m^{{3}}}} \cdot {label_number(N_RATE, 1)}\,\mathrm{{h^{{-1}}}} \cdot "
                    rf"{label_number(C_LUFT, 2)}\,{UNIT_C} \cdot {label_number(D_THETA * k.get_value())}\,\mathrm{{K}}"
                    rf" \approx {label_number(round(Q_V_W * k.get_value(), -1))}\,\mathrm{{W}}",
            np.array([2.6, -0.98, 0.0]), size=LABEL_FONT_SIZE + 2, color=PASTEL_BLUE, edge="center")
        self.add(phi_read)
        ring = highlight_param(items, "phi", color=PASTEL_BLUE)
        self.play(k.animate.set_value(1.0), Create(ring), *breeze(1.2), run_time=1.2)
        hold_for(self, N, "recap", used=0.35 + 0.5 + 1.0 + 0.2 + 1.2, during=breeze)
        self.play(FadeOut(ring), *breeze(0.2), run_time=0.2)
        #endregion

        #region next to transmission
        caption = swap_caption(self, caption, subtitle_text(N, "bars"))
        for mob in (phi_read, *[c[1] for c in cards.values()]):
            mob.clear_updaters()
        self.play(FadeOut(phi_read), *[FadeOut(VGroup(c[0], c[1], c[2])) for c in cards.values()], *breeze(0.7), run_time=0.7)

        unit, base_y, bar_x, col_x = 3.0 / (Q_T_W + Q_V_W), -1.2, -0.5, 0.35
        k_t, k_v, eta = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        cut = lambda: Q_V_W * (1.0 - ETA_WRG * eta.get_value())
        seg_t = _segment(bar_x, lambda: base_y, lambda: Q_T_W * unit * k_t.get_value(), PASTEL_ORANGE)
        seg_v = _segment(bar_x, lambda: base_y + Q_T_W * unit * k_t.get_value(),
                         lambda: cut() * unit * k_v.get_value(), PASTEL_BLUE)
        t_mid = lambda: [col_x, base_y + 0.5 * Q_T_W * unit * k_t.get_value(), 0.0]
        v_mid = lambda: [col_x, base_y + Q_T_W * unit * k_t.get_value() + 0.5 * cut() * unit * k_v.get_value(), 0.0]
        t_read = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{T}}}} \approx {label_number(round(Q_T_W * k_t.get_value(), -1))}\,\mathrm{{W}}",
                              t_mid, size=BODY_FONT_SIZE, color=PASTEL_ORANGE, edge="left")
        v_read = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{V}}}} \approx {label_number(round(cut() * k_v.get_value(), -1))}\,\mathrm{{W}}",
                              v_mid, size=BODY_FONT_SIZE, color=PASTEL_BLUE, edge="left")
        total = math_readout(
            lambda: rf"\dot{{Q}}_{{\mathrm{{T}}}} + \dot{{Q}}_{{\mathrm{{V}}}} \approx "
                    rf"{label_number(round(Q_T_W * k_t.get_value() + cut() * k_v.get_value(), -1))}\,\mathrm{{W}}",
            [bar_x, 2.12, 0.0],
            size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="center")
        t_link = _backlink(tr("Module 2", "Modul 2"), color=PASTEL_ORANGE)
        v_link = _backlink(tr("Vent. · Ch. 3", "Lüftung · Kap. 3"), r"\dot{Q}_{\mathrm{V,sens}}")
        sheet = Line(np.array([bar_x - 0.9, base_y, 0]), np.array([bar_x + 0.9, base_y, 0]), color=PASTEL_WHITE, stroke_width=2)
        wall_arrows = VGroup(*[Arrow(np.array([hs["bottom_right"][0] + 0.02, y, 0.0]), np.array([hs["bottom_right"][0] + 0.55, y, 0.0]),
                                     color=PASTEL_ORANGE, buff=0.0, stroke_width=3, max_tip_length_to_length_ratio=0.35)
                               for y in (-0.7, 0.35)])
        self.add(seg_t, seg_v, t_read, total)
        self.play(Create(sheet), FadeIn(wall_arrows), k_t.animate.set_value(1.0), *breeze(1.2), run_time=1.2)
        self.add(v_read)
        self.play(FadeOut(wall_arrows), k_v.animate.set_value(1.0), *breeze(1.2), run_time=1.2)
        t_link.move_to([col_x + t_link.width / 2, base_y + Q_T_W * unit / 2 - 0.45, 0.0])
        v_link.move_to([col_x + v_link.width / 2, v_mid()[1] - 0.45, 0.0])
        self.play(FadeIn(t_link), FadeIn(v_link), *breeze(0.4), run_time=0.4)
        hold_for(self, N, "bars", used=0.35 + 0.7 + 1.2 + 1.2 + 0.4, during=breeze)
        #endregion

        #region heat recovery
        caption = swap_caption(self, caption, subtitle_text(N, "wrg"))
        gauge = meter(tr("Recovery", "Rückgewinnung"), length=2.3, thickness=0.34, color=PASTEL_GREEN, vertical=False)
        gauge["group"].move_to([5.3, 1.85, 0.0])
        gauge["fill"].add_updater(lambda m: set_meter(gauge, ETA_WRG * eta.get_value()))
        eta_read = math_readout(lambda: rf"\eta_{{\mathrm{{WRG}}}} = {label_number(ETA_WRG * eta.get_value(), 2)}",
                                np.array([5.3, 1.25, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_GREEN, edge="center")
        eta_link = _backlink(tr("Vent. · Ch. 5", "Lüftung · Kap. 5")).move_to([5.3, 0.75, 0])
        ghost = always_redraw(lambda: Rectangle(
            width=1.3, height=max(0.004, Q_V_W * ETA_WRG * eta.get_value() * unit), color=PASTEL_GREEN, stroke_width=1.6,
            fill_opacity=0.0).move_to([bar_x, base_y + (Q_T_W + Q_V_W) * unit - Q_V_W * ETA_WRG * eta.get_value() * unit / 2, 0.0])
            .set_stroke(opacity=1.0 if eta.get_value() > 0.001 else 0.0))
        saved = math_readout(lambda: rf"-{label_number(round(Q_V_W * ETA_WRG * eta.get_value(), -1))}\,\mathrm{{W}}",
                             lambda: [col_x, base_y + (Q_T_W + Q_V_W) * unit - Q_V_W * ETA_WRG * eta.get_value() * unit / 2, 0.0],
                             size=BODY_FONT_SIZE, color=PASTEL_GREEN, edge="left")
        row2, box2, items2 = math_panel(parts + [
            ("dot2", r"\cdot", None), ("eta", r"(1 - \eta_{\mathrm{WRG}})", PASTEL_GREEN)])
        dx = items2["phi"].get_left()[0] - items["phi"].get_left()[0]
        tail = VGroup(items2["dot2"], items2["eta"])
        self.play(FadeIn(VGroup(gauge["track"], gauge["fill"], gauge["label"])), FadeIn(eta_link), FadeOut(v_link),
                  *breeze(0.5), run_time=0.5)
        self.add(eta_read, ghost, saved)
        self.play(row.animate.shift(RIGHT * dx), stage.transition("heating.convection.wrg.formula-box-widens", source=box, target=box2), *breeze(0.6), run_time=0.6)
        self.play(FadeIn(tail), *breeze(0.3), run_time=0.3)
        ring = highlight_param(items2, "eta", color=PASTEL_GREEN)
        self.play(eta.animate.set_value(1.0), Create(ring), *breeze(2.0), run_time=2.0)
        hold_for(self, N, "wrg", used=0.35 + 0.5 + 0.6 + 0.3 + 2.0, during=breeze)
        self.play(FadeOut(ring), *breeze(0.2), run_time=0.2)
        #endregion

        #region hand back to the Lüftung video
        caption = swap_caption(self, caption, subtitle_text(N, "link"))
        to_window = _outlook_chip(tr("→ Ventilation · Ch. 4: Burst ventilation or tilted window", "→ Lüftung · Kap. 4: Stoß- oder Kipplüftung")).move_to([3.9, 1.95, 0.0])
        to_systems = _outlook_chip(tr("→ Ventilation · Ch. 5: System comparison", "→ Lüftung · Kap. 5: Anlagenvergleich")).move_to([4.3, 1.4, 0.0])
        eta_column = VGroup(gauge["track"], gauge["fill"], gauge["label"], eta_read, eta_link)
        for mob in (eta_read, gauge["fill"]):
            mob.clear_updaters()
        self.play(FadeOut(eta_column), FadeIn(to_window, shift=LEFT * 0.2), FadeIn(to_systems, shift=LEFT * 0.2),
                  *breeze(0.6), run_time=0.6)
        hold_for(self, N, "link", used=0.35 + 0.6, during=breeze)
        #endregion

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
