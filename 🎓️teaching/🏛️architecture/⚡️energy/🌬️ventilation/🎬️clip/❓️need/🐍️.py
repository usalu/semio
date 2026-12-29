"""🌬️ Ventilation Chapter 1 — Warum lüften?

Two beats follow the roadmap (``../🗺️roadmap``) that opens the Lüftung video: what ventilation has to remove from a
room with people (CO₂, moisture, odours), and the path heat takes with the air through a house in winter and in
summer. Heating and Cooling both build on it, so the need and the air path are told season-neutral.
https://www.umweltbundesamt.de/themen/gesundheit/umwelteinfluesse-auf-den-menschen/innenraumluft
"""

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
P_PRIMARY = _manim_module.P_PRIMARY
P_TEAL = _manim_module.P_TEAL
section_material = _manim_module.section_material
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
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
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
recolor_meter = _manim_module.recolor_meter
dim_arrow = _manim_module.dim_arrow
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
UI_SPACING = _manim_module.UI_SPACING
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
carry_caption = _manim_module.carry_caption
fade_through = _manim_module.fade_through
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
emphasize_casement = _manim_module.emphasize_casement
open_window = _manim_module.open_window
room_section = _manim_module.room_section
window_glyph = _manim_module.window_glyph
window_opening = _manim_module.window_opening
window_opening = _manim_module.window_opening
room_metre = _manim_module.room_metre
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = _Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
sun_glyph = _manim_module.sun_glyph

thermometer_glyph = _manim_module.thermometer_glyph
droplets = _manim_module.droplets
ripples = _manim_module.ripples

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Warum lüften?"

CO2_COLOR = P_YELLOW
MOISTURE_COLOR = P_BLUE
ODOUR_COLOR = P_GREEN
AIR_COLOR = P_CYAN
WINTER_COLOR = P_BLUE
SUMMER_COLOR = P_RED
PER_PERSON_M3H = 30.0
PEOPLE = 4
LATENT_PER_PERSON_W = 30.0
THETA_WINTER = (20.0, 0.0)
THETA_SUMMER = (26.0, 32.0)
NEED_METRE = 0.85
WALL_M, CEILING_M, FLOOR_M = _manim_module.ROOM_WALL_M, _manim_module.ROOM_CEILING_M, _manim_module.ROOM_FLOOR_M
CLEAR_M = _manim_module.ROOM_CLEAR_M
WINDOW_SILL_M, WINDOW_HEIGHT_M = 0.9, 1.4
_room = _manim_module.room_shell
_occupants = _manim_module.room_occupants
_furnish_house = _manim_module.furnish_house
house_ground = _manim_module.house_ground
HOUSE_SCALE = 1.2
CO2_REST_M = ((0.45, 2.1), (2.1, 1.75), (3.45, 2.25), (5.55, 2.05), (0.55, 1.25), (2.45, 2.2), (4.55, 2.2), (5.75, 1.45),
              (0.4, 1.7), (2.2, 1.35), (3.55, 1.85), (5.35, 1.75), (0.9, 2.3), (1.95, 2.3), (4.5, 1.95), (5.6, 1.1))
HEADS_M = ((1.31, 1.3), (3.03, 1.3), (4.1, 1.72), (4.9, 1.72))
DROPS_M = ((1.31, 1.62), (3.03, 1.62), (4.08, 1.98), (4.94, 1.98))
WISPS_M = ((0.45, 0.6), (2.12, 0.65), (3.62, 0.6), (4.5, 0.85), (5.45, 0.65))
SEASON_X, SEASON_CARD = 3.65, (6.0, 1.4)
_breath = _manim_module.breath_paths


#region DIN citation
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Same size, colour, opacity and corner as ``_din_ref`` in every other tutorial chapter. This chapter cites
    DIN EN 16798-1 (indoor air quality, CO₂ categories) and DIN 1946-6 (ventilation of dwellings).
    """
    ref = body_text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs
def _window(pos, height=1.15, width=0.22, color=P_CYAN, inward=1, *, open_fraction: float = 0.0):
    """🪟 Shared outer-leaf casement; ajar when ``open_fraction`` > 0."""
    win = window_glyph(float(pos[0]), float(pos[1]) - height / 2, float(pos[1]) + height / 2,
                       depth=0.55 * height, wall=max(0.22, width), color=color, inward=inward)
    if open_fraction > 0:
        win["sash"].become(window_opening(win, fraction=open_fraction))
    win["group"].window = win
    return win["group"]


def _streams(streams, rt: float, *, speed: float = 0.5, waves: int = 3, radius: float = 0.065):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, radius=radius, cycles=speed * rt)


def _gauge(x: float, y_c: float, color: str, tracker, *, length: float = 2.4, thickness: float = 0.46):
    """📊 Vertical ``meter`` without its text cap, driven by ``tracker`` (0…1) — the caption is typeset by the beat."""
    gauge = meter("·", length=length, thickness=thickness, color=color)
    VGroup(gauge["track"], gauge["fill"]).move_to(np.array([x, y_c, 0.0]))
    gauge["group"] = VGroup(gauge["track"], gauge["fill"])
    gauge["y_of"] = lambda frac: gauge["track"].get_bottom()[1] + 0.04 + frac * gauge["span"]
    return bind_meter(gauge, tracker)


def _snap(mob):
    """📸 Static copy of a live readout — safe to fly into a formula slot."""
    snap = mob.copy()
    snap.clear_updaters()
    for m in snap.get_family():
        m.clear_updaters()
    return snap


def _fill_panel(scene, stage, panel, sources, *, run_time: float = 2.0):
    """🧲 Every named formula slot is fed by the drawn quantity it stands for, then the rest of the formula appears.

    ``sources`` maps a slot key to the on-screen mobject it is read from; a copy of it morphs into its slot.
    """
    row, box, items = panel
    targets = [items[key] for key in sources]
    rest = VGroup(*[m for m in row.submobjects if all(m is not t for t in targets)])
    for part in row.get_family():
        part._layout_zone = "formula"
    scene.play(*[stage.transition(f"ventilation.need.demand.formula-{key}", source=_snap(src), target=items[key]) for key, src in sources.items()], run_time=run_time * 0.75)
    scene.play(FadeIn(rest), Create(box), run_time=1.0)


def _opened(window, *, fraction: float = 1.0):
    """🪟 Animations that exchange the closed sash of ``window`` for its opened pose, as cooling 💧️transmission-humidity does.

    @see ../../../❄️cooling/🎬️clip/💧️transmission-humidity/🐍️.py
    """
    layer = window["group"].z_index
    return [FadeOut(window["sash"]), FadeIn(window_opening(window, fraction=fraction).set_z_index(layer))]


def _odour_wisp(pos, *, height: float = 0.42, width: float = 0.055, color=ODOUR_COLOR):
    """〰️ One rising odour wisp — a slender upright wave centred on ``pos``."""
    return ParametricFunction(lambda t: np.array([width * np.sin(TAU * 1.5 * t), height * (t - 0.5), 0.0]), t_range=[0, 1], color=color,
                              stroke_width=3.0).move_to(pos)


def _snow_cloud(center, *, width: float = 0.95):
    """🌨️ Winter counterpart of ``sun_glyph``: a cloud with falling snow."""
    cloud = _manim_module.weather_cloud(np.zeros(3), width=width, fill_opacity=1.0)
    flakes = VGroup(*[Dot(np.array([x * width, y * width, 0.0]), radius=0.035, color=P_WHITE) for x, y in ((-0.3, -0.5), (0.0, -0.44), (0.3, -0.5), (-0.15, -0.66), (0.15, -0.66))])
    return VGroup(cloud, flakes).move_to(center)


def _hide(scene, *mobs, run_time: float = 0.8, during=()):
    """🫥 Fade out what has been explained so the next step starts on a clean screen; live readouts stop first, ``during`` keeps playing."""
    for mob in mobs:
        for part in mob.get_family():
            part.clear_updaters()
    scene.play(*[FadeOut(m) for m in mobs], *during, run_time=run_time)
#endregion


#region Beat1 – What ventilation has to remove
class Beat1_Lueftungsbedarf(Scene):
    """🫁 A room with four people: CO₂, moisture and odours build up until fresh air replaces the used air.

    Pettenkofer limit: M. v. Pettenkofer, Ueber den Luftwechsel in Wohngebäuden, München 1858; Ad-hoc-Arbeitsgruppe
    Innenraumrichtwerte, Gesundheitliche Bewertung von Kohlendioxid in der Innenraumluft, Bundesgesundheitsblatt 51 (2008) 1358-1369
    (Leitwert 1000 ppm), https://www.umweltbundesamt.de/system/files/medien/pdfs/kohlendioxid_2008.pdf
    """

    NARRATION = [
        ("intro",
         "Let us begin with the first question: why do we ventilate? Four people are in this room. They breathe, sweat and give off heat.",
         "Beginnen wir mit der ersten Frage: Warum lüften wir? In diesem Raum sind vier Personen. Sie atmen, schwitzen und geben Wärme ab."),
        ("co2",
         r"With every breath the carbon dioxide in the room air rises. For comparison: outdoors it is about $420\,\mathrm{ppm}$.",
         r"Mit jedem Atemzug steigt der CO₂-Gehalt der Raumluft. Zum Vergleich: Draußen sind es etwa $420\,\mathrm{ppm}$."),
        ("pettenkofer",
         r"In here it keeps rising. At about $1000\,\mathrm{ppm}$ the Pettenkofer limit is reached, and the air counts as used up.",
         r"Hier drinnen steigt er weiter. Bei rund $1000\,\mathrm{ppm}$ ist der Grenzwert nach Pettenkofer erreicht, und die Luft gilt als verbraucht."),
        ("feuchte",
         r"At the same time the air gets more humid: a resting person gives off about $30\,\mathrm{W}$ of latent heat. For four people that is already $120\,\mathrm{W}$.",
         r"Zugleich wird die Luft feuchter: Ein ruhender Mensch gibt rund $30\,\mathrm{W}$ latent ab. Bei vier Personen sind das schon $120\,\mathrm{W}$."),
        ("geruch",
         "And finally odours and pollutants collect as well, as long as we do not exchange the air.",
         "Und schließlich sammeln sich auch Gerüche und Schadstoffe an, solange wir die Luft nicht austauschen."),
        ("frisch",
         "So let us open the windows: fresh air streams in and replaces the used air. All three values fall again.",
         "Öffnen wir also die Fenster: Frische Zuluft strömt herein und ersetzt die verbrauchte Luft. Alle drei Werte sinken wieder."),
        ("personen",
         r"The more people are in the room, the more air we need: about $30\,\mathrm{m^3/h}$ for each of them, so $120\,\mathrm{m^3/h}$ here.",
         r"Je mehr Personen im Raum sind, desto mehr Luft brauchen wir: etwa $30\,\mathrm{m^3/h}$ für jede, hier also $120\,\mathrm{m^3/h}$."),
        ("jahreszeit",
         "This need exists in winter as well as in summer. So we always have to ventilate, in addition to heating and cooling.",
         "Diesen Bedarf gibt es im Winter wie im Sommer. Lüften müssen wir also immer, zusätzlich zum Heizen und zum Kühlen."),
    ]
    TOPIC_ENDS = ("geruch",)

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("What ventilation has to achieve", "Was Lüftung leisten muss"))
        din = _din_ref(_references.cite("pettenkofer-1858", "adhoc-ag-2008"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        metre = NEED_METRE
        wall_t, floor_t, ceil_t = WALL_M * metre, FLOOR_M * metre, CEILING_M * metre
        clear_w, clear_h = CLEAR_M[0] * metre, CLEAR_M[1] * metre
        room_c = np.array([-2.90, 0.55, 0.0])
        floor_top = float(room_c[1] - clear_h / 2)
        win_y = floor_top + (WINDOW_SILL_M + WINDOW_HEIGHT_M / 2) * metre
        shell = _room(room_c, clear_w, clear_h, wall=wall_t, slab=floor_t, ceiling=ceil_t, window_side="both", window_y=win_y,
                      window_h=WINDOW_HEIGHT_M * metre)
        left_win = _window(np.array([room_c[0] - clear_w / 2 - wall_t / 2, win_y, 0.0]), height=WINDOW_HEIGHT_M * metre, width=wall_t)
        right_win = _window(np.array([room_c[0] + clear_w / 2 + wall_t / 2, win_y, 0.0]), height=WINDOW_HEIGHT_M * metre, width=wall_t, inward=-1)
        occupants = _occupants(floor_top, room_c[0] - clear_w / 2, metre)
        people, xs = occupants["group"], occupants["xs"]
        breaths = _breath(occupants["mouths"], metre)

        co2, moist, odor = ValueTracker(0.42), ValueTracker(0.0), ValueTracker(0.0)
        gx = {"co2": 1.80, "moist": 4.88, "odor": 6.25}
        g_co2 = _gauge(gx["co2"], 0.35, CO2_COLOR, co2)
        g_moist = _gauge(gx["moist"], 0.35, MOISTURE_COLOR, moist)
        g_odor = _gauge(gx["odor"], 0.35, ODOUR_COLOR, odor)
        cap_y = g_co2["track"].get_top()[1] + 0.34

        def head(key: str, token, src: str, color: str):
            """🏷️ Gauge head: the token drawn in the room next to the name of the load it stands for."""
            return VGroup(token, math_label(src, size=LABEL_FONT_SIZE, color=color)).arrange(RIGHT, buff=0.12).move_to(np.array([gx[key], cap_y, 0.0]))

        cap_co2 = head("co2", Dot(radius=0.06, color=CO2_COLOR), r"\mathrm{CO_{2}}", CO2_COLOR)
        cap_moist = head("moist", Ellipse(width=0.1, height=0.15, color=MOISTURE_COLOR, stroke_width=0, fill_opacity=0.9), tr(r"\text{Moisture}", r"\text{Feuchte}"), MOISTURE_COLOR)
        cap_odor = head("odor", _odour_wisp(ORIGIN, height=0.3, width=0.04), tr(r"\text{Odour}", r"\text{Geruch}"), ODOUR_COLOR)

        def tick(gauge, x, frac):
            y = gauge["y_of"](frac)
            return Line(np.array([x - 0.31, y, 0.0]), np.array([x + 0.31, y, 0.0]), color=P_WHITE, stroke_width=2.2)

        tick_out, tick_pk = tick(g_co2, gx["co2"], 0.42), tick(g_co2, gx["co2"], 1.0)
        def tag(name: str, value: str, y: float, *, lift: float = 0.0):
            # Short tags sit just right of the CO₂ track — clear of the room and of Feuchte.
            lines = VGroup(*[math_label(rf"\text{{{part}}}", size=LABEL_FONT_SIZE) for part in name.split("|")], math_label(value, size=LABEL_FONT_SIZE, color=P_WHITE))
            lines.arrange(DOWN, buff=0.06, aligned_edge=LEFT)
            return lines.move_to(np.array([gx["co2"] + 0.50 + lines.width / 2, y + lift, 0.0]))

        tag_out = tag(tr("Outdoor air", "Außenluft"), r"420\,\mathrm{ppm}", tick_out.get_y())
        # Year lives in the DIN citation; keep this label short so it never spans the track.
        tag_pk = tag(tr("Pettenkofer limit", "Grenzwert nach|Pettenkofer"), r"1000\,\mathrm{ppm}", tick_pk.get_y(), lift=-0.24)
        read_co2 = math_readout(lambda: rf"c = {label_number(co2.get_value() * 1000)}\,\mathrm{{ppm}}", np.array([gx["co2"], -1.35, 0.0]),
                                color=CO2_COLOR, edge="center")
        # The latent power stands under the people who give it off; the gauge beside the room shows only the moisture of the air.
        emitters = ValueTracker(1.0)
        read_lat = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{i,lat}}}} = {round(emitters.get_value())} \cdot {label_number(LATENT_PER_PERSON_W)}\,\mathrm{{W}} = {label_number(round(emitters.get_value()) * LATENT_PER_PERSON_W)}\,\mathrm{{W}}",
                                np.array([room_c[0], floor_top - floor_t - 0.42, 0.0]), color=MOISTURE_COLOR, edge="center")
        co2_col = VGroup(g_co2["group"], cap_co2, tick_out, tick_pk, tag_out, tag_pk, read_co2)
        moist_col = VGroup(g_moist["group"], cap_moist)
        odor_col = VGroup(g_odor["group"], cap_odor)

        def at_m(x_m: float, y_m: float):
            return np.array([room_c[0] - clear_w / 2 + x_m * metre, floor_top + y_m * metre, 0.0])

        # Every breath carries CO₂ from a mouth to a free place above the heads; fresh air takes it to the exhaust window.
        flush = ValueTracker(0.0)
        mouths = [m for m, _ in occupants["mouths"]]
        exit_at = at_m(CLEAR_M[0] + WALL_M + 0.45, WINDOW_SILL_M + WINDOW_HEIGHT_M - 0.4)
        n_dots = len(CO2_REST_M)
        kept = round(0.5 * n_dots)
        co2_dots = VGroup(*[Dot(mouths[i % PEOPLE], radius=0.05, color=CO2_COLOR).set_fill(CO2_COLOR, opacity=0.0) for i in range(n_dots)])

        def carry(dot, i):
            grown = float(np.clip(co2_peak.get_value() * n_dots / 2.0 - i / 2.0, 0, 1))
            place = mouths[i % PEOPLE] + smooth(grown) * (at_m(*CO2_REST_M[i]) - mouths[i % PEOPLE])
            gone = float(np.clip((flush.get_value() * (n_dots - kept + 2) - (i - kept)) / 3.0, 0, 1)) if i >= kept else 0.0
            dot.move_to(place + smooth(gone) * (exit_at - place))
            dot.set_fill(CO2_COLOR, opacity=0.9 * min(1.0, 4.0 * grown) * min(1.0, 5.0 * (1.0 - gone)))

        co2_peak = ValueTracker(0.0)
        for i, dot in enumerate(co2_dots):
            dot.add_updater(lambda d, i=i: carry(d, i))
        drops = VGroup(*[droplets(np.array([room_c[0] - clear_w / 2 + x_m * metre, floor_top + y_m * metre, 0.0]), n=5, spread=(0.24, 0.11), seed=i + 2) for i, (x_m, y_m) in enumerate(DROPS_M)])
        for i, cluster in enumerate(drops):
            cluster.add_updater(lambda m, i=i: m.set_fill(MOISTURE_COLOR, opacity=0.9 * float(np.clip(moist.get_value() * PEOPLE - i, 0, 1))))
            cluster.set_fill(MOISTURE_COLOR, opacity=0.0)
        wisps = VGroup(*[_odour_wisp(at_m(*spot)).set_stroke(opacity=0.0) for spot in WISPS_M])
        for i, wisp in enumerate(wisps):
            wisp.add_updater(lambda m, i=i: m.set_stroke(opacity=0.95 * float(np.clip(odor.get_value() * len(WISPS_M) - i, 0, 1))))

        def breath(rt):
            return [_streams([(breaths, P_WHITE, CO2_COLOR)], rt, speed=0.45, waves=3, radius=0.035)]

        def warm(rt):
            return [*breath(rt), ripples([at_m(x_m, y_m + 0.03) for x_m, y_m in HEADS_M], r_max=0.34, rings=2, cycles=rt / 1.6, color=P_RED)]

        self.add(co2_dots, drops, wisps)
        self.play(Create(shell[0]), Create(shell[1]), run_time=1.3)
        self.play(FadeIn(people), FadeIn(left_win), FadeIn(right_win), *breath(1.2), run_time=1.2)
        hold_for(self, N, "intro", used=0.3 + 1.3 + 1.2, during=warm)

        caption = carry_caption(self, caption, subtitle_text(N, "co2"), breath)
        self.play(FadeIn(co2_col), *breath(0.8), run_time=0.8)
        self.play(co2.animate.set_value(0.6), co2_peak.animate.set_value(7.5 / len(CO2_REST_M)), *breath(2.4), run_time=2.4)
        self.play(*breath(1.6), run_time=1.6)
        self.play(Indicate(tag_out, color=P_WHITE, scale_factor=1.05), *breath(1.0), run_time=1.0)
        hold_for(self, N, "co2", during=breath)

        caption = carry_caption(self, caption, subtitle_text(N, "pettenkofer"), breath)
        self.play(co2.animate.set_value(1.0), co2_peak.animate.set_value(1.0), recolor_meter(g_co2, P_ORANGE), *breath(4.0), run_time=4.0)
        self.play(Indicate(tag_pk, color=P_ORANGE, scale_factor=1.05), *breath(1.0), run_time=1.0)
        hold_for(self, N, "pettenkofer", during=breath)

        caption = carry_caption(self, caption, subtitle_text(N, "feuchte"), breath)
        self.play(FadeIn(moist_col), *breath(0.8), run_time=0.8)
        self.play(moist.animate.set_value(1.0 / PEOPLE), *breath(1.6), run_time=1.6)
        self.add(read_lat)
        self.play(*breath(2.4), run_time=2.4)
        self.play(moist.animate.set_value(1.0), emitters.animate.set_value(PEOPLE), *breath(2.0), run_time=2.0)
        hold_for(self, N, "feuchte", during=breath)

        caption = carry_caption(self, caption, subtitle_text(N, "geruch"), breath)
        # Empty column first (same as Feuchte), then the fill rises — never FadeIn a full bar.
        self.play(FadeIn(odor_col), *breath(0.8), run_time=0.8)
        self.play(odor.animate.set_value(1.0), *breath(3.0), run_time=3.0)
        hold_for(self, N, "geruch", during=breath)

        caption = carry_caption(self, caption, subtitle_text(N, "frisch"), breath)
        lo, hi = left_win.get_center()[0], right_win.get_center()[0]
        lane = [np.array([lo - 0.75, win_y + 0.24, 0.0]), np.array([lo + 0.3, win_y + 0.24, 0.0]),
                np.array([room_c[0], win_y + 0.42, 0.0]), np.array([hi - 0.3, win_y + 0.24, 0.0]), np.array([hi + 0.6, win_y + 0.3, 0.0])]
        fresh = [smooth_path([p + UP * dy for p in lane]) for dy in (0.0, 0.18)]
        fresh_guides = flow_guides(fresh, AIR_COLOR, opacity=0.3)
        tag_y = win_y - 0.12
        tag_in = body_text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=AIR_COLOR)
        tag_in.move_to(np.array([lo - wall_t / 2 - 0.16 - tag_in.width / 2, tag_y, 0.0]))
        tag_exit = body_text(tr("Exhaust air", "Abluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        tag_exit.move_to(np.array([hi + wall_t / 2 + 0.16 + tag_exit.width / 2, tag_y, 0.0]))

        def breeze(rt):
            return [_streams([(fresh, AIR_COLOR, P_ORANGE)], rt, speed=0.4, waves=5)]

        self.play(*_opened(left_win.window, fraction=0.55), *_opened(right_win.window, fraction=0.55), FadeIn(tag_in), FadeIn(tag_exit), FadeOut(read_lat),
                  FadeIn(fresh_guides), *breeze(1.0), run_time=1.0)
        self.play(co2.animate.set_value(0.5), flush.animate.set_value(1.0), moist.animate.set_value(0.25), odor.animate.set_value(0.0),
                  recolor_meter(g_co2, CO2_COLOR), *breeze(5.4), run_time=5.4)
        hold_for(self, N, "frisch", during=breeze)
        _hide(self, co2_col, moist_col, odor_col, co2_dots, drops, wisps, fresh_guides, tag_in, tag_exit, run_time=0.8, during=breeze(0.8))

        caption = carry_caption(self, caption, subtitle_text(N, "personen"), breeze)
        room_floor = floor_top - floor_t
        # Counting chips sit fully below the slab — never on the floor line.
        pad = 2.2 * UI_SPACING
        probe = math_label(rf"{label_number(PER_PERSON_M3H)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}",
                           ORIGIN, size=LABEL_FONT_SIZE, color=AIR_COLOR)
        chip_h = probe.height + 2 * pad
        rate_y = room_floor - 0.28 - chip_h / 2
        blocks, texts = VGroup(), VGroup()
        chip_xs = np.linspace(room_c[0] - clear_w / 2 + 1.0, room_c[0] + clear_w / 2 - 0.6, PEOPLE)
        for x in chip_xs:
            label = math_label(rf"{label_number(PER_PERSON_M3H)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}",
                               np.array([x, rate_y, 0.0]), size=LABEL_FONT_SIZE, color=AIR_COLOR)
            box = Rectangle(width=label.width + 2 * pad, height=label.height + 2 * pad,
                            color=AIR_COLOR, stroke_width=2, fill_color=AIR_COLOR, fill_opacity=0.22)
            box.move_to(label.get_center())
            blocks.add(box)
            texts.add(label)
        chip_half = blocks[0].width / 2
        n_tag = math_label(rf"{PEOPLE}\,\times", np.array([chip_xs[0] - chip_half - 0.55, rate_y, 0.0]),
                           color=P_ORANGE, edge="center")
        k = ValueTracker(0.0)
        v_total = math_readout(lambda: rf"= {label_number(PER_PERSON_M3H * k.get_value())}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}",
                               np.array([chip_xs[-1] + chip_half + 0.25, rate_y, 0.0]), color=P_WHITE, edge="left")
        count_strip = VGroup(n_tag, blocks, texts, v_total)
        self.play(FadeIn(n_tag), run_time=0.5)
        self.add(v_total)
        for i, (b, t, p) in enumerate(zip(blocks, texts, people)):
            self.play(FadeIn(b), FadeIn(t), Indicate(p, color=AIR_COLOR, scale_factor=1.0), k.animate.set_value(i + 1.0), *breeze(0.9),
                      run_time=0.9)
        # Formula owns the numbers — the strip is gone before the panel appears in the same band.
        # No morph snaps: those copies used to sit in the strip positions for the whole fly-in.
        panel = math_panel([
            (None, r"\dot{V}_{\mathrm{Pers}}", AIR_COLOR), (None, "=", P_WHITE), ("n", f"{PEOPLE}", P_ORANGE),
            (None, r"\cdot", P_WHITE), ("blk", rf"{label_number(PER_PERSON_M3H)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", AIR_COLOR),
            (None, "=", P_WHITE), ("tot", rf"{label_number(PER_PERSON_M3H * PEOPLE)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_WHITE),
        ], color=AIR_COLOR, edge_buff=1.86)
        row, box, items = panel
        for part in row.get_family():
            part._layout_zone = "formula"
        for mob in (n_tag, blocks, texts, v_total, count_strip):
            for part in mob.get_family():
                part.clear_updaters()
        self.play(FadeOut(blocks), FadeOut(texts), FadeOut(n_tag), FadeOut(v_total), *breeze(0.4), run_time=0.4)
        self.remove(blocks, texts, n_tag, v_total, count_strip)
        self.play(FadeIn(row), Create(box), *breeze(0.8), run_time=0.8)
        hold_for(self, N, "personen", during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "jahreszeit"), breeze)

        def season_card(name: str, color: str, theta: float, icon, y: float):
            """🗓️ One season as a row: weather, outdoor temperature and the unchanged demand, in columns both cards share."""
            frame = Rectangle(width=SEASON_CARD[0], height=SEASON_CARD[1], color=color, stroke_width=2).move_to(np.array([SEASON_X, y, 0.0]))
            left = float(frame.get_left()[0])
            words = VGroup(body_text(name, font_size=BODY_FONT_SIZE, color=color),
                           math_label(rf"\theta_{{\mathrm{{e}}}} = {label_number(theta)}\,°\mathrm{{C}}", size=BODY_FONT_SIZE, color=color)).arrange(DOWN, buff=0.16, aligned_edge=LEFT)
            words.move_to(np.array([left + 1.5 + words.width / 2, y, 0.0]))
            demand = math_label(rf"\dot{{V}}_{{\mathrm{{Pers}}}} = {label_number(PER_PERSON_M3H * PEOPLE)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", size=BODY_FONT_SIZE, color=P_WHITE)
            demand.move_to(np.array([left + SEASON_CARD[0] - 0.3 - demand.width / 2, y, 0.0]))
            return VGroup(frame, icon.move_to(np.array([left + 0.8, y, 0.0])), words, demand)

        card_w = season_card("Winter", WINTER_COLOR, THETA_WINTER[1], _snow_cloud(ORIGIN), 1.42)
        card_s = season_card(tr("Summer", "Sommer"), SUMMER_COLOR, THETA_SUMMER[1], sun_glyph(ORIGIN, color=P_YELLOW).scale(0.55), -0.25)
        self.play(FadeIn(card_w, shift=LEFT * 0.15), *breeze(0.9), run_time=0.9)
        self.play(*breeze(1.0), run_time=1.0)
        self.play(FadeIn(card_s, shift=LEFT * 0.15), *breeze(0.9), run_time=0.9)
        same = VGroup(*[SurroundingRectangle(card[3], color=AIR_COLOR, buff=0.1, stroke_width=2.5, corner_radius=0) for card in (card_w, card_s)])
        self.play(Create(same), *breeze(0.8), run_time=0.8)
        hold_for(self, N, "jahreszeit", during=breeze)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat2 – The air path through the house in winter and summer
class Beat2_Lueftungsweg(Scene):
    """🔀 One house section, two seasons: the stack-driven air path reverses and heat travels with the air both ways.

    https://de.wikipedia.org/wiki/Kamineffekt
    """

    NARRATION = [
        ("intro",
         "This fresh air needs a way through the house. It streams in through its openings and out again.",
         "Diese frische Luft braucht einen Weg durch das Haus. Durch seine Öffnungen strömt sie herein und wieder hinaus."),
        ("winter",
         "In winter it is cold outside and warm inside. The warm room air leaves the house at the top, and cold outdoor air follows at the bottom.",
         "Im Winter ist es draußen kalt und drinnen warm. Die warme Raumluft verlässt das Haus oben, und kalte Außenluft strömt unten nach."),
        ("waerme_winter",
         r"Heat is lost with the air: this is the load $\dot{Q}_{\mathrm{V}}$ at the room, with V for ventilation. The temperature difference $\Delta\theta$ is $20\,\mathrm{K}$.",
         r"Mit der Luft geht Wärme verloren: Das ist die Last $\dot{Q}_{\mathrm{V}}$ am Raum, mit V für Lüftung. Die Temperaturdifferenz $\Delta\theta$ beträgt dabei $20\,\mathrm{K}$."),
        ("sommer",
         "In summer the flow reverses: now hot outdoor air enters at the top, and the cooled room air leaves the house at the bottom.",
         "Im Sommer kehrt sich die Strömung um: Jetzt tritt heiße Außenluft oben ein, und die gekühlte Raumluft verlässt das Haus unten."),
        ("waerme_sommer",
         r"So heat, too, now comes in with the air instead of going out. The temperature difference $\Delta\theta$, however, is only $6\,\mathrm{K}$.",
         r"Damit gelangt auch die Wärme mit der Luft herein statt hinaus. Die Temperaturdifferenz $\Delta\theta$ beträgt aber nur $6\,\mathrm{K}$."),
        ("beide",
         "Let us hold both directions side by side: the openings are the same, and in both cases the heat travels with the air.",
         "Halten wir beide Richtungen nebeneinander: Die Öffnungen sind dieselben, und in beiden Fällen wandert die Wärme mit der Luft."),
    ]
    TOPIC_ENDS = ("waerme_winter", "waerme_sommer")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("The ventilation path through the house", "Der Lüftungsweg durchs Haus"))
        din = _din_ref(_references.cite("din-en-12831-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        hs = house_section(np.array([-1.2, -0.45, 0.0]), scale=HOUSE_SCALE)
        hs["group"].add(_furnish_house(hs)["group"])
        span = {"left": float(hs["bottom_left"][0]) - 1.2, "right": float(hs["bottom_right"][0]) + 1.2}
        ground = house_ground(hs, summer=False, snow=False, **span)
        ground_winter, ground_summer = house_ground(hs, summer=False, **span), house_ground(hs, summer=True, **span)
        for w in hs["windows"]:
            emphasize_casement(w, color=P_CYAN)
        bl, br, tl = hs["bottom_left"], hs["bottom_right"], hs["top_left"]
        x_r, t = br[0], 0.1
        f = HOUSE_SCALE / 1.05
        air = Polygon(bl + RIGHT * t + UP * 0.02, br + LEFT * t + UP * 0.02, hs["top_right"] + LEFT * t + DOWN * 0.06,
                      hs["roof_peak"] + DOWN * 0.16, tl + RIGHT * t + DOWN * 0.06,
                      stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.0).set_z_index(-1)
        y_mid = hs["level_1"].get_center()[1]
        in_pts, out_pts = [], []
        for win, (yf, yc) in zip(hs["windows"], ((bl[1], y_mid), (y_mid, tl[1]))):
            x_w, sill, lintel = win["x"], win["sill"], win["lintel"]
            for dy in (0.0, 0.11 * f):
                in_pts.append([(x_w - 1.5 * f, sill - 0.08 * f + dy), (x_w - 0.5 * f, sill + 0.08 * f + dy), (x_w + 0.35 * f, sill + 0.02 * f + dy),
                               (x_w + 1.1 * f, yf + 0.2 * f + dy), (x_r - 1.9 * f, yf + 0.3 * f + dy), (x_r - 1.55 * f, yf + 0.5 * f + dy)])
                out_pts.append([(x_r - 0.35 * f, yf + 1.0 * f - dy), (x_r - 0.55 * f, yc - 0.18 * f - dy), (x_w + 1.4 * f, yc - 0.15 * f - dy),
                                (x_w + 0.4 * f, lintel - 0.06 * f - dy), (x_w - 0.4 * f, lintel - 0.06 * f - dy), (x_w - 1.0 * f, lintel + 0.28 * f - dy)])

        def paths(point_lists, reverse: bool = False):
            return [smooth_path([np.array([x, y, 0.0]) for x, y in (pts[::-1] if reverse else pts)]) for pts in point_lists]

        winter_in, winter_out = paths(in_pts), paths(out_pts)
        summer_in, summer_out = paths(out_pts, True), paths(in_pts, True)
        guides_winter = VGroup(flow_guides(winter_in[::2], WINTER_COLOR, opacity=0.36), flow_guides(winter_out[::2], P_ORANGE, opacity=0.36))
        guides_summer = VGroup(flow_guides(summer_in[::2], SUMMER_COLOR, opacity=0.36), flow_guides(summer_out[::2], P_CYAN, opacity=0.36))
        season = {"winter": [(winter_in, WINTER_COLOR, P_ORANGE), (winter_out, P_ORANGE)],
                  "summer": [(summer_in, SUMMER_COLOR, P_ORANGE), (summer_out, P_ORANGE, P_CYAN)]}
        mode = {"now": "winter"}

        def breeze(rt, waves=3):
            return [_streams(season[mode["now"]], rt, speed=0.45, waves=waves, radius=0.09)]

        def zone_labels(inner: str, outer: str, c_in: str, c_out: str):
            inside = VGroup(body_text(tr("Inside", "Innen"), font_size=BODY_FONT_SIZE, color=c_in),
                            body_text(inner, font_size=LABEL_FONT_SIZE, color=c_in)).arrange(DOWN, buff=0.12)
            inside.move_to(np.array([hs["roof_peak"][0], tl[1] + 0.50, 0.0]))
            outside = VGroup(body_text(tr("Outside", "Außen"), font_size=BODY_FONT_SIZE, color=c_out),
                             body_text(outer, font_size=LABEL_FONT_SIZE, color=c_out)).arrange(DOWN, buff=0.12)
            outside.move_to(np.array([-5.35, tl[1] + 0.50, 0.0]))
            return inside, outside

        label_in_w, label_out_w = zone_labels("warm", "kalt", P_ORANGE, WINTER_COLOR)
        label_in_s, label_out_s = zone_labels(tr("cool", "kühl"), tr("hot", "heiß"), P_CYAN, SUMMER_COLOR)

        def lvl(theta: float) -> float:
            return (theta + 10.0) / 50.0

        therm_x = {"e": 4.45, "i": 6.05}
        therm_h, therm_y = 2.1, -0.72
        theta_e, theta_i = ValueTracker(0.0), ValueTracker(0.0)

        def top_y(tracker):
            return float(winter_therm[0]["glyph"]["column"].get_bottom()[1]) + (0.82625 * therm_h) * float(np.clip(lvl(tracker.get_value()), 0, 1))

        cap_y = therm_y + therm_h + 0.3

        def therm(key: str, tracker, color: str, word: str):
            """🌡️ Thermometer of one side in the colour its air has in this season, with symbol, place and live reading."""
            glyph = thermometer_glyph(np.array([therm_x[key], therm_y, 0.0]), height=therm_h, color=color, level=lvl(tracker.get_value()))
            glyph["level"].add_updater(lambda m: m.set_value(lvl(tracker.get_value())))
            reading = math_readout(lambda: rf"{label_number(tracker.get_value())}\,°\mathrm{{C}}", np.array([therm_x[key], cap_y, 0.0]),
                                   size=BODY_FONT_SIZE, color=color, edge="center")
            name = VGroup(math_label(rf"\theta_{{\mathrm{{{key}}}}}", size=BODY_FONT_SIZE, color=color),
                          body_text(word, font_size=LABEL_FONT_SIZE, color=color)).arrange(RIGHT, buff=0.12, aligned_edge=DOWN).move_to(np.array([therm_x[key], therm_y - 0.56, 0.0]))
            return {"glyph": glyph, "fixed": VGroup(glyph["group"], name), "live": VGroup(glyph["column"], reading)}

        words = {"e": tr("outside", "außen"), "i": tr("inside", "innen")}
        winter_therm = [therm("e", theta_e, WINTER_COLOR, words["e"]), therm("i", theta_i, P_ORANGE, words["i"])]
        summer_therm = [therm("e", theta_e, SUMMER_COLOR, words["e"]), therm("i", theta_i, P_CYAN, words["i"])]
        mid_x = 0.5 * (therm_x["e"] + therm_x["i"])
        gap_arrow = always_redraw(lambda: dim_arrow(np.array([mid_x, top_y(theta_e), 0.0]), np.array([mid_x, top_y(theta_i), 0.0]),
                                                    color=P_YELLOW))
        gap_guides = always_redraw(lambda: VGroup(*[DashedLine(np.array([therm_x[k] + 0.14, top_y(tr), 0.0]), np.array([mid_x, top_y(tr), 0.0]),
                                                               color=P_YELLOW, stroke_width=1.6, dash_length=0.06)
                                                    for k, tr in (("e", theta_e), ("i", theta_i))]))
        badge_pos = np.array([2.55, 1.35, 0.0])
        snow_label = body_text("Winter", font_size=BODY_FONT_SIZE, color=WINTER_COLOR)
        cloud = _snow_cloud(ORIGIN, width=0.95)
        badge_winter = VGroup(cloud, snow_label.next_to(cloud, DOWN, buff=0.14)).move_to(badge_pos)
        sun_label = body_text(tr("Summer", "Sommer"), font_size=BODY_FONT_SIZE, color=SUMMER_COLOR)
        sun = sun_glyph(ORIGIN, color=P_YELLOW).scale(0.55)
        badge_summer = VGroup(sun, sun_label.next_to(sun, DOWN, buff=0.14)).move_to(badge_pos)

        # Between the two window streams, at the height of the storey deck: the heat crosses the wall line where the air does.
        def q_arrow(direction: float, color: str):
            y = float(y_mid)
            start, end = np.array([bl[0] - 0.15, y, 0.0]), np.array([bl[0] - 1.65, y, 0.0])
            if direction > 0:
                start, end = end, start
            arrow = Arrow(start, end, buff=0, color=color, stroke_width=7, max_tip_length_to_length_ratio=0.22)
            tag = math_label(r"\dot{Q}_{\mathrm{V}}", np.array([bl[0] - 2.1, y, 0.0]), size=FORMULA_FONT_SIZE, color=color)
            return VGroup(arrow, tag)

        q_winter, q_summer = q_arrow(-1.0, P_ORANGE), q_arrow(1.0, P_RED)

        self.play(Create(hs["group"]), FadeIn(ground), run_time=1.5)
        self.add(air)
        self.play(*[a for w in hs["windows"] for a in _opened(w)], FadeIn(guides_winter), run_time=0.9)
        self.play(*breeze(1.2), run_time=1.2)
        hold_for(self, N, "intro", used=0.3 + 1.5 + 0.9 + 1.2, during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "winter"), breeze)
        for t_col in winter_therm + summer_therm:
            self.add(t_col["glyph"]["level"])
        self.play(FadeIn(badge_winter), FadeOut(ground), FadeIn(ground_winter), FadeIn(label_in_w), FadeIn(label_out_w),
                  air.animate.set_fill(P_ORANGE, opacity=0.12), *breeze(1.0), run_time=1.0)
        self.play(*[FadeIn(t_col["fixed"]) for t_col in winter_therm], *breeze(0.7), run_time=0.7)
        self.add(*[t_col["live"] for t_col in winter_therm])
        self.play(theta_e.animate.set_value(THETA_WINTER[1]), theta_i.animate.set_value(THETA_WINTER[0]), *breeze(2.0),
                  run_time=2.0)
        hold_for(self, N, "winter", during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "waerme_winter"), breeze)
        read_dt = math_readout(lambda: rf"\Delta\theta = {label_number(abs(theta_i.get_value() - theta_e.get_value()))}\,\mathrm{{K}}",
                               np.array([mid_x, -1.95, 0.0]), color=P_YELLOW, edge="center")
        self.play(GrowArrow(q_winter[0]), FadeIn(q_winter[1]), *breeze(1.4), run_time=1.4)
        self.play(*breeze(3.4), run_time=3.4)
        self.add(gap_guides, gap_arrow)
        self.play(FadeIn(read_dt), *breeze(0.8), run_time=0.8)
        self.play(Circumscribe(read_dt, color=P_YELLOW, fade_out=True), *breeze(1.2), run_time=1.2)
        hold_for(self, N, "waerme_winter", during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "sommer"), breeze)
        mode["now"] = "summer"
        for t_col in winter_therm:
            for part in t_col["live"].get_family():
                part.clear_updaters()
        self.play(FadeOut(guides_winter), FadeOut(q_winter), FadeOut(label_in_w), FadeOut(label_out_w), FadeOut(ground_winter), FadeIn(ground_summer),
                  *[FadeOut(t_col[k]) for t_col in winter_therm for k in ("fixed", "live")], run_time=0.5)
        self.play(*[FadeIn(t_col["fixed"]) for t_col in summer_therm], *breeze(0.4), run_time=0.4)
        self.add(*[t_col["live"] for t_col in summer_therm])
        self.play(fade_through(stage.transition("ventilation.need.path.badge-summer", source=badge_winter, target=badge_summer)), FadeIn(guides_summer), FadeIn(label_in_s), FadeIn(label_out_s),
                  air.animate.set_fill(P_CYAN, opacity=0.1),
                  theta_e.animate.set_value(THETA_SUMMER[1]), theta_i.animate.set_value(THETA_SUMMER[0]),
                  *breeze(2.4), run_time=2.4)
        hold_for(self, N, "sommer", during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "waerme_sommer"), breeze)
        self.play(GrowArrow(q_summer[0]), FadeIn(q_summer[1]), *breeze(1.4), run_time=1.4)
        self.play(*breeze(2.0), run_time=2.0)
        self.play(Circumscribe(read_dt, color=P_YELLOW, fade_out=True), *breeze(1.4), run_time=1.4)
        hold_for(self, N, "waerme_sommer", during=breeze)

        caption = carry_caption(self, caption, subtitle_text(N, "beide"), breeze)
        both = VGroup(*[VGroup(q_arrow(sign, color)[0].shift(UP * dy), body_text(name, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([bl[0] - 2.2, float(y_mid) + dy, 0.0])))
                        for sign, color, name, dy in ((-1.0, P_ORANGE, "Winter", 0.19), (1.0, P_RED, tr("Summer", "Sommer"), -0.19))])
        self.play(FadeOut(q_summer), *breeze(0.5), run_time=0.5)
        self.play(FadeIn(both[0]), *breeze(0.8), run_time=0.8)
        self.play(FadeIn(both[1]), *breeze(0.8), run_time=0.8)
        hold_for(self, N, "beide", during=lambda rt: breeze(rt, 4))
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
