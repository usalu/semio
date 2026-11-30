

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))
_animation_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎞️animation.🐍️")
freeze_drawables = _animation_module.freeze_drawables
_theme_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")
semio_color = _theme_module.color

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
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
symbol_token = _manim_module.symbol_token
watt_anchor = _manim_module.watt_anchor
equation_row = _manim_module.equation_row
formula_panel = _manim_module.formula_panel
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
room_section = _manim_module.room_section
sun_glyph = _manim_module.sun_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
radiation_ray = _manim_module.radiation_ray
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
raffstore_glyph = _manim_module.raffstore_glyph

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Solare Einstrahlung"

# Mid-screen anchor for facade / charts / sections.
CONTENT_CENTER = UP * 0.25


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
_heating_solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.☀️solar-gains.🐍️")


def solar_cooling_example(area: float | None = None) -> dict[str, float]:
    """🪟 Apply the earlier heating window (or ``area`` of glazing) to the summer design irradiance and the external blind ``F_C`` of DIN 4108-2."""
    values = {"area": _heating_solar.WIN_A if area is None else area, "glass_share": _heating_solar.FF_GLASS,
              "glass_transmittance": _heating_solar.G_VALUE, "shading": _heating_solar.FC_BLIND, "irradiance": 800.0}
    values["load"] = values["area"] * values["glass_share"] * values["glass_transmittance"] * values["shading"] * values["irradiance"]
    return values


def _sun(pos):
    """🌞 Physical Fundamentals sun at the size every Cooling part uses."""
    return sun_glyph(np.array(pos, dtype=float)).scale(0.42)


def _parallel_rays(sun_c, hits, gap: float = 0.5):
    """☀️ Straight parallel rays from the sun onto ``hits``, each starting ``gap`` clear of the sun's centre."""
    sun_c = np.array(sun_c, dtype=float)
    hits = [np.array(h, dtype=float) for h in hits]
    aim = np.mean(hits, axis=0) - sun_c
    aim /= np.linalg.norm(aim)
    starts = [h - aim * (float(np.dot(h - sun_c, aim)) - gap) for h in hits]
    return aim, starts


def _house_sun_rays(house, sun_c):
    """🔆 Two parallel rays through each window of ``house``, landing on that storey's floor."""
    floors = (house["bottom_left"][1], house["level_1"].get_center()[1])
    sets = [sun_rays(sun_c, w["outer"], [w["center"][1] + 0.09, w["center"][1] - 0.09], fy, gap=0.5)
            for w, fy in zip(house["windows"], floors)]
    paths = [[s, h, p] for r in sets for s, h, p in zip(r["starts"], r["hits"], r["lands"])]
    return sets, paths


#region 3D sun path
# One solar model drives both halves of Beat 1: the sun's 3D position over the
# cube house AND the orientation power curves on the chart — the curves are
# literally drawn by the moving sun, never hand-tuned bells.
def _cav_proj(x, y, z):
    """📐 Cavalier projection — south face true, north depth recedes up-right."""
    return np.array([x + 0.42 * y, z + 0.26 * y, 0.0])


def _sun_angles(h: float):
    """🧭 Solar elevation α and azimuth φ (0 = Süd, −Ost/+West) for hour ``h``."""
    t = np.clip((h - 6.0) / 12.0, 0.0, 1.0)
    alpha = np.radians(62.0) * np.sin(np.pi * t)
    phi = np.radians((h - 12.0) / 6.0 * 90.0)
    return alpha, phi


def _facade_direct(name: str, h: float) -> float:
    """🧮 Direct-beam share (0–1) on one orientation at hour ``h``."""
    if h <= 6.0 or h >= 18.0:
        return 0.0
    a, p = _sun_angles(h)
    direct = {
        "Horiz": np.sin(a),
        "S": np.cos(a) * np.cos(p),
        "O": np.cos(a) * -np.sin(p),
        "W": np.cos(a) * np.sin(p),
        "N": 0.0,
    }[name]
    return max(0.0, float(direct))


def _sun_atten(h: float) -> float:
    """🌫️ Air-mass attenuation of the direct beam — kills the sunrise spike a
    pure cosine model would paint onto the east facade."""
    a, _ = _sun_angles(h)
    return float(np.exp(-0.18 / max(np.sin(a), 0.02)))


def _facade_irradiance(name: str, h: float) -> float:
    """📈 I in W/m² on one orientation: attenuated direct beam plus diffuse share."""
    if h <= 6.0 or h >= 18.0:
        return 0.0
    a, _ = _sun_angles(h)
    return 976.0 * _sun_atten(h) * _facade_direct(name, h) + 110.0 * float(np.sin(a))
#endregion

#endregion


#region Beat1 – Maximum Solar Irradiance (I_s,max)
class Beat1_SolarIrradiance(Scene):
    NARRATION = [
        ("intro",
         "Now we tackle the most significant summer heat source: direct solar radiation.",
         "Die größte sommerliche Wärmequelle: direkte Sonnenstrahlung."),
        ("em",
         "Sunlight is an electromagnetic wave: visible light and infrared heat radiation carry its energy to the building.",
         "Sonnenlicht ist eine elektromagnetische Welle: sichtbares Licht und infrarote Wärmestrahlung tragen die Energie zum Gebäude."),
        ("irradiance",
         r"Everything starts with the maximum solar irradiance $I_{\mathrm{s,max}}$, measured in $\mathrm{W/m^2}$.",
         r"Alles beginnt mit der maximalen Bestrahlungsstärke $I_{\mathrm{s,max}}$ in $\mathrm{W/m^2}$."),
        ("chart",
         "Sun: east–south–west. Facade power peaks east in the morning, south at noon, west in the afternoon; north stays low.",
         "Die Sonne wandert von Ost über Süd nach West und zeichnet die Kurven:\nOst am Morgen, Süd am Mittag, West am Nachmittag, Nord bleibt niedrig."),
        ("imax",
         r"The design peak is $I_{\mathrm{s,max}}$ — about $800\,\mathrm{W/m^2}$ on a summer day.",
         r"Als Bemessungswert gilt die Spitze $I_{\mathrm{s,max}}$ — rund $800\,\mathrm{W/m^2}$ an einem Sommertag."),
    ]

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Direct solar radiation", "Direkte Sonnenstrahlung"))
        din = _din_ref(_references.cite(("vdi-2078", "solar")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        house = detail_house_windows(house_section(np.array([-3.75, -0.3, 0.0]), scale=0.78))
        building = house["group"]

        sun_pos = np.array([-6.45, 0.75, 0.0])
        sun = _sun(sun_pos)
        ray_sets, ray_paths = _house_sun_rays(house, sun_pos)
        light_beam = VGroup(*[r["group"] for r in ray_sets])

        def sunshine(rt):
            return [pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.6)))]

        irr_anchor = watt_anchor(800, compare="sun", title=tr("Irradiance per m²", "Bestrahlungsstärke je m²"))
        irr_anchor.scale(0.6).move_to(np.array([-0.55, -0.1, 0.0]))

        axes = Axes(
            x_range=[6, 18, 3],
            y_range=[0, 900, 300],
            x_length=5.0,
            y_length=3.0,
            axis_config={"color": P_WHITE, "stroke_width": 2},
            tips=False,
        ).move_to(RIGHT * 3.7 + CONTENT_CENTER + UP * 0.2)

        x_labels = VGroup(*[
            Text(str(h), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(h, 0), DOWN, buff=0.14)
            for h in (6, 9, 12, 15, 18)
        ])
        y_labels = VGroup(*[
            Text(str(v), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(6, v), LEFT, buff=0.14)
            for v in (300, 600, 900)
        ])
        y_axis_name = math_label(tr(r"\text{Irradiance}\;\text{in}\;\mathrm{W/m^{2}}", r"\text{Bestrahlungsstärke}\;\text{in}\;\mathrm{W/m^{2}}"),
                                 size=LABEL_FONT_SIZE + 2, color=P_PRIMARY)
        y_axis_name.next_to(axes.c2p(6, 900), UP, buff=0.5, aligned_edge=LEFT).shift(LEFT * 0.4)
        x_axis_name = Text(tr("Solar time in h", "Sonnenzeit in h"), font_size=BODY_FONT_SIZE, color=P_PRIMARY)
        x_axis_name.next_to(axes.c2p(12, 0), DOWN, buff=0.36)

        cube_c = np.array([-4.2, -1.3, 0.0])
        cs, ch = 0.95, 1.15

        def CV(x, y, z):
            return cube_c + _cav_proj(x, y, z)

        a0, b0, c0, d0 = CV(-cs, -cs, 0), CV(cs, -cs, 0), CV(cs, cs, 0), CV(-cs, cs, 0)
        a1, b1, c1, d1 = CV(-cs, -cs, ch), CV(cs, -cs, ch), CV(cs, cs, ch), CV(-cs, cs, ch)
        faces = {
            "S": Polygon(a0, b0, b1, a1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "O": Polygon(b0, c0, c1, b1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "W": Polygon(d0, a0, a1, d1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "N": Polygon(c0, d0, d1, c1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "Horiz": Polygon(a1, b1, c1, d1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
        }
        solid_edges = VGroup(*[
            Line(p, q, color=P_WHITE, stroke_width=2.4)
            for p, q in ((a0, b0), (b0, c0), (a0, a1), (b0, b1), (c0, c1),
                         (a1, b1), (b1, c1), (c1, d1), (d1, a1))
        ])
        hidden_edges = VGroup(*[
            DashedLine(p, q, color=P_WHITE, stroke_width=1.4, dash_length=0.1, stroke_opacity=0.45)
            for p, q in ((c0, d0), (d0, a0), (d0, d1))
        ])
        face_tags = VGroup(
            Text("S", font_size=BODY_FONT_SIZE, color=P_CYAN).move_to((a0 + b0) / 2 + RIGHT * 0.45 + UP * 0.24),
            Text(tr("E", "O"), font_size=BODY_FONT_SIZE, color=P_ORANGE).move_to((b0 + c0 + c1 + b1) / 4),
        )
        north_dir = _cav_proj(0, 1, 0)
        north_dir = north_dir / np.linalg.norm(north_dir)
        compass_base = np.array([-6.55, 1.05, 0.0])
        compass = VGroup(
            Arrow(compass_base, compass_base + north_dir * 0.75, buff=0,
                  color=P_TEAL, stroke_width=2.5, max_tip_length_to_length_ratio=0.22),
            Text("N", font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(compass_base + north_dir * 1.0),
        )
        cube = VGroup(*faces.values(), solid_edges, hidden_edges, face_tags)

        def sun_screen(h):
            a, p = _sun_angles(h)
            r = 2.5
            pos3 = (r * np.cos(a) * -np.sin(p), r * np.cos(a) * -np.cos(p), r * np.sin(a))
            return cube_c + _cav_proj(*pos3)

        sun_path = DashedVMobject(
            VMobject(color=P_YELLOW, stroke_width=1.6, stroke_opacity=0.5).set_points_smoothly(
                [sun_screen(h) for h in np.linspace(6.0, 18.0, 25)]
            ),
            num_dashes=40,
        )
        path_tags = VGroup(
            Text(tr("East", "Ost"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(sun_screen(6.0), DOWN, buff=0.48),
            Text(tr("South", "Süd"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(sun_screen(12.0), UP, buff=0.48),
            Text("West", font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(sun_screen(18.0), DOWN, buff=0.48),
        )

        h_tr = ValueTracker(6.0)
        for name, face in faces.items():
            face.add_updater(lambda m, name=name: m.set_fill(
                P_YELLOW,
                opacity=0.75 * _sun_atten(h_tr.get_value()) * _facade_direct(name, h_tr.get_value()),
            ))

        colors = {"Horiz": P_YELLOW, "O": P_ORANGE, "S": P_CYAN, "W": P_GREEN, "N": P_TEAL}
        live_curves = VGroup(*[
            always_redraw(lambda n=n: axes.plot(
                lambda x: _facade_irradiance(n, x),
                x_range=[6.0, max(6.06, min(18.0, h_tr.get_value()))],
                color=colors[n], stroke_width=2.8,
            ))
            for n in colors
        ])
        time_cursor = always_redraw(lambda: DashedLine(
            axes.c2p(np.clip(h_tr.get_value(), 6.0, 18.0), 0),
            axes.c2p(np.clip(h_tr.get_value(), 6.0, 18.0), 900),
            color=P_WHITE, stroke_width=1.2, dash_length=0.08, stroke_opacity=0.35,
        ))
        label_spots = {"Horiz": (12, 860), "O": (6.6, 650), "S": (12, 540), "W": (17.4, 650), "N": (9.0, 210)}
        curve_labels = VGroup(*[
            Text({"O": tr("E", "O"), "Horiz": tr("Horizontal", "Horiz")}.get(n, n), font_size=BODY_FONT_SIZE, color=colors[n]).move_to(axes.c2p(*label_spots[n]))
            for n in colors
        ])

        peak = int(round(max(float(_facade_irradiance(n, h)) for n in ("Horiz", "O", "S", "W", "N") for h in np.linspace(6.0, 18.0, 181))))
        peak_tr = ValueTracker(0.0)
        eq_row, eq_box, eq_items = math_panel([
            ("i", r"I_{\mathrm{s,max}}", P_YELLOW), (None, "=", P_WHITE),
            (None, rf"{label_number(peak)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", P_YELLOW),
        ], size=BODY_FONT_SIZE, color=P_YELLOW)

        em_label = Text(tr("Light + heat radiation:\nelectromagnetic wave", "Licht + Wärmestrahlung:\nelektromagnetische Welle"),
                        font_size=LABEL_FONT_SIZE, color=P_YELLOW, line_spacing=0.8)
        em_label.move_to(np.array([-4.9, 2.15, 0.0]))

        self.play(Create(building), run_time=1.6)
        self.play(FadeIn(sun, scale=0.7), run_time=1.0)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6 + 1.0)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "em"))
        self.play(*[shine(r) for r in ray_sets], FadeIn(em_label), run_time=1.4)
        hold_for(self, self.NARRATION, "em", used=1.4, during=sunshine)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "irradiance"))
        self.play(FadeIn(irr_anchor, shift=DOWN * 0.1), FadeOut(em_label), *sunshine(0.9), run_time=0.9)
        hold_for(self, self.NARRATION, "irradiance", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "chart"))
        self.play(Create(axes), run_time=1.0)
        self.play(
            LaggedStart(*[FadeIn(m) for m in (*x_labels, *y_labels, y_axis_name, x_axis_name)], lag_ratio=0.06),
            run_time=0.9,
        )
        self.play(FadeOut(light_beam), FadeOut(irr_anchor), run_time=0.5)
        freeze_drawables(building)
        self.play(
            stage.transition("cooling.solar-radiation.geometry.building-to-cube", source=building, target=cube), Create(sun_path),
            sun.animate.scale(0.55).move_to(sun_screen(6.0)),
            run_time=1.5,
        )
        self.play(FadeIn(path_tags), FadeIn(compass), run_time=0.5)
        sun.add_updater(lambda m: m.move_to(sun_screen(h_tr.get_value())))
        i_read = math_readout(
            lambda: rf"I_{{\mathrm{{s,max}}}} = {label_number(peak_tr.get_value())}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}",
            np.array([6.4, 2.0, 0.0]),
            size=LABEL_FONT_SIZE, color=P_CYAN, edge="right",
        )

        def _raise_peak(_mob):
            peak_tr.set_value(max(peak_tr.get_value(), *(_facade_irradiance(n, h_tr.get_value()) for n in colors)))

        i_read.add_updater(_raise_peak)
        self.add(live_curves, time_cursor, i_read)
        hold_for(self, self.NARRATION, "chart", during=lambda rt: [h_tr.animate.set_value(18.0)])
        i_read.remove_updater(_raise_peak)
        peak_tr.set_value(peak)
        sun.clear_updaters()
        for face in faces.values():
            face.clear_updaters()

        static_curves = VGroup(*[
            axes.plot(lambda x, n=n: _facade_irradiance(n, x), x_range=[6.0, 18.0],
                      color=colors[n], stroke_width=2.8)
            for n in colors
        ])
        self.remove(live_curves, time_cursor, i_read)
        self.add(static_curves)
        self.play(
            LaggedStart(*[FadeIn(lbl) for lbl in curve_labels], lag_ratio=0.12),
            FadeOut(path_tags),
            run_time=0.9,
        )

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "imax"))
        eq_rest = VGroup(*[m for m in eq_row.submobjects if m is not eq_items["i"]])
        self.play(Create(eq_box), FadeIn(eq_rest), run_time=1.0)
        self.play(stage.transition("cooling.solar-radiation.equation.sun-to-irradiance", source=sun, target=eq_items["i"]), run_time=1.4)

        ring = highlight_param(eq_items, "i", color=P_YELLOW)
        self.play(Create(ring), run_time=0.5)
        hold_for(self, self.NARRATION, "imax")
        self.play(FadeOut(ring), FadeOut(caption), run_time=0.3)
        self.wait(1.0)
#endregion



#region Beat5 – Final Solar Cooling Load (Q̇_S)
class Beat5_SolarCoolingLoad(Scene):
    NARRATION = [
        ("intro",
         r"From $I_{\mathrm{s,max}}$ the solar cooling load multiplies area, glazed fraction, sun protection and transmittance.",
         r"Aus $I_{\mathrm{s,max}}$ wird die solare Kühllast: Fläche, Glasanteil, Sonnenschutz und Gesamtenergiedurchlassgrad."),
        ("area",
         r"The window opening contributes the area $A$.",
         r"Die Fensteröffnung liefert die Fläche $A$."),
        ("ff",
         r"Only the glazed fraction $F_{\mathrm{F}}$ lets radiation through the frame.",
         r"Nur der Glasanteil $F_{\mathrm{F}}$ lässt Strahlung durch den Rahmen."),
        ("fc",
         r"External sun protection lowers the load with $F_{\mathrm{C}}$.",
         r"Äußerer Sonnenschutz senkt die Last mit $F_{\mathrm{C}}$."),
        ("g",
         r"The glazing transmits the share $g_\perp$ into the room.",
         r"Die Verglasung lässt den Anteil $g_\perp$ in den Raum."),
        ("irr",
         r"Times the design irradiance $I_{\mathrm{s,max}}$.",
         r"Mal die Bemessungs-Bestrahlungsstärke $I_{\mathrm{s,max}}$."),
        ("result",
         r"Together that is the solar cooling load $\dot{Q}_{\mathrm{S}}$: about $97\,\mathrm{W}$ for this window.",
         r"Zusammen ist das die solare Kühllast $\dot{Q}_{\mathrm{S}}$: etwa $97\,\mathrm{W}$ für dieses Fenster."),
        ("meaning",
         "It is the heat flow our cooling technology must actively remove to prevent the room from overheating.",
         "Genau diesen Wärmestrom muss die Kühltechnik aktiv abführen."),
    ]

    def construct(self):
        apply_scene_style(self)
        example = solar_cooling_example()

        subtitle = section_heading(tr("Solar cooling load", "Solare Kühllast"))
        din = _din_ref(_references.cite(("din-4108-2", "fc")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        room = room_section(np.array([0.0, 0.25, 0.0]), w=11.0, h=2.7, window=(0.3, 0.88))
        sun_pos = np.array([-6.45, 1.45, 0.0])
        sun = _sun(sun_pos)
        ys = np.linspace(room["win_hi"] - 0.18, room["win_lo"] + 0.18, 4)
        glass_outer = room["windows"][0]["outer"]
        rays = sun_rays(sun_pos, glass_outer, ys, room["y_f"], gap=0.5)
        ray_paths = [[s, h, p] for s, h, p in zip(rays["starts"], rays["hits"], rays["lands"])]
        warm_spots = [p + UP * 0.03 for p in rays["lands"]]

        def solar_load(rt, r_max=0.75):
            return [ripples(warm_spots, r_max=r_max, color=P_ORANGE, cycles=max(1.0, rt / 1.3)),
                    pulse_flashes(ray_paths, P_YELLOW, repeats=max(1, int(rt / 1.6)))]

        eq_row, eq_box, eq_items = math_panel([
            ("q", r"\dot{Q}_{\mathrm{S}}", P_YELLOW), (None, "=", P_WHITE),
            ("A", "A", P_BLUE), (None, r"\cdot", P_WHITE),
            ("ff", r"F_{\mathrm{F}}", P_WHITE), (None, r"\cdot", P_WHITE),
            ("fv", r"F_{\mathrm{C}}", P_TEAL), (None, r"\cdot", P_WHITE),
            ("g", r"g_\perp", P_RED), (None, r"\cdot", P_WHITE),
            ("i", r"I_{\mathrm{s,max}}", P_YELLOW),
            (None, r"\quad\dot{Q}_{\mathrm{S}}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ], color=P_YELLOW, buff=0.12)

        self.play(Create(room["group"]), run_time=1.8)
        self.play(FadeIn(sun, scale=0.7), run_time=0.7)
        self.play(shine(rays), run_time=1.6)
        self.play(room["air"].animate.set_fill(P_RED, opacity=0.08), *solar_load(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.8 + 0.7 + 1.6 + 1.6,
                 during=solar_load)

        ff_tr = ValueTracker(1.0)
        fv_tr = ValueTracker(1.0)
        g_tr = ValueTracker(0.0)
        i_tr = ValueTracker(0.0)
        read_at = np.array([room["x_r"] - 0.3, room["y_c"] - 1.3, 0.0])
        gx = room["windows"][0]["outer"]
        sash = room["windows"][0]["sash"][0]
        frame = SurroundingRectangle(sash, buff=0.04, corner_radius=0, color=P_WHITE, stroke_width=2.4)
        raff = raffstore_glyph(gx - 0.28, room["win_hi"] + 0.04, room["win_lo"] - 0.02)
        blind = raff["group"]
        lbl_blind = Text(tr("Venetian blind", "Raffstore"), font_size=LABEL_FONT_SIZE, color=P_TEAL)
        lbl_blind.next_to(blind, DOWN, buff=0.18).align_to(blind, LEFT)
        ff_target = example["glass_share"]

        def _factor_read(src, color):
            return math_readout(src, read_at, size=BODY_FONT_SIZE, color=color, edge="right")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "area"))
        area = math_label(rf"A = {label_number(example['area'], 2)}\,\mathrm{{m^2}}", read_at + UP * 0.6, size=BODY_FONT_SIZE, color=P_BLUE, edge="right")
        self.play(FadeIn(area), Create(eq_box), FadeIn(eq_row), Indicate(room["glass"], color=P_BLUE),
                  *solar_load(1.0), run_time=1.2)
        hold_for(self, self.NARRATION, "area", during=solar_load)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ff"))
        ff_read = _factor_read(lambda: rf"F_{{\mathrm{{F}}}} = {label_number(ff_tr.get_value(), 2)}", P_WHITE)
        self.add(ff_read)
        self.play(Create(frame), ff_tr.animate.set_value(ff_target), *solar_load(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "ff", during=solar_load)
        self.play(FadeOut(ff_read), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fc"))
        fv_read = _factor_read(lambda: rf"F_{{\mathrm{{C}}}} = {label_number(fv_tr.get_value(), 2)}", P_TEAL)
        self.add(fv_read)
        blind.shift(UP * 1.1).set_opacity(0)
        self.add(blind)
        self.play(
            blind.animate.shift(DOWN * 1.1).set_opacity(1),
            FadeIn(lbl_blind, shift=UP * 0.12),
            fv_tr.animate.set_value(example["shading"]),
            rays["group"].animate.set_stroke(opacity=0.22),
            run_time=1.6,
        )
        hold_for(self, self.NARRATION, "fc", during=solar_load)
        self.play(FadeOut(fv_read), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "g"))
        g_read = _factor_read(lambda: rf"g_\perp = {label_number(g_tr.get_value(), 2)}", P_RED)
        self.add(g_read)
        self.play(
            room["glass"].animate.set_fill(P_ORANGE, opacity=0.45),
            g_tr.animate.set_value(example["glass_transmittance"]),
            *solar_load(1.2),
            run_time=1.2,
        )
        hold_for(self, self.NARRATION, "g", during=solar_load)
        self.play(FadeOut(g_read), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "irr"))
        i_read = _factor_read(lambda: rf"I_{{\mathrm{{s,max}}}} = {label_number(i_tr.get_value())}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", P_YELLOW)
        self.add(i_read)
        self.play(Indicate(sun, color=P_YELLOW), i_tr.animate.set_value(example["irradiance"]), *solar_load(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "irr", during=solar_load)
        self.play(FadeOut(i_read), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "result"))
        result = math_label(
            rf"\dot{{Q}}_{{\mathrm{{S}}}} = {label_number(example['area'], 2)}\,\mathrm{{m^2}} \cdot {label_number(example['glass_share'], 2)}"
            rf" \cdot {label_number(example['shading'], 2)} \cdot {label_number(example['glass_transmittance'], 2)}"
            rf" \cdot {label_number(example['irradiance'])}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^2}}}} \approx {label_number(round(example['load']))}\,\mathrm{{W}}",
            read_at + DOWN * 0.7, size=LABEL_FONT_SIZE + 2, color=P_YELLOW, edge="right")
        self.play(FadeIn(result), run_time=0.7)
        ring = highlight_param(eq_items, "q", color=P_YELLOW)
        self.play(Create(ring), room["air"].animate.set_fill(P_RED, opacity=0.16), *solar_load(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "result", during=solar_load)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "meaning"))
        hold_for(self, self.NARRATION, "meaning", during=lambda rt: solar_load(rt, r_max=0.95))
        self.play(FadeOut(ring), FadeOut(caption), run_time=0.3)
        self.wait(1.0)
#endregion
