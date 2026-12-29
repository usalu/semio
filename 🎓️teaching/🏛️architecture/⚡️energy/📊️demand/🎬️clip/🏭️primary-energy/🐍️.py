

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
window_card = _manim_module.window_card
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
SAFE_TOP = _manim_module.SAFE_TOP
SAFE_BOTTOM_FORMULA = _manim_module.SAFE_BOTTOM_FORMULA
CONTENT_TOP = _manim_module.CONTENT_TOP
note_line = _manim_module.note_line
highlight_param = _manim_module.highlight_param
in_place = _manim_module.in_place
dim_arrow = _manim_module.dim_arrow
chip = _manim_module.chip
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
flow_animation = _manim_module.flow_animation
ripples = _manim_module.ripples
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
furnish = _manim_module.furnish
weather_cloud = _manim_module.weather_cloud
_scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
warmth, warm_top, border_pulse = _scenery.warmth, _scenery.warm_top, _scenery.border_pulse
BOILER_RATE = 60.0
BOILER_CLEARANCE_M = 0.7
sun_glyph = _manim_module.sun_glyph
math_label = _manim_module.math_label
math_row = _manim_module.math_row
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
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

TITLE_DE = "Primärenergie & das GModG"

NUTZ_BLUE = semio_color("secondary")
END_TXT = interpolate_color(ManimColor(semio_color("danger")), ManimColor("#FFFFFF"), 0.4)
PRIM_VIOLET = semio_color("info")
AMBIENT_GREEN = semio_color("success")
GAS_AMBER = semio_color("tertiary")
WOOD_BROWN = semio_color("info")

# The schematic worked example carried over from Chapter 4. The plant factors
# mirror ``4_system_losses/scene_4.py`` (E_UEBERGABE · E_VERTEILUNG ·
# E_SPEICHERUNG · E_ERZEUGUNG_*) so final energy here is the value Chapter 4
# puts on screen, not a separately typed number.
Q_NUTZ = 100
E_E_GAS = 1.04 * 1.08 * 1.06 * 1.05   # ≈ 1,25
E_E_WP = 1.04 * 1.08 * 1.06 * 0.26    # ≈ 0,31
Q_END_GAS = round(Q_NUTZ * E_E_GAS)   # 125 kWh/(m²·a)
Q_END_WP = round(Q_NUTZ * E_E_WP)     #  31 kWh/(m²·a)
F_P_GAS, F_P_STROM = 1.1, 1.5          # GModG Anlage 4, Fassung ab 1. Januar 2027
F_P_HOLZ, F_P_UMWELT = 0.7, 0.0
# From the *displayed* final energy, so the multiplication on screen checks out
# by hand; half-up because round() is banker's rounding.
Q_PRIM_GAS = int(Q_END_GAS * F_P_GAS + 0.5)    # 138 kWh/(m²·a)
Q_PRIM_WP = int(Q_END_WP * F_P_STROM + 0.5)    #  47 kWh/(m²·a)
Q_LOSS_GAS = Q_END_GAS - Q_NUTZ                #  25 kWh/(m²·a) Anlagenverluste
Q_GEN_OUT = Q_NUTZ * 1.04 * 1.08 * 1.06       # 119 kWh/(m²·a) Erzeugerabgabe
Q_AMBIENT_WP = round(Q_NUTZ * (1.0 - Q_END_WP * 1.0 / Q_GEN_OUT))  #  74 kWh/(m²·a) Umweltwärme-Anteil der Nutzenergie
Q_POWER_SHARE = Q_NUTZ - Q_AMBIENT_WP          #  26 kWh/(m²·a) Strom-Anteil der Nutzenergie
Q_CHAIN_GAS = Q_PRIM_GAS - Q_END_GAS           #  13 kWh/(m²·a) Vorkette
Q_CHAIN_WP = Q_PRIM_WP - Q_END_WP              #  16 kWh/(m²·a) Vorkette
# Reference building (GModG § 15, Anlage 1 Nr. 6): the same useful heat and
# distribution losses in this schematic example, supplied by the
# technology-neutral heat generator. Its demand is the limit itself.
F_P_REF = 0.75
Q_REF = int(round(Q_GEN_OUT) * F_P_REF + 0.5)   #  89 kWh/(m²·a)
EE_SHARE = 0.65
BIO_STEPS = ((2029, 10), (2030, 15), (2035, 30), (2040, 60))

UNIT = r"\frac{\mathrm{kWh}}{\mathrm{m^{2}\,a}}"

def _eq(product: float) -> str:
    """🟰 '=' only when the shown product is exact — 125 · 1,1 ≈ 138 and 31 · 1,5 ≈ 47."""
    return "=" if abs(product - round(product)) < 1e-9 else r"\approx"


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


def _math_note(tex: str, color: str = P_PRIMARY):
    """💭 One-line aside with typeset symbols on the reserved band under the beat subtitle."""
    return math_label(tex, np.array([0.0, _manim_module.NOTE_BAND_Y, 0.0]), size=LABEL_FONT_SIZE, color=color)
#endregion


#region Shared visual motifs

#region Buildings and people
def _stand(floor_y, unit, x):
    """🧍 Breathing occupant at the room scale."""
    return staffage_motion("shared-person-winter", unit=unit, anchor=np.array([x, floor_y, 0.0]))

def _house(center_x, floor_y, s):
    """🏠 Physical Fundamentals house section standing on ``floor_y``."""
    return detail_house_windows(house_section(np.array([center_x, floor_y + 1.2 * s, 0.0]), scale=s))


def _upstairs(hs):
    """📚 Upper storey of a ``house_section`` lived in at the house metre — a catalog bookshelf against the right wall and a reader on a chair in front of it."""
    unit = room_metre(hs["w_height"] / 2)
    floor_y, edge = float(hs["level_1"].get_top()[1]), float(hs["x_r"]) - 0.1 * unit
    shelf = furnish("ventilation-furnishing-bookshelf", unit, floor_y, right=edge)
    reader = furnish("ventilation-need-reader-upright", unit, floor_y, right=float(shelf.get_left()[0]) - 0.5 * unit, mirror=True)
    return VGroup(shelf, reader)


def _furnish(hs, person_dx, *, person=True):
    """🛋️ Occupant on the ground floor, the radiator in side view under its window and a bookshelf with a reader upstairs of a ``house_section`` — returns the pieces and the spot above everything warm among them."""
    floor_y, cx = float(hs["bottom_left"][1]), float(hs["center"][0])
    unit = room_metre(hs["w_height"] / 2)
    heater = staffage("shared-radiator-winter", unit=unit, anchor=np.array([float(hs["x_l"]) + 0.02, floor_y, 0.0]))
    figure = _stand(floor_y, unit, cx + person_dx) if person else VGroup()
    upstairs = _upstairs(hs)
    return {"person": figure, "radiator": heater, "warm": [warm_top(piece) for piece in (heater, *([figure] if person else []), upstairs[1])],
            "group": VGroup(figure, heater, upstairs)}


def _envelope(hs, s, off=0.03):
    """🧥 Thick thermal-envelope outline hugging the real house section — see ``envelope_points`` in the visuals module."""
    return VMobject(color=P_PRIMARY, stroke_width=5, stroke_opacity=0.85).set_points_as_corners(_manim_module.envelope_points(hs, off))


def _house_dims(hs, s):
    """📐 Height line left of the house, clear of its red envelope and eave, and width line above the ridge."""
    tl, bl, top_r = hs["top_left"], hs["bottom_left"], hs["top_right"]
    x = float(_envelope(hs, s).get_left()[0]) - 0.26
    vertical = dim_arrow(np.array([x, bl[1], 0.0]), np.array([x, tl[1], 0.0]), P_YELLOW)
    horizontal = dim_arrow(np.array([0.0, 0.0, 0.0]), np.array([0.0, top_r[0] - tl[0], 0.0]), P_YELLOW)
    horizontal.rotate(-PI / 2).move_to(np.array([(tl[0] + top_r[0]) / 2, hs["roof_peak"][1] + 0.28, 0.0]))
    return VGroup(vertical, horizontal)


def _ground(x0, x1, y, depth=0.2):
    """🟫 Ground under a building — a soil band below the grade line with horizontal layer lines."""
    band = Rectangle(width=x1 - x0, height=depth, stroke_width=0, fill_color=semio_color("gray"), fill_opacity=0.14).move_to(np.array([(x0 + x1) / 2, y - depth / 2, 0.0]))
    grade = Line(np.array([x0, y, 0.0]), np.array([x1, y, 0.0]), color=P_WHITE, stroke_width=2.2, stroke_opacity=0.65)
    layers = VGroup(*[Line(np.array([x0, y - depth * f, 0.0]), np.array([x1, y - depth * f, 0.0]), color=semio_color("gray"),
                           stroke_width=1.1, stroke_opacity=0.5) for f in (0.38, 0.72)])
    return VGroup(band, layers, grade).set_z_index(-2)


def _run(points, radius=0.14):
    """🪈 One continuous pipe route through ``points`` — straight runs with rounded bends, never a loop."""
    pts = [np.array(p, dtype=float) for p in points]
    route = [pts[0]]
    for a, b, c in zip(pts, pts[1:], pts[2:]):
        u, v = a - b, c - b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        bend = min(radius, 0.48 * lu, 0.48 * lv)
        p0, p2 = b + u / lu * bend, b + v / lv * bend
        route.extend((1 - t) ** 2 * p0 + 2 * (1 - t) * t * b + t ** 2 * p2 for t in np.linspace(0.0, 1.0, 9))
    return VMobject().set_points_as_corners([*route, pts[-1]])


def _ring(x0, x1, y0, y1, color, *, dashed=True):
    """⭕ One balance boundary — the dashed motif Chapter 1 drew around the house."""
    box = RoundedRectangle(corner_radius=0, width=x1 - x0, height=y1 - y0, color=color, stroke_width=2.6)
    box.move_to(np.array([(x0 + x1) / 2, (y0 + y1) / 2, 0.0]))
    return DashedVMobject(box, num_dashes=60, dashed_ratio=0.55) if dashed else box
#endregion


#region Plants and sources
def _pt(point):
    """📍 Point as a 3-vector."""
    return np.array([point[0], point[1], 0.0])


def _outline(*mobs, color=P_WHITE, width=1.8):
    """✏️ Shared line style of the plant glyphs."""
    for mob in mobs:
        mob.set_stroke(color=color, width=width)
    return VGroup(*mobs)


def _derrick(base, unit):
    """🛢️ Animated oil pumpjack at the supplied physical metre."""
    return staffage_motion("demand-primary-energy-pumpjack", unit=unit, anchor=_pt(base), rate=1.0, loop=True)


def _power_plant(base, unit):
    """🏭 Container generator representing conversion at the supplied metre."""
    return staffage("shared-diesel-generator-rated", unit=unit, anchor=_pt(base))


def _pump(center, unit):
    """🌀 Circulation pump at the building scale."""
    return staffage_motion("shared-pump-run-high", unit=unit, rate=1.0).move_to(_pt(center))


def _flame(center, h=0.5, color=P_ORANGE):
    """🔥 An irregular ink tongue with a tapered split tip."""
    profile = _manim_module.icon_glyph("flame", color=color)
    profile.scale(h / profile.height)
    return profile.move_to(_pt(center))


def _tree(base, h=0.5):
    """🌳 Handcrafted oak, ``h`` tall with its foot on ``base``."""
    cast = "demand-primary-energy-tree"
    return staffage(cast, unit=h / staffage_height(cast), anchor=_pt(base))


def _boiler(floor, unit):
    """⛽ Wall-hung boiler with its mounting clearance measured from the floor datum."""
    return staffage_motion("shared-boiler-heating-cycle", unit=unit, anchor=_pt(floor) + UP * BOILER_CLEARANCE_M * unit, rate=BOILER_RATE)


def _ambient(center, width=0.7, *, soil=False):
    """🌫️ Where ambient heat comes from: outdoor air as a cloud, for ``soil`` over a block of ground with its layer lines."""
    air = weather_cloud(width=width, color=AMBIENT_GREEN, fill_opacity=0.75)
    if not soil:
        return air.move_to(_pt(center))
    air.scale(0.8)
    block = Rectangle(width=width, height=0.34 * width, color=AMBIENT_GREEN, stroke_width=1.8, fill_color=AMBIENT_GREEN, fill_opacity=0.2)
    layers = [Line(LEFT * width / 2, RIGHT * width / 2, color=AMBIENT_GREEN, stroke_width=1.4).move_to(UP * y * width) for y in (0.06, -0.06)]
    return VGroup(air, VGroup(block, *layers)).arrange(DOWN, buff=0.06).move_to(_pt(center))


def _heat_pump(base, unit):
    """♻️ Outdoor heat-pump unit with its fan at the supplied physical metre."""
    return _scenery.outdoor_unit(base, unit)


METER_CASTS = {"strom": "shared-electricity-meter-run", "gas": "shared-gas-meter-run"}
#endregion


#region Flows and readouts
def _flow(path, color, rt, *, v=1.5, per_unit=1.5, color_end=None, radius=0.055):
    """💨 Particle stream along ``path`` whose pass count is a whole number, so consecutive plays loop without a jump."""
    length = max(0.4, path.get_arc_length())
    return flow_animation(
        [([path], color, color_end)], waves=max(2, round(length * per_unit)), radius=radius,
        cycles=max(1, round(v * rt / length)), streak=False,
    )


def _heat(spots, rt, r_max=0.45, color=P_ORANGE):
    """🌡️ Heat ripples that keep radiating for ``rt`` seconds."""
    return [ripples(spots, r_max=r_max, cycles=max(1.0, rt / 1.4), color=color)]


def _supply_flow(y, x0, x1, x_loss, kept, lost, counted, color_counted, color_other, rt, *, v=1.5, radius=0.055):
    """⛓️ One carrier's supply chain — ``kept`` particles reach the meter, ``lost`` ones dissipate at ``x_loss``.

    The upstream density is ``(kept + lost) / kept`` times the delivered density — exactly the factor ``f_P``
    of a carrier with an upstream chain; ``counted`` of the ``kept`` particles take the carrier colour.
    """
    total = kept + lost
    cycles = max(1, round(v * rt / (x1 - x0)))
    dots, meta, seen = VGroup(), [], 0
    for i in range(total):
        is_lost = (i + 1) * lost // total > i * lost // total
        if is_lost:
            colour = PRIM_VIOLET
        else:
            colour = color_counted if (seen + 1) * counted // max(1, kept) > seen * counted // max(1, kept) else color_other
            seen += 1
        dot = Dot(radius=radius, color=colour, stroke_width=0).set_fill(colour, opacity=0.0)
        dots.add(dot)
        meta.append((i, is_lost))

    def update(group, alpha):
        for dot, (i, is_lost) in zip(group, meta):
            t = (alpha * cycles + i / total) % 1.0
            x = x0 + (x1 - x0) * t
            opacity = min(1.0, t / 0.06)
            lift = 0.0
            if is_lost:
                spread = max(0.0, (x - x_loss) / 0.5)
                opacity *= max(0.0, 1.0 - spread)
                lift = spread * 0.3
            else:
                opacity *= min(1.0, (1.0 - t) / 0.06)
            dot.move_to(np.array([x, y + lift, 0.0]))
            dot.set_fill(opacity=0.92 * opacity)

    return UpdateFromAlphaFunc(dots, update, remover=True, rate_func=linear)


def _pipes(*paths):
    """🚰 Pipe bands under the particle streams."""
    return VGroup(*[p.copy().set_stroke(P_WHITE, width=6, opacity=0.2).set_fill(opacity=0) for p in paths])


def _count(tracker, at, color, *, digits=0, size=None, edge="center", prefix="", suffix=""):
    """🔢 Live number that counts up from its tracker, with its unit as ``suffix``."""
    return math_readout(lambda: prefix + label_number(tracker.get_value(), digits) + suffix, at, size=size or LABEL_FONT_SIZE,
                        color=color, edge=edge)


def _freeze(scene, readout, src, at, color, *, size=None, edge="center"):
    """🧊 Replace a live readout by the same label typeset once, ready to be morphed."""
    static = math_label(src, np.array(at, dtype=float), size=size or LABEL_FONT_SIZE, color=color, edge=edge)
    scene.remove(readout)
    scene.add(static)
    return static
#endregion


#region Bars
def _bar_rects(value, segments, x, base_y, *, width=0.62, unit=0.01, opacity=0.8):
    """📊 Stacked rectangles for ``value`` — segments fill bottom to top as the value grows."""
    remain, cursor, group = max(0.0, value), 0.0, VGroup()
    for amount, colour in segments:
        take = min(amount, remain)
        if take <= 1e-6:
            break
        h = take * unit
        group.add(Rectangle(width=width, height=h, color=colour, fill_color=colour, fill_opacity=opacity,
                            stroke_width=1.2).move_to(np.array([x, base_y + cursor + h / 2, 0.0])))
        cursor += h
        remain -= take
    return group


def _bar_mob(tracker, segments, x, base_y, *, width=0.62, unit=0.01):
    """📈 Stacked bar whose height follows ``tracker`` every frame."""
    return always_redraw(lambda: _bar_rects(tracker.get_value(), segments, x, base_y, width=width, unit=unit))


def _ghost(x, base_y, value, *, width=0.62, unit=0.01, color=P_WHITE):
    """👻 Dashed outline of a bar height — what the other plant would have reached."""
    box = Rectangle(width=width, height=value * unit, color=color, stroke_width=1.8).move_to(
        np.array([x, base_y + value * unit / 2, 0.0]))
    return DashedVMobject(box, num_dashes=28, dashed_ratio=0.5).set_stroke(opacity=0.7)


def _card(caption, value, color, *, width=None):
    """🪧 Fuse the named quantity and its typeset value into the shared window card."""
    heading = body_text(caption, font_size=LABEL_FONT_SIZE, color=P_WHITE)
    return window_card(heading, value, color=color, width=width)
#endregion


#region Pacing
def _say(scene, narration, key, caption, *beats, during=None, first=False):
    """🎞️ One clause, one idea — swap its subtitle in, play each ``(run_time, anims)`` reveal in turn, then hold the rest of the clause.

    ``anims`` may be a callable, built only when its reveal starts (for rings around parts that move in first);
    an empty list lets the picture run on until the word for the next reveal is spoken.

    ``first`` marks the beat's opening clause, whose caption is already on screen.
    """
    if not first:
        caption = swap_caption(scene, caption, subtitle_text(narration, key))
    spent = 0.3 if first else 0.0
    for run_time, anims in beats:
        played = [*(anims() if callable(anims) else anims), *(during(run_time) if during else [])]
        scene.play(*played, run_time=run_time) if played else scene.wait(run_time)
        spent += run_time
    hold_for(scene, narration, key, used=spent, during=during)
    return caption
#endregion

#endregion


#region Beat 1 – Drei Bilanzgrenzen

class Beat1_DreiBilanzgrenzen(Scene):
    NARRATION = [
        ("intro",
         "In this whole series it always came down to one decision: where do we draw the balance boundary?",
         "In dieser ganzen Serie kam es immer auf eine Entscheidung an: Wo ziehen wir die Bilanzgrenze?"),
        ("raum",
         "If we draw it around the room, we count the useful energy $Q_{h}$.",
         "Ziehen wir sie um den Raum, zählen wir die Nutzenergie $Q_{h}$."),
        ("heizwaerme",
         "That is the heat our balance demands for the room. The boiler supplies it through the pipes to the radiator.",
         "Das ist die Wärme, die unsere Bilanz für den Raum verlangt. Der Kessel liefert sie durch die Rohre bis zum Heizkörper."),
        ("gebaeude",
         "If we draw the boundary at the meter, around the whole building, we count the final energy $Q_{E}$.",
         "Ziehen wir die Grenze am Zähler, also um das ganze Gebäude, zählen wir die Endenergie $Q_{E}$."),
        ("verluste",
         "It also contains the system losses, because now the waste heat of the boiler is counted too.",
         "Darin stecken auch die Anlagenverluste, denn jetzt wird die Abwärme des Kessels mitgezählt."),
        ("quelle",
         "If we go even further, to the source, we count the primary energy $Q_{P}$.",
         "Gehen wir noch weiter, bis zur Quelle, zählen wir die Primärenergie $Q_{P}$."),
        ("gewinnung",
         "There everything starts with extraction: the fuel first has to be taken out of the ground.",
         "Dort beginnt alles mit der Gewinnung: Der Brennstoff muss erst aus dem Boden geholt werden."),
        ("umwandlung",
         "After that comes conversion. A plant turns it into the energy carrier that is delivered to us.",
         "Danach folgt die Umwandlung. Eine Anlage macht aus ihm den Energieträger, den wir geliefert bekommen."),
        ("transport",
         "Last comes the transport, through the pipe to our meter.",
         "Zuletzt kommt der Transport, durch die Leitung bis zu unserem Zähler."),
        ("geg",
         r"Only this boundary covers the whole way. That is why the Building Modernisation Act limits the primary energy demand, $Q_{P} = Q_{E} \cdot f_{P}$.",
         r"Erst diese Grenze erfasst den ganzen Weg. Deshalb begrenzt das Gebäudemodernisierungsgesetz den Primärenergiebedarf, $Q_{P} = Q_{E} \cdot f_{P}$."),
        ("vergleich",
         "The primary energy factor $f_{P}$ brings natural gas, electricity, wood and ambient heat onto one common scale.",
         "Der Primärenergiefaktor $f_{P}$ bringt dabei Erdgas, Strom, Holz und Umweltwärme auf einen gemeinsamen Maßstab."),
    ]
    TOPIC_ENDS = ("heizwaerme", "verluste", "transport")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Three system boundaries", "Drei Bilanzgrenzen"))
        din = _din_ref(_references.cite(("din-ts-18599-1", "energiearten")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        law_note = note_line(
            tr("Building Modernisation Act (GModG), version of 1 January 2027", "Gebäudemodernisierungsgesetz (GModG), Fassung ab 1. Januar 2027"),
            color=P_PRIMARY,
        )
        self.play(FadeIn(caption), run_time=0.3)

        G, S, HX = -1.15, 0.95, 0.75
        hs = _house(HX, G, S)
        inside = _furnish(hs, -0.45)
        peak = float(hs["roof_peak"][1])
        wall_r = HX + 1.8 * S
        annex_x = wall_r + 0.17
        # Grade sits on the outer underside of the floor slab — not on the inner floor line.
        ground_y = float(hs["floor"].get_bottom()[1])
        y_pipe, y_ground = G + 0.2, ground_y - 0.14
        meter_x = HX - 1.8 * S - 0.12

        ground = _ground(-2.2, 3.7, ground_y, 0.28)
        metre = room_metre(hs["w_height"] / 2)
        upstream_metre = 0.14
        inset = RoundedRectangle(corner_radius=0.06, width=3.35, height=1.15, color=P_PRIMARY, stroke_width=1.2)
        inset.move_to(np.array([-5.1, G + 0.45, 0.0]))
        inset_right = float(inset.get_right()[0])
        inset_label = body_text(tr("Upstream: separate scale", "Vorkette: eigener Maßstab"), font_size=LABEL_FONT_SIZE - 4, color=P_PRIMARY).move_to(np.array([-5.1, G - 0.42, 0.0]))
        annex = _outline(
            Line(np.array([wall_r, G + 0.95, 0.0]), np.array([wall_r + 1.05, G + 0.95, 0.0])),
            Line(np.array([wall_r + 1.05, G + 0.95, 0.0]), np.array([wall_r + 1.05, ground_y, 0.0])),
        )
        boiler = _boiler(np.array([annex_x, ground_y, 0.0]), metre)
        meter_spot = Square(side_length=0.5 * metre, stroke_width=0, fill_color=END_TXT, fill_opacity=1.0).move_to(np.array([meter_x, G + 0.16, 0.0]))
        lens = Square(side_length=0.8, color=END_TXT, stroke_width=_theme_module.CHROME_BORDER).move_to(np.array([meter_x - 0.77, 0.52, 0.0]))
        meter_glyph = Group(meter_spot, lens, fitted_staffage("shared-gas-meter-run", width=0.62, height=0.62, rate=1.0, loop=True).move_to(lens),
                            *[DashedLine(meter_spot.get_corner(small), lens.get_corner(big), color=END_TXT, stroke_width=1.4, stroke_opacity=0.6) for small, big in ((UL, DL), (UR, DR))])
        derrick = _derrick(np.array([-6.1, ground_y]), upstream_metre)
        plant = _power_plant(np.array([-4.45, ground_y]), upstream_metre)
        plant.shift(RIGHT * (inset_right - 0.04 - float(plant.get_right()[0])))
        pump = _pump(np.array([-2.85, y_pipe]), metre)
        names = [
            body_text(text, font_size=LABEL_FONT_SIZE, color=PRIM_VIOLET).move_to(np.array([x, G + y, 0.0]))
            for text, x, y in ((tr("Extraction", "Gewinnung"), -5.95, 1.27), (tr("Conversion", "Umwandlung"), -4.25, 1.27), ("Transport", -2.62, 0.6))
        ]
        loss_name = body_text(tr("System losses", "Anlagenverluste"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            np.array([5.1, G + 0.45, 0.0]))
        loss_arrow = Arrow(np.array([annex_x + 0.24, G + 0.45, 0.0]), np.array([3.95, G + 0.45, 0.0]), buff=0,
                           color=P_ORANGE, stroke_width=3, max_tip_length_to_length_ratio=0.25)

        meter_foot, boiler_foot = float(meter_spot.get_bottom()[1]), float(boiler.get_bottom()[1])
        path_well = Line(np.array([float(derrick.get_right()[0]), ground_y + 0.06, 0.0]), np.array([float(plant.get_left()[0]), ground_y + 0.06, 0.0]))
        path_up = _run([(inset_right, y_pipe, 0.0), (-2.05, y_pipe, 0.0), (-2.05, y_ground, 0.0), (meter_x - 0.05, y_ground, 0.0), (meter_x - 0.05, meter_foot, 0.0)])
        path_end = _run([(meter_x + 0.05, meter_foot, 0.0), (meter_x + 0.05, y_ground, 0.0), (annex_x + 0.05, y_ground, 0.0), (annex_x + 0.05, boiler_foot, 0.0)], 0.07)
        rad_x, y_slab = float(inside["radiator"].get_center()[0]), (G + ground_y) / 2
        path_use = _run([(annex_x - 0.05, boiler_foot, 0.0), (annex_x - 0.05, y_slab, 0.0), (rad_x, y_slab, 0.0), (rad_x, G + 0.06, 0.0)], 0.07)
        pipe_well, pipe_up, pipe_end, pipe_use = (_pipes(p) for p in (path_well, path_up, path_end, path_use))

        ring_room = _ring(HX - 1.8 * S + 0.12, wall_r - 0.12, G + 0.05, G + 2.4 * S - 0.06, NUTZ_BLUE)
        ring_house = _ring(meter_x - 0.17, wall_r + 1.17, G - 0.36, peak + 0.12, END_TXT)
        ring_source = _ring(-6.85, 3.8, G - 0.72, peak + 0.25, PRIM_VIOLET)

        def stage_card(caption_text, name, symbol, color, x, y):
            name_mob = body_text(name, font_size=LABEL_FONT_SIZE + 1, color=color)
            sym = math_label(symbol, size=BODY_FONT_SIZE, color=color)
            value = VGroup(name_mob, sym).arrange(RIGHT, buff=0.16)
            card = _card(caption_text, value, color, width=2.75)
            card.move_to(np.array([x, y, 0.0]))
            return {"card": card, "sym": sym}

        specs = ((tr("Room", "Raum"), tr("Useful energy", "Nutzenergie"), r"Q_{h}", NUTZ_BLUE), (tr("Meter", "Zähler"), tr("Final energy", "Endenergie"), r"Q_{E}", END_TXT),
                 (tr("Source", "Quelle"), tr("Primary energy", "Primärenergie"), r"Q_{P}", PRIM_VIOLET))
        cards = [stage_card(*spec, 5.45, 0.4) for spec in specs]

        active = []

        def during(rt):
            anims = []
            for make in active:
                anims.extend(make(rt))
            return anims

        def say(key, *beats, first=False):
            nonlocal caption
            caption = _say(self, self.NARRATION, key, caption, *beats, during=during, first=first)

        say("intro",
            (1.6, [Create(hs["group"]), Create(ground)]),
            (1.2, lambda: active.append(lambda rt: warmth(hs, rt, inside["warm"])) or [FadeIn(inside["group"])]), first=True)

        say("raum", (0.6, []), (1.2, [Create(ring_room)]), (1.0, [FadeIn(cards[0]["card"], shift=LEFT * 0.2)]))

        say("heizwaerme", (3.0, []),
            (1.0, lambda: active.append(lambda rt: _heat([warm_top(boiler)], rt, 0.24)) or [Create(annex), FadeIn(boiler)]),
            (1.0, lambda: active.append(lambda rt: [_flow(path_use, NUTZ_BLUE, rt, v=0.9, per_unit=3.0, radius=0.045)]) or [FadeIn(pipe_use)]))

        say("gebaeude",
            (1.0, [FadeOut(cards[0]["card"]), ring_room.animate.set_stroke(opacity=0.3)]),
            (1.4, lambda: active.append(lambda rt: [_flow(path_end, END_TXT, rt, v=1.4, per_unit=1.5, radius=0.045)]) or
             [Create(ring_house), FadeIn(meter_glyph), FadeIn(pipe_end)]),
            (0.6, []), (1.0, [FadeIn(cards[1]["card"], shift=LEFT * 0.2)]))

        say("verluste", (1.2, [FadeIn(loss_name), GrowArrow(loss_arrow)]))

        say("quelle",
            (1.0, [FadeOut(cards[1]["card"]), FadeOut(loss_name), FadeOut(loss_arrow), FadeOut(ring_room), FadeOut(ring_house)]),
            (1.4, [Create(ring_source), FadeIn(inset), FadeIn(inset_label), FadeIn(derrick)]),
            (1.0, [FadeIn(cards[2]["card"], shift=LEFT * 0.2)]))

        say("gewinnung", (0.6, []), (1.2, [FadeIn(names[0])]))

        active.append(lambda rt: _heat([warm_top(plant)], rt, 0.26))
        active.append(lambda rt: [_flow(path_well, PRIM_VIOLET, rt, v=0.9, per_unit=3.0, radius=0.035)])
        say("umwandlung", (1.2, [FadeIn(plant), FadeIn(names[1]), FadeIn(pipe_well)]))

        active.append(lambda rt: [_flow(path_up, PRIM_VIOLET, rt, v=1.5, per_unit=1.8, radius=0.045)])
        say("transport", (1.2, [FadeIn(pump), FadeIn(names[2]), FadeIn(pipe_up)]))

        active.clear()
        row_cards = [stage_card(*spec, x, 0.7) for spec, x in zip(specs, (-4.0, 0.0, 4.0))]
        hops = [
            Arrow(np.array([x0, 0.7, 0.0]), np.array([x1, 0.7, 0.0]), buff=0, color=P_WHITE, stroke_width=3,
                  max_tip_length_to_length_ratio=0.3)
            for x0, x1 in ((-2.55, -1.45), (1.45, 2.55))
        ]
        hop_names = VGroup(
            math_label(tr(r"\text{Plant}\;e_{E}", r"\text{Anlage}\;e_{E}"), np.array([-2.05, 1.22, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY),
            math_label(r"f_{P}", np.array([2.0, 1.1, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW),
        )
        row, box, items = math_panel([
            ("qp", r"Q_{P}", PRIM_VIOLET), ("eq", "=", P_WHITE),
            ("qe", r"Q_{E}", END_TXT), ("dot", r"\cdot", P_WHITE),
            ("fp", r"f_{P}", P_YELLOW), ("cap", tr(r"\;\text{← limited by law}", r"\;\text{← gesetzlich begrenzt}"), P_PRIMARY),
        ])
        rings = {}
        scenery = (hs["group"], ground, inside["group"], annex, boiler, pipe_end, pipe_use, pipe_well, meter_glyph, inset, inset_label, derrick, plant, pump, pipe_up, ring_source,
                   cards[2]["card"], *names)
        say("geg",
            (1.0, [FadeOut(m) for m in scenery]),
            (1.6, [FadeIn(rc["card"]) for rc in row_cards] + [GrowArrow(h) for h in hops] + [FadeIn(hop_names)]),
            (0.6, []), (1.0, [FadeIn(law_note)]), (1.0, []),
            (1.4, [Create(box), FadeIn(items["eq"]), FadeIn(items["dot"]), FadeIn(items["cap"]),
                   in_place(stage.transition("demand.primary-energy.boundaries.symbol-qp-into-formula", source=row_cards[2]["sym"], target=items["qp"])),
                   in_place(stage.transition("demand.primary-energy.boundaries.symbol-qe-into-formula", source=row_cards[1]["sym"], target=items["qe"])),
                   FadeIn(items["fp"], shift=UP * 0.2)]),
            (0.8, lambda: [Create(rings.setdefault("p", highlight_param(items, "qp", color=P_YELLOW)))]))

        carriers = [chip(text, colour, font_size=BODY_FONT_SIZE) for text, colour in (
            (tr("Natural gas", "Erdgas"), GAS_AMBER), (tr("Electricity", "Strom"), P_YELLOW), (tr("Wood", "Holz"), WOOD_BROWN), (tr("Ambient heat", "Umweltwärme"), AMBIENT_GREEN))]
        VGroup(*carriers).arrange(RIGHT, buff=0.7).move_to(np.array([0.0, 1.35, 0.0]))
        scale_name = VGroup(body_text(tr("one common scale:", "ein gemeinsamer Maßstab:"), font_size=BODY_FONT_SIZE, color=P_WHITE), body_text(tr("primary energy", "Primärenergie"), font_size=BODY_FONT_SIZE, color=PRIM_VIOLET),
                            math_label(r"Q_{P}", size=BODY_FONT_SIZE, color=PRIM_VIOLET)).arrange(RIGHT, buff=0.18)
        scale_box = window_card(None, scale_name, color=PRIM_VIOLET, width=VGroup(*carriers).width, height=0.7).move_to(np.array([0.0, -0.45, 0.0]))
        lanes = [Arrow(c.get_bottom(), np.array([c.get_x(), scale_box.get_top()[1], 0.0]), buff=0.1, color=c[0].get_stroke_color(), stroke_width=3, tip_length=0.16, max_tip_length_to_length_ratio=1.0) for c in carriers]
        lane_tags = [math_label(r"\cdot f_{P}", lane.get_center() + RIGHT * 0.38, size=LABEL_FONT_SIZE, color=P_YELLOW) for lane in lanes]
        say("vergleich",
            (1.0, [FadeOut(rc["card"]) for rc in row_cards] + [FadeOut(h) for h in hops] + [FadeOut(hop_names),
                                                                                         FadeOut(rings["p"])]),
            (0.8, []), (2.4, [LaggedStart(*[FadeIn(c, shift=UP * 0.15) for c in carriers], lag_ratio=0.45)]),
            (1.6, [*[GrowArrow(lane) for lane in lanes], *[FadeIn(tag) for tag in lane_tags], FadeIn(scale_box), Indicate(items["fp"], color=P_WHITE, scale_factor=1.0)]))

        self.play(FadeOut(caption), FadeOut(box), FadeOut(row), FadeOut(law_note), *[FadeOut(c) for c in (*carriers, *lanes, *lane_tags, scale_box)], run_time=0.6)
        self.wait(0.4)

#endregion


#region Beat 2 – Der Primärenergiefaktor

class Beat2_Primaerenergiefaktor(Scene):
    NARRATION = [
        ("intro",
         "So the step from final energy to primary energy is a multiplication: we take $Q_{E}$ times $f_{P}$ and get $Q_{P}$.",
         "Der Schritt von der Endenergie zur Primärenergie ist also eine Multiplikation: Wir nehmen $Q_{E}$ mal $f_{P}$ und erhalten $Q_{P}$."),
        ("zahl",
         "For every energy carrier there is a number of its own for this, the primary energy factor $f_{P}$.",
         "Für jeden Energieträger gibt es dafür eine eigene Zahl, den Primärenergiefaktor $f_{P}$."),
        ("bezug",
         "It says how many kilowatt-hours of primary energy one kilowatt-hour of final energy needs. That is why it is dimensionless.",
         "Er sagt, wie viele Kilowattstunden Primärenergie eine Kilowattstunde Endenergie braucht. Deshalb ist er dimensionslos."),
        ("strom",
         "Among the energy carriers in the household, grid electricity has the highest factor, namely $f_{P} = 1.5$.",
         "Unter den Energieträgern im Haushalt hat Netzstrom den höchsten Faktor, nämlich $f_{P} = 1{,}5$."),
        ("strom_mix",
         "The reason is the generation mix, which still contains a fossil share.",
         "Das liegt am Erzeugungsmix, in dem noch ein fossiler Anteil steckt."),
        ("strom_geg",
         "This value is laid down in law, in Annex 4 of the Building Modernisation Act.",
         "Festgelegt ist dieser Wert im Gesetz, in Anlage 4 des Gebäudemodernisierungsgesetzes."),
        ("gas",
         "Gas and oil, by contrast, are only just above one, at $f_{P} = 1.1$.",
         "Gas und Öl liegen dagegen nur knapp über eins, bei $f_{P} = 1{,}1$."),
        ("gas_kette",
         "The fuel itself is fossil, but only a small share is added for the upstream chain.",
         "Der Brennstoff selbst ist zwar fossil, aber für die Vorkette kommt nur ein kleiner Anteil dazu."),
        ("holz",
         "For wood the factor lies below one, at $f_{P} = 0.7$.",
         "Bei Holz liegt der Faktor unter eins, bei $f_{P} = 0{,}7$."),
        ("holz_rest",
         "Wood does grow back, and still the act does not count it as zero.",
         "Holz wächst zwar nach, trotzdem zählt es im Gesetz nicht als null."),
        ("umwelt",
         "Only the renewable ambient heat from air or ground counts as zero, $f_{P} = 0$.",
         "Als null zählt erst die erneuerbare Umweltwärme aus Luft oder Erdreich, $f_{P} = 0$."),
        ("erneuerbar",
         "So the smaller the factor, the less primary energy counts for the same final energy.",
         "Je kleiner der Faktor ist, desto weniger Primärenergie zählt also für dieselbe Endenergie."),
        ("rechenwert",
         "The factors are defined calculation values and not measurements of single deliveries.",
         "Dabei sind die Faktoren festgelegte Rechenwerte und keine Messgrößen einzelner Lieferungen."),
    ]
    TOPIC_ENDS = ("bezug", "strom_geg", "gas_kette", "umwelt")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The primary energy factor", "Der Primärenergiefaktor"))
        din = _din_ref(_references.cite(("gmodg", "p22")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        X_NAME, X_SRC, X_START, X_METER, X_BAR, UNIT_LEN = -3.7, -3.1, -2.6, 0.25, 1.2, 1.8
        X_LOSS, V, ICON, BAR_H = -1.8, 1.5, 0.74, 0.5
        rows = [
            ("strom", tr("Grid electricity", "Strom, netzbezogen"), F_P_STROM, P_YELLOW, 0.98),
            ("gas", tr("Natural gas / fuel oil", "Erdgas / Heizöl"), F_P_GAS, GAS_AMBER, 0.14),
            ("holz", tr("Wood", "Holz"), F_P_HOLZ, WOOD_BROWN, -0.70),
            ("umwelt", tr("Ambient heat", "Umweltwärme"), F_P_UMWELT, AMBIENT_GREEN, -1.54),
        ]
        FP = {k: f for k, n, f, c, y in rows}
        COL = {k: c for k, n, f, c, y in rows}
        YS = {k: y for k, n, f, c, y in rows}

        def source_glyph(key, y):
            if key == "strom":
                return fitted_staffage("shared-diesel-generator-rated", width=ICON, height=ICON).move_to(np.array([X_SRC, y, 0.0]))
            if key == "gas":
                return _flame(np.array([X_SRC, y, 0.0]), ICON, color=GAS_AMBER)
            if key == "holz":
                return _tree(np.array([X_SRC, y - ICON / 2, 0.0]), ICON)
            return _ambient(np.array([X_SRC, y, 0.0]), 0.8, soil=True)

        names = {k: body_text(n, font_size=LABEL_FONT_SIZE + 1, color=c).move_to(np.array([X_NAME - 1.4, y, 0.0]))
                 .align_to(np.array([X_NAME, y, 0.0]), RIGHT) for k, n, f, c, y in rows}
        glyphs = {k: source_glyph(k, y) for k, n, f, c, y in rows}
        meters = {k: fitted_staffage(METER_CASTS[k], width=0.58, height=0.64, rate=1.0, loop=True).move_to(np.array([X_METER + 0.28, y, 0.0])) for k, n, f, c, y in rows if k in METER_CASTS}
        rails = {k: Line(np.array([X_START, y, 0.0]), np.array([X_METER, y, 0.0]), color=P_WHITE, stroke_width=6,
                         stroke_opacity=0.2) for k, n, f, c, y in rows}
        ref_line = DashedLine(np.array([X_BAR + UNIT_LEN, -1.9, 0.0]), np.array([X_BAR + UNIT_LEN, 1.42, 0.0]),
                              color=P_WHITE, stroke_width=1.8, stroke_opacity=0.6)
        ref_label = math_label(r"Q_{E}=1\,\mathrm{kWh}", np.array([X_BAR + UNIT_LEN - 0.1, 1.5, 0.0]),
                               size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right")
        bar_axis = Line(np.array([X_BAR, -1.9, 0.0]), np.array([X_BAR, 1.42, 0.0]), color=P_WHITE, stroke_width=2,
                        stroke_opacity=0.5)

        def chain_marks(key):
            f, y = FP[key], YS[key]
            at = np.array([X_BAR + (1.0 + f) / 2 * UNIT_LEN, y, 0.0])
            box = DashedVMobject(Rectangle(width=(f - 1.0) * UNIT_LEN + 0.14, height=BAR_H + 0.2, color=PRIM_VIOLET,
                                           stroke_width=2.2).move_to(at), num_dashes=24, dashed_ratio=0.55)
            tag = body_text(tr("Upstream chain", "Vorkette"), font_size=LABEL_FONT_SIZE, color=PRIM_VIOLET)
            tag.move_to(np.array([X_BAR + f * UNIT_LEN + 1.25, y, 0.0]), aligned_edge=LEFT)
            return VGroup(box, tag)

        fixed_tag = body_text(tr("set by law (Annex 4)", "gesetzlich festgelegt (Anlage 4)"), font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY)
        fixed_tag.move_to(np.array([X_NAME + 0.35, YS["strom"] - 0.48, 0.0]))

        trackers = {k: ValueTracker(0.0) for k in FP}

        def factor_bar(key, y, colour):
            tracker = trackers[key]

            def build():
                v = max(0.0, tracker.get_value())
                group = VGroup()
                for lo, hi, fill in ((0.0, min(v, 1.0), colour), (1.0, v, PRIM_VIOLET)):
                    if hi - lo > 0.004:
                        group.add(Rectangle(width=(hi - lo) * UNIT_LEN, height=BAR_H, color=fill, fill_color=fill,
                                            fill_opacity=0.78, stroke_width=1.2).move_to(
                            np.array([X_BAR + (lo + hi) / 2 * UNIT_LEN, y, 0.0])))
                return group
            return always_redraw(build)

        bars = {k: factor_bar(k, y, c) for k, n, f, c, y in rows}
        reads = {
            k: math_label(rf"f_{{P}}={label_number(f, 1)}", np.array([X_BAR + max(f, 1.0) * UNIT_LEN + 0.22, y - 0.1, 0.0]),
                          size=BODY_FONT_SIZE, color=c, edge="left")
            for k, n, f, c, y in rows
        }
        renewable = {}
        for k, n, f, c, y in rows:
            if f == 0.0:
                rest = Rectangle(width=(1.0 - f) * UNIT_LEN, height=BAR_H, color=AMBIENT_GREEN, stroke_width=1.8)
                rest.move_to(np.array([X_BAR + (f + 1.0) / 2 * UNIT_LEN, y, 0.0]))
                rest = DashedVMobject(rest, num_dashes=22, dashed_ratio=0.55)
                tag = body_text(tr("renewable", "erneuerbar"), font_size=LABEL_FONT_SIZE - 2, color=AMBIENT_GREEN)
                tag.move_to(np.array([X_BAR + (f + 1.0) / 2 * UNIT_LEN, y, 0.0]))
                renewable[k] = VGroup(rest, tag)

        def supply(key, rt):
            kept, lost = 20, int(round(20 * max(0.0, FP[key] - 1.0)))
            counted = int(round(20 * min(FP[key], 1.0)))
            return _supply_flow(YS[key], X_START, X_METER, X_LOSS, kept, lost, counted, COL[key], AMBIENT_GREEN if FP[key] == 0.0 else COL[key], rt,
                                v=V)

        def lane(key):
            return [FadeIn(names[key]), FadeIn(glyphs[key]), FadeIn(rails[key]), *([FadeIn(meters[key])] if key in meters else [])]

        def supplied(key):
            active.append(lambda rt: supply(key, rt))
            return lane(key)

        def unlane(key):
            return [FadeOut(rails[key]), *([FadeOut(meters[key])] if key in meters else [])]

        def grow(key):
            self.add(bars[key])
            return [trackers[key].animate.set_value(FP[key])]

        active = []

        def during(rt):
            return [make(rt) for make in active]

        def say(key, *beats, first=False):
            nonlocal caption
            caption = _say(self, self.NARRATION, key, caption, *beats, during=during, first=first)

        row, items = math_row([
            ("qp", r"Q_{P}", PRIM_VIOLET), ("eq", "=", P_WHITE),
            ("qe", r"Q_{E}", END_TXT), ("dot", r"\cdot", P_WHITE),
            ("fp", r"f_{P}", P_YELLOW),
        ], font_size=BODY_FONT_SIZE + 4)
        row.move_to(np.array([0.0, 2.2, 0.0]))
        ring_fp = highlight_param(items, "fp", color=P_YELLOW)

        sample_one = Rectangle(width=UNIT_LEN, height=0.44, color=END_TXT, stroke_width=1.2, fill_color=END_TXT, fill_opacity=0.78).move_to(
            np.array([X_BAR + UNIT_LEN / 2, 0.95, 0.0]))
        sample_all = VGroup(
            Rectangle(width=UNIT_LEN, height=0.44, color=PRIM_VIOLET, stroke_width=1.2, fill_color=PRIM_VIOLET, fill_opacity=0.45).move_to(np.array([X_BAR + UNIT_LEN / 2, -0.35, 0.0])),
            DashedVMobject(Rectangle(width=0.5 * UNIT_LEN, height=0.44, color=PRIM_VIOLET, stroke_width=2.0).move_to(np.array([X_BAR + 1.25 * UNIT_LEN, -0.35, 0.0])), num_dashes=24, dashed_ratio=0.55))
        sample_names = VGroup(*[body_text(text, font_size=BODY_FONT_SIZE, color=colour).move_to(np.array([X_BAR - 0.3, y, 0.0]), aligned_edge=RIGHT) for text, colour, y in (
            (tr("Final energy at the meter", "Endenergie am Zähler"), END_TXT, 0.95), (tr("Primary energy at the source", "Primärenergie an der Quelle"), PRIM_VIOLET, -0.35))])
        sample_read = math_label(r"f_{P}\,\mathrm{kWh}", np.array([X_BAR + 1.5 * UNIT_LEN + 0.25, -0.43, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW, edge="left")
        sample_arrow = Arrow(np.array([X_BAR + UNIT_LEN / 2, 0.66, 0.0]), np.array([X_BAR + UNIT_LEN / 2, -0.06, 0.0]), buff=0, color=P_YELLOW, stroke_width=3, max_tip_length_to_length_ratio=0.25)
        sample_factor = math_label(r"\cdot\,f_{P}", np.array([X_BAR + UNIT_LEN / 2 + 0.18, 0.24, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW, edge="left")
        sample = VGroup(sample_one, sample_all, sample_names, sample_read, sample_arrow, sample_factor)
        carriers = VGroup(*[VGroup(body_text(name, font_size=BODY_FONT_SIZE, color=colour), math_label(r"f_{P}=\,?", size=BODY_FONT_SIZE, color=colour)).arrange(DOWN, buff=0.16)
                            for _, name, _, colour, _ in rows])
        for carrier, x in zip(carriers, (-4.8, -1.6, 1.6, 4.8)):
            carrier.move_to(np.array([x, -1.65, 0.0]))
            carrier[1].set_y(-1.86)

        say("intro",
            (1.2, [FadeIn(items["qe"], shift=UP * 0.15), GrowFromEdge(sample_one, LEFT), FadeIn(sample_names[0])]),
            (3.1, []), (1.2, [FadeIn(items["dot"]), FadeIn(items["fp"], shift=UP * 0.15), GrowArrow(sample_arrow), FadeIn(sample_factor)]), (0.3, []),
            (1.4, [FadeIn(items["eq"]), FadeIn(items["qp"], shift=UP * 0.15), GrowFromEdge(sample_all, LEFT), FadeIn(sample_names[1])]), first=True)

        say("zahl",
            (0.8, [Create(ring_fp)]),
            (2.4, [LaggedStart(*[FadeIn(carrier, shift=UP * 0.15) for carrier in carriers], lag_ratio=0.5)]))

        say("bezug", (0.6, [FadeOut(carriers), FadeOut(ring_fp)]), (1.4, [Create(bar_axis), Create(ref_line), FadeIn(ref_label)]), (1.0, [FadeIn(sample_read)]))

        say("strom", (0.6, [FadeOut(sample)]), (1.2, lambda: supplied("strom")), (1.4, []), (1.8, lambda: grow("strom")), (0.4, []), (0.5, [FadeIn(reads["strom"])]))

        marks = chain_marks("strom")
        say("strom_mix", (1.2, []), (1.4, [Create(marks[0]), FadeIn(marks[1])]))

        active.clear()
        say("strom_geg",
            (1.0, [*unlane("strom"), FadeOut(marks)]),
            (0.8, []), (1.2, [FadeIn(fixed_tag)]))

        say("gas",
            (0.4, [FadeOut(fixed_tag)]), (1.0, lambda: supplied("gas")),
            (0.2, []), (1.4, lambda: grow("gas")), (0.8, []), (0.5, [FadeIn(reads["gas"])]))

        marks = chain_marks("gas")
        say("gas_kette", (2.0, []), (1.4, [Create(marks[0]), FadeIn(marks[1])]))

        active.clear()
        active.append(lambda rt: supply("holz", rt))
        say("holz",
            (1.0, [*unlane("gas"), FadeOut(marks)] + lane("holz")),
            (0.4, []), (1.2, lambda: grow("holz")), (0.9, []), (0.5, [FadeIn(reads["holz"])]))

        fixed_again = fixed_tag.copy().move_to(np.array([X_NAME + 0.1, YS["holz"] - 0.48, 0.0]), aligned_edge=RIGHT)
        say("holz_rest", (2.0, []), (1.2, lambda: [FadeIn(fixed_again), border_pulse(bars["holz"][0])]))

        active.clear()
        active.append(lambda rt: supply("umwelt", rt))
        say("umwelt",
            (0.4, [FadeOut(fixed_again)]), (1.0, unlane("holz") + lane("umwelt")),
            (1.2, []), (1.2, lambda: grow("umwelt") + [FadeIn(renewable["umwelt"])]), (1.8, []), (0.5, [FadeIn(reads["umwelt"])]))

        active.clear()
        row2, box2, items2 = math_panel([
            ("qp", r"Q_{P}", PRIM_VIOLET), ("eq", "=", P_WHITE),
            ("qe", r"Q_{E}", END_TXT), ("dot", r"\cdot", P_WHITE),
            ("fp", r"f_{P}", P_YELLOW), ("unit", tr(r"\quad\text{with}\;Q\;\text{in}\;\mathrm{kWh/(m^{2}\,a)}", r"\quad\text{mit}\;Q\;\text{in}\;\mathrm{kWh/(m^{2}\,a)}"), P_PRIMARY),
        ], size=FORMULA_FONT_SIZE - 6)
        VGroup(row2, box2).shift(UP * (2.35 - float(box2.get_center()[1])))
        say("erneuerbar",
            (1.0, unlane("umwelt")),
            (1.4, [Create(box2), *[in_place(stage.transition(f"demand.primary-energy.factor.formula-{k}-to-non-renewable", source=items[k], target=items2[k])) for k in ("qp", "eq", "qe", "dot", "fp")],
                   FadeIn(items2["unit"]), Indicate(VGroup(*reads.values()), color=P_WHITE, scale_factor=1.0)]))

        note = _math_note(tr(r"f_{P}\;\text{per Annex 4: dimensionless — a defined calculation value}", r"f_{P}\;\text{nach Anlage 4: dimensionslos — ein festgelegter Rechenwert}")).shift(DOWN * (_manim_module.NOTE_BAND_Y + 2.3))
        ring = highlight_param(items2, "fp", color=P_YELLOW)
        say("rechenwert", (1.2, [FadeIn(note), Create(ring)]))

        self.play(
            FadeOut(caption), FadeOut(ring), FadeOut(box2), FadeOut(row2), FadeOut(note),
            FadeOut(VGroup(*names.values())), FadeOut(VGroup(*glyphs.values())),
            FadeOut(bar_axis), FadeOut(ref_line), FadeOut(ref_label),
            *[FadeOut(m) for m in list(bars.values()) + list(reads.values()) + list(renewable.values())],
            run_time=0.6,
        )
        self.wait(0.4)

#endregion


#region Beat 3 – Ein Gebäude, zwei Anlagen

G3, S3, U3 = -0.90, 0.70, 0.0125


def _plant_panel(px, kind):
    """🏗️ One house on one plant — a wall-hung boiler inside or a heat pump outside its wall — with bars at the three boundaries and the ``f_P`` gauge.

    Everything sits on the same ground line, so the two panels read as columns that can be compared by eye.
    """
    gas = kind == "gas"
    house_x = px + 1.49
    hs = _house(house_x, G3, S3)
    metre = room_metre(hs["w_height"] / 2)
    wall_out = house_x + 1.8 * S3
    xs = {"h": px + 3.62, "plant": float(hs["x_r"]) - 0.32 * metre if gas else wall_out + 0.24, "e": px + 4.85, "q": px + 6.02}
    # Grade on the outer underside of the floor slab — not the inner floor line.
    ground_y = float(hs["floor"].get_bottom()[1])
    y_b = ground_y - 0.22
    inside = _furnish(hs, -0.2)
    rad_x = float(inside["radiator"].get_center()[0])
    colour = GAS_AMBER if gas else AMBIENT_GREEN
    head = body_text(tr("Gas boiler", "Gaskessel") if gas else tr("Heat pump", "Wärmepumpe"), font_size=BODY_FONT_SIZE, color=colour)
    head.move_to(np.array([house_x, float(hs["roof_peak"][1]) + 0.32, 0.0]))
    if gas:
        plant = _boiler(np.array([xs["plant"], G3, 0.0]), metre)
    else:
        plant = _heat_pump(np.array([xs["plant"], ground_y + 0.01, 0.0]), metre)
    meter_glyph = fitted_staffage("shared-gas-meter-run" if gas else "shared-electricity-meter-run", width=0.2, height=0.24, rate=1.0, loop=True).move_to(np.array([wall_out + 0.11, ground_y + 0.12 if gas else G3 + 1.6 * metre, 0.0]))
    meter_x, feed = wall_out + 0.11, VGroup()
    y_slab = (G3 + ground_y) / 2
    if gas:
        inlet, outlet = plant.get_bottom() + RIGHT * 0.1 * metre, plant.get_bottom() + LEFT * 0.1 * metre
        p_end = _run([(px + 6.6, y_b, 0.0), (meter_x, y_b, 0.0), (meter_x, inlet[1] - 0.06, 0.0), (inlet[0], inlet[1] - 0.06, 0.0), tuple(inlet)], 0.04)
        p_use = _run([tuple(outlet), (outlet[0], y_slab, 0.0), (rad_x, y_slab, 0.0), (rad_x, G3 + 0.05, 0.0)], 0.05)
    else:
        p_end = _run([(px + 6.6, y_b, 0.0), (wall_out + 0.06, y_b, 0.0), (wall_out + 0.06, float(meter_glyph.get_bottom()[1]), 0.0)], 0.1)
        feed = _run([(wall_out + 0.17, float(meter_glyph.get_bottom()[1]), 0.0), (wall_out + 0.17, float(plant.get_top()[1]), 0.0)])
        p_use = _run([(float(plant.get_left()[0]), y_slab, 0.0), (rad_x, y_slab, 0.0), (rad_x, G3 + 0.05, 0.0)], 0.05)
    source = None if gas else _ambient(np.array([wall_out + 0.33, 1.12, 0.0]), 0.4)
    trackers = {k: ValueTracker(0.0) for k in ("h", "e", "q")}
    plain = [(Q_NUTZ, NUTZ_BLUE)]
    split = [(Q_POWER_SHARE, P_YELLOW), (Q_AMBIENT_WP, AMBIENT_GREEN)]
    wp_end = [(Q_POWER_SHARE, P_YELLOW), (Q_END_WP - Q_POWER_SHARE, P_ORANGE)]
    stacks = {
        "e": [(Q_NUTZ, NUTZ_BLUE), (Q_LOSS_GAS, P_ORANGE)] if gas else wp_end,
        "q": [(Q_NUTZ, NUTZ_BLUE), (Q_LOSS_GAS, P_ORANGE), (Q_CHAIN_GAS, PRIM_VIOLET)] if gas
        else [*wp_end, (Q_CHAIN_WP, PRIM_VIOLET)],
    }
    bars = {"h": _bar_mob(trackers["h"], plain, xs["h"], G3, unit=U3),
            "e": _bar_mob(trackers["e"], stacks["e"], xs["e"], G3, unit=U3),
            "q": _bar_mob(trackers["q"], stacks["q"], xs["q"], G3, unit=U3)}
    stage = {"h": (r"Q_{h}", NUTZ_BLUE), "e": (r"Q_{E}", END_TXT), "q": (r"Q_{P}", PRIM_VIOLET)}

    def top(key):
        return G3 + max(0.0, trackers[key].get_value()) * U3

    reads = {}
    for key, (symbol, tint) in stage.items():
        reads[key] = {
            "num": math_readout(lambda t=trackers[key]: label_number(t.get_value()),
                                lambda k=key: np.array([xs[k], top(k) + 0.2, 0.0]),
                                size=LABEL_FONT_SIZE, color=tint, edge="center"),
            "sym": math_readout(lambda s=symbol: s, lambda k=key: np.array([xs[k], top(k) + 0.58, 0.0]),
                                size=LABEL_FONT_SIZE, color=tint, edge="center"),
        }

    kinds = {key: body_text(word, font_size=0.88 * (LABEL_FONT_SIZE - 3), color=stage[key][1]).move_to(np.array([xs[key] + dx, ground_y - 0.55, 0.0]))
             for key, word, dx in (("h", tr("Useful energy", "Nutzenergie"), -0.08), ("e", tr("Final energy", "Endenergie"), -0.08),
                                   ("q", tr("Primary energy", "Primärenergie"), 0.04))}
    gauge = meter("f", length=1.6, thickness=0.26, color=P_YELLOW, vertical=False)
    gauge["group"].remove(gauge["label"])
    gauge["group"].move_to(np.array([house_x, 0.0, 0.0]))
    share = ValueTracker(0.0)
    bind_meter(gauge, share)
    tick = Line(gauge["track"].get_top() + DOWN * 0.04, gauge["track"].get_bottom() + UP * 0.04,
                color=P_WHITE, stroke_width=1.6, stroke_opacity=0.7)
    gauge_read = math_label(rf"f_{{P}}={label_number(F_P_GAS if gas else F_P_STROM, 1)}", np.array([house_x, 0.36, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW)
    use = Q_PRIM_GAS if gas else Q_PRIM_WP
    ratio = math_label(rf"e_{{P}}=\frac{{{use}}}{{{Q_NUTZ}}}={label_number(use / Q_NUTZ, 2)}",
                       np.array([house_x, -0.62, 0.0]), size=BODY_FONT_SIZE, color=PRIM_VIOLET)
    return {
        "kind": kind, "xs": xs, "y_b": y_b, "hs": hs, "inside": inside, "ground": _ground(px, px + 6.6, ground_y, 0.36),
        "head": head, "plant": plant, "meter": meter_glyph, "source": source, "ratio": ratio,
        "paths": {"end": p_end, "use": p_use}, "pipes": {"end": VGroup(_pipes(p_end), _pipes(feed)), "use": _pipes(p_use)},
        "trackers": trackers, "bars": bars, "reads": reads, "split": split, "plain": plain, "stacks": stacks,
        "gauge": gauge, "tick": tick, "share": share, "gauge_read": gauge_read, "colour": colour,
        "kinds": kinds, "static": {},
    }


class Beat3_Rechenbeispiel(Scene):
    NARRATION = [
        ("intro",
         "Let us now calculate the whole chain for one building, once with a gas boiler and once with a heat pump.",
         "Rechnen wir die ganze Kette nun an einem Gebäude durch, einmal mit Gaskessel und einmal mit Wärmepumpe."),
        ("nutz",
         r"In both cases the rooms need the same $100\,\mathrm{kWh/(m^2\,a)}$ of useful energy $Q_{h}$ as in the last chapter.",
         r"In beiden Fällen brauchen die Räume dieselben $100\,\mathrm{kWh/(m^2\,a)}$ Nutzenergie $Q_{h}$ wie im letzten Kapitel."),
        ("anlage",
         "Only the system turns this into the final energy $Q_{E}$, and here the paths divide.",
         "Daraus macht erst die Anlage die Endenergie $Q_{E}$, und hier trennen sich die Wege."),
        ("end_gas",
         r"For this the gas boiler takes in $125\,\mathrm{kWh/(m^2\,a)}$.",
         r"Der Gaskessel nimmt dafür $125\,\mathrm{kWh/(m^2\,a)}$ auf."),
        ("end_wp",
         r"The heat pump gets by with $31\,\mathrm{kWh/(m^2\,a)}$ of electricity as final energy.",
         r"Der Wärmepumpe genügen $31\,\mathrm{kWh/(m^2\,a)}$ Strom als Endenergie."),
        ("end_umwelt",
         r"For of the useful energy the ambient heat of the air supplies $74\,\mathrm{kWh/(m^2\,a)}$ for free. Only $26$ of it come from the electricity.",
         r"Denn von der Nutzenergie liefert die Umweltwärme der Luft $74\,\mathrm{kWh/(m^2\,a)}$ kostenlos. Nur $26$ davon gehen auf den Strom zurück."),
        ("end_rest",
         r"The remaining $5\,\mathrm{kWh/(m^2\,a)}$ of electricity cover the losses of emission, distribution and storage.",
         r"Die übrigen $5\,\mathrm{kWh/(m^2\,a)}$ Strom decken die Verluste von Übergabe, Verteilung und Speicherung."),
        ("prim",
         "With the factors $f_{P}$ we now get from final energy to primary energy.",
         "Von der Endenergie kommen wir jetzt mit den Faktoren $f_{P}$ zur Primärenergie."),
        ("prim_gas",
         "We multiply gas by $f_{P} = 1.1$, so the bar grows only a little.",
         "Gas multiplizieren wir mit $f_{P} = 1{,}1$, der Balken wächst also nur wenig."),
        ("prim_wp",
         "We multiply electricity by $f_{P} = 1.5$, here it grows clearly more.",
         "Strom multiplizieren wir mit $f_{P} = 1{,}5$, hier wächst er deutlich stärker."),
        ("ergebnis",
         r"In the end it is $138$ against $47\,\mathrm{kWh/(m^2\,a)}$ of primary energy $Q_{P}$.",
         r"Am Ende stehen $138$ gegen $47\,\mathrm{kWh/(m^2\,a)}$ Primärenergie $Q_{P}$."),
        ("hoeher",
         "The factor for electricity is higher, and yet the heat pump ends up far below.",
         "Der Faktor für Strom ist zwar höher, und trotzdem liegt die Wärmepumpe weit darunter."),
        ("warum",
         "The reason is the final energy this factor is applied to. It was already about three quarters smaller before.",
         "Das liegt an der Endenergie, auf die dieser Faktor trifft. Sie war schon vorher rund drei Viertel kleiner."),
        ("anlagenzahl",
         r"Primary energy over useful energy is the primary-energy expenditure figure $e_{P} = e_{E}\cdot f_{P}$: $1.38$ for the gas boiler and $0.47$ for the heat pump.",
         r"Primärenergie durch Nutzenergie ergibt die Aufwandszahl $e_{P} = e_{E}\cdot f_{P}$: $1{,}38$ beim Gaskessel und $0{,}47$ bei der Wärmepumpe."),
        ("effizienz",
         "In the calculation below we see it once more: efficiency beats the factor.",
         "In der Rechnung darunter sehen wir es noch einmal: Effizienz schlägt den Faktor."),
    ]
    TOPIC_ENDS = ("anlage", "end_rest", "prim_wp", "warum")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("One building, two systems", "Ein Gebäude, zwei Anlagen"))
        din = _din_ref(_references.cite(("gmodg", "p20-22"), ("din-ts-18599-1", "primaerenergie")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        schematic_note = note_line(tr("Simplified worked example — not a full GModG verification", "Vereinfachtes Rechenbeispiel — kein vollständiger Nachweis nach GModG"), color=P_PRIMARY)
        self.play(FadeIn(caption), FadeIn(schematic_note), run_time=0.3)

        gas, wp = _plant_panel(-6.85, "gas"), _plant_panel(0.1, "wp")
        panels = (gas, wp)

        legend_unit = math_label(rf"Q\;\text{{in}}\;{UNIT}", size=LABEL_FONT_SIZE, color=P_PRIMARY)
        words = {key: body_text(text, font_size=LABEL_FONT_SIZE - 2, color=colour)
                 for key, text, colour in (("nutz", tr("Useful energy", "Nutzenergie"), NUTZ_BLUE), ("loss", tr("System loss", "Anlagenverlust"), P_ORANGE),
                                           ("power", tr("Electricity", "Strom"), P_YELLOW),
                                           ("env", tr("Ambient heat", "Umweltwärme"), AMBIENT_GREEN), ("chain", tr("Upstream chain", "Vorkette"), PRIM_VIOLET))}
        VGroup(legend_unit, *words.values()).arrange(RIGHT, buff=0.45).move_to(np.array([0.0, 2.3, 0.0]))

        streams, plants_on, houses_on = [], [], []

        def during(rt):
            anims = []
            for p in houses_on:
                boiler = [warm_top(p["plant"])] if p["kind"] == "gas" and plants_on else []
                anims.extend(warmth(p["hs"], rt, [*p["inside"]["warm"], *boiler], reach=0.35))
            for make in streams:
                anims.extend(make(rt))
            return anims

        def say(key, *beats, first=False):
            nonlocal caption
            caption = _say(self, self.NARRATION, key, caption, *beats, during=during, first=first)

        def shown(*mobs, anims):
            self.add(*mobs)
            return anims

        def freeze(p, key, *, base_src, color):
            x = p["xs"][key]
            value = p["trackers"][key].get_value()
            top_y = G3 + value * U3
            num = _freeze(self, p["reads"][key]["num"], label_number(value), (x, top_y + 0.2), color)
            sym = _freeze(self, p["reads"][key]["sym"], base_src, (x, top_y + 0.58), color)
            p["static"][key] = {"num": num, "sym": sym}

        def end_streams(p):
            streams.append(lambda rt, p=p: [_flow(p["paths"]["end"], END_TXT, rt, v=1.3, per_unit=2.2, radius=0.045)])
            if p["kind"] == "gas":
                streams.append(lambda rt, p=p: [_flow(p["paths"]["use"], NUTZ_BLUE, rt, v=0.9, per_unit=3.4, radius=0.04)])
            else:
                streams.append(lambda rt, p=p: [_flow(p["paths"]["use"], NUTZ_BLUE, rt, v=0.9, per_unit=1.0, radius=0.04)])

        def ambient_share(p):
            streams.append(lambda rt, p=p: [_flow(p["paths"]["use"], AMBIENT_GREEN, rt, v=0.9, per_unit=2.4, radius=0.04)])

        say("intro",
            (1.4, [*[FadeIn(p["hs"]["group"]) for p in panels], *[Create(p["ground"]) for p in panels], *[FadeIn(p["head"]) for p in panels]]),
            (0.8, lambda: houses_on.extend(panels) or [FadeIn(p["inside"]["group"]) for p in panels]),
            first=True)

        say("nutz",
            (1.0, [in_place(stage.transition("demand.primary-energy.worked-example.note-to-unit-legend", source=schematic_note, target=legend_unit)),
                   *[FadeIn(p["kinds"]["h"]) for p in panels]]),
            (1.6, lambda: shown(*[m for p in panels for m in (p["bars"]["h"], p["reads"]["h"]["num"],
                                                              p["reads"]["h"]["sym"])],
                                anims=[FadeIn(words["nutz"]), *[p["trackers"]["h"].animate.set_value(Q_NUTZ) for p in panels]])))
        for p in panels:
            freeze(p, "h", base_src=r"Q_{h}", color=NUTZ_BLUE)
            rect = _bar_rects(Q_NUTZ, p["plain"], p["xs"]["h"], G3, unit=U3)
            self.remove(p["bars"]["h"])
            self.add(rect)
            p["rect_h"] = rect

        say("anlage",
            (1.6, lambda: plants_on.append(True) or [*[FadeIn(p["plant"]) for p in panels], *[FadeIn(p["meter"]) for p in panels],
                   *[FadeIn(p["pipes"][k]) for p in panels for k in ("end", "use")]]))

        end_streams(gas)
        say("end_gas",
            (2.0, lambda: shown(gas["bars"]["e"], gas["reads"]["e"]["num"], gas["reads"]["e"]["sym"],
                                anims=[FadeIn(words["loss"]), FadeIn(gas["kinds"]["e"]), gas["trackers"]["e"].animate.set_value(Q_END_GAS)])))
        freeze(gas, "e", base_src=r"Q_{E}", color=END_TXT)

        end_streams(wp)
        say("end_wp",
            (1.6, lambda: shown(wp["bars"]["e"], wp["reads"]["e"]["num"], wp["reads"]["e"]["sym"],
                                anims=[FadeIn(wp["kinds"]["e"]), wp["trackers"]["e"].animate.set_value(Q_END_WP)])))
        freeze(wp, "e", base_src=r"Q_{E}", color=END_TXT)

        ambient_share(wp)
        split_bar = _bar_rects(Q_NUTZ, wp["split"], wp["xs"]["h"], G3, unit=U3)
        shares = VGroup(*[math_label(label_number(value), rect.get_center() + DOWN * 0.07, size=LABEL_FONT_SIZE, color=P_DEEP_DARK) for value, rect in zip((Q_POWER_SHARE, Q_AMBIENT_WP), split_bar)])
        say("end_umwelt",
            (1.2, [FadeIn(wp["source"]), FadeIn(words["env"]), FadeIn(words["power"])]),
            (0.4, []), (1.6, [stage.transition("demand.primary-energy.worked-example.heat-bar-splits-ambient", source=wp["rect_h"], target=split_bar)]),
            (0.4, []), (0.6, [FadeIn(shares[1])]), (3.3, []), (0.6, [FadeIn(shares[0])]))
        wp["rect_h"] = split_bar
        wp["static"]["shares"] = shares

        strip = _bar_rects(Q_END_WP, wp["stacks"]["e"], wp["xs"]["e"], G3, unit=U3)[1]
        rest = math_label(label_number(Q_END_WP - Q_POWER_SHARE), strip.get_right() + np.array([0.12, -0.07, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        say("end_rest", (1.2, [border_pulse(strip), FadeIn(rest)]))

        streams.clear()
        houses_on.clear()
        say("prim",
            (1.4, [FadeOut(m) for p in panels for m in (
                p["hs"]["group"], p["inside"]["group"], p["plant"], p["meter"], p["pipes"]["end"], p["pipes"]["use"])] +
                   [FadeOut(wp["source"]), FadeOut(rest)]),
            (1.2, [FadeIn(words["chain"])]))

        def factor_step(p):
            factor = F_P_GAS if p is gas else F_P_STROM
            prim = Q_PRIM_GAS if p is gas else Q_PRIM_WP
            p["trackers"]["q"].set_value(Q_END_GAS if p is gas else Q_END_WP)
            return [
                (1.0, lambda: shown(p["bars"]["q"], p["reads"]["q"]["num"], p["reads"]["q"]["sym"], p["tick"],
                                    p["gauge"]["track"], p["gauge"]["fill"],
                                    anims=[FadeIn(p["gauge"]["track"]), FadeIn(p["tick"]), FadeIn(p["kinds"]["q"])])),
                (0.4, []), (1.2, [p["share"].animate.set_value(factor / 2.0)]),
                (0.5, [FadeIn(p["gauge_read"])]), (1.6, [p["trackers"]["q"].animate.set_value(prim)]),
            ]

        say("prim_gas", *factor_step(gas))
        freeze(gas, "q", base_src=r"Q_{P}", color=PRIM_VIOLET)
        gas["static"]["f"] = gas["gauge_read"]

        say("prim_wp", *factor_step(wp))
        freeze(wp, "q", base_src=r"Q_{P}", color=PRIM_VIOLET)
        wp["static"]["f"] = wp["gauge_read"]
        streams.clear()

        rings = VGroup(
            SurroundingRectangle(VGroup(gas["static"]["q"]["num"]), color=P_RED, buff=_theme_module.UI_SPACING, corner_radius=0,
                                 stroke_width=2.6),
            SurroundingRectangle(VGroup(wp["static"]["q"]["num"]), color=AMBIENT_GREEN, buff=_theme_module.UI_SPACING, corner_radius=0,
                                 stroke_width=2.6),
        )
        def saved(key, value, reference):
            x, top_y = wp["xs"][key], G3 + reference * U3
            drop = Arrow(np.array([x, top_y - 0.03, 0.0]), np.array([x, G3 + value * U3 + 0.8, 0.0]), buff=0, color=AMBIENT_GREEN, stroke_width=3, tip_length=0.14)
            was = math_label(label_number(reference), np.array([x, top_y + 0.1, 0.0]), size=LABEL_FONT_SIZE, color=GAS_AMBER)
            less = math_label(rf"-{round(100 * (1 - value / reference))}\,\%", np.array([x, top_y + 0.42, 0.0]), size=LABEL_FONT_SIZE, color=AMBIENT_GREEN, edge="center")
            return _ghost(x, G3, reference, unit=U3), was, drop, less

        ghost_q, was_q, drop_q, less_q = saved("q", Q_PRIM_WP, Q_PRIM_GAS)
        say("ergebnis", (0.8, []), (0.7, [Create(rings[0])]), (0.7, [Create(rings[1])]), (1.0, [FadeIn(ghost_q), FadeIn(was_q)]))

        say("hoeher",
            (1.4, [border_pulse(wp["gauge"]["track"]), Indicate(wp["static"]["f"], color=P_WHITE, scale_factor=1.0)]),
            (1.0, []), (1.0, [GrowArrow(drop_q), FadeIn(less_q)]))

        ghost_e, was_e, drop_e, less_e = saved("e", Q_END_WP, Q_END_GAS)
        say("warum", (1.2, [FadeOut(rings), FadeIn(ghost_e), FadeIn(was_e)]), (2.4, []), (1.0, [GrowArrow(drop_e), FadeIn(less_e)]))

        parts = [
            ("g_qe", label_number(Q_END_GAS), END_TXT), ("g_dot", r"\cdot", P_WHITE),
            ("g_fp", label_number(F_P_GAS, 1), P_YELLOW), ("g_eq", _eq(Q_END_GAS * F_P_GAS), P_WHITE),
            ("g_qp", label_number(Q_PRIM_GAS), PRIM_VIOLET), ("against", tr(r"\;\text{ against }\;", r"\;\text{ gegen }\;"), P_WHITE),
            ("w_qe", label_number(Q_END_WP), END_TXT), ("w_dot", r"\cdot", P_WHITE),
            ("w_fp", label_number(F_P_STROM, 1), P_YELLOW), ("w_eq", _eq(Q_END_WP * F_P_STROM), P_WHITE),
            ("w_qp", label_number(Q_PRIM_WP), PRIM_VIOLET), ("unit", r"\quad Q\;\mathrm{in}\;\mathrm{kWh/(m^{2}\,a)}", P_PRIMARY),
        ]
        row, box, items = math_panel(parts, edge_buff=1.55)
        panel = VGroup(row, box)
        kinds_top = max(float(p["kinds"][k].get_top()[1]) for p in panels for k in p["kinds"])
        clear = (kinds_top - 0.28) - float(panel.get_top()[1])
        if clear < 0:
            panel.shift(DOWN * (-clear))
        ep_note, ep_items = math_row([("ep", r"e_{P}=Q_{P}/Q_{h}:", P_PRIMARY), ("gas", label_number(Q_PRIM_GAS / Q_NUTZ, 2) + tr(r"\;\text{(gas)},", r"\;\text{(Gas)},"), P_PRIMARY), ("wp", label_number(Q_PRIM_WP / Q_NUTZ, 2) + tr(r"\;\text{(heat pump)}", r"\;\text{(Wärmepumpe)}"), P_PRIMARY),
                                      ("unit", tr(r"\cdot\;e_{P}\;\text{and}\;f_{P}\;\text{are dimensionless}", r"\cdot\;e_{P}\;\text{und}\;f_{P}\;\text{sind dimensionslos}"), P_PRIMARY)], font_size=LABEL_FONT_SIZE, buff=0.12)
        ep_note.shift(np.array([-float(ep_note.get_center()[0]), _manim_module.NOTE_BAND_Y, 0.0]))
        say("anlagenzahl", (0.6, [FadeOut(legend_unit), *[FadeOut(w) for w in words.values()]]), (1.0, [FadeIn(ep_items["ep"])]),
            (3.4, []), (1.0, [FadeIn(ep_items["gas"]), FadeIn(gas["ratio"])]), (1.0, []), (1.0, [FadeIn(ep_items["wp"]), FadeIn(wp["ratio"])]), (0.8, [FadeIn(ep_items["unit"])]))
        copies = []
        for p, tag, name in ((gas, "g", "gas"), (wp, "w", "heat-pump")):
            copies += [
                in_place(stage.transition(f"demand.primary-energy.worked-example.{name}-final-energy-into-formula", source=p["static"]["e"]["num"], target=items[f"{tag}_qe"])),
                in_place(stage.transition(f"demand.primary-energy.worked-example.{name}-factor-into-formula", source=p["static"]["f"], target=items[f"{tag}_fp"])),
                in_place(stage.transition(f"demand.primary-energy.worked-example.{name}-primary-energy-into-formula", source=p["static"]["q"]["num"], target=items[f"{tag}_qp"])),
                FadeIn(items[f"{tag}_dot"]), FadeIn(items[f"{tag}_eq"]),
            ]
        say("effizienz",
            (0.5, [*[FadeOut(kind) for p in panels for kind in p["kinds"].values()]]),
            (1.8, [Create(box), FadeIn(items["against"]), FadeIn(items["unit"]), *copies]),
            (1.0, [Indicate(VGroup(items["g_qp"], items["w_qp"]), color=P_WHITE, scale_factor=1.0)]))

        everything = [
            caption, box, row, ghost_q, was_q, drop_q, less_q, ghost_e, was_e, drop_e, less_e, ep_note,
            *[m for p in panels for m in (
                p["ground"], p["head"], p["ratio"],
                p["rect_h"], p["bars"]["e"], p["bars"]["q"], p["gauge"]["track"], p["gauge"]["fill"], p["tick"],
                *[m for tag in p["static"].values() for m in (tag.values() if isinstance(tag, dict) else [tag])],
            )],
        ]
        self.play(*[FadeOut(m) for m in everything], run_time=0.6)
        self.wait(0.4)

#endregion


#region Beat 4 – Der Grenzwert: das Referenzgebäude

G4, S4, U4 = -0.9, 0.8, 0.0125
XD, XR, SHIFT4 = -4.73, -0.9, 9.3


class Beat4_Referenzgebaeude(Scene):
    NARRATION = [
        ("intro",
         "Are these values good enough? For that we need to know what the law compares them with.",
         "Reichen diese Werte aus? Dafür müssen wir wissen, womit das Gesetz sie vergleicht."),
        ("pauschal",
         "It does not take a flat limit, but a reference building with the geometry of our design.",
         "Es nimmt keinen pauschalen Grenzwert, sondern ein Referenzgebäude mit der Geometrie unseres Entwurfs."),
        ("referenz",
         "So this second building has exactly the same dimensions as our own.",
         "Dieses zweite Gebäude hat also genau dieselben Maße wie unser eigenes."),
        ("anlage1",
         "It is equipped with the technical reference specification of Annex 1. That makes it the reference building.",
         "Ausgestattet ist es mit der technischen Referenzausführung nach Anlage 1. So wird es zum Referenzgebäude."),
        ("neutral",
         "Its heating is given there too. It stands for no particular technology and counts with the primary energy factor $0.75$.",
         "Auch die Heizung ist darin vorgegeben. Sie steht für keine bestimmte Technik und rechnet mit dem Primärenergiefaktor $0{,}75$."),
        ("waerme",
         r"In our example its rooms also need $100\,\mathrm{kWh/(m^2\,a)}$ of heat. With the losses in the house, $119$ have to be generated.",
         r"In unserem Beispiel brauchen auch seine Räume $100\,\mathrm{kWh/(m^2\,a)}$ Wärme. Mit den Verlusten im Haus sind $119$ zu erzeugen."),
        ("grenze",
         r"Times $0.75$ this gives a primary energy demand $Q_{P}$ of about $89\,\mathrm{kWh/(m^2\,a)}$.",
         r"Mal $0{,}75$ ergibt das einen Primärenergiebedarf $Q_{P}$ von rund $89\,\mathrm{kWh/(m^2\,a)}$."),
        ("anteil",
         "This value is the limit: a new residential building may need at most as much primary energy as its reference building.",
         "Dieser Wert ist die Grenze: Ein neues Wohngebäude darf höchstens so viel Primärenergie brauchen wie sein Referenzgebäude."),
        ("waermepumpe",
         r"In the example the heat pump stays well below this line with $47\,\mathrm{kWh/(m^2\,a)}$.",
         r"Die Wärmepumpe bleibt im Beispiel mit $47\,\mathrm{kWh/(m^2\,a)}$ deutlich unter dieser Linie."),
        ("gaskessel",
         r"With $138\,\mathrm{kWh/(m^2\,a)}$ the gas boiler lies a good half above it. That is why we build with a heat pump.",
         r"Der Gaskessel liegt mit $138\,\mathrm{kWh/(m^2\,a)}$ um gut die Hälfte darüber. Deshalb bauen wir mit Wärmepumpe."),
        ("huelle",
         "The law also demands thermal protection of the building fabric. It limits the transmission heat loss, related to the envelope area of the building.",
         "Daneben verlangt das Gesetz baulichen Wärmeschutz. Es begrenzt den Transmissionswärmeverlust, bezogen auf die Hüllfläche des Gebäudes."),
        ("erneuerbar",
         "The 65 percent rule of paragraph 71 used to apply to new heating systems as well. With the 2026 reform it was dropped.",
         "Früher galt für neue Heizungen außerdem die 65-Prozent-Regel aus Paragraf 71. Mit der Reform 2026 ist sie entfallen."),
        ("treppe",
         "For existing buildings there is now the Bio-Treppe instead: from 2029 new gas and oil heating needs more and more climate-friendly fuels.",
         "Für bestehende Gebäude gibt es nun die Bio-Treppe: Neue Gas- und Ölheizungen brauchen ab 2029 immer mehr klimafreundliche Brennstoffe."),
    ]
    TOPIC_ENDS = ("neutral", "anteil", "gaskessel", "huelle")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The limit: the reference building", "Der Grenzwert: das Referenzgebäude"))
        din = _din_ref(_references.cite(("gmodg", "p15-43")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        design = _house(XD, G4, S4)
        reference = _house(XR, G4, S4)
        design_in = _furnish(design, -0.3)
        reference_in = _furnish(reference, -0.3)
        ground = _ground(-6.9, 6.7, float(design["floor"].get_bottom()[1]))

        dims_d, dims_r = _house_dims(design, S4), _house_dims(reference, S4)
        envelope_d, envelope_r = _envelope(design, S4), _envelope(reference, S4)
        tag_d = body_text(tr("Our design", "Unser Entwurf"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(np.array([XD, G4 - 0.5, 0.0]))
        tag_r = body_text(tr("Reference building", "Referenzgebäude"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(
            np.array([XR, G4 - 0.5, 0.0]))
        spec = chip(tr("Annex 1", "Anlage 1"), P_PRIMARY, font_size=LABEL_FONT_SIZE).move_to(np.array([XR - 0.3, G4 + 1.8 * S4, 0.0]))

        SHIFT, x_ref, x_wp, x_gas, x_heat = SHIFT4, -3.4, -0.9, 1.6, 4.0
        ox = ValueTracker(SHIFT)
        t_ref, t_heat, t_gas, t_wp = (ValueTracker(0.0) for _ in range(4))
        bar_ref = always_redraw(lambda: _bar_rects(t_ref.get_value(), [(Q_REF, PRIM_VIOLET)], x_ref + ox.get_value(),
                                                   G4, width=1.0, unit=U4))
        heat_out = round(Q_GEN_OUT)
        bar_heat = _bar_mob(t_heat, [(Q_NUTZ, NUTZ_BLUE), (heat_out - Q_NUTZ, P_ORANGE)], x_heat, G4, width=1.0, unit=U4)
        y_limit = G4 + Q_REF * U4
        limit_line = DashedLine(np.array([x_ref - 0.5, y_limit, 0.0]), np.array([6.2, y_limit, 0.0]), color=P_RED, stroke_width=2.6)
        limit_card = _card(tr("Limit in the example", "Grenzwert im Beispiel"), math_label(rf"{Q_REF}\,{UNIT}", size=BODY_FONT_SIZE, color=P_RED),
                           P_RED)
        limit_card.move_to(np.array([4.9, 1.42, 0.0]))
        limit_leader = DashedLine(limit_card.get_bottom(), np.array([4.9, y_limit, 0.0]), color=P_RED,
                                  stroke_width=1.6, stroke_opacity=0.6)
        limit_note = note_line(tr("New residential building: at most the reference building (§ 15) — shown schematically", "Neues Wohngebäude: höchstens wie das Referenzgebäude (§ 15) — hier schematisch"), color=P_RED)
        bar_gas = _bar_mob(t_gas, [(Q_REF, GAS_AMBER), (Q_PRIM_GAS - Q_REF, P_RED)], x_gas, G4, width=1.0, unit=U4)
        bar_wp = _bar_mob(t_wp, [(Q_PRIM_WP, AMBIENT_GREEN)], x_wp, G4, width=1.0, unit=U4)

        def caption_under(name, colour, tracker, x):
            label = body_text(name, font_size=LABEL_FONT_SIZE, color=colour).move_to(np.array([x, G4 - 0.5, 0.0]))
            number = _count(tracker, lambda: np.array([label.get_center()[0], G4 - 0.96, 0.0]), colour, edge="center",
                            suffix=rf"\,{UNIT}")
            return label, number

        name_ref, num_ref = caption_under(tr("Reference", "Referenz"), PRIM_VIOLET, t_ref, x_ref + SHIFT)
        name_gas, num_gas = caption_under(tr("Gas boiler", "Gaskessel"), GAS_AMBER, t_gas, x_gas)
        name_wp, num_wp = caption_under(tr("Heat pump", "Wärmepumpe"), AMBIENT_GREEN, t_wp, x_wp)
        name_heat, num_heat = caption_under(tr("Generated heat", "Erzeugte Wärme"), NUTZ_BLUE, t_heat, x_heat)
        over_arrow = dim_arrow(np.array([x_gas + 0.72, y_limit + 0.03, 0.0]), np.array([x_gas + 0.72, G4 + Q_PRIM_GAS * U4, 0.0]), P_RED)
        over_tag = math_label(rf"+{round(100 * (Q_PRIM_GAS / Q_REF - 1))}\,\%", np.array([x_gas + 0.92, G4 + (Q_REF + Q_PRIM_GAS) / 2 * U4 - 0.07, 0.0]),
                              size=LABEL_FONT_SIZE, color=P_RED, edge="left")
        generator = _card(tr("Heat generator", "Wärmeerzeuger"), math_label(rf"f_{{P}}={label_number(F_P_REF, 2)}", size=BODY_FONT_SIZE, color=P_YELLOW), P_YELLOW)
        generator.move_to(np.array([2.1, G4 + 0.12 + generator.height / 2, 0.0]))
        neutral_note = note_line(tr("technology-neutral reference heat generator (Annex 1 No. 6)", "technologieneutraler Referenzwärmeerzeuger (Anlage 1 Nr. 6)"), color=P_YELLOW)
        y_slab, rad_x = (G4 + float(reference["floor"].get_bottom()[1])) / 2, float(reference_in["radiator"].get_center()[0])
        path_ref = _run([(float(generator.get_x()), float(generator.get_bottom()[1]), 0.0), (float(generator.get_x()), y_slab, 0.0), (rad_x, y_slab, 0.0), (rad_x, G4 + 0.05, 0.0)], 0.05)
        pipe_ref = _pipes(path_ref)
        times_arrow = Arrow(np.array([x_heat + 0.56, G4 + 0.5, 0.0]), np.array([x_ref + SHIFT - 0.56, G4 + 0.5, 0.0]), buff=0, color=P_YELLOW, stroke_width=3, max_tip_length_to_length_ratio=0.25)
        times_tag = math_label(rf"\cdot\,{label_number(F_P_REF, 2)}", np.array([(x_heat + x_ref + SHIFT) / 2, G4 + 0.68, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW)
        verdict = note_line(tr("in the example only the heat pump falls below the limit", "im Beispiel unterschreitet nur die Wärmepumpe den Grenzwert"), color=AMBIENT_GREEN)
        axis_label = math_label(tr(r"\text{Primary energy}\;Q_{P}\;\text{in}\;", r"\text{Primärenergie}\;Q_{P}\;\text{in}\;") + UNIT,
                                np.array([-6.7, 1.6, 0.0]), size=LABEL_FONT_SIZE, color=PRIM_VIOLET, edge="left")

        share_gauge = meter("e", length=2.2, thickness=0.32, color=AMBIENT_GREEN, vertical=False)
        share_gauge["group"].remove(share_gauge["label"])
        share_gauge["group"].move_to(np.array([3.9, 0.5, 0.0]))
        t_ee = ValueTracker(0.0)
        bind_meter(share_gauge, t_ee)
        ee_name = body_text(tr("renewable (until 2026)", "erneuerbar (bis 2026)"), font_size=LABEL_FONT_SIZE, color=AMBIENT_GREEN).move_to(
            np.array([3.9, 0.98, 0.0]))
        ee_read = math_readout(lambda: rf"{label_number(100.0 * t_ee.get_value())}\,\%", np.array([5.2, 0.42, 0.0]),
                               size=BODY_FONT_SIZE, color=AMBIENT_GREEN, edge="left")

        homes, active = [], []

        def during(rt):
            anims = [ring for hs, inside, dx in homes for ring in warmth(hs, rt, [spot + RIGHT * dx for spot in inside["warm"]], reach=0.35)]
            for make in active:
                anims.extend(make(rt))
            return anims

        def say(key, *beats, first=False):
            nonlocal caption
            caption = _say(self, self.NARRATION, key, caption, *beats, during=during, first=first)

        def shown(*mobs, anims):
            self.add(*mobs)
            return anims

        asked = VGroup()
        for x, value, name, colour in ((1.5, Q_PRIM_GAS, tr("Gas boiler", "Gaskessel"), GAS_AMBER), (3.7, Q_PRIM_WP, tr("Heat pump", "Wärmepumpe"), AMBIENT_GREEN)):
            column = _bar_rects(value, [(value, colour)], x, G4, width=1.0, unit=U4)
            asked.add(VGroup(column, math_label(label_number(value), np.array([x, G4 + value * U4 + 0.22, 0.0]), size=BODY_FONT_SIZE, color=colour),
                             body_text(name, font_size=LABEL_FONT_SIZE, color=colour).move_to(np.array([x, G4 - 0.5, 0.0]))))
        asked_unit = math_label(rf"Q_{{P}}\;\text{{in}}\;{UNIT}", np.array([2.6, 1.75, 0.0]), size=BODY_FONT_SIZE, color=PRIM_VIOLET)
        asked_limit = VGroup(DashedLine(np.array([0.95, 0.42, 0.0]), np.array([5.3, 0.42, 0.0]), color=P_RED, stroke_width=2.4),
                             math_label("?", np.array([5.6, 0.29, 0.0]), size=FORMULA_FONT_SIZE, color=P_RED))
        say("intro",
            (1.4, [FadeIn(design["group"]), Create(ground)]),
            (1.0, lambda: homes.append((design, design_in, 0.0)) or [FadeIn(design_in["group"]), FadeIn(tag_d), FadeIn(asked), FadeIn(asked_unit)]), (0.8, [Create(asked_limit[0]), FadeIn(asked_limit[1])]), first=True)

        say("pauschal", (2.4, []), (1.4, [Create(dims_d)]))

        say("referenz",
            (1.0, [in_place(stage.transition("demand.primary-energy.reference.dimension-copies-to-reference", source=dims_d, target=dims_r))]),
            (1.4, [in_place(stage.transition("demand.primary-energy.reference.design-house-copies-to-reference", source=design["group"], target=reference["group"])), FadeIn(tag_r)]),
            (0.8, lambda: homes.append((reference, reference_in, 0.0)) or [FadeIn(reference_in["group"])]))

        say("anlage1", (1.4, [Create(envelope_r)]), (1.8, []), (1.0, [FadeIn(spec)]))

        active.append(lambda rt: [_flow(path_ref, NUTZ_BLUE, rt, v=0.9, per_unit=3.0, radius=0.045)])
        say("neutral",
            (0.8, [FadeOut(m) for m in (asked, asked_unit, asked_limit, dims_d, dims_r)]),
            (1.2, [FadeIn(generator), FadeIn(pipe_ref)]), (0.8, []), (1.0, [FadeIn(neutral_note)]))

        homes.pop(0)
        say("waerme",
            (1.2, [FadeOut(m) for m in (design["group"], design_in["group"], tag_d, spec, envelope_r, neutral_note)]),
            (0.6, [FadeIn(name_heat)]),
            (1.8, lambda: shown(bar_heat, num_heat, anims=[t_heat.animate.set_value(Q_NUTZ)])),
            (2.4, []), (1.2, lambda: [t_heat.animate.set_value(heat_out)]))

        say("grenze",
            (1.0, [GrowArrow(times_arrow), FadeIn(times_tag)]),
            (0.8, [FadeIn(name_ref), FadeIn(axis_label)]),
            (1.8, lambda: shown(bar_ref, num_ref, anims=[t_ref.animate.set_value(Q_REF)])))

        active.clear()
        homes.clear()
        say("anteil",
            (0.8, [FadeOut(m) for m in (reference["group"], reference_in["group"], tag_r, pipe_ref, generator, bar_heat, name_heat, num_heat, times_arrow, times_tag)]),
            (1.4, [ox.animate.set_value(0.0), name_ref.animate.shift(LEFT * SHIFT)]),
            (1.2, [Create(limit_line)]), (1.0, [FadeIn(limit_card), Create(limit_leader)]),
            (0.8, [FadeIn(limit_note)]))

        say("waermepumpe",
            (1.0, [FadeOut(limit_note), FadeIn(name_wp)]),
            (0.8, []), (1.6, lambda: shown(bar_wp, num_wp, anims=[t_wp.animate.set_value(Q_PRIM_WP)])))

        say("gaskessel",
            (1.0, [FadeIn(name_gas)]),
            (1.6, lambda: shown(bar_gas, num_gas, anims=[t_gas.animate.set_value(Q_PRIM_GAS)])),
            (3.0, []), (1.0, [FadeIn(over_arrow), FadeIn(over_tag)]), (0.8, [FadeIn(verdict)]))

        chart = (bar_ref, limit_line, limit_card, limit_leader, bar_gas, bar_wp, name_ref, name_gas,
                 name_wp, num_ref, num_gas, num_wp, over_arrow, over_tag, verdict, axis_label)
        house_d = VGroup(design["group"], design_in["group"], envelope_d)
        house_d.shift(RIGHT * -XD)
        row, box, items = math_panel([
            ("ht", r"H_{T}", P_CYAN),
            ("ht_ref", tr(r"\text{per envelope area in}\;\frac{\mathrm{W}}{\mathrm{m^{2}\,K}}\;\text{at most that of the reference building (§ 16)}", r"\text{je Hüllfläche in}\;\frac{\mathrm{W}}{\mathrm{m^{2}\,K}}\;\text{höchstens wie beim Referenzgebäude (§ 16)}"), P_PRIMARY)])
        items["ht_ref"].scale(0.975, about_edge=RIGHT)
        items["ht"].shift(RIGHT * 0.05)
        ring_ht = highlight_param(items, "ht", color=P_CYAN)
        say("huelle",
            (1.2, [FadeOut(m) for m in chart]),
            (1.4, lambda: homes.append((design, design_in, -XD)) or [Create(design["group"]), FadeIn(design_in["group"])]),
            (1.2, [Create(envelope_d)]),
            (1.4, [Create(box), FadeIn(items["ht_ref"]), in_place(stage.transition("demand.primary-energy.reference.envelope-into-ht", source=envelope_d, target=items["ht"])),
                   Indicate(envelope_d, color=P_CYAN, scale_factor=1.0)]),
            (0.5, [Create(ring_ht)]))

        row2, box2, items2 = math_panel([
            ("ee", r"65\,\%", AMBIENT_GREEN), ("ee_text", tr(r"\text{renewable for new heating systems (§ 71, until 2026)}", r"\text{erneuerbar für neue Heizungen (§ 71, bis 2026)}"), P_PRIMARY),
            ("ee_gone", tr(r"\text{— repealed on 29 July 2026}", r"\text{— entfallen seit 29.07.2026}"), P_PRIMARY),
        ])
        strike = Line(items2["ee"].get_corner(DL), items2["ee"].get_corner(UR), color=P_RED, stroke_width=4)
        frozen = {}

        def freeze_ee():
            frozen["ee"] = _freeze(self, ee_read, rf"{label_number(100.0 * EE_SHARE)}\,\%", (5.2, 0.42), AMBIENT_GREEN,
                                   size=BODY_FONT_SIZE, edge="left")
            return [Create(box2), in_place(stage.transition("demand.primary-energy.reference.share-reading-into-formula", source=frozen["ee"], target=items2["ee"])), FadeIn(items2["ee_text"])]

        say("erneuerbar",
            (1.0, [FadeOut(box), FadeOut(row), FadeOut(ring_ht)]),
            (0.8, [FadeIn(share_gauge["track"]), FadeIn(ee_name)]), (0.8, []), (1.6, lambda: shown(share_gauge["fill"], ee_read, anims=[t_ee.animate.set_value(EE_SHARE)])),
            (1.2, freeze_ee), (1.6, []), (1.0, [FadeIn(items2["ee_gone"])]),
            (0.8, []), (0.8, [Create(strike)]))

        step_w, step_x, grade = 0.95, 2.95, float(design["floor"].get_bottom()[1])
        steps, step_tags = VGroup(), VGroup()
        for i, (year, percent) in enumerate(BIO_STEPS):
            x, h = step_x + i * step_w, percent * 0.03
            steps.add(Rectangle(width=step_w, height=h, color=AMBIENT_GREEN, stroke_width=1.6, fill_color=AMBIENT_GREEN, fill_opacity=0.55).move_to(np.array([x, grade + h / 2, 0.0])))
            step_tags.add(VGroup(math_label(rf"{percent}\,\%", np.array([x, grade + h + 0.14, 0.0]), size=LABEL_FONT_SIZE, color=AMBIENT_GREEN),
                                 body_text(str(year), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([x, grade - 0.45, 0.0]))))
        step_name = body_text("Bio-Treppe", font_size=BODY_FONT_SIZE, color=AMBIENT_GREEN).move_to(np.array([step_x + 0.7, grade + 1.75, 0.0]))
        step_note = note_line(tr("§ 43: minimum share of climate-friendly fuels in the heat supplied", "§ 43: Mindestanteil klimafreundlicher Brennstoffe an der bereitgestellten Wärme"), color=AMBIENT_GREEN)
        say("treppe",
            (0.8, [FadeOut(m) for m in (box2, row2, strike, share_gauge["track"], share_gauge["fill"], ee_name, frozen["ee"])]),
            (0.8, [FadeIn(step_name), FadeIn(step_note)]), (1.4, []),
            *[(0.9, [GrowFromEdge(rect, DOWN), FadeIn(tag)]) for rect, tag in zip(steps, step_tags)])

        self.play(
            FadeOut(caption),
            *[FadeOut(m) for m in (design["group"], design_in["group"], ground, envelope_d, steps, step_tags, step_name, step_note)],
            run_time=0.6,
        )
        self.wait(0.4)

#endregion
