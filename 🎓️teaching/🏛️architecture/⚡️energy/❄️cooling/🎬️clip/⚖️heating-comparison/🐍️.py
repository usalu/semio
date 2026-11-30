

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))
import numpy as np
from manim import *

from pathlib import Path as _Path


_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
SUBTITLE_FONT_SIZE = _manim_module.SUBTITLE_FONT_SIZE
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_GREEN = _manim_module.P_GREEN
P_BLUE = _manim_module.P_BLUE
watt_anchor = _manim_module.watt_anchor
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
raffstore_glyph = _manim_module.raffstore_glyph
chip = _manim_module.chip
sun_glyph = _manim_module.sun_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
pulse_flashes = _manim_module.pulse_flashes
ripples = _manim_module.ripples
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
thermometer_glyph = _manim_module.thermometer_glyph
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
load_vo_timing = _manim_module.load_vo_timing

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Heizwärmebedarf vs. Kühllast"

# Shared layout anchors — one house and one thermometer slot for every beat so
# winter / summer / cooling stay visually continuous.
HOUSE_CENTER = ORIGIN + DOWN * 0.75
SUN_C = np.array([-4.2, 1.35, 0.0])
THERM_BOTTOM = np.array([3.3, -1.55, 0.0])
DESK_SURFACE_M = 0.72
TOASTER_RATE = 12.0
LAPTOP_RATE = 24.0
_SEASON_CASTS = {
    False: {"table": "cooling-heating-comparison-table-winter", "desk": "shared-desk-winter", "toaster": "shared-toaster-winter", "laptop": "cooling-heating-comparison-laptop", "lamp": "shared-lamp-winter"},
    True: {"table": "cooling-heating-comparison-table-summer", "desk": "shared-desk-summer", "toaster": "cooling-heating-comparison-toaster-summer", "laptop": "cooling-heating-comparison-laptop-summer", "lamp": "shared-lamp-summer"},
}
COOLER_RATE = 45.0
CAST_MARGIN_M = 0.05
MOUNT_TOP_FRACTION = 0.88
WALL_GAP = 0.06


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

def _house():
    """🏠 The Physical Fundamentals section house at the shared anchor, plus its interior air for heat tinting."""
    house = detail_house_windows(house_section(HOUSE_CENTER))
    t = 0.1
    inner_peak = house["roof_peak"] + DOWN * 0.14
    air = Polygon(
        house["bottom_left"] + RIGHT * t + UP * 0.02, house["bottom_right"] + LEFT * t + UP * 0.02,
        house["top_right"] + LEFT * t + DOWN * 0.06, inner_peak, house["top_left"] + RIGHT * t + DOWN * 0.06,
        stroke_width=0, fill_color=P_RED, fill_opacity=0.0,
    )
    air.set_z_index(-1)
    house["air"] = air
    return house


def _solar(house, *, per_window: int = 2):
    """☀️ Sun plus parallel straight rays through both windows, landing on the floor of each storey."""
    sun = sun_glyph(SUN_C).scale(0.42)
    floors = (house["bottom_left"][1], house["level_1"].get_center()[1])
    spread = np.linspace(0.14, -0.14, per_window)
    sets = [sun_rays(SUN_C, w["outer"], [w["center"][1] + dy for dy in spread], floor_y, gap=0.5)
            for w, floor_y in zip(house["windows"], floors)]
    paths = [[s, h, p] for r in sets for s, h, p in zip(r["starts"], r["hits"], r["lands"])]
    return {"sun": sun, "rays": sets, "paths": paths, "group": VGroup(sun, *[r["group"] for r in sets])}


def _internal_gains(house, *, overheated: bool = False):
    """💡 Occupant, kitchen toaster, desk laptop and two pendant lamps — handcrafted thermal staffage inside the house.

    The occupant, the toaster (a 5 minute toast cycle) and the laptop (a 10 minute work-and-sleep day) play their transients, run faster than real time through ``rate``.
    See ``🧍️staffage`` in the visuals package: casts ``cooling-heating-comparison-*`` in its manifest.
    """
    floor_y = house["bottom_left"][1]
    mid_y = house["level_1"].get_center()[1]
    unit = room_metre(house["w_height"] / 2)

    person = staffage_motion("shared-person-fanning" if overheated
                             else "shared-person-winter", unit=unit,
                             anchor=np.array([-0.75, floor_y, 0.0]))

    casts = _SEASON_CASTS[overheated]
    table = staffage(casts["table"], unit=unit, anchor=np.array([0.8, floor_y, 0.0]))
    toaster = staffage_motion(casts["toaster"], unit=unit, rate=TOASTER_RATE,
                             anchor=np.array([0.8, floor_y + staffage_height(casts["table"]) * unit, 0.0]))
    kitchen = VGroup(table, toaster)

    desk_top = mid_y + DESK_SURFACE_M * unit
    desk = staffage(casts["desk"], unit=unit, anchor=np.array([0.65, mid_y, 0.0]))
    laptop = staffage_motion(casts["laptop"], unit=unit, rate=LAPTOP_RATE, anchor=np.array([0.65 + 1.15 * unit, desk_top, 0.0]))
    device = VGroup(desk, laptop)

    roof_x = -0.75
    roof_y = house["top_left"][1] - 0.05 + (house["roof_peak"][1] - 0.12 - house["top_left"][1] + 0.05) * (
        (roof_x - house["top_left"][0]) / (house["roof_peak"][0] - house["top_left"][0]))
    lamp_low = staffage(casts["lamp"], unit=unit).align_to(np.array([0.15, mid_y, 0.0]), UP)
    lamp_low.set_x(0.15)
    lamp_up = staffage(casts["lamp"], unit=unit).align_to(np.array([roof_x, roof_y, 0.0]), UP)
    lamp_up.set_x(roof_x)

    warm = [person.get_center() + UP * 0.12, laptop.get_center(), toaster.get_center()]
    bulbs = [lamp_low.get_bottom() + UP * 0.1, lamp_up.get_bottom() + UP * 0.1]
    return {
        "person": person, "device": device, "kitchen": kitchen, "lamps": VGroup(lamp_low, lamp_up),
        "sources": VGroup(device, person, kitchen, lamp_low, lamp_up),
        "warm": warm, "bulbs": bulbs,
    }


def _gain_heat(gains, run_time: float, *, color=P_ORANGE):
    """🔥 Long-wave heat from every internal source — ripples from people and devices, down from the lamps."""
    cycles = max(1.0, run_time / 1.3)
    return [ripples(gains["warm"], r_max=0.42, color=color, cycles=cycles),
            ripples(gains["bulbs"], r_max=0.4, color=P_RED, down=True, cycles=cycles)]


def _room_thermometer(temp: ValueTracker):
    """🌡️ Physical Fundamentals thermometer whose column and reading follow the room temperature."""
    th = thermometer_glyph(THERM_BOTTOM, height=1.9, level=(temp.get_value() - 15) / 25)
    th["column"].add_updater(lambda m: th["level"].set_value((temp.get_value() - 15) / 25))
    title = Text(tr("Room temperature", "Raumtemperatur"), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(th["group"], UP, buff=0.18)

    def reading():
        t = temp.get_value()
        color = P_RED if t > 26.5 else P_WHITE
        return math_label(rf"{label_number(t)}\,\mathrm{{°C}}", size=SUBTITLE_FONT_SIZE, color=color)

    read = always_redraw(lambda: reading().next_to(th["group"][0], RIGHT, buff=0.22))
    return {"static": VGroup(th["group"], title), "column": th["column"], "read": read}


def _build_ahu(house: dict):
    """🌀 Lüftungsgerät hanging high on a wall beside the house (top at ``MOUNT_TOP_FRACTION`` of a storey) — fan, cooling coil and the four air paths of DIN EN 16798-3.

    Außenluft → Kühlregister → Zuluft through the lower window, Abluft through
    the upper window → fan → Fortluft above. Paths feed ``flow_guides`` +
    ``animate_flows`` so the air visibly moves and changes colour at the coil.
    """
    floor_y = house["bottom_left"][1]
    win_lo, win_hi = house["windows"]
    wx = win_lo["outer"]
    storey = house["w_height"] / 2
    metres = room_metre(storey)
    ventilator = staffage_motion("ventilation-mechanical-mvhr", unit=room_metre(storey), rate=0.0)
    coil = staffage("physics-fundamentals-evaporator", unit=metres).next_to(ventilator, RIGHT, buff=0.03 * metres, aligned_edge=DOWN)
    unit = VGroup(ventilator, coil)
    margin = CAST_MARGIN_M * metres
    unit.shift(np.array([-3.0 - unit.get_left()[0], floor_y + MOUNT_TOP_FRACTION * storey - (unit.get_top()[1] - margin), 0.0]))
    wall_x = unit.get_left()[0] + margin - WALL_GAP
    casing_top = unit.get_top()[1] - margin
    wall = VGroup(
        Line([wall_x, floor_y, 0], [wall_x, floor_y + storey, 0], color=P_WHITE, stroke_width=3.2),
        Line([wall_x - 0.1, floor_y + storey, 0], [wall_x + 0.28, floor_y + storey, 0], color=P_WHITE, stroke_width=3.2),
        *[Line([wall_x, y, 0], [wall_x + WALL_GAP + 0.01, y, 0], color=P_WHITE, stroke_width=3.2) for y in (casing_top - 0.2 * unit.height, casing_top - 0.8 * unit.height)],
    )
    fan_center = ventilator.get_center()
    coil_c = coil.get_center()

    lo_y, hi_y = win_lo["center"][1], win_hi["center"][1]
    supply_pts = [(-4.75, coil_c[1] - 0.3), (-3.9, coil_c[1] - 0.12), (coil_c[0], coil_c[1]),
                  (-2.5, lo_y + 0.12), (wx - 0.4, lo_y), (wx + 0.5, lo_y - 0.05), (wx + 1.3, floor_y + 0.25)]
    extract_pts = [(wx + 1.4, hi_y - 0.3), (wx + 0.5, hi_y), (wx - 0.45, hi_y), (fan_center[0] + 0.25, fan_center[1] - 0.05),
                   (fan_center[0], fan_center[1] + 0.25), (fan_center[0] - 0.05, fan_center[1] + 0.8),
                   (fan_center[0] + 0.35, fan_center[1] + 1.3)]
    supply_paths = VGroup(*[smooth_path([np.array([x, y + dy, 0.0]) for x, y in supply_pts]) for dy in (0.0, -0.1 * metres)]).set_stroke(width=1.5)
    extract_paths = VGroup(*[smooth_path([np.array([x + dx, y, 0.0]) for x, y in extract_pts]) for dx in (0.0, 0.1 * metres)]).set_stroke(width=1.5)

    labels = VGroup(
        Text(tr("Outdoor air", "Außenluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(
            np.array([supply_pts[0][0], supply_pts[0][1], 0.0]), DOWN, buff=0.22),
        Text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(np.array([wx + 0.75, lo_y + 0.32, 0.0])),
        Text(tr("Extract air", "Abluft"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([wx + 0.85, hi_y + 0.3, 0.0])),
        Text(tr("Exhaust air", "Fortluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(
            np.array([extract_pts[-1][0], extract_pts[-1][1], 0.0]), UP, buff=0.1).shift(LEFT * 0.55),
        wall,
    )
    unit_label = Text(tr("Ventilation unit\nwith cooling coil", "Lüftungsgerät\nmit Kühlregister"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY, line_spacing=0.8)
    unit_label.move_to(np.array([-5.3, unit.get_top()[1] + 0.95, 0.0]))
    unit_leader = Line(unit_label.get_right() + RIGHT * 0.1, unit.get_corner(UL) + DOWN * 0.2 * unit.height,
                       color=P_PRIMARY, stroke_width=1.4, stroke_opacity=0.7)
    return {
        "unit": unit, "coil_c": coil_c,
        "supply_paths": supply_paths, "extract_paths": extract_paths,
        "labels": labels, "unit_label": VGroup(unit_label, unit_leader), "top": extract_pts[-1],
    }

#endregion


#region Beat 1 — Winter helpful gains

class Beat1_WinterGains(Scene):
    NARRATION = [
        ("intro",
         "In winter, free heat gains are welcome — they cut the annual heating demand we must cover.",
         "Im Winter sind kostenlose Wärmegewinne willkommen — sie senken den Heizwärmebedarf."),
        ("solar",
         "Solar gains enter through the windows and warm the rooms for free.",
         "Solare Gewinne treten durch die Fenster ein und heizen die Räume kostenlos."),
        ("internal",
         "People, devices and lights add internal gains — roughly a laptop and a person as everyday watt anchors.",
         "Personen, Geräte und Licht erzeugen interne Gewinne — greifbar wie Laptop und Person."),
        ("outro",
         "Together they cover part of the winter heating demand in DIN/TS 18599. A design heating load after DIN EN 12831-1 usually ignores them.",
         "Zusammen decken sie einen Teil des Heizwärmebedarfs nach DIN/TS 18599. Eine Auslegungsheizlast nach DIN EN 12831-1 lässt sie meist weg."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("In winter: welcome free heat", "Im Winter: Erwünschte kostenlose Wärme"))
        din = _din_ref(_references.cite("!din-v-4108-6") + "\n" + _references.cite(("din-ts-18599-2", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        self.add(house["air"])
        self.play(FadeIn(house["group"]), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4)

        solar = _solar(house)
        solar_label = Text(tr("Solar gains", "Solare Gewinne"), font_size=BODY_FONT_SIZE, color=P_YELLOW)
        solar_label.move_to(SUN_C + np.array([-0.8, -0.85, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "solar"))
        self.play(FadeIn(solar["sun"], scale=0.7), FadeIn(solar_label), run_time=0.7)
        self.play(*[shine(r, lag=0.25) for r in solar["rays"]], run_time=1.6)
        self.play(house["air"].animate.set_fill(P_ORANGE, opacity=0.08), run_time=0.6)
        hold_for(self, self.NARRATION, "solar",
                 during=lambda rt: [pulse_flashes(solar["paths"], P_YELLOW, repeats=max(1, int(rt / 1.6)))])

        gains = _internal_gains(house)
        internal_label = Text(tr("Internal gains", "Interne Gewinne"), font_size=BODY_FONT_SIZE, color=P_ORANGE)
        internal_label.next_to(house["floor"], DOWN, buff=0.2)
        laptop_anchor = watt_anchor(60, compare="laptop", title=tr("Device", "Gerät")).scale(0.55)
        person_anchor = watt_anchor(120, compare="person", title="Person").scale(0.55)
        anchor_row = VGroup(person_anchor, laptop_anchor).arrange(DOWN, buff=0.4)
        anchor_row.next_to(house["walls"], RIGHT, buff=0.55)
        anchor_row.set_y(house["center"][1])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "internal"))
        self.play(LaggedStart(*[FadeIn(s) for s in gains["sources"]], lag_ratio=0.2), FadeIn(internal_label),
                  run_time=1.2)
        self.play(*_gain_heat(gains, 1.4), FadeIn(person_anchor), FadeIn(laptop_anchor), run_time=1.4)
        hold_for(self, self.NARRATION, "internal", during=lambda rt: _gain_heat(gains, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        hold_for(self, self.NARRATION, "outro", during=lambda rt: [
            *_gain_heat(gains, rt), pulse_flashes(solar["paths"], P_YELLOW, repeats=max(1, int(rt / 1.6)))])

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 2 — Summer overheating

class Beat2_SummerOverheat(Scene):
    NARRATION = [
        ("intro",
         "In summer the same gains become a problem — the building overheats.",
         "Im Sommer werden dieselben Gewinne zum Problem — das Gebäude überhitzt."),
        ("excess",
         "Solar gains turn excessive under a harsh red sun, and internal gains keep adding heat inside.",
         "Solare Gewinne werden übermäßig, und interne Gewinne führen weiter Wärme im Inneren zu."),
        ("trap",
         r"Heat is trapped in the insulated envelope — watch the room temperature $\theta_{\mathrm{i}}$ climb toward $35\,\mathrm{°C}$.",
         r"Wärme staut sich in der gedämmten Hülle — die Raumtemperatur $\theta_{\mathrm{i}}$ steigt Richtung $35\,\mathrm{°C}$."),
        ("outro",
         "Without cooling technology the room stays too warm on a hot summer day.",
         "Ohne Kühltechnik bleibt der Raum am heißen Sommertag zu warm."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("In summer: overheating behind glass", "Im Sommer: Überhitzung hinter Glas"))
        din = _din_ref(_references.cite(("din-4108-2", "abschn8")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        self.add(house["air"], house["group"])
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        solar = _solar(house, per_window=3)
        solar_label = Text(tr("Excessive\nsolar gains", "Übermäßige\nsolare Gewinne"), font_size=LABEL_FONT_SIZE, color=P_RED, line_spacing=0.8)
        solar_label.move_to(SUN_C + np.array([-0.8, -0.95, 0.0]))
        gains = _internal_gains(house, overheated=True)
        internal_label = Text(tr("Internal gains", "Interne Gewinne"), font_size=BODY_FONT_SIZE, color=P_RED)
        internal_label.next_to(house["floor"], DOWN, buff=0.2)

        def summer_heat(rt):
            return [*_gain_heat(gains, rt, color=P_RED),
                    pulse_flashes(solar["paths"], P_YELLOW, repeats=max(1, int(rt / 1.4)))]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "excess"))
        self.play(FadeIn(solar["sun"], scale=0.7), FadeIn(solar_label), run_time=0.6)
        self.play(*[shine(r, lag=0.2) for r in solar["rays"]],
                  LaggedStart(*[FadeIn(s) for s in gains["sources"]], lag_ratio=0.2), FadeIn(internal_label),
                  run_time=1.6)
        hold_for(self, self.NARRATION, "excess", during=summer_heat)

        temp = ValueTracker(20)
        therm = _room_thermometer(temp)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "trap"))
        self.play(FadeIn(therm["static"]), FadeIn(therm["column"]), FadeIn(therm["read"]), run_time=0.8)
        self.play(temp.animate.set_value(35), house["air"].animate.set_fill(P_RED, opacity=0.3), *summer_heat(3.4),
                  run_time=3.4, rate_func=linear)
        hold_for(self, self.NARRATION, "trap", during=summer_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        hold_for(self, self.NARRATION, "outro", during=summer_heat)

        therm["column"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 3 — Cooling system activation

class Beat3_CoolingSystem(Scene):
    NARRATION = [
        ("intro",
         r"The cooling load $\dot{Q}_{\mathrm{C}}$ is the heat flow we must remove so the room returns to comfort.",
         r"Die Kühllast $\dot{Q}_{\mathrm{C}}$ ist der Wärmestrom, den wir aktiv abführen müssen, damit der Raum wieder komfortabel wird."),
        ("vent",
         "An air-handling unit extracts the warm room air high up, cools outdoor air at its cooling coil and supplies it low into the room.",
         "Ein Lüftungsgerät saugt die warme Raumluft oben als Abluft ab, kühlt Außenluft am Kühlregister und bläst sie unten als Zuluft ein."),
        ("coil",
         r"At the cooling coil the hot outdoor air is cooled from $32\,\mathrm{°C}$ to a supply temperature of $18\,\mathrm{°C}$, $\Delta\theta=14\,\mathrm{K}$.",
         r"Am Kühlregister wird die heiße Außenluft von $32\,\mathrm{°C}$ auf eine Zulufttemperatur von $18\,\mathrm{°C}$ gekühlt, $\Delta\theta=14\,\mathrm{K}$."),
        ("latent",
         r"That $\Delta\theta$ is the sensible heat removed; condensing moisture adds the latent part.",
         r"Dieses $\Delta\theta$ ist die sensible Wärme; kondensierende Feuchte kommt latent dazu."),
        ("free",
         r"If outdoor air were already about $18\,\mathrm{°C}$, we would not need this cooling machine — free ventilation would suffice.",
         r"Wäre die Außenluft schon etwa $18\,\mathrm{°C}$, brauchten wir diese Kühlmaschine nicht — freie Lüftung reichte."),
        ("free_arch",
         "Shading and available thermal mass still cut the load — watch those architectural levers now.",
         "Verschattung und verfügbare Speichermasse senken die Last trotzdem — diese Hebel jetzt im Bild."),
        ("cool_down",
         r"As heat leaves, the interior cools and the thermometer settles near $26\,\mathrm{°C}$ again.",
         r"Wenn Wärme abfließt, kühlt der Innenraum — das Thermometer sinkt wieder Richtung $26\,\mathrm{°C}$."),
        ("outro",
         r"The cooling load is the sum of transmission, ventilation, solar and internal loads: $\dot{Q}_{\mathrm{C}}=\dot{Q}_{\mathrm{T}}+\dot{Q}_{\mathrm{V}}+\dot{Q}_{\mathrm{S}}+\dot{Q}_{\mathrm{i}}$.",
         r"Die Kühllast ist die Summe aus Transmissions-, Lüftungs-, solarer und interner Last: $\dot{Q}_{\mathrm{C}}=\dot{Q}_{\mathrm{T}}+\dot{Q}_{\mathrm{V}}+\dot{Q}_{\mathrm{S}}+\dot{Q}_{\mathrm{i}}$."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("The cooling load as power to be removed", "Die Kühllast als abzuführende Leistung"))
        din = _din_ref(_references.cite(("vdi-2078", "kuehllast")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        house["air"].set_fill(P_RED, opacity=0.3)
        temp = ValueTracker(35)
        therm = _room_thermometer(temp)
        self.add(house["air"], house["group"], therm["static"], therm["column"], therm["read"])
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        ahu = _build_ahu(house)
        supply_guides = flow_guides(ahu["supply_paths"], P_CYAN, opacity=0.22)
        extract_guides = flow_guides(ahu["extract_paths"], P_RED, opacity=0.22)
        streams = [(ahu["extract_paths"], P_RED, P_ORANGE), (ahu["supply_paths"], P_ORANGE, P_CYAN)]

        def running(rt):
            return [flow_animation(streams, waves=5, cycles=rt / 1.6)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vent"))
        self.play(FadeIn(ahu["unit"]), Create(supply_guides), Create(extract_guides),
                  FadeIn(ahu["labels"]), FadeIn(ahu["unit_label"]), run_time=1.6)
        self.play(*running(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "vent", during=running)

        ahu["unit"].rate = COOLER_RATE
        coil_temp = ValueTracker(32.0)
        coil_read = math_readout(
            lambda: rf"{label_number(coil_temp.get_value())}\,\mathrm{{°C}}",
            lambda: ahu["coil_c"] + LEFT * 1.45 + UP * 0.35,
            size=BODY_FONT_SIZE, color=P_WHITE, edge="right",
        )
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "coil"))
        self.add(coil_read)
        self.play(
            coil_temp.animate.set_value(18),
            *running(2.4),
            run_time=2.4,
        )
        hold_for(self, self.NARRATION, "coil", during=running)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "latent"))
        hold_for(self, self.NARRATION, "latent", during=running)

        shade = VGroup()
        for win in house["windows"]:
            height = win["lintel"] - win["sill"]
            depth = min(0.18, 0.4 * height)
            shade.add(raffstore_glyph(win["outer"] - depth * 0.35, win["lintel"] + 0.02, win["sill"] - 0.02, depth=depth)["group"])
        mass_chip = chip(tr("Available thermal mass", "Verfügbare Speichermasse"), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        mass_chip.next_to(house["floor"], DOWN, buff=0.12)
        shade_chip = chip(tr("External shading", "Außenliegender Sonnenschutz"), P_YELLOW, font_size=LABEL_FONT_SIZE)
        shade_chip.next_to(shade, LEFT, buff=0.2)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "free"))
        hold_for(self, self.NARRATION, "free", during=running)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "free_arch"))
        self.play(FadeIn(shade), FadeIn(shade_chip), FadeIn(mass_chip), *running(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "free_arch", during=running)
        self.play(FadeOut(shade), FadeOut(shade_chip), FadeOut(mass_chip), run_time=0.5)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cool_down"))
        self.play(*running(4.0), house["air"].animate.set_fill(P_CYAN, opacity=0.06), temp.animate.set_value(26),
                  run_time=4.0)
        hold_for(self, self.NARRATION, "cool_down", during=running)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        top = np.array([ahu["top"][0], ahu["top"][1], 0.0])
        qk_symbol = math_label(r"\dot{Q}_{\mathrm{C}}=\dot{Q}_{\mathrm{T}}+\dot{Q}_{\mathrm{V}}+\dot{Q}_{\mathrm{S}}+\dot{Q}_{\mathrm{i}}",
                               at=np.array([-6.4, 2.45, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        qk_word = Text(tr("Cooling load", "Kühllast"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        qk_word.next_to(qk_symbol, DOWN, buff=0.12).align_to(qk_symbol, LEFT)
        self.play(FadeIn(qk_symbol), FadeIn(qk_word), *running(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "outro", during=running)

        therm["column"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion
