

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
body_text = _manim_module.body_text
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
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
fit_band = _manim_module.fit_band
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
chip = _manim_module.chip
cross_mark = _manim_module.cross_mark
dim_chip = _manim_module.dim_chip
math_label = _manim_module.math_label
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
unit_text = _manim_module.unit_text
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
raffstore_glyph = _manim_module.raffstore_glyph
sun_glyph = _manim_module.sun_glyph
ripples = _manim_module.ripples
flow_animation = _manim_module.flow_animation
droplets = _manim_module.droplets

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Sommerstrategie"

AIR = semio_color("secondary")

# ⏩ The sorption wheel clip runs in real time at 12 revolutions per hour (5 minutes per turn): the scene plays it 30 times faster, one turn in 10 s.
WHEEL_TIMELAPSE = 30.0
# ⏩ The collector clip start-up takes 300 s of sun and pump; the scene plays it 60 times faster, the absorber settles within the regeneration step.
COLLECTOR_RATE = 60.0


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

def _person(house, x):
    """🧍 Handcrafted thermal occupant fanning herself, feet on the ground-floor slab."""
    cast = "shared-person-fanning"
    unit = room_metre(house["w_height"] / 2)
    return staffage_motion(cast, unit=unit, anchor=np.array([x, house["bottom_left"][1], 0.0]))


def _blinds(house):
    """🪟 External Raffstore in front of each window — shared ``raffstore_glyph`` from the shading scenes."""
    blinds = []
    for win in house["windows"]:
        height = win["lintel"] - win["sill"]
        depth = min(0.20, 0.45 * height)
        raff = raffstore_glyph(win["outer"] - depth * 0.35, win["lintel"] + 0.02, win["sill"] - 0.02, depth=depth)
        blinds.append(raff["group"])
    return VGroup(*blinds)


def _streams(streams, rt: float, *, speed: float = 0.85, waves: int = 3):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt)


def _through(win, *, inward: bool = False):
    """➡️ Particle track through one opening of the section house — from the room out, or reversed from outside in."""
    x, y = win["outer"], win["center"][1]
    pts = [(x + 1.15, y - 0.12), (x + 0.35, y - 0.04), (x - 0.18, y + 0.02), (x - 1.15, y + 0.16)]
    if inward:
        pts = pts[::-1]
    return smooth_path([np.array([px, py, 0.0]) for px, py in pts])


def _park(node, buff=0.28):
    """🅿️ Point just outside a node's left edge — where a travelling token waits without covering the label."""
    return node.get_left() + LEFT * buff


def _back_chip(prefix: str, src: str | None = None):
    """🔗 Back-link chip in the Lüftung blue — names the chapter of the Lüftung video the tool is explained in."""
    parts = [body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=AIR)]
    if src:
        parts.append(math_label(src, size=LABEL_FONT_SIZE + 1, color=AIR))
    content = VGroup(*parts).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=AIR)

#endregion


#region Beat1 – Load first: shrink cooling before moving air
class Beat1_LastZuerstSenken(Scene):
    NARRATION = [
        ("intro",
         "Plan summer comfort as an architectural sequence: first reduce the load, then ventilate, machines last.",
         "Sommerkomfort architektonisch planen: zuerst die Last senken,\ndann lüften, Technik zuletzt."),
        ("envelope",
         "Start from the cooling load. A heavily insulated, airtight envelope with external shading removes the largest share before any air is moved at all.",
         "Start bei der Kühllast: eine gedämmte, dichte Hülle mit\naußenliegendem Sonnenschutz nimmt den größten Anteil weg."),
        ("natural",
         "What remains is ventilated with the measures of the ventilation video: window, cross and stack ventilation and the night purge from chapter 4.",
         "Den Rest lüften die Maßnahmen aus dem Lüftungsvideo: Fenster-,\nQuer-, Auftriebs- und Nachtlüftung, Kapitel 4."),
        ("reserve",
         "Next plan supply and exhaust air with heat recovery — chapter 5.",
         "Danach Zu- und Abluft mit Wärmerückgewinnung planen — Kapitel 5."),
        ("ducts",
         "Open windows recover nothing; in a Passivhaus the ducts are the main path.",
         "Offene Fenster gewinnen nichts; im Passivhaus sind die Kanäle der Hauptweg."),
        ("cooling",
         "Only what architecture and ventilation cannot remove needs an active cooling system last.",
         "Nur was Architektur und Lüftung nicht schaffen, braucht zuletzt eine aktive Kühlanlage."),
    ]

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Reduce the load first, then ventilate", "Erst die Last senken, dann lüften"))
        din = _din_ref(_references.cite(("din-4108-2", "abschn8")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        hs = detail_house_windows(house_section(np.array([-3.85, -0.05, 0.0]), scale=0.8))
        lo_win, up_win = hs["windows"]
        person = _person(hs, -3.25)

        envelope = VMobject(color=P_PRIMARY, stroke_width=5, stroke_opacity=0.95).set_points_as_corners(
            hs["outer"]
        ).set_z_index(5)
        louvre = _blinds(hs)
        warm_spots = [person.get_top() + UP * 0.05, np.array([-2.75, hs["level_1"].get_center()[1] + 0.02, 0.0])]

        def heat(rt, r_max=0.45):
            return [ripples(warm_spots, r_max=r_max, cycles=rt / 1.4)]

        load_bar = meter(tr("Cooling load", "Kühllast"), length=4.5, thickness=0.5, color=P_RED, vertical=False)
        load_bar["group"].move_to(np.array([2.35, 1.62, 0.0]))
        load = ValueTracker(1.0)
        bind_meter(load_bar, load)

        def _step(idx, name, share, color):
            badge = Circle(radius=0.17, color=color, stroke_width=2, fill_color=color, fill_opacity=1.0)
            num = Text(idx, font_size=LABEL_FONT_SIZE, color=P_DEEP_DARK).move_to(badge.get_center())
            return VGroup(
                VGroup(badge, num),
                Text(name, font_size=BODY_FONT_SIZE, color=P_WHITE),
                Text(share, font_size=BODY_FONT_SIZE, color=color),
            ).arrange(RIGHT, buff=0.20)

        steps = VGroup(
            _step("1", tr("Envelope + sun shading", "Hülle + Sonnenschutz"), tr("load falls", "Last sinkt"), P_PRIMARY),
            _step("2", tr("Window · cross · night", "Fenster · Quer · Nacht"), tr("free cooling", "freie Kühlung"), P_CYAN),
            _step("3", tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), tr("planned path", "geplanter Weg"), P_ORANGE),
            _step("4", tr("Active cooling system", "Aktive Kühlanlage"), tr("final measure", "letzte Maßnahme"), P_RED),
        ).arrange(DOWN, aligned_edge=LEFT, buff=0.28)
        steps.move_to(np.array([2.55, -0.15, 0.0]))

        chip_nat = _back_chip(tr("← Ventilation · Chapter 4: Window · Cross · Stack · Night", "← Lüftung · Kapitel 4: Fenster · Quer · Auftrieb · Nacht"))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5: Supply/exhaust air · heat recovery", "← Lüftung · Kapitel 5: Zu-/Abluft · Wärmerückgewinnung"))
        chip_nat.move_to(np.array([2.55, -2.05, 0.0]))
        chip_mech.move_to(chip_nat)

        self.play(Create(hs["group"]), run_time=1.5)
        self.play(FadeIn(person), *heat(0.8), run_time=0.8)
        self.play(FadeIn(load_bar["group"]), *heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.5 + 0.8 + 1.0,
                 during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "envelope"))
        self.play(Create(envelope), FadeIn(louvre), *heat(1.2), run_time=1.2)
        self.play(
            load.animate.set_value(0.55),
            load_bar["fill"].animate.set_fill(P_YELLOW),
            FadeIn(steps[0], shift=RIGHT * 0.2), *heat(1.7, 0.32),
            run_time=1.7,
        )
        hold_for(self, self.NARRATION, "envelope", during=lambda rt: heat(rt, 0.3))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "natural"))
        cool_paths = VGroup(*[_through(w, inward=True) for w in (lo_win, up_win)])
        cool_guides = flow_guides(cool_paths, P_CYAN)

        def night(rt):
            return [_streams([(cool_paths, P_CYAN, P_BLUE)], rt, speed=1.05), *heat(rt, 0.28)]

        self.play(FadeIn(steps[1], shift=RIGHT * 0.2), FadeIn(chip_nat), Create(cool_guides),
                  load.animate.set_value(0.4), load_bar["fill"].animate.set_fill(P_CYAN), run_time=0.8)
        self.play(*night(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "natural", during=lambda rt: night(rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        loss_paths = VGroup(*[_through(w) for w in (lo_win, up_win)])
        loss_guides = flow_guides(loss_paths, P_RED)

        def loss(rt):
            return [_streams([(loss_paths, P_RED, P_ORANGE)], rt, speed=1.05), *heat(rt, 0.28)]

        self.play(FadeOut(cool_guides), Create(loss_guides), run_time=0.6)
        self.play(*loss(1.6), run_time=1.6)
        crosses = VGroup(*[cross_mark(size=0.18).move_to(w["center"]) for w in (lo_win, up_win)])
        self.play(FadeIn(crosses), loss_guides.animate.set_stroke(opacity=0.12), run_time=0.6)
        self.play(
            load.animate.set_value(0.25),
            load_bar["fill"].animate.set_fill(P_ORANGE),
            FadeIn(steps[2], shift=RIGHT * 0.2), stage.transition("cooling.summer-strategy.reserve.natural-to-mechanical-chip", source=chip_nat, target=chip_mech), *heat(1.4, 0.18),
            run_time=1.4,
        )
        self.play(Indicate(steps[2], color=P_ORANGE), *heat(1.0, 0.16), run_time=1.0)
        hold_for(self, self.NARRATION, "reserve", during=lambda rt: heat(rt, 0.16))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ducts"))
        hold_for(self, self.NARRATION, "ducts", during=lambda rt: heat(rt, 0.16))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        self.play(
            load.animate.set_value(0.12),
            load_bar["fill"].animate.set_fill(P_RED),
            FadeIn(steps[3], shift=RIGHT * 0.2), *heat(1.2, 0.14),
            run_time=1.2,
        )
        self.play(Indicate(steps[3], color=P_RED), *heat(0.8, 0.12), run_time=0.8)
        hold_for(self, self.NARRATION, "cooling", during=lambda rt: heat(rt, 0.12))
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Sorption-assisted cooling: engineering with material physics
class Beat2_SorptionsKuehlung(Scene):
    """🌞 Sorptionsgestützte Kühlung (DEC): Entfeuchten → Wärmetausch →
    Verdunsten, solar regeneriert — und ihr mikrobieller Preis.

    https://de.wikipedia.org/wiki/Sorptionsgestützte_Klimatisierung
    """

    NARRATION = [
        ("intro",
         "Side note: sorption-assisted cooling is one of many methods — drying, heat exchange and evaporation without a chiller.",
         "Nebenbemerkung: Sorptionskühlung ist eine unter vielen Methoden — Trocknen, Wärmetausch, Verdunstung ohne Kältemaschine."),
        ("entfeuchten",
         "A desiccant wheel first dries the humid outdoor air — adsorption releases heat, so the dry air leaves warmer than it came.",
         "Das Sorptionsrad entfeuchtet zuerst die schwüle Außenluft —\ndie Sorptionswärme macht die trockene Luft zunächst wärmer."),
        ("tauscher",
         "The plate heat exchanger hands that heat to the exhaust stream and precools the dry air.",
         "Der Plattenwärmetauscher gibt diese Wärme an die Abluft ab\nund kühlt die trockene Luft vor."),
        ("verdunsten",
         "Because the air is now dry, water may evaporate into it: evaporative cooling takes it down to supply temperature.",
         "Weil die Luft jetzt trocken ist, darf Wasser verdunsten:\nVerdunstungskühlung senkt sie auf Zulufttemperatur."),
        ("regeneration",
         "Solar heat regenerates the wheel: it drives the stored moisture out into the exhaust air, so the sun itself powers the cycle.",
         "Solarwärme regeneriert das Rad: sie treibt die gespeicherte\nFeuchte in die Fortluft aus — die Sonne treibt den Kreislauf."),
        ("nachteil",
         "Sharp temperature and humidity swings stress germs, causing mutations; harmful strains preferentially survive.",
         "Starke Temperatur- und Feuchtewechsel stressen Keime. Sie mutieren; bevorzugt überleben die schädlichen."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Side note: sorption-assisted cooling (DEC)", "Nebenbemerkung: Sorptionsgestützte Kühlung (DEC)"))
        din = _din_ref(_references.cite(("vdi-6022-1", "hygiene")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        aside = chip(tr("One of many methods", "Eine unter vielen Methoden"), P_YELLOW, font_size=LABEL_FONT_SIZE)
        aside.move_to(np.array([4.2, 2.35, 0.0]))
        self.play(FadeIn(caption), FadeIn(aside), run_time=0.3)

        y_sup, y_exh = 1.05, -0.25

        wheel_c = np.array([-2.9, 0.4, 0.0])
        wheel = fitted_staffage("cooling-summer-strategy-wheel", width=1.9, height=1.9, rate=0.0, loop=True).move_to(wheel_c)
        wheel_tag = Text(tr("Desiccant wheel", "Sorptionsrad"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        wheel_tag.move_to(np.array([-2.9, -1.05, 0.0]))

        hx = fitted_staffage("cooling-summer-strategy-exchanger", width=1.5, height=1.9).move_to(np.array([-0.3, 0.4, 0.0])).set_z_index(-1)
        hx_tag = Text(tr("Plate heat exchanger", "Plattenwärmetauscher"), font_size=LABEL_FONT_SIZE, color=P_TEAL)
        hx_tag.move_to(np.array([-0.6, -1.05, 0.0]))

        def _humidifier(pos):
            return fitted_staffage("cooling-summer-strategy-humidifier", width=0.9, height=1.05, rate=1.0, loop=True).move_to(pos)

        hum_sup = _humidifier(np.array([2.0, y_sup, 0.0]))
        hum_exh = _humidifier(np.array([2.0, y_exh, 0.0]))
        hum_tag = Text(tr("Evaporative cooling", "Verdunstungskühlung"), font_size=LABEL_FONT_SIZE, color=P_BLUE)
        hum_tag.move_to(np.array([2.6, -1.05, 0.0]))

        heater_c = np.array([-1.5, y_exh, 0.0])
        heater = fitted_staffage("cooling-summer-strategy-heater", width=0.72, height=1.05, rate=0.0).move_to(heater_c)

        sun = sun_glyph(np.array([-5.0, -1.8, 0.0])).scale(0.34)
        collector = fitted_staffage("cooling-summer-strategy-collector", width=1.6, height=0.75, rate=0.0).move_to(np.array([-3.6, -1.8, 0.0]))
        sun_rays = VGroup(*[
            Arrow(np.array([-4.72, -1.87 - 0.1 * k, 0.0]), np.array([-4.35, -2.1 - 0.12 * k, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=2.4, max_tip_length_to_length_ratio=0.3)
            for k in (0, 1)
        ])
        solar_flow = smooth_path([collector.get_corner(UR) + LEFT * 0.1 + DOWN * 0.05, np.array([-1.7, -2.0, 0.0]),
                                  heater.get_bottom() + LEFT * 0.2 + DOWN * 0.04])
        solar_duct = flow_guides(VGroup(solar_flow), P_YELLOW, opacity=0.5)
        collector_tag = Text(tr("Solar collector", "Solarkollektor"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        collector_tag.next_to(collector, DOWN, buff=0.08)
        solar_tag = Text(tr("Solar heat → heating coil", "Solarwärme → Heizregister"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        solar_tag.move_to(np.array([0.0, -2.3, 0.0]))
        regen_read = math_label(r"70\,\mathrm{°C}", at=np.array([-1.5, 0.58, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        solar_all = VGroup(sun, sun_rays, collector, collector_tag, solar_tag, solar_duct, regen_read)

        t_reads = VGroup(
            math_label(rf"32\,\mathrm{{°C}}\;\text{{{tr('humid', 'feucht')}}}", at=np.array([-4.1, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_ORANGE),
            math_label(rf"48\,\mathrm{{°C}}\;\text{{{tr('dry', 'trocken')}}}", at=np.array([-1.5, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_RED),
            math_label(r"24\,\mathrm{°C}", at=np.array([0.95, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_YELLOW),
            math_label(r"18\,\mathrm{°C}", at=np.array([3.6, y_sup + 0.55, 0.0]),
                       size=LABEL_FONT_SIZE, color=P_CYAN),
        )
        end_tags = VGroup(
            Text(tr("Outdoor air", "Außenluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to([-5.9, y_sup + 0.55, 0.0]),
            Text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to([5.0, y_sup + 0.55, 0.0]),
            Text(tr(f"Extract air {unit_text('26', '°C')}", "Abluft 26 °C"), font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to([5.0, y_exh - 0.62, 0.0]),
            Text(tr("Exhaust air\nhumid · warm", "Fortluft\nfeucht · warm"), font_size=LABEL_FONT_SIZE, color=P_ORANGE, line_spacing=0.8).move_to([-5.55, y_exh - 0.62, 0.0]),
        )

        def _lane(x0, x1, y):
            return VGroup(smooth_path([np.array([x0, y, 0.0]), np.array([(x0 + x1) / 2, y, 0.0]),
                                       np.array([x1, y, 0.0])]))

        sup_seg1 = _lane(-5.3, -2.0, y_sup)
        sup_seg2 = _lane(-2.0, 1.45, y_sup)
        sup_seg3 = _lane(1.45, 4.9, y_sup)
        exh_seg1 = _lane(4.9, 0.5, y_exh)
        exh_seg2 = _lane(0.5, -2.1, y_exh)
        exh_seg3 = _lane(-2.1, -5.3, y_exh)

        self.play(
            FadeIn(wheel), FadeIn(wheel_tag),
            FadeIn(hx), FadeIn(hx_tag),
            FadeIn(hum_sup), FadeIn(hum_exh), FadeIn(hum_tag),
            FadeIn(heater),
            Create(flow_guides(VGroup(*sup_seg1, *sup_seg2, *sup_seg3), P_CYAN, opacity=0.2)),
            Create(flow_guides(VGroup(*exh_seg1, *exh_seg2, *exh_seg3), P_TEAL, opacity=0.2)),
            FadeIn(end_tags[0]), FadeIn(end_tags[2]),
            run_time=2.6,
        )
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.6)

        def _spin(run_time):
            wheel.rate = WHEEL_TIMELAPSE
            return Wait(run_time)

        running = []

        def dec(rt):
            return [_streams(running, rt, speed=0.75, waves=5), _spin(rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "entfeuchten"))
        self.play(FadeIn(t_reads[0]), run_time=0.4)
        running.append((sup_seg1, P_ORANGE, P_RED))
        self.play(*dec(2.6), run_time=2.6)
        self.play(FadeIn(t_reads[1]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "entfeuchten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "tauscher"))
        heat_down = VGroup(*[
            Arrow(np.array([x, y_sup - 0.25, 0.0]), np.array([x, y_exh + 0.25, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=3, max_tip_length_to_length_ratio=0.3)
            for x in (-0.8, -0.3, 0.2)
        ])
        running.append((sup_seg2, P_RED, P_YELLOW))
        self.play(LaggedStart(*[GrowArrow(a) for a in heat_down], lag_ratio=0.3), *dec(2.4), run_time=2.4)
        self.play(FadeIn(t_reads[2]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "tauscher", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verdunsten"))
        running.append((sup_seg3, P_YELLOW, P_CYAN))
        self.play(Indicate(hum_sup, color=P_BLUE, scale_factor=1.12), *dec(2.4), run_time=2.4)
        self.play(FadeIn(t_reads[3]), FadeIn(end_tags[1]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "verdunsten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "regeneration"))
        heater.rate = 3.0
        collector.rate = COLLECTOR_RATE
        self.play(FadeIn(sun, scale=0.7), FadeIn(sun_rays), FadeIn(collector), FadeIn(collector_tag), *dec(1.0), run_time=1.0)
        running.append(([solar_flow], P_YELLOW, P_ORANGE))
        self.play(Create(solar_duct), FadeIn(solar_tag), Indicate(collector, color=P_YELLOW, scale_factor=1.1), *dec(1.4), run_time=1.4)
        running.extend([(exh_seg1, P_TEAL, P_BLUE), (exh_seg2, P_BLUE, P_ORANGE), (exh_seg3, P_ORANGE, P_RED)])
        self.play(Indicate(heater, color=P_RED, scale_factor=1.1), FadeIn(regen_read), *dec(1.6), run_time=1.6)
        self.play(FadeIn(end_tags[3]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "regeneration", during=dec)

        def _microbe(pos, color):
            return VGroup(_manim_module.icon_glyph("microbe", color=color, width=0.3)).move_to(pos)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nachteil"))
        strip_y = -1.86
        panel = RoundedRectangle(
            width=10.0, height=1.0, corner_radius=0,
            color=P_RED, stroke_width=_theme_module.CHROME_BORDER, fill_color=_theme_module.CHROME_FILL, fill_opacity=0.94,
        ).move_to(np.array([0.0, strip_y, 0.0]))
        normal = VGroup(*[
            _microbe([-3.3 + i * 0.55, strip_y - 0.08, 0.0], P_TEAL) for i in range(4)
        ])
        survivors = (normal[2], normal[3])
        cycle_tag = math_label(r"\Delta\theta\!\uparrow\;\;\Delta x\!\uparrow", at=np.array([-4.75, strip_y - 0.08, 0.0]),
                               size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        verdict = Text(tr("Mutation:\nthe harmful survive", "Mutation:\ndie Schädlichen überleben"),
                       font_size=LABEL_FONT_SIZE, color=P_RED, line_spacing=0.8)
        verdict.move_to(np.array([2.9, strip_y, 0.0]))
        self.play(FadeOut(solar_all), *dec(0.4), run_time=0.4)
        self.play(FadeIn(panel), FadeIn(normal), FadeIn(cycle_tag), *dec(0.9), run_time=0.9)
        for flash in (P_RED, P_CYAN):
            self.play(panel.animate.set_stroke(color=flash), *dec(0.35), run_time=0.35)
        self.play(
            *[m.animate.scale(1.2).set_color(P_RED) for m in normal],
            *dec(1.0),
            run_time=1.0,
        )
        self.play(
            LaggedStart(*[FadeOut(m, scale=0.4) for m in normal[:2]], lag_ratio=0.15),
            *[m[0].animate.set_fill(opacity=0.65) for m in survivors], *dec(1.0),
            run_time=1.0,
        )
        clones = VGroup(_microbe([0.1, strip_y - 0.08, 0.0], P_RED), _microbe([0.65, strip_y - 0.08, 0.0], P_RED))
        self.play(FadeIn(clones, scale=0.5), FadeIn(verdict), *dec(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "nachteil", during=dec)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – The operating rule: natural first, machines last
class Beat3_KomfortStrategie(Scene):
    NARRATION = [
        ("intro",
         "Put the levers together and they become one operating rule you can follow every day.",
         "Zusammen ergeben die Stellgrößen eine Betriebsregel, der man täglich folgen kann."),
        ("question",
         "Every decision starts with the same question: is the outdoor air cooler than the room?",
         "Am Anfang steht immer dieselbe Frage: ist die Außenluft kühler als der Raum?"),
        ("yes",
         "Usable outdoor air? As in ventilation chapter 4, set openings for cross or stack flow to carry heat away freely.",
         "Wenn ja: natürlich lüften (Lüftung Kapitel 4) — Öffnung einstellen,\nQuer- oder Auftriebsweg wählen, die Außenluft trägt die Wärme ab."),
        ("no",
         "If it is not, close and shade, and let the thermal mass buffer the day until the night window opens again.",
         "Wenn nein: schließen und verschatten — die Speichermasse\npuffert, bis das Nachtfenster wieder aufgeht."),
        ("reserve",
         "Only the small remainder uses chapter 5’s supply and exhaust air with heat recovery, as planned in the first beat.",
         "Nur was diese Schritte nicht schaffen, geht an Zu- und Abluft\nmit Wärmerückgewinnung (Lüftung Kapitel 5)."),
        ("cooling",
         "If that still is not enough, plan an active cooling system as the final measure.",
         "Reicht auch das nicht, plane als letzte Maßnahme eine aktive Kühlanlage."),
        ("close",
         "Architecture first, outdoor air second, active cooling last.",
         "Architektur zuerst, Außenluft danach, aktive Kühlung zuletzt."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Strategy: free cooling first", "Strategie: freie Kühlung zuerst"))
        din = _din_ref(_references.cite(("din-en-16798-1", "kategorien")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        start = chip(tr("Summer day", "Sommertag"), P_WHITE).move_to(np.array([0.0, 2.28, 0.0]))

        q_text = Text(tr("Outdoor air cooler\nthan the room?", "Außenluft kühler\nals der Raum?"), font_size=LABEL_FONT_SIZE,
                      color=P_YELLOW, line_spacing=0.7)
        diamond = Polygon(
            np.array([0.0, 0.66, 0.0]), np.array([2.6, 0.0, 0.0]),
            np.array([0.0, -0.66, 0.0]), np.array([-2.6, 0.0, 0.0]),
            color=P_YELLOW, stroke_width=2.2,
        )
        q_text.move_to(diamond.get_center())
        question = VGroup(diamond, q_text).move_to(np.array([0.0, 1.22, 0.0]))

        yes_box = chip(tr("Ventilate naturally", "Natürlich lüften"), P_CYAN).move_to(np.array([-3.45, 0.02, 0.0]))
        yes_sub = chip(tr("Opening · air path · schedule", "Öffnung · Luftweg · Zeitplan"), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        yes_sub.move_to(np.array([-3.45, -0.78, 0.0]))
        no_box = chip(tr("Close + shade", "Schließen + verschatten"), P_ORANGE).move_to(np.array([3.45, 0.02, 0.0]))
        no_sub = chip(tr("Thermal mass buffers", "Speichermasse puffert"), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        no_sub.move_to(np.array([3.45, -0.78, 0.0]))

        mech = chip(tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), P_ORANGE).move_to(np.array([0.0, -1.35, 0.0]))
        cool = chip(tr("Active cooling system", "Aktive Kühlanlage"), P_RED).move_to(np.array([0.0, -1.95, 0.0]))
        goal = chip(tr("Comfort", "Komfort"), P_GREEN).move_to(np.array([0.0, -2.55, 0.0]))

        def _link(a, b, color=P_WHITE):
            return Arrow(a, b, buff=0.10, color=color, stroke_width=3,
                         max_tip_length_to_length_ratio=0.10)

        links = VGroup(
            _link(start.get_bottom(), question.get_top()),
            _link(diamond.get_left(), yes_box.get_top(), P_CYAN),
            _link(diamond.get_right(), no_box.get_top(), P_ORANGE),
            _link(yes_box.get_bottom(), yes_sub.get_top(), P_CYAN),
            _link(no_box.get_bottom(), no_sub.get_top(), P_ORANGE),
            _link(yes_sub.get_bottom(), mech.get_left(), P_PRIMARY),
            _link(no_sub.get_bottom(), mech.get_right(), P_PRIMARY),
            _link(mech.get_bottom(), cool.get_top(), P_ORANGE),
            _link(cool.get_bottom(), goal.get_top(), P_GREEN),
        )
        yes_lbl = Text(tr("yes", "ja"), font_size=LABEL_FONT_SIZE, color=P_CYAN).next_to(links[1].get_center(), RIGHT, buff=0.14)
        no_lbl = Text(tr("no", "nein"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(links[2].get_center(), LEFT, buff=0.14)

        chart = VGroup(start, question, yes_box, yes_sub, no_box, no_sub,
                       mech, cool, goal, links, yes_lbl, no_lbl)
        fit_band(chart, top=2.35, bottom=-2.55)

        token = Dot(radius=0.11, color=P_YELLOW, fill_opacity=1.0).move_to(_park(start))
        chip_nat = _back_chip(tr("← Ventilation · Chapter 4", "← Lüftung · Kapitel 4")).move_to(np.array([-4.9, -1.6, 0.0]))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5", "← Lüftung · Kapitel 5")).move_to(np.array([4.9, -1.6, 0.0]))

        self.play(FadeIn(start), Create(question), run_time=1.2)
        self.play(
            LaggedStart(
                *[Create(link) for link in links],
                FadeIn(yes_box), FadeIn(no_box), FadeIn(yes_sub), FadeIn(no_sub),
                FadeIn(mech), FadeIn(cool), FadeIn(goal), FadeIn(yes_lbl), FadeIn(no_lbl),
                lag_ratio=0.10,
            ),
            run_time=2.6,
        )
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.2 + 2.6)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "question"))
        self.play(FadeIn(token), run_time=0.4)
        self.play(token.animate.move_to(_park(question)), Indicate(question, color=P_YELLOW), run_time=1.1)
        hold_for(self, self.NARRATION, "question", used=0.4 + 1.1 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "yes"))
        self.play(
            token.animate.set_color(P_CYAN).move_to(_park(yes_box)),
            Indicate(yes_box, color=P_CYAN),
            *dim_chip(no_box, 0.3), *dim_chip(no_sub, 0.3),
            FadeIn(chip_nat),
            run_time=1.2,
        )
        self.play(token.animate.move_to(_park(yes_sub)), Indicate(yes_sub, color=P_PRIMARY), run_time=1.1)
        hold_for(self, self.NARRATION, "yes", used=1.2 + 1.1 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "no"))
        self.play(
            *dim_chip(no_box, 1.0), *dim_chip(no_sub, 1.0),
            token.animate.set_color(P_ORANGE).move_to(_park(no_box)),
            run_time=0.9,
        )
        self.play(Indicate(no_box, color=P_ORANGE), run_time=0.7)
        self.play(token.animate.move_to(_park(no_sub)), Indicate(no_sub, color=P_PRIMARY), run_time=1.0)
        hold_for(self, self.NARRATION, "no", used=0.9 + 0.7 + 1.0 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        self.play(token.animate.move_to(_park(mech)), Indicate(mech, color=P_ORANGE), FadeIn(chip_mech), run_time=1.2)
        hold_for(self, self.NARRATION, "reserve", used=1.2 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        self.play(token.animate.set_color(P_RED).move_to(_park(cool)), Indicate(cool, color=P_RED), run_time=1.1)
        hold_for(self, self.NARRATION, "cooling", used=1.1 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "close"))
        self.play(
            token.animate.set_color(P_GREEN).move_to(_park(goal)),
            Indicate(goal, color=P_GREEN),
            run_time=1.2,
        )
        self.play(FadeOut(token), run_time=0.3)
        hold_for(self, self.NARRATION, "close", used=1.2 + 0.3 + 0.35)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
