"""⚙️ Ventilation Chapter 5 — Mechanische Lüftung und Wärmerückgewinnung.

Fan-driven ventilation in four beats: the three base types, the plate heat
exchanger with ONE definition of the temperature change ratio η for winter and
summer, the system comparison, and the duct sized from the outdoor airflow of the house.
This chapter owns η_WRG = 0,8 (winter 1500 W → 300 W, summer sensible
450 W → 90 W, latent 810 W untouched) and the duct numbers of the running
example (q_v,R = 0,061 m³/s, v_m = 2,5 m/s, A ≈ 0,0244 m², r ≈ 0,088 m).
The airflow itself (V̇ = 220 m³/h) and the heat flows 1500 W / 450 W / 810 W are
owned by Chapters 2 and 3 and mirrored here as module constants.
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


_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
from types import SimpleNamespace

_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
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
SAFE_TOP = _manim_module.SAFE_TOP
SAFE_BOTTOM = _manim_module.SAFE_BOTTOM
SAFE_BOTTOM_FORMULA = _manim_module.SAFE_BOTTOM_FORMULA
fit_band = _manim_module.fit_band
smooth_path = _manim_module.smooth_path
def flow_guides(*args, visible: bool = False, **kwargs):
    """🧭 Particle-path guides — kept, temporarily hidden; particles stay visible."""
    return _manim_module.flow_guides(*args, visible=visible, **kwargs)
flow_animation = _manim_module.flow_animation
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
cross_mark = _manim_module.cross_mark
note_line = _manim_module.note_line
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
carry_caption = _manim_module.carry_caption
fade_through = _manim_module.fade_through
window_opening = _manim_module.window_opening
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
unit_text = _manim_module.unit_text
load_vo_timing = _manim_module.load_vo_timing
room_section = _manim_module.room_section
window_glyph = _manim_module.window_glyph
ROOM_FLOOR_M, ROOM_CEILING_M = _manim_module.ROOM_FLOOR_M, _manim_module.ROOM_CEILING_M
emphasize_casement = _manim_module.emphasize_casement
room_metre = _manim_module.room_metre
furnish = _manim_module.furnish
outline_metre, outline_floor_y = _manim_module.outline_metre, _manim_module.outline_floor_y
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = _Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
color_ramp = _manim_module.color_ramp

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent chapter title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Mechanische Lüftung und Wärmerückgewinnung"


#region Shared numbers
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
Q_V_WINTER, Q_V_SENS_SUMMER, Q_V_LAT_SUMMER = 1500.0, 450.0, 810.0
Q_V_LAT_WINTER = round(_example.Q_LAT_WINTER_W, -1)
ETA_WRG = 0.8
V_DOT_M3H = 220.0
Q_VR = V_DOT_M3H / 3600.0
V_M = 2.5
THETA_I_WINTER, THETA_E_WINTER = 20.0, 0.0
THETA_I_SUMMER, THETA_E_SUMMER = 26.0, 32.0
#endregion


#region DIN citation
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Exact size, colour, opacity and corner of ``_din_ref`` in the Heating
    series (``3_heating/2_conduction/scene_2.py``): a dim ``P_PRIMARY`` footnote
    that never competes with the diagram.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Shared visual motifs

def _room(center, width, height, color=P_WHITE, t: float = 0.16, *,
          window_side="none", window_y=None, window_h=1.15, real: bool = False):
    """🏠 Closed room material around declared openings, with slabs centred on the outline."""
    if real:
        metre = outline_metre(height)
        wall, floor_t, ceil_t = _manim_module.ROOM_WALL_M * metre, ROOM_FLOOR_M * metre, ROOM_CEILING_M * metre
        clear_h = _manim_module.ROOM_CLEAR_M[1] * metre
        interior = np.array([center[0], center[1] - height / 2 + floor_t + clear_h / 2, 0.0])
        return _manim_module.room_shell(interior, width - 2 * wall, clear_h, wall=wall, slab=floor_t, ceiling=ceil_t,
                                        window_side=window_side, window_y=window_y, window_h=window_h)
    inner_h = height - t
    floor_y = float(center[1]) - inner_h / 2
    mid = float(center[1]) if window_y is None else window_y
    opening = (0.30, 0.88) if window_side == "none" else ((mid - window_h / 2 - floor_y) / inner_h, (mid + window_h / 2 - floor_y) / inner_h)
    section = room_section(center, w=width - t, h=inner_h, wall=t, slab=t,
                           window=opening, window_side=window_side)
    body = VGroup(section["ceiling"], *[m for m in section["shell"] if m is not section["floor"] and m is not section["ceiling"]])
    room = section_material(VGroup(body, section["floor"]))
    body.add(section["construction"])
    return room


def _fan(pos, radius=0.24):
    """🌀 Handcrafted duct fan in thermal view, fitted into a square of ``2 * radius``; it stands still until ``_spin`` starts it."""
    return fitted_staffage("ventilation-mechanical-duct-fan", width=2 * radius, height=2 * radius, rate=0.0, loop=True).move_to(pos)


GRUNDTYP_W, GRUNDTYP_H = 3.3, 2.35
COMPARE_METRE, COMPARE_SHIFT = 0.62, 0.42
PENDULUM_PHASES = 6
PENDULUM_PHASE_S = 70.0


def _mvhr(pos, height=0.62):
    """♻️ Handcrafted heat-recovery unit in thermal view, ``height`` tall, centred on ``pos``; its impeller turns once ``_spin`` starts it."""
    return fitted_staffage("ventilation-mechanical-mvhr", height=height, rate=0.0, loop=True).move_to(pos)


def _pendulum_unit(pos, size=0.5):
    """🔄 Handcrafted decentralised push-pull fan with its ceramic core in thermal view, fitted into a square of ``size``; ``_pendulum_half`` drives its clip."""
    return fitted_staffage("ventilation-mechanical-pendulum-fan", width=size, height=size, rate=0.0).move_to(pos)


def _pendulum_half(unit, half: int, rt: float):
    """↔️ Play one 70 s phase of the pendulum clip in ``rt`` seconds: the rotor turns one way and back while the core stores or gives up heat; from the seventh phase on the last two repeat."""
    index = half if half < PENDULUM_PHASES else PENDULUM_PHASES - 2 + half % 2
    start = index * PENDULUM_PHASE_S
    return UpdateFromAlphaFunc(unit, lambda m, a: m.seek(start + a * PENDULUM_PHASE_S), run_time=rt, rate_func=linear)


def _spin(fans, rt: float):
    """▶️ Start the rotor of every ``_fan`` and hold for ``rt`` seconds."""
    for fan in fans:
        fan.rate = 1.0
    return [Wait(rt)]


def _streams(streams, rt: float, *, speed: float = 0.85, waves: int = 3):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt)


def _wall_cut(x: float, y: float, wall: float, height: float):
    """🕳️ Opening cut through a wall section at ``(x, y)``: the wall is gone over ``height`` and two reveal lines close the cut."""
    gap = Rectangle(width=wall + 0.02, height=height, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([x, y, 0.0]))
    reveals = VGroup(*[Line(np.array([x - wall / 2, y + s * height / 2, 0.0]), np.array([x + wall / 2, y + s * height / 2, 0.0]), color=P_WHITE, stroke_width=2.2) for s in (-1, 1)])
    return VGroup(gap, reveals)


def _passive_vent(x: float, y: float, wall: float, height: float, color=P_WHITE):
    """🧱 Passive outdoor-air vent of a single-fan system: wall cut with sloping louvres and an insect screen on the room side."""
    louvres = VGroup(*[Line(np.array([x - wall / 2 + 0.03, y + dy - 0.03, 0.0]), np.array([x + wall / 2 - 0.05, y + dy + 0.03, 0.0]), color=color, stroke_width=2.0)
                       for dy in np.linspace(-height / 2 + 0.07, height / 2 - 0.07, 4)])
    screen = DashedLine(np.array([x + wall / 2 - 0.01, y - height / 2, 0.0]), np.array([x + wall / 2 - 0.01, y + height / 2, 0.0]), color=color, stroke_width=1.6, dash_length=0.03)
    return VGroup(_wall_cut(x, y, wall, height), louvres, screen)


def _joints(x: float, y: float, wall: float, height: float, color=P_WHITE):
    """➿ Leaky joints: three hair-fine gaps through the wall instead of a built opening."""
    return VGroup(*[Rectangle(width=wall + 0.02, height=0.045, stroke_width=0.8, stroke_color=color, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([x, y + dy, 0.0]))
                    for dy in np.linspace(-0.32 * height, 0.32 * height, 3)])


def _wall_fan(x: float, y: float, wall: float, height: float):
    """🌀 Fan set into a wall cut: the sleeve and the duct fan filling it."""
    fan = _fan(np.array([x, y, 0.0]), radius=0.46 * height)
    return VGroup(_wall_cut(x, y, wall, height), fan), fan


def _stand(room_c, room_h, x, cast: str = "shared-person-neutral", t: float = 0.16, *, real: bool = False):
    """🧍 A 1.75 m breathing occupant (thermal staffage clip) in a 2.5 m clear room, anchored to the slab top; ``real`` rooms (``_room(real=True)``) hand over their outline metre and slab top."""
    unit = outline_metre(room_h) if real else room_metre(room_h - t)
    floor_y = outline_floor_y(float(room_c[1]), room_h) if real else float(room_c[1]) - room_h / 2 + t / 2
    return staffage_motion(cast, unit=unit, anchor=np.array([x, floor_y, 0.0]))


def _furnish_room(room_c, room_h):
    """🛋️ A pendant lamp under the ceiling near the supply side and a bookshelf at the opposite wall of an ``_room(real=True)`` room, at its outline metre: the air path runs low under the lamp and high over the shelf."""
    metre, floor_y = outline_metre(room_h), outline_floor_y(float(room_c[1]), room_h)
    lamp_h = staffage_height("shared-lamp-neutral")
    inner = GRUNDTYP_W / 2 - _manim_module.ROOM_WALL_M * metre
    lamp = furnish("shared-lamp-neutral", metre, floor_y + (_manim_module.ROOM_CLEAR_M[1] - lamp_h) * metre, left=room_c[0] - inner + 0.45 * metre)
    return VGroup(lamp, furnish("ventilation-furnishing-bookshelf", metre, floor_y, right=room_c[0] + inner))


def _room_lamp(room, room_h: float, x: float):
    """🕯️ Pendant lamp hanging from the ceiling of a ``room_section`` ``room_h`` high at ``x``, at the room's metre — clear of the air paths below it."""
    metre = room_h / _manim_module.ROOM_CLEAR_M[1]
    return furnish("shared-lamp-neutral", metre, room["y_f"] + (_manim_module.ROOM_CLEAR_M[1] - staffage_height("shared-lamp-neutral")) * metre, left=x - 0.13 * metre)


def _math_chip(src: str, color: str):
    """🔖 Boxed typeset label — hand-over chips and inline annotations with real subscripts."""
    label = math_label(src, size=BODY_FONT_SIZE, color=color)
    return window_chip(label, color=color)


_AIR_TEMP = color_ramp([(0.0, P_BLUE), (0.4, P_CYAN), (0.7, P_ORANGE), (1.0, P_RED)])


def _air_color(theta: float):
    """🌡️ Particle colour for an air temperature in °C — cold blue to hot red over 0 … 32 °C."""
    return _AIR_TEMP(theta / 32.0)


def _live_flow(streams, rt: float, *, speed: float = 0.8, waves: int = 4, radius: float = 0.065):
    """🎨 Particle streams coloured by ``color_fn(t)`` along the path every frame — supply air changes colour in the core."""
    dots, meta = VGroup(), []
    for paths, color_fn in streams:
        for path in paths:
            for w in range(waves):
                dot = Ellipse(width=radius * 2.8, height=radius * 1.15, stroke_width=0, fill_opacity=0.0)
                dots.add(dot.move_to(path.point_from_proportion(0.0)))
                meta.append([path, w / waves, color_fn, 0.0])

    def update(group, alpha):
        for dot, m in zip(group, meta):
            path, offset, color_fn, angle = m
            t = (alpha * speed * rt + offset) % 1.0
            a, b = path.point_from_proportion(max(0.0, t - 0.02)), path.point_from_proportion(min(1.0, t + 0.02))
            m[3] = float(np.arctan2(b[1] - a[1], b[0] - a[0]))
            dot.rotate(m[3] - angle).move_to(path.point_from_proportion(t))
            dot.set_fill(color_fn(t), opacity=0.92 * max(0.0, min(1.0, t / 0.08, (1.0 - t) / 0.10)))

    return UpdateFromAlphaFunc(dots, update, remover=True, rate_func=linear)


def _live_value(fn):
    """🔗 Read-only stand-in for a ``ValueTracker`` whose value is computed from the drawn picture — drives ``bind_meter``."""
    return SimpleNamespace(get_value=fn)


def _temp_port(title: str, value_fn, at, color=None):
    """🏷️ Port tag of a duct — name over a live temperature read from the drawn exchanger; without ``color`` frame and name take the colour of that temperature."""
    tinted, color = color is None, color or _air_color(value_fn())
    box = RoundedRectangle(width=1.42, height=0.84, corner_radius=0, color=color, stroke_width=_theme_module.CHROME_BORDER,
                           fill_color=_theme_module.CHROME_FILL, fill_opacity=0.82).move_to(at)
    name = Text(title, font_size=LABEL_FONT_SIZE, color=color).move_to(box.get_center() + UP * 0.24)
    read = math_readout(lambda: rf"{label_number(value_fn())}\,°\mathrm{{C}}", box.get_center() + DOWN * 0.17,
                        size=BODY_FONT_SIZE, color=P_WHITE, edge="center")
    if tinted:
        box.add_updater(lambda m: m.set_stroke(color=_air_color(value_fn())))
        name.add_updater(lambda m: m.set_color(_air_color(value_fn())))
    return VGroup(box, name), read


#endregion


#region Beat1 – The three mechanical base types
class Beat1_Grundtypen(Scene):
    NARRATION = [
        ("intro",
         "For this we need fans. The three basic types differ only in which of the two air streams gets one.",
         "Dafür brauchen wir Ventilatoren. Die drei Grundtypen unterscheiden sich nur darin, welcher der beiden Luftströme einen bekommt."),
        ("exhaust",
         "The extract-only system draws air off at the top, unfiltered air follows low opposite. The room is under slight suction.",
         "Die Abluftanlage saugt oben ab, unten gegenüber strömt ungefilterte Luft nach. Im Raum herrscht dadurch leichter Unterdruck."),
        ("supply",
         "The supply-only system reverses this: it blows treated air in low, and overpressure drives it out through joints at the top.",
         "Die Zuluftanlage macht es umgekehrt: Sie bläst aufbereitete Luft unten ein. Durch den Überdruck entweicht sie oben über Fugen."),
        ("balanced",
         "The supply and extract system ducts both streams: supply low, extract high opposite. So the air crosses the occupied zone.",
         "Die Zu- und Abluftanlage führt beide Ströme: die Zuluft unten, die Abluft oben gegenüber. So durchquert die Luft den Aufenthaltsbereich."),
        ("verdict",
         "Only the third type controls both streams. It enables filtering, humidity control and heat recovery, in winter and summer.",
         "Erst dieser dritte Typ kontrolliert beide Ströme. Das ermöglicht Filter, Feuchte und Wärmerückgewinnung, Winter wie Sommer."),
    ]
    TOPIC_ENDS = ("intro", "supply")

    CENTERS = (
        np.array([-4.3, 0.52, 0.0]),
        np.array([0.0, 0.52, 0.0]),
        np.array([4.3, 0.52, 0.0]),
    )
    ROOM_W, ROOM_H = GRUNDTYP_W, GRUNDTYP_H
    SUPPLY_M, EXTRACT_M = 0.6, 2.12

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Three basic mechanical types", "Drei mechanische Grundtypen"))
        din = _din_ref(_references.cite("din-en-16798-3"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        metre, floor_y = outline_metre(self.ROOM_H), outline_floor_y(float(self.CENTERS[0][1]), self.ROOM_H)
        wall, half = _manim_module.ROOM_WALL_M * metre, self.ROOM_W / 2
        y_lo, y_hi, hole = floor_y + self.SUPPLY_M * metre, floor_y + self.EXTRACT_M * metre, 0.5 * metre
        shells = [_room(c, self.ROOM_W, self.ROOM_H, real=True) for c in self.CENTERS]
        rooms = VGroup(*[s[0] for s in shells])
        floors = VGroup(*[s[1] for s in shells])
        people = VGroup(*[_stand(c, self.ROOM_H, c[0] - half + wall + 2.45 * metre, real=True) for c in self.CENTERS])
        furniture = VGroup(*[_furnish_room(c, self.ROOM_H) for c in self.CENTERS])
        colours = (P_ORANGE, P_CYAN, P_GREEN)

        headers = VGroup(*[
            Text(t, font_size=BODY_FONT_SIZE, color=c).move_to(np.array([cx[0], 2.06, 0.0]))
            for t, c, cx in zip((tr("Extract-only system", "Abluftanlage"), tr("Supply-only system", "Zuluftanlage"), tr("Supply/extract system", "Zu-/Abluftanlage")), colours, self.CENTERS)
        ])

        def left_x(c):
            return float(c[0]) - half + wall / 2

        def right_x(c):
            return float(c[0]) + half - wall / 2

        def _crossing(c):
            """〰️ Outdoors → low supply opening → past the feet of the person → over the head → high opening → outdoors."""
            x_in = float(c[0]) - half + wall
            return VGroup(*[
                smooth_path([np.array([c[0] - half - 0.68, y_lo + dy, 0.0]), np.array([c[0] - half + wall, y_lo + dy, 0.0]),
                             np.array([x_in + (1.15 - dy) * metre, y_lo + 0.06 + dy, 0.0]), np.array([x_in + (1.72 - dy) * metre, floor_y + 1.45 * metre + dy, 0.0]),
                             np.array([x_in + 2.25 * metre, y_hi + 0.04 + 0.7 * dy, 0.0]), np.array([c[0] + half - wall, y_hi + 0.6 * dy, 0.0]), np.array([c[0] + half + 0.68, y_hi + 0.6 * dy, 0.0])])
                for dy in (-0.1, 0.0, 0.1)
            ])

        c0, c1, c2 = self.CENTERS
        paths = [_crossing(c) for c in self.CENTERS]
        inlets = [_passive_vent(left_x(c0), y_lo, wall, hole), *[_wall_fan(left_x(c), y_lo, wall, hole) for c in (c1, c2)]]
        outlets = [_wall_fan(right_x(c0), y_hi, wall, hole), _joints(right_x(c1), y_hi, wall, hole), _wall_fan(right_x(c2), y_hi, wall, hole)]
        ends = [(inlets[0], outlets[0][0]), (inlets[1][0], outlets[1]), (inlets[2][0], outlets[2][0])]
        fans = [[outlets[0][1]], [inlets[1][1]], [inlets[2][1], outlets[2][1]]]

        names = [VGroup(Text(tr("Supply", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(np.array([c[0] - half - 0.47, y_lo - 0.36, 0.0])),
                        Text(tr("Extract", "Abluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(np.array([c[0] + half + 0.46, y_hi + 0.34, 0.0]))) for c in self.CENTERS]
        washes = [Rectangle(width=self.ROOM_W - 2 * wall, height=_manim_module.ROOM_CLEAR_M[1] * metre, stroke_width=0, fill_color=colour, fill_opacity=0.0).move_to(
            np.array([c[0], floor_y + _manim_module.ROOM_CLEAR_M[1] * metre / 2, 0.0])).set_z_index(-1) for c, colour in zip(self.CENTERS, colours)]

        def _row(texts, y, tints):
            return [Text(t, font_size=LABEL_FONT_SIZE, color=tint).move_to(np.array([c[0], y, 0.0])) for t, tint, c in zip(texts, tints, self.CENTERS)]

        pressure = [Text(t, font_size=BODY_FONT_SIZE, color=tint).move_to(np.array([c[0], -0.98, 0.0])) for t, tint, c in
                    zip((tr("− negative pressure", "− Unterdruck"), tr("+ positive pressure", "+ Überdruck"), tr("= balanced", "= ausgeglichen")), colours, self.CENTERS)]
        port_tags = _row((tr("Unfiltered outdoor air", "Außenluft ungefiltert"), tr("Exhaust through leaks", "Abluft über Fugen"), tr("both flows ducted", "beide Ströme geführt")), -1.40, (P_WHITE, P_WHITE, P_GREEN))

        verdict = Text(
            tr("only with both flows ducted → filtering, humidity control, heat recovery possible", "erst beide Ströme geführt → Filter, Feuchte, Wärmerückgewinnung möglich"),
            font_size=BODY_FONT_SIZE, color=P_GREEN,
        ).move_to(np.array([0.0, -2.12, 0.0]))

        running = {"streams": [], "fans": []}

        def machines(rt):
            if not running["streams"]:
                return []
            return [_streams(running["streams"], rt, speed=0.42, waves=5), *_spin(running["fans"], rt)]

        hub = np.array([0.0, 0.62, 0.0])
        fan = _fan(hub, radius=0.95)
        draught = [Line(hub + np.array([-3.2, dy, 0.0]), hub + np.array([3.2, dy, 0.0])) for dy in (-0.5, 0.0, 0.5)]
        self.play(FadeIn(fan), run_time=0.5)
        self.play(*_spin([fan], 1.6), _streams([(draught, P_CYAN)], 1.6, speed=0.5, waves=5), run_time=1.6)
        small = [_fan(hub, radius=0.95).seek(fan.elapsed) for _ in self.CENTERS]
        self.remove(fan)
        self.add(*washes, *small)
        self.play(*[f.animate.scale(0.32).move_to(c) for f, c in zip(small, self.CENTERS)], run_time=0.8)
        self.play(
            *[FadeOut(f, scale=0.6) for f in small],
            LaggedStart(*[Create(r) for r in rooms], lag_ratio=0.22),
            LaggedStart(*[Create(f) for f in floors], lag_ratio=0.22),
            LaggedStart(*[FadeIn(p) for p in people], lag_ratio=0.22),
            LaggedStart(*[FadeIn(f) for f in furniture], lag_ratio=0.22),
            LaggedStart(*[FadeIn(h, shift=DOWN * 0.1) for h in headers], lag_ratio=0.22),
            run_time=2.0,
        )
        level = lambda x, y, color: Arrow(np.array([x - 0.42, y, 0.0]), np.array([x + 0.42, y, 0.0]), buff=0, color=color, stroke_width=5, max_tip_length_to_length_ratio=0.28).set_z_index(7)
        both = [VGroup(level(left_x(c), y_lo, P_CYAN), level(right_x(c), y_hi, P_ORANGE)) for c in self.CENTERS]
        for pair in both:
            self.play(*[GrowArrow(arrow) for arrow in pair], run_time=0.5)
        hold_for(self, self.NARRATION, "intro", used=0.3 + 0.5 + 1.6 + 0.8 + 2.0 + 1.5)
        self.play(*[FadeOut(pair) for pair in both], run_time=0.3)

        for k, key in enumerate(("exhaust", "supply", "balanced")):
            caption = carry_caption(self, caption, subtitle_text(self.NARRATION, key), machines) if running["streams"] else swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            # The fan comes first — it is what makes the type; the opening it depends on follows, then the air moves.
            driven, passive = (ends[k][1], ends[k][0]) if k == 0 else ends[k]
            self.play(FadeIn(driven), *machines(0.8), run_time=0.8)
            self.play(FadeIn(passive), FadeIn(names[k]), *machines(0.8), run_time=0.8)
            running["streams"].append((paths[k], P_CYAN, P_ORANGE))
            running["fans"].extend(fans[k])
            self.play(*machines(2.0), run_time=2.0)
            self.play(washes[k].animate.set_fill(opacity=0.16), FadeIn(pressure[k]), *machines(0.8), run_time=0.8)
            self.play(FadeIn(port_tags[k]), *machines(0.6), run_time=0.6)
            hold_for(self, self.NARRATION, key, during=machines)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "verdict"), machines)
        edge = float(c1[0]) + half + 0.07
        pick = Rectangle(width=2 * (float(c2[0]) - edge), height=4.0, color=P_GREEN, stroke_width=2.8).move_to(np.array([c2[0], 0.36, 0.0])).set_z_index(11)
        veil = Rectangle(width=edge + 7.2, height=4.1, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=0.72).move_to(np.array([(edge - 7.2) / 2, 0.36, 0.0])).set_z_index(10)
        self.play(Create(pick), FadeIn(veil), FadeOut(names[1][1]), *machines(1.0), run_time=1.0)
        running["streams"] = running["streams"][2:]
        self.play(FadeIn(verdict, shift=UP * 0.12), *machines(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "verdict", during=machines)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Heat recovery: one definition of η for winter and summer
class Beat2_Waermerueckgewinnung(Scene):
    NARRATION = [
        ("intro",
         "Once both streams are ducted, we can lead them past each other in the plate heat exchanger without mixing them.",
         "Sind beide Ströme geführt, können wir sie im Plattenwärmeübertrager aneinander vorbeileiten, ohne dass sie sich mischen."),
        ("winter",
         "In winter the 20 °C warm extract air gives heat to the 0 °C cold outdoor air. The supply air thus rises to 16 °C.",
         "Im Winter gibt die 20 °C warme Abluft dabei Wärme an die 0 °C kalte Außenluft ab. Die Zuluft steigt so auf 16 °C."),
        ("formula",
         r"The temperature change ratio $\eta$ measures this: the warming of the supply air, divided by the extract-to-outdoor difference.",
         r"Das misst der Temperaturänderungsgrad $\eta$: die Erwärmung der Zuluft, geteilt durch die Differenz zwischen Abluft und Außenluft."),
        ("winter_bars",
         r"Without recovery we lose $1500\,\mathrm{W}$ in winter. At $\eta = 0.8$ only the share $1-\eta$ of it remains as a loss, which is $300\,\mathrm{W}$.",
         r"Ohne Rückgewinnung verlieren wir im Winter $1500\,\mathrm{W}$. Bei $\eta = 0{,}8$ bleibt davon nur der Anteil $1-\eta$ als Verlust, das sind $300\,\mathrm{W}$."),
        ("summer",
         r"In summer the same definition holds: between $32\,\mathrm{°C}$ outdoors and $26\,\mathrm{°C}$ extract air lie $6\,\mathrm{K}$. We recover almost $5\,\mathrm{K}$ of them, now as cold recovery.",
         r"Im Sommer gilt dieselbe Definition: Zwischen $32\,\mathrm{°C}$ außen und $26\,\mathrm{°C}$ Abluft liegen $6\,\mathrm{K}$. Fast $5\,\mathrm{K}$ davon holen wir zurück, jetzt als Kälterückgewinnung."),
        ("summer_bars",
         r"Here, too, the bar shrinks: the sensible load $\dot{Q}_{V,sens}$ drops from $450\,\mathrm{W}$ to about $90\,\mathrm{W}$.",
         r"Auch hier schrumpft der Balken: Die sensible Last $\dot{Q}_{V,sens}$ sinkt von $450\,\mathrm{W}$ auf rund $90\,\mathrm{W}$."),
        ("latent",
         r"The exchanger can do no more: It transfers sensible heat only, no moisture. The latent part $\dot{Q}_{V,lat}$ stays: $810\,\mathrm{W}$ in summer, $770\,\mathrm{W}$ in winter.",
         r"Mehr kann der Übertrager nicht: Er überträgt nur sensible Wärme, keine Feuchte. Der latente Anteil $\dot{Q}_{V,lat}$ bleibt: $810\,\mathrm{W}$ im Sommer, $770\,\mathrm{W}$ im Winter."),
        ("latent_use",
         "Cooling has to dehumidify this part. By convention the heating load does not count it, it only costs when we humidify.",
         "Die Kühltechnik muss diesen Anteil entfeuchten. Die Heizlast zählt ihn per Konvention nicht, er kostet erst beim Befeuchten."),
        ("close",
         r"So one definition is enough for both seasons: heating calculates with $300\,\mathrm{W}$, cooling with $90\,\mathrm{W}$ sensible and $810\,\mathrm{W}$ latent.",
         r"Eine Definition genügt also für beide Jahreszeiten: Die Heizung rechnet mit $300\,\mathrm{W}$, die Kühltechnik mit $90\,\mathrm{W}$ sensibel und $810\,\mathrm{W}$ latent."),
    ]
    TOPIC_ENDS = ("formula", "winter_bars", "summer_bars", "latent_use")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Heat recovery in a plate heat exchanger", "Wärmerückgewinnung im Plattenübertrager"))
        din = _din_ref(_references.cite("din-en-308"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        season = ValueTracker(0.0)
        gain = ValueTracker(0.0)

        def t_aul():
            return THETA_E_WINTER + (THETA_E_SUMMER - THETA_E_WINTER) * season.get_value()

        def t_abl():
            return THETA_I_WINTER + (THETA_I_SUMMER - THETA_I_WINTER) * season.get_value()

        def t_zul():
            return t_aul() + gain.get_value() * (t_abl() - t_aul())

        def t_fol():
            return t_abl() - gain.get_value() * (t_abl() - t_aul())

        core_c = np.array([-2.72, 0.87, 0.0])
        core_w, core_h, channel = 3.3, 2.5, 0.52
        y_sup, y_exh = core_c[1] + core_h / 4, core_c[1] - core_h / 4
        core_l, core_r = core_c[0] - core_w / 2, core_c[0] + core_w / 2
        x_in, x_out = core_l - 0.95, core_r + 0.95
        core = Rectangle(width=core_w, height=core_h, color=P_WHITE, stroke_width=3.0).move_to(core_c)
        plate = Rectangle(width=core_w, height=0.07, stroke_width=1.2, stroke_color=P_TEAL, fill_color=P_TEAL, fill_opacity=0.9).move_to(core_c)
        fins = VGroup(*[
            Line(np.array([x, core_c[1] - 0.2, 0.0]), np.array([x, core_c[1] + 0.2, 0.0]), color=P_TEAL, stroke_width=1.8)
            for x in np.linspace(core_l + 0.2, core_r - 0.2, 16)
        ])
        stubs = VGroup(*[
            Line(np.array([xa, y + s * channel, 0.0]), np.array([xb, y + s * channel, 0.0]), color=P_WHITE, stroke_width=2.4)
            for y in (y_sup, y_exh) for s in (-1, 1)
            for xa, xb in ((x_in, core_l), (core_r, x_out))
        ])
        # The duct mouths are open: the core wall is cut away over the clear height of both channels.
        mouths = VGroup(*[Rectangle(width=0.07, height=2 * channel - 0.04, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([x, y, 0.0])) for x in (core_l, core_r) for y in (y_sup, y_exh)])
        fans = [_fan(np.array([(x_in + core_l) / 2, y_sup, 0.0]), radius=0.3),
                _fan(np.array([(x_out + core_r) / 2, y_exh, 0.0]), radius=0.3)]
        core_tag = Text(tr("Plate heat exchanger", "Plattenwärmeübertrager"), font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(np.array([core_c[0], core_c[1] - core_h / 2 - 0.255, 0.0]))

        lanes = (-0.2, 0.2)
        supply = VGroup(*[Line(np.array([x_in, y_sup + dy, 0.0]), np.array([x_out, y_sup + dy, 0.0])) for dy in lanes])
        exhaust = VGroup(*[Line(np.array([x_out, y_exh + dy, 0.0]), np.array([x_in, y_exh + dy, 0.0])) for dy in lanes])

        def heat_arrows(up: bool):
            ya, yb = (core_c[1] - 0.36, core_c[1] + 0.40) if up else (core_c[1] + 0.36, core_c[1] - 0.40)
            return VGroup(*[
                Arrow(np.array([x, ya, 0.0]), np.array([x, yb, 0.0]), buff=0, color=P_YELLOW, stroke_width=6,
                      max_tip_length_to_length_ratio=0.32)
                for x in (core_c[0] - 1.0, core_c[0], core_c[0] + 1.0)
            ])

        arrows_up, arrows_down = heat_arrows(True), heat_arrows(False)

        aul_box, aul_read = _temp_port(tr("Outdoor air", "Außenluft"), t_aul, np.array([x_in - 0.75, y_sup, 0.0]))
        zul_box, zul_read = _temp_port(tr("Supply air", "Zuluft"), t_zul, np.array([x_out + 0.75, y_sup, 0.0]))
        abl_box, abl_read = _temp_port(tr("Extract air", "Abluft"), t_abl, np.array([x_out + 0.75, y_exh, 0.0]), P_ORANGE)
        fol_box, fol_read = _temp_port(tr("Exhaust air", "Fortluft"), t_fol, np.array([x_in - 0.75, y_exh, 0.0]))

        def stream_color(t_from, t_to):
            def fn(t):
                f = float(np.clip((t - 0.95 / (core_w + 1.9)) / (core_w / (core_w + 1.9)), 0.0, 1.0))
                f = f * f * (3.0 - 2.0 * f)
                return _air_color(t_from() + f * (t_to() - t_from()))
            return fn

        supply_tint, exhaust_tint = stream_color(t_aul, t_zul), stream_color(t_abl, t_fol)
        air = [(list(supply), supply_tint), (list(exhaust), exhaust_tint)]

        def channel_fill(y: float, tint, reverse: bool):
            """🌈 Air in one channel as strips whose colour is the air temperature at that point of the way."""
            n, width = 26, x_out - x_in
            strips = VGroup(*[Rectangle(width=width / n, height=2 * channel - 0.05, stroke_width=0, fill_opacity=0.34).move_to(np.array([x_in + (i + 0.5) * width / n, y, 0.0])) for i in range(n)])

            def paint(group):
                for i, strip in enumerate(group):
                    u = (i + 0.5) / n
                    strip.set_fill(tint(1.0 - u if reverse else u), opacity=0.34)

            strips.add_updater(paint)
            paint(strips)
            return strips.set_z_index(-1)

        channels = VGroup(channel_fill(y_sup, supply_tint, False), channel_fill(y_exh, exhaust_tint, True))
        sides = VGroup(*[Text(word, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([x, core_c[1] + core_h / 2 + 0.3, 0.0])) for word, x in ((tr("outside", "außen"), x_in - 0.75), (tr("inside", "innen"), x_out + 0.75))])
        running = []

        def exchanger(rt):
            if not running:
                return []
            return [_live_flow(air, rt, speed=0.3, waves=7), *_spin(fans, rt)]

        chip_winter = _math_chip(r"\text{Winter}", P_BLUE).move_to(np.array([core_c[0], core_c[1] + core_h / 2 + 0.36, 0.0]))
        chip_summer = _math_chip(tr(r"\text{Summer}", r"\text{Sommer}"), P_ORANGE).move_to(chip_winter)

        eta_read = math_readout(lambda: rf"\eta = {label_number(gain.get_value(), 2)}",
                                np.array([float(core_tag.get_right()[0]) + 0.35, float(core_tag.get_center()[1]), 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW)

        def eta_panel(value_src):
            row, box, items = math_panel([
                ("eta", r"\eta", P_YELLOW), (None, "=", P_WHITE),
                ("frac",
                 rf"\frac{{\textcolor{{{P_CYAN}}}{{\theta_{{\mathrm{{ZUL}}}} - \theta_{{\mathrm{{AUL}}}}}}}}"
                 rf"{{\textcolor{{{P_ORANGE}}}{{\theta_{{\mathrm{{ABL}}}} - \theta_{{\mathrm{{AUL}}}}}}}}",
                 P_WHITE),
                (None, "=", P_WHITE),
                ("val", value_src, P_YELLOW),
            ], color=P_YELLOW, edge_buff=1.86)
            items["num"], items["den"] = items["frac"][0][0], items["frac"][0][2]
            return row, box, items

        def loss_panel(value_src):
            return math_panel([
                ("q", r"\dot{Q}_{\mathrm{V,WRG}}", P_RED), (None, "=", P_WHITE),
                ("sens", r"\dot{Q}_{\mathrm{V,sens}}", P_RED), (None, r"\cdot", P_WHITE),
                ("eta", r"(1-\eta)", P_GREEN), (None, "=", P_WHITE),
                ("val", value_src, P_RED),
            ], color=P_GREEN, edge_buff=1.86)

        self.play(Create(core), Create(plate), FadeIn(fins), run_time=1.2)
        self.add(mouths)
        self.play(FadeIn(mouths), Create(stubs), FadeIn(core_tag), FadeIn(sides), FadeIn(fans[0]), FadeIn(fans[1]), run_time=0.8)
        self.add(channels)
        self.play(FadeIn(channels), FadeIn(aul_box), FadeIn(zul_box), FadeIn(abl_box), FadeIn(fol_box), FadeIn(chip_winter), run_time=0.8)
        self.add(aul_read, zul_read, abl_read, fol_read)
        running.append(True)
        hold_for(self, N, "intro", used=0.3 + 2.8, during=exchanger)

        caption = carry_caption(self, caption, subtitle_text(N, "winter"), exchanger)
        self.play(LaggedStart(*[GrowArrow(a) for a in arrows_up], lag_ratio=0.25), *exchanger(3.2), run_time=3.2)
        self.remove(*arrows_up)
        self.add(arrows_up)
        self.play(*exchanger(2.4), run_time=2.4)
        self.play(gain.animate(rate_func=smooth).set_value(ETA_WRG), *exchanger(3.0), run_time=3.0)
        hold_for(self, N, "winter", during=exchanger)

        caption = carry_caption(self, caption, subtitle_text(N, "formula"), exchanger)
        eq, eq_box, items = eta_panel(tr(r"\frac{16\,\mathrm{K}}{20\,\mathrm{K}} = 0.8", r"\frac{16\,\mathrm{K}}{20\,\mathrm{K}} = 0{,}8"))
        self.play(FadeIn(eq), Create(eq_box), *exchanger(1.2), run_time=1.2)
        ring_num = highlight_param(items, "num", color=P_CYAN)

        def port_rings(*boxes, color):
            return VGroup(*[SurroundingRectangle(box, color=color, buff=0.07, corner_radius=0, stroke_width=3.2) for box in boxes])

        rings_num = port_rings(zul_box, aul_box, color=P_CYAN)
        self.play(*exchanger(1.0), run_time=1.0)
        self.play(Create(ring_num), Create(rings_num), *exchanger(0.9), run_time=0.9)
        self.play(*exchanger(0.8), run_time=0.8)
        ring_den, rings_den = highlight_param(items, "den", color=P_ORANGE), port_rings(abl_box, aul_box, color=P_ORANGE)
        self.play(FadeOut(ring_num), FadeOut(rings_num), *exchanger(0.3), run_time=0.3)
        self.play(Create(ring_den), Create(rings_den), *exchanger(0.9), run_time=0.9)
        hold_for(self, N, "formula", during=exchanger)
        self.play(FadeOut(ring_den), FadeOut(rings_den), *exchanger(0.25), run_time=0.25)
        self.add(eta_read)

        bx0, unit = 1.82, 0.00212
        y_w, y_s = 1.32, -0.38

        def seg(x_from, width, color, y, opacity=0.78):
            return Rectangle(width=max(width, 0.002), height=0.40, color=color, fill_color=color, fill_opacity=opacity,
                             stroke_width=1.2).move_to(np.array([x_from + width / 2, y, 0.0]))

        def head(text, color, y):
            label = Text(text, font_size=LABEL_FONT_SIZE, color=color)
            return label.move_to(np.array([bx0 + label.width / 2, y + 0.92, 0.0]))

        def name(src, x, y, color):
            return math_label(src, np.array([x, y + 0.46, 0.0]), size=LABEL_FONT_SIZE, color=color)

        def value(src, x, y, color):
            return math_label(src, np.array([x, y - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=color)

        caption = carry_caption(self, caption, subtitle_text(N, "winter_bars"), exchanger)
        full_w = Q_V_WINTER * unit
        w_head = head(tr("Winter · Heating", "Winter · Heizung"), P_ORANGE, y_w)
        w_name = name(r"\dot{Q}_{\mathrm{V,sens}}", bx0 + full_w / 2, y_w, P_RED)
        w_full = seg(bx0, full_w, P_RED, y_w)
        wf = ValueTracker(0.0)
        w_read = math_readout(lambda: rf"{label_number(Q_V_WINTER * wf.get_value())}\,\mathrm{{W}}",
                              np.array([bx0 + full_w / 2, y_w - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_RED,
                              edge="center")
        self.add(w_read)
        self.play(FadeIn(w_head), FadeIn(w_name), GrowFromEdge(w_full, LEFT), wf.animate.set_value(1.0),
                  *exchanger(1.4), run_time=1.4)
        self.remove(w_read)
        w_val = value(rf"{label_number(Q_V_WINTER)}\,\mathrm{{W}}", bx0 + full_w / 2, y_w, P_RED)
        self.add(w_val)
        self.play(*exchanger(3.4), run_time=3.4)
        w_green = seg(bx0, full_w * ETA_WRG, P_GREEN, y_w)
        w_rest = seg(bx0 + full_w * ETA_WRG, full_w * (1 - ETA_WRG), P_RED, y_w)
        w_green_val = value(rf"−{label_number(Q_V_WINTER * ETA_WRG)}\,\mathrm{{W}}", bx0 + full_w * ETA_WRG / 2, y_w, P_GREEN)
        w_rest_val = value(rf"{label_number(Q_V_WINTER * (1 - ETA_WRG))}\,\mathrm{{W}}",
                           bx0 + full_w * (ETA_WRG + (1 - ETA_WRG) / 2), y_w, P_RED)
        lp = loss_panel(r"300\,\mathrm{W}")

        def recover(green, share):
            """♻️ The recovered piece fills exactly what the shrinking loss bar gives up, so the two never overlap or part."""
            def build(piece, alpha):
                width = max(0.004, float(share.mobject.get_left()[0]) - bx0)
                piece.stretch_to_fit_width(width).move_to(np.array([bx0 + width / 2, piece.get_y(), 0.0]))
            return UpdateFromAlphaFunc(green, build)

        late = squish_rate_func(smooth, 0.8, 1.0)
        self.play(w_share := stage.transition("ventilation.mechanical.heat-recovery.winter-bar-share", source=w_full, target=w_rest), recover(w_green, w_share),
                  fade_through(stage.transition("ventilation.mechanical.heat-recovery.winter-value-remaining", source=w_val, target=w_rest_val)), FadeIn(w_green_val, rate_func=late),
                  fade_through(stage.transition("ventilation.mechanical.heat-recovery.winter-formula-to-loss", source=eq, target=lp[0])), stage.transition("ventilation.mechanical.heat-recovery.winter-box-to-loss", source=eq_box, target=lp[1]),
                  *exchanger(2.0), run_time=2.0)
        hold_for(self, N, "winter_bars", during=exchanger)

        caption = carry_caption(self, caption, subtitle_text(N, "summer"), exchanger)
        eq2, eq2_box, items2 = eta_panel(tr(r"\frac{5\,\mathrm{K}}{6\,\mathrm{K}} \approx 0.8", r"\frac{5\,\mathrm{K}}{6\,\mathrm{K}} \approx 0{,}8"))
        self.play(fade_through(stage.transition("ventilation.mechanical.heat-recovery.season-chip-summer", source=chip_winter, target=chip_summer)),
                  stage.transition("ventilation.mechanical.heat-recovery.season-arrows-down", source=arrows_up, target=arrows_down),
                  season.animate(rate_func=smooth).set_value(1.0),
                  fade_through(stage.transition("ventilation.mechanical.heat-recovery.loss-to-efficiency-formula", source=lp[0], target=eq2)), stage.transition("ventilation.mechanical.heat-recovery.loss-to-efficiency-box", source=lp[1], target=eq2_box),
                  *exchanger(3.0), run_time=3.0)
        ring_val = highlight_param(items2, "val", color=P_YELLOW)
        rings_val = port_rings(zul_box, aul_box, color=P_YELLOW)
        self.play(*exchanger(4.4), run_time=4.4)
        self.play(Create(ring_val), Create(rings_val), *exchanger(1.0), run_time=1.0)
        hold_for(self, N, "summer", during=exchanger)
        self.play(FadeOut(ring_val), FadeOut(rings_val), *exchanger(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "summer_bars"), exchanger)
        sens_w, lat_w = Q_V_SENS_SUMMER * unit, Q_V_LAT_SUMMER * unit
        s_head = head(tr("Summer · Cooling", "Sommer · Kühltechnik"), P_CYAN, y_s)
        s_name = name(r"\dot{Q}_{\mathrm{V,sens}}", bx0 + sens_w / 2, y_s, P_RED)
        l_name = name(r"\dot{Q}_{\mathrm{V,lat}}", bx0 + sens_w + lat_w / 2, y_s, P_CYAN)
        s_full = seg(bx0, sens_w, P_RED, y_s)
        l_full = seg(bx0 + sens_w, lat_w, P_CYAN, y_s)
        sf = ValueTracker(0.0)
        s_read = math_readout(lambda: rf"{label_number(Q_V_SENS_SUMMER * sf.get_value())}\,\mathrm{{W}}",
                              np.array([bx0 + sens_w / 2, y_s - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_RED,
                              edge="center")
        l_read = math_readout(lambda: rf"{label_number(Q_V_LAT_SUMMER * sf.get_value())}\,\mathrm{{W}}",
                              np.array([bx0 + sens_w + lat_w / 2, y_s - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN,
                              edge="center")
        self.add(s_read, l_read)
        self.play(FadeIn(s_head), FadeIn(s_name), FadeIn(l_name), GrowFromEdge(s_full, LEFT), GrowFromEdge(l_full, LEFT),
                  sf.animate.set_value(1.0), *exchanger(1.4), run_time=1.4)
        self.remove(s_read, l_read)
        s_val = value(rf"{label_number(Q_V_SENS_SUMMER)}\,\mathrm{{W}}", bx0 + sens_w / 2, y_s, P_RED)
        l_val = value(rf"{label_number(Q_V_LAT_SUMMER)}\,\mathrm{{W}}", bx0 + sens_w + lat_w / 2, y_s, P_CYAN)
        self.add(s_val, l_val)
        self.play(*exchanger(2.8), run_time=2.8)
        s_green = seg(bx0, sens_w * ETA_WRG, P_GREEN, y_s)
        s_rest = seg(bx0 + sens_w * ETA_WRG, sens_w * (1 - ETA_WRG), P_RED, y_s)
        s_green_val = value(rf"−{label_number(Q_V_SENS_SUMMER * ETA_WRG)}\,\mathrm{{W}}", bx0 + sens_w * ETA_WRG / 2, y_s, P_GREEN)
        s_rest_val = value(rf"{label_number(Q_V_SENS_SUMMER * (1 - ETA_WRG))}\,\mathrm{{W}}", 0.0, y_s, P_RED).move_to(np.array([bx0 + sens_w * (1 - (1 - ETA_WRG) / 2), y_s + 0.46, 0.0]))
        sp = math_panel([
            ("q", r"\dot{Q}_{\mathrm{V,sens,WRG}}", P_RED), (None, "=", P_WHITE),
            ("sens", r"\dot{Q}_{\mathrm{V,sens}}", P_RED), (None, r"\cdot", P_WHITE),
            ("eta", r"(1-\eta)", P_GREEN), (None, r"\approx", P_WHITE),
            ("val", r"90\,\mathrm{W}", P_RED),
        ], color=P_GREEN, edge_buff=1.86)
        self.play(s_share := stage.transition("ventilation.mechanical.heat-recovery.summer-bar-share", source=s_full, target=s_rest), recover(s_green, s_share), FadeOut(s_name),
                  fade_through(stage.transition("ventilation.mechanical.heat-recovery.summer-value-remaining", source=s_val, target=s_rest_val)), FadeIn(s_green_val, rate_func=late),
                  fade_through(stage.transition("ventilation.mechanical.heat-recovery.efficiency-to-sensible-formula", source=eq2, target=sp[0])), stage.transition("ventilation.mechanical.heat-recovery.efficiency-to-sensible-box", source=eq2_box, target=sp[1]),
                  *exchanger(2.0), run_time=2.0)
        hold_for(self, N, "summer_bars", during=exchanger)

        caption = carry_caption(self, caption, subtitle_text(N, "latent"), exchanger)
        w_lat_x, w_lat_w = bx0 + full_w, Q_V_LAT_WINTER * unit
        w_lat = seg(w_lat_x, w_lat_w, P_CYAN, y_w)

        def in_bar(word: str, x: float, y: float):
            return Text(word, font_size=LABEL_FONT_SIZE, color=P_DEEP_DARK).move_to(np.array([x, y, 0.0]))

        keep = VGroup(in_bar(tr("unchanged", "unverändert"), bx0 + sens_w + lat_w / 2, y_s), in_bar(tr("unchanged", "unverändert"), w_lat_x + w_lat_w / 2, y_w))
        w_lat_marks = VGroup(name(r"\dot{Q}_{\mathrm{V,lat}}", w_lat_x + w_lat_w / 2, y_w, P_CYAN), value(rf"{label_number(Q_V_LAT_WINTER)}\,\mathrm{{W}}", w_lat_x + w_lat_w / 2, y_w, P_CYAN))
        lp2 = math_panel([
            ("sens", r"\dot{Q}_{\mathrm{V,sens}}\cdot(1-\eta)", P_RED), (None, "+", P_WHITE),
            ("lat", r"\dot{Q}_{\mathrm{V,lat}}", P_CYAN), (None, "=", P_WHITE),
            ("val", r"90\,\mathrm{W} + 810\,\mathrm{W} = 900\,\mathrm{W}", P_WHITE),
        ], color=P_CYAN, edge_buff=1.86)
        self.play(fade_through(stage.transition("ventilation.mechanical.heat-recovery.sensible-to-latent-formula", source=sp[0], target=lp2[0])), stage.transition("ventilation.mechanical.heat-recovery.sensible-to-latent-box", source=sp[1], target=lp2[1]),
                  *exchanger(1.6), run_time=1.6)
        self.play(*exchanger(4.9), run_time=4.9)
        self.play(FadeIn(keep[0]), *exchanger(0.6), run_time=0.6)
        self.play(*exchanger(1.3), run_time=1.3)
        self.play(GrowFromEdge(w_lat, LEFT), *exchanger(1.0), run_time=1.0)
        self.play(FadeIn(w_lat_marks), FadeIn(keep[1]), *exchanger(0.6), run_time=0.6)
        hold_for(self, N, "latent", during=exchanger)

        caption = carry_caption(self, caption, subtitle_text(N, "latent_use"), exchanger)
        uses = VGroup(in_bar(tr("dehumidify", "entfeuchten"), bx0 + sens_w + lat_w / 2, y_s), in_bar(tr("humidify", "befeuchten"), w_lat_x + w_lat_w / 2, y_w))
        marks = [SurroundingRectangle(bar, color=P_YELLOW, buff=0.03, corner_radius=0, stroke_width=3.2) for bar in (l_full, w_lat)]
        for k in (0, 1):
            self.play(FadeOut(keep[k]), Create(marks[k]), *exchanger(0.5), run_time=0.5)
            self.play(FadeIn(uses[k]), *exchanger(0.5), run_time=0.5)
            self.play(*exchanger(1.6), run_time=1.6)
        hold_for(self, N, "latent_use", during=exchanger)
        self.play(*[FadeOut(mark) for mark in marks], *exchanger(0.3), run_time=0.3)

        caption = carry_caption(self, caption, subtitle_text(N, "close"), exchanger)
        taken = [SurroundingRectangle(w_rest, color=P_ORANGE, buff=0.03, corner_radius=0, stroke_width=3.2), SurroundingRectangle(VGroup(s_rest, l_full), color=P_CYAN, buff=0.03, corner_radius=0, stroke_width=3.2)]
        self.play(*exchanger(2.4), run_time=2.4)
        self.play(Create(taken[0]), *exchanger(1.0), run_time=1.0)
        self.play(*exchanger(1.4), run_time=1.4)
        self.play(Create(taken[1]), *exchanger(1.0), run_time=1.0)
        hold_for(self, N, "close", during=exchanger)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Ventilation systems compared
class Beat3_Anlagenvergleich(Scene):
    NARRATION = [
        ("window",
         r"Let us compare three systems. Free window ventilation recovers nothing: at $\eta = 0$ the full ventilation loss of $1500\,\mathrm{W}$ remains.",
         r"Vergleichen wir drei Systeme. Die freie Fensterlüftung gewinnt nichts zurück: Bei $\eta = 0$ bleibt der volle Lüftungsverlust von $1500\,\mathrm{W}$."),
        ("central",
         r"A central unit with heat recovery reaches about $0.8$ to $0.9$ for $\eta$. This cuts the loss to between $300\,\mathrm{W}$ and $150\,\mathrm{W}$.",
         r"Eine zentrale Anlage mit Wärmerückgewinnung erreicht für $\eta$ rund $0{,}8$ bis $0{,}9$. Damit sinkt der Verlust auf $300\,\mathrm{W}$ bis $150\,\mathrm{W}$."),
        ("decentral",
         "Decentral push-pull units store exhaust heat in ceramic and pass it on to the supply air. Each room thus recovers 70 to 90 %.",
         "Dezentrale Pendellüfter speichern Abluftwärme in Keramik und geben sie an die Zuluft ab. Jeder Raum gewinnt so 70 bis 90 % zurück."),
        ("outro",
         r"So only the share $1-\eta$ of the winter loss remains, at $\eta = 0.9$ that is $10\,\%$. In summer we recover cold in the same way.",
         r"Vom Winterverlust bleibt also nur der Anteil $1-\eta$ übrig, bei $\eta = 0{,}9$ sind das $10\,\%$. Im Sommer gewinnen wir auf dieselbe Weise Kälte zurück."),
        ("passivhaus",
         "An open window cannot do that. So the Passivhaus leads its air through heat recovery, not through the window.",
         "Ein offenes Fenster kann das nicht. Darum führt das Passivhaus die Luft über die Wärmerückgewinnung, nicht über das Fenster."),
    ]
    TOPIC_ENDS = ("decentral", "outro")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Ventilation systems compared", "Lüftungssysteme im Vergleich"))
        din = _din_ref(_references.cite("din-1946-6"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "window"))
        self.play(FadeIn(caption), run_time=0.3)

        N = self.NARRATION
        CARD_W, CARD_TOP, CARD_BOTTOM = 4.25, 2.40, -2.28
        k, floor_y = COMPARE_METRE, -0.98
        clear_w, clear_h = 2.75, _manim_module.ROOM_CLEAR_M[1] * COMPARE_METRE
        wall, slab, roof = (v * k for v in (_manim_module.ROOM_WALL_M, ROOM_FLOOR_M, ROOM_CEILING_M))

        def path(*pts):
            return smooth_path([np.array([x, y, 0.0]) for x, y in pts])

        def loss_bar(lo, hi, color):
            """📊 Loss left over as a share of the 1500 W of an open window, ``lo`` solid and up to ``hi`` lighter, with its reading."""
            width = 1.7
            track = Rectangle(width=width, height=0.2, color=P_WHITE, stroke_width=1.6, fill_color=P_DEEP_DARK, fill_opacity=1.0)
            upper = Rectangle(width=width * hi, height=0.2, stroke_width=0, fill_color=color, fill_opacity=0.35)
            lower = Rectangle(width=width * lo, height=0.2, stroke_width=0, fill_color=color, fill_opacity=0.9)
            watts = (rf"\dot{{Q}}_{{\mathrm{{V}}}} = {label_number(Q_V_WINTER * lo)}\,\mathrm{{W}}" if lo == hi
                     else rf"\dot{{Q}}_{{\mathrm{{V}}}} = {label_number(Q_V_WINTER * lo)}\ldots{label_number(Q_V_WINTER * hi)}\,\mathrm{{W}}")
            label = math_label(watts, size=LABEL_FONT_SIZE, color=color)
            label.next_to(track, RIGHT, buff=0.18)
            return {"track": track, "upper": upper, "lower": lower, "group": VGroup(track, label)}

        def panel(px, color, main, sub, eta_src, bar, lamp_dx, window_side="left"):
            """🗂️ One system: card, heading, a room at the shared metre with its person and lamp, and below it η and the loss left over."""
            card = Rectangle(width=CARD_W, height=CARD_TOP - CARD_BOTTOM, color=color, stroke_width=2.4).move_to(np.array([px, (CARD_TOP + CARD_BOTTOM) / 2, 0.0]))
            hdr = VGroup(Text(main, font_size=BODY_FONT_SIZE, color=color).move_to(np.array([px, CARD_TOP - 0.28, 0.0])),
                         Text(sub, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([px, CARD_TOP - 0.6, 0.0])))
            eta_lbl = math_label(eta_src, size=BODY_FONT_SIZE, color=color).move_to(np.array([px, -1.50, 0.0]))
            bar["group"].move_to(np.array([px, -1.95, 0.0]))
            for fill in (bar["upper"], bar["lower"]):
                fill.move_to(bar["track"].get_center()).align_to(bar["track"], LEFT)
            centre = np.array([px + COMPARE_SHIFT, floor_y + clear_h / 2, 0.0])
            room = room_section(centre, w=clear_w, h=clear_h, wall=wall, slab=slab, ceiling=roof, window=(0.36, 0.92), window_side=window_side)
            person = staffage_motion("shared-person-neutral", unit=k, anchor=np.array([room["x_l"] + 2.1, floor_y, 0.0]), mirror=True)
            room["lamp"] = _room_lamp(room, clear_h, float(centre[0]) + lamp_dx)
            return card, hdr, eta_lbl, room, person

        def pipe(points, width: float = 0.13):
            """🚰 One continuous duct of constant width along ``points`` — white walls around a dark bore, open at both ends."""
            line = lambda w, colour: VMobject(stroke_color=colour, stroke_width=100 * w, fill_opacity=0).set_points_as_corners([np.array([x, y, 0.0]) for x, y in points])
            return VGroup(line(width + 0.05, P_WHITE), line(width, P_DEEP_DARK)).set_z_index(5)

        #region Window ventilation
        p1 = -4.45
        bar1 = loss_bar(1.0, 1.0, P_RED)
        card1, hdr1, eta1, room1, person1 = panel(
            p1, P_RED, tr("Window ventilation", "Fensterlüftung"), tr("natural, no heat recovery", "freie Lüftung ohne WRG"), r"\eta_{\mathrm{WRG}} = 0", bar1, 0.365)
        x_l, y_c, lo, hi = room1["x_l"], room1["y_c"], room1["win_lo"], room1["win_hi"]
        win1 = room1["windows"][0]
        in1 = [path((x_l - 1.05, lo + 0.18 + dy), (x_l - wall, lo + 0.16 + dy), (x_l + 0.35, lo + 0.06 + dy), (x_l + 0.75, floor_y + 0.32 + dy), (x_l + 1.25, floor_y + 0.36 + dy)) for dy in (0.0, 0.12)]
        out1 = [path((x_l + 1.25, y_c - 0.3 - dy), (x_l + 0.75, y_c - 0.2 - dy), (x_l + 0.35, hi - 0.14 - dy), (x_l - wall, hi - 0.1 - dy), (x_l - 1.05, hi + 0.02 - dy)) for dy in (0.0, 0.12)]

        def outdoor_tag(value: str, color, y: float, px: float = p1):
            return math_label(rf"{value}\,°\mathrm{{C}}", np.array([px - CARD_W / 2 + 0.5, y, 0.0]), size=BODY_FONT_SIZE, color=color)

        lbl_out1, lbl_in1 = outdoor_tag("20", P_ORANGE, hi + 0.38), outdoor_tag("0", P_BLUE, lo - 0.28)
        col1 = VGroup(card1, hdr1, room1["shell"], room1["construction"], win1["group"], person1, room1["lamp"], eta1, bar1["group"])
        #endregion

        #region Central unit on the roof with ducts under the ceiling
        p2 = 0.0
        bar2 = loss_bar(0.1, 0.2, P_GREEN)
        card2, hdr2, eta2, room2, person2 = panel(
            p2, P_BLUE, tr("Central HRV", "Zentrale WRG"), tr("central ventilation unit", "zentrales Lüftungsgerät"), tr(r"\eta_{\mathrm{WRG}} \approx 0.8 \ldots 0.9", r"\eta_{\mathrm{WRG}} \approx 0{,}8 \ldots 0{,}9"), bar2, 0.365)
        x_l2, y_c2 = room2["x_l"], room2["y_c"]
        roof_top, unit_x, x_s, x_e = y_c2 + roof, x_l2 + 0.98, x_l2 + 0.42, x_l2 + 1.44
        mvhr_box = _mvhr(np.array([unit_x, roof_top + 0.24, 0.0]), height=0.48)
        y_side, y_run, y_grille = float(mvhr_box.get_center()[1]) + 0.05, y_c2 - 0.13, y_c2 - 0.27
        left_port, right_port, bottom = float(mvhr_box.get_left()[0]), float(mvhr_box.get_right()[0]), float(mvhr_box.get_bottom()[1])
        ducts2 = VGroup(pipe([(p2 - CARD_W / 2 + 0.3, y_side), (left_port + 0.02, y_side)]), pipe([(right_port - 0.02, y_side), (p2 + CARD_W / 2 - 0.3, y_side)]),
                        pipe([(unit_x - 0.13, bottom + 0.02), (unit_x - 0.13, y_run), (x_s, y_run), (x_s, y_grille)]), pipe([(unit_x + 0.13, bottom + 0.02), (unit_x + 0.13, y_run), (x_e, y_run), (x_e, y_grille)]))
        fresh2 = [Line(np.array([p2 - CARD_W / 2 + 0.3, y_side, 0.0]), np.array([left_port, y_side, 0.0]))]
        fort2 = [Line(np.array([right_port, y_side, 0.0]), np.array([p2 + CARD_W / 2 - 0.3, y_side, 0.0]))]
        sup2 = [VMobject().set_points_as_corners([np.array([x, y, 0.0]) for x, y in ((unit_x - 0.13, bottom), (unit_x - 0.13, y_run), (x_s, y_run), (x_s, y_grille))])]
        mix2 = [path((x_s, y_grille), (x_s + 0.02 + dx, floor_y + 0.75), (x_s + 0.3 + dx, floor_y + 0.38), (x_s + 0.72 + dx, floor_y + 0.42), (x_e, floor_y + 0.8), (x_e, y_grille)) for dx in (-0.06, 0.06)]
        ext2 = [VMobject().set_points_as_corners([np.array([x, y, 0.0]) for x, y in ((x_e, y_grille), (x_e, y_run), (unit_x + 0.13, y_run), (unit_x + 0.13, bottom))])]
        lbl_supply = VGroup(math_label(r"16\,°\mathrm{C}", size=BODY_FONT_SIZE, color=P_GREEN), Text(tr("supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_GREEN)).arrange(DOWN, buff=0.1)
        lbl_supply.move_to(np.array([p2 - CARD_W / 2 + 0.5, y_c2 - 0.32, 0.0]))
        lbl_fresh, lbl_fort = outdoor_tag("0", P_BLUE, y_side - 0.32, p2), math_label(r"4\,°\mathrm{C}", np.array([p2 + CARD_W / 2 - 0.42, y_side + 0.27, 0.0]), size=BODY_FONT_SIZE, color=P_WHITE)
        lbl_fresh.move_to(np.array([p2 - CARD_W / 2 + 0.42, y_side + 0.27, 0.0]))
        col2 = VGroup(card2, hdr2, room2["shell"], room2["construction"], room2["glass"], person2, room2["lamp"], ducts2, mvhr_box, lbl_supply, lbl_fresh, lbl_fort, eta2, bar2["group"])
        #endregion

        #region Decentral push-pull unit in the outer wall
        p3 = 4.45
        bar3 = loss_bar(0.1, 0.3, P_GREEN)
        card3, hdr3, eta3, room3, person3 = panel(
            p3, P_GREEN, tr("Decentral HRV", "Dezentrale WRG"), tr("Reversing fan with ceramic core", "Pendellüfter mit Keramik"), tr(r"\eta_{\mathrm{WRG}} \approx 0.7 \ldots 0.9", r"\eta_{\mathrm{WRG}} \approx 0{,}7 \ldots 0{,}9"), bar3, 0.365, "none")
        x_l3, y_u = room3["x_l"], floor_y + 1.95 * k
        unit3 = _pendulum_unit(np.array([x_l3 - wall / 2, y_u, 0.0]), size=0.46)
        ab3 = [path((x_l3 + 1.35, y_u - 0.42 + dy), (x_l3 + 0.6, y_u - 0.12 + dy), (x_l3, y_u + dy), (x_l3 - wall, y_u + dy), (x_l3 - 1.05, y_u + 0.06 + dy)) for dy in (-0.06, 0.06)]
        zu3 = [path((x_l3 - 1.05, y_u + 0.06 + dy), (x_l3 - wall, y_u + dy), (x_l3, y_u + dy), (x_l3 + 0.6, y_u - 0.22 + dy), (x_l3 + 1.35, y_u - 0.62 + dy)) for dy in (-0.06, 0.06)]
        turns = ValueTracker(0.0)
        cycle = VGroup(*[Text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([p3, y, 0.0])) for text, color, y in
                         ((tr("70 s exhaust: core stores heat", "70 s Abluft: Keramik speichert"), P_ORANGE, 1.42), (tr("70 s supply: 16 °C into the room", "70 s Zuluft: 16 °C ins Zimmer"), P_GREEN, 1.12))])

        def lit(m, phase):
            on = int(turns.get_value() + 1e-6) % 2 == phase
            m.set_opacity(1.0 if on else 0.3)

        col3 = VGroup(card3, hdr3, room3["shell"], room3["construction"], person3, room3["lamp"], unit3, cycle, eta3, bar3["group"])
        #endregion

        active = []
        pendulum = {"out": True, "half": 0}

        def window_air(rt):
            return [_streams([(in1, P_BLUE, P_ORANGE), (out1, P_ORANGE)], rt, speed=0.4, waves=4)]

        def central_air(rt):
            ducted = _streams([(fresh2, P_BLUE), (fort2, P_WHITE), (sup2, P_GREEN), (ext2, P_ORANGE)], rt, speed=0.6, waves=3)
            ducted.mobject.set_z_index(6)
            return [ducted, _streams([(mix2, P_GREEN, P_ORANGE)], rt, speed=0.3, waves=5), *_spin([mvhr_box], rt)]

        def pendulum_air(rt):
            n = max(1, int(round(rt / 2.8)))
            flows, clips, start = [], [], pendulum["half"]
            for _ in range(n):
                out = pendulum["out"]
                flow = _streams([(ab3, P_ORANGE)] if out else [(zu3, P_BLUE, P_GREEN)], rt / n, speed=0.4, waves=5)
                flow.run_time = rt / n
                flow.finish = lambda flow=flow, settle=flow.finish: (settle(), flow.mobject.set_opacity(0.0))
                flows.append(flow)
                clips.append(_pendulum_half(unit3, pendulum["half"], rt / n))
                pendulum["out"] = not out
                pendulum["half"] += 1
            return [Succession(*flows), Succession(*clips), UpdateFromAlphaFunc(turns, lambda m, a: m.set_value(start + min(a, 0.999) * n), rate_func=linear)]

        def systems(rt):
            return [a for fn in active for a in fn(rt)]

        def grow(bar):
            return [GrowFromEdge(bar["upper"], LEFT), GrowFromEdge(bar["lower"], LEFT)]

        self.play(FadeIn(col1), run_time=1.0)
        opened = window_opening(win1, fraction=1.0).set_z_index(win1["group"].z_index)
        self.play(FadeOut(win1["sash"]), FadeIn(opened), run_time=0.8)
        active.append(window_air)
        self.play(FadeIn(lbl_in1), FadeIn(lbl_out1), *systems(1.0), run_time=1.0)
        self.play(*grow(bar1), *systems(1.0), run_time=1.0)
        hold_for(self, N, "window", used=0.3 + 1.0 + 0.8 + 1.0 + 1.0, during=systems)

        caption = carry_caption(self, caption, subtitle_text(N, "central"), systems)
        self.play(FadeIn(col2), *systems(1.0), run_time=1.0)
        active.append(central_air)
        self.play(*systems(4.8), run_time=4.8)
        self.play(*grow(bar2), *systems(1.0), run_time=1.0)
        hold_for(self, N, "central", during=systems)

        caption = carry_caption(self, caption, subtitle_text(N, "decentral"), systems)
        self.play(FadeIn(col3), *systems(1.0), run_time=1.0)
        for phase, line in enumerate(cycle):
            line.add_updater(lambda m, phase=phase: lit(m, phase))
        active.append(pendulum_air)
        self.play(*systems(2.8), run_time=2.8)
        self.play(*grow(bar3), *systems(2.8), run_time=2.8)
        hold_for(self, N, "decentral", during=systems)

        caption = carry_caption(self, caption, subtitle_text(N, "outro"), systems)
        rings = VGroup(*[SurroundingRectangle(bar["lower"], color=P_YELLOW, buff=0.07, corner_radius=0, stroke_width=3) for bar in (bar2, bar3)])
        tenths = [math_label(tr(r"\eta = 0.9:\;\;1-\eta = 10\,\%", r"\eta = 0{,}9:\;\;1-\eta = 10\,\%"), size=BODY_FONT_SIZE, color=P_YELLOW).move_to(eta) for eta in (eta2, eta3)]
        self.play(*systems(2.6), run_time=2.6)
        self.play(FadeOut(eta2), FadeOut(eta3), *systems(0.5), run_time=0.5)
        self.play(*[FadeIn(m) for m in tenths], Create(rings), *systems(1.0), run_time=1.0)
        hold_for(self, N, "outro", during=systems)

        caption = carry_caption(self, caption, subtitle_text(N, "passivhaus"), systems)
        verdict = Text(tr("Passive house: heat-recovery ventilation replaces windows", "Passivhaus: Zu-/Abluft mit WRG — Fensterlüftung entfällt als Hauptweg"), font_size=BODY_FONT_SIZE, color=P_ORANGE)
        verdict.move_to(np.array([-0.72, 2.76, 0.0]))
        ring_good = SurroundingRectangle(VGroup(card2, card3), color=P_GREEN, buff=0.07, corner_radius=0, stroke_width=4)
        self.play(FadeOut(rings), *systems(0.4), run_time=0.4)
        mark = cross_mark(size=0.3).move_to(np.array([p1 - CARD_W / 2 + 0.5, (lo + hi) / 2 + 0.02, 0.0])).set_z_index(9)
        active.remove(window_air)
        shut = window_opening(win1, fraction=0.0).set_z_index(win1["group"].z_index)
        self.play(FadeOut(opened), FadeIn(shut), Create(mark), *systems(0.8), run_time=0.8)
        self.play(FadeIn(verdict, shift=DOWN * 0.1), Create(ring_good), *systems(1.2), run_time=1.2)
        hold_for(self, N, "passivhaus", during=systems)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 – Duct cross-section from the outdoor airflow
class Beat4_Kanalquerschnitt(Scene):
    NARRATION = [
        ("intro",
         r"Such a unit needs a duct for the outdoor airflow of the house, which is $0.061\,\mathrm{m^3/s}$. Which cross-section does that take?",
         r"Zu diesem Gerät gehört ein Kanal für den Außenluftstrom des Hauses, das sind $0{,}061\,\mathrm{m^3/s}$. Welchen Querschnitt braucht er?"),
        ("continuity",
         "Continuity gives us the answer: the volume flow $q_{v,R}$ is the mean velocity $v_m$ times the cross-sectional area $A$.",
         "Die Antwort gibt uns die Kontinuität: Der Volumenstrom $q_{v,R}$ ist die mittlere Geschwindigkeit $v_m$ mal die Querschnittsfläche $A$."),
        ("vm",
         r"To keep the duct quiet we limit the velocity to about $2.5\,\mathrm{m/s}$. Through this small duct the air flows far too fast.",
         r"Damit der Kanal leise bleibt, begrenzen wir die Geschwindigkeit auf etwa $2{,}5\,\mathrm{m/s}$. Durch diesen kleinen Kanal strömt die Luft viel zu schnell."),
        ("area",
         r"If we give the same flow more area, it slows down. For the $2.5\,\mathrm{m/s}$ we need an area $A$ of about $0.0244\,\mathrm{m^2}$.",
         r"Geben wir demselben Strom mehr Fläche, dann wird er langsamer. Für die $2{,}5\,\mathrm{m/s}$ brauchen wir eine Fläche $A$, die rund $0{,}0244\,\mathrm{m^2}$ groß ist."),
        ("radius",
         r"For a round duct this area gives the radius $r$ of about $9\,\mathrm{cm}$, so a diameter of roughly $18\,\mathrm{cm}$.",
         r"Beim runden Kanal folgt aus dieser Fläche der Radius $r$. Er beträgt rund $9\,\mathrm{cm}$, der Durchmesser also etwa $18\,\mathrm{cm}$."),
        ("cooling",
         "Cooling technology needs several times more air for its load. The method stays the same, only the duct gets bigger.",
         "Die Kühltechnik braucht für ihre Last ein Vielfaches an Luft. Die Methode bleibt dieselbe, nur der Kanal wird größer."),
        ("handover",
         r"We pass on two results: $\eta$ to heating for its loss $\dot{Q}_V$, and the airflow to cooling technology for its ducts.",
         r"Zwei Ergebnisse geben wir weiter: $\eta$ an die Heizung für ihren Verlust $\dot{Q}_V$, den Luftstrom an die Kühltechnik für ihre Kanäle."),
    ]
    TOPIC_ENDS = ("continuity", "radius")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("From airflow to duct cross-section", "Vom Luftstrom zum Kanalquerschnitt"))
        din = _din_ref(_references.cite("vdi-2087"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        units_per_m, r_start = 12.0, 0.62
        r_final = float(np.sqrt(Q_VR / V_M / np.pi)) * units_per_m
        cy, disc_x, tube_x0, tube_x1 = 0.55, -1.85, -6.6, -3.85
        disc_c = np.array([disc_x, cy, 0.0])
        r = ValueTracker(r_start)
        shown = ValueTracker(0.0)

        def area():
            return np.pi * (r.get_value() / units_per_m) ** 2

        def vel():
            return Q_VR / area()

        def tube():
            """🚰 Duct in longitudinal section: air between two sheet walls, open at both ends."""
            rr = r.get_value()
            air = Rectangle(width=tube_x1 - tube_x0, height=2 * rr, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.28).move_to(np.array([(tube_x0 + tube_x1) / 2, cy, 0.0]))
            walls = [Line(np.array([tube_x0, cy + s * (rr + 0.03), 0.0]), np.array([tube_x1, cy + s * (rr + 0.03), 0.0]), color=P_WHITE, stroke_width=6) for s in (-1, 1)]
            return VGroup(air, *walls)

        def disc():
            """⭕ The same duct cut across: its clear area is the A of the formula."""
            rr = r.get_value()
            return VGroup(Circle(radius=rr, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.28).move_to(disc_c), Circle(radius=rr + 0.03, color=P_WHITE, stroke_width=6, fill_opacity=0.0).move_to(disc_c))

        def projection():
            rr = r.get_value() + 0.03
            return VGroup(*[DashedLine(np.array([tube_x1 + 0.08, cy + s * rr, 0.0]), np.array([disc_x, cy + s * rr, 0.0]), color=P_TEAL, stroke_width=1.6, dash_length=0.08) for s in (-1, 1)])

        guide_lines = always_redraw(projection)
        duct_wall = always_redraw(tube)
        duct_disc = always_redraw(disc)
        a_tag = always_redraw(lambda: math_label("A", disc_c, size=FORMULA_FONT_SIZE, color=P_WHITE))

        def view_name(text, x):
            return Text(text, font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(np.array([x, 2.02, 0.0]))

        views = VGroup(view_name(tr("along the duct", "Längsschnitt"), (tube_x0 + tube_x1) / 2), view_name(tr("across the duct", "Querschnitt"), disc_x))

        def lanes(rr):
            return [Line(np.array([tube_x0 + 0.1, cy + k * rr, 0.0]), np.array([tube_x1 - 0.1, cy + k * rr, 0.0])) for k in (-0.6, -0.2, 0.2, 0.6)]

        def duct_air(rt, speed=None):
            # The same number of particles per second passes at every size; only their pace follows the live velocity.
            pace = (0.16 + 0.16 * min(vel() / V_M, 4.0)) if speed is None else speed
            return [flow_animation([(lanes(r.get_value()), P_WHITE)], waves=3, radius=0.045, cycles=pace * rt, streak=True, peak_opacity=0.85)]

        rx = 1.25

        def line_at(y):
            return np.array([rx, y, 0.0])

        q_read = math_readout(lambda: rf"q_{{v,\mathrm{{R}}}} = {label_number(Q_VR * shown.get_value(), 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}",
                              line_at(2.02), size=BODY_FONT_SIZE, color=P_YELLOW)
        v_read = math_readout(lambda: rf"v_{{m}} = {label_number(vel(), 1)}\,\frac{{\mathrm{{m}}}}{{\mathrm{{s}}}}", line_at(1.42),
                              size=BODY_FONT_SIZE, color=P_CYAN)
        a_read = math_readout(lambda: rf"A = {label_number(area(), 4)}\,\mathrm{{m^{{2}}}}", line_at(0.82),
                              size=BODY_FONT_SIZE, color=P_BLUE)
        r_read = math_readout(lambda: rf"r = {label_number(r.get_value() / units_per_m, 3)}\,\mathrm{{m}}", line_at(0.22),
                              size=BODY_FONT_SIZE, color=P_YELLOW)
        d_read = math_readout(lambda: rf"d = 2\,r = {label_number(200 * r.get_value() / units_per_m)}\,\mathrm{{cm}}",
                              line_at(-0.36), size=BODY_FONT_SIZE, color=P_WHITE)

        v_gauge = meter("m/s", length=2.4, thickness=0.3, color=P_GREEN, vertical=False)
        v_gauge["group"] = VGroup(v_gauge["track"], v_gauge["fill"])
        v_gauge["group"].move_to(np.array([5.35, 1.42, 0.0]))
        v_scale = 8.0
        bind_meter(v_gauge, _live_value(lambda: min(vel() / v_scale, 1.0)))
        v_gauge["fill"].add_updater(lambda m: m.set_fill(P_RED if vel() > V_M * 1.001 else P_GREEN))
        limit_x = v_gauge["track"].get_left()[0] + 0.04 + (V_M / v_scale) * v_gauge["span"]
        limit = VGroup(
            Line(np.array([limit_x, 1.42 - 0.26, 0.0]), np.array([limit_x, 1.42 + 0.26, 0.0]), color=P_YELLOW, stroke_width=3),
            math_label(tr(r"2.5", r"2{,}5"), np.array([limit_x, 1.42 - 0.48, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW),
            math_label(r"v_{m}\;\text{in}\;\frac{\mathrm{m}}{\mathrm{s}}", np.array([5.35 + 0.35, 1.42 - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE),
        )

        def cont_panel():
            return math_panel([
                ("qvr", r"q_{v,\mathrm{R}}", P_YELLOW), (None, "=", P_WHITE),
                ("vm", r"v_{m}", P_CYAN), (None, r"\cdot", P_WHITE),
                ("A", "A", P_BLUE),
            ], color=P_YELLOW, edge_buff=1.86)

        def area_panel():
            return math_panel([
                ("A", "A", P_BLUE), (None, "=", P_WHITE),
                ("frac", rf"\frac{{\textcolor{{{P_YELLOW}}}{{q_{{v,\mathrm{{R}}}}}}}}{{\textcolor{{{P_CYAN}}}{{v_{{m}}}}}}", P_WHITE),
                (None, "=", P_WHITE),
                ("val", tr(r"\frac{0.061\,\frac{\mathrm{m^{3}}}{\mathrm{s}}}{2.5\,\frac{\mathrm{m}}{\mathrm{s}}} \approx 0.0244\,\mathrm{m^{2}}", r"\frac{0{,}061\,\frac{\mathrm{m^{3}}}{\mathrm{s}}}{2{,}5\,\frac{\mathrm{m}}{\mathrm{s}}} \approx 0{,}0244\,\mathrm{m^{2}}"), P_BLUE),
            ], color=P_BLUE, edge_buff=1.86)

        def radius_panel():
            return math_panel([
                ("r", "r", P_YELLOW), (None, "=", P_WHITE),
                ("root", rf"\sqrt{{\frac{{\textcolor{{{P_BLUE}}}{{A}}}}{{\pi}}}}", P_WHITE),
                (None, "=", P_WHITE),
                ("val", tr(r"\sqrt{\frac{0.0244\,\mathrm{m^{2}}}{\pi}} \approx 0.088\,\mathrm{m}", r"\sqrt{\frac{0{,}0244\,\mathrm{m^{2}}}{\pi}} \approx 0{,}088\,\mathrm{m}"), P_YELLOW),
            ], color=P_YELLOW, edge_buff=1.86)

        self.play(FadeIn(duct_wall), FadeIn(views[0]), run_time=0.6)
        self.play(FadeIn(guide_lines), FadeIn(duct_disc), FadeIn(a_tag), FadeIn(views[1]), *duct_air(0.6, 0.5), run_time=0.6)
        self.play(*duct_air(2.7, 0.5), run_time=2.7)
        self.add(q_read)
        self.play(shown.animate(rate_func=smooth).set_value(1.0), *duct_air(2.6, 0.5), run_time=2.6)
        hold_for(self, N, "intro", used=0.3 + 1.2 + 2.7 + 2.6, during=duct_air)

        caption = carry_caption(self, caption, subtitle_text(N, "continuity"), duct_air)
        cp, cp_box, cp_items = cont_panel()
        self.play(FadeIn(cp), Create(cp_box), *duct_air(1.0), run_time=1.0)
        rings = [highlight_param(cp_items, key, color=color) for key, color in
                 (("qvr", P_YELLOW), ("vm", P_CYAN), ("A", P_BLUE))]
        # One factor at a time: its ring in the formula together with its live value beside the duct.
        self.play(*duct_air(1.4), run_time=1.4)
        for ring, reading in zip(rings, (None, v_read, a_read)):
            if reading is not None:
                self.add(reading)
            self.play(Create(ring), *duct_air(0.8), run_time=0.8)
            self.play(*duct_air(0.8), run_time=0.8)
        hold_for(self, N, "continuity", during=duct_air)
        self.play(*[FadeOut(g) for g in rings], *duct_air(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "vm"), duct_air)
        self.play(FadeIn(v_gauge["group"]), FadeIn(limit), *duct_air(1.2), run_time=1.2)
        ring_v = SurroundingRectangle(v_read, color=P_RED, buff=0.05, corner_radius=0, stroke_width=3)
        self.play(*duct_air(3.8), run_time=3.8)
        self.play(Create(ring_v), *duct_air(1.2), run_time=1.2)
        hold_for(self, N, "vm", during=duct_air)
        self.play(FadeOut(ring_v), *duct_air(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "area"), duct_air)
        ap, ap_box, ap_items = area_panel()
        VGroup(ap, ap_box).scale(0.85).move_to(np.array([0.0, -1.70, 0.0]))
        self.play(fade_through(stage.transition("ventilation.mechanical.duct.continuity-to-area-formula", source=cp, target=ap)), stage.transition("ventilation.mechanical.duct.continuity-to-area-box", source=cp_box, target=ap_box), *duct_air(1.2), run_time=1.2)
        self.play(r.animate(rate_func=smooth).set_value(r_final), *duct_air(3.4), run_time=3.4)
        ring_a = SurroundingRectangle(a_read, color=P_BLUE, buff=0.05, corner_radius=0, stroke_width=3)
        ring_ok = SurroundingRectangle(v_read, color=P_GREEN, buff=0.05, corner_radius=0, stroke_width=3)
        self.play(*duct_air(2.0), run_time=2.0)
        self.play(Create(ring_a), Create(ring_ok), *duct_air(1.0), run_time=1.0)
        hold_for(self, N, "area", during=duct_air)
        self.play(FadeOut(ring_a), FadeOut(ring_ok), *duct_air(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "radius"), duct_air)
        rp, rp_box, rp_items = radius_panel()
        VGroup(rp, rp_box).scale(0.82).move_to(np.array([0.0, -1.60, 0.0]))
        radius_line = always_redraw(lambda: Line(disc_c, disc_c + RIGHT * r.get_value(), color=P_YELLOW, stroke_width=4))
        radius_dot = Dot(disc_c, radius=0.06, color=P_YELLOW)
        r_tag = always_redraw(lambda: math_label("r", disc_c + RIGHT * r.get_value() / 2 + UP * 0.2, size=BODY_FONT_SIZE,
                                                 color=P_YELLOW))
        self.remove(a_tag)
        self.add(r_read, d_read)
        self.play(fade_through(stage.transition("ventilation.mechanical.duct.area-to-radius-formula", source=ap, target=rp)), stage.transition("ventilation.mechanical.duct.area-to-radius-box", source=ap_box, target=rp_box), FadeIn(radius_dot),
                  Create(radius_line), FadeIn(r_tag), *duct_air(1.6), run_time=1.6)
        ring_root = highlight_param(rp_items, "root", color=P_BLUE)
        self.play(Create(ring_root), *duct_air(1.0), run_time=1.0)
        hold_for(self, N, "radius", during=duct_air)
        self.play(FadeOut(ring_root), *duct_air(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "cooling"), duct_air)
        r_big = 1.6 * r_final
        ghost = VGroup(
            DashedVMobject(Circle(radius=r_big, color=P_CYAN, stroke_width=3).move_to(disc_c), num_dashes=40),
            *[DashedLine(np.array([tube_x0, cy + s * r_big, 0.0]), np.array([tube_x1, cy + s * r_big, 0.0]), color=P_CYAN,
                         stroke_width=3) for s in (-1, 1)],
        )
        ghost_tag = Text(tr("Cooling: more air, larger duct", "Kühltechnik: mehr Luft, größerer Kanal"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        ghost_tag.move_to(np.array([-4.1, cy - r_big - 0.3, 0.0]))
        self.play(*duct_air(3.2), run_time=3.2)
        self.play(FadeOut(rp), FadeOut(rp_box), FadeOut(views), *duct_air(0.5), run_time=0.5)
        self.play(Create(ghost), FadeIn(ghost_tag), *duct_air(1.8), run_time=1.8)
        hold_for(self, N, "cooling", during=duct_air)

        caption = carry_caption(self, caption, subtitle_text(N, "handover"), duct_air)
        heat_chip = _math_chip(tr(r"\text{→ Heating:}\;\eta_{\mathrm{WRG}}\;\to\;\dot{Q}_{\mathrm{V}}", r"\text{→ Heizung:}\;\eta_{\mathrm{WRG}}\;\to\;\dot{Q}_{\mathrm{V}}"), P_ORANGE)
        cool_chip = _math_chip(tr(r"\text{→ Cooling:}\;q_{v,\mathrm{R}}\;\to\;A,\,r", r"\text{→ Kühltechnik:}\;q_{v,\mathrm{R}}\;\to\;A,\,r"), P_CYAN)
        VGroup(heat_chip, cool_chip).arrange(RIGHT, buff=0.5).move_to(np.array([0.9, -1.95, 0.0]))
        self.play(*duct_air(1.8), run_time=1.8)
        self.play(FadeIn(heat_chip, shift=UP * 0.1), *duct_air(1.0), run_time=1.0)
        self.play(*duct_air(1.6), run_time=1.6)
        self.play(FadeIn(cool_chip, shift=UP * 0.1), *duct_air(1.0), run_time=1.0)
        hold_for(self, N, "handover", during=duct_air)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
