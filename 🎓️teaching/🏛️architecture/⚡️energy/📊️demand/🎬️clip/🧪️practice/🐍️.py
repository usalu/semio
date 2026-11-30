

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

def _stand(floor_y, room_h, x):
    """🧍 Breathing thermal occupant at true scale — 70 % of the clear room height, feet on the floor line at ``x``."""
    cast = "shared-person-winter"
    return staffage_motion(cast, unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]))


def _talker(floor_y, room_h, x):
    """🗣️ Breathing thermal speaker at true scale — 70 % of the clear room height, feet on the floor line at ``x``."""
    cast = "shared-person-neutral"
    return staffage_motion(cast, unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]))


def _heater(floor_y, room_h, x):
    """♨️ Thermal panel radiator at its physical size on the floor line of a 2.5 m room."""
    return staffage("shared-radiator-front-winter", unit=room_metre(room_h), anchor=np.array([x, floor_y, 0.0]))


def _stream(path, rate, *, color, color_end=None, count: int = 5, speed: float = 0.45, radius: float = 0.05,
            streak: bool = False):
    """💧 Particles that keep travelling along ``path`` at a speed set by the ``rate`` tracker.

    Animating the tracker speeds the stream up, slows it down or stops it while the drops keep moving;
    ``streak`` stretches each particle along the path so it reads as moving air instead of bouncing dots.
    """
    start_c, end_c = ManimColor(color), ManimColor(color_end or color)
    drops = VGroup(*[
        Ellipse(width=radius * 3.0, height=radius * 1.2, stroke_width=0) if streak else Dot(radius=radius, stroke_width=0)
        for _ in range(count)
    ])
    phase = _clock.rate_integral(speed)

    def advance(group):
        value = float(rate.get_value())
        show = float(np.clip(value * 5.0, 0.0, 1.0))
        for i, drop in enumerate(group):
            t = (phase(value) + i / count) % 1.0
            drop.move_to(path.point_from_proportion(t))
            if streak:
                tangent = path.point_from_proportion(min(1.0, t + 0.02)) - path.point_from_proportion(max(0.0, t - 0.02))
                drop.set_angle(float(np.arctan2(tangent[1], tangent[0])))
            drop.set_fill(interpolate_color(start_c, end_c, t), opacity=show * min(1.0, t / 0.10, (1.0 - t) / 0.12))

    advance(drops)
    drops.add_updater(advance)
    return drops


def _polyline(points):
    """📐 Corner path through ``points`` — the pipe a ``_stream`` follows."""
    line = VMobject()
    line.set_points_as_corners([np.array(p, dtype=float) for p in points])
    return line


def _drive_sash(window, opening):
    """🪟 Let an ``opening`` tracker (0 closed … 1 wide) swing the window sash about its hinge."""
    base = window["sash"].copy()

    def swing(mob):
        mob.become(base.copy().rotate(-float(opening.get_value()) * PI / 2, axis=UP, about_point=window["hinge"]))

    window["sash"].add_updater(swing)
    swing(window["sash"])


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
BAR_X0, BAR_UNIT, BAR_H = -0.60, 3.80, 0.34
BAR_Y_CALC, BAR_Y_MEAS = 0.92, 0.18
INTRO_SHIFT = 0.58
AX_ORIGIN, AX_X_LEN, AX_Y_LEN = np.array([-4.9, -1.45, 0.0]), 6.8, 3.1
CARD_AT, CAUSE_AT = np.array([4.9, 0.9, 0.0]), np.array([4.9, -0.2, 0.0])


class Beat1_BerechnungVsAbrechnung(Scene):
    NARRATION = [
        ("intro",
         "Does the calculated final-energy demand match the measured consumption on the bill? Rarely exactly.",
         "Stimmt der berechnete Endenergiebedarf mit dem gemessenen Verbrauch auf der Rechnung überein? Selten genau."),
        ("norm",
         "That is because the calculation deliberately uses standardised conditions.",
         "Das liegt daran, dass die Berechnung bewusst Normbedingungen nutzt."),
        ("normen_temp",
         r"The calculation fixes the use. First, a setpoint of $20\,\mathrm{°C}$.",
         r"Die Berechnung legt die Nutzung fest: zuerst $20\,\mathrm{°C}$ als Sollwert."),
        ("normen_luft",
         "Second, a standard air change.",
         "Zweitens ein genormter Luftwechsel."),
        ("normen_ww",
         "Third, a standard amount of hot water per square metre.",
         "Drittens ein genormtes Warmwasser je Quadratmeter."),
        ("normen_klima",
         "And fourth, a reference climate instead of the real weather.",
         "Und viertens ein Referenzklima statt des echten Wetters."),
        ("real_heizen",
         r"Real households heat unevenly — often a little warmer than $20\,\mathrm{°C}$.",
         r"Echte Haushalte heizen ungleichmäßig — oft etwas wärmer als $20\,\mathrm{°C}$."),
        ("real_lueften",
         "They air unevenly — a window tilted for hours, or wide open for a minute.",
         "Sie lüften ungleichmäßig — mal stundenlang gekippt, mal kurz weit offen."),
        ("real_leben",
         "They live unevenly — their hot-water use differs from the lump sum.",
         "Sie leben ungleichmäßig — der Warmwasserverbrauch weicht vom Pauschalwert ab."),
        ("real_wetter",
         "And the real winter is never the reference climate — clouds cut the solar gains.",
         "Und der echte Winter ist nie das Referenzklima — Wolken mindern die Sonnengewinne."),
        ("real_punkt",
         "Each household becomes one point: calculated demand on one axis, measured consumption on the other.",
         "Jeder Haushalt wird zu einem Punkt: berechneter Bedarf auf der einen Achse, gemessener Verbrauch auf der anderen."),
        ("streuung",
         "So the measured points scatter around the diagonal where demand equals consumption.",
         "Die Messpunkte streuen deshalb um die Diagonale, auf der Bedarf und Verbrauch übereinstimmen."),
        ("prebound",
         "The scatter is not symmetric: poorly insulated buildings consume less than calculated on average. This is called the prebound effect.",
         "Die Streuung ist nicht symmetrisch: Schlecht gedämmte Gebäude verbrauchen im Mittel weniger als berechnet. Das heißt Prebound-Effekt."),
        ("prebound_grund",
         "The people there heat more sparingly than the standard assumes.",
         "Dort heizt man sparsamer, als die Norm annimmt."),
        ("rebound",
         "In efficient buildings the consumption is on average above the calculation: the rebound effect.",
         "In effizienten Gebäuden liegt der Verbrauch im Mittel über dem berechneten Wert: der Rebound-Effekt."),
        ("rebound_grund",
         "For instance, because people choose higher comfort temperatures there.",
         "Etwa, weil man dort höhere Komforttemperaturen wählt."),
        ("fazit",
         "The certificate therefore compares buildings, not households.",
         "Der Ausweis vergleicht deshalb Gebäude, nicht Haushalte."),
        ("fazit_zweck",
         "That is exactly what it was built to do.",
         "Genau dafür ist er gemacht."),
    ]

    def construct(self):
        apply_scene_style(self)
        morph_stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Why calculation and billing diverge", "Warum Rechnung und Abrechnung auseinanderlaufen"))
        din = _din_ref(_references.cite(("din-ts-18599-10", "nutzungsprofile")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        scale = 1.05
        hs = detail_house_windows(house_section(np.array([-4.5, -0.95, 0.0]), scale=scale))
        bl, br, peak = hs["bottom_left"], hs["bottom_right"], hs["roof_peak"]
        lo_win, up_win = hs["windows"]
        y_floor, y_mid = float(bl[1]), float(hs["level_1"].get_center()[1])
        room_h = hs["w_height"] / 2
        wall_in = float(br[0]) - 0.08 * scale
        person = _stand(y_floor, room_h, -4.00)
        rad = _heater(y_floor, room_h, float(bl[0]) + 1.0)
        th_h = 0.34
        deck_top = float(hs["level_1"].get_top()[1])
        th_bottom = np.array([-4.30, deck_top + 0.04, 0.0])
        th = thermometer_glyph(th_bottom, height=th_h, color=P_RED, level=0.5)
        bulb_r = 0.09375 * th_h
        stem = th_h - bulb_r
        tick_y = float(th_bottom[1]) + 0.35 * bulb_r + (stem - 0.08 * th_h) * 0.5
        th_tick = Line(np.array([-4.17, tick_y, 0.0]), np.array([-4.07, tick_y, 0.0]), color=CALC_CYAN, stroke_width=2.4)
        temp = th["level"]
        temp_read = math_readout(
            lambda: rf"{label_number(10 + 20 * temp.get_value())}\,\mathrm{{°C}}",
            np.array([-3.98, tick_y - 0.04, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="left")
        spout_y, spout_x = y_mid + 0.80, -3.10
        spout = VGroup(
            Line(np.array([wall_in, spout_y, 0.0]), np.array([spout_x, spout_y, 0.0]), color=P_WHITE, stroke_width=1.8),
            Line(np.array([spout_x, spout_y, 0.0]), np.array([spout_x, spout_y - 0.08, 0.0]), color=P_WHITE, stroke_width=1.8),
        )
        basin = VGroup(
            Line(np.array([spout_x - 0.26, y_mid + 0.22, 0.0]), np.array([spout_x - 0.18, y_mid + 0.08, 0.0]), color=P_WHITE, stroke_width=1.6),
            Line(np.array([spout_x - 0.18, y_mid + 0.08, 0.0]), np.array([spout_x + 0.18, y_mid + 0.08, 0.0]), color=P_WHITE, stroke_width=1.6),
            Line(np.array([spout_x + 0.18, y_mid + 0.08, 0.0]), np.array([spout_x + 0.26, y_mid + 0.22, 0.0]), color=P_WHITE, stroke_width=1.6),
        )
        hot = ValueTracker(0.5)
        tap_show = ValueTracker(0.0)
        tap_flow = _gated(hot, tap_show)
        tap_stream = _stream(_polyline([(spout_x, spout_y - 0.12, 0), (spout_x, y_mid + 0.12, 0)]),
                             tap_flow, color=WATER_HOT, count=4, speed=0.9, radius=0.04)
        opening = ValueTracker(0.3)
        air_rate = ValueTracker(0.0)
        air_streams = VGroup()
        for win in (lo_win, up_win):
            x, y = win["outer"], float(win["center"][1])
            air_in = smooth_path([(x - 0.50, y - 0.10, 0), (x + 0.15, y - 0.10, 0), (x + 0.85, y - 0.06, 0), (x + 1.45, y + 0.02, 0)])
            air_out = smooth_path([(x + 1.45, y + 0.14, 0), (x + 0.85, y + 0.17, 0), (x + 0.15, y + 0.16, 0), (x - 0.50, y + 0.20, 0)])
            air_streams.add(
                _stream(air_in, air_rate, color=COLD_BLUE, color_end=P_ORANGE, count=4, speed=0.30, streak=True, radius=0.06),
                _stream(air_out, air_rate, color=P_ORANGE, count=4, speed=0.30, streak=True, radius=0.06),
            )
        for win in (lo_win, up_win):
            _drive_sash(win, opening)

        sun_c = np.array([-1.70, 1.10, 0.0])
        sun = sun_glyph(sun_c).scale(0.55)
        slope = (peak, hs["top_right"] + RIGHT * 0.26 * scale)
        aim = np.array([-0.80, -0.60, 0.0])
        perp = np.array([0.60, -0.80, 0.0])
        rays = VGroup(*[
            radiation_ray(sun_c + aim * 0.62 + perp * s, _polyline_hit(sun_c + aim * 0.62 + perp * s, aim, *slope))
            for s in (-0.20, 0.0, 0.20)
        ])
        cover = ValueTracker(0.0)
        cloud_base = weather_cloud(ORIGIN, width=1.25, color=P_WHITE, fill_opacity=0.94)
        cloud = cloud_base.copy()
        cloud_far, cloud_near = np.array([-5.20, 2.05, 0.0]), np.array([-1.66, 1.14, 0.0])

        def _place_cloud(mob):
            k = float(cover.get_value())
            drop = k * k * (3 - 2 * k)
            where = cloud_far + (cloud_near - cloud_far) * np.array([k, drop, 0.0])
            mob.become(cloud_base.copy().move_to(where).set_opacity(0.95 * min(1.0, k * 6.0)))

        cloud.add_updater(_place_cloud)
        rays.add_updater(lambda mob: mob.set_stroke(opacity=0.9 * (1.0 - 0.85 * float(cover.get_value()))))
        _place_cloud(cloud)
        warm_spots = [rad.get_top() + UP * 0.02, person.get_top() + UP * 0.04]

        def heat(rt, r_max=0.36):
            return [ripples(warm_spots, r_max=r_max, cycles=max(1.0, rt / 1.4))]

        def _bar_label(text, colour, y):
            label = body_text(text, font_size=LABEL_FONT_SIZE, color=colour)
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
        calc_lbl = _bar_label(tr("Demand (calculated)", "Bedarf (berechnet)"), CALC_CYAN, BAR_Y_CALC + 0.36)
        meas_lbl = _bar_label(tr("Consumption (measured)", "Verbrauch (gemessen)"), REAL_ORANGE, BAR_Y_MEAS + 0.36)
        calc_bar = _bar(calc_total, CALC_CYAN, BAR_Y_CALC)
        meas_bar = _bar(0.68, REAL_ORANGE, BAR_Y_MEAS)
        calc_segs = _segments(SEG_NORM, BAR_Y_CALC)
        meas_segs = always_redraw(lambda: _segments(_measured_lengths(), BAR_Y_MEAS))
        VGroup(calc_lbl, meas_lbl, calc_bar, meas_bar).shift(LEFT * INTRO_SHIFT)

        def _legend(src, colour):
            row = VGroup(Dot(radius=0.07, color=colour), math_label(src, size=LABEL_FONT_SIZE, color=P_WHITE))
            return row.arrange(RIGHT, buff=0.14).move_to(np.array([BAR_X0, -0.45, 0.0]), aligned_edge=LEFT)

        legend = [
            _legend(tr(r"\text{Indoor temperature}\;20\,\mathrm{°C}\;\text{setpoint}", r"\text{Innentemperatur}\;20\,\mathrm{°C}\;\text{Sollwert}"), SEG_COLOURS[0]),
            _legend(tr(r"\text{Standardised air change}", r"\text{Luftwechsel genormt}"), SEG_COLOURS[1]),
            _legend(tr(r"\text{Hot water flat rate per}\,\mathrm{m^{2}}", r"\text{Warmwasser pauschal je}\,\mathrm{m^{2}}"), SEG_COLOURS[2]),
            _legend(tr(r"\text{Reference climate}", r"\text{Referenzklima}"), SEG_COLOURS[3]),
        ]
        norm_note = note_line(tr("The calculation uses standard conditions", "Die Berechnung rechnet mit Normbedingungen"), color=CALC_CYAN)

        self.play(FadeIn(calc_lbl), GrowFromEdge(calc_bar, LEFT), run_time=1.4)
        self.play(FadeIn(meas_lbl), GrowFromEdge(meas_bar, LEFT), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.4)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "norm"))
        self.play(FadeOut(meas_bar), FadeOut(meas_lbl), FadeIn(norm_note), Indicate(calc_bar, color=CALC_CYAN), run_time=1.6)
        hold_for(self, self.NARRATION, "norm")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_temp"))
        self.play(FadeOut(norm_note), FadeOut(calc_bar), calc_lbl.animate.shift(RIGHT * INTRO_SHIFT),
                  Create(hs["group"]), run_time=1.6)
        self.play(FadeIn(rad), FadeIn(person), FadeIn(th["group"]), FadeIn(th_tick), FadeIn(legend[0], shift=UP * 0.1),
                  GrowFromEdge(calc_segs[0], LEFT), *heat(1.4), run_time=1.4)
        self.add(th["column"], temp_read)
        hold_for(self, self.NARRATION, "normen_temp", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_luft"))
        self.play(FadeOut(legend[0]), run_time=0.3)
        self.add(air_streams)
        self.play(air_rate.animate.set_value(0.5), FadeIn(legend[1], shift=UP * 0.1),
                  GrowFromEdge(calc_segs[1], LEFT), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_luft", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_ww"))
        self.play(FadeOut(legend[1]), air_rate.animate.set_value(0.0), run_time=0.5)
        self.remove(air_streams)
        self.add(tap_flow, tap_stream)
        self.play(FadeIn(spout), FadeIn(basin), tap_show.animate.set_value(1.0), FadeIn(legend[2], shift=UP * 0.1),
                  GrowFromEdge(calc_segs[2], LEFT), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_ww", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "normen_klima"))
        self.play(FadeOut(legend[2]), tap_show.animate.set_value(0.0), run_time=0.5)
        self.remove(tap_stream)
        self.add(rays)
        self.play(FadeIn(sun), Create(rays), FadeIn(legend[3], shift=UP * 0.1), GrowFromEdge(calc_segs[3], LEFT),
                  *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "normen_klima", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_heizen"))
        self.play(FadeOut(legend[3]), run_time=0.3)
        self.add(meas_segs)
        self.play(FadeIn(meas_lbl.shift(RIGHT * INTRO_SHIFT)), FadeIn(legend[0], shift=UP * 0.1), *heat(1.0), run_time=1.0)
        self.play(temp.animate.set_value(0.6), *heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "real_heizen", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_lueften"))
        self.play(FadeOut(legend[0]), run_time=0.3)
        self.add(air_streams)
        self.play(FadeIn(legend[1], shift=UP * 0.1), opening.animate.set_value(0.55), air_rate.animate.set_value(0.9),
                  *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "real_lueften", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_leben"))
        self.play(FadeOut(legend[1]), air_rate.animate.set_value(0.0), run_time=0.5)
        self.remove(air_streams)
        self.add(tap_stream)
        self.play(FadeIn(legend[2], shift=UP * 0.1), tap_show.animate.set_value(1.0), hot.animate.set_value(0.35),
                  *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "real_leben", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_wetter"))
        self.play(FadeOut(legend[2]), tap_show.animate.set_value(0.0), run_time=0.5)
        self.remove(tap_stream)
        self.add(cloud)
        self.play(FadeIn(legend[3], shift=UP * 0.1), cover.animate.set_value(1.0), *heat(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "real_wetter", during=heat)

        axes = labeled_axes(AX_ORIGIN, x_len=AX_X_LEN, y_len=AX_Y_LEN, x_label=tr("final-energy demand, calculated  →", "Endenergiebedarf, berechnet  →"), color=P_WHITE)
        y_cap = body_text(tr("final-energy consumption, measured", "Endenergieverbrauch, gemessen"), font_size=LABEL_FONT_SIZE - 2, color=P_WHITE)
        y_cap.set_opacity(0.85).rotate(PI / 2).next_to(axes["y_axis"], LEFT, buff=0.14)
        diagonal = DashedLine(axes["pt"](0.0, 0.0), axes["pt"](1.0, 1.0), color=P_WHITE, stroke_width=2, stroke_opacity=0.55)
        diag_tag = body_text(tr("Demand = consumption", "Bedarf = Verbrauch"), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE)
        diag_tag.set_opacity(0.6).next_to(axes["pt"](0.88, 0.88), UL, buff=0.06)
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
        scenery = VGroup(hs["group"], rad, person, th["group"], th["column"], th_tick, temp_read, spout, basin, sun, rays,
                         cloud, legend[3], tap_stream, air_streams)
        _freeze(scenery, calc_segs, meas_frozen)
        self.remove(meas_segs)
        self.add(meas_frozen)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "real_punkt"))
        self.play(
            FadeOut(scenery), FadeOut(calc_lbl), FadeOut(meas_lbl),
            Create(axes["group"]), FadeIn(y_cap),
            morph_stage.transition("demand.practice.calculation.calculated-segments-to-axis", source=calc_segs, target=x_seg),
            morph_stage.transition("demand.practice.calculation.measured-segments-to-axis", source=meas_frozen, target=y_seg),
            run_time=1.8,
        )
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
                             caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE).move_to(CARD_AT)
        pre_dot = axes["pt"](0.85, 0.70)
        din_pre = _din_ref(_references.cite("sunikka-galvin-2012"))
        self.play(FadeOut(x_seg), FadeOut(y_seg), FadeOut(proj), FadeIn(pre_zone), Create(trend), FadeIn(pre_card),
                  FadeOut(din), FadeIn(din_pre), me_dot.animate.move_to(pre_dot), run_time=1.6)
        ring = Circle(radius=0.17, color=P_WHITE, stroke_width=2.5).move_to(me_dot.get_center())
        self.play(Create(ring), run_time=0.8)
        hold_for(self, self.NARRATION, "prebound")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "prebound_grund"))
        arrow_pre = _arrow(0.85, 0.85, 0.70, GOOD_GREEN)
        pre_cause = stat_card(tr("Cause", "Ursache"), tr("heats more sparingly", "heizt sparsamer"), color=GOOD_GREEN,
                              caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE).move_to(CAUSE_AT)
        self.play(GrowArrow(arrow_pre), FadeIn(pre_cause), run_time=1.4)
        hold_for(self, self.NARRATION, "prebound_grund")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rebound"))
        re_zone = _zone(0.0, 0.45, WARM_RED)
        re_card = stat_card(tr("efficient · on average", "effizient · im Mittel"), tr("consumption > demand", "Verbrauch > Bedarf"), color=WARM_RED,
                            caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE).move_to(CARD_AT)
        re_dot = axes["pt"](0.20, 0.47)
        self.play(FadeOut(pre_zone), FadeOut(pre_card), FadeOut(pre_cause), FadeOut(arrow_pre), FadeIn(re_zone),
                  FadeIn(re_card), me_dot.animate.move_to(re_dot), ring.animate.move_to(re_dot), run_time=1.8)
        hold_for(self, self.NARRATION, "rebound")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rebound_grund"))
        arrow_re = _arrow(0.20, 0.20, 0.47, WARM_RED)
        re_cause = stat_card(tr("Cause", "Ursache"), tr("higher comfort temperature", "höhere Komforttemperatur"), color=WARM_RED,
                             caption_size=LABEL_FONT_SIZE - 2, value_size=LABEL_FONT_SIZE).move_to(CAUSE_AT)
        self.play(GrowArrow(arrow_re), FadeIn(re_cause), run_time=1.4)
        hold_for(self, self.NARRATION, "rebound_grund")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fazit"))
        verdict = note_line(tr("standardised boundary conditions make buildings comparable — not households", "genormte Randbedingungen machen Gebäude vergleichbar — nicht Haushalte"), color=P_PRIMARY)
        self.play(
            FadeIn(verdict), FadeOut(trend), FadeOut(re_zone), FadeOut(re_card), FadeOut(re_cause), FadeOut(arrow_re),
            FadeOut(ring),
            *[d.animate.move_to(axes["pt"](float((d.get_center()[0] - AX_ORIGIN[0]) / AX_X_LEN),
                                           float((d.get_center()[0] - AX_ORIGIN[0]) / AX_X_LEN))) for d in (*points, me_dot)],
            run_time=2.0,
        )
        hold_for(self, self.NARRATION, "fazit")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fazit_zweck"))
        self.play(diagonal.animate.set_color(P_PRIMARY).set_stroke(width=4.5, opacity=0.95), Indicate(verdict, color=P_PRIMARY),
                  run_time=1.4)
        hold_for(self, self.NARRATION, "fazit_zweck")

        self.play(FadeOut(caption), FadeOut(verdict), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 2 – Hydraulischer Abgleich

VALVE_CLOSE_S = 6.0
VALVE_OPEN_AT_S = 1.0
UNIT_SPEED = 0.36
FLOW_UNBALANCED = (2.0, 1.36, 0.73, 0.36)
FLOW_BALANCED = (1.0, 1.0, 1.0, 1.0)


def _pipe_stream(points, rate, *, color, color_end=None):
    """🚰 Water drops along a corner pipe — speed in units per second follows the volume flow ``rate`` (1 = design flow)."""
    pts = [np.array(p, dtype=float) for p in points]
    length = float(sum(np.linalg.norm(b - a) for a, b in zip(pts, pts[1:])))
    return _stream(_polyline(pts), rate, color=color, color_end=color_end, count=max(2, round(length / 0.30)),
                   speed=UNIT_SPEED / length, radius=0.045)


def _room_row(x_left, width, count, cy, height, t=0.14):
    """🏠 Row of rooms in section — shared ceiling and floor slabs, partition walls between the rooms."""
    total = width * count
    ceiling = section_material(Rectangle(width=total + t, height=t)).move_to(np.array([x_left + total / 2, cy + height / 2, 0.0]))
    floor = section_material(Rectangle(width=total + t, height=t)).move_to(np.array([x_left + total / 2, cy - height / 2, 0.0]))
    walls = VGroup(*[section_material(Rectangle(width=t, height=height - t)).move_to(np.array([x_left + k * width, cy, 0.0]))
                     for k in range(count + 1)])
    return {"shell": section_assembly(ceiling, walls, floor), "floor_top": cy - height / 2 + t / 2,
            "ceil_bottom": cy + height / 2 - t / 2, "x_left": x_left, "width": width, "t": t}


def _valve(center, opening):
    """🎚️ Handcrafted thermostatic radiator valve on the riser — its knob follows the ``opening`` tracker (1 wide open … 0 shut) through the close-down clip."""
    group = fitted_staffage("demand-practice-valve", width=0.3, height=0.42, rate=0.0).move_to(np.array(center, dtype=float))
    group.add_updater(lambda m: m.seek(VALVE_OPEN_AT_S + (1.0 - float(np.clip(opening.get_value(), 0.0, 1.0))) * VALVE_CLOSE_S))
    return group


THERMO_RAMP = color_ramp([(0.0, COLD_BLUE), (0.5, GOOD_GREEN), (1.0, WARM_RED)])


class Beat2_HydraulischerAbgleich(Scene):
    NARRATION = [
        ("intro",
         "One more gap between paper and practice, and this one is pure hydraulics.",
         "Noch eine Lücke zwischen Papier und Praxis — und diese ist reine Hydraulik."),
        ("vorlauf",
         "A pump pushes hot water through the supply pipe to the radiator of every room.",
         "Eine Pumpe drückt heißes Wasser durch den Vorlauf zum Heizkörper jedes Raums."),
        ("ruecklauf",
         "The cooled water returns to the pump through the return pipe.",
         "Das abgekühlte Wasser fließt durch den Rücklauf zurück zur Pumpe."),
        ("soll",
         "The calculation gives every room its own design flow — shown here as one.",
         "Die Berechnung gibt jedem Raum seinen eigenen Soll-Durchfluss — hier als Eins dargestellt."),
        ("unabgeglichen",
         "In practice, water takes the path of least resistance.",
         "In der Praxis nimmt das Wasser den Weg des geringsten Widerstands."),
        ("unabgeglichen_naeh",
         "The rooms nearest the pump get far more flow than they were calculated for.",
         "Die Räume nahe der Pumpe bekommen weit mehr Durchfluss als berechnet."),
        ("folge",
         "So the near rooms overheat while the far ones stay cold.",
         "Die nahen Räume überhitzen, die fernen bleiben kalt."),
        ("folge_vorlauf",
         "And often the flow temperature is simply turned up.",
         "Und oft wird einfach die Vorlauftemperatur hochgedreht."),
        ("abgleich",
         "Hydraulic balancing presets every valve.",
         "Beim hydraulischen Abgleich wird jedes Ventil voreingestellt."),
        ("abgleich_ventil",
         r"Each valve then passes exactly the flow that the calculated heat load $\dot{Q}_{\mathrm{H}}$ of its room needs.",
         r"Jedes Ventil lässt dann genau den Durchfluss durch, den die berechnete Raumheizlast $\dot{Q}_{\mathrm{H}}$ braucht."),
        ("gewinn",
         r"The flow temperature $\theta_{\mathrm{VL}}$ can then come down.",
         r"Danach kann die Vorlauftemperatur $\theta_{\mathrm{VL}}$ sinken."),
        ("gewinn_jaz",
         "That is a key condition for a good seasonal performance factor, the German JAZ: delivered heat per electricity.",
         "Das ist eine wichtige Voraussetzung für eine gute Jahresarbeitszahl (JAZ): abgegebene Wärme je Strom."),
        ("pflicht",
         "For new water-based systems with six or more units, balancing is mandatory (GEG section 60c).",
         "Bei neuen wassergeführten Anlagen ab sechs Einheiten ist der Abgleich Pflicht (GEG Abs. 60c)."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Hydraulic balancing", "Hydraulischer Abgleich"))
        din = _din_ref(_references.cite(("gmodg", "p60c"), ("din-18380", "abgleich")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        width, count, t = 2.3, 4, 0.14
        row = _room_row(-4.0, width, count, 0.85, 1.7, t)
        floor_top, ceil_bottom = row["floor_top"], row["ceil_bottom"]
        clear_h = ceil_bottom - floor_top
        xs = [-4.0 + width * (i + 0.5) for i in range(count)]
        y_sup, y_ret = -0.55, -0.95
        pump_c = np.array([-5.5, y_sup, 0.0])

        washes = VGroup(*[
            Rectangle(width=width - t, height=clear_h, stroke_width=0, fill_color=GOOD_GREEN, fill_opacity=0.0).move_to(
                np.array([x, (floor_top + ceil_bottom) / 2, 0.0]))
            for x in xs
        ])
        rads = VGroup(*[_heater(floor_top, clear_h, x - 0.62) for x in xs])
        rad_bottom = float(rads[0].get_bottom()[1])
        rad_mid = float(rads[0].get_center()[1])
        levels = [ValueTracker(0.5) for _ in xs]
        room_gate = ValueTracker(0.0)
        thermos = [thermometer_glyph(np.array([x + 0.84, floor_top + 0.30, 0.0]), height=1.0, tracker=lv, ramp=THERMO_RAMP, gate=room_gate, tick_color=CALC_CYAN) for x, lv in zip(xs, levels)]

        x_in = [float(r.get_left()[0]) for r in rads]
        x_out = [float(r.get_right()[0]) for r in rads]
        supply = VGroup(
            Line(pump_c + RIGHT * 0.30, np.array([x_in[-1], y_sup, 0.0]), color=WATER_HOT, stroke_width=3.2, stroke_opacity=0.55),
            *[Line(np.array([xi, y_sup, 0.0]), np.array([xi, rad_bottom, 0.0]), color=WATER_HOT, stroke_width=3.2, stroke_opacity=0.55)
              for xi in x_in],
        )
        back = VGroup(
            Line(np.array([x_out[-1], y_ret, 0.0]), np.array([pump_c[0], y_ret, 0.0]), color=COLD_BLUE, stroke_width=3.2, stroke_opacity=0.55),
            Line(np.array([pump_c[0], y_ret, 0.0]), pump_c + DOWN * 0.30, color=COLD_BLUE, stroke_width=3.2, stroke_opacity=0.55),
            *[Line(np.array([xo, rad_bottom, 0.0]), np.array([xo, y_ret, 0.0]), color=COLD_BLUE, stroke_width=3.2, stroke_opacity=0.55)
              for xo in x_out],
        )
        pump = fitted_staffage("shared-pump-run-high", width=0.6, height=0.6, rate=1.0, loop=True).move_to(pump_c)
        pump_tag = body_text(tr("Pump", "Pumpe"), font_size=LABEL_FONT_SIZE - 2, color=P_ORANGE).move_to(pump_c + UP * 0.58)

        vl = ValueTracker(0.55)
        vl_gate = ValueTracker(0.0)
        vl_th = thermometer_glyph(np.array([-6.45, -0.92, 0.0]), height=1.0, tracker=vl, ramp=THERMO_RAMP, gate=vl_gate, tick_color=CALC_CYAN)
        vl_tag = math_label(r"\theta_{\mathrm{VL}}", at=np.array([-6.45, 0.28, 0.0]), size=BODY_FONT_SIZE, color=WATER_HOT)

        flows = [ValueTracker(1.0) for _ in xs]
        sections = [ValueTracker(0.0) for _ in xs]
        for k, sec in enumerate(sections):
            sec.add_updater(lambda m, k=k: m.set_value(sum(f.get_value() for f in flows[k:])))
        opens = [ValueTracker(1.0) for _ in xs]
        valves = [_valve(np.array([xi, -0.28, 0.0]), op) for xi, op in zip(x_in, opens)]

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
                feed_streams.add(_pipe_stream([sup_starts[k], b], sec_feed[k], color=WATER_HOT))
            feed_streams.add(_pipe_stream([(x_in[k], y_sup, 0), (x_in[k], rad_mid, 0), (x_out[k], rad_mid, 0)],
                                          flow_feed[k], color=WATER_HOT))
            back_streams.add(_pipe_stream([(x_out[k], rad_mid, 0), (x_out[k], y_ret, 0)], flow_back[k],
                                          color=mid_colour, color_end=COLD_BLUE))
            back_streams.add(_pipe_stream([np.array([x_out[k], y_ret, 0.0]), ret_ends[k]], sec_back[k], color=COLD_BLUE))

        gauge_y = -1.38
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
            return [ripples([rads[k].get_top() + UP * 0.02], r_max=0.14 + 0.36 * float(np.clip(levels[k].get_value(), 0.0, 1.0)),
                            color=P_RED, cycles=max(1.0, rt / 1.4)) for k in range(count)]

        self.add(*flows, *sections, *halves, *opens, *sec_feed, *flow_feed, *sec_back, *flow_back, *readouts,
                 *[th["column"] for th in thermos], vl_th["column"])

        self.play(Create(row["shell"]), FadeIn(washes), run_time=1.4)
        self.play(FadeIn(rads), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.2, during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vorlauf"))
        self.play(Create(supply), FadeIn(pump), FadeIn(pump_tag), run_time=1.6)
        self.add(feed_streams)
        self.play(feed_on.animate.set_value(1.0), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "vorlauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ruecklauf"))
        self.play(Create(back), run_time=1.4)
        self.add(back_streams)
        self.play(back_on.animate.set_value(1.0), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "ruecklauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "soll"))
        self.play(feed_on.animate.set_value(0.0), back_on.animate.set_value(0.0), run_time=0.6)
        self.play(FadeIn(gauge_set), gauge_gate.animate.set_value(1.0), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "soll", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unabgeglichen"))
        self.play(*[fl.animate.set_value(f) for fl, f in zip(flows, FLOW_UNBALANCED)],
                  feed_on.animate.set_value(1.0), back_on.animate.set_value(1.0), *heat(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "unabgeglichen", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unabgeglichen_naeh"))
        near = VGroup(*[SurroundingRectangle(VGroup(gauges[k], readouts[k]), color=WARM_RED, buff=_theme_module.UI_SPACING, corner_radius=0,
                                             stroke_width=_theme_module.CHROME_BORDER) for k in (0, 1)])
        self.play(feed_on.animate.set_value(0.0), back_on.animate.set_value(0.0), Create(near), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "unabgeglichen_naeh", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "folge"))
        verdicts = VGroup(*[
            body_text(text, font_size=LABEL_FONT_SIZE, color=colour).move_to(np.array([x, ceil_bottom + 0.36, 0.0]))
            for x, text, colour in zip(xs, (tr("too hot", "zu heiß"), tr("too hot", "zu heiß"), tr("too cold", "zu kalt"), tr("too cold", "zu kalt")), (WARM_RED, WARM_RED, COLD_BLUE, COLD_BLUE))
        ])
        tints = [(WARM_RED, 0.16), (WARM_RED, 0.10), (COLD_BLUE, 0.10), (COLD_BLUE, 0.16)]
        self.play(FadeOut(near), FadeOut(gauge_set), gauge_gate.animate.set_value(0.0), run_time=0.6)
        self.play(
            *[FadeIn(th["group"]) for th in thermos], *[FadeIn(th["tick"]) for th in thermos], room_gate.animate.set_value(1.0),
            *[lv.animate.set_value(v) for lv, v in zip(levels, (0.78, 0.66, 0.36, 0.28))],
            *[w.animate.set_fill(c, opacity=o) for w, (c, o) in zip(washes, tints)],
            LaggedStart(*[FadeIn(v) for v in verdicts], lag_ratio=0.2), *heat(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "folge", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "folge_vorlauf"))
        self.play(FadeOut(verdicts), FadeIn(vl_th["group"]), FadeIn(vl_th["tick"]), FadeIn(vl_tag),
                  vl_gate.animate.set_value(1.0), run_time=1.0)
        self.play(vl.animate.set_value(0.85),
                  *[lv.animate.set_value(v) for lv, v in zip(levels, (0.90, 0.76, 0.46, 0.36))], *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "folge_vorlauf", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "abgleich"))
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
                  *[FadeOut(v) for v in valves], feed_on.animate.set_value(0.0), back_on.animate.set_value(0.0),
                  run_time=0.8)
        self.play(vl.animate.set_value(0.40), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "gewinn", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gewinn_jaz"))
        jaz = ValueTracker(0.25)
        jaz_meter = meter("JAZ", length=1.8, thickness=0.40, color=GOOD_GREEN)
        jaz_meter["group"].move_to(np.array([6.25, 0.10, 0.0]))
        bind_meter(jaz_meter, jaz)
        panel, box, items = math_panel([
            ("ab", tr(r"\text{Balancing}", r"\text{Abgleich}"), GOOD_GREEN), (None, r"\to", P_WHITE),
            ("vl", tr(r"\theta_{\mathrm{VL}}\;\text{drops}", r"\theta_{\mathrm{VL}}\;\text{sinkt}"), WATER_HOT), (None, r"\to", P_WHITE),
            ("jaz", tr(r"\text{SPF}\uparrow", r"\text{JAZ}\uparrow"), GOOD_GREEN),
        ])
        duty = note_line(tr("mandatory for new water-based systems with 6+ units — GEG Abs. 60c", "Pflicht bei neuen wassergeführten Anlagen ab 6 Einheiten — GEG Abs. 60c"), color=P_PRIMARY)
        jaz_def = note_line(tr("SPF (JAZ, VDI 4650 Blatt 1:2024-02) = delivered heat / electricity used", "JAZ (VDI 4650 Blatt 1:2024-02) = abgegebene Wärme / eingesetzter Strom"), color=GOOD_GREEN)
        self.play(Create(box), FadeIn(panel), FadeIn(jaz_meter["group"]), FadeIn(jaz_def), run_time=1.2)
        ring_vl = highlight_param(items, "vl", color=WATER_HOT)
        self.play(Create(ring_vl), *heat(1.4), run_time=1.4)
        ring_jaz = highlight_param(items, "jaz", color=GOOD_GREEN)
        self.play(FadeOut(ring_vl), Create(ring_jaz), jaz.animate.set_value(0.85), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "gewinn_jaz", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "pflicht"))
        self.play(FadeOut(ring_jaz), FadeOut(jaz_def), FadeIn(duty), run_time=1.0)
        hold_for(self, self.NARRATION, "pflicht", during=heat)

        for mob in (*feed_streams, *back_streams, *sections, *halves, *readouts, *[th["column"] for th in thermos], vl_th["column"]):
            mob.clear_updaters()
        self.play(FadeOut(caption), FadeOut(duty), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 3 – Die Serie im Rückblick

COL_NUTZ, COL_END, COL_PRIM = semio_color("secondary"), semio_color("danger"), semio_color("info")
COL_END_TXT = interpolate_color(ManimColor(COL_END), ManimColor("#FFFFFF"), 0.4)
LOSS_COLOURS = (semio_color("warning"), semio_color("tertiary"), semio_color("primary"), semio_color("danger"))
LOSS_VALUES = tuple(int(v) for v in np.diff(np.concatenate([[CHAIN_NUTZ], np.round(CHAIN_NUTZ * np.cumprod(CHAIN_E_FACTORS))])))
STAGE_Y, STAGE_UNIT = -0.55, 0.0115
X_A, X_B, X_C = -3.05, -0.75, 1.95
X_B_WP, X_C_WP = -0.22, 2.45
CUT_X = (-3.55, -1.45, 1.30)
METER_X, TANK_X = -1.90, 0.55
GAS_METER_TURN_S = 4.0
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
    """🔥 Gas boiler in elevation at true scale — 40 % of the clear room height, foot on the floor line at ``x``."""
    h = 0.4 * room_h
    return fitted_staffage("shared-boiler-heating-cycle", width=0.806 * h, height=h, rate=BOILER_RATE).move_to(
        np.array([x, floor_y + h / 2, 0.0]))


def _tile(cx, title, detail, colour):
    """🗂️ One video of the series — framed slot with its title and what it contributed."""
    frame = RoundedRectangle(width=2.54, height=2.70, corner_radius=0, color=colour, stroke_width=2.0).move_to(
        np.array([cx, 0.45, 0.0]))
    name = body_text(title, font_size=BODY_FONT_SIZE, color=colour).move_to(np.array([cx, -0.28, 0.0]))
    detail.move_to(np.array([cx, -0.68, 0.0]))
    return VGroup(frame, name, detail)


class Beat3_SerienAbschluss(Scene):
    NARRATION = [
        ("intro",
         "Five videos, one continuous calculation — worth seeing end to end one last time.",
         "Fünf Videos, eine durchgehende Rechnung — es lohnt sich, sie einmal am Stück zu sehen."),
        ("kette_grund",
         "The fundamentals gave us the units.",
         "Die Grundlagen gaben uns die Einheiten."),
        ("kette_lueften",
         "Ventilation gave us the airflow and the heat the air carries, in winter and in summer.",
         "Die Lüftung gab uns den Luftstrom und die Wärme, die die Luft trägt, im Winter wie im Sommer."),
        ("kette_heizen",
         "Heating gave us the heat flows across the envelope in winter.",
         "Das Heizen gab uns die Wärmeströme über die Hülle im Winter."),
        ("kette_kuehlen",
         "Cooling gave us the summer flows, the sun being the big load.",
         "Das Kühlen gab uns die Sommerströme, mit der Sonne als großer Last."),
        ("bilanz",
         r"This video closed the balance — first in the room: useful energy $Q_{h}$.",
         r"Dieses Video schloss die Bilanz — zuerst im Raum: Nutzenergie $Q_{h}$."),
        ("bilanz_zaehler",
         r"Then it walked the balance out to the meter: the final energy $Q_{E}$.",
         r"Dann führte es sie hinaus bis zum Zähler: zur Endenergie $Q_{E}$."),
        ("bilanz_quelle",
         r"Further out to the source: the primary energy $Q_{P}$.",
         r"Weiter hinaus bis zur Quelle: zur Primärenergie $Q_{P}$."),
        ("bilanz_ausweis",
         "And finally onto the certificate, which prints the class of the final energy.",
         "Und schließlich auf den Ausweis, der die Klasse der Endenergie ausweist."),
        ("zahlen_nutz",
         r"We start with $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ of useful energy in the room.",
         r"Wir starten mit $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ Nutzenergie im Raum."),
        ("zahlen_zaehler",
         r"On the gas path the meter reads $Q_{E}=140\,\mathrm{kWh/(m^2\,a)}$, with the dimensionless factor $e_{E}=1.40$.",
         r"Auf dem Gasweg zeigt der Zähler $Q_{E}=140\,\mathrm{kWh/(m^2\,a)}$, mit dem einheitenlosen Faktor $e_{E}=1{,}40$."),
        ("zahlen_quelle",
         r"At the source the primary energy is $Q_{P}=154\,\mathrm{kWh/(m^2\,a)}$, with the dimensionless factor $f_{P}=1.1$.",
         r"An der Quelle sind es $Q_{P}=154\,\mathrm{kWh/(m^2\,a)}$ Primärenergie, mit dem einheitenlosen Faktor $f_{P}=1{,}1$."),
        ("zahlen_buchstabe",
         r"And from the final energy $Q_{E}$ alone follows one letter on the certificate.",
         r"Und allein aus der Endenergie $Q_{E}$ folgt ein Buchstabe auf dem Ausweis."),
        ("zahlen_wp",
         r"The heat pump delivers the same useful energy $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ as heat, but buys only $Q_{E}=31\,\mathrm{kWh/(m^2\,a)}$ of electricity.",
         r"Die Wärmepumpe liefert dieselbe Nutzenergie $Q_{h}=100\,\mathrm{kWh/(m^2\,a)}$ als Wärme, kauft aber nur $Q_{E}=31\,\mathrm{kWh/(m^2\,a)}$ Strom."),
        ("zahlen_wp_quelle",
         r"At the source that is $Q_{P}=56\,\mathrm{kWh/(m^2\,a)}$, with $f_{P}=1.8$ for electricity.",
         r"An der Quelle sind das $Q_{P}=56\,\mathrm{kWh/(m^2\,a)}$, mit $f_{P}=1{,}8$ für Strom."),
        ("zahlen_wp_buchstabe",
         "So the heat pump writes a different letter.",
         "Die Wärmepumpe schreibt deshalb einen anderen Buchstaben."),
        ("outro_wand",
         "That is the complete path — it begins with a cold wall in January.",
         "Das ist der ganze Weg — er beginnt mit einer kalten Wand im Januar."),
        ("outro_zahl",
         "And it ends with the efficiency class a landlord shows a new tenant.",
         "Und er endet bei der Effizienzklasse, die ein Vermieter einem neuen Mieter zeigt."),
    ]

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
        glow = lambda rt: [ripples([lamp["bulb"].get_center()], r_max=0.55, color=P_YELLOW, down=True, cycles=max(1.0, rt / 1.4))]
        hs_vent = detail_house_windows(house_section(np.array([xs[1] + 0.20, 0.78, 0.0]), scale=small))
        hs_heat = detail_house_windows(house_section(np.array([xs[2], 0.78, 0.0]), scale=small))
        hs_cool = detail_house_windows(house_section(np.array([xs[3] + 0.38, 0.78, 0.0]), scale=small))
        hs_small = detail_house_windows(house_section(np.array([xs[4], 0.78, 0.0]), scale=small))
        sun_small_c = np.array([xs[3] - 0.92, 1.45, 0.0])
        sun_small = sun_glyph(sun_small_c).scale(0.34)
        cool_win = hs_cool["windows"][1]
        sun_beams = sun_rays(sun_small_c, cool_win["outer"], [cool_win["sill"] + 0.04, cool_win["center"][1], cool_win["lintel"] - 0.04],
                             hs_cool["bottom_left"][1] + 0.02, gap=0.36)
        beam_paths = [[s_, h_, l_] for s_, h_, l_ in zip(sun_beams["starts"], sun_beams["hits"], sun_beams["lands"])]
        heat_paths = [smooth_path([(xs[2] + 0.25, y, 0), (xs[2] + 0.65, y + 0.02, 0), (xs[2] + 1.05, y + 0.04, 0)])
                      for y in (0.50, 0.78, 1.06)]
        vent_left = float(hs_vent["bottom_left"][0])
        vent_in = [smooth_path([(vent_left - 0.42, y, 0), (vent_left, y, 0), (vent_left + 0.50, y, 0)])
                   for y in (float(hs_vent["windows"][0]["center"][1]),)]
        vent_out = [smooth_path([(vent_left + 0.50, y, 0), (vent_left, y, 0), (vent_left - 0.42, y, 0)])
                    for y in (float(hs_vent["windows"][1]["center"][1]),)]
        tiles = VGroup(
            _tile(xs[0], tr("1 · Fundamentals", "1 · Grundlagen"), math_label(r"\Phi,\;Q,\;\Delta\theta", size=LABEL_FONT_SIZE, color=P_WHITE), P_YELLOW),
            _tile(xs[1], tr("2 · Ventilation", "2 · Lüftung"), math_label(r"\dot{V},\;\dot{Q}_{\mathrm{V}}", size=LABEL_FONT_SIZE, color=P_WHITE), VENT_BLUE),
            _tile(xs[2], tr("3 · Heating", "3 · Heizen"), body_text(tr("Losses & gains", "Verluste & Gewinne"), font_size=LABEL_FONT_SIZE - 3, color=P_WHITE), P_ORANGE),
            _tile(xs[3], tr("4 · Cooling", "4 · Kühlen"), body_text(tr("Summer loads", "Sommerlasten"), font_size=LABEL_FONT_SIZE - 3, color=P_WHITE), P_CYAN),
            _tile(xs[4], tr("5 · Energy balance", "5 · Energiebilanz"), body_text(tr("Law & certificate", "Gesetz & Ausweis"), font_size=LABEL_FONT_SIZE - 3, color=P_WHITE), P_PRIMARY),
        )
        line_y = -1.18
        thread = smooth_path([(-6.0, line_y, 0), (0.0, line_y, 0), (6.0, line_y, 0)])
        thread_guide = flow_guides(VGroup(thread), P_WHITE, opacity=0.35)
        pace = ValueTracker(1.0)
        thread_flow = _stream(thread, pace, color=P_WHITE, count=12, speed=0.10, radius=0.05)

        self.play(LaggedStart(*[FadeIn(tile, shift=DOWN * 0.1) for tile in tiles], lag_ratio=0.25), run_time=2.0)
        self.play(Create(thread_guide), run_time=0.8)
        self.add(thread_flow)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_grund"))
        self.play(FadeOut(thread_guide), pace.animate.set_value(0.0), run_time=0.6)
        self.remove(thread_flow)
        self.add(gauge["column"])
        self.play(FadeIn(lamp["group"]), Create(gauge["group"]), tiles[0][0].animate.set_stroke(width=3.6), run_time=1.0)
        self.play(gauge["level"].animate.set_value(0.8), lamp["on"].animate.set_opacity(1), lamp["off"].animate.set_opacity(0), *glow(1.6),
                  run_time=1.6)
        hold_for(self, self.NARRATION, "kette_grund", during=glow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_lueften"))
        airflow = [(vent_in, VENT_BLUE), (vent_out, P_RED, P_ORANGE)]
        self.play(Create(hs_vent["group"]), tiles[1][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(flow_animation(airflow, waves=3, radius=0.05, cycles=2.0), run_time=1.8)
        hold_for(self, self.NARRATION, "kette_lueften",
                 during=lambda rt: [flow_animation(airflow, waves=3, radius=0.05, cycles=max(1.0, rt / 0.9))])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_heizen"))
        leaving = [(heat_paths, P_RED, P_ORANGE)]
        self.play(Create(hs_heat["group"]), tiles[2][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(flow_animation(leaving, waves=3, radius=0.05, cycles=2.0), run_time=1.8)
        hold_for(self, self.NARRATION, "kette_heizen",
                 during=lambda rt: [flow_animation(leaving, waves=3, radius=0.05, cycles=max(1.0, rt / 0.9))])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "kette_kuehlen"))
        self.play(Create(hs_cool["group"]), FadeIn(sun_small), tiles[3][0].animate.set_stroke(width=3.6), run_time=1.2)
        self.play(shine(sun_beams), run_time=1.8)
        hold_for(self, self.NARRATION, "kette_kuehlen",
                 during=lambda rt: [pulse_flashes(beam_paths, P_YELLOW, repeats=max(1, int(rt / 1.6)), width=3.5)])

        hs = detail_house_windows(house_section(np.array([-5.15, STAGE_Y + 0.768, 0.0]), scale=0.64))
        bl, br = hs["bottom_left"], hs["bottom_right"]
        room_h = hs["w_height"] / 2
        rad = _heater(float(bl[1]), room_h, float(bl[0]) + 0.62)
        boiler = _boiler(float(bl[1]), room_h, float(br[0]) - 0.42)
        person = _stand(float(bl[1]), room_h, float(bl[0]) + 1.25)
        gas = ValueTracker(0.0)
        gas_path = _polyline([(TANK_X, STAGE_Y + 0.10, 0), (TANK_X, PIPE_Y, 0), (float(br[0]) - 0.42, PIPE_Y, 0),
                              (float(br[0]) - 0.42, STAGE_Y + 0.05, 0)])
        pipe = VGroup(
            Line(np.array([TANK_X, STAGE_Y, 0.0]), np.array([TANK_X, PIPE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
            Line(np.array([TANK_X, PIPE_Y, 0.0]), np.array([float(br[0]) - 0.42, PIPE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
            Line(np.array([float(br[0]) - 0.42, PIPE_Y, 0.0]), np.array([float(br[0]) - 0.42, STAGE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
            Line(np.array([METER_X, PIPE_Y, 0.0]), np.array([METER_X, STAGE_Y, 0.0]), color=COL_PRIM, stroke_width=2.4),
        )
        gas_flow = _stream(gas_path, gas, color=COL_PRIM, color_end=COL_END, count=14, speed=0.09, radius=0.05)
        meter_glyph = _gas_meter(np.array([METER_X, STAGE_Y + 0.37, 0.0]), gas)
        tank = energy_tank(np.array([TANK_X, STAGE_Y + 0.75, 0.0]), height=1.30, width=0.80, color=COL_PRIM, level=1.0)
        scale = _class_scale(CLASS_X, STAGE_Y + 1.90, STAGE_Y)
        cuts = VGroup(*[DashedLine(np.array([x, STAGE_Y + 0.02, 0.0]), np.array([x, 1.70, 0.0]), color=c, stroke_width=2.2,
                                   dash_length=0.12)
                        for x, c in zip(CUT_X, (COL_NUTZ, COL_END_TXT, COL_PRIM))])
        names = VGroup(*[body_text(t, font_size=LABEL_FONT_SIZE, color=c).move_to(np.array([x, 1.92, 0.0]))
                         for x, t, c in zip(CUT_X, (tr("Room", "Raum"), tr("Meter", "Zähler"), tr("Source", "Quelle")), (COL_NUTZ, COL_END_TXT, COL_PRIM))])
        ausweis = body_text(tr("Certificate", "Ausweis"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).move_to(np.array([CLASS_X, STAGE_Y + 2.38, 0.0]))
        warm_spots = [rad.get_top() + UP * 0.02, person.get_top() + UP * 0.04]

        def heat(rt, r_max=0.30):
            return [ripples(warm_spots, r_max=r_max, cycles=max(1.0, rt / 1.4))]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz"))
        self.play(tiles[4][0].animate.set_stroke(width=3.6), Create(hs_small["group"]), run_time=1.2)
        _freeze(gauge["column"])
        self.play(FadeOut(tiles),
                  FadeOut(VGroup(lamp["group"], gauge["group"], gauge["column"], hs_vent["group"], hs_heat["group"], hs_cool["group"], sun_small,
                                 sun_beams["group"])),
                  morph_stage.transition("demand.practice.series.small-house-to-balance-house", source=hs_small["group"], target=hs["group"]), run_time=1.5)
        self.play(FadeIn(rad), FadeIn(boiler), FadeIn(person), Create(cuts[0]), FadeIn(names[0]), *heat(1.2), run_time=1.2)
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
        stack_bw = _stack(X_B_WP, [COL_END], width=0.28)
        stack_cw = _stack(X_C_WP, [COL_END, COL_PRIM], width=0.28)
        guide = DashedLine(np.array([X_A - 0.25, STAGE_Y + CHAIN_NUTZ * STAGE_UNIT, 0.0]),
                           np.array([X_C + 0.25, STAGE_Y + CHAIN_NUTZ * STAGE_UNIT, 0.0]), color=P_WHITE, stroke_width=1.6,
                           dash_length=0.10, stroke_opacity=0.5)

        e_gas_txt, f_gas_txt = label_number(CHAIN_END / CHAIN_NUTZ, 2), label_number(CHAIN_FP_GAS, 1)
        frac = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"

        def _step_panel(parts):
            return math_panel(parts, size=24, edge_buff=2.32)

        panel_h = _step_panel([
            ("qh", r"Q_{h}", COL_NUTZ), (None, "=", P_WHITE), (None, rf"{CHAIN_NUTZ}\,{frac}", COL_NUTZ),
        ])
        panel_e = _step_panel([
            ("qe", r"Q_{E}=Q_{h}\cdot e_{E}", COL_END_TXT), (None, "=", P_WHITE),
            (None, rf"{CHAIN_NUTZ}\,{frac}\cdot {e_gas_txt}={CHAIN_END}\,{frac}", COL_END_TXT),
        ])
        panel_p = _step_panel([
            ("qp", r"Q_{P}=Q_{E}\cdot f_{P}", COL_PRIM), (None, "=", P_WHITE),
            (None, rf"{CHAIN_END}\,{frac}\cdot {f_gas_txt}={CHAIN_PRIM}\,{frac}", COL_PRIM),
        ])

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
            math_label(rf"Q\;\text{{in}}\;{UNIT_INLINE}", size=LABEL_FONT_SIZE, color=P_PRIMARY),
        ).arrange(RIGHT, buff=0.14, aligned_edge=DOWN).move_to(np.array([0.0, 2.30, 0.0]))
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
        tag_gas = body_text(tr("Gas boiler", "Gaskessel"), font_size=LABEL_FONT_SIZE - 3, color=gas_colour).next_to(chip_gas, UP, buff=0.05)
        tag_wp = body_text(tr("Heat pump", "Wärmepumpe"), font_size=LABEL_FONT_SIZE - 3, color=wp_colour).next_to(chip_wp, UP, buff=0.05)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_nutz"))
        stage = VGroup(hs["group"], rad, boiler, person, pipe, meter_glyph, tank["group"], tank["fill"])
        _freeze(stage, gas_flow)
        self.remove(gas_flow)
        self.play(FadeOut(stage), run_time=1.2)
        self.add(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read)
        self.play(FadeIn(panel_h[0]), Create(panel_h[1]), FadeIn(unit_note), FadeIn(form_names[0]),
                  stack_a["heights"][0].animate.set_value(CHAIN_NUTZ), run_time=1.6)
        self.play(Create(guide), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_nutz")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_zaehler"))
        self.add(qe_read)
        self.play(FadeOut(panel_h[0]), FadeOut(panel_h[1]), FadeIn(panel_e[0]), Create(panel_e[1]), FadeIn(form_names[1]),
                  stack_b["heights"][0].animate.set_value(CHAIN_NUTZ), run_time=1.0)
        for h, value in zip(stack_b["heights"][1:], LOSS_VALUES):
            self.play(h.animate.set_value(value), run_time=0.8)
        hold_for(self, self.NARRATION, "zahlen_zaehler")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_quelle"))
        self.add(qp_read)
        self.play(FadeOut(panel_e[0]), FadeOut(panel_e[1]), FadeIn(panel_p[0]), Create(panel_p[1]), FadeIn(form_names[2]),
                  *[h.animate.set_value(v) for h, v in zip(stack_c["heights"][:-1], (CHAIN_NUTZ, *LOSS_VALUES))], run_time=1.2)
        self.play(stack_c["heights"][-1].animate.set_value(CHAIN_PRIM - CHAIN_END), run_time=1.2)
        hold_for(self, self.NARRATION, "zahlen_quelle")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_buchstabe"))
        self.play(FadeIn(link_gas), FadeIn(chip_gas, shift=LEFT * 0.2), FadeIn(tag_gas), run_time=1.4)
        hold_for(self, self.NARRATION, "zahlen_buchstabe")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp"))
        self.add(wp_e_read, wp_tags[0])
        self.play(stack_bw["heights"][0].animate.set_value(CHAIN_END_WP), run_time=1.4)
        hold_for(self, self.NARRATION, "zahlen_wp")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp_quelle"))
        self.add(wp_p_read, wp_tags[1])
        self.play(stack_cw["heights"][0].animate.set_value(CHAIN_END_WP),
                  stack_cw["heights"][1].animate.set_value(CHAIN_PRIM_WP - CHAIN_END_WP),
                  run_time=1.4)
        hold_for(self, self.NARRATION, "zahlen_wp_quelle")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zahlen_wp_buchstabe"))
        self.play(morph_stage.transition("demand.practice.series.gas-class-chip-to-heat-pump-chip", source=chip_gas, target=chip_wp), FadeIn(link_wp), FadeIn(tag_wp), run_time=1.6)
        hold_for(self, self.NARRATION, "zahlen_wp_buchstabe")

        ho = detail_house_windows(house_section(np.array([-3.0, -0.50, 0.0]), scale=0.95))
        ho_bl, ho_floor = ho["bottom_left"], float(ho["bottom_left"][1])
        ho_room_h = ho["w_height"] / 2
        cold_wall = Line(ho_bl + RIGHT * 0.01, ho_bl + UP * ho_room_h + RIGHT * 0.01, color=COLD_BLUE, stroke_width=6)
        cold_spots = [ho_bl + UP * 0.30 + RIGHT * 0.03, ho_bl + UP * 0.80 + RIGHT * 0.03]
        ground = Line(np.array([2.00, ho_floor, 0.0]), np.array([4.40, ho_floor, 0.0]), color=P_PRIMARY, stroke_width=2.2)
        landlord = _talker(ho_floor, ho_room_h, 2.70)
        tenant = _talker(ho_floor, ho_room_h, 3.50)
        speech = _class_chip(gas_class, gas_colour, np.array([2.70, 0.30, 0.0]))
        cloud = cloud_glyph(speech, pad=(0.34, 0.26))
        trail = cloud_trail(cloud, landlord.get_top() + UP * 0.12)

        def cold_air(rt):
            return [ripples(cold_spots, r_max=0.5, color=COLD_BLUE, facing=0.0, cycles=max(1.0, rt / 1.4))]

        _freeze(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read, qe_read, qp_read,
                wp_e_read, wp_p_read)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro_wand"))
        self.play(FadeOut(VGroup(stack_a["mob"], stack_b["mob"], stack_c["mob"], stack_bw["mob"], stack_cw["mob"], qh_read,
                                 qe_read, qp_read, wp_e_read, wp_p_read, wp_tags, unit_note, tag_gas, tag_wp, link_wp, chip_wp,
                                 chip_gas, link_gas, panel_p[0], panel_p[1], form_names, guide, cuts, names, scale["bands"], ausweis)),
                  run_time=1.2)
        self.play(Create(ho["group"]), run_time=1.4)
        self.play(Create(cold_wall), *cold_air(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "outro_wand", during=cold_air)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro_zahl"))
        self.play(Create(ground), FadeIn(landlord), FadeIn(tenant), *cold_air(1.4), run_time=1.4)
        self.play(FadeIn(cloud), FadeIn(speech), FadeIn(trail), *cold_air(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "outro_zahl", during=cold_air)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.6)

#endregion
