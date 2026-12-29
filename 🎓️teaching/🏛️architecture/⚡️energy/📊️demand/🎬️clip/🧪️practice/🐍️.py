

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
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
body_text = _manim_module.body_text
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
section_assembly = _manim_module.section_assembly
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
SAFE_TOP = _manim_module.SAFE_TOP
SAFE_BOTTOM = _manim_module.SAFE_BOTTOM
SAFE_BOTTOM_FORMULA = _manim_module.SAFE_BOTTOM_FORMULA
CONTENT_TOP = _manim_module.CONTENT_TOP
note_line = _manim_module.note_line
stat_card = _manim_module.stat_card
labeled_axes = _manim_module.labeled_axes
fit_band = _manim_module.fit_band
stacked_bar = _manim_module.stacked_bar
side_labels = _manim_module.side_labels
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
ripples = _manim_module.ripples
radiation_ray = _manim_module.radiation_ray
color_ramp = _manim_module.color_ramp
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
furnish = _manim_module.furnish
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
BOILER_RATE = 60.0
sun_glyph = _manim_module.sun_glyph
cloud_glyph = _manim_module.cloud_glyph
weather_cloud = _manim_module.weather_cloud
thermometer_glyph = _manim_module.thermometer_glyph
pendant_lamp = _manim_module.pendant_lamp
clock_glyph = _manim_module.clock_glyph
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
energy_tank = _manim_module.energy_tank
cloud_trail = _manim_module.cloud_trail
flow_animation = _manim_module.flow_animation
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
pulse_flashes = _manim_module.pulse_flashes
window_opening = _manim_module.window_opening
in_place = _manim_module.in_place
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
highlight_param = _manim_module.highlight_param
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
load_vo_timing = _manim_module.load_vo_timing

_scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
warmth = _scenery.warmth
_warm_top = _scenery.warm_top
_soil = _scenery.ground_band
border_pulse = _scenery.border_pulse
daylight = _scenery.daylight

_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Theorie vs. Praxis"

CALC_CYAN = semio_color("secondary")
REAL_ORANGE = semio_color("tertiary")
WARM_RED = semio_color("primary")
COLD_BLUE = semio_color("secondary")
GOOD_GREEN = semio_color("success")
WATER_HOT = semio_color("tertiary")
VENT_BLUE = semio_color("secondary")

#region Chain constants
CHAIN_E_FACTORS = (1.04, 1.08, 1.06, 1.18)
CHAIN_E_FACTORS_WP = (1.04, 1.08, 1.06, 0.26)
UNIT_INLINE = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"
CHAIN_FP_GAS, CHAIN_FP_STROM = 1.1, 1.8
CHAIN_NUTZ = 100
CHAIN_END = round(CHAIN_NUTZ * float(np.prod(CHAIN_E_FACTORS)))
CHAIN_PRIM = int(CHAIN_END * CHAIN_FP_GAS + 0.5)
CHAIN_END_WP = round(CHAIN_NUTZ * float(np.prod(CHAIN_E_FACTORS_WP)))
CHAIN_PRIM_WP = int(CHAIN_END_WP * CHAIN_FP_STROM + 0.5)
CHAIN_CLASSES = (
    ("A+", 30, "#1D7A3E"), ("A", 50, "#3FA34D"), ("B", 75, "#8DC63F"),
    ("C", 100, "#C7D93A"), ("D", 130, "#F9E547"), ("E", 160, "#F5A623"),
    ("F", 200, "#E8622C"), ("G", 250, "#D0342C"), ("H", None, "#A61C1C"),
)


def _class_of(end_energy: float):
    """🔤 Efficiency class (letter, colour) an end-energy value earns — GEG Anlage 10, as Chapter 6 looks it up."""
    for letter, bound, colour in CHAIN_CLASSES:
        if bound is None or end_energy <= bound:
            return letter, colour
    return CHAIN_CLASSES[-1][0], CHAIN_CLASSES[-1][2]


CHAIN_CLASS = _class_of(CHAIN_END)[0]
CHAIN_CLASS_WP = _class_of(CHAIN_END_WP)[0]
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

def _stand(floor_y, room_h, x, *, mirror=False):
    """🧍 Breathing thermal occupant at true scale — 70 % of the clear room height, feet on the floor line at ``x``, facing right unless mirrored."""
    cast = "shared-person-winter"
    return staffage_motion(cast, unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]), mirror=mirror)


def _talker(floor_y, room_h, x, *, mirror=False):
    """🗣️ Breathing thermal speaker at true scale — 70 % of the clear room height, feet on the floor line at ``x``, facing right unless mirrored."""
    cast = "shared-person-neutral"
    return staffage_motion(cast, unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]), mirror=mirror)


def _heater(floor_y, room_h, x):
    """♨️ Thermal panel radiator in side view at the room metre — its wall side stands on the inner wall face at ``x``."""
    return staffage("shared-radiator-winter", unit=room_metre(room_h), anchor=np.array([x + 0.02, floor_y, 0.0]))


GOLDEN = 0.6180339887498949


def _stream(path, rate, *, color, color_end=None, count: int = 5, speed: float = 0.45, radius: float = 0.05, full: float | None = None):
    """💧 Particles that keep travelling along ``path`` at a speed set by the ``rate`` tracker.

    Animating the tracker speeds the stream up, slows it down or stops it while the drops keep moving. With ``full`` the
    number of drops follows the rate too: all of them at ``full``, half of them at half of it.
    """
    start_c, end_c = ManimColor(color), ManimColor(color_end or color)
    drops = VGroup(*[Dot(radius=radius, stroke_width=0) for _ in range(count)])
    phase = _clock.rate_integral(speed)

    def advance(group):
        value = float(rate.get_value())
        show = float(np.clip(value * 5.0, 0.0, 1.0))
        for i, drop in enumerate(group):
            t = (phase(value) + i / count) % 1.0
            drop.move_to(path.point_from_proportion(t))
            dense = 1.0 if full is None else float(np.clip((value / full - (i * GOLDEN) % 1.0) * count, 0.0, 1.0))
            drop.set_fill(interpolate_color(start_c, end_c, t), opacity=show * dense * min(1.0, t / 0.10, (1.0 - t) / 0.12))

    advance(drops)
    drops.add_updater(advance)
    return drops


def _polyline(points):
    """📐 Corner path through ``points`` — the pipe a ``_stream`` follows."""
    line = VMobject()
    line.set_points_as_corners([np.array(p, dtype=float) for p in points])
    return line


def _ajar(window, fraction, *, tilt=False):
    """🪟 The casement in an open position, drawn on the layer of the closed one — the two are exchanged when the window opens or closes."""
    return window_opening(window, fraction=fraction, tilt=tilt).set_z_index(max(4, window["group"].z_index))


def _freeze(*mobs):
    """🧊 Stop every updater under ``mobs`` so they fade out instead of being redrawn at full opacity."""
    for mob in mobs:
        for part in mob.get_family():
            part.clear_updaters()


def _gated(source, gate):
    """🚪 Tracker that mirrors ``source`` times ``gate`` — fading ``gate`` to 0 clears a stream without touching ``source``."""
    shown = ValueTracker(0.0)
    shown.add_updater(lambda m: m.set_value(source.get_value() * gate.get_value()))
    return shown


def _dim_readout(fn, at, gate, *, size, color):
    """🔅 Live typeset number whose opacity follows the ``gate`` tracker, so it fades with its gauge."""
    return always_redraw(lambda: math_label(fn(), np.array(at, dtype=float), size=size, color=color,
                                            edge="left").set_opacity(float(gate.get_value())))


def _polyline_hit(origin, direction, a, b):
    """✂️ Point where the ray ``origin + t·direction`` meets the segment ``a→b``."""
    a, b = np.array(a, dtype=float), np.array(b, dtype=float)
    m = np.array([[direction[0], a[0] - b[0]], [direction[1], a[1] - b[1]]])
    t, _u = np.linalg.solve(m, np.array([a[0] - origin[0], a[1] - origin[1]]))
    return np.array(origin, dtype=float) + np.array(direction, dtype=float) * t

#endregion


#region Beat 1 – Warum Rechnung und Abrechnung auseinanderlaufen

SEG_COLOURS = (P_RED, P_CYAN, WATER_HOT, P_YELLOW)
SEG_NORM = (0.26, 0.14, 0.10, 0.12)
HOUSE_X, HOUSE_Y = -3.5, -0.6
BAR_X0, BAR_UNIT, BAR_H = -0.10, 8.4, 0.44
BAR_Y_CALC, BAR_Y_MEAS = 1.52, 0.50
TABLE_X = (0.18, 2.55, 4.72)
TABLE_Y, TABLE_PITCH = -0.18, 0.44
AX_ORIGIN, AX_X_LEN, AX_Y_LEN = np.array([-5.4, -1.45, 0.0]), 7.4, 3.3
CARD_AT, CAUSE_AT, CARD_W = np.array([4.75, 1.40, 0.0]), np.array([4.75, 0.45, 0.0]), 3.75
HABIT_AT = np.array([4.25, -1.22, 0.0])
COMPARED_HOMES = ((0.24, 0.6), (0.76, 0.6))


def _norm_row(k, colour, name, norm, real):
    """📋 One line of the norm-against-household table — colour key and name with the norm value, and the household's own value as a second part."""
    y = TABLE_Y - TABLE_PITCH * (k + 1)
    at = lambda src, x, c: math_label(src, np.array([x, y, 0.0]), size=LABEL_FONT_SIZE, color=c, edge="left")
    key = Square(side_length=0.13, stroke_width=0, fill_color=colour, fill_opacity=0.9).move_to(np.array([BAR_X0 + 0.07, y + 0.08, 0.0]))
    return VGroup(key, at(name, TABLE_X[0], P_WHITE), at(norm, TABLE_X[1], CALC_CYAN)), at(real, TABLE_X[2], REAL_ORANGE)


def _habit(level, colour):
    """🏘️ Small lived-in house beside a thermometer whose column stands below or above the 20 °C the norm assumes."""
    hs = detail_house_windows(house_section(HABIT_AT, scale=0.42))
    storey = hs["w_height"] / 2
    heater = _heater(float(hs["bottom_left"][1]), storey, float(hs["x_l"]))
    person = furnish("ventilation-need-reader-upright", room_metre(storey), float(hs["bottom_left"][1]), left=float(hs["x_l"]) + 0.5)
    foot = np.array([HABIT_AT[0] + 1.25, float(hs["bottom_left"][1]) + 0.12, 0.0])
    glass = thermometer_glyph(foot, height=1.2, color=colour, level=level)
    y = foot[1] + 0.62
    tick = Line(np.array([foot[0] - 0.14, y, 0.0]), np.array([foot[0] + 0.14, y, 0.0]), color=CALC_CYAN, stroke_width=2.6)
    norm = math_label(tr(r"\text{norm}\;20\,\mathrm{°C}", r"\text{Norm}\;20\,\mathrm{°C}"), np.array([foot[0] + 0.24, y - 0.07, 0.0]),
                      size=LABEL_FONT_SIZE - 3, color=CALC_CYAN, edge="left")
    ground = _soil(HABIT_AT[0] - 1.05, HABIT_AT[0] + 0.98, float(hs["floor"].get_bottom()[1]), depth=0.14)
    group = VGroup(ground, hs["group"], heater, person, glass["group"], glass["column"], tick, norm)
    _freeze(group)
    return group


def _normed_home(x, floor_y, scale, name):
    """🏡 One of the two buildings the certificate compares: the same reader, the same radiator and the same 20 °C, only the envelope differs."""
    hs = detail_house_windows(house_section(np.array([x, floor_y + 1.2 * scale, 0.0]), scale=scale))
    storey = hs["w_height"] / 2
    heater = _heater(floor_y, storey, float(hs["x_l"]))
    person = furnish("ventilation-need-reader-upright", room_metre(storey), floor_y, left=float(hs["x_l"]) + 0.5 * scale)
    norm = math_label(r"20\,\mathrm{°C}", np.array([x + 0.35 * scale, float(hs["level_1"].get_top()[1]) + 0.36 * scale, 0.0]), size=LABEL_FONT_SIZE - 2, color=CALC_CYAN)
    label = body_text(name, font_size=LABEL_FONT_SIZE - 2, color=P_WHITE).move_to(np.array([x, float(hs["roof_peak"][1]) + 0.2, 0.0]))
    return {"hs": hs, "group": VGroup(hs["group"], heater, person, norm, label), "warm": lambda rt: warmth(hs, rt, [_warm_top(heater), _warm_top(person)])}


class Beat1_BerechnungVsAbrechnung(Scene):
    NARRATION = [
        ("intro",
         "Does the calculated final energy demand actually match the consumption that appears on the bill? Rarely exactly.",
         "Stimmt der berechnete Endenergiebedarf eigentlich mit dem Verbrauch überein, der auf der Rechnung steht? Selten genau."),
        ("norm",
         "The reason is that the calculation deliberately uses standard conditions.",
         "Das liegt daran, dass die Berechnung bewusst Normbedingungen nutzt."),
        ("normen_temp",
         r"It fixes the use. That starts with the temperature, where $20\,\mathrm{°C}$ apply as the setpoint.",
         r"Sie legt die Nutzung fest. Das beginnt bei der Temperatur, dort gelten $20\,\mathrm{°C}$ als Sollwert."),
        ("normen_luft",
         "Second, it calculates with a standardised air change.",
         "Als Zweites rechnet sie mit einem genormten Luftwechsel."),
        ("normen_ww",
         "Third, it assumes a standardised amount of hot water for every square metre.",
         "Als Drittes nimmt sie für jeden Quadratmeter eine genormte Menge Warmwasser an."),
        ("normen_klima",
         "And fourth, it uses a reference climate instead of the real weather.",
         "Und viertens setzt sie statt des echten Wetters ein Referenzklima ein."),
        ("real_heizen",
         r"Real households do not keep to this. They heat unevenly and often a little warmer than $20\,\mathrm{°C}$.",
         r"Echte Haushalte halten sich daran nicht. Sie heizen ungleichmäßig und oft etwas wärmer als $20\,\mathrm{°C}$."),
        ("real_lueften",
         "They also ventilate unevenly: sometimes the window stays tilted for hours, sometimes it is wide open for a short time.",
         "Auch gelüftet wird ungleichmäßig: Mal bleibt das Fenster stundenlang gekippt, mal steht es kurz weit offen."),
        ("real_leben",
         "And because people live differently, the hot water consumption deviates from the flat value too.",
         "Und weil Menschen unterschiedlich leben, weicht auch der Warmwasserverbrauch vom Pauschalwert ab."),
        ("real_wetter",
         "Even the winter does not keep to the reference climate. When clouds come up, the solar gains drop.",
         "Selbst der Winter hält sich nicht an das Referenzklima. Ziehen Wolken auf, sinken die Sonnengewinne."),
        ("real_punkt",
         "So every household becomes a point: to the right the calculated demand, upwards the measured consumption.",
         "So wird jeder Haushalt zu einem Punkt: nach rechts der berechnete Bedarf, nach oben der gemessene Verbrauch."),
        ("streuung",
         "On the diagonal, demand and consumption agree. That is why the measured points scatter around it.",
         "Auf der Diagonale stimmen Bedarf und Verbrauch überein. Die Messpunkte streuen deshalb um sie herum."),
        ("prebound",
         "This is not symmetrical. Poorly insulated buildings use less on average than calculated, which is called the prebound effect.",
         "Symmetrisch ist das nicht. Schlecht gedämmte Gebäude verbrauchen im Mittel weniger als berechnet, das heißt Prebound-Effekt."),
        ("prebound_grund",
         "There the occupants heat more sparingly than the standard assumes.",
         "Dort heizen die Bewohner sparsamer, als die Norm annimmt."),
        ("rebound",
         "In efficient buildings it is the other way round: on average the consumption is above the calculated value. That is the rebound effect.",
         "In effizienten Gebäuden ist es umgekehrt: Der Verbrauch liegt im Mittel über dem berechneten Wert. Das ist der Rebound-Effekt."),
        ("rebound_grund",
         "One reason is that people choose higher comfort temperatures there.",
         "Ein Grund dafür ist, dass man dort höhere Komforttemperaturen wählt."),
        ("fazit",
         "That is why the energy certificate compares buildings and not the households living in them.",
         "Der Energieausweis vergleicht deshalb Gebäude und nicht die Haushalte, die darin leben."),
        ("fazit_zweck",
         "That is exactly what it is made for, and for that it needs the standardised boundary conditions.",
         "Genau dafür ist er gemacht, und dafür braucht er die genormten Randbedingungen."),
    ]
    TOPIC_ENDS = ("normen_klima", "real_wetter", "prebound_grund", "rebound_grund")

    def construct(self):
        apply_scene_style(self)
        morph_stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Why calculation and billing diverge", "Warum Rechnung und Abrechnung auseinanderlaufen"))
        din = _din_ref(_references.cite(("din-ts-18599-10", "nutzungsprofile")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        scale = 1.05
        hs = detail_house_windows(house_section(np.array([HOUSE_X, HOUSE_Y, 0.0]), scale=scale))
        bl = hs["bottom_left"]
        lo_win, up_win = hs["windows"]
        y_floor = float(bl[1])
        room_h = hs["w_height"] / 2
        metre = room_metre(room_h)
        wall_in = float(hs["x_r"])
        person = _stand(y_floor, room_h, HOUSE_X - 0.35)
        sofa = furnish("ventilation-furnishing-sofa", metre, y_floor, right=wall_in - 0.12)
        rad = _heater(y_floor, room_h, float(hs["x_l"]))
        th_h = 0.34
        deck_top = float(hs["level_1"].get_top()[1])
        th_bottom = np.array([HOUSE_X + 0.05, deck_top + 0.04, 0.0])
        th = thermometer_glyph(th_bottom, height=th_h, color=P_RED, level=0.5)
        bulb_r = 0.09375 * th_h
        stem = th_h - bulb_r
        tick_y = float(th_bottom[1]) + 0.35 * bulb_r + (stem - 0.08 * th_h) * 0.5
        th_tick = Line(np.array([HOUSE_X + 0.13, tick_y, 0.0]), np.array([HOUSE_X + 0.23, tick_y, 0.0]), color=CALC_CYAN, stroke_width=2.4)
        temp = th["level"]
        temp_read = math_readout(
            lambda: rf"{label_number(10 + 20 * temp.get_value())}\,\mathrm{{°C}}",
            np.array([HOUSE_X + 0.32, tick_y - 0.04, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="left")
        spout = staffage("demand-practice-shower", unit=metre, anchor=np.array([wall_in, deck_top + 0.12, 0.0]), mirror=True)
        spout_x, spout_y = wall_in - 0.15 * metre, deck_top + 0.12 + 1.60 * metre
        basin = Rectangle(width=0.9 * metre, height=0.05, color=P_WHITE, stroke_width=1.6, fill_color=P_WHITE, fill_opacity=0.35).move_to(
            np.array([wall_in - 0.45 * metre - 0.02, deck_top + 0.025, 0.0]))
        hot = ValueTracker(0.5)
        tap_show = ValueTracker(0.0)
        tap_flow = _gated(hot, tap_show)
        tap_stream = _stream(_polyline([(spout_x, spout_y - 0.04, 0), (spout_x - 0.05, deck_top + 0.08, 0)]),
                             tap_flow, color=WATER_HOT, count=6, speed=0.9, radius=0.03)
        opening = ValueTracker(0.3)
        shut, tilted, wide = lo_win["sash"], _ajar(lo_win, 0.6, tilt=True), _ajar(lo_win, 0.9)

        rays = daylight(hs, _scenery.SEASON_ELEVATION["spring"], _scenery.SEASON_OFFSETS["spring"], reach=1.25, gap=0.42)
        sun = sun_glyph(rays["sun_c"]).scale(0.45)
        beams = rays["paths"]
        cover = ValueTracker(0.0)
        cloud_base = weather_cloud(ORIGIN, width=1.25, color=P_WHITE, fill_opacity=0.94)
        cloud_base.scale(0.72).move_to(rays["sun_c"] + RIGHT * 0.08 + DOWN * 0.05)
        cloud = cloud_base.copy()

        def _place_cloud(mob):
            mob.become(cloud_base.copy().set_opacity(0.95 * float(cover.get_value())))

        def _veil_rays(mob):
            left = 1.0 - 0.85 * float(cover.get_value())
            rays["out"].set_stroke(opacity=0.9 * left)
            rays["in"].set_stroke(opacity=0.5 * left)

        cloud.add_updater(_place_cloud)
        _place_cloud(cloud)
        ground = _soil(-6.8, -0.75, float(hs["floor"].get_bottom()[1]))

        def heat(rt):
            return warmth(hs, rt, [_warm_top(rad), _warm_top(person)], reach=0.36)

        def sunny(rt):
            return [*heat(rt), pulse_flashes(beams, P_YELLOW, repeats=max(1, int(rt / 1.6)), width=3.5)]

        def _bar_label(text, colour, y):
            label = body_text(text, font_size=BODY_FONT_SIZE, color=colour)
            label.move_to(np.array([BAR_X0, y, 0.0]), aligned_edge=LEFT)
            return label

        def _bar(total, colour, y):
            return Rectangle(width=total * BAR_UNIT, height=BAR_H, color=colour, stroke_width=1.6,
                             fill_color=colour, fill_opacity=0.55).move_to(
                np.array([BAR_X0 + total * BAR_UNIT / 2, y, 0.0]))

        def _segments(lengths, y, opacity=0.78):
            cursor, out = 0.0, VGroup()
            for length, colour in zip(lengths, SEG_COLOURS):
                width = max(0.004, length * BAR_UNIT)
                out.add(Rectangle(width=width, height=BAR_H, color=colour, stroke_width=1.2,
                                  fill_color=colour, fill_opacity=opacity).move_to(
                    np.array([BAR_X0 + cursor * BAR_UNIT + width / 2, y, 0.0])))
                cursor += length
            return out

        def _measured_lengths():
            factors = ((10 + 20 * temp.get_value()) / 20.0, (0.4 + opening.get_value()) / 0.7,
                       hot.get_value() / 0.5, 1.0 + 0.3 * cover.get_value())
            return [c * f for c, f in zip(SEG_NORM, factors)]

        calc_total = sum(SEG_NORM)
        calc_lbl = _bar_label(tr("Demand (calculated)", "Bedarf (berechnet)"), CALC_CYAN, BAR_Y_CALC + 0.45)
        meas_lbl = _bar_label(tr("Consumption (measured)", "Verbrauch (gemessen)"), REAL_ORANGE, BAR_Y_MEAS + 0.45)
        calc_bar = _bar(calc_total, CALC_CYAN, BAR_Y_CALC)
        meas_bar = _bar(0.68, REAL_ORANGE, BAR_Y_MEAS)
        calc_segs = _segments(SEG_NORM, BAR_Y_CALC)
        meas_segs = always_redraw(lambda: _segments(_measured_lengths(), BAR_Y_MEAS))
        temp_norm, temp_real = rf"{label_number(20)}\,\mathrm{{°C}}", rf"{label_number(22)}\,\mathrm{{°C}}"
        rows = [
            _norm_row(0, SEG_COLOURS[0], tr(r"\text{Indoor temperature}", r"\text{Innentemperatur}"), temp_norm, temp_real),
            _norm_row(1, SEG_COLOURS[1], tr(r"\text{Air change}", r"\text{Luftwechsel}"), tr(r"\text{standardised}", r"\text{genormt}"), tr(r"\text{uneven}", r"\text{ungleichmäßig}")),
            _norm_row(2, SEG_COLOURS[2], tr(r"\text{Hot water}", r"\text{Warmwasser}"), tr(r"\text{flat rate per}\;\mathrm{m^{2}}", r"\text{pauschal je}\;\mathrm{m^{2}}"),
                       tr(r"\text{as it is used}", r"\text{je nach Nutzung}")),
            _norm_row(3, SEG_COLOURS[3], tr(r"\text{Weather}", r"\text{Wetter}"), tr(r"\text{reference climate}", r"\text{Referenzklima}"), tr(r"\text{real winter}", r"\text{echter Winter}")),
        ]
        legend, real = [row for row, _ in rows], [value for _, value in rows]
        heads = [body_text(text, font_size=LABEL_FONT_SIZE, color=colour).move_to(np.array([x, TABLE_Y, 0.0]), aligned_edge=LEFT)
                 for text, x, colour in ((tr("Norm", "Norm"), TABLE_X[1], CALC_CYAN), (tr("Household", "Haushalt"), TABLE_X[2], REAL_ORANGE))]
        norm_note = body_text(tr("calculated with standard conditions", "gerechnet mit Normbedingungen"), font_size=LABEL_FONT_SIZE - 2, color=CALC_CYAN)
        norm_note.next_to(calc_lbl, RIGHT, buff=0.3, aligned_edge=DOWN)
        schematic_note = note_line(tr("schematic example: final energy in % of the calculated demand", "schematisches Beispiel: Endenergie in % des berechneten Bedarfs"), color=P_PRIMARY, y=2.5)
        at_end = lambda total, y: np.array([BAR_X0 + total * BAR_UNIT + 0.14, y - 0.07, 0.0])
        calc_read = math_label(r"100\,\%", at_end(calc_total, BAR_Y_CALC), size=LABEL_FONT_SIZE, color=CALC_CYAN, edge="left")
        meas_open = math_label("?", at_end(0.68, BAR_Y_MEAS), size=BODY_FONT_SIZE, color=REAL_ORANGE, edge="left")
        meas_read = math_readout(lambda: rf"{label_number(100 * sum(_measured_lengths()) / calc_total)}\,\%", lambda: at_end(sum(_measured_lengths()), BAR_Y_MEAS),
                                 size=LABEL_FONT_SIZE, color=REAL_ORANGE, edge="left")

        self.play(FadeIn(hs["group"]), FadeIn(ground), run_time=1.4)
        self.play(FadeIn(rad), FadeIn(person), FadeIn(sofa), run_time=0.8)
        self.play(FadeIn(calc_lbl), GrowFromEdge(calc_bar, LEFT), FadeIn(calc_read), FadeIn(schematic_note), *heat(1.4), run_time=1.4)
        self.play(FadeIn(meas_lbl), GrowFromEdge(meas_bar, LEFT), FadeIn(meas_open), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 0.8 + 1.4 + 1.4, during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "norm"))
        self.play(FadeOut(meas_open), meas_bar.animate.set_opacity(0.18), meas_lbl.animate.set_opacity(0.3), FadeIn(norm_note), run_time=1.0)
        self.play(border_pulse(calc_bar), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "norm", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_temp"))
        self.play(*heat(1.4), run_time=1.4)
        self.play(calc_bar.animate.set_fill(opacity=0.0), FadeIn(heads[0]), FadeIn(th["group"]), FadeIn(th_tick), *heat(1.0), run_time=1.0)
        self.add(th["column"], temp_read)
        self.play(*heat(0.8), run_time=0.8)
        self.play(FadeIn(legend[0], shift=UP * 0.1), GrowFromEdge(calc_segs[0], LEFT), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_temp", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_luft"))
        self.play(*heat(0.6), run_time=0.6)
        self.play(FadeOut(shut), FadeIn(tilted), *heat(0.8), run_time=0.8)
        self.play(FadeIn(legend[1], shift=UP * 0.1), GrowFromEdge(calc_segs[1], LEFT), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_luft", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_ww"))
        self.play(*heat(1.2), run_time=1.2)
        self.play(FadeIn(spout), FadeIn(basin), FadeOut(tilted), FadeIn(shut), *heat(0.8), run_time=0.8)
        self.add(tap_flow, tap_stream)
        self.play(tap_show.animate.set_value(1.0), FadeIn(legend[2], shift=UP * 0.1), GrowFromEdge(calc_segs[2], LEFT), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_ww", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_klima"))
        self.play(tap_show.animate.set_value(0.0), FadeIn(sun), run_time=0.8)
        self.remove(tap_stream)
        self.play(shine(rays), *heat(1.4), run_time=1.4)
        self.play(FadeIn(legend[3], shift=UP * 0.1), GrowFromEdge(calc_segs[3], LEFT), *sunny(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "normen_klima", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_heizen"))
        self.play(FadeOut(norm_note), FadeOut(meas_bar), meas_lbl.animate.set_opacity(1.0), FadeIn(heads[1]),
                  *[row.animate.set_opacity(0.35) for row in legend[1:]], run_time=1.0)
        self.play(FadeIn(meas_segs), FadeIn(meas_read), *heat(1.0), run_time=1.0)
        self.play(*heat(1.6), run_time=1.6)
        self.play(temp.animate.set_value(0.6), FadeIn(real[0]), *heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "real_heizen", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_lueften"))
        self.play(*heat(0.9), run_time=0.9)
        self.play(VGroup(legend[0], real[0]).animate.set_opacity(0.35), legend[1].animate.set_opacity(1.0), FadeOut(shut), FadeIn(tilted), *heat(1.0), run_time=1.0)
        self.play(FadeIn(real[1]), opening.animate.set_value(0.42), *heat(1.4), run_time=1.4)
        self.play(*heat(0.9), run_time=0.9)
        self.play(FadeOut(tilted), FadeIn(wide), opening.animate.set_value(0.55), *heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "real_lueften", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_leben"))
        self.play(VGroup(legend[1], real[1]).animate.set_opacity(0.35), legend[2].animate.set_opacity(1.0), FadeOut(wide), FadeIn(shut), *heat(0.8), run_time=0.8)
        self.play(*heat(1.4), run_time=1.4)
        self.add(tap_stream)
        self.play(FadeIn(real[2]), tap_show.animate.set_value(1.0), hot.animate.set_value(0.35), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "real_leben", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_wetter"))
        self.play(VGroup(legend[2], real[2]).animate.set_opacity(0.35), legend[3].animate.set_opacity(1.0), tap_show.animate.set_value(0.0), run_time=0.8)
        self.remove(tap_stream)
        rays["group"].add_updater(_veil_rays)
        self.play(*heat(1.8), run_time=1.8)
        self.add(rays["group"], cloud)
        self.play(FadeIn(real[3]), cover.animate.set_value(1.0), *heat(2.6), run_time=2.6)
        hold_for(self, self.NARRATION, "real_wetter", during=heat)

        axes = labeled_axes(AX_ORIGIN, x_len=AX_X_LEN, y_len=AX_Y_LEN, x_label=tr("final-energy demand, calculated  →", "Endenergiebedarf, berechnet  →"), color=P_WHITE)
        y_cap = body_text(tr("final-energy consumption, measured", "Endenergieverbrauch, gemessen"), font_size=LABEL_FONT_SIZE - 2, color=P_WHITE)
        y_cap.set_opacity(0.85).rotate(PI / 2).next_to(axes["y_axis"], LEFT, buff=0.14)
        diagonal = DashedLine(axes["pt"](0.0, 0.0), axes["pt"](1.0, 1.0), color=P_WHITE, stroke_width=2, stroke_opacity=0.55)
        diag_tag = body_text(tr("Demand = consumption", "Bedarf = Verbrauch"), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE)
        diag_tag.set_opacity(0.6).move_to(axes["pt"](0.905, 0.955), aligned_edge=RIGHT)
        schematic_tag = body_text(tr("schematic diagram", "schematische Darstellung"), font_size=LABEL_FONT_SIZE - 4, color=P_PRIMARY)
        schematic_tag.set_opacity(0.8).next_to(axes["x_label"], DOWN, buff=0.12)
        meas_total = sum(_measured_lengths())
        x_seg = Line(axes["pt"](0, 0), axes["pt"](calc_total, 0), color=CALC_CYAN, stroke_width=8)
        y_seg = Line(axes["pt"](0, 0), axes["pt"](0, meas_total), color=REAL_ORANGE, stroke_width=8)
        me_dot = Dot(axes["pt"](calc_total, meas_total), radius=0.09, color=REAL_ORANGE)
        proj = VGroup(
            DashedLine(axes["pt"](calc_total, 0), me_dot.get_center(), color=CALC_CYAN, stroke_width=1.8),
            DashedLine(axes["pt"](0, meas_total), me_dot.get_center(), color=REAL_ORANGE, stroke_width=1.8),
        )
        meas_frozen = _segments(_measured_lengths(), BAR_Y_MEAS)
        scenery = VGroup(ground, calc_read, meas_read, schematic_note, hs["group"], rad, person, sofa, th["group"], th["column"], th_tick, temp_read, spout, basin, sun, rays["group"],
                         *heads, *real, *legend[:3], calc_bar, cloud, legend[3], tap_stream)
        _freeze(scenery, calc_segs, meas_frozen)
        self.remove(meas_segs)
        self.add(meas_frozen)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_punkt"))
        self.play(FadeOut(scenery), run_time=0.8)
        self.play(FadeOut(calc_lbl), FadeOut(meas_lbl), Create(axes["group"]), FadeIn(y_cap),
                  in_place(morph_stage.transition("demand.practice.calculation.calculated-segments-to-axis", source=calc_segs, target=x_seg)),
                  in_place(morph_stage.transition("demand.practice.calculation.measured-segments-to-axis", source=meas_frozen, target=y_seg)),
                  run_time=1.6)
        self.remove(calc_segs, meas_frozen, *calc_segs.submobjects, *meas_frozen.submobjects)
        self.play(Create(proj), FadeIn(me_dot, scale=0.4), run_time=1.4)
        hold_for(self, self.NARRATION, "real_punkt")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "streuung"))
        self.play(Create(diagonal), FadeIn(diag_tag), FadeIn(schematic_tag), run_time=1.2)
        rng = np.random.default_rng(11)
        xs = np.linspace(0.12, 0.94, 22)
        ys = 0.30 + 0.52 * xs + rng.normal(0.0, 0.055, len(xs))
        points = VGroup(*[
            Dot(axes["pt"](float(x), float(np.clip(y, 0.05, 0.97))), radius=0.058, color=REAL_ORANGE, fill_opacity=0.9)
            for x, y in zip(xs, ys)
        ])
        self.wait(1.6)
        self.play(LaggedStart(*[FadeIn(d, scale=0.5) for d in points], lag_ratio=0.08), run_time=2.0)
        hold_for(self, self.NARRATION, "streuung")

        def _zone(x0, x1, colour):
            zone = Rectangle(width=(x1 - x0) * AX_X_LEN, height=AX_Y_LEN, stroke_width=0, fill_color=colour, fill_opacity=0.12)
            return zone.move_to(axes["pt"]((x0 + x1) / 2, 0.5))

        def _arrow(x, y_from, y_to, colour):
            end = axes["pt"](x, y_to) + (UP if y_to < y_from else DOWN) * 0.2
            return Arrow(axes["pt"](x, y_from), end, buff=0.0, color=colour, stroke_width=5, tip_length=0.13,
                         max_tip_length_to_length_ratio=0.5)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "prebound"))
        trend = Line(axes["pt"](0.10, 0.352), axes["pt"](0.96, 0.799), color=REAL_ORANGE, stroke_width=3)
        pre_zone = _zone(0.62, 1.0, GOOD_GREEN)
        pre_card = stat_card(tr("poorly insulated · on average", "schlecht gedämmt · im Mittel"), tr("consumption < demand", "Verbrauch < Bedarf"), color=GOOD_GREEN,
                             caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE, width=CARD_W).move_to(CARD_AT)
        pre_dot = axes["pt"](0.85, 0.70)
        din_pre = _din_ref(_references.cite("sunikka-galvin-2012"))
        self.play(FadeOut(din), run_time=0.4)
        self.wait(1.4)
        self.play(FadeOut(x_seg), FadeOut(y_seg), FadeOut(proj), FadeIn(pre_zone), Create(trend), FadeIn(pre_card),
                  FadeIn(din_pre), me_dot.animate.move_to(pre_dot), run_time=1.6)
        ring = Circle(radius=0.17, color=P_WHITE, stroke_width=2.5).move_to(me_dot.get_center())
        self.play(Create(ring), run_time=0.8)
        hold_for(self, self.NARRATION, "prebound")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "prebound_grund"))
        arrow_pre = _arrow(0.85, 0.85, 0.70, GOOD_GREEN)
        pre_cause = stat_card(tr("Cause", "Ursache"), tr("heats more sparingly", "heizt sparsamer"), color=GOOD_GREEN,
                              caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE, width=CARD_W).move_to(CAUSE_AT)
        habit_pre = _habit(0.30, GOOD_GREEN)
        self.play(GrowArrow(arrow_pre), FadeIn(pre_cause), FadeIn(habit_pre), run_time=1.4)
        hold_for(self, self.NARRATION, "prebound_grund")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rebound"))
        re_zone = _zone(0.0, 0.45, WARM_RED)
        re_card = stat_card(tr("efficient · on average", "effizient · im Mittel"), tr("consumption > demand", "Verbrauch > Bedarf"), color=WARM_RED,
                            caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE, width=CARD_W).move_to(CARD_AT)
        re_dot = axes["pt"](0.20, 0.47)
        self.play(FadeOut(pre_zone), FadeOut(pre_card), FadeOut(pre_cause), FadeOut(habit_pre), FadeOut(arrow_pre), run_time=0.6)
        self.wait(1.2)
        self.play(FadeIn(re_zone), FadeIn(re_card), me_dot.animate.move_to(re_dot), ring.animate.move_to(re_dot), run_time=1.6)
        hold_for(self, self.NARRATION, "rebound")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rebound_grund"))
        arrow_re = _arrow(0.20, 0.20, 0.47, WARM_RED)
        re_cause = stat_card(tr("Cause", "Ursache"), tr("higher comfort temperature", "höhere Komforttemperatur"), color=WARM_RED,
                             caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE, width=CARD_W).move_to(CAUSE_AT)
        habit_re = _habit(0.72, WARM_RED)
        self.play(GrowArrow(arrow_re), FadeIn(re_cause), FadeIn(habit_re), run_time=1.4)
        hold_for(self, self.NARRATION, "rebound_grund")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fazit"))
        verdict = note_line(tr("standardised boundary conditions make buildings comparable — not households", "genormte Randbedingungen machen Gebäude vergleichbar — nicht Haushalte"), color=P_PRIMARY)
        self.play(
            *[FadeOut(mob) for mob in (trend, re_zone, re_card, re_cause, habit_re, arrow_re, ring, points, me_dot, diagonal, diag_tag, y_cap, axes["y_axis"], schematic_tag)],
            run_time=0.8,
        )
        homes = [_normed_home(axes["pt"](share, 0.0)[0], AX_ORIGIN[1] + 0.75, scale, name) for (share, scale), name in zip(COMPARED_HOMES, (tr("efficient", "effizient"), tr("poorly insulated", "schlecht gedämmt")))]
        lot = _soil(float(axes["pt"](0.0, 0.0)[0]), float(axes["pt"](1.0, 0.0)[0]), float(homes[0]["hs"]["floor"].get_bottom()[1]), depth=0.16)
        marks = VGroup(*[Dot(axes["pt"](share, 0.0), radius=0.09, color=CALC_CYAN) for share, _ in COMPARED_HOMES])
        drops = VGroup(*[DashedLine(axes["pt"](share, 0.0) + UP * 0.5, axes["pt"](share, 0.0) + UP * 0.1, color=CALC_CYAN, stroke_width=1.8) for share, _ in COMPARED_HOMES])
        warm_homes = lambda rt: [wave for home in homes for wave in home["warm"](rt)]
        self.play(FadeIn(verdict), FadeIn(lot), *[Create(home["group"]) for home in homes], run_time=1.6)
        self.play(FadeIn(marks), Create(drops), *warm_homes(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "fazit", during=warm_homes)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fazit_zweck"))
        versus = DoubleArrow(axes["pt"](COMPARED_HOMES[0][0], 0.0) + RIGHT * 0.12, axes["pt"](COMPARED_HOMES[1][0], 0.0) + LEFT * 0.12, buff=0.0, color=CALC_CYAN, stroke_width=5, tip_length=0.18)
        self.play(GrowFromCenter(versus), Indicate(verdict, color=P_WHITE, scale_factor=1.0), *warm_homes(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "fazit_zweck", during=warm_homes)

        self.play(FadeOut(caption), FadeOut(verdict), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 2 – Hydraulischer Abgleich

VALVE_CLOSE_S = 6.0
VALVE_OPEN_AT_S = 1.0
UNIT_SPEED = 0.36
FLOW_UNBALANCED = (2.0, 1.36, 0.73, 0.36)
FLOW_BALANCED = (1.0, 1.0, 1.0, 1.0)


def _pipe_stream(points, rate, *, color, color_end=None, full=2.0):
    """🚰 Water drops along a corner pipe — speed and number of drops follow the volume flow ``rate`` (1 = design flow, ``full`` = every drop shown)."""
    pts = [np.array(p, dtype=float) for p in points]
    length = float(sum(np.linalg.norm(b - a) for a, b in zip(pts, pts[1:])))
    return _stream(_polyline(pts), rate, color=color, color_end=color_end, count=max(4, round(length / 0.13)),
                   speed=UNIT_SPEED / length, radius=0.04, full=full)


def _room_row(x_left, width, count, cy, height, t=0.14):
    """🏠 Row of rooms in section — shared ceiling and floor slabs, partition walls between the rooms."""
    total = width * count
    ceiling = section_material(Rectangle(width=total + t, height=t)).move_to(np.array([x_left + total / 2, cy + height / 2, 0.0]))
    floor = section_material(Rectangle(width=total + t, height=t)).move_to(np.array([x_left + total / 2, cy - height / 2, 0.0]))
    walls = VGroup(*[section_material(Rectangle(width=t, height=height - t)).move_to(np.array([x_left + k * width, cy, 0.0]))
                     for k in range(count + 1)])
    layers = VGroup(_manim_module.section_layers([ceiling], _manim_module.ROOF_LAYERS, "bottom"),
                    _manim_module.section_layers([floor], _manim_module.FLOOR_LAYERS, "top"),
                    _manim_module.section_layers(list(walls), _manim_module.PARTITION_LAYERS, "left"))
    return {"shell": section_assembly(ceiling, walls, floor), "construction": layers, "floor_top": cy - height / 2 + t / 2,
            "ceil_bottom": cy + height / 2 - t / 2, "x_left": x_left, "x_right": x_left + total + t / 2, "width": width, "t": t}


def _cellar(row, x_left, floor_top, t=0.12):
    """🕳️ Plant cellar under a ``_room_row`` and on to ``x_left``: its walls, its floor and the slab above the part outside the rooms, with the ground at both sides."""
    top, bottom = row["floor_top"] - row["t"], floor_top - t
    x0, x1 = row["x_left"] - row["t"] / 2, row["x_right"]
    slab = section_material(Rectangle(width=x0 - x_left, height=row["t"])).move_to(np.array([(x_left + x0) / 2, top + row["t"] / 2, 0.0]))
    walls = VGroup(*[section_material(Rectangle(width=row["t"], height=top - bottom)).move_to(np.array([x, (top + bottom) / 2, 0.0]))
                     for x in (x_left + row["t"] / 2, x1 - row["t"] / 2)])
    base = section_material(Rectangle(width=x1 - x_left - 2 * row["t"], height=t)).move_to(np.array([(x_left + x1) / 2, bottom + t / 2, 0.0]))
    layers = VGroup(_manim_module.section_layers([slab, base], _manim_module.FLOOR_LAYERS, "top"), _manim_module.section_layers(list(walls), _manim_module.WALL_LAYERS, "left"))
    earth = VGroup(_soil(-7.0, x_left, row["floor_top"], depth=row["floor_top"] - bottom), _soil(x1, 7.0, row["floor_top"], depth=row["floor_top"] - bottom))
    return VGroup(earth, slab, walls, base, layers)


def _rear_window(x_left, floor_top, clear_h):
    """🪟 Window in the rear wall above a radiator, seen from inside: frame, glass and one transom."""
    unit = room_metre(clear_h)
    width, height = WINDOW_M[0] * unit, WINDOW_M[1] * unit
    centre = np.array([x_left + width / 2, floor_top + WINDOW_M[2] * unit + height / 2, 0.0])
    glass = Rectangle(width=width, height=height, color=P_CYAN, stroke_width=2.4, fill_color=P_CYAN, fill_opacity=0.22).move_to(centre)
    transom = Line(glass.get_left() + UP * height * 0.18, glass.get_right() + UP * height * 0.18, color=P_CYAN, stroke_width=2.0)
    return VGroup(glass, transom).set_z_index(-1)


RESIDENTS = ("ventilation-need-reader-upright", "shared-person-winter", "ventilation-need-reader-reclined", "demand-certificate-buyer")
WINDOW_M = (0.7, 1.15, 0.95)
RAD_DX, SUPPLY_DX, RETURN_DX = -1.07, -0.72, -0.88


def _residents(xs, floor_top, clear_h):
    """🛋️ Every room of a ``_room_row`` lived in at the room metre — a catalog bookshelf right of the radiator pipes and beside it one of four different occupants, seated or standing, turned to the free half of the room."""
    unit = room_metre(clear_h)
    pieces = []
    for k, x in enumerate(xs):
        shelf = furnish("ventilation-furnishing-bookshelf", unit, floor_top, left=x - 0.52)
        pieces.append(shelf)
        pieces.append(furnish(RESIDENTS[k % len(RESIDENTS)], unit, floor_top, left=float(shelf.get_right()[0]) + (0.24 if k % 2 else 0.05)))
    return VGroup(*pieces)


def _valve(center, opening):
    """🎚️ Handcrafted thermostatic radiator valve at the radiator's inlet — its knob follows the ``opening`` tracker (1 wide open … 0 shut) through the close-down clip."""
    group = fitted_staffage("demand-practice-valve", width=0.22, height=0.30, rate=0.0).move_to(np.array(center, dtype=float))
    group.add_updater(lambda m: m.seek(VALVE_OPEN_AT_S + (1.0 - float(np.clip(opening.get_value(), 0.0, 1.0))) * VALVE_CLOSE_S))
    return group


THERMO_RAMP = color_ramp([(0.0, COLD_BLUE), (0.5, GOOD_GREEN), (1.0, WARM_RED)])


class Beat2_HydraulischerAbgleich(Scene):
    NARRATION = [
        ("intro",
         "There is another gap between paper and practice, and this one is pure hydraulics.",
         "Zwischen Papier und Praxis gibt es noch eine Lücke, und die ist reine Hydraulik."),
        ("vorlauf",
         "A pump pushes hot water through the supply pipe to the radiator in every room.",
         "Eine Pumpe drückt heißes Wasser durch den Vorlauf bis zum Heizkörper in jedem Raum."),
        ("ruecklauf",
         "There it cools down and flows back to the pump through the return pipe.",
         "Dort kühlt es ab und fließt durch den Rücklauf wieder zur Pumpe zurück."),
        ("soll",
         "The calculation gives every room its own design flow. In the gauges the one stands for it.",
         "Die Berechnung gibt jedem Raum seinen eigenen Soll-Durchfluss. In den Anzeigen steht dafür die Eins."),
        ("unabgeglichen",
         "In practice it is distributed differently, because water takes the path of least resistance.",
         "In der Praxis verteilt es sich aber anders, denn Wasser nimmt den Weg des geringsten Widerstands."),
        ("unabgeglichen_naeh",
         "As a result the rooms near the pump get far more flow than calculated.",
         "Die Räume nahe der Pumpe bekommen dadurch weit mehr Durchfluss als berechnet."),
        ("folge",
         "We feel the consequence in the room: the near rooms overheat, and the distant ones stay cold.",
         "Die Folge spüren wir im Raum: Die nahen Räume überhitzen, und die fernen bleiben kalt."),
        ("folge_vorlauf",
         "Then the supply temperature is often simply turned up, so that the last room gets warm too.",
         "Oft wird dann einfach die Vorlauftemperatur hochgedreht, damit auch der letzte Raum warm wird."),
        ("abgleich",
         "Hydronic balancing is better. In it every valve is preset to fit.",
         "Besser ist ein hydraulischer Abgleich. Dabei wird jedes Ventil passend voreingestellt."),
        ("abgleich_ventil",
         r"It then lets through exactly the flow that the calculated room heat load $\dot{Q}_{\mathrm{H}}$ needs.",
         r"Es lässt dann genau den Durchfluss durch, den die berechnete Raumheizlast $\dot{Q}_{\mathrm{H}}$ braucht."),
        ("gewinn",
         r"Because every room now gets enough, the supply temperature $\theta_{\mathrm{VL}}$ can drop again.",
         r"Weil nun jeder Raum genug bekommt, kann die Vorlauftemperatur $\theta_{\mathrm{VL}}$ wieder sinken."),
        ("gewinn_jaz",
         "That is an important precondition for a good seasonal performance factor, SPF for short, that is for much delivered heat per electricity.",
         "Das ist eine wichtige Voraussetzung für eine gute Jahresarbeitszahl, kurz JAZ, also für viel abgegebene Wärme je Strom."),
        ("pflicht",
         "For new water-based systems from six units upwards this balancing is even mandatory under GEG § 60c.",
         "Bei neuen wassergeführten Anlagen ab sechs Einheiten ist dieser Abgleich nach GEG § 60c sogar Pflicht."),
    ]
    TOPIC_ENDS = ("ruecklauf", "folge_vorlauf", "abgleich_ventil")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Hydraulic balancing", "Hydraulischer Abgleich"))
        din = _din_ref(_references.cite(("gmodg", "p60c"), ("din-18380", "abgleich")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        width, count, t = 2.3, 4, 0.14
        row = _room_row(-4.0, width, count, 1.05, 1.7, t)
        cellar = _cellar(row, -6.72, -1.16)
        floor_top, ceil_bottom = row["floor_top"], row["ceil_bottom"]
        clear_h = ceil_bottom - floor_top
        xs = [-4.0 + width * (i + 0.5) for i in range(count)]
        y_sup, y_ret = -0.38, -0.74
        pump_c = np.array([-5.3, y_sup, 0.0])

        washes = VGroup(*[
            Rectangle(width=width - t, height=clear_h, stroke_width=0, fill_color=GOOD_GREEN, fill_opacity=0.0).move_to(
                np.array([x, (floor_top + ceil_bottom) / 2, 0.0]))
            for x in xs
        ])
        rads = VGroup(*[_heater(floor_top, clear_h, x + RAD_DX) for x in xs])
        residents = _residents(xs, floor_top, clear_h)
        windows = VGroup(*[_rear_window(x - width / 2 + t / 2 + 0.06, floor_top, clear_h) for x in xs])
        rad_low, rad_high = floor_top + 0.10, float(rads[0].get_top()[1]) - 0.08
        levels = [ValueTracker(0.5) for _ in xs]
        room_gate = ValueTracker(0.0)
        thermos = [thermometer_glyph(np.array([x + 0.84, floor_top + 0.30, 0.0]), height=1.0, tracker=lv, ramp=THERMO_RAMP, gate=room_gate, tick_color=CALC_CYAN) for x, lv in zip(xs, levels)]
        for th in thermos:
            th["group"].set_z_index(-1)

        x_in, x_out = [x + SUPPLY_DX for x in xs], [x + RETURN_DX for x in xs]
        x_rad = [float(r.get_right()[0]) for r in rads]

        def riser(x, y0, y1, x_end, colour):
            line = _polyline([(x, y0, 0), (x, y1, 0), (x_end, y1, 0)])
            return line.set_stroke(color=colour, width=3.2, opacity=0.55).set_fill(opacity=0)

        supply = VGroup(
            Line(pump_c + RIGHT * 0.30, np.array([x_in[-1], y_sup, 0.0]), color=WATER_HOT, stroke_width=3.2, stroke_opacity=0.55),
            *[riser(xi, y_sup, rad_high, xr, WATER_HOT) for xi, xr in zip(x_in, x_rad)],
        )
        back = VGroup(
            Line(np.array([x_out[-1], y_ret, 0.0]), np.array([pump_c[0], y_ret, 0.0]), color=COLD_BLUE, stroke_width=3.2, stroke_opacity=0.55),
            Line(np.array([pump_c[0], y_ret, 0.0]), pump_c + DOWN * 0.30, color=COLD_BLUE, stroke_width=3.2, stroke_opacity=0.55),
            *[riser(xo, y_ret, rad_low, xr, COLD_BLUE) for xo, xr in zip(x_out, x_rad)],
        )
        supply_name, return_name = [body_text(text, font_size=LABEL_FONT_SIZE - 2, color=colour).move_to(np.array([(x_in[1] + x_out[2]) / 2, y, 0.0]))
                                    for text, colour, y in ((tr("Supply, hot", "Vorlauf, heiß"), WATER_HOT, y_sup + 0.19), (tr("Return, cooled", "Rücklauf, abgekühlt"), COLD_BLUE, y_ret - 0.22))]
        pump = fitted_staffage("shared-pump-run-high", width=0.6, height=0.6, rate=1.0, loop=True).move_to(pump_c)
        pump_tag = body_text(tr("Pump", "Pumpe"), font_size=LABEL_FONT_SIZE - 2, color=P_ORANGE).move_to(pump_c + LEFT * 0.82)

        vl = ValueTracker(0.55)
        vl_gate = ValueTracker(0.0)
        vl_th = thermometer_glyph(np.array([-4.75, 0.52, 0.0]), height=1.0, tracker=vl, ramp=THERMO_RAMP, gate=vl_gate, tick_color=CALC_CYAN)
        vl_th["group"].set_z_index(-1)
        vl_lead = DashedLine(np.array([-4.75, 0.40, 0.0]), np.array([-4.75, y_sup + 0.05, 0.0]), color=WATER_HOT, stroke_width=1.8)
        vl_tag = math_label(r"\theta_{\mathrm{VL}}", at=np.array([-4.75, 1.66, 0.0]), size=BODY_FONT_SIZE, color=WATER_HOT)

        flows = [ValueTracker(1.0) for _ in xs]
        sections = [ValueTracker(0.0) for _ in xs]
        for k, sec in enumerate(sections):
            sec.add_updater(lambda m, k=k: m.set_value(sum(f.get_value() for f in flows[k:])))
        opens = [ValueTracker(1.0) for _ in xs]
        valves = [_valve(np.array([(xr + xo) / 2 + 0.02, rad_high, 0.0]), op) for xr, xo, op in zip(x_rad, x_out, opens)]

        feed_on, back_on = ValueTracker(0.0), ValueTracker(0.0)
        mid_colour = interpolate_color(ManimColor(WATER_HOT), ManimColor(COLD_BLUE), 0.5)
        sec_feed = [_gated(s, feed_on) for s in sections]
        flow_feed = [_gated(f, feed_on) for f in flows]
        sec_back = [_gated(s, back_on) for s in sections]
        flow_back = [_gated(f, back_on) for f in flows]
        sup_starts = [pump_c + RIGHT * 0.30] + [np.array([xi, y_sup, 0.0]) for xi in x_in[:-1]]
        ret_ends = [np.array([pump_c[0], y_ret, 0.0])] + [np.array([xo, y_ret, 0.0]) for xo in x_out[:-1]]
        feed_streams, back_streams = VGroup(), VGroup()
        for k in range(count):
            b = np.array([x_in[k], y_sup, 0.0])
            if np.linalg.norm(b - sup_starts[k]) > 0.05:
                feed_streams.add(_pipe_stream([sup_starts[k], b], sec_feed[k], color=WATER_HOT, full=float(count)))
            feed_streams.add(_pipe_stream([(x_in[k], y_sup, 0), (x_in[k], rad_high, 0), (x_rad[k], rad_high, 0)],
                                          flow_feed[k], color=WATER_HOT))
            back_streams.add(_pipe_stream([(x_rad[k], rad_low, 0), (x_out[k], rad_low, 0), (x_out[k], y_ret, 0)], flow_back[k],
                                          color=mid_colour, color_end=COLD_BLUE))
            back_streams.add(_pipe_stream([np.array([x_out[k], y_ret, 0.0]), ret_ends[k]], sec_back[k], color=COLD_BLUE, full=float(count)))

        gauge_y = -1.72
        gauge_gate = ValueTracker(0.0)
        gauges, readouts, halves = [], [], []
        for k, x in enumerate(xs):
            g = meter("x", length=1.3, thickness=0.20, color=GOOD_GREEN, vertical=False)
            g["group"].remove(g["label"])
            VGroup(g["track"], g["fill"]).move_to(np.array([x - 0.30, gauge_y, 0.0]))
            g["fill"].move_to(g["track"].get_center())
            half = ValueTracker(0.0)
            half.add_updater(lambda m, f=flows[k]: m.set_value(f.get_value() / 2))
            bind_meter(g, half)
            mid_tick = Line(g["track"].get_center() + UP * 0.10, g["track"].get_center() + UP * 0.20, color=CALC_CYAN, stroke_width=2.4)
            read = _dim_readout(lambda f=flows[k]: label_number(f.get_value(), 1), np.array([x + 0.50, gauge_y - 0.07, 0.0]),
                                gauge_gate, size=LABEL_FONT_SIZE, color=P_WHITE)
            gauges.append(VGroup(g["track"], g["fill"], mid_tick))
            readouts.append(read)
            halves.append(half)
        gauge_title = math_label(tr(r"\dot{V}/\dot{V}_{\mathrm{design}}", r"\dot{V}/\dot{V}_{\mathrm{soll}}"), at=np.array([-5.30, gauge_y - 0.09, 0.0]),
                                 size=LABEL_FONT_SIZE, color=CALC_CYAN)
        gauge_set = VGroup(gauge_title, *gauges)

        def heat(rt):
            heads = [_warm_top(piece) for piece in residents[1::2]]
            return [ripples(heads, r_max=0.24, color=_scenery.WARMTH, cycles=max(1.0, rt / 1.4)), *[ripples([np.array([x_rad[k] + 0.02, float(rads[k].get_center()[1]), 0.0])], facing=0.0, r_max=0.14 + 0.36 * float(np.clip(levels[k].get_value(), 0.0, 1.0)),
                            color=_scenery.WARMTH, cycles=max(1.0, rt / 1.4)) for k in range(count)]]

        self.add(*flows, *sections, *halves, *opens, *sec_feed, *flow_feed, *sec_back, *flow_back, *readouts,
                 *[th["column"] for th in thermos], vl_th["column"])

        self.play(Create(row["shell"]), FadeIn(row["construction"]), FadeIn(washes), FadeIn(windows), FadeIn(cellar), run_time=1.4)
        self.play(FadeIn(rads), FadeIn(residents), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.2, during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vorlauf"))
        self.play(Create(supply), FadeIn(pump), FadeIn(pump_tag), FadeIn(supply_name), run_time=1.6)
        self.add(feed_streams)
        self.play(feed_on.animate.set_value(1.0), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "vorlauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ruecklauf"))
        self.play(Create(back), FadeIn(return_name), run_time=1.4)
        self.add(back_streams)
        self.play(back_on.animate.set_value(1.0), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "ruecklauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "soll"))
        self.play(Indicate(pump_tag, color=P_WHITE, scale_factor=1.0), *heat(0.6), run_time=0.6)
        self.play(*heat(0.8), run_time=0.8)
        self.play(FadeIn(gauge_set), gauge_gate.animate.set_value(1.0), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "soll", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unabgeglichen"))
        self.play(*[fl.animate.set_value(f) for fl, f in zip(flows, FLOW_UNBALANCED)],
                  feed_on.animate.set_value(1.0), back_on.animate.set_value(1.0), *heat(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "unabgeglichen", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unabgeglichen_naeh"))
        near = VGroup(*[SurroundingRectangle(VGroup(gauges[k], readouts[k]), color=WARM_RED, buff=_theme_module.UI_SPACING, corner_radius=0,
                                             stroke_width=_theme_module.CHROME_BORDER) for k in (0, 1)])
        self.play(Create(near), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "unabgeglichen_naeh", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "folge"))
        verdicts = VGroup(*[
            body_text(text, font_size=LABEL_FONT_SIZE, color=colour).move_to(np.array([x, ceil_bottom + 0.36, 0.0]))
            for x, text, colour in zip(xs, (tr("too hot", "zu heiß"), tr("too hot", "zu heiß"), tr("too cold", "zu kalt"), tr("too cold", "zu kalt")), (WARM_RED, WARM_RED, COLD_BLUE, COLD_BLUE))
        ])
        tints = [(WARM_RED, 0.16), (WARM_RED, 0.10), (COLD_BLUE, 0.10), (COLD_BLUE, 0.16)]
        self.play(FadeOut(near), FadeOut(gauge_set), gauge_gate.animate.set_value(0.0), run_time=0.6)
        self.play(*heat(1.0), run_time=1.0)
        self.play(
            *[FadeIn(th["group"]) for th in thermos], *[FadeIn(th["tick"]) for th in thermos], room_gate.animate.set_value(1.0),
            *[lv.animate.set_value(v) for lv, v in zip(levels, (0.78, 0.66, 0.36, 0.28))],
            *[w.animate.set_fill(c, opacity=o) for w, (c, o) in zip(washes, tints)],
            LaggedStart(*[FadeIn(v) for v in verdicts], lag_ratio=0.2), *heat(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "folge", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "folge_vorlauf"))
        self.play(FadeOut(verdicts), FadeIn(vl_th["group"]), FadeIn(vl_th["tick"]), FadeIn(vl_tag), Create(vl_lead),
                  vl_gate.animate.set_value(1.0), *heat(1.0), run_time=1.0)
        self.play(*heat(0.6), run_time=0.6)
        self.play(vl.animate.set_value(0.85),
                  *[lv.animate.set_value(v) for lv, v in zip(levels, (0.90, 0.76, 0.46, 0.36))], *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "folge_vorlauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "abgleich"))
        self.play(*heat(2.2), run_time=2.2)
        self.play(*[FadeIn(v) for v in valves], *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "abgleich", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "abgleich_ventil"))
        self.play(FadeIn(gauge_set), gauge_gate.animate.set_value(1.0), run_time=1.0)
        self.play(
            *[op.animate.set_value(v) for op, v in zip(opens, (0.30, 0.45, 0.80, 1.0))],
            *[fl.animate.set_value(f) for fl, f in zip(flows, FLOW_BALANCED)],
            *[lv.animate.set_value(0.5) for lv in levels],
            *[w.animate.set_fill(GOOD_GREEN, opacity=0.07) for w in washes],
            feed_on.animate.set_value(1.0), back_on.animate.set_value(1.0), *heat(2.6), run_time=2.6)
        hold_for(self, self.NARRATION, "abgleich_ventil", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gewinn"))
        self.play(FadeOut(gauge_set), gauge_gate.animate.set_value(0.0),
                  *heat(0.8), run_time=0.8)
        self.play(*heat(2.0), run_time=2.0)
        self.play(vl.animate.set_value(0.40), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "gewinn", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gewinn_jaz"))
        jaz = ValueTracker(0.25)
        jaz_meter = meter("JAZ", length=1.3, thickness=0.36, color=GOOD_GREEN)
        jaz_meter["group"].move_to(np.array([-5.95, 1.14, 0.0]))
        bind_meter(jaz_meter, jaz)
        panel, box, items = math_panel([
            ("ab", tr(r"\text{Balancing}", r"\text{Abgleich}"), GOOD_GREEN), (None, r"\to", P_WHITE),
            ("vl", tr(r"\theta_{\mathrm{VL}}\;\text{drops}", r"\theta_{\mathrm{VL}}\;\text{sinkt}"), WATER_HOT), (None, r"\to", P_WHITE),
            ("jaz", tr(r"\text{SPF}\uparrow", r"\text{JAZ}\uparrow"), GOOD_GREEN),
        ], edge_buff=1.76)
        duty = note_line(tr("mandatory for new water-based systems with 6+ units — § 60c", "Pflicht bei neuen wassergeführten Anlagen ab 6 Einheiten — § 60c"), color=P_PRIMARY)
        jaz_def = note_line(tr("SPF (JAZ, VDI 4650 Blatt 1:2024-02) = delivered heat / electricity used", "JAZ (VDI 4650 Blatt 1:2024-02) = abgegebene Wärme / eingesetzter Strom"), color=GOOD_GREEN)
        self.play(Create(box), FadeIn(panel), FadeIn(jaz_meter["group"]), FadeIn(jaz_def), run_time=1.2)
        ring_vl = highlight_param(items, "vl", color=WATER_HOT)
        self.play(Create(ring_vl), *heat(1.4), run_time=1.4)
        ring_jaz = highlight_param(items, "jaz", color=GOOD_GREEN)
        self.play(FadeOut(ring_vl), Create(ring_jaz), jaz.animate.set_value(0.85), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "gewinn_jaz", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "pflicht"))
        self.play(FadeOut(ring_jaz), FadeOut(jaz_def), run_time=0.5)
        self.play(*heat(1.0), run_time=1.0)
        self.play(FadeIn(duty), run_time=0.8)
        hold_for(self, self.NARRATION, "pflicht", during=heat)

        for mob in (*feed_streams, *back_streams, *sections, *halves, *readouts, *[th["column"] for th in thermos], vl_th["column"]):
            mob.clear_updaters()
        self.play(FadeOut(caption), FadeOut(duty), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 3 – Die Serie im Rückblick

COL_NUTZ, COL_END, COL_PRIM = semio_color("secondary"), semio_color("danger"), semio_color("info")
COL_END_TXT = interpolate_color(ManimColor(COL_END), ManimColor("#FFFFFF"), 0.4)
COL_POWER = P_WHITE
LOSS_COLOURS = (semio_color("primary"), semio_color("tertiary"), semio_color("warning"), semio_color("success"))
LOSS_VALUES = tuple(int(v) for v in np.diff(np.concatenate([[CHAIN_NUTZ], np.round(CHAIN_NUTZ * np.cumprod(CHAIN_E_FACTORS))])))
STAGE_Y, STAGE_UNIT = -0.55, 0.0115
X_A, X_B, X_C = -3.05, -0.92, 1.95
X_B_WP, X_C_WP = -0.42, 2.45
CUT_X = (-3.55, -1.45, 1.30)
METER_X, TANK_X = -2.35, 0.62
GAS_METER_TURN_S = 4.0
BOILER_HUNG_M = 1.0
STORE_CHARGE_S = 900.0
CLASS_X, CHIP_X = 6.25, 5.10
PIPE_Y = STAGE_Y - 0.16


def _stack(x, colours, *, width=0.5):
    """📊 Vertical stack of segments whose heights follow value trackers — a quantity as a drawn length."""
    heights = [ValueTracker(0.0) for _ in colours]

    def build():
        out, cursor = VGroup(), STAGE_Y
        for h, colour in zip(heights, colours):
            v = h.get_value() * STAGE_UNIT
            if v > 0.004:
                out.add(Rectangle(width=width, height=v, color=colour, stroke_width=1.2, fill_color=colour,
                                  fill_opacity=0.8).move_to(np.array([x, cursor + v / 2, 0.0])))
            cursor += v
        return out

    return {"mob": always_redraw(build), "heights": heights, "x": x,
            "total": lambda: float(sum(h.get_value() for h in heights)),
            "top": lambda: STAGE_Y + sum(h.get_value() for h in heights) * STAGE_UNIT}


def _class_scale(x, top, bottom):
    """🌈 Vertical A+ … H certificate scale — one band per class, A+ on top."""
    band_h = (top - bottom) / len(CHAIN_CLASSES)
    bands, centres = VGroup(), {}
    for i, (letter, _bound, colour) in enumerate(CHAIN_CLASSES):
        rect = Rectangle(width=0.62, height=band_h, color=colour, fill_color=colour, fill_opacity=0.9,
                         stroke_width=1.0).move_to(np.array([x, top - band_h * (i + 0.5), 0.0]))
        text = body_text(letter, font_size=LABEL_FONT_SIZE - 5, color=P_DEEP_DARK).move_to(rect.get_center())
        bands.add(VGroup(rect, text))
        centres[letter] = rect.get_center()
    return {"bands": bands, "centres": centres}


def _class_chip(letter, colour, at):
    """🏅 Efficiency-class letter on a coloured tile."""
    tile = RoundedRectangle(width=0.54, height=0.54, corner_radius=0, color=colour, stroke_width=_theme_module.CHROME_BORDER,
                            fill_color=colour, fill_opacity=0.95)
    mark = body_text(letter, font_size=BODY_FONT_SIZE + 6, color=P_DEEP_DARK).move_to(tile.get_center())
    return VGroup(tile, mark).move_to(at)


def _gas_meter(center, rate):
    """⏱️ Handcrafted bellows gas meter on the house line — the test-dial pointer turns with the gas ``rate`` tracker by seeking through the ``run`` clip."""
    group = fitted_staffage("shared-gas-meter-run", width=0.50, height=0.60, rate=0.0).move_to(np.array(center, dtype=float))
    turns = _clock.rate_integral(0.25)

    def turn(m):
        m.seek((turns(float(rate.get_value())) % 1.0) * GAS_METER_TURN_S)

    group.add_updater(turn)
    return group


def _store(center, width, height, level=1.0):
    """🛢️ Hot-water cylinder of the building — ``level`` is a 0–1 tracker that seeks the charge-up clip, so the shown charge is the scenario state."""
    tracker = ValueTracker(level)
    group = fitted_staffage("shared-tank-charge-up", width=width, height=height, rate=0.0).move_to(np.array(center, dtype=float))
    group.add_updater(lambda m: m.seek(float(np.clip(tracker.get_value(), 0.0, 1.0)) * STORE_CHARGE_S))
    return {"group": group, "fill": VGroup(), "level": tracker}


def _boiler(floor_y, room_h, x):
    """🔥 Wall-hung gas boiler at true size, its right edge on the inner wall face at ``x`` and its foot ``BOILER_HUNG_M`` above the floor."""
    unit = room_metre(room_h)
    unit_box = staffage("shared-boiler-heating-cycle", unit=unit)
    return staffage_motion("shared-boiler-heating-cycle", unit=unit, rate=BOILER_RATE,
                           anchor=np.array([x - float(unit_box.get_right()[0]), floor_y + BOILER_HUNG_M * unit - float(unit_box.get_bottom()[1]), 0.0]))


def _tile(cx, title, detail, colour):
    """🗂️ One video of the series — framed slot with its title and what it contributed."""
    frame = RoundedRectangle(width=2.54, height=2.70, corner_radius=0, color=colour, stroke_width=2.0).move_to(
        np.array([cx, 0.45, 0.0]))
    name = math_label(rf"\text{{{title}}}", np.array([cx, -0.36, 0.0]), size=BODY_FONT_SIZE - 2, color=colour)
    detail = math_label(detail, np.array([cx, -0.74, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_WHITE)
    return VGroup(frame, name, detail)


class Beat3_SerienAbschluss(Scene):
    NARRATION = [
        ("intro",
         "So five videos have become one continuous calculation. It is worth seeing it once in one piece.",
         "Aus fünf Videos ist damit eine durchgehende Rechnung geworden. Es lohnt sich, sie einmal am Stück zu sehen."),
        ("kette_grund",
         "At the beginning there were the fundamentals. They gave us the units we calculate with.",
         "Am Anfang standen die Grundlagen. Sie gaben uns die Einheiten, mit denen wir rechnen."),
        ("kette_lueften",
         "Ventilation gave us the air flow and the heat it carries, in winter as in summer.",
         "Die Lüftung gab uns den Luftstrom und die Wärme, die er trägt, im Winter wie im Sommer."),
        ("kette_heizen",
         "In heating we determined the heat flows that pass through the envelope in winter.",
         "Beim Heizen haben wir die Wärmeströme bestimmt, die im Winter durch die Hülle gehen."),
        ("kette_kuehlen",
         "In cooling the flows of summer were added, with the sun as a major load.",
         "Beim Kühlen kamen die Ströme des Sommers dazu, mit der Sonne als großer Last."),
        ("bilanz",
         "This video has turned them into a balance. It starts in the room, with the useful energy $Q_{h}$.",
         "Dieses Video hat daraus eine Bilanz gemacht. Sie beginnt im Raum, bei der Nutzenergie $Q_{h}$."),
        ("bilanz_zaehler",
         "From there it leads out to the meter, that is to the final energy $Q_{E}$.",
         "Von dort führt sie hinaus bis zum Zähler, also zur Endenergie $Q_{E}$."),
        ("bilanz_quelle",
         "And it goes even further, to the source and thus to the primary energy $Q_{P}$.",
         "Und sie geht noch weiter, bis zur Quelle und damit zur Primärenergie $Q_{P}$."),
        ("bilanz_ausweis",
         "At the end stands the certificate, on which we read the class of the final energy.",
         "Am Ende steht der Ausweis, auf dem wir die Klasse der Endenergie ablesen."),
        ("zahlen_nutz",
         r"In numbers this path looks like this: in the room we start with $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ of useful energy.",
         r"In Zahlen sieht dieser Weg so aus: Im Raum starten wir mit $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ Nutzenergie."),
        ("zahlen_zaehler",
         r"With the gas boiler the system losses are added. With $e_{E}=1.40$, which has no unit, the meter shows $Q_{E}=140\,\mathrm{kWh/(m^2\,a)}$.",
         r"Beim Gaskessel kommen die Anlagenverluste dazu. Mit $e_{E}=1{,}40$, ohne Einheit, zeigt der Zähler $Q_{E}=140\,\mathrm{kWh/(m^2\,a)}$."),
        ("zahlen_quelle",
         r"To the source we go on with $f_{P}=1.1$, again without a unit. There it is $Q_{P}=154\,\mathrm{kWh/(m^2\,a)}$ of primary energy.",
         r"Bis zur Quelle rechnen wir mit $f_{P}=1{,}1$ weiter, auch das ohne Einheit. Dort sind es $Q_{P}=154\,\mathrm{kWh/(m^2\,a)}$ Primärenergie."),
        ("zahlen_buchstabe",
         "But the letter on the certificate follows from the final energy $Q_{E}$ alone.",
         "Der Buchstabe auf dem Ausweis folgt aber allein aus der Endenergie $Q_{E}$."),
        ("zahlen_wp",
         r"The heat pump delivers the same useful energy as heat. But we only have to buy $Q_{E}=31\,\mathrm{kWh/(m^2\,a)}$ of electricity.",
         r"Die Wärmepumpe liefert dieselbe Nutzenergie als Wärme. Kaufen müssen wir aber nur $Q_{E}=31\,\mathrm{kWh/(m^2\,a)}$ Strom."),
        ("zahlen_wp_quelle",
         r"With $f_{P}=1.8$ for electricity, this makes $Q_{P}=56\,\mathrm{kWh/(m^2\,a)}$ at the source.",
         r"Mit $f_{P}=1{,}8$ für Strom sind das an der Quelle $Q_{P}=56\,\mathrm{kWh/(m^2\,a)}$."),
        ("zahlen_wp_buchstabe",
         "That is why the heat pump also gets a different letter.",
         "Deshalb steht bei der Wärmepumpe auch ein anderer Buchstabe."),
        ("outro_wand",
         "That is the whole path. It began at a cold wall in January.",
         "Das ist der ganze Weg. Begonnen hat er an einer kalten Wand im Januar."),
        ("outro_zahl",
         "And it ends at the efficiency class a landlord shows to a new tenant.",
         "Und er endet bei der Effizienzklasse, die ein Vermieter einem neuen Mieter zeigt."),
    ]
    TOPIC_ENDS = ("kette_kuehlen", "bilanz_ausweis", "zahlen_buchstabe", "zahlen_wp_buchstabe")

    def construct(self):
        apply_scene_style(self)
        morph_stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The series in review", "Die Serie im Rückblick"))
        din = _din_ref(_references.cite(("din-ts-18599-1", "primaerenergie"), ("gmodg", "p22")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        xs = (-5.40, -2.70, 0.0, 2.70, 5.40)
        small = 0.36
        anchor = np.array([xs[0] - 0.55, 1.62, 0.0])
        lamp = pendant_lamp(anchor, 0.9, on_cast="shared-lamp-winter", off_cast="shared-lamp-off-winter")
        gauge = thermometer_glyph(np.array([xs[0] + 0.62, 0.22, 0.0]), height=1.15, color=P_RED, level=0.0)
        glow = lambda rt: [ripples([lamp["bulb"].get_center()], r_max=0.55, color=_scenery.WARMTH, down=True, cycles=max(1.0, rt / 1.4))]
        hs_vent = detail_house_windows(house_section(np.array([xs[1], 0.78, 0.0]), scale=small))
        vent_shut, vent_open = hs_vent["windows"][0]["sash"], _ajar(hs_vent["windows"][0], 0.9)
        hs_heat = detail_house_windows(house_section(np.array([xs[2], 0.78, 0.0]), scale=small))
        hs_cool = detail_house_windows(house_section(np.array([xs[3] + 0.38, 0.78, 0.0]), scale=small))
        hs_small = detail_house_windows(house_section(np.array([xs[4], 0.78, 0.0]), scale=small))
        sun_beams = daylight(hs_cool, _scenery.SEASON_ELEVATION["july"], _scenery.SEASON_OFFSETS["july"], reach=0.92, gap=0.32)
        sun_small = sun_glyph(sun_beams["sun_c"]).scale(0.3)
        beam_paths = sun_beams["paths"]
        heat_paths = [smooth_path([(xs[2] + 0.25, y, 0), (xs[2] + 0.65, y + 0.02, 0), (xs[2] + 1.05, y + 0.04, 0)])
                      for y in (0.50, 0.78, 1.06)]
        tiles = VGroup(
            _tile(xs[0], tr("1 · Fundamentals", "1 · Grundlagen"), r"\Phi,\;Q,\;\Delta\theta", P_YELLOW),
            _tile(xs[1], tr("2 · Ventilation", "2 · Lüftung"), r"\dot{V},\;\dot{Q}_{\mathrm{V}}", VENT_BLUE),
            _tile(xs[2], tr("3 · Heating", "3 · Heizen"), tr(r"\text{Losses & gains}", r"\text{Verluste & Gewinne}"), P_ORANGE),
            _tile(xs[3], tr("4 · Cooling", "4 · Kühlen"), tr(r"\text{Summer loads}", r"\text{Sommerlasten}"), P_CYAN),
            _tile(xs[4], tr("5 · Energy balance", "5 · Energiebilanz"), tr(r"\text{Law & certificate}", r"\text{Gesetz & Ausweis}"), P_PRIMARY),
        )
        line_y = -1.18
        thread = smooth_path([(-6.0, line_y, 0), (0.0, line_y, 0), (6.0, line_y, 0)])
        thread_guide = flow_guides(VGroup(thread), P_WHITE, opacity=0.35)
        pace = ValueTracker(1.0)
        thread_flow = _stream(thread, pace, color=P_WHITE, count=12, speed=0.10, radius=0.05)

        self.play(LaggedStart(*[FadeIn(tile, shift=DOWN * 0.1) for tile in tiles], lag_ratio=0.25), run_time=2.0)
        self.play(LaggedStart(*[FadeIn(picture) for picture in (VGroup(lamp["group"], gauge["group"]), hs_vent["group"], hs_heat["group"],
                                                                VGroup(hs_cool["group"], sun_small), hs_small["group"])], lag_ratio=0.3), Create(thread_guide), run_time=2.2)
        self.add(thread_flow, gauge["column"])
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 2.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_grund"))
        self.play(FadeOut(thread_guide), pace.animate.set_value(0.0), run_time=0.6)
        self.remove(thread_flow)
        self.play(tiles[0][0].animate.set_stroke(width=3.6), run_time=1.0)
        self.play(gauge["level"].animate.set_value(0.8), lamp["on"].animate.set_opacity(1), lamp["off"].animate.set_opacity(0), *glow(1.6),
                  run_time=1.6)
        hold_for(self, self.NARRATION, "kette_grund", during=glow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_lueften"))
        self.play(tiles[1][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(FadeOut(vent_shut), FadeIn(vent_open), run_time=0.8)
        hold_for(self, self.NARRATION, "kette_lueften")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_heizen"))
        leaving = [(heat_paths, P_RED, P_ORANGE)]
        self.play(tiles[2][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(flow_animation(leaving, waves=3, radius=0.05, cycles=2.0), run_time=1.8)
        hold_for(self, self.NARRATION, "kette_heizen",
                 during=lambda rt: [flow_animation(leaving, waves=3, radius=0.05, cycles=max(1.0, rt / 0.9))])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_kuehlen"))
        self.play(tiles[3][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(shine(sun_beams), run_time=1.8)
        hold_for(self, self.NARRATION, "kette_kuehlen",
                 during=lambda rt: [pulse_flashes(beam_paths, P_YELLOW, repeats=max(1, int(rt / 1.6)), width=3.5)])

        hs = detail_house_windows(house_section(np.array([-5.15, STAGE_Y + 0.768, 0.0]), scale=0.64))
        bl, br = hs["bottom_left"], hs["bottom_right"]
        room_h = hs["w_height"] / 2
        rad = _heater(float(bl[1]), room_h, float(hs["x_l"]))
        soil = _soil(-6.75, TANK_X + 0.55, float(bl[1]), depth=0.34)
        boiler = _boiler(float(bl[1]), room_h, float(hs["x_r"]) - 0.02)
        boiler_x, boiler_foot = float(boiler.get_center()[0]), float(boiler.get_bottom()[1])
        person = furnish("ventilation-need-reader-upright", room_metre(room_h), float(bl[1]), left=float(hs["x_l"]) + 0.55)
        shelf = furnish("ventilation-furnishing-bookshelf", room_metre(room_h), float(hs["level_1"].get_top()[1]), right=float(hs["x_r"]) - 0.10)
        shelf = VGroup(shelf, furnish("shared-person-winter", room_metre(room_h), float(hs["level_1"].get_top()[1]), right=float(shelf.get_left()[0]) - 0.35))
        gas = ValueTracker(0.0)
        gas_path = _polyline([(TANK_X, STAGE_Y + 0.05, 0), (TANK_X, PIPE_Y, 0), (boiler_x, PIPE_Y, 0), (boiler_x, boiler_foot, 0)])
        pipe = VGroup(
            Line(np.array([TANK_X, STAGE_Y, 0.0]), np.array([TANK_X, PIPE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
            Line(np.array([TANK_X, PIPE_Y, 0.0]), np.array([boiler_x, PIPE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
            Line(np.array([boiler_x, PIPE_Y, 0.0]), np.array([boiler_x, boiler_foot, 0.0]), color=COL_PRIM, stroke_width=2.4),
        )
        gas_flow = _stream(gas_path, gas, color=COL_PRIM, color_end=COL_END, count=14, speed=0.09, radius=0.05)
        meter_dial = _gas_meter(np.array([METER_X, STAGE_Y + 0.95, 0.0]), gas)
        lens = Square(side_length=0.84, color=COL_END_TXT, stroke_width=_theme_module.CHROME_BORDER).move_to(np.array([METER_X, STAGE_Y + 0.95, 0.0]))
        spot = Square(side_length=0.35 * room_metre(room_h), stroke_width=0, fill_color=COL_END_TXT, fill_opacity=1.0).move_to(np.array([METER_X, PIPE_Y, 0.0]))
        meter_glyph = VGroup(spot, lens, meter_dial, *[DashedLine(spot.get_corner(small), lens.get_corner(big), color=COL_END_TXT, stroke_width=1.4, stroke_opacity=0.6)
                                                       for small, big in ((UL, DL), (UR, DR))])
        tank = energy_tank(np.array([TANK_X, STAGE_Y + 0.33, 0.0]), height=0.60, width=0.46, color=COL_PRIM, level=1.0)
        scale = _class_scale(CLASS_X, STAGE_Y + 1.90, STAGE_Y)
        cuts = VGroup(*[DashedLine(np.array([x, STAGE_Y + 0.02, 0.0]), np.array([x, 1.70, 0.0]), color=c, stroke_width=2.2,
                                   dash_length=0.12)
                        for x, c in zip(CUT_X, (COL_NUTZ, COL_END_TXT, COL_PRIM))])
        names = VGroup(*[body_text(t, font_size=LABEL_FONT_SIZE, color=c).move_to(np.array([x, 1.92, 0.0]))
                         for x, t, c in zip(CUT_X, (tr("Room", "Raum"), tr("Meter", "Zähler"), tr("Source", "Quelle")), (COL_NUTZ, COL_END_TXT, COL_PRIM))])
        ausweis = body_text(tr("Certificate", "Ausweis"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).move_to(np.array([CLASS_X, STAGE_Y + 2.38, 0.0]))
        warm_spots = [_warm_top(piece) for piece in (rad, person, boiler, shelf[1])]

        def heat(rt):
            return warmth(hs, rt, warm_spots, reach=0.3)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz"))
        self.play(tiles[4][0].animate.set_stroke(width=3.6), run_time=1.2)
        _freeze(gauge["column"])
        self.play(FadeOut(tiles),
                  FadeOut(VGroup(lamp["group"], gauge["group"], gauge["column"], hs_vent["group"], vent_open, hs_heat["group"], hs_cool["group"], sun_small,
                                 sun_beams["group"])), run_time=0.5)
        self.play(morph_stage.transition("demand.practice.series.small-house-to-balance-house", source=hs_small["group"], target=hs["group"]), run_time=1.5)
        self.play(FadeIn(rad), FadeIn(boiler), FadeIn(person), FadeIn(shelf), FadeIn(soil), Create(cuts[0]), FadeIn(names[0]), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "bilanz", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz_zaehler"))
        self.add(gas_flow)
        self.play(Create(pipe), FadeIn(meter_glyph), gas.animate.set_value(1.0), Create(cuts[1]), FadeIn(names[1]),
                  *heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "bilanz_zaehler", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz_quelle"))
        self.add(tank["fill"])
        self.play(FadeIn(tank["group"]), Create(cuts[2]), FadeIn(names[2]), tank["level"].animate.set_value(0.8),
                  *heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "bilanz_quelle", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz_ausweis"))
        self.play(gas.animate.set_value(0.0), FadeIn(scale["bands"], shift=LEFT * 0.2), FadeIn(ausweis), *heat(1.6),
                  run_time=1.6)
        hold_for(self, self.NARRATION, "bilanz_ausweis", during=heat)

        stack_a = _stack(X_A, [COL_NUTZ])
        stack_b = _stack(X_B, [COL_NUTZ, *LOSS_COLOURS])
        stack_c = _stack(X_C, [COL_NUTZ, *LOSS_COLOURS, COL_PRIM])
        stack_bw = _stack(X_B_WP, [COL_POWER], width=0.28)
        stack_cw = _stack(X_C_WP, [COL_POWER, COL_PRIM], width=0.28)
        guide = DashedLine(np.array([X_A - 0.25, STAGE_Y + CHAIN_NUTZ * STAGE_UNIT, 0.0]),
                           np.array([X_C + 0.25, STAGE_Y + CHAIN_NUTZ * STAGE_UNIT, 0.0]), color=P_WHITE, stroke_width=1.6,
                           dash_length=0.10, stroke_opacity=0.5)

        e_gas_txt, f_gas_txt = label_number(CHAIN_END / CHAIN_NUTZ, 2), label_number(CHAIN_FP_GAS, 1)
        frac = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"

        def _step_panel(parts):
            return math_panel(parts, size=24, edge_buff=2.12)

        panel_h = _step_panel([
            ("qh", r"Q_{h}", COL_NUTZ), (None, "=", P_WHITE), (None, rf"{CHAIN_NUTZ}\,{frac}", COL_NUTZ),
        ])
        panel_e = _step_panel([
            ("qe", r"Q_{E}=Q_{h}\cdot e_{E}", COL_END_TXT), (None, "=", P_WHITE),
            (None, rf"{CHAIN_NUTZ}\,{frac}\cdot {e_gas_txt}", COL_END_TXT), ("result", rf"=\;\,{CHAIN_END}\,{frac}", COL_END_TXT),
        ])
        panel_p = _step_panel([
            ("qp", r"Q_{P}=Q_{E}\cdot f_{P}", COL_PRIM), (None, "=", P_WHITE),
            (None, rf"{CHAIN_END}\,{frac}\cdot {f_gas_txt}", COL_PRIM), ("result", rf"=\;\,{CHAIN_PRIM}\,{frac}", COL_PRIM),
        ])
        e_wp_txt, f_wp_txt = label_number(CHAIN_END_WP / CHAIN_NUTZ, 2), label_number(CHAIN_FP_STROM, 1)
        panel_ew = _step_panel([
            (None, r"Q_{E}=Q_{h}\cdot e_{E}", COL_END_TXT), (None, "=", P_WHITE),
            (None, rf"{CHAIN_NUTZ}\,{frac}\cdot {e_wp_txt}\;=\;{CHAIN_END_WP}\,{frac}", COL_END_TXT),
        ])
        panel_pw = _step_panel([
            (None, r"Q_{P}=Q_{E}\cdot f_{P}", COL_PRIM), (None, "=", P_WHITE),
            (None, rf"{CHAIN_END_WP}\,{frac}\cdot {f_wp_txt}", COL_PRIM), ("result", rf"\approx\;\,{CHAIN_PRIM_WP}\,{frac}", COL_PRIM),
        ])

        def _lead(panel):
            return [Create(panel[1]), FadeIn(VGroup(*[part for part in panel[0] if part is not panel[2]["result"]]))]

        def top_read(expr, stack, x_left, colour, y_min=-9.0):
            return math_readout(expr, lambda: np.array([x_left, max(y_min, stack["top"]() + 0.30), 0.0]), size=LABEL_FONT_SIZE,
                                color=colour, edge="left")

        qh_read = top_read(lambda: rf"Q_{{h}}={label_number(stack_a['total']())}", stack_a, X_A - 0.25, COL_NUTZ)
        qe_read = top_read(lambda: rf"Q_{{E}}={label_number(stack_b['total']())}", stack_b, X_B - 0.25, COL_END_TXT, y_min=1.40)
        qp_read = top_read(lambda: rf"Q_{{P}}={label_number(stack_c['total']())}", stack_c, X_C - 0.25, COL_PRIM, y_min=1.40)
        wp_e_read = math_readout(lambda: rf"Q_{{E}}={label_number(stack_bw['total']())}", lambda: np.array([X_B_WP + 0.24, stack_bw["top"]() + 0.12, 0.0]),
                                 size=LABEL_FONT_SIZE - 2, color=COL_END_TXT, edge="left")
        wp_p_read = math_readout(lambda: rf"Q_{{P}}={label_number(stack_cw['total']())}", lambda: np.array([X_C_WP + 0.24, stack_cw["top"]() + 0.12, 0.0]),
                                 size=LABEL_FONT_SIZE - 2, color=COL_PRIM, edge="left")
        wp_tags = VGroup(*[
            body_text(tr("Heat pump", "Wärmepumpe"), font_size=LABEL_FONT_SIZE - 5, color=COL_END_TXT).move_to(
                np.array([X_B_WP + 0.24, STAGE_Y + CHAIN_END_WP * STAGE_UNIT - 0.14, 0.0]), aligned_edge=LEFT),
            body_text(tr("Heat pump", "Wärmepumpe"), font_size=LABEL_FONT_SIZE - 5, color=COL_PRIM).move_to(
                np.array([X_C_WP + 0.24, STAGE_Y + CHAIN_PRIM_WP * STAGE_UNIT - 0.14, 0.0]), aligned_edge=LEFT),
        ])
        unit_note = VGroup(
            body_text(tr("Gas boiler variant, schematic example:", "Gaskessel-Variante, schematisches Beispiel:"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY),
            math_label(r"Q\;\text{in}\;\mathrm{kWh/(m^{2}\,a)}", size=LABEL_FONT_SIZE, color=P_PRIMARY),
        ).arrange(RIGHT, buff=0.14).move_to(np.array([-0.55, 2.62, 0.0]))
        entry = lambda name, colour: VGroup(Square(side_length=0.14, stroke_width=0, fill_color=colour, fill_opacity=0.85), math_label(rf"\text{{{name}}}", size=LABEL_FONT_SIZE - 4, color=P_WHITE)).arrange(RIGHT, buff=0.1)
        legend = VGroup(*[entry(name, colour) for name, colour in zip((tr("Emission", "Übergabe"), tr("Distribution", "Verteilung"), tr("Storage", "Speicherung"), tr("Generation", "Erzeugung"), tr("Upstream chain", "Vorkette")),
                                                  (*LOSS_COLOURS, COL_PRIM))]).arrange(RIGHT, buff=0.42).move_to(np.array([-0.55, 2.27, 0.0]))
        power_entry = entry(tr("Electricity", "Strom"), COL_POWER).next_to(legend, RIGHT, buff=0.42)
        form_names = VGroup(*[
            body_text(t, font_size=LABEL_FONT_SIZE - 3, color=c).move_to(np.array([x, STAGE_Y - 0.22, 0.0]))
            for x, t, c in zip((X_A, X_B, X_C),
                               (tr("Useful energy", "Nutzenergie"), tr("Final energy", "Endenergie"), tr("Primary energy", "Primärenergie")),
                               (COL_NUTZ, COL_END_TXT, COL_PRIM))
        ])
        gas_class, gas_colour = _class_of(CHAIN_END)
        wp_class, wp_colour = _class_of(CHAIN_END_WP)
        y_gas, y_wp = scale["centres"][gas_class][1], scale["centres"][wp_class][1]
        chip_gas = _class_chip(gas_class, gas_colour, np.array([CHIP_X, y_gas, 0.0]))
        chip_wp = _class_chip(wp_class, wp_colour, np.array([CHIP_X, y_wp, 0.0]))
        link_gas = Line(chip_gas.get_right(), np.array([CLASS_X - 0.31, y_gas, 0.0]), color=gas_colour, stroke_width=2.4)
        link_wp = Line(chip_wp.get_right(), np.array([CLASS_X - 0.31, y_wp, 0.0]), color=wp_colour, stroke_width=2.4)
        tag_gas = body_text(tr("Gas boiler", "Gaskessel"), font_size=LABEL_FONT_SIZE - 3, color=gas_colour).next_to(chip_gas, DOWN, buff=0.14)
        tag_wp = body_text(tr("Heat pump", "Wärmepumpe"), font_size=LABEL_FONT_SIZE - 3, color=wp_colour).next_to(chip_wp, UP, buff=0.14)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_nutz"))
        stage = VGroup(hs["group"], rad, boiler, person, shelf, soil, pipe, meter_glyph, tank["group"], tank["fill"])
        _freeze(stage, gas_flow)
        self.remove(gas_flow)
        self.play(FadeOut(stage), run_time=1.2)
        self.wait(1.2)
        self.add(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read)
        self.play(FadeIn(panel_h[0]), Create(panel_h[1]), FadeIn(unit_note), FadeIn(form_names[0]),
                  stack_a["heights"][0].animate.set_value(CHAIN_NUTZ), run_time=1.6)
        self.play(Create(guide), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_nutz")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_zaehler"))
        self.add(qe_read)
        self.play(FadeOut(panel_h[0]), FadeOut(panel_h[1]), FadeIn(form_names[1]), stack_b["heights"][0].animate.set_value(CHAIN_NUTZ), run_time=0.8)
        for k, value in enumerate(LOSS_VALUES):
            self.play(stack_b["heights"][k + 1].animate.set_value(value), FadeIn(legend[k]), *(_lead(panel_e) if k == 2 else []), run_time=1.4)
        self.wait(0.6)
        self.play(FadeIn(panel_e[2]["result"]), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_zaehler")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_quelle"))
        self.add(qp_read)
        self.play(FadeOut(panel_e[0]), FadeOut(panel_e[1]), FadeIn(form_names[2]),
                  *[h.animate.set_value(v) for h, v in zip(stack_c["heights"][:-1], (CHAIN_NUTZ, *LOSS_VALUES))], run_time=1.6)
        self.play(*_lead(panel_p), run_time=1.0)
        self.wait(2.4)
        self.play(stack_c["heights"][-1].animate.set_value(CHAIN_PRIM - CHAIN_END), FadeIn(legend[4]), run_time=2.0)
        self.play(FadeIn(panel_p[2]["result"]), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_quelle")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_buchstabe"))
        self.play(FadeIn(link_gas), FadeIn(chip_gas, shift=LEFT * 0.2), FadeIn(tag_gas), run_time=1.4)
        hold_for(self, self.NARRATION, "zahlen_buchstabe")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp"))
        gas_variant, pump_variant = unit_note[0], body_text(tr("Heat pump variant beside it:", "Wärmepumpe daneben:"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY)
        pump_variant.move_to(gas_variant, aligned_edge=RIGHT)
        self.play(FadeOut(panel_p[0]), FadeOut(panel_p[1]), FadeOut(gas_variant), run_time=0.6)
        self.play(FadeIn(pump_variant), run_time=0.8)
        self.play(Indicate(guide, color=COL_NUTZ, scale_factor=1.0), run_time=1.4)
        self.wait(1.2)
        self.add(wp_e_read)
        self.play(FadeIn(panel_ew[0]), Create(panel_ew[1]), FadeIn(power_entry), stack_bw["heights"][0].animate.set_value(CHAIN_END_WP), run_time=1.6)
        self.play(FadeIn(wp_tags[0]), run_time=0.5)
        hold_for(self, self.NARRATION, "zahlen_wp")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp_quelle"))
        self.add(wp_p_read)
        self.play(FadeOut(panel_ew[0]), FadeOut(panel_ew[1]), run_time=0.5)
        self.play(*_lead(panel_pw), stack_cw["heights"][0].animate.set_value(CHAIN_END_WP), run_time=1.6)
        self.wait(0.6)
        self.play(stack_cw["heights"][1].animate.set_value(CHAIN_PRIM_WP - CHAIN_END_WP), run_time=1.6)
        self.play(FadeIn(wp_tags[1]), FadeIn(panel_pw[2]["result"]), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_wp_quelle")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp_buchstabe"))
        self.play(in_place(morph_stage.transition("demand.practice.series.gas-class-chip-to-heat-pump-chip", source=chip_gas.copy(), target=chip_wp)), FadeIn(link_wp), FadeIn(tag_wp), run_time=1.6)
        hold_for(self, self.NARRATION, "zahlen_wp_buchstabe")

        ho = detail_house_windows(house_section(np.array([-3.0, -0.50, 0.0]), scale=0.95))
        ho_bl, ho_floor = ho["bottom_left"], float(ho["bottom_left"][1])
        ho_room_h = ho["w_height"] / 2
        ho_metre, ho_deck, ho_left, ho_right = room_metre(ho_room_h), float(ho["level_1"].get_top()[1]), float(ho["x_l"]), float(ho["x_r"])
        cold_wall = VGroup(*[Line(np.array([float(ho_bl[0]) - 0.03, y0, 0.0]), np.array([float(ho_bl[0]) - 0.03, y1, 0.0]), color=COLD_BLUE, stroke_width=6)
                             for y0, y1 in ((ho_floor, ho["windows"][0]["sill"]), (ho["windows"][0]["lintel"], ho["windows"][1]["sill"]), (ho["windows"][1]["lintel"], float(ho["top_left"][1])))])
        reader = furnish("ventilation-need-reader-upright", ho_metre, ho_floor, left=ho_left + 0.62, mirror=True)
        ho_heater = _heater(ho_floor, ho_room_h, ho_left)
        home = VGroup(ho_heater, furnish("ventilation-furnishing-sofa", ho_metre, ho_floor, right=ho_right - 0.12),
                      furnish("ventilation-furnishing-bookshelf", ho_metre, ho_deck, right=ho_right - 0.12))
        frost_foot = np.array([float(ho["eave_left"][0]) - 0.75, ho_floor + 0.14, 0.0])
        frost = thermometer_glyph(frost_foot, height=1.1, color=COLD_BLUE, level=0.2)
        month = body_text(tr("January", "Januar"), font_size=LABEL_FONT_SIZE, color=COLD_BLUE).next_to(frost["group"], UP, buff=0.14)
        ground = _soil(-6.6, 5.2, ho_floor)
        landlord = _talker(ho_floor, ho_room_h, 2.55)
        tenant = _talker(ho_floor, ho_room_h, 3.30, mirror=True)
        roles = VGroup(*[body_text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([x, ho_floor - 0.45, 0.0]))
                         for x, name in ((2.25, tr("Landlord", "Vermieter")), (3.60, tr("Tenant", "Mieter")))])
        speech = _class_chip(gas_class, gas_colour, np.array([2.55, 0.35, 0.0]))
        cloud = cloud_glyph(speech, pad=(0.34, 0.26))
        trail = cloud_trail(cloud, landlord.get_top() + UP * 0.12)

        def indoors(rt):
            return warmth(ho, rt, [_warm_top(reader), _warm_top(ho_heater)])

        _freeze(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read, qe_read, qp_read,
                wp_e_read, wp_p_read)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro_wand"))
        self.play(FadeOut(VGroup(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read,
                                 qe_read, qp_read, wp_e_read, wp_p_read, wp_tags, unit_note[1], tag_gas, tag_wp, link_wp, chip_wp,
                                 chip_gas, link_gas, panel_pw[0], panel_pw[1], pump_variant, legend, power_entry, form_names, guide, cuts, names, scale["bands"], ausweis)),
                  run_time=0.8)
        self.play(FadeIn(ho["group"]), FadeIn(ground), run_time=1.4)
        self.play(FadeIn(home), FadeIn(reader), FadeIn(frost["group"]), FadeIn(month), run_time=0.8)
        self.add(frost["column"])
        self.play(Create(cold_wall), *indoors(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "outro_wand", during=indoors)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro_zahl"))
        self.play(FadeIn(landlord), FadeIn(tenant), FadeIn(roles), *indoors(1.4), run_time=1.4)
        self.play(FadeIn(cloud), FadeIn(speech), FadeIn(trail), *indoors(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "outro_zahl", during=indoors)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.6)

#endregion
