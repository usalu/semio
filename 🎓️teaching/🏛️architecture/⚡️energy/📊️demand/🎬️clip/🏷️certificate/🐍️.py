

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
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
body_text = _manim_module.body_text
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
P_PRIMARY = _manim_module.P_PRIMARY
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
note_line = _manim_module.note_line
chip = _manim_module.chip
cross_mark = _manim_module.cross_mark
ripples = _manim_module.ripples
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
furnish_house = _manim_module.furnish_house
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
thermometer_glyph = _manim_module.thermometer_glyph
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
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Der Energieausweis"

BEDARF_CYAN = semio_color("secondary")
VERBRAUCH_ORANGE = semio_color("tertiary")
PRIM_VIOLET = semio_color("info")
END_RED = semio_color("danger")
END_TXT = interpolate_color(ManimColor(END_RED), ManimColor("#FFFFFF"), 0.4)
AMBIENT_GREEN = semio_color("success")

CLASSES = (
    ("A+", 30, "#1D7A3E"), ("A", 50, "#3FA34D"), ("B", 75, "#8DC63F"),
    ("C", 100, "#C7D93A"), ("D", 130, "#F9E547"), ("E", 160, "#F5A623"),
    ("F", 200, "#E8622C"), ("G", 250, "#D0342C"), ("H", None, "#A61C1C"),
)

GAS_END, WP_END = 140, 31
Q_NUTZ = 100
UNIT = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"
UNIT_FRAC = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"
STAGE_U = 0.0095
MONTHS = 36

_SEASON = np.array([0.55 + 0.45 * np.cos(2 * np.pi * (m % 12) / 12) for m in range(MONTHS)])
_RAW = np.clip(_SEASON * (1.0 + np.random.default_rng(6).uniform(-0.38, 0.38, MONTHS)), 0.06, 1.0)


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


def _regroup(scene, group):
    """🧲 Make ``group`` the scene's own entry for its parts, so a transition that consumes it removes every part and not just the group object."""
    family = set(group.get_family())
    scene.remove(*[m for m in scene.mobjects if m is not group and family.intersection(m.get_family())])
    scene.add(group)
#endregion


#region Shared visual motifs

#region Certificates
def _document(center, *, color, width=2.20, height=0.95, lines=3):
    """📄 Certificate card — header band plus ruled body lines."""
    center = np.array(center, dtype=float)
    card = RoundedRectangle(corner_radius=0, width=width, height=height,
                            color=color, stroke_width=_theme_module.CHROME_BORDER).move_to(center)
    card.set_fill(P_DEEP_DARK, opacity=0.9)
    header = Rectangle(width=width - 0.28, height=0.20, color=color,
                       fill_color=color, fill_opacity=0.55, stroke_width=0)
    header.move_to(card.get_top() + DOWN * 0.26)
    rules = VGroup(*[
        Line(np.array([card.get_left()[0] + 0.20, y, 0]),
             np.array([card.get_right()[0] - 0.20, y, 0]),
             color=color, stroke_width=1.1, stroke_opacity=0.45)
        for y in np.linspace(center[1] - height * 0.06, center[1] - height * 0.34, lines)
    ])
    return VGroup(card, header, rules)


def _rule_ys(center, height, count):
    """📏 Heights of the ruled lines on a ``_certificate`` sheet."""
    return np.linspace(center[1] + height * 0.22, center[1] - height * 0.34, count)


def _certificate(center, color, name, *, width, height, rules=3):
    """📃 Titled certificate sheet — ``(card with ruled lines, title above the card)``."""
    center = np.append(np.array(center, dtype=float)[:2], 0.0)
    card = _document(center, color=color, width=width, height=height, lines=0)
    lines = VGroup(*[
        Line(np.array([center[0] - width / 2 + 0.3, y, 0.0]), np.array([center[0] + width / 2 - 0.3, y, 0.0]),
             color=color, stroke_width=1.1, stroke_opacity=0.45)
        for y in _rule_ys(center, height, rules)
    ])
    label = body_text(name, font_size=LABEL_FONT_SIZE, color=color).move_to(center + UP * (height / 2 + 0.26))
    return VGroup(VGroup(card, lines), label)
#endregion


#region Efficiency band
def _class_strip(center, *, width=11.0, height=0.62, font=LABEL_FONT_SIZE - 2):
    """🌈 Horizontal A+ → H efficiency band with one letter per class.

    Equal-width classes: the printed certificate's bands are not linear in
    kWh either, and equal widths are the only way nine letters stay readable.
    """
    center = np.array(center, dtype=float)
    seg_w = width / len(CLASSES)
    bands = VGroup()
    for i, (letter, _bound, colour) in enumerate(CLASSES):
        rect = Rectangle(width=seg_w, height=height, color=colour,
                         fill_color=colour, fill_opacity=0.92, stroke_width=1.0)
        rect.move_to(center + RIGHT * (-width / 2 + seg_w * (i + 0.5)))
        text = body_text(letter, font_size=font, color=P_DEEP_DARK)
        text.move_to(rect.get_center())
        bands.add(VGroup(rect, text))
    return {"bands": bands, "center": center, "width": width, "height": height, "seg_w": seg_w}


def _class_index(value: float) -> int:
    """🔢 Which efficiency class an Endenergie value falls into.

    Each class is "up to and including" its bound (GEG Anlage 10) — a value
    sitting exactly on 30, 50, 75 … belongs to the lower-lettered class, not
    the next one up, so this must be ``<=``, not ``<``.
    """
    for i, (_letter, bound, _colour) in enumerate(CLASSES):
        if bound is None or value <= bound:
            return i
    return len(CLASSES) - 1


def _class_letter(value: float) -> str:
    """🔤 The efficiency-class letter an Endenergie value earns."""
    return CLASSES[_class_index(value)][0]


def _class_x(strip, value: float) -> float:
    """📍 Screen x of a value on the band — linear inside its class, so a pointer glides without jumping."""
    index = _class_index(value)
    lower = 0 if index == 0 else CLASSES[index - 1][1]
    upper = CLASSES[index][1]
    frac = 0.5 if upper is None else (value - lower) / (upper - lower)
    left = strip["center"][0] - strip["width"] / 2 + strip["seg_w"] * index
    return float(left + strip["seg_w"] * min(max(frac, 0.0), 1.0))


def _pointer(strip, value, color):
    """🧭 Gauge pointer riding the band — tip at the value's x, live class letter above, driven by a ``ValueTracker``."""
    top = strip["center"][1] + strip["height"] / 2

    def build():
        v = value.get_value()
        x = _class_x(strip, v)
        tip = Polygon(np.array([x, top + 0.03, 0.0]), np.array([x - 0.11, top + 0.22, 0.0]),
                      np.array([x + 0.11, top + 0.22, 0.0]), color=color, fill_color=color,
                      fill_opacity=1.0, stroke_width=0)
        disc = Circle(radius=0.18, color=color, fill_color=color, fill_opacity=1.0,
                      stroke_width=0).move_to(np.array([x, top + 0.40, 0.0]))
        letter = body_text(_class_letter(v), font_size=LABEL_FONT_SIZE - 2, color=P_DEEP_DARK)
        letter.move_to(disc.get_center())
        return VGroup(tip, disc, letter)

    return always_redraw(build)


def _class_badge(letter, colour, center, *, size=0.5, font=BODY_FONT_SIZE):
    """🏷️ Square efficiency-class badge carrying one letter."""
    box = Rectangle(width=size, height=size, color=colour, fill_color=colour, fill_opacity=0.92,
                    stroke_width=1.0).move_to(center)
    return VGroup(box, body_text(letter, font_size=font, color=P_DEEP_DARK).move_to(box))
#endregion


#region Bars and months
def _end_bar(x, ground, value, parts, *, width=0.8, unit=STAGE_U):
    """📊 Endenergie column that rises with ``value`` — one coloured segment per ``(lo, hi, colour)`` span of kWh/(m²·a)."""

    def build():
        v = value.get_value()
        group = VGroup()
        for lo, hi, colour in parts:
            h = float(np.clip(v - lo, 0.0, hi - lo)) * unit
            if h > 0.004:
                group.add(Rectangle(width=width, height=h, color=colour, fill_color=colour,
                                    fill_opacity=0.82, stroke_width=1.2).move_to(
                    np.array([x, ground + lo * unit + h / 2, 0.0])))
        return group

    return always_redraw(build)


def _month_bars(left, base_y, months, clean, *, width, height, color):
    """📅 One bar per recorded month — they rise one after another with ``months`` and settle onto the seasonal curve with ``clean``."""

    def build():
        count, mix = months.get_value(), clean.get_value()
        step = width / MONTHS
        tint = interpolate_color(ManimColor(color), ManimColor(BEDARF_CYAN), mix)
        bars = VGroup()
        for i in range(MONTHS):
            grow = float(np.clip(count - i, 0.0, 1.0))
            if grow <= 0.0:
                break
            h = max(0.012, height * grow * ((1.0 - mix) * _RAW[i] + mix * _SEASON[i]))
            bars.add(Rectangle(width=step * 0.72, height=h, stroke_width=0, fill_color=tint,
                               fill_opacity=0.88).move_to(np.array([left + step * (i + 0.5), base_y + h / 2, 0.0])))
        return bars

    return always_redraw(build)
#endregion


#region Scenery
def _stand(hs, x, cast="shared-person-winter", storey=0, motion=True):
    """🧍 Thermal occupant at true scale — 1.75 m in a 2.5 m storey, feet on the floor line at ``x``.

    Storey 0 uses the ground-floor line; upper storeys use the top of ``level_1``. After placing, the
    cast is snapped so its visual bottom sits on that floor — a sleeping-person bed whose origin is
    not the mattress underside would otherwise float.
    """
    storey_h = hs["w_height"] / 2
    floor_y = float(hs["bottom_left"][1]) if storey <= 0 else float(hs["level_1"].get_top()[1])
    unit = room_metre(storey_h)
    figure = (staffage_motion if motion else staffage)(cast, unit=unit, anchor=np.array([x, floor_y, 0.0]))
    figure.shift(UP * (floor_y - float(figure.get_bottom()[1])))
    return figure


def _heater(hs, x):
    """🔆 Thermal panel radiator at the house scale."""
    return staffage("shared-radiator-front-winter", unit=room_metre(hs["w_height"] / 2),
                    anchor=np.array([x, hs["bottom_left"][1], 0.0]))


def _lamp(top, height: float):
    """💡 Thermal pendant lamp hanging from ``top`` and ``height`` long, with its bulb point for the heat ripples."""
    cast = "shared-lamp-winter"
    group = staffage(cast, unit=height / staffage_height(cast))
    group.shift(top - group.get_top())
    return {"group": group, "bulb": Point(group.get_bottom() + UP * 0.2 * height)}


def _envelope(hs, color=P_PRIMARY):
    """🧱 Heavy outline hugging the real house section — see ``envelope_points`` in the visuals module."""
    return VMobject(color=color, stroke_width=5, stroke_opacity=0.85).set_points_as_corners(_manim_module.envelope_points(hs, 0.03))


def _heat(centers, rt, r_max=0.28):
    """♨️ Heat ripples rising from ``centers`` for ``rt`` seconds."""
    return [ripples(list(centers), r_max=r_max, cycles=rt / 1.4, color=P_RED)]
#endregion

#endregion


#region Beat 1 – Bedarf oder Verbrauch

class Beat1_BedarfVsVerbrauch(Scene):
    NARRATION = [
        ("intro",
         "Everything we calculated ends up on one sheet of paper that buyers and tenants actually get to see.",
         "Alles, was wir berechnet haben, landet auf einem Blatt Papier, das Käufer und Mieter wirklich zu sehen bekommen."),
        ("bedarf_berechnung",
         "The demand certificate is exactly this series: a standardised calculation of the final energy $Q_{E}$.",
         "Der Bedarfsausweis ist genau diese Serie: eine standardisierte Berechnung der Endenergie $Q_{E}$."),
        ("bedarf_rand",
         "It rests on fixed boundary conditions.",
         "Sie beruht auf festgelegten Randbedingungen."),
        ("bedarf_norm",
         r"A set room temperature of $20\,\mathrm{°C}$ and a standard use, whatever the real residents do.",
         r"Eine feste Raumtemperatur von $20\,\mathrm{°C}$ und eine Norm-Nutzung — unabhängig vom Verhalten der echten Bewohner."),
        ("verbrauch_daten",
         "The consumption certificate instead uses recorded final-energy consumption: what the meters and bills show.",
         "Der Verbrauchsausweis nutzt stattdessen den erfassten Endenergieverbrauch: was Zähler und Rechnungen zeigen."),
        ("verbrauch_monate",
         r"At least $36$ months of it are required (§ 82).",
         r"Es werden mindestens $36$ Monate benötigt (§ 82)."),
        ("verbrauch_witterung",
         "These values are corrected for the weather.",
         "Diese Werte werden witterungsbereinigt."),
        ("unterschied_bedarf",
         "So the demand certificate describes the building under those fixed conditions: its calculated final-energy demand.",
         "Der Bedarfsausweis beschreibt also das Gebäude unter festen Randbedingungen: seinen berechneten Endenergiebedarf."),
        ("unterschied_verbrauch",
         "The consumption certificate describes the building and its actual use together: the measured final-energy consumption.",
         "Der Verbrauchsausweis beschreibt Gebäude und tatsächliche Nutzung zusammen: den gemessenen Endenergieverbrauch."),
        ("wann_neubau",
         "New buildings always need the calculated certificate (§ 80).",
         "Für Neubauten ist der berechnete Ausweis Pflicht (§ 80)."),
        ("wann_bestand",
         "For existing buildings there is usually a choice, with exceptions.",
         "Im Bestand besteht meist die Wahl — mit Ausnahmen."),
    ]

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Demand or consumption", "Bedarf oder Verbrauch"))
        din = _din_ref(_references.cite(("gmodg", "p79-82")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        def clear():
            return [FadeOut(m) for m in list(self.mobjects) if m not in (subtitle, din, caption)]

        sheet = _certificate([0.0, -0.05], P_WHITE, tr("Energy certificate", "Energieausweis"), width=3.2, height=3.4)
        self.play(Create(sheet[0]), FadeIn(sheet[1]), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6)

        sx = -3.6
        left_c = np.array([sx, -0.05, 0.0])
        bedarf_sheet = _certificate(left_c, BEDARF_CYAN, tr("Demand-based certificate", "Bedarfsausweis"), width=3.2, height=3.4)
        row_x = sx - 1.3
        input_rows = VGroup(*[
            body_text(name, font_size=LABEL_FONT_SIZE - 1, color=BEDARF_CYAN).move_to(
                np.array([row_x, y + 0.22, 0.0])).align_to(np.array([row_x, y, 0.0]), LEFT)
            for name, y in zip((tr("Geometry", "Geometrie"), tr("U-values", "U-Werte"), tr("System", "Anlage")), _rule_ys(left_c, 3.4, 3))
        ])
        computed = body_text(tr("calculated", "berechnet"), font_size=LABEL_FONT_SIZE - 1, color=BEDARF_CYAN).move_to(
            np.array([sx, -1.58, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bedarf_berechnung"))
        self.play(stage.transition("demand.certificate.kinds.sheet-to-demand-sheet", source=sheet, target=bedarf_sheet), run_time=1.4)
        for row in input_rows:
            self.play(FadeIn(row, shift=RIGHT * 0.15), run_time=1.2)
        self.play(FadeIn(computed), run_time=1.0)
        hold_for(self, self.NARRATION, "bedarf_berechnung")

        hx, hy = 3.6, -0.45
        house = detail_house_windows(house_section(np.array([hx, hy, 0.0]), scale=0.8))
        floor_y, level_y = house["bottom_left"][1], house["level_1"].get_center()[1]
        norm_label = body_text(tr("Standard boundary conditions", "Norm-Randbedingungen"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(
            np.array([hx, 1.78, 0.0]))
        norm_person = _stand(house, hx - 0.55)
        norm_lamp = _lamp(np.array([hx - 0.05, level_y, 0.0]), 0.3)
        th_h = 0.32
        norm_therm = thermometer_glyph(np.array([hx + 0.55, floor_y + 0.05, 0.0]), height=th_h,
                                       color=P_CYAN, level=0.5)
        norm_temp = math_label(r"20\,\mathrm{°C}", at=np.array([hx + 0.72, floor_y + 0.05 + 0.55 * th_h, 0.0]),
                               size=LABEL_FONT_SIZE - 2, color=P_CYAN, edge="left")
        norm_radiator = _heater(house, hx - 1.08)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bedarf_rand"))
        self.play(Create(house["group"]), run_time=1.5)
        self.play(FadeIn(norm_label), run_time=1.2)
        hold_for(self, self.NARRATION, "bedarf_rand")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bedarf_norm"))
        self.play(FadeIn(norm_therm["group"]), FadeIn(norm_therm["column"]), FadeIn(norm_temp),
                  FadeIn(norm_radiator), *_heat([norm_radiator.get_top() + UP * 0.02], 1.4), run_time=1.4)
        self.play(FadeIn(norm_person), FadeIn(norm_lamp["group"]),
                  *_heat([norm_person.get_top() + UP * 0.05, norm_radiator.get_top() + UP * 0.02], 1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "bedarf_norm",
                 during=lambda rt: _heat([norm_person.get_top() + UP * 0.05, norm_radiator.get_top() + UP * 0.02], rt))

        orange_sheet = _certificate([0.0, -0.05], VERBRAUCH_ORANGE, tr("Consumption-based certificate", "Verbrauchsausweis"), width=8.0, height=3.4,
                                    rules=0)
        base_y = -1.35
        months, clean = ValueTracker(0.0), ValueTracker(0.0)
        bars = _month_bars(-3.4, base_y, months, clean, width=6.8, height=2.0, color=VERBRAUCH_ORANGE)
        bars_floor = Line(np.array([-3.4, base_y, 0.0]), np.array([3.4, base_y, 0.0]), color=P_WHITE, stroke_width=1.4)
        month_read = math_readout(lambda: rf"{label_number(months.get_value())}\;\text{{{tr('months', 'Monate')}}}",
                                  np.array([-3.4, 0.98, 0.0]), size=LABEL_FONT_SIZE, color=VERBRAUCH_ORANGE,
                                  edge="left")
        corrected = body_text(tr("weather-corrected", "witterungsbereinigt"), font_size=LABEL_FONT_SIZE, color=BEDARF_CYAN).move_to(
            np.array([2.4, 0.98, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verbrauch_daten"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(orange_sheet[0]), FadeIn(orange_sheet[1]), Create(bars_floor), run_time=1.4)
        self.add(month_read, bars)
        self.play(months.animate.set_value(6), run_time=2.0, rate_func=linear)
        hold_for(self, self.NARRATION, "verbrauch_daten")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verbrauch_monate"))
        self.play(months.animate.set_value(MONTHS), run_time=4.0, rate_func=linear)
        hold_for(self, self.NARRATION, "verbrauch_monate")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verbrauch_witterung"))
        self.play(clean.animate.set_value(1.0), FadeIn(corrected), run_time=2.0)
        hold_for(self, self.NARRATION, "verbrauch_witterung")

        hx2 = 0.0
        house2 = detail_house_windows(house_section(np.array([hx2, -0.3, 0.0]), scale=0.8))
        envelope = _envelope(house2)
        walker = _stand(house2, hx2 - 0.65, "shared-person-winter")
        sleeper = _stand(house2, hx2 + 0.55, "demand-certificate-sleeper", storey=1)
        real_lamp = _lamp(np.array([hx2 + 0.5, house2["level_1"].get_center()[1], 0.0]), 0.3)
        row_a, box_a, items_a = math_panel([
            ("bed", tr(r"\text{Final-energy demand}", r"\text{Endenergiebedarf}"), BEDARF_CYAN), (None, "=", P_WHITE),
            ("geb", tr(r"\text{Building}\;|_{\,\text{standard}}", r"\text{Gebäude}\;|_{\,\text{Norm}}"), P_PRIMARY),
        ], size=BODY_FONT_SIZE + 2)
        row_b, box_b, items_b = math_panel([
            ("ver", tr(r"\text{Final-energy consumption}", r"\text{Endenergieverbrauch}"), VERBRAUCH_ORANGE), (None, "=", P_WHITE),
            ("geb2", tr(r"\text{Building}", r"\text{Gebäude}"), P_PRIMARY), (None, "+", P_WHITE),
            ("use", tr(r"\text{Usage}", r"\text{Nutzung}"), VERBRAUCH_ORANGE),
        ], size=BODY_FONT_SIZE + 2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unterschied_bedarf"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(house2["group"]), run_time=1.4)
        self.play(Create(envelope), Create(box_a), FadeIn(row_a), *_heat([house2["center"] + UP * 0.1], 1.4),
                  run_time=1.4)
        hold_for(self, self.NARRATION, "unterschied_bedarf", during=lambda rt: _heat([house2["center"] + UP * 0.1], rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unterschied_verbrauch"))
        self.play(FadeOut(row_a), FadeOut(box_a), Create(box_b), FadeIn(row_b), run_time=1.2)
        self.play(FadeIn(walker), FadeIn(sleeper), *_heat([walker.get_top(), sleeper.get_top()], 1.2), run_time=1.2)
        use_ring = highlight_param(items_b, "use", color=VERBRAUCH_ORANGE)
        self.play(FadeIn(real_lamp["group"]), Create(use_ring), Indicate(walker, color=VERBRAUCH_ORANGE),
                  Indicate(sleeper, color=VERBRAUCH_ORANGE),
                  *_heat([walker.get_top(), sleeper.get_top()], 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "unterschied_verbrauch",
                 during=lambda rt: _heat([walker.get_top(), sleeper.get_top()], rt))

        cyan_sheet = _certificate([0.0, 0.2], BEDARF_CYAN, tr("Demand-based certificate", "Bedarfsausweis"), width=2.6, height=2.8)
        cyan_left = _certificate([-2.6, 0.2], BEDARF_CYAN, tr("Demand-based certificate", "Bedarfsausweis"), width=2.6, height=2.8)
        orange_right = _certificate([2.6, 0.2], VERBRAUCH_ORANGE, tr("Consumption-based certificate", "Verbrauchsausweis"), width=2.6, height=2.8)
        oder = body_text(tr("or", "oder"), font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(np.array([0.0, 0.2, 0.0]))
        row_c, box_c, items_c = math_panel([
            ("neu", tr(r"\text{New build}", r"\text{Neubau}"), P_PRIMARY), (None, r"\Rightarrow", P_WHITE),
            ("bed", tr(r"\text{Demand certificate}", r"\text{Bedarfsausweis}"), BEDARF_CYAN),
        ], size=BODY_FONT_SIZE + 2)
        row_d, box_d, items_d = math_panel([
            ("alt", tr(r"\text{Existing}", r"\text{Bestand}"), P_PRIMARY), (None, r"\Rightarrow", P_WHITE),
            ("bed2", tr(r"\text{Demand}", r"\text{Bedarf}"), BEDARF_CYAN), (None, tr(r"\text{or}", r"\text{oder}"), P_WHITE),
            ("ver", tr(r"\text{Consumption}", r"\text{Verbrauch}"), VERBRAUCH_ORANGE),
        ], size=BODY_FONT_SIZE + 2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wann_neubau"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(cyan_sheet[0]), FadeIn(cyan_sheet[1]), run_time=1.4)
        self.play(Create(box_c), FadeIn(row_c), Indicate(cyan_sheet, color=BEDARF_CYAN, scale_factor=1.04),
                  run_time=1.4)
        hold_for(self, self.NARRATION, "wann_neubau")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wann_bestand"))
        self.play(stage.transition("demand.certificate.when.demand-sheet-to-left", source=cyan_sheet, target=cyan_left), FadeOut(row_c), FadeOut(box_c), run_time=1.4)
        self.play(Create(orange_right[0]), FadeIn(orange_right[1]), FadeIn(oder), Create(box_d), FadeIn(row_d),
                  run_time=1.6)
        hold_for(self, self.NARRATION, "wann_bestand")

        self.play(*[FadeOut(m) for m in list(self.mobjects) if m not in (subtitle, din)], run_time=0.6)
        self.wait(0.4)

#endregion


#region Beat 2 – Die Skala lesen

class Beat2_DieSkala(Scene):
    NARRATION = [
        ("skala",
         "For residential buildings, the result is printed on one colour band, from A plus down to H.",
         "Bei Wohngebäuden wird das Ergebnis auf einem Farbband ausgewiesen — von A-plus bis H."),
        ("skala_end",
         r"The band measures final energy $Q_{E}$: what the meter records, not the useful heat in the room.",
         r"Das Band misst die Endenergie $Q_{E}$: was der Zähler erfasst, nicht die Nutzenergie im Raum."),
        ("skala_beide",
         "Both certificate types print on that same band.",
         "Beide Ausweistypen nutzen dasselbe Farbband."),
        ("werte",
         "Two numbers stand beside it: final energy and primary energy.",
         "Daneben stehen zwei Zahlen: Endenergie und Primärenergie."),
        ("werte_klasse",
         "But for residential buildings the class follows final energy only (§ 86).",
         "Die Effizienzklasse richtet sich bei Wohngebäuden aber nur nach der Endenergie (§ 86)."),
        ("gas",
         r"Our gas-heated design needs $140\,\mathrm{kWh/(m^2\,a)}$ of final energy: gas at the meter.",
         r"Unser gasbeheizter Entwurf braucht $140\,\mathrm{kWh/(m^2\,a)}$ Endenergie: Erdgas am Zähler."),
        ("gas_nutz",
         r"Of that, $100\,\mathrm{kWh/(m^2\,a)}$ arrive as useful energy $Q_{h}$ in the room; the other $40\,\mathrm{kWh/(m^2\,a)}$ are plant losses.",
         r"Davon kommen $100\,\mathrm{kWh/(m^2\,a)}$ als Nutzenergie $Q_{h}$ im Raum an; die übrigen $40\,\mathrm{kWh/(m^2\,a)}$ sind Anlagenverluste."),
        ("gas_klasse",
         "That lands in class E.",
         "Das ergibt Klasse E."),
        ("wp",
         r"The identical building with a heat pump needs only $31\,\mathrm{kWh/(m^2\,a)}$ of electricity, which is final energy.",
         r"Dasselbe Gebäude mit Wärmepumpe braucht nur $31\,\mathrm{kWh/(m^2\,a)}$ Strom, das ist die Endenergie."),
        ("wp_klasse",
         "That moves it up to class A.",
         "Damit rückt es auf Klasse A."),
        ("wp_umwelt",
         r"Electricity is not the delivered heat: net of plant losses, ambient heat adds $69\,\mathrm{kWh/(m^2\,a)}$ past the meter.",
         r"Strom ist nicht die gelieferte Wärme: Netto liefert die Umweltwärme $69\,\mathrm{kWh/(m^2\,a)}$ am Zähler vorbei."),
        ("lesen",
         r"Same walls, same windows, same useful energy $Q_{h}$.",
         r"Gleiche Wände, gleiche Fenster, gleiche Nutzenergie $Q_{h}$."),
        ("lesen_anlage",
         r"The plant moves the letter too, not the envelope alone: final energy is $Q_{E}=Q_{h}\cdot e_{E}$, with the dimensionless factor $e_{E}$.",
         r"Den Buchstaben bestimmt die Anlage mit, nicht die Hülle allein: Die Endenergie ist $Q_{E}=Q_{h}\cdot e_{E}$ mit dem einheitenlosen Faktor $e_{E}$."),
        ("lesen_wp",
         r"For the heat pump $e_{E}$ is only $0.31$, so the letter becomes A.",
         r"Bei der Wärmepumpe ist $e_{E}$ nur $0{,}31$, der Buchstabe wird also A."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Reading the scale", "Die Skala lesen"))
        din = _din_ref(_references.cite(("gmodg", "p86")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "skala"))
        self.play(FadeIn(caption), run_time=0.3)

        band_y = -1.1
        strip = _class_strip([0.0, band_y, 0.0], width=11.0, height=0.42)
        band_top, band_bottom = band_y + 0.21, band_y - 0.21
        bounds = VGroup(*[
            math_label(str(bound), at=np.array([strip["center"][0] - strip["width"] / 2 + strip["seg_w"] * (i + 1),
                                                band_bottom - 0.3, 0.0]),
                       size=LABEL_FONT_SIZE - 4, color=P_WHITE, edge="center").set_opacity(0.6)
            for i, (_l, bound, _c) in enumerate(CLASSES[:-1])
        ])
        unit_label = math_label(rf"Q_{{E}}\;\text{{in}}\;{UNIT}", at=np.array([0.0, band_bottom - 0.68, 0.0]),
                                size=LABEL_FONT_SIZE - 2, color=END_TXT, edge="center")
        end_title = body_text(tr("Final energy at the meter", "Endenergie am Zähler"), font_size=LABEL_FONT_SIZE, color=END_TXT).move_to(
            np.array([0.0, band_top + 0.45, 0.0]))
        schematic_note = note_line(tr("Class widths schematic, not to scale", "Klassenbreiten schematisch, nicht maßstäblich"), color=P_PRIMARY)

        def clear(*keep):
            return [FadeOut(m) for m in list(self.mobjects)
                    if m not in (subtitle, din, caption, *strip["bands"], *keep)]

        sheet_l = _certificate([-2.6, 0.75], BEDARF_CYAN, tr("Demand", "Bedarf"), width=2.2, height=1.3, rules=2)
        sheet_r = _certificate([2.6, 0.75], VERBRAUCH_ORANGE, tr("Consumption", "Verbrauch"), width=2.2, height=1.3, rules=2)
        feed_l = Arrow(np.array([-2.6, 0.06, 0.0]), np.array([-0.3, band_top + 0.04, 0.0]), buff=0.05,
                       color=BEDARF_CYAN, stroke_width=3, max_tip_length_to_length_ratio=0.12)
        feed_r = Arrow(np.array([2.6, 0.06, 0.0]), np.array([0.3, band_top + 0.04, 0.0]), buff=0.05,
                       color=VERBRAUCH_ORANGE, stroke_width=3, max_tip_length_to_length_ratio=0.12)

        self.play(
            LaggedStart(*[FadeIn(b, shift=UP * 0.1) for b in strip["bands"]], lag_ratio=0.12), run_time=2.2)
        self.play(FadeIn(bounds), FadeIn(unit_label), FadeIn(schematic_note), run_time=1.2)
        hold_for(self, self.NARRATION, "skala", used=BEAT_SUBTITLE_FADE + 0.3 + 2.2 + 1.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "skala_end"))
        self.play(FadeIn(end_title), Indicate(unit_label, color=END_RED), run_time=1.4)
        hold_for(self, self.NARRATION, "skala_end")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "skala_beide"))
        self.play(FadeOut(end_title), Create(sheet_l[0]), FadeIn(sheet_l[1]), Create(sheet_r[0]), FadeIn(sheet_r[1]), run_time=1.4)
        self.play(GrowArrow(feed_l), GrowArrow(feed_r), run_time=1.4)
        hold_for(self, self.NARRATION, "skala_beide")

        chip_end = chip(tr("Final energy", "Endenergie"), END_RED).move_to(np.array([-2.0, 0.7, 0.0]))
        chip_prim = chip(tr("Primary energy", "Primärenergie"), PRIM_VIOLET).move_to(np.array([2.0, 0.7, 0.0]))
        arrow_end = Arrow(chip_end.get_bottom(), np.array([-2.0, band_top + 0.04, 0.0]), buff=0.06,
                          color=END_RED, stroke_width=3, max_tip_length_to_length_ratio=0.12)
        arrow_prim = Arrow(chip_prim.get_bottom(), np.array([2.0, band_top + 0.04, 0.0]), buff=0.06,
                           color=PRIM_VIOLET, stroke_width=3, max_tip_length_to_length_ratio=0.12)
        arrow_prim.set_stroke(opacity=0.55)
        blocked = cross_mark(PRIM_VIOLET, 0.15).move_to(np.array([2.0, -0.2, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "werte"))
        self.play(*clear(bounds, unit_label), run_time=0.7)
        self.play(FadeIn(chip_end), run_time=1.4)
        self.play(FadeIn(chip_prim), run_time=1.4)
        hold_for(self, self.NARRATION, "werte")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "werte_klasse"))
        self.play(GrowArrow(arrow_end), Indicate(chip_end, color=END_RED), run_time=1.4)
        self.play(GrowArrow(arrow_prim), FadeIn(blocked), run_time=1.4)
        hold_for(self, self.NARRATION, "werte_klasse")

        ground = 0.3
        gx, wx = 1.02, -4.23
        v_gas = ValueTracker(0.0)
        gas_bar = _end_bar(gx, ground, v_gas, [(0, Q_NUTZ, BEDARF_CYAN), (Q_NUTZ, GAS_END, END_RED)])
        gas_ptr = _pointer(strip, v_gas, P_ORANGE)
        gas_read = math_readout(
            lambda: rf"Q_{{E}}={label_number(v_gas.get_value())}\;{UNIT}",
            np.array([gx, ground + GAS_END * STAGE_U + 0.3, 0.0]),
            size=LABEL_FONT_SIZE - 2, color=P_ORANGE, edge="center",
        )
        gas_name = body_text(tr("Gas boiler", "Gaskessel"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            np.array([gx, ground - 0.25, 0.0]))
        qh_y = ground + Q_NUTZ * STAGE_U
        nutz_name = tr(r"\text{Useful energy}", r"\text{Nutzenergie}")
        loss_name = tr(r"\text{System losses}", r"\text{Anlagenverluste}")
        nutz_label = math_label(rf"{nutz_name}\;Q_{{h}}={Q_NUTZ}\;{UNIT}",
                                at=np.array([gx + 0.55, ground + 0.5 * Q_NUTZ * STAGE_U, 0.0]),
                                size=LABEL_FONT_SIZE - 3, color=BEDARF_CYAN, edge="left")
        loss_label = math_label(rf"{loss_name}\;{GAS_END - Q_NUTZ}\;{UNIT}",
                                size=LABEL_FONT_SIZE - 3, color=END_TXT)
        loss_label.move_to(np.array([gx + 0.55, ground + 1.2 * Q_NUTZ * STAGE_U, 0.0])).align_to(
            np.array([gx + 0.55, 0.0, 0.0]), LEFT)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gas"))
        self.play(*clear(), run_time=0.7)
        self.play(FadeIn(gas_name), run_time=1.0)
        self.add(gas_bar, gas_read, gas_ptr)
        self.play(v_gas.animate.set_value(GAS_END), run_time=3.0, rate_func=smooth)
        hold_for(self, self.NARRATION, "gas")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gas_nutz"))
        self.play(FadeIn(nutz_label, shift=LEFT * 0.1), run_time=1.4)
        self.play(FadeIn(loss_label, shift=LEFT * 0.1), run_time=1.4)
        hold_for(self, self.NARRATION, "gas_nutz")

        gas_ring = SurroundingRectangle(strip["bands"][_class_index(GAS_END)], color=P_ORANGE, buff=0.0,
                                        stroke_width=4)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gas_klasse"))
        self.play(Create(gas_ring), Indicate(gas_ptr, color=P_ORANGE), run_time=1.4)
        hold_for(self, self.NARRATION, "gas_klasse")

        v_wp = ValueTracker(0.0)
        wp_bar = _end_bar(wx, ground, v_wp, [(0, WP_END, END_RED)])
        wp_ptr = _pointer(strip, v_wp, AMBIENT_GREEN)
        wp_read = math_readout(
            lambda: rf"Q_{{E}}={label_number(v_wp.get_value())}\;{UNIT}",
            np.array([wx, ground + Q_NUTZ * STAGE_U + 0.3, 0.0]),
            size=LABEL_FONT_SIZE - 2, color=AMBIENT_GREEN, edge="center",
        )
        wp_name = body_text(tr("Heat pump (electricity)", "Wärmepumpe (Strom)"), font_size=LABEL_FONT_SIZE, color=AMBIENT_GREEN).move_to(
            np.array([wx, ground - 0.25, 0.0]))
        ambient = Rectangle(width=0.8, height=(Q_NUTZ - WP_END) * STAGE_U, color=AMBIENT_GREEN, stroke_width=1.2,
                            fill_color=AMBIENT_GREEN, fill_opacity=0.16).move_to(
            np.array([wx, ground + (WP_END + Q_NUTZ) / 2 * STAGE_U, 0.0]))
        ambient_name = tr(r"\text{Ambient heat, net}", r"\text{Umweltwärme, netto}")
        ambient_label = math_label(rf"{ambient_name}\;{Q_NUTZ - WP_END}\;{UNIT}",
                                   size=LABEL_FONT_SIZE - 3, color=AMBIENT_GREEN)
        ambient_label.move_to(np.array([wx + 0.55, ground + 0.65 * Q_NUTZ * STAGE_U, 0.0])).align_to(
            np.array([wx + 0.55, 0.0, 0.0]), LEFT)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wp"))
        gas_bar.clear_updaters()
        self.play(*clear(gas_bar, gas_name), gas_bar.animate.set_opacity(0.3), gas_name.animate.set_opacity(0.4),
                  FadeIn(wp_name), run_time=1.2)
        self.add(wp_bar, wp_read, wp_ptr)
        self.play(v_wp.animate.set_value(WP_END), run_time=2.4, rate_func=smooth)
        hold_for(self, self.NARRATION, "wp")

        wp_ring = SurroundingRectangle(strip["bands"][_class_index(WP_END)], color=AMBIENT_GREEN, buff=0.0,
                                       stroke_width=4)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wp_klasse"))
        self.play(Create(wp_ring), Indicate(wp_ptr, color=AMBIENT_GREEN), run_time=1.4)
        hold_for(self, self.NARRATION, "wp_klasse")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wp_umwelt"))
        self.play(FadeIn(ambient), run_time=1.4)
        self.play(FadeIn(ambient_label), run_time=1.2)
        hold_for(self, self.NARRATION, "wp_umwelt")

        house = detail_house_windows(house_section(np.array([-1.6, ground + 0.624, 0.0]), scale=0.52))
        warm = [house["center"] + UP * 0.1]
        qh_left = DashedLine(np.array([wx + 0.4, qh_y, 0.0]), np.array([house["bottom_left"][0] - 0.01, qh_y, 0.0]),
                             color=BEDARF_CYAN, stroke_width=2.2, dash_length=0.1)
        qh_right = DashedLine(np.array([house["bottom_right"][0] + 0.01, qh_y, 0.0]),
                              np.array([gx - 0.4, qh_y, 0.0]), color=BEDARF_CYAN, stroke_width=2.2, dash_length=0.1)
        qh_label = math_label(rf"{nutz_name}\;Q_{{h}}={Q_NUTZ}\;{UNIT}", at=np.array([-1.6, qh_y + 1.15, 0.0]),
                              size=LABEL_FONT_SIZE - 2, color=BEDARF_CYAN, edge="center")
        envelope = _envelope(house)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lesen"))
        wp_bar.clear_updaters()
        self.play(*clear(gas_bar, gas_name, wp_bar, wp_name, ambient), gas_bar.animate.set_opacity(0.82),
                  gas_name.animate.set_opacity(1.0), run_time=0.8)
        self.play(Create(house["group"]), run_time=1.6)
        self.play(Create(envelope), Create(qh_left), Create(qh_right), FadeIn(qh_label),
                  *_heat(warm, 1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "lesen", during=lambda rt: _heat(warm, rt))

        ep_gas, ep_wp = label_number(GAS_END / Q_NUTZ, 2), label_number(WP_END / Q_NUTZ, 2)
        row, box, items = math_panel([
            ("qe", r"Q_{E}=Q_{h}\cdot e_{E}", END_TXT), (None, "=", P_WHITE),
            ("gas", rf"{Q_NUTZ}\,{UNIT_FRAC}\cdot {ep_gas}={GAS_END}\,{UNIT_FRAC}\to\mathrm{{{_class_letter(GAS_END)}}}", P_ORANGE),
        ], size=BODY_FONT_SIZE)
        row_w, box_w, items_w = math_panel([
            ("qe", r"Q_{E}=Q_{h}\cdot e_{E}", END_TXT), (None, "=", P_WHITE),
            ("wp", rf"{Q_NUTZ}\,{UNIT_FRAC}\cdot {ep_wp}={WP_END}\,{UNIT_FRAC}\to\mathrm{{{_class_letter(WP_END)}}}", AMBIENT_GREEN),
        ], size=BODY_FONT_SIZE)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lesen_anlage"))
        self.play(Create(box), FadeIn(row), *_heat(warm, 1.2), run_time=1.2)
        ring_qe = highlight_param(items, "qe", color=END_TXT)
        ring_gas = highlight_param(items, "gas", color=P_ORANGE)
        self.play(Create(ring_qe), Indicate(qh_left, color=BEDARF_CYAN),
                  Indicate(qh_right, color=BEDARF_CYAN), *_heat(warm, 1.2), run_time=1.2)
        self.play(Create(ring_gas), Indicate(gas_bar, color=P_ORANGE),
                  *_heat(warm, 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "lesen_anlage", during=lambda rt: _heat(warm, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lesen_wp"))
        self.play(FadeOut(row), FadeOut(box), FadeOut(ring_qe), FadeOut(ring_gas), *_heat(warm, 0.6), run_time=0.6)
        self.play(Create(box_w), FadeIn(row_w), *_heat(warm, 1.2), run_time=1.2)
        self.play(Create(highlight_param(items_w, "wp", color=AMBIENT_GREEN)), Indicate(wp_bar, color=AMBIENT_GREEN),
                  *_heat(warm, 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "lesen_wp", during=lambda rt: _heat(warm, rt))

        self.play(*[FadeOut(m) for m in list(self.mobjects) if m not in (subtitle, din)], run_time=0.6)
        self.wait(0.4)

#endregion


#region Beat 3 – Was der Ausweis auslöst

class Beat3_PflichtangabenUndFolgen(Scene):
    NARRATION = [
        ("intro",
         "The certificate is not a formality.",
         "Der Ausweis ist keine Formalie."),
        ("anzeige",
         "Once one exists, its key entries have to appear in commercial property ads.",
         "Liegt einer vor, gehören seine Kernangaben in kommerzielle Immobilienanzeigen."),
        ("art_wert",
         r"These are the type of certificate and the final-energy demand or consumption $Q_{E}$.",
         r"Das sind die Ausweisart und der Endenergiebedarf bzw. -verbrauch $Q_{E}$."),
        ("traeger",
         "Then the main energy carrier.",
         "Dazu kommt der wesentliche Energieträger."),
        ("baujahr",
         "And for residential buildings the year of construction.",
         "Und bei Wohngebäuden das Baujahr."),
        ("klasse",
         "For residential buildings the efficiency class is required as well.",
         "Bei Wohngebäuden zusätzlich die Effizienzklasse."),
        ("buchstabe",
         r"That single letter, derived from $Q_{E}$ alone, travels furthest.",
         r"Dieser eine Buchstabe, allein aus $Q_{E}$ abgeleitet, wirkt am weitesten."),
        ("vergleich",
         "It lets buyers and tenants roughly compare buildings.",
         "Er lässt Käufer und Mieter Gebäude überschlägig vergleichen."),
        ("grenzen",
         "For exact costs or renovation effort it is not enough on its own.",
         "Für genaue Kosten oder Sanierungsaufwand reicht er allein nicht."),
        ("empfehlung",
         "For existing buildings it also contains modernisation recommendations.",
         "Bei Bestandsgebäuden enthält er zudem Modernisierungsempfehlungen."),
        ("keine",
         "Or the statement that none are reasonably possible.",
         "Oder den Hinweis, dass keine sinnvoll möglich sind."),
    ]

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("What the certificate triggers", "Was der Ausweis auslöst"))
        din = _din_ref(_references.cite(("gmodg", "p84-87")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        def clear(*keep):
            return [FadeOut(m) for m in list(self.mobjects) if m not in (subtitle, din, caption, *keep)]

        class_color = CLASSES[_class_index(GAS_END)][2]
        class_letter = CLASSES[_class_index(GAS_END)][0]

        big_sheet = _certificate([0.0, 0.0], BEDARF_CYAN, tr("Energy certificate", "Energieausweis"), width=3.2, height=3.4)
        self.play(Create(big_sheet[0]), FadeIn(big_sheet[1]), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6)

        card_x, text_x = -4.3, -6.2
        listing = RoundedRectangle(corner_radius=0, width=4.6, height=3.9, color=P_PRIMARY, stroke_width=_theme_module.CHROME_BORDER)
        listing.move_to(np.array([card_x, 0.0, 0.0]))
        listing.set_fill(P_DEEP_DARK, opacity=0.9)
        listing_head = body_text(tr("Mandatory details per § 87", "Pflichtangaben nach § 87"), font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
        listing_head.next_to(listing.get_top(), DOWN, buff=0.22)
        small_sheet = _certificate([2.0, 0.1], BEDARF_CYAN, tr("Energy certificate", "Energieausweis"), width=2.4, height=2.7)
        into_ad = Arrow(np.array([0.7, 0.1, 0.0]), np.array([listing.get_right()[0] + 0.12, 0.1, 0.0]), buff=0.0,
                        color=BEDARF_CYAN, stroke_width=3, max_tip_length_to_length_ratio=0.12)

        keys = (tr("Certificate type", "Ausweisart"), tr("Final-energy demand / consumption", "Endenergiebedarf / -verbrauch"), tr("main energy carrier", "wesentlicher Energieträger"), tr("Year built (residential)", "Baujahr (Wohngebäude)"))
        row_y = (1.1, 0.5, -0.35, -0.95)
        key_texts = VGroup(*[
            body_text(k, font_size=LABEL_FONT_SIZE - 4, color=P_WHITE).set_opacity(0.75).move_to(
                np.array([text_x, y, 0.0])).align_to(np.array([text_x, y, 0.0]), LEFT)
            for k, y in zip(keys, row_y)
        ])
        value_at = [np.array([text_x, y - 0.29, 0.0]) for y in row_y]
        v_type = body_text(tr("Demand-based certificate", "Bedarfsausweis"), font_size=LABEL_FONT_SIZE, color=BEDARF_CYAN)
        v_type.move_to(value_at[0]).align_to(value_at[0], LEFT)
        v_end = ValueTracker(0.0)
        v_end_read = math_readout(lambda: rf"Q_{{E}}={label_number(v_end.get_value())}\;{UNIT}", value_at[1] + DOWN * 0.1,
                                  size=LABEL_FONT_SIZE - 2, color=END_TXT, edge="left")
        v_carrier = body_text(tr("Natural gas", "Erdgas"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        v_carrier.move_to(value_at[2]).align_to(value_at[2], LEFT)
        v_year = body_text("1996", font_size=LABEL_FONT_SIZE, color=P_WHITE)
        v_year.move_to(value_at[3]).align_to(value_at[3], LEFT)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "anzeige"))
        _regroup(self, big_sheet)
        self.play(stage.transition("demand.certificate.mandatory.sheet-to-listing-size",source=big_sheet, target=small_sheet), run_time=1.4)
        self.play(Create(listing), FadeIn(listing_head), GrowArrow(into_ad), run_time=1.4)
        hold_for(self, self.NARRATION, "anzeige")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "art_wert"))
        self.play(FadeIn(key_texts[0]), FadeIn(v_type, shift=RIGHT * 0.1), run_time=1.2)
        self.add(v_end_read)
        self.play(FadeIn(key_texts[1]), v_end.animate.set_value(GAS_END), run_time=2.0, rate_func=smooth)
        hold_for(self, self.NARRATION, "art_wert")
        v_end_read.clear_updaters()
        v_end_static = math_label(rf"Q_{{E}}={label_number(GAS_END)}\;{UNIT}", at=value_at[1] + DOWN * 0.1,
                                  size=LABEL_FONT_SIZE - 2, color=END_TXT, edge="left")
        self.remove(v_end_read)
        self.add(v_end_static)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "traeger"))
        self.play(FadeIn(key_texts[2]), FadeIn(v_carrier, shift=RIGHT * 0.1), run_time=1.4)
        hold_for(self, self.NARRATION, "traeger")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "baujahr"))
        self.play(FadeIn(key_texts[3]), FadeIn(v_year, shift=RIGHT * 0.1), run_time=1.4)
        hold_for(self, self.NARRATION, "baujahr")

        strip = _class_strip([2.2, 0.9, 0.0], width=6.4, height=0.5, font=LABEL_FONT_SIZE - 4)
        v_scale = ValueTracker(0.0)
        scale_ptr = _pointer(strip, v_scale, P_ORANGE)
        tag_y = -1.55
        badge_tag = body_text(tr("Efficiency class", "Effizienzklasse"), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE).set_opacity(0.75)
        badge_tag.move_to(np.array([text_x, tag_y, 0.0])).align_to(np.array([text_x, tag_y, 0.0]), LEFT)
        badge_spot = np.array([text_x + 3.0, tag_y, 0.0])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "klasse"))
        self.play(*clear(listing, listing_head, *key_texts, v_type, v_end_static, v_carrier, v_year), run_time=0.8)
        self.play(LaggedStart(*[FadeIn(b, shift=UP * 0.08) for b in strip["bands"]], lag_ratio=0.1), run_time=1.6)
        self.play(FadeIn(badge_tag), run_time=1.2)
        hold_for(self, self.NARRATION, "klasse")

        cell = strip["bands"][_class_index(GAS_END)]
        badge = _class_badge(class_letter, class_color, badge_spot, size=0.55, font=BODY_FONT_SIZE + 2)
        flight = cell.copy()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "buchstabe"))
        fly = v_end_static.copy()
        self.add(fly, scale_ptr)
        self.play(fly.animate.move_to(np.array([2.2, 0.1, 0.0])), v_scale.animate.set_value(GAS_END),
                  run_time=2.2, rate_func=smooth)
        self.play(FadeOut(fly), Indicate(cell, color=P_WHITE, scale_factor=1.15), run_time=0.8)
        self.add(flight)
        self.play(stage.transition("demand.certificate.mandatory.band-to-class-badge", source=flight, target=badge), run_time=1.6)
        hold_for(self, self.NARRATION, "buchstabe")

        h_wp = detail_house_windows(house_section(np.array([-3.4, 0.3, 0.0]), scale=0.85))
        h_gas = detail_house_windows(house_section(np.array([3.4, 0.3, 0.0]), scale=0.85))
        in_wp, in_gas = furnish_house(h_wp), furnish_house(h_gas)
        ground = float(h_wp["bottom_left"][1])
        unit_guest = room_metre(h_wp["w_height"] / 2)
        buyer = staffage("demand-certificate-buyer", unit=unit_guest, anchor=np.array([-0.8, ground, 0.0]))
        tenant = staffage_motion("shared-person-neutral", unit=unit_guest, anchor=np.array([0.8, ground, 0.0]))
        who = VGroup(
            body_text(tr("Buyer", "Käufer"), font_size=LABEL_FONT_SIZE - 3, color=P_ORANGE).next_to(buyer, UP, buff=0.12),
            body_text(tr("Tenant", "Mieter"), font_size=LABEL_FONT_SIZE - 3, color=P_YELLOW).next_to(tenant, UP, buff=0.12),
        )
        wp_color, wp_letter = CLASSES[_class_index(WP_END)][2], CLASSES[_class_index(WP_END)][0]
        wp_badge = _class_badge(wp_letter, wp_color, np.array([-3.4, ground - 0.45, 0.0]), size=0.55, font=BODY_FONT_SIZE)
        gas_badge = _class_badge(class_letter, class_color, np.array([3.4, ground - 0.45, 0.0]), size=0.55, font=BODY_FONT_SIZE)
        compare = DoubleArrow(np.array([-2.7, ground - 0.45, 0.0]), np.array([2.7, ground - 0.45, 0.0]), buff=0.05, color=P_WHITE,
                              stroke_width=2.5, max_tip_length_to_length_ratio=0.1)
        warm_both = [h_wp["center"] + UP * 0.1, h_gas["center"] + UP * 0.1]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vergleich"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(h_wp["group"]), Create(h_gas["group"]), FadeIn(in_wp["group"]), FadeIn(in_gas["group"]), run_time=1.6)
        self.play(FadeIn(wp_badge), FadeIn(gas_badge), *_heat(warm_both, 1.2), run_time=1.2)
        self.play(FadeIn(buyer), FadeIn(tenant), FadeIn(who), *_heat(warm_both, 1.2), run_time=1.2)
        self.play(GrowArrow(compare), *_heat(warm_both, 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "vergleich", during=lambda rt: _heat(warm_both, rt))

        doc = _certificate([-3.4, 0.0], BEDARF_CYAN, tr("Energy certificate", "Energieausweis"), width=2.0, height=2.4)
        costs = chip(tr("exact costs", "genaue Kosten"), P_PRIMARY, font_size=LABEL_FONT_SIZE).move_to(np.array([2.6, 0.8, 0.0]))
        renovation = chip(tr("Renovation effort", "Sanierungsaufwand"), P_PRIMARY, font_size=LABEL_FONT_SIZE).move_to(np.array([2.6, -0.8, 0.0]))
        to_costs = Arrow(np.array([-2.3, 0.1, 0.0]), costs.get_left() + LEFT * 0.1, buff=0.05, color=P_WHITE,
                         stroke_width=2.5, max_tip_length_to_length_ratio=0.1)
        to_renovation = Arrow(np.array([-2.3, -0.1, 0.0]), renovation.get_left() + LEFT * 0.1, buff=0.05,
                              color=P_WHITE, stroke_width=2.5, max_tip_length_to_length_ratio=0.1)
        no_costs = cross_mark(P_RED, 0.15).move_to(to_costs.point_from_proportion(0.55))
        no_renovation = cross_mark(P_RED, 0.15).move_to(to_renovation.point_from_proportion(0.55))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "grenzen"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(doc[0]), FadeIn(doc[1]), run_time=1.4)
        self.play(FadeIn(costs), GrowArrow(to_costs), FadeIn(no_costs), run_time=1.4)
        self.play(FadeIn(renovation), GrowArrow(to_renovation), FadeIn(no_renovation), run_time=1.4)
        hold_for(self, self.NARRATION, "grenzen")

        h_old = detail_house_windows(house_section(np.array([-3.9, -0.1, 0.0]), scale=0.85))
        h_new = detail_house_windows(house_section(np.array([3.9, -0.1, 0.0]), scale=0.85))
        in_old, in_new = furnish_house(h_old), furnish_house(h_new)
        old_badge = _class_badge(class_letter, class_color, np.array([-3.9, -1.5, 0.0]), size=0.55, font=BODY_FONT_SIZE)
        new_badge = _class_badge(wp_letter, wp_color, np.array([3.9, -1.5, 0.0]), size=0.55, font=BODY_FONT_SIZE)
        recommend = chip(tr("Modernisation recommendations", "Modernisierungsempfehlungen"), AMBIENT_GREEN, font_size=LABEL_FONT_SIZE - 2)
        recommend.move_to(np.array([0.0, 0.5, 0.0]))
        better = Arrow(np.array([-2.0, -0.1, 0.0]), np.array([2.0, -0.1, 0.0]), buff=0.0,
                       color=AMBIENT_GREEN, stroke_width=3, max_tip_length_to_length_ratio=0.1)
        envelope_old = _envelope(h_old, AMBIENT_GREEN)
        none_chip = chip(tr("no sensible measure possible", "keine sinnvolle Maßnahme möglich"), P_ORANGE, font_size=LABEL_FONT_SIZE - 2)
        none_chip.move_to(np.array([0.0, 0.5, 0.0]))
        no_measure = cross_mark(P_RED, 0.2).move_to(np.array([0.0, -0.1, 0.0]))
        warm_old = [h_old["center"] + UP * 0.1]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "empfehlung"))
        self.play(*clear(), run_time=0.7)
        self.play(Create(h_old["group"]), FadeIn(in_old["group"]), FadeIn(old_badge), *_heat(warm_old, 1.4), run_time=1.4)
        self.play(Create(envelope_old), FadeIn(recommend, shift=UP * 0.1), *_heat(warm_old, 1.4), run_time=1.4)
        self.play(GrowArrow(better), Create(h_new["group"]), FadeIn(in_new["group"]), FadeIn(new_badge), *_heat(warm_old, 1.4), run_time=1.6)
        hold_for(self, self.NARRATION, "empfehlung", during=lambda rt: _heat(warm_old, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "keine"))
        self.play(FadeOut(h_new["group"]), FadeOut(in_new["group"]), FadeOut(new_badge), FadeOut(better),
                  stage.transition("demand.certificate.mandatory.recommendation-to-none", source=recommend, target=none_chip), *_heat(warm_old, 1.4), run_time=1.4)
        self.play(FadeIn(no_measure), *_heat(warm_old, 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "keine", during=lambda rt: _heat(warm_old, rt))

        self.play(*[FadeOut(m) for m in list(self.mobjects) if m not in (subtitle, din)], run_time=0.6)
        self.wait(0.4)

#endregion
