"""🌬️ Lüftung Kapitel 4 — natürliche Lüftung, im Winter wie im Sommer.

Fenster, Querlüftung, Auftrieb und Nachtlüftung bewegen Luft ohne Ventilator. Dieselbe Öffnung
dient im Winter dem kurzen Stoßlüften und im Sommer dem Spülen; die Grenzen der freien Lüftung
(keine Filterung, nicht regelbar, keine Wärmerückgewinnung) führen zur mechanischen Lüftung.
Laufendes Beispiel: 20 °C innen, 0 °C außen im Winter (Δθ = 20 K), 26 °C innen, 32 °C außen im Sommer.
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
reference_chip = _manim_module.reference_chip
section_material = _manim_module.section_material
section_assembly = _manim_module.section_assembly
window_chip = _manim_module.window_chip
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
fit_band = _manim_module.fit_band
symbol_token = _manim_module.symbol_token
smooth_path = _manim_module.smooth_path
def flow_guides(*args, visible: bool = False, **kwargs):
    """🧭 Particle-path guides — kept, temporarily hidden; particles stay visible."""
    return _manim_module.flow_guides(*args, visible=visible, **kwargs)
meter = _manim_module.meter
bind_meter = _manim_module.bind_meter
recolor_meter = _manim_module.recolor_meter
chip = _manim_module.chip
cross_mark = _manim_module.cross_mark
dim_arrow = _manim_module.dim_arrow
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
carry_caption = _manim_module.carry_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
load_vo_timing = _manim_module.load_vo_timing
sun_glyph = _manim_module.sun_glyph
moon_glyph = _manim_module.moon_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
ripples = _manim_module.ripples
flow_animation = _manim_module.flow_animation
window_glyph = _manim_module.window_glyph
raffstore_glyph = _manim_module.raffstore_glyph
ROOM_FLOOR_M, ROOM_CEILING_M = _manim_module.ROOM_FLOOR_M, _manim_module.ROOM_CEILING_M
construction_layers = _manim_module.construction_layers
FLOOR_LAYERS, ROOF_LAYERS = _manim_module.FLOOR_LAYERS, _manim_module.ROOF_LAYERS
PARTITION_LAYERS, WALL_LAYERS = _manim_module.PARTITION_LAYERS, _manim_module.WALL_LAYERS
emphasize_casement = _manim_module.emphasize_casement
clock_glyph = _manim_module.clock_glyph
tracked_clock = _manim_module.tracked_clock
room_section = _manim_module.room_section
window_opening = _manim_module.window_opening
fade_through = _manim_module.fade_through
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
outline_metre, outline_floor_y = _manim_module.outline_metre, _manim_module.outline_floor_y
furnish = _manim_module.furnish
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
TRANSITIONS = _Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"

_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Natürliche Lüftung"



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


def _window(pos, height=1.15, width=0.32, color=P_CYAN, inward=1, *, open_fraction: float = 0.0, tilt: bool = False):
    """🪟 Shared outer-leaf casement with joinery; open poses keep a readable projected sash."""
    from manim import Line, VGroup
    win = window_glyph(float(pos[0]), float(pos[1]) - height / 2, float(pos[1]) + height / 2,
                       depth=0.85 * height, wall=width, color=color, inward=inward)
    win["sash"][0].set_stroke(width=3.2)
    if hasattr(win["sash"][1], "__getitem__"):
        for m in win["sash"][1]:
            m.set_stroke(width=max(2.0, float(m.get_stroke_width())))
    if open_fraction > 0:
        open_sash = window_opening(win, fraction=open_fraction, tilt=tilt)
        open_sash[0].set_stroke(width=3.2)
        if hasattr(open_sash[1], "__getitem__"):
            for m in open_sash[1]:
                m.set_stroke(width=2.2)
        win["sash"].become(open_sash)
    win["group"].window = win
    return win["group"]


def _stand(room_c, room_h, x, cast: str = "shared-person-neutral", t: float = 0.16, *, mirror: bool = False, real: bool = False):
    """🧍 A 1.75 m breathing occupant (thermal staffage clip) in a 2.5 m clear room, anchored to the slab top; ``real`` rooms (``_room(real=True)``) hand over their outline metre and slab top."""
    unit = outline_metre(room_h) if real else room_metre(room_h - t)
    floor_y = outline_floor_y(float(room_c[1]), room_h) if real else float(room_c[1]) - room_h / 2 + t / 2
    return staffage_motion(cast, unit=unit, anchor=np.array([x, floor_y, 0.0]), mirror=mirror)


def _icon_living(metre: float, floor_y: float, right_x: float):
    """🏘️ A three-seat sofa against the right wall of the night-ventilation icon room and a reader on a chair in front of it, at the room's outline metre; both sit above the thermal-mass fill, below the window sill and clear of its readout and of the night sweep."""
    return VGroup(furnish("ventilation-furnishing-sofa", metre, floor_y, right=right_x),
                  furnish("ventilation-need-reader-upright", metre, floor_y, left=right_x - 1.55 * metre, mirror=True)).set_z_index(1)


def _badge(title, value, color=P_PRIMARY):
    """🏷️ Compact callout card for design levers / comfort states."""
    import re

    temp = re.match(r"^(\d+)\s*°C(?:\s*·\s*(.+))?$", value)
    if temp:
        value_mob = math_label(rf"{temp.group(1)}\,\mathrm{{°C}}", size=BODY_FONT_SIZE, color=P_WHITE)
        if temp.group(2):
            value_mob = VGroup(
                value_mob,
                Text(temp.group(2), font_size=LABEL_FONT_SIZE, color=P_WHITE),
            ).arrange(RIGHT, buff=0.1)
    else:
        value_mob = Text(value, font_size=BODY_FONT_SIZE, color=P_WHITE)
    body = VGroup(
        Text(title, font_size=LABEL_FONT_SIZE, color=color),
        value_mob,
    ).arrange(DOWN, buff=0.06)
    box = SurroundingRectangle(body, color=color, corner_radius=0, buff=_theme_module.UI_SPACING, stroke_width=_theme_module.CHROME_BORDER)
    return VGroup(box, body)


def _hand_chip(text: str, src: str, color: str):
    """🔖 Hand-over chip — german lead-in plus a typeset quantity, boxed in the later video's colour."""
    label = VGroup(Text(text, font_size=LABEL_FONT_SIZE, color=color),
                   math_label(src, size=BODY_FONT_SIZE, color=color)).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(label, color=color)


def _streams(streams, rt: float, *, speed: float = 0.85, waves: int = 3):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt)



def _swap_sash(shown, window, *, fraction: float = 1.0, tilt: bool = False):
    """🚪 Exchange the ``shown`` sash of ``window`` for its pose at ``fraction``, as cooling 💧️transmission-humidity does; returns the new sash and the cross-fade.

    @see ../../../❄️cooling/🎬️clip/💧️transmission-humidity/🐍️.py
    """
    pose = window_opening(window, fraction=fraction, tilt=tilt).set_z_index(max(shown.z_index, window["group"].z_index))
    pose[0].set_stroke(width=3.2)
    return pose, [FadeOut(shown), FadeIn(pose)]


def _vbar(x: float, y0: float, height: float, frac, *, width: float = 0.26, color=P_CYAN):
    """📊 Vertical fill gauge from ``y0`` upward; ``frac()`` returns 0…1 every frame."""
    track = Rectangle(width=width, height=height, color=P_WHITE, stroke_width=2)
    track.set_fill(P_DEEP_DARK, opacity=1.0).move_to([x, y0 + height / 2, 0])

    def fill():
        h = max(0.004, float(np.clip(frac(), 0, 1)) * (height - 0.06))
        return Rectangle(width=width - 0.06, height=h, stroke_width=0, fill_color=color,
                         fill_opacity=0.85).move_to([x, y0 + 0.03 + h / 2, 0])

    return VGroup(track, always_redraw(fill))


def _remember(mob):
    """🧠 Keep the authored fill and stroke opacity of every member so ``_level`` can fade without flattening it."""
    mob.authored = [(m.get_fill_opacity(), m.get_stroke_opacity()) for m in mob.family_members_with_points()]
    return mob


def _level(mob, level: float):
    """🔆 Show ``mob`` at ``level`` (0…1) of its authored opacity."""
    for m, (fill, stroke) in zip(mob.family_members_with_points(), mob.authored):
        m.set_fill(opacity=fill * level).set_stroke(opacity=stroke * level)


def _power(rad, on: bool):
    """🔥 Cross-fade the radiator between its warm (rated) and cold (off) thermal staffage."""
    shown, hidden = (rad[0], rad[1]) if on else (rad[1], rad[0])
    return [UpdateFromAlphaFunc(shown, lambda m, a: _level(m, a)), UpdateFromAlphaFunc(hidden, lambda m, a: _level(m, 1.0 - a))]


def _vent_room(ox: float, floor_y: float, k: float, title: str, color):
    """🛋️ Room section with exterior wall, window opening, radiator, thermostat and the reveal (Laibung).

    ``ox`` is the inner face of the back wall, ``k`` scene units per metre. The
    room is 4 m wide and 2,5 m high; the window sits 0,9 m … 2,2 m above the floor
    in a 0,35 m exterior wall with the radiator below it and a sofa at the back wall,
    clear of the clock above it; the person stands between sofa and window, clear of the air.
    """
    w, h, t = 4.0 * k, 2.5 * k, 0.35 * k
    slab_t, roof_t, back_t = ROOM_FLOOR_M * k, ROOM_CEILING_M * k, 0.175 * k
    x_in, x_out = ox + w, ox + w + t
    sill, lintel, ceil = floor_y + 0.9 * k, floor_y + 2.2 * k, floor_y + h
    floor = section_material(Rectangle(width=w + t + back_t, height=slab_t))
    floor.move_to([ox - back_t + (w + t + back_t) / 2, floor_y - slab_t / 2, 0])
    ceiling = section_material(Rectangle(width=w + t + back_t, height=roof_t))
    ceiling.move_to([floor.get_center()[0], ceil + roof_t / 2, 0])
    back = section_material(Rectangle(width=back_t, height=h)).move_to([ox - back_t / 2, floor_y + h / 2, 0])
    brust = section_material(Rectangle(width=t, height=sill - floor_y)).move_to([(x_in + x_out) / 2, (floor_y + sill) / 2, 0])
    sturz = section_material(Rectangle(width=t, height=ceil - lintel)).move_to([(x_in + x_out) / 2, (lintel + ceil) / 2, 0])
    # Quiet reveal fill — the casement (outer leaf) must stay the readable cyan element.
    laibung = Rectangle(width=t, height=lintel - sill, stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.08)
    laibung.move_to([(x_in + x_out) / 2, (sill + lintel) / 2, 0])
    # Wall centreline; inward=-1 opens into the room so the sash hinges on x_out (exterior face).
    window = window_glyph((x_in + x_out) / 2, sill, lintel, depth=1.1 * k, wall=t, inward=-1, color=color)
    window["sash"][0].set_stroke(width=2.8)
    for line in window["joinery"]:
        line.set_stroke(width=max(2.2, float(line.get_stroke_width())))
    rad = VGroup(*[_remember(staffage(cast, unit=k, anchor=np.array([x_in, floor_y + 0.04 * k, 0.0])))
                   for cast in ("ventilation-natural-radiator-on-mirrored", "ventilation-natural-radiator-off-mirrored")])
    _level(rad[1], 0.0)
    valve = VectorizedPoint([x_in - 0.09 * k, floor_y + 0.125 * k, 0])
    head = math_label(title, size=BODY_FONT_SIZE, color=color)
    head.move_to([ox + w / 2, ceil + roof_t + 0.2, 0])
    sofa = furnish("ventilation-furnishing-sofa", k, floor_y, left=ox + 0.05 * k)
    person = staffage_motion("shared-person-neutral", unit=k, anchor=np.array([ox + 2.42 * k, floor_y, 0.0]))
    material = section_assembly(floor, ceiling, back, brust, sturz)
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    detail = VGroup(construction_layers(box(floor), FLOOR_LAYERS, "top"),
                    construction_layers(box(ceiling), ROOF_LAYERS, "bottom"),
                    construction_layers(box(back), PARTITION_LAYERS, "left"),
                    construction_layers(box(brust), WALL_LAYERS, "left"),
                    construction_layers(box(sturz), WALL_LAYERS, "left"))
    return {
        "x_in": x_in, "x_out": x_out, "sill": sill, "lintel": lintel, "ceil": ceil, "floor": floor_y,
        "ox": ox, "w": w, "k": k, "roof_t": roof_t, "slab_t": slab_t, "rad": rad, "valve": valve, "window": window, "sash": window["sash"], "sofa": sofa, "person": person,
        "sturz": sturz, "laibung": laibung, "head": head,
        "material": material, "shell": VGroup(material, laibung, detail), "detail": detail,
        "group": VGroup(material, laibung, detail, window["group"], rad, valve, sofa, person),
    }


def _valve_dial(room, opening):
    """🌡️ Thermostat dial mark — turns with ``opening()`` from closed (0) to fully open (1)."""
    def mark():
        c = room["valve"].get_center()
        a = PI / 2 - 0.9 * PI * float(np.clip(opening(), 0, 1))
        return Line(c, c + 0.06 * np.array([np.cos(a), np.sin(a), 0]), color=P_YELLOW, stroke_width=2)
    return always_redraw(mark)


def _thermostat(room, center, opening, color):
    """🎛️ Head of the radiator thermostat seen from the front, enlarged beside the room and tied to its valve: the mark turns from 0 to 5 with ``opening()``."""
    at = np.array(center, dtype=float)
    hub, radius = at + UP * 0.16, 0.25
    turned = lambda share: PI * (1.25 - 1.5 * share)
    ray = lambda share, a, b, **style: Line(hub + a * np.array([np.cos(turned(share)), np.sin(turned(share)), 0.0]), hub + b * np.array([np.cos(turned(share)), np.sin(turned(share)), 0.0]), **style)
    box = Rectangle(width=1.36, height=1.0, color=color, stroke_width=_theme_module.CHROME_BORDER, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(at)
    dial = VGroup(Circle(radius=radius, color=P_WHITE, stroke_width=2.4).move_to(hub), *[ray(i / 5, radius + 0.03, radius + 0.09, color=P_WHITE, stroke_width=2) for i in range(6)],
                  *[math_label(str(5 * i), hub + np.array([(2 * i - 1) * 0.38, -0.24, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE) for i in (0, 1)],
                  body_text("Thermostat", font_size=LABEL_FONT_SIZE - 3, color=color).move_to(at + DOWN * 0.35))
    ring = Circle(radius=0.13, color=color, stroke_width=3).move_to(room["valve"])
    leader = Line(ring.get_right(), np.array([box.get_left()[0], ring.get_center()[1], 0.0]), color=color, stroke_width=1.8)
    mark = always_redraw(lambda: ray(float(np.clip(opening(), 0, 1)), 0.0, radius - 0.03, color=P_YELLOW, stroke_width=5))
    return VGroup(ring, leader, box, dial).set_z_index(8), mark.set_z_index(9)


def _energy_row(x0: float, y: float, unit: float, parts, *, height: float = 0.5):
    """🧱 Horizontal stacked bar redrawn every frame from ``(value_fn, colour)`` parts in Wh."""
    def build():
        row, cursor = VGroup(), x0
        for fn, colour in parts:
            w = max(0.0, float(fn())) * unit
            if w > 0.004:
                row.add(Rectangle(width=w, height=height, stroke_width=1.2, color=colour, fill_color=colour,
                                  fill_opacity=0.72).move_to([cursor + w / 2, y, 0]))
            cursor += w
        return row
    return always_redraw(build)


def _wall_vent(x_out: float, x_in: float, lo: float, hi: float, color=P_CYAN):
    """🧱 Wall vent in section filling its opening from the outer face ``x_out`` to the inner face ``x_in``: frame, sloping louvres, rain hood outside and insect screen inside.

    https://de.wikipedia.org/wiki/Au%C3%9Fenluftdurchlass
    """
    frame = Rectangle(width=abs(x_in - x_out), height=hi - lo, color=color, stroke_width=2.5, fill_opacity=0.0).move_to(np.array([(x_out + x_in) / 2, (lo + hi) / 2, 0.0]))
    louvres = VGroup(*[Line(np.array([x_out + 0.04, y - 0.03, 0.0]), np.array([x_in - 0.05, y + 0.03, 0.0]), color=color, stroke_width=2.0)
                       for y in np.linspace(lo + 0.06, hi - 0.06, 4)])
    hood = Polygon(np.array([x_out, hi + 0.02, 0.0]), np.array([x_out - 0.14, hi - 0.05, 0.0]), np.array([x_out - 0.14, hi - 0.09, 0.0]),
                   np.array([x_out, hi - 0.02, 0.0]), color=color, stroke_width=1.6, fill_color=color, fill_opacity=0.3)
    screen = DashedLine(np.array([x_in - 0.015, lo, 0.0]), np.array([x_in - 0.015, hi, 0.0]), color=color, stroke_width=1.6, dash_length=0.03)
    return VGroup(frame, louvres, hood, screen)


def _roof_shaft(x: float, ceiling_y: float, roof_t: float, metre: float, *, clear_m: float = 0.6, wall_m: float = 0.14, stub_m: float = 0.2, color=P_ORANGE):
    """🏭 Exhaust shaft through a roof slab at ``x``: cut-out in the slab, ceiling grille, two shaft walls ``stub_m`` high above the roof and a rain cap on posts; ``top_y`` is the height of the free outlet gap under the cap."""
    wall_w, half, room_top = wall_m * metre, clear_m * metre / 2, ceiling_y + roof_t
    top_low, gap_h = room_top + stub_m * metre, 0.12
    walls = VGroup(*[section_material(Rectangle(width=wall_w, height=top_low - room_top)).move_to(np.array([x + s * (half + wall_w / 2), (room_top + top_low) / 2, 0.0]))
                     for s in (-1, 1)]).set_z_index(6)
    gap = Rectangle(width=2 * half, height=roof_t + 0.03, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([x, room_top - roof_t / 2, 0.0])).set_z_index(5)
    grille = VGroup(*[Line(np.array([x + dx - 0.05, ceiling_y - 0.02, 0.0]), np.array([x + dx + 0.05, ceiling_y + 0.03, 0.0]), color=color, stroke_width=2.2)
                      for dx in np.linspace(-half + 0.06, half - 0.06, 5)]).set_z_index(8)
    cap_y = top_low + gap_h
    cap = Polygon(np.array([x - half - 0.2, cap_y, 0.0]), np.array([x, cap_y + 0.09, 0.0]), np.array([x + half + 0.2, cap_y, 0.0]), color=color, stroke_width=2.4,
                  fill_color=color, fill_opacity=0.35)
    posts = VGroup(*[Line(np.array([x + s * (half - 0.02), top_low, 0.0]), np.array([x + s * (half - 0.02), cap_y, 0.0]), color=color, stroke_width=2.0) for s in (-1, 1)])
    return {"walls": walls, "gap": gap, "grille": grille, "outlet": VGroup(cap, posts), "half": half, "cap_y": cap_y, "top_y": top_low + gap_h / 2}


#endregion


WINDOW_LIVING = (("ventilation-furnishing-sofa", 0.6), ("ventilation-furnishing-bookshelf", 4.8))
OUTDOOR_X = -5.75
VAPOUR_M = ((3.75, 1.65), (3.2, 1.9), (4.3, 1.75), (2.7, 1.55), (3.6, 2.15), (2.2, 2.05), (4.4, 1.5), (1.5, 1.7), (3.0, 2.25), (1.9, 1.45), (0.9, 2.1), (2.55, 1.2))
CROSS_METRE, CROSS_FLOOR_Y = 0.8, -0.17
CROSS_A1, CROSS_A2_THIN = 0.5, 0.1
CROSS_ROWS_M = (2.12, 1.86, 1.6)
DENSITY_BOX, LEGEND_X, CHAIN_X = 1.2, 0.35, 4.45
CROSS_LIVING = (("ventilation-furnishing-sofa", 1.4), ("ventilation-need-reader-upright", 4.1), ("heating-internal-gains-office-worker", 5.9))


#region Shared numbers
"""🔢 Laufendes Beispiel — Zahlenquellen: Kapitel 2 (V, n), Kapitel 3 (c_Luft, Δθ_Winter, Δθ_Sommer).

c_Luft = ρ·c_p/3600 = 1,2 kg/m³ · 1005 J/(kg·K) / (3600 J/Wh) ≈ 0,34 Wh/(m³·K); Winter 20 °C innen gegen 0 °C außen (Δθ = 20 K),
Sommer 26 °C innen gegen 32 °C außen am Tag und 18 °C in der Nacht.
"""
RHO_AIR, CP_AIR = 1.2, 1005.0
C_LUFT = round(RHO_AIR * CP_AIR / 3600.0, 2)
D_THETA = 20.0
V_NET, N_RATE = 440.0, 0.5
T_IN_WINTER, T_OUT_WINTER = 20.0, 0.0
T_IN_SUMMER, T_OUT_NIGHT, T_OUT_DAY = 26.0, 18.0, 32.0
G_ACC = 9.81


def _rho_air(theta: float) -> float:
    """⚖️ Dichte trockener Luft bei ``theta`` °C aus dem idealen Gasgesetz, ρ = p/(R·T) mit p = 101325 Pa.

    https://de.wikipedia.org/wiki/Dichte_(Luft)
    """
    return 101325.0 / (287.05 * (273.15 + theta))


CD_OPENING, A_OPENING = 0.6, 0.1


def _stack_chain(height_m: float, t_out: float, t_in: float) -> dict:
    """⬆️ Auftriebskette Δρ(θ) → Δp = Δρ · g · h → v = √(2Δp/ρ) → V̇ = C_d · A · v, in kg/m³, Pa, m/s und m³/s.

    https://de.wikipedia.org/wiki/Kamineffekt
    """
    rho_e, rho_i = _rho_air(t_out), _rho_air(t_in)
    drho = rho_e - rho_i
    dp = height_m * G_ACC * drho
    v = float(np.sqrt(2.0 * dp / RHO_AIR))
    vdot = CD_OPENING * A_OPENING * v
    return {"rho_e": rho_e, "rho_i": rho_i, "drho": drho, "dp": dp, "v": v, "vdot": vdot, "vdot_h": vdot * 3600.0}


#endregion


#region Beat1 – The window is a dial, not a switch
class Beat1_Fensterregeln(Scene):
    NARRATION = [
        ("intro",
         "Let us first bring this air in through the window. It is a dial, not a switch: the wider it stands open, the more air is changed.",
         "Holen wir diese Luft zuerst durch das Fenster herein. Es ist ein Regler, kein Schalter: Je weiter es offen steht, desto mehr Luft wechselt."),
        ("closed",
         "If the window stays fully closed, the air change drops almost to nothing. Heat and moisture build up, and comfort collapses.",
         "Bleibt das Fenster ganz geschlossen, sinkt der Luftwechsel fast auf null. Wärme und Feuchte stauen sich, und der Komfort bricht ein."),
        ("partial",
         "Even a narrow gap lifts the air change into the green comfort band. That gives us enough fresh air, but no draught yet.",
         "Schon ein schmaler Spalt hebt den Luftwechsel ins grüne Komfortband. Das gibt uns genug Frischluft, aber noch keine Zugluft."),
        ("cooler",
         "On a summer night the outdoor air is cooler than the room. Now we open wide, and the window flushes the heat out.",
         "In der Sommernacht ist die Außenluft kühler als der Raum. Jetzt öffnen wir weit, und das Fenster spült die Wärme hinaus."),
        ("hotter",
         "On a summer afternoon, by contrast, it is hotter outside. Then we throttle back, because a wide opening would bring heat in.",
         "Am Sommernachmittag ist es draußen dagegen heißer. Dann drosseln wir, denn eine weite Öffnung würde Wärme hereinholen."),
        ("winter",
         "In winter the outdoor air is always colder. So we open wide but only briefly, because every minute carries heat out.",
         "Im Winter ist die Außenluft immer kälter. Deshalb öffnen wir weit, aber nur kurz, denn jede Minute trägt Wärme hinaus."),
        ("rule",
         "So the same rule holds in both seasons: we set the window by the people, by the outdoor temperature and by how long it stays open.",
         "In beiden Jahreszeiten gilt also: Wir stellen das Fenster nach den Menschen, nach der Außentemperatur und nach der Öffnungsdauer ein."),
    ]
    TOPIC_ENDS = ("partial", "hotter")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The window is a control", "Das Fenster ist ein Regler"))
        din = reference_chip(_references.cite("din-1946-6"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        metre = 1.08
        wall_t, floor_t, ceil_t = (v * metre for v in (_manim_module.ROOM_WALL_M, ROOM_FLOOR_M, ROOM_CEILING_M))
        clear_w, clear_h = 5.6 * metre, _manim_module.ROOM_CLEAR_M[1] * metre
        room_c = np.array([-1.20, 0.38, 0.0])
        floor_top = float(room_c[1] - clear_h / 2)
        win_h = 1.4 * metre
        win_y = floor_top + (0.9 + 0.7) * metre
        shell = _manim_module.room_shell(room_c, clear_w, clear_h, wall=wall_t, slab=floor_t, ceiling=ceil_t,
                                         window_side="left", window_y=win_y, window_h=win_h)
        room, floor = shell[0], shell[1]
        wash = Rectangle(
            width=clear_w, height=clear_h, stroke_width=0, fill_color=P_RED, fill_opacity=0.0,
        ).move_to(room_c)
        person = staffage_motion("ventilation-need-worker-typing", unit=metre,
                                 anchor=np.array([room_c[0] - clear_w / 2 + 3.5 * metre, floor_top, 0.0]))
        living = VGroup(*[furnish(cast, metre, floor_top, left=room_c[0] - clear_w / 2 + x_m * metre) for cast, x_m in WINDOW_LIVING])

        window = window_glyph(room_c[0] - clear_w / 2 - wall_t / 2, win_y - win_h / 2, win_y + win_h / 2,
                              depth=0.85 * win_h, wall=wall_t, color=P_CYAN, inward=1)
        emphasize_casement(window, color=P_CYAN)
        frame, sash, joinery, gap = window["reveal"], window["sash"], window["joinery"], window["reference"]
        opening = ValueTracker(0.0)

        def _shape_window(_m=None):
            sash.become(window_opening(window, fraction=opening.get_value()))

        _shape_window()
        sash.add_updater(_shape_window)

        def _open_lbl(text, color):
            word, share = text.split(" ", 1)
            lines = VGroup(Text(word, font_size=LABEL_FONT_SIZE, color=color), Text(share, font_size=BODY_FONT_SIZE, color=color)).arrange(DOWN, buff=0.08)
            return lines.move_to(np.array([OUTDOOR_X, float(frame.get_bottom()[1]) - 0.38, 0.0]))

        open_pct = _open_lbl(tr("Opening 0 %", "Öffnung 0 %"), P_CYAN)
        open_mid = _open_lbl(tr("Opening 35 %", "Öffnung 35 %"), P_CYAN)
        open_wide = _open_lbl(tr("Opening 85 %", "Öffnung 85 %"), P_CYAN)
        open_thin = _open_lbl(tr("Opening 15 %", "Öffnung 15 %"), P_ORANGE)

        outdoor_cool = _badge(tr("Summer night", "Sommernacht"), "18 °C", P_BLUE)
        outdoor_cool.move_to(np.array([OUTDOOR_X, 2.02, 0.0]))
        outdoor_hot = _badge(tr("Summer day", "Sommertag"), "32 °C", P_RED).move_to(outdoor_cool)
        outdoor_winter = _badge("Winter", "0 °C", P_CYAN).move_to(outdoor_cool)

        def _inside(deg, color):
            tag = math_label(tr(rf"\text{{indoor}}\;{deg}\,\mathrm{{°C}}", rf"\text{{innen}}\;{deg}\,\mathrm{{°C}}"), size=LABEL_FONT_SIZE, color=color)
            return tag.move_to(room_c + np.array([clear_w / 2 - 0.95, clear_h / 2 - 0.3, 0.0]))

        inside_summer, inside_winter = _inside(26, P_ORANGE), _inside(20, P_ORANGE)

        scaffold = VGroup(room, floor, wash, person, living, frame, sash, joinery, gap, window["rails"], open_pct, outdoor_cool, inside_summer)
        fit_band(scaffold)

        head_top = np.array([room_c[0] - clear_w / 2 + 3.52 * metre, float(person.get_top()[1]) + 0.05, 0.0])

        def stuffy(rt, r_max=0.6, color=P_RED):
            return [ripples([head_top], r_max=r_max, color=color, cycles=rt / 1.4)]

        humid = ValueTracker(0.0)
        vapour = VGroup(*[Ellipse(width=0.08, height=0.12, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.0).move_to(
            np.array([room_c[0] - clear_w / 2 + x_m * metre, floor_top + y_m * metre, 0.0])) for x_m, y_m in VAPOUR_M])
        for i, drop in enumerate(vapour):
            drop.add_updater(lambda m, i=i: m.set_fill(opacity=0.9 * float(np.clip(humid.get_value() * len(VAPOUR_M) - i, 0, 1))))

        air = meter(tr("Air change n", "Luftwechsel n"), length=2.6, thickness=0.55, color=P_CYAN)
        air["group"].move_to(np.array([3.85, 0.45, 0.0]))
        rate = ValueTracker(0.03)
        bind_meter(air, rate)

        track = air["track"]
        band_lo = track.get_bottom()[1] + 0.04 + 0.30 * air["span"]
        band_hi = track.get_bottom()[1] + 0.04 + 0.60 * air["span"]
        comfort = Rectangle(
            width=0.55, height=band_hi - band_lo, stroke_width=0,
            fill_color=P_GREEN, fill_opacity=0.22,
        ).move_to(np.array([track.get_center()[0], (band_lo + band_hi) / 2, 0.0]))
        comfort_lbl = Text(tr("Comfort", "Komfort"), font_size=LABEL_FONT_SIZE, color=P_GREEN)
        comfort_lbl.next_to(comfort, RIGHT, buff=0.18)

        n_low = math_label(tr(r"n \approx 0.2\,\mathrm{h^{-1}}", r"n \approx 0{,}2\,\mathrm{h^{-1}}"), size=BODY_FONT_SIZE, color=P_RED)
        n_low.next_to(track, DOWN, buff=0.26)
        n_mid = math_label(r"n \approx 2\,\mathrm{h^{-1}}", size=BODY_FONT_SIZE, color=P_GREEN).move_to(n_low)
        n_high = math_label(r"n \approx 6\,\mathrm{h^{-1}}", size=BODY_FONT_SIZE, color=P_BLUE).move_to(n_low)
        n_thin = math_label(r"n \approx 1\,\mathrm{h^{-1}}", size=BODY_FONT_SIZE, color=P_ORANGE).move_to(n_low)
        open_short = _open_lbl(tr("Opening 85 %", "Öffnung 85 %"), P_CYAN)
        n_short = math_label(r"n \approx 6\,\mathrm{h^{-1}}", size=BODY_FONT_SIZE, color=P_BLUE).move_to(n_low)

        tag_flush = Text(tr("flush", "spülen"), font_size=LABEL_FONT_SIZE, color=P_BLUE)
        tag_flush.next_to(track, RIGHT, buff=0.22).shift(UP * 0.95)
        tag_throttle = Text(tr("throttle", "drosseln"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(tag_flush).align_to(tag_flush, LEFT)
        tag_short = Text(tr("short", "kurz"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(tag_flush).align_to(tag_flush, LEFT)

        # Single-sided exchange: outdoor air comes in through the lower half of the opening, room air leaves through the upper half.
        def _lane(points):
            return smooth_path([np.array([x_in + x_m * metre, floor_top + y_m * metre, 0.0]) for x_m, y_m in points])

        x_in = room_c[0] - clear_w / 2
        come = VGroup(*[_lane([(-1.35, 1.2 + dy), (-0.36, 1.22 + dy), (0.35, 1.2 + dy), (1.3, 1.02 + dy), (2.2, 1.04 + dy), (3.0, 1.28 + dy)]) for dy in (0.0, 0.16)])
        leave = VGroup(*[_lane([(3.3, 1.95 + dy), (2.2, 2.08 + dy), (1.1, 2.04 + dy), (0.3, 1.94 + dy), (-0.36, 1.9 + dy), (-1.35, 2.0 + dy)]) for dy in (0.0, 0.14)])
        gentle = VGroup(*come, *leave)
        rule = Text(tr("Window = control: people, temperature, duration", "Fenster = Regler: Menschen, Temperatur, Dauer"), font_size=BODY_FONT_SIZE, color=P_YELLOW)
        rule.move_to(np.array([room_c[0], -2.12, 0.0]))

        def draft(rt, speed=0.8, color=P_CYAN, color_end=None, waves=3):
            return [_streams([(come, color, color_end), (leave, P_ORANGE)], rt, speed=speed, waves=waves)]

        self.add(wash, vapour)
        self.play(Create(room), Create(floor), FadeIn(person), FadeIn(living), run_time=1.3)
        self.play(FadeIn(frame), FadeIn(sash), FadeIn(joinery), FadeIn(gap), FadeIn(window["rails"]), FadeIn(inside_summer), run_time=0.8)
        self.play(FadeIn(air["group"]), FadeIn(comfort), FadeIn(comfort_lbl), run_time=0.8)
        # The dial is shown before it is explained: the sash swings to any position and the air change follows it.
        for turn, share in ((0.45, 0.5), (0.85, 0.85), (0.0, 0.03)):
            self.play(opening.animate.set_value(turn), rate.animate.set_value(share), run_time=1.0)
        self.play(FadeIn(open_pct), FadeIn(n_low), run_time=0.5)
        hold_for(self, self.NARRATION, "intro", used=0.3 + 1.3 + 0.8 + 0.8 + 3.0 + 0.5)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "closed"))
        self.play(wash.animate.set_fill(P_RED, opacity=0.24), humid.animate.set_value(1.0), *stuffy(3.0), run_time=3.0)
        hold_for(self, self.NARRATION, "closed", during=stuffy)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "partial"), stuffy)
        self.play(
            opening.animate.set_value(0.35),
            rate.animate.set_value(0.45),
            fade_through(stage.transition("ventilation.natural.window-rules.opening-partial", source=open_pct, target=open_mid)),
            fade_through(stage.transition("ventilation.natural.window-rules.rate-partial", source=n_low, target=n_mid)),
            recolor_meter(air, P_GREEN),
            wash.animate.set_fill(P_CYAN, opacity=0.07),
            run_time=1.6,
        )
        self.play(humid.animate.set_value(0.0), *draft(2.4), run_time=2.4)
        hold_for(self, self.NARRATION, "partial", during=draft)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "cooler"), draft)
        self.play(FadeIn(outdoor_cool), *draft(0.6), run_time=0.6)
        self.play(*draft(2.4), run_time=2.4)
        self.play(
            opening.animate.set_value(0.85),
            rate.animate.set_value(0.85),
            fade_through(stage.transition("ventilation.natural.window-rules.opening-wide", source=open_mid, target=open_wide)),
            fade_through(stage.transition("ventilation.natural.window-rules.rate-wide", source=n_mid, target=n_high)),
            recolor_meter(air, P_BLUE),
            wash.animate.set_fill(P_BLUE, opacity=0.14),
            FadeIn(tag_flush), *draft(1.5, 1.2, P_BLUE, P_ORANGE, 4),
            run_time=1.5,
        )
        self.play(*draft(2.2, 1.2, P_BLUE, P_ORANGE, 4), run_time=2.2)
        hold_for(self, self.NARRATION, "cooler", during=lambda rt: draft(rt, 1.2, P_BLUE, P_ORANGE, 4))


        def flush(rt):
            return draft(rt, 1.2, P_BLUE, P_ORANGE, 4)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "hotter"), flush)
        self.play(*flush(1.4), run_time=1.4)
        self.play(
            fade_through(stage.transition("ventilation.natural.window-rules.outdoor-hot", source=outdoor_cool, target=outdoor_hot)),
            opening.animate.set_value(0.15),
            rate.animate.set_value(0.18),
            fade_through(stage.transition("ventilation.natural.window-rules.opening-thin", source=open_wide, target=open_thin)),
            fade_through(stage.transition("ventilation.natural.window-rules.rate-thin", source=n_high, target=n_thin)),
            recolor_meter(air, P_ORANGE),
            wash.animate.set_fill(P_RED, opacity=0.12),
            fade_through(stage.transition("ventilation.natural.window-rules.tag-throttle", source=tag_flush, target=tag_throttle)),
            *draft(1.6, 0.45, P_RED, P_ORANGE, 2),
            run_time=1.6,
        )
        hold_for(self, self.NARRATION, "hotter", during=lambda rt: draft(rt, 0.45, P_RED, P_ORANGE, 2))

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "winter"), lambda rt: draft(rt, 0.45, P_RED, P_ORANGE, 2))
        self.play(*draft(1.3, 0.45, P_RED, P_ORANGE, 2), run_time=1.3)
        minutes = ValueTracker(0.0)
        dial = tracked_clock(np.array([5.75, -0.55, 0.0]), 0.40, minutes, color=P_CYAN)
        dial_read = math_readout(
            lambda: rf"t \approx {label_number(minutes.get_value())}\,\mathrm{{min}}",
            np.array([5.75, -1.20, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="center",
        )
        self.play(
            fade_through(stage.transition("ventilation.natural.window-rules.outdoor-winter", source=outdoor_hot, target=outdoor_winter)),
            fade_through(stage.transition("ventilation.natural.window-rules.inside-winter", source=inside_summer, target=inside_winter)),
            opening.animate.set_value(0.85),
            rate.animate.set_value(0.85),
            fade_through(stage.transition("ventilation.natural.window-rules.opening-short", source=open_thin, target=open_short)),
            fade_through(stage.transition("ventilation.natural.window-rules.rate-short", source=n_thin, target=n_short)),
            recolor_meter(air, P_BLUE),
            wash.animate.set_fill(P_BLUE, opacity=0.14),
            fade_through(stage.transition("ventilation.natural.window-rules.tag-short", source=tag_throttle, target=tag_short)),
            FadeIn(dial["group"]), FadeIn(dial_read),
            *draft(1.5, 1.2, P_BLUE, P_ORANGE, 4),
            run_time=1.5,
        )
        self.play(minutes.animate.set_value(5.0), *draft(2.4, 1.2, P_BLUE, P_ORANGE, 4), run_time=2.4, rate_func=linear)
        hold_for(self, self.NARRATION, "winter", during=lambda rt: draft(rt, 1.2, P_BLUE, P_ORANGE, 4))

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "rule"), flush)
        self.play(FadeIn(rule), *draft(0.8, 1.2, P_BLUE, P_ORANGE, 4), run_time=0.8)
        self.play(*flush(1.0), run_time=1.0)
        for cue in (person, outdoor_winter, VGroup(dial["static"], dial_read)):
            ring = SurroundingRectangle(cue, color=P_YELLOW, buff=0.1, stroke_width=3, corner_radius=0)
            self.play(Create(ring), *draft(0.6, 1.2, P_BLUE, P_ORANGE, 4), run_time=0.6)
            self.play(*draft(1.0, 1.2, P_BLUE, P_ORANGE, 4), run_time=1.0)
            self.play(FadeOut(ring), *draft(0.3, 1.2, P_BLUE, P_ORANGE, 4), run_time=0.3)
        hold_for(self, self.NARRATION, "rule", during=lambda rt: draft(rt, 1.2, P_BLUE, P_ORANGE, 4))
        sash.clear_updaters()
        air["fill"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Purge ventilation versus tilted window
ROOM_A, ROOM_H, ROOM_D = 4.0 * 5.0, 2.5, 5.0
T_STOSS, T_KIPP = 5.0, 60.0
P_RAD, RAD_SHARE = 600.0, 0.5
M_LAIBUNG, C_MASONRY, DT_LAIBUNG = 160.0, 0.84, 5.0


class Beat2_StossOderKipp(Scene):
    """⏱️ Same 50 m³ of fresh air: wide-open window in 5 min versus tilted window in 60 min — and what each costs."""

    NARRATION = [
        ("room",
         r"What does airing briefly cost in winter? This room has $20\,\mathrm{m^2}$ and a height of $2.5\,\mathrm{m}$, so $V = 50\,\mathrm{m^3}$ of air. It is $20\,\mathrm{°C}$ inside and $0\,\mathrm{°C}$ outside.",
         r"Wie viel kostet das kurze Lüften im Winter? Dieser Raum hat $20\,\mathrm{m^2}$ und $2{,}5\,\mathrm{m}$ Höhe, also $V = 50\,\mathrm{m^3}$ Luft. Innen sind es $20\,\mathrm{°C}$, außen $0\,\mathrm{°C}$."),
        ("open",
         "Let us compare two ways of airing: on the left we turn the thermostat down and open the window wide. On the right we only tilt it.",
         "Vergleichen wir zwei Arten zu lüften: Links drehen wir das Thermostat zu und öffnen das Fenster weit. Rechts kippen wir es nur."),
        ("five",
         r"After five minutes all the air on the left is exchanged. With the tilted window at $n \approx 1\,\mathrm{h^{-1}}$ it is only five of sixty minutes, about $8\,\%$.",
         r"Nach fünf Minuten ist links die ganze Luft getauscht. Beim gekippten Fenster mit $n \approx 1\,\mathrm{h^{-1}}$ sind es erst fünf von sechzig Minuten, also rund $8\,\%$."),
        ("stoss",
         r"On the left we close the window again. The walls have stayed warm, so we only have to reheat the air, and that costs $340\,\mathrm{Wh}$.",
         r"Links schließen wir das Fenster wieder. Die Wände sind warm geblieben, nachheizen müssen wir nur die Luft, und das kostet $340\,\mathrm{Wh}$."),
        ("hour",
         "On the right the clock keeps running: the tilted window needs about a whole hour until it has changed the air in the room once.",
         "Rechts läuft die Uhr weiter: Das gekippte Fenster braucht etwa eine ganze Stunde, bis es die Luft im Raum einmal gewechselt hat."),
        ("thermostat",
         r"Meanwhile cold air falls onto the thermostat below the window, and the valve opens. Half of $600\,\mathrm{W}$ goes straight out: $300\,\mathrm{Wh}$.",
         r"Dabei fällt kalte Luft auf das Thermostat unter dem Fenster, und das Ventil öffnet. Von $600\,\mathrm{W}$ geht die Hälfte direkt hinaus: $300\,\mathrm{Wh}$."),
        ("laibung",
         r"In addition, reveal and lintel cool by about $5\,\mathrm{K}$. Reheating these $160\,\mathrm{kg}$ of masonry costs about $190\,\mathrm{Wh}$.",
         r"Außerdem kühlen Laibung und Sturz um etwa $5\,\mathrm{K}$ ab. Diese $160\,\mathrm{kg}$ Mauerwerk wieder zu erwärmen, kostet rund $190\,\mathrm{Wh}$."),
        ("sum",
         r"Let us compare the two: for the same $50\,\mathrm{m^3}$ of fresh air we need $340\,\mathrm{Wh}$ with burst airing and about $830\,\mathrm{Wh}$ with tilting.",
         r"Stellen wir beides gegenüber: Für dieselben $50\,\mathrm{m^3}$ Frischluft brauchen wir $340\,\mathrm{Wh}$ beim Stoßlüften und rund $830\,\mathrm{Wh}$ beim Kippen."),
        ("rule",
         "In winter we therefore open the window briefly and wide instead of tilting it.",
         "Im Winter öffnen wir das Fenster deshalb kurz und weit, statt es zu kippen."),
        ("summer",
         r"In summer radiator and reveal drop out, at $6\,\mathrm{K}$ about $100\,\mathrm{Wh}$ remain. As tilting moves little air, we open wide and briefly in cool hours.",
         r"Im Sommer entfallen Heizkörper und Laibung, bei $6\,\mathrm{K}$ bleiben etwa $100\,\mathrm{Wh}$. Da Kippen kaum Luft tauscht, öffnen wir weit und kurz in kühlen Stunden."),
    ]
    TOPIC_ENDS = ("open", "laibung", "rule")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION
        vol = ROOM_A * ROOM_H
        e_air = C_LUFT * vol * D_THETA
        e_rad = P_RAD * (T_KIPP / 60.0) * RAD_SHARE
        e_lb = round(M_LAIBUNG * C_MASONRY * DT_LAIBUNG / 3.6, -1)
        e_kipp = e_air + e_rad + e_lb

        subtitle = section_heading(tr("Burst ventilation or tilted window", "Stoßlüften oder Kipplüftung"))
        din = reference_chip(_references.cite("din-1946-6"))
        source = reference_chip(_references.cite(("maas-1995", "kap8")) + tr(": n = 0.56 … 1.38 1/h", ": n = 0,56 … 1,38 1/h")).next_to(din, DOWN, buff=0.08, aligned_edge=RIGHT)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "room"))
        self.play(FadeIn(caption), run_time=0.3)

        k, fy = 0.85, -0.55
        rs = _vent_room(-5.9, fy, k, tr(r"\text{Burst ventilation}", r"\text{Stoßlüften}"), P_CYAN)
        rk = _vent_room(1.3, fy, k, tr(r"\text{Tilted window}", r"\text{Kipplüftung}"), P_ORANGE)
        note = VGroup(*[math_label(src, size=LABEL_FONT_SIZE, color=P_WHITE) for src in (
            r"\text{Winter}",
            rf"V = 4\,\mathrm{{m}} \cdot {label_number(ROOM_D)}\,\mathrm{{m}} \cdot {label_number(ROOM_H, 1)}\,\mathrm{{m}} = {label_number(vol)}\,\mathrm{{m^{{3}}}}",
            rf"\Delta\theta = {label_number(D_THETA)}\,\mathrm{{K}}")]).arrange(RIGHT, buff=0.5).move_to([-0.3, 2.78, 0])
        x_high = [r["ox"] + 2.98 * k for r in (rs, rk)]
        area = VGroup(*[VGroup(dim_arrow(np.array([r["ox"], fy - r["slab_t"] - 0.14, 0.0]), np.array([r["x_in"], fy - r["slab_t"] - 0.14, 0.0]), color=P_YELLOW),
                               math_label(rf"4\,\mathrm{{m}} \cdot {label_number(ROOM_D)}\,\mathrm{{m}} = {label_number(ROOM_A)}\,\mathrm{{m^{{2}}}}", np.array([(r["ox"] + r["x_in"]) / 2, fy - r["slab_t"] - 0.42, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW)) for r in (rs, rk)])
        tall = VGroup(*[VGroup(dim_arrow(np.array([x, fy, 0.0]), np.array([x, r["ceil"], 0.0]), color=P_YELLOW),
                               math_label(rf"{label_number(ROOM_H, 1)}\,\mathrm{{m}}", np.array([x + 0.42, fy + 0.62 * k * ROOM_H, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW)) for x, r in zip(x_high, (rs, rk))])
        inside = VGroup(*[math_label(rf"{label_number(T_IN_WINTER)}\,°\mathrm{{C}}", np.array([r["ox"] + 1.9 * k, r["ceil"] - 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE) for r in (rs, rk)])
        outside = VGroup(*[math_label(rf"{label_number(T_OUT_WINTER)}\,°\mathrm{{C}}", np.array([r["x_out"] + 0.5, r["ceil"] - 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE) for r in (rs, rk)])
        t_s, t_k = ValueTracker(0.0), ValueTracker(0.0)
        valve_s, valve_k = ValueTracker(0.6), ValueTracker(0.6)
        cool, straight_out = ValueTracker(0.0), ValueTracker(0.0)
        clocks = {}
        for room, clk, col in ((rs, t_s, P_CYAN), (rk, t_k, P_ORANGE)):
            clocks[id(room)] = tracked_clock([room["ox"] + 0.64, room["ceil"] - 0.5, 0], 0.32, clk, color=col)
        reads = VGroup(*[
            math_readout(lambda clk=clk: rf"t = {label_number(clk.get_value())}\,\mathrm{{min}}",
                         np.array([room["ox"] + 0.64, room["ceil"] - 1.12, 0]), size=LABEL_FONT_SIZE, color=col, edge="center")
            for room, clk, col in ((rs, t_s, P_CYAN), (rk, t_k, P_ORANGE))
        ])
        frac_s = lambda: min(1.0, t_s.get_value() / T_STOSS)
        frac_k = lambda: min(1.0, t_k.get_value() / T_KIPP)
        gauges = VGroup(*[_vbar(r["ox"] - 0.62, fy, r["ceil"] - fy, f, color=P_CYAN) for r, f in ((rs, frac_s), (rk, frac_k))])
        pct = VGroup(*[
            math_readout(lambda f=f: rf"{label_number(100 * f())}\,\%", np.array([room["ox"] - 0.62, room["ceil"] + room["roof_t"] + 0.22, 0]),
                         size=LABEL_FONT_SIZE, color=P_CYAN, edge="center")
            for room, f in ((rs, frac_s), (rk, frac_k))
        ])
        gauge_names = VGroup(*[
            VGroup(*[Text(word, font_size=LABEL_FONT_SIZE, color=P_CYAN) for word in tr("fresh|air", "neue|Luft").split("|")]).arrange(DOWN, buff=0.05).move_to([room["ox"] - 0.62, fy - 0.3, 0])
            for room in (rs, rk)
        ])
        dials = VGroup(_valve_dial(rs, valve_s.get_value), _valve_dial(rk, valve_k.get_value))
        flows, state = {}, {"air": [], "heat": [rs, rk]}

        def running(rt):
            streams = [st for key in state["air"] for st in flows[key]]
            heat = [ripples([r["rad"][0].get_top() + UP * 0.03 for r in state["heat"]], r_max=0.3, rings=2,
                            cycles=rt / 1.3, color=P_RED)] if state["heat"] else []
            return ([_streams(streams, rt, speed=0.55, waves=5)] if streams else []) + heat or [Wait(rt)]

        self.play(FadeIn(rs["group"]), FadeIn(rk["group"]), FadeIn(rs["head"]), FadeIn(rk["head"]), FadeIn(note[0]),
                  *running(1.4), run_time=1.4)
        self.play(*[FadeIn(c["group"]) for c in clocks.values()], FadeIn(reads), FadeIn(gauges), FadeIn(pct), FadeIn(gauge_names),
                  FadeIn(dials), *running(0.8), run_time=0.8)
        self.play(*running(0.6), run_time=0.6)
        self.play(FadeIn(area), *running(0.8), run_time=0.8)
        self.play(*running(0.9), run_time=0.9)
        self.play(FadeIn(tall), *running(0.8), run_time=0.8)
        self.play(*running(0.6), run_time=0.6)
        self.play(FadeIn(note[1]), *running(0.8), run_time=0.8)
        self.play(*running(2.0), run_time=2.0)
        self.play(FadeIn(inside), *running(0.6), run_time=0.6)
        self.play(*running(0.9), run_time=0.9)
        self.play(FadeIn(outside), FadeIn(note[2]), *running(0.6), run_time=0.6)
        hold_for(self, N, "room", used=0.3 + 2.2 + 8.6, during=running)
        self.play(FadeOut(VGroup(area, tall, inside, outside)), *running(0.4), run_time=0.4)

        caption = carry_caption(self, caption, subtitle_text(N, "open"), running)
        self.play(*running(1.2), run_time=1.2)
        head_s, mark_s = _thermostat(rs, [rs["x_out"] + 1.1, fy - 0.06, 0.0], valve_s.get_value, P_CYAN)
        self.play(FadeIn(head_s), FadeIn(mark_s), *running(0.8), run_time=0.8)
        state["heat"] = [rk]
        self.play(valve_s.animate.set_value(0.0), *_power(rs["rad"], False), *running(0.8), run_time=0.8)
        # Stoß = full casement into the room; Kipp = bottom-hinged lean — poses must stay visually distinct.
        sash_s, open_s = _swap_sash(rs["sash"], rs["window"], fraction=1.0)
        sash_k, open_k = _swap_sash(rk["sash"], rk["window"], fraction=0.55, tilt=True)
        pose_s = body_text(tr("wide open", "weit auf"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        pose_k = body_text(tr("tilted", "gekippt"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        for pose, room, lift in ((pose_s, rs, -0.12), (pose_k, rk, 0.34)):
            pose.move_to(np.array([room["x_out"] + 0.42 + pose.width / 2, room["sill"] + lift, 0.0]))
        self.play(*running(0.6), run_time=0.6)
        self.play(*open_s, FadeIn(pose_s), *running(1.2), run_time=1.2)
        self.play(FadeOut(head_s), FadeOut(mark_s), *running(0.8), run_time=0.8)
        self.play(*open_k, FadeIn(pose_k), *running(1.2), run_time=1.2)
        hold_for(self, N, "open", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "five"), running)
        unit, bx = 8.0 / 830.0, -4.3
        yr_s, yr_k = -1.4, -2.04
        row_s = _energy_row(bx, yr_s, unit, [(lambda: e_air * frac_s(), P_CYAN)])
        row_k = _energy_row(bx, yr_k, unit, [
            (lambda: e_air * frac_k(), P_CYAN),
            (lambda: e_rad * straight_out.get_value(), P_RED),
            (lambda: e_lb * cool.get_value(), P_YELLOW),
        ])
        row_labels = VGroup(
            Text(tr("Burst ventilation", "Stoßlüften"), font_size=LABEL_FONT_SIZE, color=P_CYAN),
            Text(tr("Tilted window", "Kipplüftung"), font_size=LABEL_FONT_SIZE, color=P_ORANGE),
        )
        for lbl, y in zip(row_labels, (yr_s, yr_k)):
            lbl.move_to([bx - 0.18 - lbl.width / 2, y, 0])

        def total_k():
            return e_air * frac_k() + e_rad * straight_out.get_value() + e_lb * cool.get_value()

        tot_s = math_readout(lambda: rf"{label_number(e_air * frac_s())}\,\mathrm{{Wh}}",
                             lambda: np.array([bx + e_air * frac_s() * unit + 0.15, yr_s - 0.08, 0]),
                             size=LABEL_FONT_SIZE, color=P_CYAN)
        tot_k = math_readout(lambda: rf"{label_number(total_k())}\,\mathrm{{Wh}}",
                             lambda: np.array([bx + total_k() * unit + 0.15, yr_k - 0.08, 0]),
                             size=LABEL_FONT_SIZE, color=P_ORANGE)
        n_kipp_box = window_chip(VGroup(
            math_label(rf"n_{{\mathrm{{{tr('tilt', 'Kipp')}}}}} \approx 1\,\mathrm{{h^{{-1}}}}", size=LABEL_FONT_SIZE, color=P_ORANGE),
            math_label(r"\frac{5\,\mathrm{min}}{60\,\mathrm{min}} \approx 8\,\%", size=LABEL_FONT_SIZE, color=P_ORANGE),
        ).arrange(DOWN, buff=0.12), color=P_ORANGE).scale(0.9)
        n_kipp_box.move_to([rk["x_out"] + 0.42 + n_kipp_box.width / 2, fy + 0.12, 0])
        self.play(FadeIn(row_labels), FadeIn(source), *running(0.4), run_time=0.4)
        self.add(row_s, row_k, tot_s, tot_k)

        def ext(room, x_off, y):
            return np.array([room["x_out"] + x_off, y, 0])

        def inn(room, x_off, y):
            return np.array([room["x_in"] - x_off, y, 0])

        mid_s = (rs["x_in"] + rs["x_out"]) / 2
        stoss_paths_out = [smooth_path([inn(rs, 1.0, y - 0.15), np.array([mid_s, y, 0]), ext(rs, 0.9, y + 0.3)])
                           for y in (0.98, 1.12, 1.26)]
        stoss_paths_in = [smooth_path([ext(rs, 0.9, y - 0.1), np.array([mid_s, y, 0]), inn(rs, 0.6, y - 0.15),
                                       inn(rs, 1.0, fy + 0.95)]) for y in (0.52, 0.66, 0.8)]
        mid_k = (rk["x_in"] + rk["x_out"]) / 2
        gap_y = rk["lintel"] - 0.06
        kipp_out = [smooth_path([inn(rk, 0.9, gap_y - 0.25), np.array([mid_k, gap_y, 0]), ext(rk, 0.8, gap_y + 0.3)])]
        kipp_in = [smooth_path([ext(rk, 0.7, gap_y - 0.1), np.array([mid_k + 0.03, gap_y - 0.02, 0]),
                                inn(rk, 0.12, gap_y - 0.25), inn(rk, 0.1, rk["valve"].get_center()[1] + 0.1)])]
        heat_out = [smooth_path([np.array([rk["rad"].get_center()[0], rk["rad"][0].get_top()[1] + 0.05, 0]),
                                 inn(rk, 0.35, rk["sill"] + 0.45), np.array([mid_k, gap_y + 0.01, 0]),
                                 ext(rk, 0.8, gap_y + 0.38)])]
        flows.update({"s": [(stoss_paths_out, P_ORANGE), (stoss_paths_in, P_BLUE)],
                      "k": [(kipp_out, P_ORANGE), (kipp_in, P_BLUE)], "h": [(heat_out, P_RED)]})
        state["air"] = ["s", "k"]
        self.play(t_s.animate.set_value(T_STOSS), t_k.animate.set_value(T_STOSS), *running(4.0), run_time=4.0, rate_func=linear)
        self.play(FadeIn(n_kipp_box), *running(0.6), run_time=0.6)
        hold_for(self, N, "five", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "stoss"), running)
        air_s_lbl = math_label(tr(rf"\text{{Air}}\; {label_number(e_air)}\,\mathrm{{Wh}}", rf"\text{{Luft}}\; {label_number(e_air)}\,\mathrm{{Wh}}"), size=LABEL_FONT_SIZE, color=P_DEEP_DARK)
        air_s_lbl.move_to([bx + e_air * unit / 2, yr_s, 0])
        stoss_eq = math_label(
            rf"Q = c_{{\mathrm{{Luft}}}} \cdot V \cdot \Delta\theta = {label_number(C_LUFT, 2)}\,\frac{{\mathrm{{Wh}}}}{{\mathrm{{m^{{3}}\,K}}}} \cdot {label_number(vol)}\,\mathrm{{m^{{3}}}} \cdot {label_number(D_THETA)}\,\mathrm{{K}} = {label_number(e_air)}\,\mathrm{{Wh}}",
            size=LABEL_FONT_SIZE, color=P_CYAN)
        stoss_eq.scale_to_fit_width(min(stoss_eq.width, 5.6))
        stoss_eq.move_to([bx + e_air * unit + 1.9 + stoss_eq.width / 2, yr_s, 0])
        state["air"] = ["k"]
        sash_s, shut_s = _swap_sash(sash_s, rs["window"], fraction=0.0)
        self.play(*shut_s, FadeOut(pose_s), FadeOut(n_kipp_box), *running(1.0), run_time=1.0)
        self.play(*running(3.0), run_time=3.0)
        self.play(valve_s.animate.set_value(0.6), *_power(rs["rad"], True), FadeIn(air_s_lbl), *running(0.8), run_time=0.8)
        state["heat"] = [rs, rk]
        self.play(*running(0.6), run_time=0.6)
        self.play(FadeIn(stoss_eq), *running(0.8), run_time=0.8)
        hold_for(self, N, "stoss", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "hour"), running)

        def laibung_color():
            return interpolate_color(ManimColor(P_ORANGE), ManimColor(P_BLUE), float(cool.get_value()))

        rk["sturz"].add_updater(lambda m: m.set_fill(laibung_color(), opacity=0.7))
        rk["laibung"].add_updater(lambda m: m.set_fill(laibung_color(), opacity=0.3))
        self.play(t_k.animate.set_value(T_KIPP), *running(5.0), run_time=5.0, rate_func=linear)
        hold_for(self, N, "hour", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "thermostat"), running)
        rad_lbl = VGroup(math_label(rf"\dot{{Q}} = {label_number(P_RAD)}\,\mathrm{{W}}", size=LABEL_FONT_SIZE, color=P_RED),
                         math_label(rf"\cdot {label_number(100 * RAD_SHARE)}\,\%", size=LABEL_FONT_SIZE, color=P_RED)).arrange(DOWN, buff=0.12, aligned_edge=LEFT)
        rad_lbl.move_to(np.array([rk["x_out"] + 0.42 + rad_lbl.width / 2, fy + 0.14, 0]))
        seg_rad = math_label(tr(rf"\text{{Radiator}}\; {label_number(e_rad)}\,\mathrm{{Wh}}", rf"\text{{Heizkörper}}\; {label_number(e_rad)}\,\mathrm{{Wh}}"), size=LABEL_FONT_SIZE, color=P_DEEP_DARK)
        seg_rad.move_to([bx + (e_air + e_rad / 2) * unit, yr_k, 0])
        seg_air = math_label(tr(rf"\text{{Air}}\; {label_number(e_air)}\,\mathrm{{Wh}}", rf"\text{{Luft}}\; {label_number(e_air)}\,\mathrm{{Wh}}"), size=LABEL_FONT_SIZE, color=P_DEEP_DARK)
        seg_air.move_to([bx + e_air * unit / 2, yr_k, 0])
        rad_ring = SurroundingRectangle(rk["rad"][0], color=P_YELLOW, buff=0.05, stroke_width=3, corner_radius=0)
        head_k, mark_k = _thermostat(rk, [rk["x_out"] + 1.1, fy - 0.06, 0.0], valve_k.get_value, P_ORANGE)
        self.play(FadeIn(seg_air), Create(rad_ring), *running(1.0), run_time=1.0)
        self.play(FadeIn(head_k), FadeIn(mark_k), *running(0.8), run_time=0.8)
        self.play(*running(1.2), run_time=1.2)
        self.play(valve_k.animate.set_value(1.0), *running(1.2), run_time=1.2)
        state["air"] = ["k", "h"]
        self.play(FadeOut(rad_ring), FadeOut(head_k), FadeOut(mark_k), *running(0.4), run_time=0.4)
        self.play(FadeIn(rad_lbl), *running(0.6), run_time=0.6)
        self.play(straight_out.animate.set_value(1.0), *running(2.0), run_time=2.0)
        self.play(FadeIn(seg_rad), *running(0.4), run_time=0.4)
        hold_for(self, N, "thermostat", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "laibung"), running)
        lb_lbl = math_label(rf"\Delta\theta = {label_number(DT_LAIBUNG)}\,\mathrm{{K}}", np.array([rk["x_out"] + 0.42, rk["sill"] - 0.10, 0]),
                            size=LABEL_FONT_SIZE, color=P_BLUE, edge="left")
        seg_lb = math_label(tr(rf"\text{{Reveal}}\; {label_number(e_lb)}\,\mathrm{{Wh}}", rf"\text{{Laibung}}\; {label_number(e_lb)}\,\mathrm{{Wh}}"), size=LABEL_FONT_SIZE, color=P_DEEP_DARK)
        seg_lb.scale_to_fit_width(min(seg_lb.width, e_lb * unit - 0.12)).move_to([bx + (e_air + e_rad + e_lb / 2) * unit, yr_k, 0])
        self.play(cool.animate.set_value(1.0), FadeIn(lb_lbl), *running(2.0), run_time=2.0)
        self.play(*running(4.8), run_time=4.8)
        self.play(FadeIn(seg_lb), *running(0.4), run_time=0.4)
        hold_for(self, N, "laibung", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "sum"), running)
        tot_k.clear_updaters()
        tot_k_final = math_label(rf"\approx {label_number(round(e_kipp, -1))}\,\mathrm{{Wh}}", size=LABEL_FONT_SIZE, color=P_ORANGE)
        tot_k_final.move_to(tot_k.get_left() + RIGHT * tot_k_final.width / 2)
        ratio = math_label(rf"\approx {label_number(e_kipp / e_air, 1)} \times", size=BODY_FONT_SIZE, color=P_ORANGE)
        ratio.next_to(tot_k_final, RIGHT, buff=0.3)
        self.play(fade_through(stage.transition("ventilation.natural.purge-or-tilt.tilted-total-final", source=tot_k, target=tot_k_final)), *running(0.6), run_time=0.6)
        self.play(*running(6.6), run_time=6.6)
        bar_still = row_s.copy()
        for part in bar_still.get_family():
            part.clear_updaters()
        self.play(fade_through(stage.transition("ventilation.natural.purge-or-tilt.ratio-from-purge-row", source=bar_still, target=ratio)), *running(0.8), run_time=0.8)
        hold_for(self, N, "sum", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "rule"), running)
        rule = Text(tr("open wide briefly instead of tilting", "kurz und weit öffnen statt kippen"), font_size=BODY_FONT_SIZE, color=P_GREEN)
        rule_box = SurroundingRectangle(rule, color=P_GREEN, buff=_theme_module.UI_SPACING, corner_radius=0, stroke_width=_theme_module.CHROME_BORDER)
        VGroup(rule, rule_box).move_to([4.0, yr_s, 0])
        self.play(FadeOut(rad_lbl), FadeOut(stoss_eq), *running(0.4), run_time=0.4)
        self.play(FadeIn(rule), Create(rule_box), *running(0.8), run_time=0.8)
        hold_for(self, N, "rule", during=running)

        caption = carry_caption(self, caption, subtitle_text(N, "summer"), running)
        e_sum = C_LUFT * vol * (T_OUT_DAY - T_IN_SUMMER)
        winter_rows = VGroup(row_s, row_k, tot_s, tot_k_final, ratio, air_s_lbl, seg_air, seg_rad, seg_lb,
                             row_labels, lb_lbl, source, note, rule, rule_box)
        sun =sun_glyph(np.array([bx - 0.9, yr_s - 0.3, 0.0])).scale(0.32)
        sum_bar = Rectangle(width=e_sum * unit, height=0.5, stroke_width=1.2, color=P_YELLOW, fill_color=P_YELLOW,
                            fill_opacity=0.72).move_to([bx + e_sum * unit / 2, yr_s - 0.3, 0])
        sum_head = math_label(tr(r"\text{Summer}\quad \Delta\theta = 6\,\mathrm{K}", r"\text{Sommer}\quad \Delta\theta = 6\,\mathrm{K}"), size=LABEL_FONT_SIZE, color=P_YELLOW)
        sum_head.move_to([bx + sum_head.width / 2, yr_s + 0.28, 0])
        sum_val = math_label(rf"{label_number(C_LUFT, 2)}\,\frac{{\mathrm{{Wh}}}}{{\mathrm{{m^{{3}}\,K}}}} \cdot {label_number(vol)}\,\mathrm{{m^{{3}}}} \cdot {label_number(T_OUT_DAY - T_IN_SUMMER)}\,\mathrm{{K}} \approx {label_number(round(e_sum, -1))}\,\mathrm{{Wh}}",
                             size=LABEL_FONT_SIZE, color=P_YELLOW)
        sum_val.next_to(sum_bar, RIGHT, buff=0.2)
        for part in winter_rows.get_family():
            part.clear_updaters()
        state["heat"], state["air"] = [], []
        self.play(FadeOut(winter_rows), t_s.animate.set_value(0.0), t_k.animate.set_value(0.0), cool.animate.set_value(0.0), valve_s.animate.set_value(0.0), valve_k.animate.set_value(0.0), *_power(rs["rad"], False), *_power(rk["rad"], False),
                  *running(0.8), run_time=0.8)
        sash_s, open_s = _swap_sash(sash_s, rs["window"], fraction=1.0)
        self.play(FadeIn(sun), FadeIn(sum_head), GrowFromEdge(sum_bar, LEFT), *running(1.6), run_time=1.6)
        self.play(FadeIn(sum_val), *running(0.6), run_time=0.6)
        self.play(*running(2.2), run_time=2.2)
        state["air"] = ["k"]
        self.play(t_k.animate.set_value(T_STOSS), *running(1.8), run_time=1.8, rate_func=linear)
        self.play(*open_s, FadeIn(pose_s), *running(0.8), run_time=0.8)
        state["air"] = ["s", "k"]
        self.play(t_s.animate.set_value(T_STOSS), t_k.animate.set_value(2 * T_STOSS), *running(2.0), run_time=2.0, rate_func=linear)
        hold_for(self, N, "summer", during=running)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Cross ventilation: pressure difference and both openings
class Beat3_Querlueftung(Scene):
    NARRATION = [
        ("intro",
         "If the airflow is to become stronger and still stay natural, we open two opposite facades.",
         "Soll der Luftstrom stärker werden und trotzdem natürlich bleiben, öffnen wir zwei gegenüberliegende Fassaden."),
        ("pressure",
         "The wind now presses on the windward side and pulls on the leeward side. This pressure difference drives the air through the room, not a fan.",
         "Der Wind drückt nun auf der Luvseite und saugt auf der Leeseite. Diese Druckdifferenz treibt die Luft durch den Raum, kein Ventilator."),
        ("formula",
         r"How much air gets through depends on both openings. We combine them into one effective area $A_{\mathrm{eff}}$.",
         r"Wie viel Luft dabei durchkommt, hängt von beiden Öffnungen ab. Wir fassen sie zu einer wirksamen Fläche $A_{\mathrm{eff}}$ zusammen."),
        ("a1",
         "In it, $A_1$ stands for the inlet opening on the windward side.",
         "Darin steht $A_1$ für die Zuluftöffnung auf der Luvseite."),
        ("a2",
         "And $A_2$ stands for the outlet opening on the leeward side.",
         "Und $A_2$ steht für die Abluftöffnung auf der Leeseite."),
        ("limit",
         "The smaller of the two governs the airflow. If we narrow the outlet, the cross flow collapses, if we open it, the air flows again.",
         "Die kleinere von beiden bestimmt den Luftstrom. Verengen wir den Auslass, bricht der Durchzug ein, öffnen wir ihn, strömt die Luft wieder."),
        ("summer",
         "So we size both sides together. In summer this flush removes a lot of heat at night, but it does not replace a cooling plant.",
         "Also dimensionieren wir beide Seiten gemeinsam. Im Sommer führt diese Spülung nachts viel Wärme ab, ersetzt aber keine Kälteanlage."),
        ("winter",
         "In winter the same wind pressure draws cold air through the room. That quickly costs heat, so we air briefly and close both sides.",
         "Im Winter zieht derselbe Winddruck kalte Luft durch den Raum. Das kostet schnell Wärme, darum lüften wir kurz und schließen beide Seiten."),
    ]
    TOPIC_ENDS = ("pressure", "a2", "limit")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Cross ventilation: both openings count", "Querlüftung: beide Öffnungen zählen"))
        din = reference_chip(_references.cite("din-en-16798-7"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        metre = CROSS_METRE
        wall_t, floor_t, ceil_t = (v * metre for v in (_manim_module.ROOM_WALL_M, ROOM_FLOOR_M, ROOM_CEILING_M))
        clear_w, clear_h = 8.5 * metre, _manim_module.ROOM_CLEAR_M[1] * metre
        floor_top = CROSS_FLOOR_Y
        win_y, win_h = floor_top + (0.9 + 0.7) * metre, 1.4 * metre
        room_c = np.array([0.0, floor_top + clear_h / 2, 0.0])
        shell = _manim_module.room_shell(room_c, clear_w, clear_h, wall=wall_t, slab=floor_t, ceiling=ceil_t,
                                         window_side="both", window_y=win_y, window_h=win_h)
        room, floor = shell[0], shell[1]
        # Both façades open from the start — outer-leaf casements, not empty wall gaps.
        left_win = _window(np.array([room_c[0] - clear_w / 2 - wall_t / 2, win_y, 0.0]), height=win_h, width=wall_t, color=P_GREEN, open_fraction=1.0)
        right_win = _window(np.array([room_c[0] + clear_w / 2 + wall_t / 2, win_y, 0.0]), height=win_h, width=wall_t, color=P_ORANGE, inward=-1, open_fraction=1.0)
        living = VGroup(*[furnish(cast, metre, floor_top, left=room_c[0] - clear_w / 2 + x_m * metre) for cast, x_m in CROSS_LIVING])

        x_out = float(room.get_right()[0])
        side_x = (x_out + 6.75) / 2
        a1, a2 = ValueTracker(CROSS_A1), ValueTracker(CROSS_A1)
        label_y = win_y - win_h / 2 - 0.42

        def opening(sign: float, index: int, value, name: str, color: str):
            """📐 Symbol, live area and role of one opening, below its window and outside the wall."""
            symbol = math_label(rf"A_{{{index}}}", size=BODY_FONT_SIZE, color=color)
            symbol.move_to(np.array([sign * side_x - 0.62, label_y, 0.0]))
            area = math_readout(lambda: rf"= {label_number(value(), 2)}\,\mathrm{{m^{{2}}}}", np.array([sign * side_x - 0.32, label_y, 0.0]), size=BODY_FONT_SIZE, color=color)
            symbol.shift(UP * (area.family_members_with_points()[1].get_bottom()[1] - symbol.family_members_with_points()[0].get_bottom()[1]))
            role = Text(name, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([sign * side_x, label_y - 0.4, 0.0]))
            return symbol, area, role

        a1_lbl, a1_area, a1_role = opening(-1.0, 1, a1.get_value, tr("inlet opening", "Zuluftöffnung"), P_GREEN)
        a2_lbl, a2_area, a2_role = opening(1.0, 2, a2.get_value, tr("outlet opening", "Abluftöffnung"), P_ORANGE)

        rows = [floor_top + h * metre for h in CROSS_ROWS_M]

        def _arrows(x0: float, x1: float, color: str):
            return VGroup(*[Arrow(np.array([x0, y, 0.0]), np.array([x1, y, 0.0]), buff=0, color=color, stroke_width=4, max_tip_length_to_length_ratio=0.12) for y in rows])

        gusts, pull = _arrows(-6.55, -x_out - 0.62, P_CYAN), _arrows(x_out + 0.62, 6.55, P_ORANGE)
        wind_lbl = Text("Wind", font_size=BODY_FONT_SIZE, color=P_CYAN).move_to(np.array([-side_x, rows[0] + 0.30, 0.0]))
        suction_lbl = Text(tr("suction", "Sog"), font_size=BODY_FONT_SIZE, color=P_ORANGE).move_to(np.array([side_x, rows[0] + 0.30, 0.0]))

        luv = _badge(tr("Windward", "Luv"), tr("+ overpressure", "+ Überdruck"), P_CYAN)
        luv.move_to(np.array([-side_x, 2.5, 0.0]))
        lee = _badge(tr("Leeward", "Lee"), tr("− underpressure", "− Unterdruck"), P_ORANGE)
        lee.move_to(np.array([side_x, 2.5, 0.0]))

        aeff_wide = math_label(tr(r"A_{eff} \approx 0.35\,\mathrm{m^{2}}", r"A_{eff} \approx 0{,}35\,\mathrm{m^{2}}"), size=BODY_FONT_SIZE, color=P_CYAN)
        aeff_wide.move_to(np.array([0.0, float(room.get_top()[1]) + 0.36, 0.0]))
        aeff_thin = math_label(tr(r"A_{eff} \approx 0.10\,\mathrm{m^{2}}", r"A_{eff} \approx 0{,}10\,\mathrm{m^{2}}"), size=BODY_FONT_SIZE, color=P_RED).move_to(aeff_wide)
        tip = Text(tr("Summer: purge before the chiller", "Sommer: Spülung vor der Kältemaschine"), font_size=BODY_FONT_SIZE, color=P_YELLOW)
        tip.move_to(aeff_wide)
        tip_winter = Text(tr("Winter: ventilate briefly, then close", "Winter: kurz lüften, danach schließen"), font_size=BODY_FONT_SIZE, color=P_CYAN).move_to(aeff_wide)
        wash = Rectangle(
            width=clear_w, height=clear_h, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.0,
        ).move_to(room_c)

        def _cross(rows_m):
            return VGroup(*[
                smooth_path([
                    np.array([-x_out - 0.5, y0, 0.0]),
                    np.array([-x_out + 0.3, y0, 0.0]),
                    np.array([0.0, y1, 0.0]),
                    np.array([2.2, y2, 0.0]),
                    np.array([x_out - 0.3, y3, 0.0]),
                    np.array([x_out + 0.5, y3, 0.0]),
                ])
                for y0, y1, y2, y3 in ([floor_top + h * metre for h in row] for row in rows_m)
            ])

        cross = _cross([(h,) * 4 for h in CROSS_ROWS_M])
        cross_thin = _cross([(h, h, CROSS_ROWS_M[1] + 0.7 * (h - CROSS_ROWS_M[1]), CROSS_ROWS_M[1] + 0.35 * (h - CROSS_ROWS_M[1])) for h in CROSS_ROWS_M])

        eq, eq_box, items = math_panel([
            ("aeff", r"A_{eff}", P_CYAN), (None, "=", P_WHITE),
            ("root",
             rf"\frac{{1}}{{\sqrt{{\textcolor{{{P_GREEN}}}{{\frac{{1}}{{A_{{1}}^{{2}}}}}} \; + \; "
             rf"\textcolor{{{P_ORANGE}}}{{\frac{{1}}{{A_{{2}}^{{2}}}}}}}}}}",
             P_WHITE),
            (None, r"\quad A_{eff}\;\text{in}\;\mathrm{m^{2}}", P_PRIMARY),
        ], color=P_CYAN, edge_buff=1.85)
        _inner = items["root"][0][2][0][1]
        items["a1"], items["a2"] = _inner[0], _inner[2]

        self.play(Create(room), Create(floor), run_time=1.3)
        self.play(FadeIn(left_win), FadeIn(right_win), FadeIn(living), run_time=0.9)
        ways_in = VGroup(*[SurroundingRectangle(win, color=color, buff=0.1, stroke_width=3, corner_radius=0) for win, color in ((left_win, P_GREEN), (right_win, P_ORANGE))])
        self.play(Create(ways_in), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=0.3 + 1.3 + 0.9 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "pressure"))

        def through(rt, paths=cross, color=P_CYAN, speed=0.45, waves=6, end=None):
            return [_streams([(paths, color, end)], rt, speed=speed, waves=waves)]

        self.play(FadeOut(ways_in), LaggedStart(*[GrowArrow(a) for a in gusts], lag_ratio=0.18), FadeIn(wind_lbl), FadeIn(luv), run_time=1.2)
        self.play(LaggedStart(*[GrowArrow(a) for a in pull], lag_ratio=0.18), FadeIn(suction_lbl), FadeIn(lee), run_time=1.2)
        guides = flow_guides(cross, P_GREEN)
        self.play(Create(guides), *through(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "pressure", during=through)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "formula"), through)
        shares = VGroup(items["a1"].copy(), items["a2"].copy())
        for key in ("a1", "a2"):
            items[key].set_opacity(0)
        self.play(*[FadeIn(m) for m in (a1_lbl, a1_area, a2_lbl, a2_area)], *through(1.0), run_time=1.0)

        self.play(Create(eq_box), FadeIn(eq), *through(1.2), run_time=1.2)
        self.play(
            fade_through(stage.transition("ventilation.natural.cross-ventilation.a1-into-formula", source=a1_lbl, target=shares[0]), near=0.12),
            fade_through(stage.transition("ventilation.natural.cross-ventilation.a2-into-formula", source=a2_lbl, target=shares[1]), near=0.12),
            *through(1.2),
            run_time=1.2,
        )
        for key in ("a1", "a2"):
            items[key].set_opacity(1)
        self.remove(shares, *shares)
        self.add(eq)
        self.play(FadeIn(aeff_wide), *through(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "formula", during=through)

        for key, win, role, color in (("a1", left_win, a1_role, P_GREEN), ("a2", right_win, a2_role, P_ORANGE)):
            ring = highlight_param(items, key, color=color)
            spot = SurroundingRectangle(win, color=color, buff=0.1, stroke_width=3, corner_radius=0)
            caption = carry_caption(self, caption, subtitle_text(self.NARRATION, key), through)
            self.play(Create(ring), Create(spot), FadeIn(role), *through(0.8), run_time=0.8)
            hold_for(self, self.NARRATION, key, during=through)
            self.play(FadeOut(ring), FadeOut(spot), *through(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "limit"), through)

        def choked(rt):
            return through(rt, cross_thin, speed=0.13, waves=3)

        self.play(*through(2.4), run_time=2.4)
        guides_thin = flow_guides(cross_thin, P_RED)
        right_sash, swap = _swap_sash(right_win.window["sash"], right_win.window, fraction=0.28)
        self.play(
            *swap, a2.animate.set_value(CROSS_A2_THIN),
            fade_through(stage.transition("ventilation.natural.cross-ventilation.aeff-thin", source=aeff_wide, target=aeff_thin)),
            stage.transition("ventilation.natural.cross-ventilation.guides-thin", source=guides, target=guides_thin),
            run_time=1.5,
        )
        a2_ring = highlight_param(items, "a2", color=P_RED)
        self.play(Create(a2_ring), *choked(0.8), run_time=0.8)
        self.play(*choked(0.8), run_time=0.8)
        guides = flow_guides(cross, P_GREEN)
        right_sash, swap = _swap_sash(right_sash, right_win.window, fraction=1.0)
        self.play(
            *swap, a2.animate.set_value(CROSS_A1),
            fade_through(stage.transition("ventilation.natural.cross-ventilation.aeff-wide-again", source=aeff_thin, target=aeff_wide)),
            stage.transition("ventilation.natural.cross-ventilation.guides-wide-again", source=guides_thin, target=guides),
            FadeOut(a2_ring),
            run_time=1.4,
        )
        hold_for(self, self.NARRATION, "limit", during=through)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "summer"), through)
        self.play(
            fade_through(stage.transition("ventilation.natural.cross-ventilation.tip-summer", source=aeff_wide, target=tip)),
            *through(1.6, color=P_BLUE, end=P_ORANGE),
            run_time=1.6,
        )
        hold_for(self, self.NARRATION, "summer", during=lambda rt: through(rt, color=P_BLUE, end=P_ORANGE))

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "winter"), lambda rt: through(rt, color=P_BLUE, end=P_ORANGE))
        self.add(wash)
        wash.set_z_index(-1)

        def icy(rt):
            return through(rt, speed=0.6, color=P_BLUE, end=P_ORANGE)

        self.play(
            fade_through(stage.transition("ventilation.natural.cross-ventilation.tip-winter", source=tip, target=tip_winter)),
            wash.animate.set_fill(P_BLUE, opacity=0.14),
            *icy(1.7),
            run_time=1.7,
        )
        self.play(*icy(4.2), run_time=4.2)
        left_sash, shut_left = _swap_sash(left_win.window["sash"], left_win.window, fraction=0.0)
        right_sash, shut_right = _swap_sash(right_sash, right_win.window, fraction=0.0)
        self.play(*shut_left, *shut_right, a1.animate.set_value(0.0), a2.animate.set_value(0.0), wash.animate.set_fill(P_ORANGE, opacity=0.10), run_time=1.0)
        hold_for(self, self.NARRATION, "winter")
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 – Stack effect: height makes the pressure
S_LOW = _stack_chain(2.5, T_OUT_NIGHT, T_IN_SUMMER)
S_TALL = _stack_chain(4.4, T_OUT_NIGHT, T_IN_SUMMER)
S_WINTER = _stack_chain(4.4, T_OUT_WINTER, T_IN_WINTER)


class Beat4_Auftrieb(Scene):
    NARRATION = [
        ("intro",
         "When the wind drops, buoyancy remains: warm air is lighter and leaves through a high opening, cool air follows through a low one.",
         "Fällt der Wind aus, bleibt uns der Auftrieb: Warme Luft ist leichter und geht durch eine hohe Öffnung hinaus, kühle strömt durch eine tiefe nach."),
        ("shaft",
         "A stairwell or a shaft carries the warm air up to the high outlet opening like a chimney, even on still days.",
         "Ein Treppenhaus oder ein Schacht führt die warme Luft wie ein Kamin zur hohen Abluftöffnung, auch an windstillen Tagen."),
        ("density",
         r"Why does it rise at all? Because warm air is lighter: the higher its temperature $\theta$, the smaller its density $\rho$ becomes.",
         r"Warum steigt sie überhaupt? Weil warme Luft leichter ist: Je höher ihre Temperatur $\theta$ ist, desto kleiner wird ihre Dichte $\rho$."),
        ("drho",
         r"Outside, at $18\,\mathrm{°C}$, the air has $1.212\,\mathrm{kg/m^3}$, inside at $26\,\mathrm{°C}$ only $1.180\,\mathrm{kg/m^3}$. That is a difference $\Delta\rho$ of $0.032\,\mathrm{kg/m^3}$.",
         r"Außen, bei $18\,\mathrm{°C}$, hat die Luft $1{,}212\,\mathrm{kg/m^3}$, innen bei $26\,\mathrm{°C}$ nur $1{,}180\,\mathrm{kg/m^3}$. Das ist ein Unterschied $\Delta\rho$ von $0{,}032\,\mathrm{kg/m^3}$."),
        ("pressure",
         r"Over the height $h$ between inlet and outlet opening this becomes a pressure $\Delta p$. At $h = 2.5\,\mathrm{m}$ that is $0.8\,\mathrm{Pa}$.",
         r"Über die Höhe $h$ zwischen Zu- und Abluftöffnung wird daraus ein Druck $\Delta p$. Bei $h = 2{,}5\,\mathrm{m}$ sind das $0{,}8\,\mathrm{Pa}$."),
        ("speed",
         r"This small pressure difference accelerates the air. With $\rho \approx 1.2\,\mathrm{kg/m^3}$ at $20\,\mathrm{°C}$ it reaches a velocity $v$ of $1.15\,\mathrm{m/s}$.",
         r"Dieser kleine Druckunterschied beschleunigt die Luft. Mit $\rho \approx 1{,}2\,\mathrm{kg/m^3}$ bei $20\,\mathrm{°C}$ beträgt ihre Geschwindigkeit $v$ dann $1{,}15\,\mathrm{m/s}$."),
        ("flow",
         r"Velocity times opening area $A$ gives the volume flow. With the coefficient $C_d$ that is about $250\,\mathrm{m^3/h}$.",
         r"Geschwindigkeit mal Öffnungsfläche $A$ ergibt den Volumenstrom. Mit dem Beiwert $C_d$ sind das rund $250\,\mathrm{m^3/h}$."),
        ("taller",
         r"If we raise the outlet, $h$ grows: the shaft lifts it from $2.5\,\mathrm{m}$ to $4.4\,\mathrm{m}$. $\Delta p$ rises to $1.4\,\mathrm{Pa}$, and the air flows faster.",
         r"Setzen wir den Auslass höher, wächst $h$: Der Schacht hebt ihn von $2{,}5$ auf $4{,}4\,\mathrm{m}$. $\Delta p$ steigt auf $1{,}4\,\mathrm{Pa}$, und die Luft strömt schneller."),
        ("winter",
         r"In winter it is $20\,\mathrm{K}$ instead of $8\,\mathrm{K}$. The same shaft then gives $3.8\,\mathrm{Pa}$, $2.7$ times as much: buoyancy is strongest in the cold.",
         r"Im Winter sind es $20\,\mathrm{K}$ statt $8\,\mathrm{K}$. Derselbe Schacht liefert dann $3{,}8\,\mathrm{Pa}$, das $2{,}7$-fache: Bei Kälte wirkt der Auftrieb am stärksten."),
        ("comfort",
         "That is why inlet openings sit low, near the people, and outlet openings high at the roof. This gives comfort without a fan.",
         "Deshalb sitzen die Zuluftöffnungen tief bei den Menschen und die Abluftöffnungen hoch am Dach. So entsteht Komfort ohne Ventilator."),
    ]
    TOPIC_ENDS = ("density", "flow", "winter")

    METRE, FLOOR_TOP, X_IN = 0.68, -0.60, -4.60
    CLEAR_W_M = 5.0
    SHAFT_M, PERSON_M = 2.6, 3.62
    SHAFT_CLEAR_M = 0.6
    SHAFT_WALL_M = 0.14
    VENT_M = (0.4, 0.9)
    SHAFT_STUB_M = 0.20
    SHAFT_RISE_M = 1.9
    LANES_M = (1.55, 2.0, 2.45)

    def _stack_paths(self, rise_m: float):
        """〰️ Outdoors → through the wall vent → low across the room, clear of the person → up into the shaft → out under the rain cap."""
        mid = sum(self.VENT_M) / 2
        top = 2.5 + ROOM_CEILING_M + self.SHAFT_STUB_M + rise_m + 0.07
        point = lambda x_m, y_m: np.array([self.X_IN + x_m * self.METRE, self.FLOOR_TOP + y_m * self.METRE, 0.0])
        return VGroup(*[
            smooth_path([point(-1.35, mid + off), point(-0.36, mid + off), point(0.1, mid + off), point(0.6 * reach, 0.42 + off), point(reach, 0.75 + off),
                         point(self.SHAFT_M + side * 0.6, 1.9), point(self.SHAFT_M + side, 2.5), point(self.SHAFT_M + side, top)])
            for off, side, reach in zip((0.12, 0.0, -0.12), (-0.16, 0.0, 0.16), self.LANES_M)
        ])

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)
        N = self.NARRATION

        subtitle = section_heading(tr("Stack effect: height creates pressure", "Auftrieb: Höhe erzeugt Druck"))
        din = reference_chip(_references.cite("din-en-16798-7"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        #region Section: room, wall vent, exhaust shaft
        metre, floor_top = self.METRE, self.FLOOR_TOP
        at = lambda x_m, y_m: np.array([self.X_IN + x_m * metre, floor_top + y_m * metre, 0.0])
        wall_t, floor_t, roof_t = (v * metre for v in (_manim_module.ROOM_WALL_M, ROOM_FLOOR_M, ROOM_CEILING_M))
        clear_w, clear_h = self.CLEAR_W_M * metre, _manim_module.ROOM_CLEAR_M[1] * metre
        room_c = at(self.CLEAR_W_M / 2, _manim_module.ROOM_CLEAR_M[1] / 2)
        vent_lo, vent_hi = (floor_top + v * metre for v in self.VENT_M)
        shell = _manim_module.room_shell(room_c, clear_w, clear_h, wall=wall_t, slab=floor_t, ceiling=roof_t,
                                         window_side="left", window_y=(vent_lo + vent_hi) / 2, window_h=vent_hi - vent_lo)
        room, floor = shell[0], shell[1]
        ceiling_y, room_top = floor_top + clear_h, floor_top + clear_h + roof_t
        x_wall_out, x_wall_in = self.X_IN - wall_t, self.X_IN
        vent_mid = (vent_lo + vent_hi) / 2
        inlet = _wall_vent(x_wall_out, x_wall_in, vent_lo, vent_hi)
        vent_frame, hood = inlet[0], inlet[2]
        inlet_lbl = Text(tr("Inlet opening", "Zuluftöffnung"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        inlet_lbl.move_to(np.array([x_wall_out - 0.18 - inlet_lbl.width / 2, vent_hi + 0.62, 0.0]))
        person = staffage_motion("shared-person-neutral", unit=metre, anchor=at(self.PERSON_M, 0.0), mirror=True)
        shelf = furnish("ventilation-furnishing-bookshelf", metre, floor_top, right=self.X_IN + clear_w)

        shaft_x = float(at(self.SHAFT_M, 0.0)[0])
        shaft = _roof_shaft(shaft_x, ceiling_y, roof_t, metre, clear_m=self.SHAFT_CLEAR_M, wall_m=self.SHAFT_WALL_M, stub_m=self.SHAFT_STUB_M)
        shaft_walls, ceiling_gap, grille, outlet = shaft["walls"], shaft["gap"], shaft["grille"], shaft["outlet"]
        half_clear, cap_y, top_y, rise = shaft["half"], shaft["cap_y"], shaft["top_y"], self.SHAFT_RISE_M * metre
        dim_x = self.X_IN + clear_w + wall_t + 0.42
        top_tick = DashedLine(np.array([shaft_x + half_clear + 0.3, top_y, 0.0]), np.array([dim_x + 0.12, top_y, 0.0]), color=P_CYAN, stroke_width=1.6, dash_length=0.07)
        low_tick = DashedLine(np.array([self.X_IN + clear_w + wall_t + 0.08, vent_mid, 0.0]), np.array([dim_x + 0.12, vent_mid, 0.0]), color=P_CYAN, stroke_width=1.6, dash_length=0.07)
        outlet_lbl = Text(tr("Outlet opening", "Abluftöffnung"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        outlet_lbl.move_to(np.array([shaft_x - half_clear - 0.5 - outlet_lbl.width / 2, cap_y + 0.06, 0.0]))
        outlet_leader = Line(outlet_lbl.get_right() + RIGHT * 0.08, np.array([shaft_x - half_clear - 0.12, top_y, 0.0]), color=P_ORANGE, stroke_width=1.6)
        outlet_group = VGroup(outlet, outlet_lbl, outlet_leader)
        #endregion

        #region Density: one cubic metre of air outside and inside
        def _cube(x: float, y: float, count: int, color: str, seed: int):
            """🧊 One cubic metre of air as a box — the heavier air holds more particles."""
            rng, side = np.random.default_rng(seed), DENSITY_BOX
            frame = Square(side_length=side, color=color, stroke_width=2.2, fill_color=color, fill_opacity=0.12).move_to(np.array([x, y, 0.0]))
            cols, step = 6, side / 6
            cells = rng.permutation(cols * cols)[:count]
            dots = VGroup(*[Dot(np.array([x - side / 2 + (c % cols + 0.5) * step, y - side / 2 + (c // cols + 0.5) * step, 0.0]) + 0.16 * step * np.append(rng.uniform(-1, 1, 2), 0.0),
                                radius=0.034, color=color) for c in cells])
            return VGroup(frame, dots)

        def _legend(season, season_color, t_out, t_in):
            def row(y, sym, t, rho, tag, count, color):
                words = VGroup(
                    Text(tag, font_size=LABEL_FONT_SIZE, color=P_WHITE),
                    math_label(rf"\theta_{{{sym}}} = {label_number(t)}\,\mathrm{{°C}}", size=BODY_FONT_SIZE, color=color),
                    math_label(rf"\rho(\theta_{{{sym}}}) = {label_number(rho, 3)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}}", size=BODY_FONT_SIZE, color=color),
                ).arrange(DOWN, aligned_edge=LEFT, buff=0.11)
                words.move_to(np.array([LEGEND_X + DENSITY_BOX + 0.25 + words.width / 2, y, 0.0]))
                return VGroup(_cube(LEGEND_X + DENSITY_BOX / 2, y, count, color, count), words)

            head = VGroup(Text(season, font_size=BODY_FONT_SIZE, color=season_color),
                          math_label(tr(r"\text{each box}\;\,1\,\mathrm{m^{3}}\;\text{of air}", r"\text{je Kasten}\;\,1\,\mathrm{m^{3}}\;\mathrm{Luft}"), size=LABEL_FONT_SIZE, color=P_WHITE)).arrange(RIGHT, buff=0.35)
            head.move_to(np.array([LEGEND_X + head.width / 2, 2.45, 0.0]))
            return VGroup(head, row(1.42, "e", t_out, _rho_air(t_out), tr("outside · heavy", "außen · schwer"), 28, P_BLUE),
                          row(0.02, "i", t_in, _rho_air(t_in), tr("inside · light", "innen · leicht"), 19, P_ORANGE))

        legend = _legend(tr("Summer night", "Sommernacht"), P_BLUE, T_OUT_NIGHT, T_IN_SUMMER)
        legend_winter = _legend("Winter", P_CYAN, T_OUT_WINTER, T_IN_WINTER)
        #endregion

        stack = {"paths": self._stack_paths(0.0), "speed": 0.42, "from": P_CYAN}

        def rising(rt):
            return [_streams([(stack["paths"], stack["from"], P_ORANGE)], rt, speed=stack["speed"], waves=6)]

        height, t_out_tr, t_in_tr = ValueTracker(2.5), ValueTracker(T_OUT_NIGHT), ValueTracker(T_IN_SUMMER)

        def chain():
            return _stack_chain(height.get_value(), t_out_tr.get_value(), t_in_tr.get_value())

        def step(row: int, src, color: str):
            return math_readout(src, np.array([CHAIN_X, 1.95 - 0.92 * row, 0.0]), size=BODY_FONT_SIZE, color=color)

        out_rho = step(0, lambda: rf"\Delta\rho = {label_number(chain()['drho'], 3)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}}", P_BLUE)
        out_dp = step(1, lambda: rf"\Delta p = {label_number(chain()['dp'], 1)}\,\mathrm{{Pa}}", P_YELLOW)
        out_v = step(2, lambda: rf"v = {label_number(chain()['v'], 2)}\,\frac{{\mathrm{{m}}}}{{\mathrm{{s}}}}", P_CYAN)
        out_q = step(3, lambda: rf"\dot{{V}} = {label_number(round(chain()['vdot_h'], -1))}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{h}}}}", P_GREEN)
        links = [Arrow(np.array([CHAIN_X + 0.35, 1.95 - 0.92 * row - 0.32, 0.0]), np.array([CHAIN_X + 0.35, 1.95 - 0.92 * row - 0.66, 0.0]), buff=0, color=P_WHITE,
                       stroke_width=2.4, tip_length=0.12) for row in range(3)]

        def case_tag(en, de):
            return Text(tr(en, de), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([6.81, 3.02, 0.0]), aligned_edge=RIGHT)

        case_low = case_tag("Summer night · h = 2.5 m", "Sommernacht · h = 2,5 m")
        case_tall = case_tag("Summer night · h = 4.4 m", "Sommernacht · h = 4,4 m")
        case_winter = case_tag("Winter · h = 4.4 m", "Winter · h = 4,4 m")

        def relabel(old, new):
            """🏷️ The previous case has left its place before the next one appears there."""
            return [FadeOut(old, rate_func=squish_rate_func(smooth, 0.0, 0.45)), FadeIn(new, rate_func=squish_rate_func(smooth, 0.55, 1.0))]

        def ru(value, digits=0):
            return label_number(value, digits)

        def panel_density(s):
            kgm3 = r"\,\frac{\mathrm{kg}}{\mathrm{m^{3}}}"
            return math_panel([
                ("drho", r"\Delta\rho(\theta)", P_BLUE), (None, "=", P_WHITE),
                ("diff", r"\rho(\theta_{e}) - \rho(\theta_{i})", P_BLUE), (None, "=", P_WHITE),
                ("val", rf"{ru(s['rho_e'], 3)}{kgm3} - {ru(s['rho_i'], 3)}{kgm3} = {ru(s['drho'], 3)}{kgm3}", P_YELLOW),
            ], color=P_BLUE)

        def panel_dp(s, h):
            return math_panel([
                ("dp", r"\Delta p", P_YELLOW), (None, "=", P_WHITE),
                ("drho", r"\Delta\rho", P_BLUE), (None, r"\cdot", P_WHITE),
                ("g", "g", P_WHITE), (None, r"\cdot", P_WHITE),
                ("h", "h", P_CYAN), (None, "=", P_WHITE),
                ("val", rf"{ru(s['drho'], 3)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}} \cdot {ru(G_ACC, 2)}\,\frac{{\mathrm{{m}}}}{{\mathrm{{s^{{2}}}}}} \cdot {ru(h, 1)}\,\mathrm{{m}} = {ru(s['dp'], 1)}\,\mathrm{{Pa}}", P_YELLOW),
            ], color=P_YELLOW)

        def panel_v(s):
            return math_panel([
                ("v", r"v(\Delta p)", P_CYAN), (None, "=", P_WHITE),
                ("root", r"\sqrt{2\,\Delta p\,/\,\rho}", P_WHITE), (None, "=", P_WHITE),
                ("val", rf"\sqrt{{2 \cdot {ru(s['dp'], 1)}\,\mathrm{{Pa}}\,/\,{ru(RHO_AIR, 1)}\,\mathrm{{kg/m^{{3}}}}}} ={ru(s['v'], 2)}\,\mathrm{{m/s}}", P_CYAN),
            ], color=P_CYAN, size=0.85 * FORMULA_FONT_SIZE, edge_buff=1.86)

        def panel_q(s):
            return math_panel([
                ("q", r"\dot{V}", P_GREEN), (None, "=", P_WHITE),
                ("cd", r"C_{d}", P_WHITE), (None, r"\cdot", P_WHITE),
                ("a", "A", P_CYAN), (None, r"\cdot", P_WHITE),
                ("v", "v", P_CYAN), (None, "=", P_WHITE),
                ("val", rf"{ru(CD_OPENING, 1)} \cdot {ru(A_OPENING, 1)}\,\mathrm{{m^{{2}}}} \cdot {ru(s['v'], 2)}\,\mathrm{{m/s}} = {ru(s['vdot'], 3)}\,\mathrm{{m^{{3}}/s}} \approx {ru(round(s['vdot_h'], -1))}\,\mathrm{{m^{{3}}/h}}", P_GREEN),
            ], color=P_GREEN)

        slab_bottom = floor_top - floor_t

        def fit(panel):
            """🗜️ Centre a panel between the floor slab and the caption with a clear gap to both."""
            row, box, items = panel
            group = VGroup(row, box)
            top, bottom = slab_bottom - 0.24, float(caption.get_top()[1]) + 0.21
            group.scale(min(1.0, (top - bottom) / group.height)).move_to(np.array([0.0, (top + bottom) / 2, 0.0]))
            return row, box, items

        def show_panel(old, new, *extra, run_time: float = 1.2):
            """🔁 The previous formula is gone before the next one appears in the same band."""
            if old is not None:
                self.play(FadeOut(old[0]), FadeOut(old[1]), *rising(0.4), run_time=0.4)
            fitted = fit(new)
            self.play(FadeIn(fitted[0]), FadeIn(fitted[1]), *extra, *rising(run_time), run_time=run_time)
            return fitted

        def framed(target, color):
            return SurroundingRectangle(target, color=color, buff=0.1, corner_radius=0, stroke_width=2.8)

        self.play(Create(room), Create(floor), FadeIn(person), FadeIn(shelf), run_time=1.3)
        self.add(ceiling_gap)
        self.play(FadeIn(ceiling_gap), FadeIn(shaft_walls), FadeIn(grille), FadeIn(outlet), FadeIn(inlet), run_time=0.8)
        self.play(FadeIn(inlet_lbl), FadeIn(outlet_lbl), Create(outlet_leader), *rising(0.8), run_time=0.8)
        hold_for(self, N, "intro", used=0.3 + 1.3 + 0.8 + 0.8, during=rising)

        caption = carry_caption(self, caption, subtitle_text(N, "shaft"), rising)
        chimney = VGroup(*[DashedLine(np.array([shaft_x + side * half_clear, cap_y + 0.16, 0.0]), np.array([shaft_x + side * half_clear, cap_y + rise - 0.1, 0.0]), color=P_ORANGE, stroke_width=3) for side in (-1, 1)])
        chimney_cap = DashedVMobject(outlet[0].copy().shift(UP * rise).set_fill(opacity=0.0), num_dashes=26)
        draught = Arrow(np.array([shaft_x, cap_y + 0.25, 0.0]), np.array([shaft_x, cap_y + rise - 0.2, 0.0]), buff=0, color=P_ORANGE, stroke_width=4, max_tip_length_to_length_ratio=0.18)
        shaft_lbl = Text(tr("Stairwell or shaft", "Treppenhaus oder Schacht"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        shaft_lbl.move_to(np.array([shaft_x + half_clear + 0.3 + shaft_lbl.width / 2, cap_y + 0.55 * rise, 0.0]))
        self.play(Create(chimney), FadeIn(shaft_lbl), *rising(1.2), run_time=1.2)
        self.play(GrowArrow(draught), *rising(1.2), run_time=1.2)
        self.play(Create(chimney_cap), *rising(0.8), run_time=0.8)
        hold_for(self, N, "shaft", during=rising)
        self.play(FadeOut(chimney), FadeOut(chimney_cap), FadeOut(draught), FadeOut(shaft_lbl), *rising(0.4), run_time=0.4)

        caption = carry_caption(self, caption, subtitle_text(N, "density"), rising)
        self.play(FadeIn(legend[0]), FadeIn(legend[1]), *rising(1.0), run_time=1.0)
        self.play(*rising(1.2), run_time=1.2)
        self.play(FadeIn(legend[2]), *rising(1.0), run_time=1.0)
        self.remove(*legend)
        self.add(legend)
        hold_for(self, N, "density", during=rising)

        caption = carry_caption(self, caption, subtitle_text(N, "drho"), rising)
        marks = [framed(legend[k][1][2], c) for k, c in ((1, P_BLUE), (2, P_ORANGE))]
        self.play(Create(marks[0]), *rising(0.7), run_time=0.7)
        self.play(*rising(4.8), run_time=4.8)
        self.play(Create(marks[1]), *rising(0.7), run_time=0.7)
        self.play(*rising(3.8), run_time=3.8)
        panel = show_panel(None, panel_density(S_LOW))
        self.play(FadeOut(marks[0]), FadeOut(marks[1]), FadeIn(out_rho), *rising(0.8), run_time=0.8)
        hold_for(self, N, "drho", during=rising)

        def height_token(value: float, y: float):
            return math_label(rf"h = {label_number(value, 1)}\,\mathrm{{m}}", size=BODY_FONT_SIZE, color=P_CYAN).rotate(PI / 2).move_to(np.array([dim_x + 0.3, y, 0.0]))

        def height_arrow(y_top: float):
            return dim_arrow(np.array([dim_x, vent_mid, 0.0]), np.array([dim_x, y_top, 0.0]), color=P_CYAN)

        h_dim, h_tok = height_arrow(top_y), height_token(2.5, (vent_mid + top_y) / 2)
        caption = carry_caption(self, caption, subtitle_text(N, "pressure"), rising)
        self.play(Create(low_tick), Create(top_tick), Create(h_dim), FadeIn(h_tok), FadeIn(case_low), *rising(1.0), run_time=1.0)
        panel = show_panel(panel, panel_dp(S_LOW, 2.5))
        self.play(*rising(2.4), run_time=2.4)
        ring_h = highlight_param(panel[2], "h", color=P_CYAN)
        self.play(Create(ring_h), *rising(0.6), run_time=0.6)
        self.play(GrowArrow(links[0]), FadeIn(out_dp), *rising(0.8), run_time=0.8)
        hold_for(self, N, "pressure", during=rising)
        self.play(FadeOut(ring_h), *rising(0.25), run_time=0.25)

        caption = carry_caption(self, caption, subtitle_text(N, "speed"), rising)
        panel = show_panel(panel, panel_v(S_LOW))
        self.play(*rising(6.6), run_time=6.6)
        self.play(GrowArrow(links[1]), FadeIn(out_v), *rising(0.8), run_time=0.8)
        hold_for(self, N, "speed", during=rising)

        caption = carry_caption(self, caption, subtitle_text(N, "flow"), rising)
        a_lbl = math_label(rf"A = {ru(A_OPENING, 1)}\,\mathrm{{m^{{2}}}}", size=LABEL_FONT_SIZE, color=P_CYAN)
        a_lbl.move_to(np.array([inlet_lbl.get_center()[0], float(inlet_lbl.get_center()[1]) - 0.36, 0.0]))
        spot = framed(vent_frame, P_CYAN)
        self.play(FadeIn(a_lbl), Create(spot), *rising(0.8), run_time=0.8)
        panel = show_panel(panel, panel_q(S_LOW))
        self.play(*rising(2.4), run_time=2.4)
        ring_q = highlight_param(panel[2], "a", color=P_CYAN)
        self.play(Create(ring_q), *rising(0.6), run_time=0.6)
        self.play(GrowArrow(links[2]), FadeIn(out_q), *rising(0.8), run_time=0.8)
        hold_for(self, N, "flow", during=rising)
        self.play(FadeOut(ring_q), FadeOut(spot), *rising(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(N, "taller"))
        self.play(FadeOut(panel[0]), FadeOut(panel[1]), run_time=0.4)
        self.play(
            *[
                wall.animate.stretch_to_fit_height(wall.height + rise, about_edge=DOWN)
                for wall in shaft_walls
            ],
            outlet_group.animate.shift(UP * rise), top_tick.animate.shift(UP * rise),
            stage.transition("ventilation.natural.stack-effect.height-dimension-taller", source=h_dim, target=height_arrow(top_y + rise)),
            fade_through(stage.transition("ventilation.natural.stack-effect.height-token-taller", source=h_tok, target=height_token(4.4, (vent_mid + top_y + rise) / 2))),
            *relabel(case_low, case_tall),
            height.animate.set_value(4.4),
            run_time=1.6,
        )
        stack["paths"], stack["speed"] = self._stack_paths(self.SHAFT_RISE_M), 0.42 * S_TALL["v"] / S_LOW["v"]
        self.play(*rising(2.4), run_time=2.4)
        panel = show_panel(None, panel_dp(S_TALL, 4.4))
        hold_for(self, N, "taller", during=rising)

        caption = carry_caption(self, caption, subtitle_text(N, "winter"), rising)
        stack["speed"], stack["from"] = 0.42 * S_WINTER["v"] / S_LOW["v"], P_BLUE
        self.play(
            fade_through(stage.transition("ventilation.natural.stack-effect.legend-winter", source=legend, target=legend_winter)),
            *relabel(case_tall, case_winter),
            t_out_tr.animate.set_value(T_OUT_WINTER), t_in_tr.animate.set_value(T_IN_WINTER),
            *rising(1.6),
            run_time=1.6,
        )
        panel = show_panel(panel, panel_dp(S_WINTER, 4.4))
        hold_for(self, N, "winter", during=rising)

        caption = carry_caption(self, caption, subtitle_text(N, "comfort"), rising)
        self.play(Create(framed(VGroup(vent_frame, hood, inlet_lbl, a_lbl), P_CYAN)), *rising(0.8), run_time=0.8)
        self.play(*rising(0.8), run_time=0.8)
        self.play(Create(framed(person, P_CYAN)), *rising(0.8), run_time=0.8)
        self.play(*rising(0.6), run_time=0.6)
        self.play(Create(framed(outlet, P_ORANGE)), *rising(0.8), run_time=0.8)
        hold_for(self, N, "comfort", during=rising)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 – Night purge over a two-day summer profile
class Beat5_Nachtlueftung(Scene):
    NARRATION = [
        ("intro",
         "In a shaded house, summer comfort lives on the airflow at night. Here we see two summer days, the outdoor air in yellow.",
         "Im verschatteten Haus lebt der Sommerkomfort vom Luftstrom der Nacht. Hier sehen wir zwei Sommertage, die Außenluft in Gelb."),
        ("shade",
         "By day the sun hits the facade. External shading stops the radiation before the glass, only the rest reaches the thermal mass.",
         "Tagsüber trifft die Sonne die Fassade. Außenliegende Verschattung hält die Strahlung vor dem Glas ab, nur der Rest erreicht die Speichermasse."),
        ("day",
         "Because it is now hotter outside than inside, the windows stay shut. The building parts take up the heat and get warmer.",
         "Weil es draußen jetzt heißer ist als drinnen, bleiben die Fenster zu. Die Bauteile nehmen die Wärme auf und werden wärmer."),
        ("without",
         "Without night ventilation this stored heat is never released. The red curve climbs, and the room leaves the comfort band.",
         "Ohne Nachtlüftung wird diese gespeicherte Wärme nie abgegeben. Die rote Kurve steigt, und der Raum verlässt das Komfortband."),
        ("night",
         "After sunset, however, the outdoor air gets cooler than the room. Now we open wide and flush with cool air.",
         "Nach Sonnenuntergang wird die Außenluft aber kühler als der Raum. Jetzt öffnen wir weit und spülen mit kühler Luft."),
        ("result",
         "Overnight the mass discharges. On the second day the curve with night ventilation lies about four kelvin lower, without any chiller.",
         "Über Nacht entlädt sich die Masse. Die Kurve mit Nachtlüftung liegt am zweiten Tag rund vier Kelvin tiefer, ganz ohne Kältemaschine."),
        ("schedule",
         "So in summer night ventilation is a schedule, not a fixed setting: wide open at night, closed and shaded by day.",
         "Im Sommer ist Nachtlüftung also ein Zeitplan, keine feste Einstellung: nachts weit offen, tagsüber geschlossen und verschattet."),
        ("winter",
         "In winter the plan reverses: at night the windows stay shut, and the mass keeps the day's warmth. By day we air briefly.",
         "Im Winter kehrt sich der Plan um: Nachts bleiben die Fenster zu, und die Masse hält die Tageswärme. Tagsüber lüften wir kurz."),
    ]
    TOPIC_ENDS = ("without", "result")

    @staticmethod
    def _outdoor(t):
        return 27.5 + 6.0 * np.sin(2 * np.pi * (t - 8.0) / 24.0)

    @staticmethod
    def _indoor_sealed(t):
        return 26.8 + 1.3 * np.sin(2 * np.pi * (t - 12.0) / 24.0) + 0.035 * t

    @staticmethod
    def _indoor_purged(t):
        return 24.6 + 1.2 * np.sin(2 * np.pi * (t - 12.0) / 24.0)

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Night ventilation: discharging the thermal mass", "Nachtlüftung: den Speicher entladen"))
        din = reference_chip(_references.cite("din-4108-2"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        axes = Axes(
            x_range=[0, 48, 12], y_range=[18, 34, 4],
            x_length=5.2, y_length=2.9,
            axis_config={"color": P_WHITE, "stroke_width": 2.2, "include_tip": False},
            tips=False,
        )
        axes.shift(np.array([-6.15, -1.0, 0.0]) - axes.c2p(0, 18))

        x_ticks = VGroup(*[
            Text(s, font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(v, 18), DOWN, buff=0.14)
            for v, s in ((0, "0"), (12, "12"), (24, "24"), (36, "36"), (48, "48"))
        ])
        x_unit = math_label(r"t\;\text{in}\;\mathrm{h}", size=LABEL_FONT_SIZE, color=P_PRIMARY)
        x_unit.next_to(axes.c2p(48, 18), RIGHT, buff=0.18)
        y_ticks = VGroup(*[
            Text(s, font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(0, v), LEFT, buff=0.14)
            for v, s in ((22, "22"), (26, "26"), (30, "30"), (34, "34"))
        ])
        y_unit = math_label(r"\theta\;\text{in}\;\mathrm{°C}", size=LABEL_FONT_SIZE, color=P_PRIMARY)
        y_unit.next_to(axes.c2p(0, 34), UP, buff=0.16).shift(RIGHT * 0.1)

        def _zone(t0, t1, v0, v1, color, opacity):
            p0, p1 = axes.c2p(t0, v0), axes.c2p(t1, v1)
            return Rectangle(
                width=abs(p1[0] - p0[0]), height=abs(p1[1] - p0[1]),
                stroke_width=0, fill_color=color, fill_opacity=opacity,
            ).move_to((p0 + p1) / 2)

        comfort = _zone(0, 48, 22, 26, P_GREEN, 0.14)
        comfort_lbl = Text(tr("Comfort band", "Komfortband"), font_size=LABEL_FONT_SIZE, color=P_GREEN).move_to(axes.c2p(13.0, 22.62))
        nights = VGroup(*[_zone(t0, t1, 18, 34, P_BLUE, 0.16) for t0, t1 in ((0, 6), (20, 30), (44, 48))])
        night_lbl = Text(tr("Night", "Nacht"), font_size=LABEL_FONT_SIZE, color=P_BLUE).next_to(nights[1], UP, buff=0.12)
        warn = Text(tr("leaves the comfort band", "verlässt das Komfortband"), font_size=LABEL_FONT_SIZE, color=P_RED)
        warn.move_to(axes.c2p(26, 34) + UP * 0.25)

        outdoor = axes.plot(self._outdoor, x_range=[0, 48], color=P_YELLOW, stroke_width=3)
        sealed = axes.plot(self._indoor_sealed, x_range=[0, 48], color=P_RED, stroke_width=3)
        purged = axes.plot(self._indoor_purged, x_range=[0, 48], color=P_CYAN, stroke_width=3)

        def _name(text, color, curve):
            label = Text(text, font_size=LABEL_FONT_SIZE, color=color)
            return label.next_to(axes.c2p(48, curve(48.0)), RIGHT, buff=0.14)

        names = {"out": _name(tr("outdoor air", "Außenluft"), P_YELLOW, self._outdoor),
                 "without": _name(tr("without night purge", "ohne Nachtlüftung"), P_RED, self._indoor_sealed),
                 "with": _name(tr("with night purge", "mit Nachtlüftung"), P_CYAN, self._indoor_purged)}

        #region Room at the outline metre; its floor and ceiling slabs are the thermal mass
        room_c, room_w, room_h = np.array([4.30, 1.0, 0.0]), 4.7, 2.9
        metre = outline_metre(room_h)
        wall_t, floor_t, ceil_t = _manim_module.ROOM_WALL_M * metre, ROOM_FLOOR_M * metre, ROOM_CEILING_M * metre
        clear_h = _manim_module.ROOM_CLEAR_M[1] * metre
        floor_top = outline_floor_y(float(room_c[1]), room_h)
        ceiling_y = floor_top + clear_h
        win_h = 1.4 * metre
        win_y = floor_top + (0.9 + 0.7) * metre
        x_l, x_r = room_c[0] - room_w / 2, room_c[0] + room_w / 2
        icon_room = _room(room_c, room_w, room_h, real=True, window_side="both", window_y=win_y, window_h=win_h)
        slabs = VGroup(*[Rectangle(width=room_w, height=t, stroke_width=0, fill_color=P_RED, fill_opacity=0.0).move_to(np.array([room_c[0], y, 0.0]))
                         for t, y in ((ceil_t, ceiling_y + ceil_t / 2), (floor_t, floor_top - floor_t / 2))]).set_z_index(3)
        living = _icon_living(metre, float(floor_top), x_r - wall_t)
        wins = [_window(np.array([x_l + wall_t / 2, win_y, 0.0]), height=win_h, width=wall_t),
                _window(np.array([x_r - wall_t / 2, win_y, 0.0]), height=win_h, width=wall_t, inward=-1)]
        sashes = [w.window["sash"] for w in wins]
        mass_y = floor_top - floor_t - 0.38
        mass_lbl = Text(tr("Thermal mass (slabs)", "Speichermasse (Decken)"), font_size=LABEL_FONT_SIZE, color=P_WHITE)
        mass_lbl.move_to(np.array([room_c[0] - 0.45, mass_y, 0.0]))

        def _mass_reading(degrees: int, color: str):
            return Text(f"{degrees} °C", font_size=BODY_FONT_SIZE, color=color).move_to(np.array([float(mass_lbl.get_right()[0]) + 0.62, mass_y, 0.0]))

        mass_hot, mass_cool, mass_warm = _mass_reading(27, P_RED), _mass_reading(22, P_BLUE), _mass_reading(21, P_ORANGE)
        #endregion

        #region Sun, blind and moon in front of the left façade
        sky = np.array([1.02, 2.28, 0.0])
        sun = sun_glyph(sky).scale(0.42)
        blind = raffstore_glyph(x_l - 0.14 * metre, win_y + win_h / 2 + 0.16 * metre, win_y - win_h / 2 - 0.02, metre=metre)["group"]
        blind_x = float(blind.get_left()[0]) - 0.02
        shade_lbl = Text(tr("Shading", "Verschattung"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        shade_lbl.move_to(np.array([1.18, mass_y, 0.0]))
        shade_leader = Line(np.array([1.62, float(shade_lbl.get_top()[1]) + 0.05, 0.0]), np.array([float(blind.get_center()[0]), float(blind.get_bottom()[1]) - 0.05, 0.0]), color=P_ORANGE, stroke_width=1.6)
        heights = np.linspace(win_y - 0.42 * win_h, win_y + 0.42 * win_h, 6)

        def _ray(target_y: float, x_end: float, *, aim_x: float = blind_x, **style):
            start, aim = sky, np.array([aim_x, target_y, 0.0])
            unit = (aim - start) / np.linalg.norm(aim - start)
            begin = start + 0.42 * unit
            end = start + (x_end - start[0]) / unit[0] * unit
            if end[1] < floor_top:
                end = start + (floor_top - start[1]) / unit[1] * unit
            return Line(begin, end, color=P_YELLOW, **style)

        stopped = VGroup(*[_ray(y, blind_x, stroke_width=2.6) for y in heights])
        # Aimed at the inner wall face above the sill, so a transmitted ray passes the glass and never the wall below it.
        inner_x, sill = x_l + wall_t, win_y - win_h / 2
        rest = VGroup(*[_ray(sill + rise, blind_x + 2.6, aim_x=inner_x, stroke_width=1.4, stroke_opacity=0.45) for rise in (0.2, 0.55)])
        winter_rays = VGroup(*[_ray(sill + rise, blind_x + 2.6, aim_x=inner_x, stroke_width=2.6) for rise in (0.12, 0.3, 0.48, 0.66)])
        moon = VGroup(
            moon_glyph(sky).scale(0.85),
            *[Dot(sky + RIGHT * dx + UP * dy, radius=0.03, color=P_WHITE, fill_opacity=0.85) for dx, dy in ((0.52, 0.16), (-0.42, 0.22), (0.34, -0.40))],
        )
        #endregion

        def _plan(night: str, day: str):
            return VGroup(_badge(tr("Night", "Nacht"), night, P_BLUE), _badge(tr("Day", "Tag"), day, P_ORANGE)).arrange(RIGHT, buff=0.45)

        schedule = _plan(tr("open wide", "weit öffnen"), tr("close + shade", "schließen + verschatten")).move_to(np.array([0.55, -2.05, 0.0]))
        schedule_winter = _plan(tr("closed", "geschlossen"), tr("burst briefly", "kurz stoßlüften")).move_to(schedule)
        season_lbl = Text(tr("Summer", "Sommer"), font_size=BODY_FONT_SIZE, color=P_YELLOW).next_to(schedule, LEFT, buff=0.35)
        season_lbl_winter = Text("Winter", font_size=BODY_FONT_SIZE, color=P_CYAN).move_to(season_lbl)

        spots = [np.array([x_l + share * room_w, ceiling_y - 0.02, 0.0]) for share in (0.35, 0.5, 0.65)]

        def stored(rt, color=P_RED):
            return [ripples(spots, r_max=0.4, color=color, cycles=rt / 1.3, down=True)]

        sweep = VGroup(*[smooth_path([np.array([x, y + dy, 0.0]) for x, y in ((x_l - 0.75, win_y + 0.12), (x_l + 0.2, win_y + 0.12), (room_c[0], win_y + 0.18), (x_r - 0.2, win_y + 0.12), (6.95, win_y + 0.12))])
                         for dy in (0.0, 0.2)])

        def purge(rt):
            return [_streams([(sweep, P_BLUE, P_ORANGE)], rt, speed=0.5, waves=5)]

        def turn(fraction: float):
            """🪟 Both sashes to ``fraction``; the new sashes replace the shown ones."""
            moves = []
            for k, win in enumerate(wins):
                sashes[k], swap = _swap_sash(sashes[k], win.window, fraction=fraction)
                moves += swap
            return moves

        self.play(Create(axes), FadeIn(x_ticks), FadeIn(y_ticks), FadeIn(x_unit), FadeIn(y_unit), run_time=1.6)
        self.play(FadeIn(comfort), FadeIn(comfort_lbl), run_time=0.7)
        self.play(Create(outdoor), run_time=2.2)
        self.play(FadeIn(names["out"]), run_time=0.4)
        hold_for(self, self.NARRATION, "intro", used=0.3 + 1.6 + 0.7 + 2.2 + 0.4)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "shade"))
        self.play(FadeIn(icon_room), *[FadeIn(w) for w in wins], FadeIn(living), FadeIn(sun), run_time=1.1)
        self.wait(0.9)
        self.play(FadeIn(blind), FadeIn(shade_lbl), Create(shade_leader), run_time=0.8)
        self.play(LaggedStart(*[Create(ray) for ray in stopped], lag_ratio=0.12), run_time=1.2)
        self.add(slabs)
        self.wait(1.0)
        self.play(Create(rest), FadeIn(mass_lbl), slabs.animate.set_fill(P_ORANGE, opacity=0.18), run_time=1.0)
        hold_for(self, self.NARRATION, "shade")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "day"))
        self.play(slabs.animate.set_fill(P_RED, opacity=0.62), FadeIn(mass_hot), run_time=2.4)
        hold_for(self, self.NARRATION, "day", during=stored)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "without"), stored)
        self.play(*stored(2.2), run_time=2.2)
        self.play(Create(sealed), *stored(2.2), run_time=2.2)
        self.play(FadeIn(names["without"]), FadeIn(warn), *stored(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "without", during=stored)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "night"))
        self.play(FadeOut(warn), FadeOut(sun), FadeOut(stopped), FadeOut(rest), FadeOut(blind), FadeOut(shade_lbl), FadeOut(shade_leader), run_time=0.6)
        self.play(FadeIn(nights), FadeIn(night_lbl), FadeIn(moon), run_time=0.8)
        self.play(*stored(2.4), run_time=2.4)
        self.play(*turn(1.0), run_time=0.8)
        self.play(*purge(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "night", during=purge)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "result"), purge)
        self.play(
            slabs.animate.set_fill(P_BLUE, opacity=0.5),
            fade_through(stage.transition("ventilation.natural.night-ventilation.mass-cooled", source=mass_hot, target=mass_cool)),
            *purge(2.2),
            run_time=2.2,
        )
        self.play(Create(purged), *purge(1.8), run_time=1.8)
        end = 47.3
        gain = dim_arrow(
            axes.c2p(end, self._indoor_purged(end)),
            axes.c2p(end, self._indoor_sealed(end)),
            color=P_WHITE,
        )
        gain_lbl = Text("≈ 4 K", font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(VGroup(names["without"], names["with"])).align_to(names["with"], LEFT)
        self.play(FadeIn(names["with"]), GrowFromCenter(gain), *purge(0.8), run_time=0.8)
        self.play(FadeIn(gain_lbl), *purge(0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "result", during=purge)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "schedule"), purge)
        self.play(FadeIn(schedule[0]), FadeIn(season_lbl), *purge(1.0), run_time=1.0)
        self.play(*purge(4.2), run_time=4.2)
        self.play(*turn(0.0), FadeOut(moon), run_time=0.8)
        self.play(FadeIn(sun), FadeIn(blind), FadeIn(stopped), FadeIn(schedule[1]), run_time=1.0)
        self.remove(*schedule)
        self.add(schedule)
        hold_for(self, self.NARRATION, "schedule")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "winter"))
        diagram = _remember(VGroup(axes, x_ticks, x_unit, y_ticks, y_unit, comfort, comfort_lbl, nights, night_lbl, outdoor, sealed, purged, *names.values(), gain, gain_lbl))
        self.play(UpdateFromAlphaFunc(diagram, lambda m, a: _level(m, 1.0 - 0.8 * a)), FadeOut(sun), FadeOut(blind), FadeOut(stopped), run_time=0.7)
        self.play(
            fade_through(stage.transition("ventilation.natural.night-ventilation.schedule-winter", source=schedule, target=schedule_winter)),
            fade_through(stage.transition("ventilation.natural.night-ventilation.season-winter", source=season_lbl, target=season_lbl_winter)),
            slabs.animate.set_fill(P_ORANGE, opacity=0.55),
            fade_through(stage.transition("ventilation.natural.night-ventilation.mass-warm", source=mass_cool, target=mass_warm)),
            FadeIn(moon),
            run_time=1.4,
        )
        self.play(*stored(2.0, P_ORANGE), run_time=2.0)
        self.play(FadeOut(moon), FadeIn(sun), *stored(0.5, P_ORANGE), run_time=0.5)
        self.play(Create(winter_rays), *stored(0.6, P_ORANGE), run_time=0.6)
        self.play(*turn(1.0), run_time=0.7)
        self.play(*purge(1.8), run_time=1.8)
        self.play(*turn(0.0), run_time=0.7)
        hold_for(self, self.NARRATION, "winter", during=lambda rt: stored(rt, P_ORANGE))
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat6 – Where free ventilation runs out
class Beat6_GrenzenDerFreienLueftung(Scene):
    NARRATION = [
        ("intro",
         "All of this assumes usable outdoor air. Without it, free ventilation has no answer, neither in summer nor in winter.",
         "Das alles setzt brauchbare Außenluft voraus. Fehlt sie, hat die freie Lüftung keine Antwort, weder im Sommer noch im Winter."),
        ("hot",
         "On a hot, humid summer afternoon the supply air carries heat and moisture in instead of taking them out.",
         "An einem heißen, schwülen Sommernachmittag trägt die Zuluft Wärme und Feuchte herein, statt sie hinauszubringen."),
        ("cold",
         "In winter it is the other way round: air at 0 °C streams in through the same opening, and the room loses heat.",
         "Im Winter ist es umgekehrt: Dann strömt Luft mit 0 °C durch dieselbe Öffnung herein, und der Raum verliert Wärme."),
        ("filter",
         "If we open the window as well, we also lack a filter. Pollen, dust and street noise come in with the air.",
         "Öffnen wir zusätzlich das Fenster, fehlt uns außerdem ein Filter. Pollen, Staub und Straßenlärm kommen mit der Luft herein."),
        ("control",
         "The volume flow, too, is set by the weather, not by the design. It cannot be sized for a heating or cooling load.",
         "Auch den Volumenstrom bestimmt das Wetter, nicht der Entwurf. Auf eine Heiz- oder Kühllast lässt er sich nicht auslegen."),
        ("recovery",
         r"And finally the energy of the exhaust air escapes through the opening. Without recovery $\eta = 0$, and in winter the full $1500\,\mathrm{W}$ are lost.",
         r"Und schließlich entweicht die Energie der Abluft durch die Öffnung. Ohne Rückgewinnung ist $\eta = 0$, und im Winter gehen volle $1500\,\mathrm{W}$ verloren."),
        ("handover",
         "Mechanical ventilation with heat recovery closes these four gaps. It lays the basis for heating and cooling technology.",
         "Diese vier Lücken schließt die mechanische Lüftung mit Wärmerückgewinnung. Sie legt die Basis für Heizung und Kühltechnik."),
    ]
    TOPIC_ENDS = ("cold", "recovery")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("Limits of natural ventilation", "Grenzen der freien Lüftung"))
        din = reference_chip(_references.cite("din-en-16798-7"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        room_c, room_w, room_h = np.array([-3.05, 0.42, 0.0]), 4.9, 2.6
        metre = outline_metre(room_h)
        wall_t, roof_t = _manim_module.ROOM_WALL_M * metre, ROOM_CEILING_M * metre
        floor_top = outline_floor_y(float(room_c[1]), room_h)
        ceil_y = floor_top + _manim_module.ROOM_CLEAR_M[1] * metre
        wall_l, x_in = room_c[0] - room_w / 2, room_c[0] - room_w / 2 + wall_t
        at = lambda x_m, y_m: np.array([x_in + x_m * metre, floor_top + y_m * metre, 0.0])
        vent_lo, vent_hi = float(at(0, 0.4)[1]), float(at(0, 0.9)[1])
        inlet_y, vent_x = (vent_lo + vent_hi) / 2, float(at(2.0, 0)[0])
        shell = _room(room_c, room_w, room_h, real=True, window_side="left", window_y=inlet_y, window_h=vent_hi - vent_lo)
        room, floor = shell[0], shell[1]
        wash = Rectangle(
            width=room_w - 2 * wall_t, height=ceil_y - floor_top, stroke_width=0, fill_color=P_RED, fill_opacity=0.0,
        ).move_to(np.array([room_c[0], (ceil_y + floor_top) / 2, 0.0]))
        inlet = _wall_vent(wall_l, x_in, vent_lo, vent_hi)
        shaft = _roof_shaft(vent_x, ceil_y, roof_t, metre, stub_m=0.55)
        # The window above the vent stays shut until the narration opens it for pollen, dust and noise.
        sill_y, head_y = float(at(0, 1.2)[1]), float(at(0, 2.2)[1])
        win_y = (sill_y + head_y) / 2
        recess = Rectangle(width=x_in - wall_l, height=head_y - sill_y, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([(wall_l + x_in) / 2, win_y, 0.0])).set_z_index(5)
        window = _window(np.array([(wall_l + x_in) / 2, win_y, 0.0]), height=head_y - sill_y, width=x_in - wall_l).set_z_index(6)
        openings = VGroup(shaft["gap"], inlet, shaft["walls"], shaft["grille"], shaft["outlet"], recess, window)

        def _opening_tag(title, sub, color, side):
            head = Text(title, font_size=LABEL_FONT_SIZE, color=color)
            note = Text(sub, font_size=LABEL_FONT_SIZE - 4, color=color).set_opacity(0.8)
            return VGroup(head, note).arrange(DOWN, buff=0.07, aligned_edge=side)

        inlet_tag = _opening_tag(tr("Air intake", "Zuluft"), tr("wall vent", "Wandventil"), P_CYAN, RIGHT)
        inlet_tag.move_to(np.array([wall_l - 0.2 - inlet_tag.width / 2, vent_lo - 0.52, 0.0]))
        vent_tag = _opening_tag(tr("Exhaust air", "Abluft"), tr("shaft with grille", "Schacht mit Gitter"), P_ORANGE, LEFT)
        vent_tag.move_to(np.array([vent_x + shaft["half"] + 0.42 + vent_tag.width / 2, ceil_y + roof_t + 0.36, 0.0]))
        person = staffage_motion("shared-person-neutral", unit=metre, anchor=at(3.05, 0.0), mirror=True)
        sofa = furnish("ventilation-furnishing-sofa", metre, floor_top, right=room_c[0] + room_w / 2 - wall_t - 0.05)

        outdoor = _badge(tr("Summer afternoon", "Sommernachmittag"), tr("32 °C · humid", "32 °C · schwül"), P_RED)
        outdoor[0].stretch_to_fit_width(outdoor[0].width + 0.24)
        outdoor.move_to(np.array([-6.82 + outdoor.width / 2, 2.78, 0.0]))
        outdoor_cold = _badge("Winter", tr("0 °C · cold", "0 °C · kalt"), P_CYAN).move_to(outdoor)

        inflow = VGroup(*[smooth_path([np.array([wall_l - 0.95, inlet_y + dy, 0.0]), np.array([wall_l, inlet_y + dy, 0.0]), at(0.15, 0.65) + UP * dy,
                                       at(0.95 + 1.2 * dy, 0.75) + UP * dy, at(1.65, 1.45), at(2.0 - 1.2 * dy, 2.38)]) for dy in (-0.11, 0.0, 0.11)])
        outflow = VGroup(*[smooth_path([at(2.0 + dx, 2.38), np.array([vent_x + dx * metre, ceil_y + roof_t, 0.0]), np.array([vent_x + dx * metre, shaft["top_y"], 0.0]),
                                        np.array([vent_x + np.sign(dx) * (shaft["half"] + 0.32), shaft["top_y"] + 0.1, 0.0])]) for dx in (-0.12, 0.12)])

        through_window = VGroup(*[smooth_path([np.array([wall_l - 0.95, win_y + dy, 0.0]), np.array([wall_l, win_y + dy, 0.0]), at(0.6, 1.72) + UP * dy,
                                               at(1.25, 1.85) + UP * dy, at(1.8, 2.12) + UP * dy * 0.6, at(2.0 - 0.8 * dy, 2.38)]) for dy in (-0.1, 0.1)])

        # Dust drifts in through the open window: every grain starts outside and settles somewhere in the room.
        settled = ((1.05, 1.3), (0.3, 0.3), (1.0, 2.25), (1.3, 1.6), (1.35, 0.35), (0.7, 0.3), (2.35, 1.3), (2.45, 0.5), (2.5, 2.1), (3.5, 1.95), (3.9, 1.3), (4.4, 2.05), (4.75, 1.45), (4.2, 1.7), (1.9, 0.4), (2.1, 1.9))
        dust = ValueTracker(0.0)
        grime = VGroup(*[Dot(at(-0.9, 1.7), radius=0.042, color=P_WHITE, stroke_width=0).set_fill(P_WHITE, opacity=0.0) for _ in settled])

        def drift(dot, i):
            u = float(np.clip(dust.get_value() * (len(settled) + 6) / 6.0 - i / 6.0, 0.0, 1.0))
            dot.move_to((1.0 - smooth(u)) * at(-0.9, 1.7) + smooth(u) * at(*settled[i])).set_fill(P_WHITE, opacity=0.75 * min(1.0, 3.0 * u))

        for i, dot in enumerate(grime):
            dot.add_updater(lambda m, i=i: drift(m, i))
        grime_tag = Text(tr("Pollen · dust · noise", "Pollen · Staub · Lärm"), font_size=LABEL_FONT_SIZE, color=P_WHITE)
        grime_tag.move_to(np.array([wall_l + 0.1 + grime_tag.width / 2, float(room.get_bottom()[1]) - 0.24, 0.0]))

        def noise(rt):
            return [ripples([np.array([wall_l - 1.1, win_y, 0.0])], r_max=0.42, rings=3, facing=0.0, color=P_WHITE, cycles=rt / 0.9)]

        lost = Text(tr("unused", "ungenutzt"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        lost_eta = math_label(r"\eta = 0", size=BODY_FONT_SIZE, color=P_ORANGE)
        lost_tag = VGroup(lost, lost_eta).arrange(RIGHT, buff=0.2, aligned_edge=DOWN)
        lost_tag.move_to(np.array([float(vent_tag.get_left()[0]) + lost_tag.width / 2, float(vent_tag[1].get_center()[1]) - 0.02, 0.0]))

        gaps = VGroup(*[
            VGroup(cross_mark(), Text(t, font_size=BODY_FONT_SIZE, color=P_WHITE)).arrange(RIGHT, buff=0.22)
            for t in (
                tr("Outdoor air too hot, humid or cold", "Außenluft zu heiß, schwül oder kalt"),
                tr("no filtering", "keine Filterung"),
                tr("volume flow not controllable", "Volumenstrom nicht regelbar"),
                tr("no heat recovery (η = 0)", "keine Rückgewinnung (η = 0)"),
            )
        ]).arrange(DOWN, aligned_edge=LEFT, buff=0.34)
        gaps.move_to(np.array([4.15, 0.75, 0.0]))

        q_loss = V_NET * N_RATE * C_LUFT * D_THETA
        loss_read = math_label(
            rf"\text{{Winter:}}\;\dot{{Q}}_{{\mathrm{{V,sens}}}} \approx {label_number(round(q_loss, -2))}\,\mathrm{{W}}",
            size=LABEL_FONT_SIZE, color=P_CYAN,
        ).move_to(np.array([4.15, -0.85, 0.0]))

        handover = VGroup(
            chip(tr("→ mechanical ventilation · next chapter", "→ mechanische Lüftung · nächstes Kapitel"), P_PRIMARY, font_size=LABEL_FONT_SIZE),
            _hand_chip(tr("→ Heating:", "→ Heizung:"), r"\dot{Q}_{\mathrm{V}}", P_ORANGE),
            _hand_chip(tr("→ Cooling:", "→ Kühltechnik:"), r"\dot{Q}_{\mathrm{V,sens}} + \dot{Q}_{\mathrm{V,lat}}", P_CYAN),
        ).arrange(RIGHT, buff=0.3)
        handover.move_to(np.array([0.0, -1.95, 0.0]))

        vol = meter(tr("Volume flow", "Volumenstrom"), length=2.1, thickness=0.52, color=P_CYAN)
        vol["group"].move_to(np.array([0.47, 0.55, 0.0]))
        vol["label"].next_to(vol["track"], DOWN, buff=0.14)
        rate = ValueTracker(0.50)
        bind_meter(vol, rate)

        air = {"in": (P_CYAN,), "out": (P_CYAN,), "speed": 0.55, "humid": False, "noise": False, "window": False}

        def exchange(rt):
            moist = [flow_animation([([inflow[1]], P_BLUE)], waves=6, radius=0.045, cycles=air["speed"] * rt, streak=False)] if air["humid"] else []
            airing = [(through_window, *air["in"])] if air["window"] else []
            return [_streams([(inflow, *air["in"]), *airing, (outflow, *air["out"])], rt, speed=air["speed"], waves=4), *moist, *(noise(rt) if air["noise"] else [])]

        self.add(wash)
        self.play(Create(room), Create(floor), FadeIn(openings), FadeIn(inlet_tag), FadeIn(vent_tag), FadeIn(person), FadeIn(sofa), run_time=1.3)
        self.play(*exchange(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "intro", used=0.3 + 1.3 + 1.8, during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "hot"), exchange)
        air["in"], air["out"], air["humid"] = (P_RED, P_ORANGE), (P_ORANGE,), True
        self.play(FadeIn(outdoor), wash.animate.set_fill(P_RED, opacity=0.22), *exchange(1.1), run_time=1.1)
        self.play(*exchange(2.0), run_time=2.0)
        self.play(FadeIn(gaps[0], shift=RIGHT * 0.2), *exchange(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "hot", during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "cold"), exchange)
        air["in"], air["humid"] = (P_BLUE, P_ORANGE), False
        # Fade Sommernachmittag → Winter with the wash; keep air moving under the morph.
        self.play(
            fade_through(stage.transition("ventilation.natural.limits.outdoor-cold", source=outdoor, target=outdoor_cold)),
            wash.animate.set_fill(P_BLUE, opacity=0.16),
            *exchange(2.2),
            run_time=2.2,
        )
        self.play(*exchange(2.0), run_time=2.0)
        hold_for(self, self.NARRATION, "cold", during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "filter"), exchange)
        opened, swing = _swap_sash(window.window["sash"], window.window, fraction=0.85)
        self.play(*swing, *exchange(0.8), run_time=0.8)
        air["window"] = True
        self.add(grime)
        self.play(dust.animate(rate_func=linear).set_value(1.0), FadeIn(grime_tag), *exchange(3.2), run_time=3.2)
        air["noise"] = True
        self.play(FadeIn(gaps[1], shift=RIGHT * 0.2), *exchange(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "filter", during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "control"), exchange)
        air["noise"] = False
        for part in grime:
            part.clear_updaters()
        self.play(FadeOut(grime), FadeOut(grime_tag), FadeIn(vol["group"]), *exchange(0.7), run_time=0.7)
        for level in (0.85, 0.2, 0.95, 0.38):
            air["speed"] = 0.15 + 0.85 * level
            self.play(rate.animate.set_value(level), *exchange(1.0), run_time=1.0)
        self.play(FadeIn(gaps[2], shift=RIGHT * 0.2), *exchange(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "control", during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "recovery"), exchange)
        out_ring = SurroundingRectangle(VGroup(shaft["walls"], shaft["outlet"]), color=P_ORANGE, buff=0.1, stroke_width=3, corner_radius=0)
        self.play(FadeOut(vol["group"]), FadeOut(vent_tag[1]), Create(out_ring), *exchange(0.8), run_time=0.8)
        self.play(FadeIn(lost_tag), *exchange(0.8), run_time=0.8)
        self.play(*exchange(3.6), run_time=3.6)
        self.play(FadeIn(gaps[3], shift=RIGHT * 0.2), FadeIn(loss_read, shift=UP * 0.1), *exchange(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "recovery", during=exchange)

        caption = carry_caption(self, caption, subtitle_text(self.NARRATION, "handover"), exchange)
        self.play(Indicate(gaps, color=P_RED, scale_factor=1.04), *exchange(1.0), run_time=1.0)
        self.play(LaggedStart(*[FadeIn(h, shift=UP * 0.14) for h in handover], lag_ratio=0.25),
                  *exchange(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "handover", during=exchange)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
