

import importlib
import sys
import textwrap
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
SINGLE_METRE, ROW_METRE, GRID_METRE, LAPTOP_GRID_METRE, RACK_GRID_METRE = 0.95, 0.8, 0.26, 2.3, 0.5
P_PRIMARY = _manim_module.P_PRIMARY
window_frame = _manim_module.window_frame
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
watt_anchor = _manim_module.watt_anchor
highlight_param = _manim_module.highlight_param
house_section = _manim_module.house_section
furnish_house = _manim_module.furnish_house
HOUSE_OCCUPANTS_SUMMER = _manim_module.HOUSE_OCCUPANTS_SUMMER
real_room_section = _manim_module.real_room_section
ROOM_FLOOR_M = _manim_module.ROOM_FLOOR_M
ROOM_WALL_M = _manim_module.ROOM_WALL_M
WALL_LAYERS = _manim_module.WALL_LAYERS
thermometer_glyph = _manim_module.thermometer_glyph
sun_glyph = _manim_module.sun_glyph
chip = _manim_module.chip
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
room_metre = _manim_module.room_metre
droplets = _manim_module.droplets
ripples = _manim_module.ripples
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
pulse_flashes = _manim_module.pulse_flashes
dim_arrow = _manim_module.dim_arrow
section_material = _manim_module.section_material
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
SAFE_BOTTOM = _manim_module.SAFE_BOTTOM
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
unit_text = _manim_module.unit_text
load_vo_timing = _manim_module.load_vo_timing

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Interne Wärmegewinne"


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


#region Numbers
OFFICE_WORKPLACES, PERSON_W, DEVICE_W, DEVICE_USAGE, LUMINAIRE_W = 10, 120.0, 60.0, 0.7, 40.0
Q_PEOPLE = OFFICE_WORKPLACES * PERSON_W
Q_DEVICES = OFFICE_WORKPLACES * DEVICE_W * DEVICE_USAGE
Q_LIGHTS = OFFICE_WORKPLACES * LUMINAIRE_W
Q_INT = Q_PEOPLE + Q_DEVICES + Q_LIGHTS
SENS_W, LAT_W = 80.0, 40.0
DEVICES_W = {"notebook": 60.0, "pc": 100.0, "rack": 300.0}
F_N, F_G = DEVICE_USAGE, 0.5
LIGHT_SHARE, DEVICE_SHARE = 0.30, 0.40
USAGE_ROOMS = (("office", 7), ("server", 10), ("meeting", 3))
#endregion


#region Shared helpers
_CAST = "cooling-internal-gains-"
_SHARED = {"lamp": "shared-lamp-summer", "workstation": "shared-desk-summer", "seated-worker": "cooling-internal-gains-seated-worker", "standing": "cooling-internal-gains-standing"}
_CHAIR_DX_M = -0.55
OFFICE_H = 3.0
OFFICE_METRE = room_metre(OFFICE_H)
OFFICE_W_M = 5.5
OFFICE_C = np.array([-2.7, 0.55, 0.0])
OFFICE_FLOOR_Y = float(OFFICE_C[1] - OFFICE_H / 2)
STACK_X, STACK_W = 3.1, 0.8
_ACTIVITY_UNIT = 0.95

_HEAT_M = {
    "seated-worker": {"chest": (0.15, 0.95), "head": (0.12, 1.3), "head_top": (0.1, 1.43), "mouth": (0.22, 1.27), "laptop": (0.8, 0.8)},
    "sleeper": {"chest": (1.1, 0.5)},
    "walker": {"chest": (0.3, 1.3)},
    "jogger": {"chest": (1.3, 1.3)},
    "standing": {"chest": (0.0, 1.25), "head": (0.0, 1.62)},
    "desk": {"heat": (0.15, 0.95), "plug": (0.37, 0.62)},
    "laptop": {"heat": (-0.03, 0.12)},
    "server-rack": {"heat": (0.0, 1.1)},
    "lamp": {"bulb": (0.0, 0.12)},
}

_ACTIVITY_CAST = {"sleep": "sleeper", "sit": "seated-worker", "walk": "walker", "sprint": "jogger"}
_ACTIVITY_CENTER_M = {"sleeper": 1.1, "seated-worker": 0.45, "walker": 0.3, "jogger": 1.3}


def _cycles(run_time: float, period: float = 1.3) -> int:
    """🔁 Whole loops for a looping animation, so particles continue seamlessly into the next play."""
    return max(1, round(run_time / period))


def _figure(name, *, unit, at, moving=True, **kw):
    """🧍 One cast of this clip at a world anchor, animated through the staffage clip loop or held as one frame."""
    build = staffage_motion if moving else staffage
    return build(_SHARED.get(name, _CAST + name), unit=unit, anchor=np.array([at[0], at[1], 0.0]), **kw)


def _spot(name, point, *, unit, at, mirror=False):
    """🌡️ A heat-relevant point of a cast, in metres from its anchor, mapped into the scene."""
    dx, dy = _HEAT_M[name][point]
    return np.array([at[0] + (-dx if mirror else dx) * unit, at[1] + dy * unit, 0.0])


def _worker(x, y_f, unit, *, mirror=False, moving=True):
    """🪑 Seated office worker with desk, chair and laptop on the room scale, feet on the slab, with the heat points of the body and the desk end the supply cable climbs."""
    at = (x, y_f)
    group = _figure("seated-worker", unit=unit, at=at, moving=moving, mirror=mirror)
    spots = {key: _spot("seated-worker", key, unit=unit, at=at, mirror=mirror) for key in _HEAT_M["seated-worker"]}
    edge = group.get_left()[0] if mirror else group.get_right()[0]
    return {"group": group, **spots, "desk_end": np.array([float(edge), y_f, 0.0])}


def _station(x, y_f, unit):
    """🖥️ Workstation — end-on desk (front viewpoint, monitor facing the chair) and a side-elevation swivel chair on the room floor, plus the desk heat point and the plug of its supply."""
    at = (x, y_f)
    desk = _figure("desk", unit=unit, at=at, moving=False)
    chair = _figure("office-chair", unit=unit, at=(x + _CHAIR_DX_M * unit, y_f), moving=False)
    return {"group": VGroup(chair, desk), "heat": _spot("desk", "heat", unit=unit, at=at), "plug": _spot("desk", "plug", unit=unit, at=at)}


def _standing(x, y_f, unit, *, mirror=False):
    """🧍 Standing colleague, facing left when mirrored, with the chest as heat point."""
    group = _figure("standing", unit=unit, at=(x, y_f), mirror=mirror)
    return {"group": group, "chest": _spot("standing", "chest", unit=unit, at=(x, y_f)), "head": _spot("standing", "head", unit=unit, at=(x, y_f))}


def _pendant(x, y_ceiling, unit, state="lamp"):
    """💡 A pendant lamp hanging from the ceiling slab, lit or dimmed, and the point of its bulb."""
    lamp = _figure(state, unit=unit, at=(x, y_ceiling), moving=False)
    lamp.shift(UP * (y_ceiling - lamp.get_top()[1]))
    return lamp, np.array([float(lamp.get_center()[0]), float(lamp.get_bottom()[1]) + 0.15 * lamp.height, 0.0])


def _shelf(right, y_f, unit):
    """📚 Bookshelf with its drawn right edge on ``right``."""
    probe = _figure("bookshelf", unit=unit, at=(0.0, y_f), moving=False)
    return _figure("bookshelf", unit=unit, at=(right - float(probe.get_right()[0]), y_f), moving=False)


def _light_rays(bulb, floor_y: float, dxs, *, color=P_YELLOW):
    """💡 Straight light rays from a bulb down to the lit floor."""
    bulb = np.array(bulb, dtype=float)
    return VGroup(*[Line(bulb, np.array([bulb[0] + dx, floor_y, 0.0]), color=color, stroke_width=1.8, stroke_opacity=0.6) for dx in dxs])


def _ray_paths(rays):
    """🛤️ Corner lists of each ray for ``pulse_flashes``."""
    return [[r.get_start(), r.get_end()] for r in rays]


def _tag(text: str, color, at, anchors, dots=()):
    """🏷️ Label with a thin leader and an anchor dot per source it names, in the source colour, plus bare dots on further sources of the same kind; each leader leaves the label where it faces its source."""
    label = Text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([*at, 0.0][:3], dtype=float))
    half = np.array([label.width, label.height, 0.0]) / 2 + 0.07
    starts = [label.get_center() + np.clip(np.array(a, dtype=float) - label.get_center(), -half, half) for a in anchors]
    leaders = VGroup(*[Line(s, np.array(a, dtype=float), color=color, stroke_width=1.4, stroke_opacity=0.65) for s, a in zip(starts, anchors)])
    marks = VGroup(*[Dot(np.array(a, dtype=float), radius=0.035, color=color) for a in (*anchors, *dots)])
    return VGroup(label, leaders, marks)


def _q_dot(sub: str) -> str:
    """🔣 LaTeX source of an internal-gain load Q̇_i with an upright index (p, e, l; ``int`` is the sum Q̇_i)."""
    return r"\dot{Q}_{\mathrm{i}}" if sub == "int" else rf"\dot{{Q}}_{{\mathrm{{i,{sub}}}}}"


def _office(center=OFFICE_C):
    """🏢 The 5.5 m wide summer office in section: window wall, real wall and slab thicknesses, and the metre every piece shares.

    @see ../../../🏗️authoring/🎨️visuals/🐍️.py — ``real_room_section``
    """
    room = real_room_section(center, w=OFFICE_W_M * OFFICE_METRE, h=OFFICE_H)
    return {"room": room, "y_f": room["y_f"], "y_c": room["y_c"], "metre": OFFICE_METRE,
            "at": lambda metres: room["x_l"] + metres * OFFICE_METRE}


def _shell(office):
    """🧱 Room parts that fade in and out as one — cut material, layer lines and glazing."""
    room = office["room"]
    return [room["shell"], room["construction"], room["glass"]]


def _office_people(x_l: float, y_f: float, y_c: float, metre: float, *, moving: bool):
    """🏢 The Beat 1 office: a mirrored worker at the window desk, a pendant lamp, a worker at the second desk, a standing colleague facing them and the shelf on the right wall — all in metres from the left wall's inner face."""
    at = lambda m: x_l + m * metre
    window = _worker(at(1.55), y_f, metre, mirror=True, moving=moving)
    lamp, bulb = _pendant(at(2.15), y_c, metre)
    seated = _worker(at(2.8), y_f, metre, moving=moving)
    stander = _standing(at(4.4), y_f, metre, mirror=True)
    shelf = _shelf(at(OFFICE_W_M - 0.0), y_f, metre)
    warm = [window["chest"], window["laptop"], seated["chest"], seated["laptop"], stander["chest"]]
    return {"group": VGroup(window["group"], seated["group"], stander["group"], shelf, lamp), "warm": warm, "bulb": bulb,
            "people": [window, seated, stander], "lamp": lamp}


def _balance(parts, *, x: float, unit: float, width: float = STACK_W, base: float = OFFICE_FLOOR_Y):
    """📊 Stacked bar of ``(colour, tracker, opacity)`` segments growing from the office floor line, with a live watt value beside each segment."""
    def height(tracker):
        return max(0.002, tracker.get_value() * unit)

    def low(i):
        return sum(t.get_value() for _c, t, _o in parts[:i]) * unit

    def label_y(i):
        mid = base + low(i) + height(parts[i][1]) / 2
        return mid if i == 0 else max(mid, label_y(i - 1) + 0.3)

    bars, values = VGroup(), VGroup()
    for i, (color, tracker, opacity) in enumerate(parts):
        bar = Rectangle(width=width, height=0.002, color=color, stroke_width=1.2, fill_color=color, fill_opacity=opacity)
        bar.add_updater(lambda m, i=i, t=tracker: m.stretch_to_fit_height(height(t)).move_to(np.array([x, base + low(i) + height(t) / 2, 0.0])))
        bars.add(bar)
        values.add(math_readout(lambda t=tracker: rf"{label_number(t.get_value())}\,\mathrm{{W}}",
                                lambda b=bar, i=i: np.array([b.get_right()[0] + 0.16, label_y(i) - 0.06, 0.0]), size=LABEL_FONT_SIZE, color=color))
    axis = Line(np.array([x - width / 2 - 0.12, base, 0.0]), np.array([x + width / 2 + 0.12, base, 0.0]), color=P_WHITE, stroke_width=2.4, stroke_opacity=0.7)
    return {"bars": bars, "values": values, "axis": axis}


def _bar_total(trackers, *, x: float, unit: float, label: str, color, base: float = OFFICE_FLOOR_Y, edge: str = "center"):
    """∑ Live total above a stack — ``label`` is the typeset symbol."""
    def total():
        return sum(t.get_value() for t in trackers)

    return math_readout(lambda: rf"{label} = {label_number(total())}\,\mathrm{{W}}",
                        lambda: np.array([x, base + total() * unit + 0.28, 0.0]), size=BODY_FONT_SIZE, color=color, edge=edge)
#endregion


#region Beat 1 — Office room / enclosed envelope
B1_METRE = 0.42
B1_GROUND_Y = -1.72
B1_HOUSE_X, B1_BLOCK_X = -3.3, 2.0
B1_STOREYS = 3
B1_SUN = np.array([5.6, 1.85, 0.0])
B1_DROP = 0.4


def _sun(pos):
    """☀️ Solar disc with a corona of twelve ray ticks."""
    disc = sun_glyph(pos).scale(0.62)
    ticks = VGroup(*[Line(pos + 0.5 * np.array([np.cos(a), np.sin(a), 0.0]), pos + 0.66 * np.array([np.cos(a), np.sin(a), 0.0]), color=P_YELLOW, stroke_width=2.6, stroke_opacity=0.8)
                     for a in np.linspace(0, TAU, 12, endpoint=False)])
    return VGroup(ticks, disc)


def _ground(y: float, *, x0: float = -7.4, x1: float = 7.4):
    """🟫 Summer ground strip: a warm band under a ground line."""
    band = Rectangle(width=x1 - x0, height=0.16, stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.16).move_to(np.array([(x0 + x1) / 2, y - 0.08, 0.0]))
    line = Line(np.array([x0, y, 0.0]), np.array([x1, y, 0.0]), color=P_ORANGE, stroke_width=2.2, stroke_opacity=0.6)
    return VGroup(band, line)


def _block(center_x: float, ground_y: float, metre: float):
    """🏢 Office block bay in section: three storeys of the office room at ``metre`` on one ground, window ribbon on both facades, flat roof slab, people on every floor."""
    w, h = OFFICE_W_M * metre, 2.5 * metre
    slab = ROOM_FLOOR_M * metre
    y_f, rooms, pieces = ground_y + slab, [], []
    for k in range(B1_STOREYS):
        room = real_room_section(np.array([center_x, y_f + h / 2, 0.0]), w=w, h=h, window_side="left")
        if k < B1_STOREYS - 1:
            room["construction"].remove(room["construction"][1])
        pieces.append(_office_people(room["x_l"], room["y_f"], room["y_c"], metre, moving=False)["group"])
        rooms.append(room)
        y_f += h + room["slab"]
    return {"rooms": rooms, "people": pieces, "top": y_f - rooms[-1]["slab"] + rooms[-1]["ceiling_t"]}


_LAYER_NAME = {"plaster": ("Plaster", "Innenputz"), "masonry": ("Masonry", "Mauerwerk"), "insulation": ("Insulation", "Dämmung"), "render": ("Render", "Außenputz")}


def _layer_callouts(room, color, *, x_label: float, top: float, pitch: float = 0.5):
    """🧱 The build-up of the right wall named layer by layer: a label with its thickness in centimetres on a horizontal leader that ends inside its layer, from the inner face outward."""
    x0, thick, shown, out = room["x_r"], room["wall"], 0.0, VGroup()
    for i, (kind, share) in enumerate(WALL_LAYERS):
        mid = x0 + (shown + share / 2) * thick
        shown += share
        y = top - i * pitch
        name = tr(*_LAYER_NAME[kind])
        cm = share * ROOM_WALL_M * 100
        label = Text(f"{name} {label_number(cm, 1 if cm < 5 else 0)} cm", font_size=LABEL_FONT_SIZE - 2, color=color)
        label.move_to(np.array([x_label + label.width / 2, y, 0.0]))
        out.add(VGroup(label, Line(label.get_left() + LEFT * 0.06, np.array([mid, y, 0.0]), color=color, stroke_width=1.3, stroke_opacity=0.7), Dot(np.array([mid, y, 0.0]), radius=0.03, color=color)))
    return out


def _facade_walk(ground_y: float, metre: float):
    """🧍 A still passer-by in the summer heat at the metre of the street."""
    return staffage("shared-person-fanning", unit=metre, anchor=np.array([-0.05, ground_y, 0.0]))


class Beat1_OfficeRoom(Scene):
    NARRATION = [
        ("intro",
         "Buildings split into residential and non-residential — offices, commercial buildings, schools and similar.",
         "Gebäude teilen sich in Wohn- und Nichtwohnbauten — Büros, Gewerbe, Schulen und vergleichbare Nutzungen."),
        ("facade",
         "Here we start from a non-residential facade and zoom into the insulated office envelope.",
         "Hier starten wir bei einer Nichtwohn-Fassade und zoomen in die gedämmte Bürohülle."),
        ("interior",
         "Inside, people and equipment already produce heat — before the sun touches the facade.",
         "Drinnen erzeugen Personen und Geräte schon Wärme — bevor die Sonne die Fassade trifft."),
        ("outro",
         "In non-residential rooms such as offices and lecture halls, that internal heat is often the primary cooling load.",
         "In Nichtwohnräumen wie Büros und Hörsälen ist diese interne Wärme oft die dominante Kühllast."),
    ]

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Residential and non-residential buildings", "Wohn- und Nichtwohnbauten"))
        din = _din_ref(_references.cite(("vdi-2078", "innere")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        scale = B1_METRE / room_metre(house_section(ORIGIN)["storey_height"])
        floor_to_centre = house_section(ORIGIN, scale)["center"][1] - float(house_section(ORIGIN, scale)["floor"].get_bottom()[1])
        house = house_section(np.array([B1_HOUSE_X, B1_GROUND_Y + floor_to_centre, 0.0]), scale)
        furnishing = furnish_house(house, occupants=HOUSE_OCCUPANTS_SUMMER, rate=1.0)
        block = _block(B1_BLOCK_X, B1_GROUND_Y, B1_METRE)
        ground, sun = _ground(B1_GROUND_Y), _sun(B1_SUN)
        passer = _facade_walk(B1_GROUND_Y, B1_METRE)
        house_tag = Text(tr("Residential", "Wohnbau"), font_size=BODY_FONT_SIZE, color=P_CYAN).move_to(np.array([B1_HOUSE_X, house["roof_peak"][1] + 0.4, 0.0]))
        block_tag = Text(tr("Non-residential", "Nichtwohnbau"), font_size=BODY_FONT_SIZE, color=P_ORANGE).move_to(np.array([B1_BLOCK_X, block["top"] + 0.4, 0.0]))
        uses = _tag(tr("Offices · commerce · schools", "Büros · Gewerbe · Schulen"), P_ORANGE, (B1_BLOCK_X + 3.2, B1_GROUND_Y + 2.15),
                    [np.array([block["rooms"][1]["x_r"] + block["rooms"][1]["wall"], block["rooms"][1]["center"][1] + 0.3, 0.0])])
        storeys = VGroup(*[r["group"] for r in block["rooms"]])
        city = VGroup(house["group"], storeys, *block["people"], furnishing["group"])

        self.play(FadeIn(ground), FadeIn(sun, scale=0.8), FadeIn(house["group"]), FadeIn(storeys), FadeIn(passer), run_time=1.4)
        self.play(LaggedStart(FadeIn(furnishing["group"]), *[FadeIn(p) for p in block["people"]], lag_ratio=0.25),
                  FadeIn(house_tag), FadeIn(block_tag), FadeIn(uses), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.2)

        mid = block["rooms"][1]
        k = OFFICE_METRE / B1_METRE
        room = _office(OFFICE_C + DOWN * B1_DROP)
        R = room["room"]
        floor_y = R["y_f"]
        office = _office_people(R["x_l"], R["y_f"], R["y_c"], OFFICE_METRE, moving=True)
        insulation_box = SurroundingRectangle(R["shell"], buff=_theme_module.UI_SPACING, corner_radius=0, color=P_ORANGE, stroke_width=_theme_module.CHROME_BORDER)
        interior_label = Text(tr("Commercial work area", "Gewerblicher Arbeitsbereich"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        interior_label.move_to(np.array([R["x_r"] - 0.15 - interior_label.width / 2, R["y_c"] - 0.28, 0.0]))
        office_env_label = Text(tr("Office envelope", "Bürohülle"), font_size=SUBTITLE_FONT_SIZE, color=P_WHITE)
        office_env_label.next_to(insulation_box, UP, buff=0.1)
        layers = _layer_callouts(R, P_ORANGE, x_label=R["x_r"] + R["wall"] + 0.55, top=R["y_c"] - 0.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "facade"))
        others = VGroup(house["group"], furnishing["group"], ground, sun, passer, house_tag, block_tag, uses, block["rooms"][0]["group"], block["rooms"][2]["group"],
                        block["people"][0], block["people"][2])
        self.play(FadeOut(others), FadeOut(block["people"][1]), run_time=0.8)
        zoom = mid["group"]
        self.play(zoom.animate.scale(k, about_point=mid["center"]).shift(R["center"] - mid["center"]), run_time=1.6)
        self.play(LaggedStart(*[FadeIn(m) for m in layers], lag_ratio=0.25), run_time=1.2)
        hold_for(self, self.NARRATION, "facade", used=0.8 + 1.6 + 1.2 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "interior"))
        facade = mid["shell"]
        freeze_drawables(facade)
        freeze_drawables(R["shell"])
        self.play(stage.transition("cooling.internal-gains.room.facade-to-shell", source=facade, target=R["shell"]),
                  FadeOut(VGroup(mid["glass"], mid["construction"])), FadeIn(R["glass"]), FadeIn(R["construction"]), Create(insulation_box),
                  run_time=1.8)
        self.add(R["air"])
        self.play(LaggedStart(*[FadeIn(m) for m in office["group"]], lag_ratio=0.15), FadeIn(interior_label), FadeIn(office_env_label), run_time=1.6)
        hold_for(self, self.NARRATION, "interior", used=3.4 + 0.35)

        theta = ValueTracker(24.0)
        therm_x = 2.55
        therm = thermometer_glyph(np.array([therm_x, floor_y + 0.1, 0.0]), height=2.4, color=P_RED, level=(24.0 - 16.0) / 20.0)
        theta_live = math_readout(lambda: rf"\theta_{{\mathrm{{i}}}} = {label_number(theta.get_value())}\,\mathrm{{°C}}",
                                  np.array([therm_x, floor_y + 2.85, 0.0]), size=BODY_FONT_SIZE, color=P_RED, edge="center")
        note = Text(tr("without cooling", "ohne Kühlung"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([therm_x, floor_y - 0.42, 0.0]))
        win, seat, std = office["people"]
        top = R["y_c"] - 0.3
        tags = VGroup(
            _tag(tr("People", "Personen"), P_ORANGE, (std["head"][0] + 0.15, top), [std["head"] + UP * 0.1], dots=[win["head"] + UP * 0.1, seat["head"] + UP * 0.1]),
            _tag(tr("Devices", "Geräte"), P_CYAN, (win["laptop"][0] - 0.1, top), [win["laptop"] + UP * 0.12], dots=[seat["laptop"] + UP * 0.12]),
            _tag(tr("Light", "Licht"), P_YELLOW, (office["bulb"][0] + 0.55, office["bulb"][1] + 0.12), [office["bulb"] + RIGHT * 0.05]),
        )
        per_row = [(tr("Person", "Person"), PERSON_W, P_ORANGE), (tr("Device", "Gerät"), DEVICE_W, P_CYAN), (tr("Luminaire", "Leuchte"), LUMINAIRE_W, P_YELLOW)]
        card = VGroup()
        for i, (name, watts, color) in enumerate(per_row):
            y = floor_y + 2.45 - i * 0.62
            card.add(VGroup(Dot(np.array([4.45, y, 0.0]), radius=0.07, color=color),
                            Text(name, font_size=BODY_FONT_SIZE, color=color).move_to(np.array([4.65, y, 0.0]), aligned_edge=LEFT),
                            math_label(rf"{label_number(watts)}\,\mathrm{{W}}", np.array([6.55, y - 0.1, 0.0]), size=BODY_FONT_SIZE, color=color, edge="right")))
        card_head = Text(tr("per workplace", "je Arbeitsplatz"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([5.5, floor_y + 3.0, 0.0]))

        def internal_heat(rt):
            return [ripples(office["warm"], r_max=0.5, color=P_ORANGE, cycles=_cycles(rt)),
                    ripples([office["bulb"]], r_max=0.5, color=P_RED, down=True, cycles=_cycles(rt))]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        self.add(theta_live)
        self.play(R["air"].animate.set_fill(P_RED, opacity=0.1), FadeOut(interior_label), FadeOut(layers), FadeIn(therm["group"]), FadeIn(therm["column"]), FadeIn(note),
                  LaggedStart(*[FadeIn(t) for t in tags], lag_ratio=0.25), FadeIn(card_head), LaggedStart(*[FadeIn(r) for r in card], lag_ratio=0.3), *internal_heat(1.6), run_time=1.6)
        self.play(therm["level"].animate.set_value((29.0 - 16.0) / 20.0), theta.animate.set_value(29.0), R["air"].animate.set_fill(P_RED, opacity=0.16),
                  *internal_heat(3.0), run_time=3.0)
        hold_for(self, self.NARRATION, "outro", used=4.6, during=internal_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 2 — Human factor
B2_ROOM_PEOPLE = 3
B2_DROP = 0.35

def _hall(shift):
    """🏛️ Lecture hall in section — a stepped floor of cut material with the stalls the rows of people stand on."""
    steps = VGroup()
    for i, y in enumerate(np.linspace(-1.15, 0.95, 5)):
        steps.add(section_material(Rectangle(width=9.6, height=0.06)).move_to(np.array([0.0, y + shift - 0.03, 0.0])))
    return steps


class Beat2_HumanFactor(Scene):
    NARRATION = [
        ("intro",
         "A person at a desk is a heat source in the room.",
         "Eine Person am Schreibtisch ist eine Wärmequelle im Raum."),
        ("modes",
         "Heat leaves as radiation, convection, and respiration — both sensible and latent.",
         "Wärme geht als Strahlung, Konvektion und Atmung ab — fühlbar und latent."),
        ("anchor",
         r"A single seated adult emits about $120\,\mathrm{W}$, sensible and latent heat together.",
         r"Eine sitzende Person gibt etwa $120\,\mathrm{W}$ ab, fühlbare und latente Wärme zusammen."),
        ("activities",
         "How much heat the body emits depends on activity — it rises from sleeping to desk work, walking and high-performance sport.",
         "Wie viel Wärme der Körper abgibt, hängt von der Aktivität ab — sie steigt vom Schlafen über Büroarbeit und Gehen bis zum Hochleistungssport."),
        ("activity_scale",
         r"On one watt scale: about $70\,\mathrm{W}$ asleep, $120\,\mathrm{W}$ at the desk, $300\,\mathrm{W}$ walking, up to $900\,\mathrm{W}$ in sport.",
         r"Auf einer Watt-Skala: rund $70\,\mathrm{W}$ im Schlaf, $120\,\mathrm{W}$ am Schreibtisch, $300\,\mathrm{W}$ beim Gehen, bis $900\,\mathrm{W}$ beim Sport."),
        ("formula",
         r"The heat flow $\Phi$ of the people, as a load on the room, is $\dot{Q}_{\mathrm{i,p}}=n\cdot\dot{q}_{\mathrm{p}}$: the number of people times the specific emission per person, in $\mathrm{W}$.",
         r"Der Wärmestrom $\Phi$ der Personen, als Last am Raum, ist $\dot{Q}_{\mathrm{i,p}}=n\cdot\dot{q}_{\mathrm{p}}$: Personenzahl mal spezifische Abgabe je Person, in $\mathrm{W}$."),
        ("n",
         r"$n$ is the number of occupants in the room.",
         r"$n$ ist die Anzahl der Personen im Raum."),
        ("qp",
         r"$\dot{q}_{\mathrm{p}}$ is roughly $120\,\mathrm{W}$ per person at desk work.",
         r"$\dot{q}_{\mathrm{p}}$ liegt bei etwa $120\,\mathrm{W}$ pro Person bei Büroarbeit."),
        ("scale",
         r"Fifty people times $120\,\mathrm{W}$ is $6000\,\mathrm{W}$, continuously.",
         r"Fünfzig Personen mal $120\,\mathrm{W}$ sind dauerhaft $6000\,\mathrm{W}$."),
    ]

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Human metabolic heat", "Menschliche Stoffwechselwärme"))
        din = _din_ref(_references.cite(("vdi-2078", "personen")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office(OFFICE_C + DOWN * B2_DROP)
        room, y_f, at = office["room"], office["y_f"], office["at"]
        seated = _worker(at(1.85), y_f, OFFICE_METRE)
        shelf = _shelf(at(OFFICE_W_M), y_f, OFFICE_METRE)
        office_setup = VGroup(seated["group"], shelf)
        self.add(room["air"])
        self.play(FadeIn(room["shell"]), FadeIn(room["construction"]), FadeIn(room["glass"]), FadeIn(office_setup), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6)

        chest, head, head_top, mouth = seated["chest"], seated["head"], seated["head_top"], seated["mouth"]
        plume = [smooth_path([head_top + UP * 0.08 + RIGHT * dx, head_top + UP * 0.45 + RIGHT * (0.12 + dx), head_top + UP * 0.85 + LEFT * (0.05 - dx),
                              np.array([head[0] + 0.1 + dx, room["y_c"] - 0.08, 0.0])]) for dx in (-0.08, 0.08)]
        breath_warm = [smooth_path([mouth + RIGHT * 0.06, mouth + RIGHT * 0.6 + UP * 0.12, mouth + RIGHT * 1.25 + UP * 0.32])]
        breath_wet = [smooth_path([mouth + RIGHT * 0.06 + DOWN * 0.04, mouth + RIGHT * 0.65 + DOWN * 0.1, mouth + RIGHT * 1.25 + DOWN * 0.18])]
        drops = droplets(breath_wet[0].get_end() + LEFT * 0.35 + DOWN * 0.04, n=5, spread=(0.25, 0.05), seed=5)
        tag_rad = _tag(tr("Radiation", "Strahlung"), P_ORANGE, (chest[0] - 1.35, chest[1] - 0.15), [chest + LEFT * 0.1])
        tag_conv = _tag(tr("Convection", "Konvektion"), P_ORANGE, (head[0] - 1.35, head_top[1] + 0.55), [head_top + UP * 0.35])
        tag_resp = _tag(tr("Respiration", "Atmung"), P_RED, (mouth[0] + 2.0, mouth[1] + 0.85), [mouth + RIGHT * 0.7 + UP * 0.1])
        lbl_sens = Text(tr("sensible", "fühlbar"), font_size=LABEL_FONT_SIZE, color=P_RED).next_to(breath_warm[0].get_end(), RIGHT, buff=0.12)
        lbl_lat = Text("latent", font_size=LABEL_FONT_SIZE, color=P_BLUE).next_to(breath_wet[0].get_end(), RIGHT, buff=0.12)

        def body_heat(rt):
            cyc = _cycles(rt, 1.4)
            return [ripples([chest], r_max=0.7, color=P_ORANGE, cycles=cyc),
                    flow_animation([(plume, P_ORANGE, P_RED)], waves=4, radius=0.055, cycles=cyc),
                    flow_animation([(breath_warm, P_RED, P_ORANGE)], waves=3, radius=0.05, cycles=cyc, streak=False),
                    flow_animation([(breath_wet, P_BLUE)], waves=3, radius=0.045, cycles=cyc, streak=False)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "modes"))
        self.play(ripples([chest], r_max=0.7, color=P_ORANGE, cycles=1.2), FadeIn(tag_rad), run_time=1.4)
        self.play(flow_animation([(plume, P_ORANGE, P_RED)], waves=4, radius=0.055, cycles=1.0), FadeIn(tag_conv), run_time=1.4)
        self.play(*body_heat(1.4)[2:], FadeIn(tag_resp), FadeIn(lbl_sens), FadeIn(lbl_lat), FadeIn(drops, lag_ratio=0.2), run_time=1.4)
        hold_for(self, self.NARRATION, "modes", during=body_heat)

        sens, lat = ValueTracker(0.0), ValueTracker(0.0)
        bar_x0, bar_y, bar_unit, bar_h = 2.55, -0.15, 3.6 / PERSON_W, 0.42
        sens_bar = Rectangle(width=bar_unit * SENS_W, height=bar_h, color=P_RED, stroke_width=1.2, fill_color=P_RED, fill_opacity=0.7)
        lat_bar = Rectangle(width=bar_unit * LAT_W, height=bar_h, color=P_BLUE, stroke_width=1.2, fill_color=P_BLUE, fill_opacity=0.7)
        sens_bar.add_updater(lambda m: m.stretch_to_fit_width(max(0.002, bar_unit * sens.get_value())).move_to(np.array([bar_x0 + bar_unit * sens.get_value() / 2, bar_y, 0.0])))
        lat_bar.add_updater(lambda m: m.stretch_to_fit_width(max(0.002, bar_unit * lat.get_value())).move_to(np.array([bar_x0 + bar_unit * (sens.get_value() + lat.get_value() / 2), bar_y, 0.0])))
        sens_live = math_readout(lambda: rf"{label_number(sens.get_value())}\,\mathrm{{W}}", np.array([bar_x0 + bar_unit * SENS_W / 2, bar_y - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_RED, edge="center")
        lat_live = math_readout(lambda: rf"{label_number(lat.get_value())}\,\mathrm{{W}}", np.array([bar_x0 + bar_unit * (SENS_W + LAT_W / 2), bar_y - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="center")
        sens_name = Text(tr("sensible", "fühlbar"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([bar_x0 + bar_unit * SENS_W / 2, bar_y + 0.4, 0.0]))
        lat_name = Text("latent", font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(np.array([bar_x0 + bar_unit * (SENS_W + LAT_W / 2), bar_y + 0.4, 0.0]))
        total_brace = dim_arrow(np.array([bar_x0, bar_y - 0.95, 0.0]), np.array([bar_x0 + bar_unit * PERSON_W, bar_y - 0.95, 0.0]), color=P_WHITE)
        total_live = math_readout(lambda: rf"\dot{{Q}} = {label_number(sens.get_value() + lat.get_value())}\,\mathrm{{W}}",
                                  np.array([bar_x0 + bar_unit * PERSON_W / 2, bar_y - 1.45, 0.0]), size=BODY_FONT_SIZE, color=P_ORANGE, edge="center")
        badge = watt_anchor(PERSON_W, compare="person", title=tr("Body heat", "Körperwärme"))
        badge.scale(0.8).move_to(np.array([bar_x0 + bar_unit * PERSON_W / 2, 1.5, 0.0]))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "anchor"))
        self.add(sens_bar, lat_bar, sens_live, lat_live, total_live)
        self.play(FadeIn(badge, shift=LEFT * 0.25), room["air"].animate.set_fill(P_RED, opacity=0.08), sens.animate.set_value(SENS_W), lat.animate.set_value(LAT_W),
                  FadeIn(sens_name), FadeIn(lat_name), Create(total_brace), *body_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "anchor", used=1.4, during=body_heat)

        desk_group = VGroup(room["group"], office_setup, tag_rad, tag_conv, tag_resp, lbl_sens, lbl_lat, drops, badge, sens_bar, lat_bar, sens_live, lat_live,
                            sens_name, lat_name, total_brace, total_live)
        self.play(FadeOut(desk_group), run_time=0.7)

        acts = [
            (tr("Sleeping", "Schlafen"), 70, "sleep", P_TEAL),
            (tr("Office work", "Büroarbeit"), 120, "sit", P_CYAN),
            (tr("Walking", "Gehen"), 300, "walk", P_YELLOW),
            (tr("Intense exercise", "Hochleistungssport"), 900, "sprint", P_RED),
        ]
        base_y = -0.75
        xs = [-4.9, -1.75, 1.55, 4.85]
        floor_line = Line(np.array([-6.6, base_y, 0.0]), np.array([6.6, base_y, 0.0]), color=P_WHITE, stroke_width=2.2, stroke_opacity=0.5)
        figures, trackers, readouts, names, heat_spots = [], [], [], [], []
        for (name, watts, pose, color), x in zip(acts, xs):
            kind = _ACTIVITY_CAST[pose]
            at_x = x - _ACTIVITY_CENTER_M.get(kind, 0.0) * _ACTIVITY_UNIT
            fig = _figure(kind, unit=_ACTIVITY_UNIT, at=(at_x, base_y))
            heat_spots.append((_spot(kind, "chest", unit=_ACTIVITY_UNIT, at=(at_x, base_y)), 0.3 + watts / 1100))
            head_y = base_y + (0.25 if pose == "sleep" else 1.25)
            trk = ValueTracker(0.0)
            read = math_readout(lambda trk=trk: rf"{label_number(trk.get_value())}\,\mathrm{{W}}",
                                np.array([x, head_y + 0.85 + watts / 1500, 0.0]), size=BODY_FONT_SIZE, color=color, edge="center")
            label = Text(name, font_size=LABEL_FONT_SIZE, color=color).move_to([x, base_y - 0.42, 0.0])
            figures.append(fig); trackers.append(trk); readouts.append(read); names.append(label)

        def activity_heat(rt, upto=4):
            cyc = _cycles(rt, 1.2)
            return [ripples([spot], r_max=r, color=P_ORANGE, cycles=cyc) for spot, r in heat_spots[:upto]]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "activities"))
        self.add(floor_line)
        for k, (fig, trk, read, label, (name, watts, pose, color)) in enumerate(zip(figures, trackers, readouts, names, acts)):
            self.add(read)
            self.play(FadeIn(fig), FadeIn(label), trk.animate.set_value(watts), *activity_heat(1.1, k + 1), run_time=1.1)
        hold_for(self, self.NARRATION, "activities", during=activity_heat)

        static_reads = VGroup(*[
            math_label(rf"{label_number(watts)}\,\mathrm{{W}}",
                       at=np.array([x, base_y + (0.25 if pose == "sleep" else 1.25) + 0.85 + watts / 1500, 0.0]),
                       size=BODY_FONT_SIZE, color=color, edge="center")
            for (name, watts, pose, color), x in zip(acts, xs)
        ])
        self.add(static_reads)
        for read in readouts:
            self.remove(read)

        scale_y = -0.85
        def w_to_x(w):
            return -5.2 + (w / 900.0) * 10.4
        scale_line = Line([w_to_x(0), scale_y, 0], [w_to_x(900), scale_y, 0], color=P_WHITE, stroke_width=2.5)
        ticks = VGroup()
        tick_labels = VGroup()
        for w in (0, 300, 600, 900):
            x = w_to_x(w)
            ticks.add(Line([x, scale_y - 0.09, 0], [x, scale_y + 0.09, 0], color=P_WHITE, stroke_width=2))
            tick_labels.add(math_label(label_number(w), at=np.array([x, scale_y - 0.42, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="center"))
        unit_label = math_label(r"\mathrm{W}", at=np.array([w_to_x(900) + 0.45, scale_y - 0.42, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="center")
        dots = VGroup(*[Dot([w_to_x(watts), scale_y, 0], radius=0.09, color=color) for (name, watts, pose, color) in acts])
        name_targets, read_targets = [], []
        for i, (name, watts, pose, color) in enumerate(acts):
            x = w_to_x(watts)
            if i == 0:
                read_targets.append(np.array([x, scale_y - 0.85, 0.0]))
                name_targets.append(np.array([x, scale_y - 1.18, 0.0]))
            else:
                read_targets.append(np.array([x, scale_y + 0.82, 0.0]))
                name_targets.append(np.array([x, scale_y + 0.46, 0.0]))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "activity_scale"))
        self.play(
            FadeOut(floor_line), Create(scale_line), Create(ticks), FadeIn(tick_labels), FadeIn(unit_label),
            stage.transition("cooling.internal-gains.activity.figures-to-dots", source=figures, target=dots),
            *[label.animate.move_to(t) for label, t in zip(names, name_targets)],
            *[read.animate.move_to(t) for read, t in zip(static_reads, read_targets)],
            run_time=2.2,
        )
        buero_ring = Circle(radius=0.17, color=P_ORANGE, stroke_width=3).move_to(dots[1].get_center())
        self.play(Create(buero_ring), run_time=0.5)
        hold_for(self, self.NARRATION, "activity_scale", used=2.7 + 0.35)

        scale_assembly = VGroup(scale_line, ticks, tick_labels, unit_label, dots, buero_ring, *names, *static_reads)
        self.play(scale_assembly.animate.scale(0.72).shift(UP * 2.05), run_time=0.8)

        row, box, items = math_panel([
            ("qp_tot", r"\dot{Q}_{\mathrm{i,p}}", P_ORANGE), (None, "=", P_WHITE),
            ("n", "n", P_CYAN), (None, r"\cdot", P_WHITE),
            ("qp", r"\dot{q}_{\mathrm{p}}", P_ORANGE), (None, r"\quad\dot{Q},\dot{q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.play(FadeIn(row), Create(box), run_time=1.2)
        hold_for(self, self.NARRATION, "formula", used=1.2 + 0.35)

        row_floor = Line(np.array([-1.6, -0.85, 0.0]), np.array([3.9, -0.85, 0.0]), color=P_WHITE, stroke_width=2.2, stroke_opacity=0.5)
        n_people = VGroup(*[_figure("standing", unit=ROW_METRE, at=(-0.6 + i * 1.7, -0.85)) for i in range(B2_ROOM_PEOPLE)])
        n_tr = ValueTracker(0.0)
        n_read = math_readout(lambda: rf"n = {label_number(n_tr.get_value())}", np.array([4.35, -0.3, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        qp_fly = None

        for key, color in (("n", P_CYAN), ("qp", P_ORANGE)):
            ring = highlight_param(items, key, color=color)
            if key == "n":
                self.add(n_read, row_floor)
                self.play(Create(ring), run_time=0.35)
                self.play(LaggedStart(*[FadeIn(p) for p in n_people], lag_ratio=0.25), n_tr.animate.set_value(len(n_people)), run_time=1.3)
                used_n = 0.35 + 1.3
            else:
                qp_fly = static_reads[1].copy()
                self.play(Create(ring), qp_fly.animate.next_to(box, UP, buff=0.14).set_x(items["qp"].get_center()[0]), run_time=0.6)
                used_n = 0.6
            caption = swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            hold_for(self, self.NARRATION, key, used=used_n + 0.35)
            fades = [FadeOut(ring)]
            if qp_fly is not None and key == "qp":
                fades.append(FadeOut(qp_fly))
            self.play(*fades, run_time=0.25)

        self.play(FadeOut(scale_assembly), FadeOut(row), FadeOut(box), FadeOut(n_people), FadeOut(n_read), FadeOut(row_floor), run_time=0.7)

        single = _figure("standing", unit=SINGLE_METRE, at=(0.0, -0.95), moving=False)
        single_label = Text(f"{tr('Single person', 'Einzelperson')} ({unit_text('120', 'W')})", font_size=BODY_FONT_SIZE, color=P_ORANGE)
        single_label.next_to(single, DOWN, buff=0.28)
        self.play(FadeIn(single), FadeIn(single_label), run_time=0.9)

        hall_shift = UP * 0.4
        hall_outline = Rectangle(width=9.6, height=3.0, stroke_color=semio_color("dark-5-7"), stroke_width=2, fill_color=P_DEEP_DARK, fill_opacity=0.85).move_to(UP * 0.15 + hall_shift)
        tier_y = np.linspace(-1.15, 0.95, 5) + hall_shift[1]
        tier_lines = _hall(hall_shift[1])
        grid_icons = VGroup()
        for y_pos in tier_y:
            for c in range(10):
                grid_icons.add(_figure("standing", unit=GRID_METRE, at=(-4.05 + c * 0.9, y_pos + 0.03), moving=False))

        n_hall = ValueTracker(0.0)
        n_hall_read = math_readout(lambda: rf"n = {label_number(n_hall.get_value())}", np.array([-6.2, 0.85, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="left")
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "scale"))
        hall_sum = math_label(rf"\dot{{Q}}_{{\mathrm{{i,p}}}} = {label_number(len(grid_icons))} \cdot 120\,\mathrm{{W}} = {label_number(len(grid_icons) * 120)}\,\mathrm{{W}}",
                              np.array([0.0, 2.45, 0.0]), size=BODY_FONT_SIZE, color=P_ORANGE)
        self.play(FadeOut(single_label), Create(hall_outline), Create(tier_lines), run_time=0.8)
        self.add(n_hall_read)
        self.play(
            stage.transition("cooling.internal-gains.hall.single-to-first-icon", source=single, target=grid_icons[0]),
            stage.transition("cooling.internal-gains.hall.first-icon-to-grid", source=[grid_icons[0]], target=list(grid_icons[1:])),
            n_hall.animate.set_value(len(grid_icons)),
            run_time=2.0,
        )
        hall_anchor = watt_anchor(6000, compare="toaster", title=tr("Total heat", "Gesamtwärme"), row=True)
        hall_anchor.next_to(hall_outline, DOWN, buff=0.3)
        clearance = (SAFE_BOTTOM + 0.15) - hall_anchor.get_bottom()[1]
        if clearance > 0:
            hall_anchor.shift(UP * clearance)
        hall_heat_at = [icon.get_center() + UP * 0.05 for icon in grid_icons]

        def hall_heat(rt):
            return [ripples(hall_heat_at, r_max=0.32, rings=2, color=P_ORANGE, cycles=_cycles(rt))]

        self.play(*hall_heat(2.4), hall_outline.animate.set_fill(P_RED, opacity=0.18), FadeIn(hall_anchor), FadeIn(hall_sum), run_time=2.4)
        hold_for(self, self.NARRATION, "scale", during=hall_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 3 — Devices and lighting
B3_PEOPLE_X = {"station": 1.25, "worker": 2.9, "rack": 4.75}


def _polyline(points):
    """📏 Straight cable run through ``points`` with sharp corners, so a riser stays on its leg instead of swinging round the corner."""
    return VMobject(color=P_CYAN).set_points_as_corners([np.array(p, dtype=float) for p in points])


def _cables(office, worker, rack, station):
    """🪢 Supply from the distribution box on the right wall down inside the screed, with a riser to the rack, the desk of the worker's laptop and the workstation — the floor above the screed stays free of cables.

    @see ../🧪️tests/🐍️.py — the keep-out contract
    """
    room, y_f = office["room"], office["y_f"]
    feed_y = y_f - 0.065
    wall_x = room["x_r"] - 0.06
    box_at = np.array([wall_x, y_f + 1.5 * OFFICE_METRE, 0.0])
    start = [box_at, np.array([wall_x, feed_y, 0.0])]
    rack_x = float(rack.get_center()[0])
    desk_x = float(worker["desk_end"][0]) + 0.07
    plug = station["plug"]
    laptop = worker["laptop"]
    to_rack = _polyline([*start, np.array([rack_x, feed_y, 0.0]), np.array([rack_x, y_f + 0.03, 0.0])])
    to_worker = _polyline([*start, np.array([desk_x, feed_y, 0.0]), np.array([desk_x, y_f + 0.82 * OFFICE_METRE, 0.0]),
                             np.array([laptop[0] + 0.25, y_f + 0.82 * OFFICE_METRE, 0.0]), laptop + DOWN * 0.04])
    to_station = _polyline([*start, np.array([plug[0] + 0.03, feed_y, 0.0]), np.array([plug[0] + 0.03, plug[1], 0.0])])
    return {"paths": [to_rack, to_worker, to_station], "box": box_at, "feed_y": feed_y, "wall_x": wall_x}


class Beat3_DevicesLighting(Scene):
    NARRATION = [
        ("intro",
         "Every laptop, server rack and light fixture converts electrical power straight into heat.",
         "Jedes Notebook, jedes Serverrack und jede Leuchte wandelt elektrische Leistung direkt in Wärme um."),
        ("devices",
         r"Loads of electrical devices follow $\dot{Q}_{\mathrm{i,e}}=\sum P_{\mathrm{el}}\cdot f_{\mathrm{N}}$: the electrical power times the usage factor, summed over all devices, in $\mathrm{W}$.",
         r"Lasten elektrischer Geräte: $\dot{Q}_{\mathrm{i,e}}=\sum P_{\mathrm{el}}\cdot f_{\mathrm{N}}$, elektrische Leistung mal Nutzungsfaktor, summiert über alle Geräte, in $\mathrm{W}$."),
        ("pel",
         r"$P_{\mathrm{el}}$ is the electrical power drawn by each device.",
         r"$P_{\mathrm{el}}$ ist die elektrische Leistung jedes Geräts."),
        ("fn",
         r"$f_{\mathrm{N}}$ accounts for the fact that not every device runs at once.",
         r"$f_{\mathrm{N}}$ berücksichtigt, dass nicht jedes Gerät gleichzeitig läuft."),
        ("fn_usage",
         r"The usage sets $f_{\mathrm{N}}$: in an office about seven of ten devices run, in a server room all of them, in a meeting room only three.",
         r"Die Nutzung bestimmt $f_{\mathrm{N}}$: im Büro laufen etwa sieben von zehn Geräten, im Serverraum alle, im Besprechungsraum nur drei."),
        ("lights",
         r"Ceiling lighting adds $\dot{Q}_{\mathrm{i,l}}=\sum P_{\mathrm{light}}\cdot f_{\mathrm{g}}$: installed power times the coincidence factor, in $\mathrm{W}$.",
         r"Deckenlicht: $\dot{Q}_{\mathrm{i,l}}=\sum P_{\mathrm{Licht}}\cdot f_{\mathrm{g}}$, installierte Leistung mal Gleichzeitigkeitsfaktor, in $\mathrm{W}$."),
        ("pl",
         r"$P_{\mathrm{light}}$ is the installed electrical power of the luminaires.",
         r"$P_{\mathrm{Licht}}$ ist die installierte elektrische Leistung der Leuchten."),
        ("fg",
         r"$f_{\mathrm{g}}$ is the coincidence factor — the share of luminaires that actually run at the same time.",
         r"$f_{\mathrm{g}}$ ist der Gleichzeitigkeitsfaktor — der Anteil der gleichzeitig betriebenen Leuchten."),
        ("outro",
         "Together, devices and lights bake the room from the inside out.",
         "Zusammen heizen Geräte und Licht den Raum von innen heraus auf."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Equipment, electrical device loads and lighting", "Geräte, Lasten elektrischer Geräte und Beleuchtung"))
        din = _din_ref(_references.cite(("vdi-2078", "geraete")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, y_f, at = office["room"], office["y_f"], office["at"]
        unit = OFFICE_METRE
        station = _station(at(B3_PEOPLE_X["station"]), y_f, unit)
        worker = _worker(at(B3_PEOPLE_X["worker"]), y_f, unit)
        rack = _figure("server-rack", unit=unit, at=(at(B3_PEOPLE_X["rack"]), y_f), moving=False)
        devices = VGroup(station["group"], worker["group"], rack)
        wiring = _cables(office, worker, rack, station)
        cable_lines = VGroup(*[p.copy().set_stroke(P_CYAN, width=1.8, opacity=0.5) for p in wiring["paths"]])
        distribution = Rectangle(width=0.2, height=0.3, color=P_CYAN, stroke_width=1.6, fill_color=P_CYAN, fill_opacity=0.35).move_to(wiring["box"] + RIGHT * 0.0)
        warm = {"notebook": worker["laptop"], "pc": station["heat"], "rack": _spot("server-rack", "heat", unit=unit, at=(at(B3_PEOPLE_X["rack"]), y_f))}
        body = [worker["chest"]]

        def device_heat(rt, shown=("notebook", "pc", "rack")):
            cyc = _cycles(rt)
            rs = [ripples([warm[k]], r_max=0.3 + 0.55 * np.sqrt(DEVICES_W[k] / DEVICES_W["rack"]), color=P_ORANGE, cycles=cyc) for k in shown]
            return [flow_animation([(wiring["paths"], P_CYAN, P_ORANGE)], waves=4, radius=0.045, cycles=cyc, streak=False), *rs]

        p_n, p_p, p_r = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        q_e = ValueTracker(0.0)
        unit_w = 2.6 / sum(DEVICES_W.values())
        bar_p = _balance([(P_CYAN, p_n, 0.45), (P_CYAN, p_p, 0.65), (P_CYAN, p_r, 0.85)], x=STACK_X, unit=unit_w)
        bar_q = _balance([(P_RED, q_e, 0.8)], x=STACK_X + 2.3, unit=unit_w)
        total_p = _bar_total([p_n, p_p, p_r], x=STACK_X, unit=unit_w, label=r"\sum P_{\mathrm{el}}", color=P_CYAN)
        head_p = math_label(r"P_{\mathrm{el}}", np.array([STACK_X, OFFICE_FLOOR_Y - 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN)
        head_q = math_label(r"\dot{Q}_{\mathrm{i,e}}", np.array([STACK_X + 2.3, OFFICE_FLOOR_Y - 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_RED)
        total_q = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{i,e}}}} = {label_number(q_e.get_value())}\,\mathrm{{W}}",
                               lambda: np.array([STACK_X + 2.3, OFFICE_FLOOR_Y + q_e.get_value() * unit_w + 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_RED, edge="center")
        tags = VGroup(
            _tag(tr("Notebook", "Notebook"), P_CYAN, (worker["laptop"][0] - 0.5, y_f + 2.72), [worker["laptop"] + UP * 0.12]),
            _tag(tr("Workstation PC", "Arbeitsplatz-PC"), P_CYAN, (station["heat"][0] - 0.2, y_f + 2.72), [station["heat"] + UP * 0.1]),
            _tag(tr("Server rack", "Serverrack"), P_CYAN, (at(B3_PEOPLE_X["rack"]), y_f + 2.72), [np.array([warm["rack"][0], y_f + 2.38, 0.0])]),
        )

        self.add(room["air"])
        self.play(FadeIn(room["shell"]), FadeIn(room["construction"]), FadeIn(room["glass"]), FadeIn(distribution), run_time=0.8)
        self.play(LaggedStart(FadeIn(station["group"]), FadeIn(worker["group"]), FadeIn(rack, shift=DOWN * 0.15), lag_ratio=0.35), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 0.8 + 1.4)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "devices"))
        self.add(bar_p["axis"], *bar_p["bars"], total_p)
        self.play(Create(cable_lines), FadeIn(tags, lag_ratio=0.3), FadeIn(head_p), run_time=0.8)
        for k, tracker in (("notebook", p_n), ("pc", p_p), ("rack", p_r)):
            idx = ("notebook", "pc", "rack").index(k)
            self.add(bar_p["values"][idx])
            self.play(*device_heat(1.0), tracker.animate.set_value(DEVICES_W[k]), Flash(warm[k], color=P_ORANGE, flash_radius=0.35, line_length=0.14), run_time=1.0)

        row_d, box_d, items_d = math_panel([
            ("qg", r"\dot{Q}_{\mathrm{i,e}}", P_CYAN), (None, "=", P_WHITE),
            (None, r"\sum", P_WHITE),
            ("pel", r"P_{\mathrm{el}}", P_CYAN), (None, r"\cdot", P_WHITE),
            ("fn", r"f_{\mathrm{N}}", P_YELLOW), (None, r"\quad\dot{Q},P\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])
        self.play(FadeIn(row_d), Create(box_d), room["air"].animate.set_fill(P_RED, opacity=0.08), *device_heat(1.1), run_time=1.1)
        hold_for(self, self.NARRATION, "devices", used=0.8 + 3.0 + 1.1, during=device_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "pel"))
        ring = highlight_param(items_d, "pel", color=P_CYAN)
        self.play(Create(ring), *[Indicate(bar_p["bars"][i], color=P_CYAN, scale_factor=1.06) for i in range(3)], *device_heat(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "pel", used=0.7, during=device_heat)
        self.play(FadeOut(ring), run_time=0.25)

        fn_tr = ValueTracker(1.0)
        fn_read = math_readout(lambda: rf"f_{{\mathrm{{N}}}} = {label_number(fn_tr.get_value(), 1)}",
                               np.array([STACK_X + 1.15, OFFICE_FLOOR_Y + 3.38, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW, edge="center")
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fn"))
        ring = highlight_param(items_d, "fn", color=P_YELLOW)
        self.add(bar_q["axis"], *bar_q["bars"], total_q, fn_read, bar_q["values"][0])
        q_e.set_value(sum(DEVICES_W.values()))
        self.play(Create(ring), FadeIn(head_q), run_time=0.45)
        self.play(q_e.animate.set_value(sum(DEVICES_W.values()) * F_N), fn_tr.animate.set_value(F_N), *device_heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "fn", used=0.45 + 1.6, during=device_heat)
        self.play(FadeOut(ring), run_time=0.25)

        usage_clear = [room["group"], devices, cable_lines, distribution, tags, bar_p["axis"], *bar_p["bars"], *bar_p["values"], total_p, head_p,
                       bar_q["axis"], *bar_q["bars"], *bar_q["values"], total_q, head_q, fn_read]
        fn_ring = highlight_param(items_d, "fn", color=P_YELLOW)
        usage_groups, usage_opened, usage_specs = VGroup(), [], []
        cards = ((tr("Office", "Büro"), 7, P_CYAN, -4.3), (tr("Server room", "Serverraum"), 10, P_ORANGE, 0.0), (tr("Meeting", "Besprechung"), 3, P_TEAL, 4.3))
        for (name, lit, color, cx), (key, _lit) in zip(cards, USAGE_ROOMS):
            label = Text(name, font_size=BODY_FONT_SIZE, color=color)
            depth = label.height + 2 * _theme_module.UI_SPACING
            frame = window_frame(3.9, 3.3, title_width=label.width + 2 * _theme_module.UI_SPACING, title_depth=depth, color=color).move_to([cx, 0.35, 0])
            label.move_to([frame.get_left()[0] + _theme_module.UI_SPACING + label.width / 2, frame.get_top()[1] - depth / 2, 0])
            slots = _usage_slots(key, cx)
            closed = VGroup(*[_figure("laptop-closed" if key != "server" else "server-rack", unit=u, at=p, moving=False) for p, u in slots])
            usage_groups.add(VGroup(frame, label, closed))
            usage_specs.append((key, slots, lit, color, cx, closed))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fn_usage"))
        self.play(*[FadeOut(m) for m in usage_clear], Create(fn_ring), FadeIn(usage_groups), run_time=0.9)
        usage_reads = []
        for key, slots, lit, color, cx, closed in usage_specs:
            trk = ValueTracker(0.0)
            read = math_readout(lambda trk=trk, lit=lit: rf"f_{{\mathrm{{N}}}} = {label_number(trk.get_value() / DEVICE_W / 10, 1)}\;\Rightarrow\;{label_number(trk.get_value())}\,\mathrm{{W}}",
                                np.array([cx, -0.92, 0.0]), size=LABEL_FONT_SIZE + 1, color=color, edge="center")
            opened = [_figure("laptop" if key != "server" else "server-rack", unit=u, at=p, moving=False) for p, u in slots[:lit]]
            usage_opened.extend(opened)
            usage_reads.append(read)
            self.add(read)
            self.play(LaggedStart(*[AnimationGroup(FadeOut(closed[i]), FadeIn(opened[i])) for i in range(lit)], lag_ratio=0.1),
                      trk.animate.set_value(lit * DEVICE_W),
                      ripples([np.array([slots[i][0][0], slots[i][0][1] + 0.2, 0.0]) for i in range(lit)], r_max=0.3, rings=2, color=P_ORANGE, cycles=1.0), run_time=1.1)
        hold_for(self, self.NARRATION, "fn_usage", used=0.9 + 3 * 1.1 + 0.35)

        self.play(FadeOut(usage_groups), *[FadeOut(o) for o in usage_opened], *[FadeOut(r) for r in usage_reads], FadeOut(fn_ring), FadeOut(row_d), FadeOut(box_d), run_time=0.7)

        lroom = _office()
        L = lroom["room"]
        lunit = OFFICE_METRE
        lat = lroom["at"]
        l_worker = _worker(lat(1.55), L["y_f"], lunit, moving=True)
        l_shelf = _shelf(lat(OFFICE_W_M), L["y_f"], lunit)
        lamps = [_pendant(lat(m), L["y_c"], lunit) for m in (1.9, 3.9)]
        dimmed_r = _pendant(lat(3.9), L["y_c"], room_metre(L["h"]), "lamp-dimmed")[0]
        bulbs = [b for _, b in lamps]
        fixture_l, fixture_r = lamps[0][0], lamps[1][0]
        fixtures = VGroup(fixture_l, fixture_r)
        patches = VGroup(*[Ellipse(width=2.2 * lunit, height=0.12, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.28).move_to(np.array([b[0], L["y_f"] + 0.06, 0.0])) for b in bulbs])
        l_stander = _standing(lat(3.1), L["y_f"], lunit, mirror=True)

        def light_rays(bulb):
            return VGroup(*[Line(bulb, np.array([bulb[0] + dx * lunit, L["y_f"] + 0.02, 0.0]), color=P_YELLOW, stroke_width=1.8, stroke_opacity=0.6) for dx in (-1.0, -0.35, 0.35, 1.0)])

        rays_l, rays_r = light_rays(bulbs[0]), light_rays(bulbs[1])
        lit = {"l": True, "r": True}
        lamp_l_w, lamp_r_w, q_l = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        lbar_unit = 2.6 / (2 * LUMINAIRE_W)
        bar_l = _balance([(P_YELLOW, lamp_l_w, 0.55), (P_YELLOW, lamp_r_w, 0.8)], x=STACK_X, unit=lbar_unit)
        bar_ql = _balance([(P_RED, q_l, 0.8)], x=STACK_X + 2.3, unit=lbar_unit)
        total_l = _bar_total([lamp_l_w, lamp_r_w], x=STACK_X, unit=lbar_unit, label=r"\sum P_{\mathrm{light}}", color=P_YELLOW)
        total_ql = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{i,l}}}} = {label_number(q_l.get_value())}\,\mathrm{{W}}",
                                lambda: np.array([STACK_X + 2.3, OFFICE_FLOOR_Y + q_l.get_value() * lbar_unit + 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_RED, edge="center")
        head_l = math_label(r"P_{\mathrm{light}}", np.array([STACK_X, OFFICE_FLOOR_Y - 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW)
        head_ql = math_label(r"\dot{Q}_{\mathrm{i,l}}", np.array([STACK_X + 2.3, OFFICE_FLOOR_Y - 0.28, 0.0]), size=BODY_FONT_SIZE, color=P_RED)
        fg_tr = ValueTracker(1.0)
        fg_read = math_readout(lambda: rf"f_{{\mathrm{{g}}}} = {label_number(fg_tr.get_value(), 1)}", np.array([STACK_X + 1.15, OFFICE_FLOOR_Y + 3.38, 0.0]),
                               size=BODY_FONT_SIZE, color=P_YELLOW, edge="center")

        def light_heat(rt):
            on = [b for b, k in zip(bulbs, ("l", "r")) if lit[k]]
            paths = [[b, r.get_end()] for b, r_set, k in zip(bulbs, (rays_l, rays_r), ("l", "r")) if lit[k] for r in r_set]
            return [ripples(on, r_max=0.8, color=P_RED, down=True, cycles=_cycles(rt)),
                    ripples([l_worker["chest"], l_worker["laptop"]], r_max=0.4, color=P_ORANGE, cycles=_cycles(rt)),
                    pulse_flashes(paths, P_YELLOW, repeats=max(1, int(rt / 1.6)), width=3.5)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lights"))
        self.add(L["air"])
        self.play(FadeIn(L["shell"]), FadeIn(L["construction"]), FadeIn(L["glass"]), FadeIn(l_worker["group"]), FadeIn(l_shelf), FadeIn(l_stander["group"]), FadeIn(fixtures), run_time=1.2)
        self.add(bar_l["axis"], *bar_l["bars"], total_l, bar_l["values"][0])
        self.play(LaggedStart(*[Create(r) for r in (*rays_l, *rays_r)], lag_ratio=0.08), FadeIn(patches), lamp_l_w.animate.set_value(LUMINAIRE_W), FadeIn(head_l), run_time=1.2)
        self.add(bar_l["values"][1])
        self.play(*light_heat(1.4), lamp_r_w.animate.set_value(LUMINAIRE_W), L["air"].animate.set_fill(P_RED, opacity=0.08), run_time=1.4)

        row_l, box_l, items_l = math_panel([
            ("ql", r"\dot{Q}_{\mathrm{i,l}}", P_YELLOW), (None, "=", P_WHITE),
            (None, r"\sum", P_WHITE),
            ("pl", tr(r"P_{\mathrm{light}}", r"P_{\mathrm{Licht}}"), P_CYAN), (None, r"\cdot", P_WHITE),
            ("fg", r"f_{\mathrm{g}}", P_YELLOW), (None, r"\quad\dot{Q},P\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])
        self.play(FadeIn(row_l), Create(box_l), *light_heat(1.1), run_time=1.1)
        hold_for(self, self.NARRATION, "lights", used=1.2 + 1.2 + 1.4 + 1.1, during=light_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "pl"))
        ring = highlight_param(items_l, "pl", color=P_CYAN)
        self.play(Create(ring), Indicate(bar_l["bars"][0], color=P_YELLOW, scale_factor=1.06), Indicate(bar_l["bars"][1], color=P_YELLOW, scale_factor=1.06), *light_heat(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "pl", used=0.7, during=light_heat)
        self.play(FadeOut(ring), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fg"))
        ring = highlight_param(items_l, "fg", color=P_YELLOW)
        self.add(bar_ql["axis"], *bar_ql["bars"], total_ql, fg_read, bar_ql["values"][0])
        q_l.set_value(2 * LUMINAIRE_W)
        self.play(Create(ring), FadeIn(head_ql), run_time=0.45)
        lit["r"] = False
        self.play(FadeOut(fixture_r), FadeIn(dimmed_r), rays_r.animate.set_stroke(opacity=0.0), patches[1].animate.set_fill(P_YELLOW, opacity=0.0),
                  fg_tr.animate.set_value(F_G), q_l.animate.set_value(2 * LUMINAIRE_W * F_G), lamp_r_w.animate.set_value(LUMINAIRE_W * 0.0 + LUMINAIRE_W), *light_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "fg", used=0.45 + 1.4, during=light_heat)
        self.play(FadeOut(ring), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        lit["r"] = True
        self.play(FadeOut(dimmed_r), FadeIn(fixture_r), rays_r.animate.set_stroke(opacity=0.6), patches[1].animate.set_fill(P_YELLOW, opacity=0.28),
                  fg_tr.animate.set_value(1.0), q_l.animate.set_value(2 * LUMINAIRE_W), run_time=0.5)
        hold_for(self, self.NARRATION, "outro", used=0.5, during=light_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)


def _usage_slots(kind: str, cx: float):
    """🧮 Ten device slots of a usage card as ``(anchor, unit)`` — two rows of laptops, or one row of racks — inside a 3.9 u wide frame centred on ``cx``."""
    if kind == "server":
        return [((cx - 1.62 + i * 0.36, -0.55), RACK_GRID_METRE) for i in range(10)]
    return [((cx - 1.4 + c * 0.7, 0.9 - r * 0.8), LAPTOP_GRID_METRE) for r in range(2) for c in range(5)]

#endregion


#region Beat 4 — Cumulative internal load
B4_PITCH_M = 1.9
B4_METRE = 0.62 * (5 * 1.5 + 0.4) / (5 * B4_PITCH_M + 0.4)
B4_C = np.array([-3.6, 0.0, 0.0])
B4_FLOOR_Y = -0.75


class Beat4_CumulativeLoad(Scene):
    NARRATION = [
        ("intro",
         r"In building physics we sum every internal source into one internal load $\dot{Q}_{\mathrm{i}}$.",
         r"In der Bauphysik summieren wir alle internen Quellen zur internen Last $\dot{Q}_{\mathrm{i}}$."),
        ("sources",
         "People, loads of electrical devices and lighting are the three terms; here for a small office with ten workplaces.",
         "Personen, Lasten elektrischer Geräte und Beleuchtung — die drei Terme; hier für ein kleines Büro mit zehn Plätzen."),
        ("formula",
         r"$\dot{Q}_{\mathrm{i}}=\dot{Q}_{\mathrm{i,p}}+\dot{Q}_{\mathrm{i,e}}+\dot{Q}_{\mathrm{i,l}}$, all in $\mathrm{W}$: $1200\,\mathrm{W}+420\,\mathrm{W}+400\,\mathrm{W}=2020\,\mathrm{W}$.",
         r"$\dot{Q}_{\mathrm{i}}=\dot{Q}_{\mathrm{i,p}}+\dot{Q}_{\mathrm{i,e}}+\dot{Q}_{\mathrm{i,l}}$, alles in $\mathrm{W}$: $1200\,\mathrm{W}+420\,\mathrm{W}+400\,\mathrm{W}=2020\,\mathrm{W}$."),
        ("qi",
         r"$\dot{Q}_{\mathrm{i}}$ is the total internal load the cooling technology must remove.",
         r"$\dot{Q}_{\mathrm{i}}$ ist die gesamte interne Last, die die Kühltechnik abführen muss."),
        ("shade",
         "First cut solar gains with external shading; only then look at what remains.",
         "Zuerst solare Gewinne mit außenliegendem Sonnenschutz senken; erst dann bleibt der Rest."),
        ("outro",
         r"On a hot summer day $\dot{Q}_{\mathrm{i}}$ remains one summand of $\dot{Q}_{\mathrm{C}}$ — even after the blinds are closed.",
         r"An einem heißen Sommertag bleibt $\dot{Q}_{\mathrm{i}}$ ein Summand von $\dot{Q}_{\mathrm{C}}$ — auch bei geschlossenen Jalousien."),
        ("arch",
         "Shading, available thermal mass and night ventilation follow as the architectural levers.",
         "Verschattung, verfügbare Speichermasse und Nachtlüftung folgen als architektonische Hebel."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Sum of the internal gains", "Summe der internen Gewinne"))
        din = _din_ref(_references.cite(("vdi-2078", "innere")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        pitch, per_floor = B4_PITCH_M, OFFICE_WORKPLACES // 2
        w_room, h_room = (per_floor * pitch + 0.4) * B4_METRE, 2.5 * B4_METRE
        slab = ROOM_FLOOR_M * B4_METRE
        floors, workers, lamps = [], [], []
        y_floor = B4_FLOOR_Y
        for level in range(2):
            fl = real_room_section(np.array([B4_C[0], y_floor + h_room / 2, 0.0]), w=w_room, h=h_room)
            if level == 0:
                fl["construction"].remove(fl["construction"][1])
            slot = lambda i, fl=fl: fl["x_l"] + (0.25 + i * pitch) * B4_METRE
            workers += [_worker(slot(i) + 0.25 * B4_METRE, fl["y_f"], B4_METRE, moving=False) for i in range(per_floor)]
            lamps += [_pendant(slot(i) + 0.65 * B4_METRE, fl["y_c"], B4_METRE) for i in range(per_floor)]
            floors.append(fl)
            y_floor += h_room + fl["slab"]
        wide = floors[1]
        shells = VGroup(*[f["shell"] for f in floors])
        glass = VGroup(*[f["glass"] for f in floors])
        construction = VGroup(*[f["construction"] for f in floors])
        fixtures = VGroup(*[lamp for lamp, _ in lamps])
        people_at = [w["chest"] for w in workers]
        device_at = [w["laptop"] for w in workers]
        bulb_at = [bulb for _, bulb in lamps]
        ten = Text(rf"2 × {per_floor} = {OFFICE_WORKPLACES} " + tr("workplaces", "Arbeitsplätze"), font_size=BODY_FONT_SIZE, color=P_WHITE)
        wp_brace = dim_arrow(np.array([floors[0]["x_l"] - floors[0]["wall"], B4_FLOOR_Y - floors[0]["slab"] - 0.18, 0.0]),
                             np.array([floors[0]["x_r"] + floors[0]["wall"], B4_FLOOR_Y - floors[0]["slab"] - 0.18, 0.0]), color=P_WHITE)
        ten.next_to(wp_brace, DOWN, buff=0.1)
        w_p, w_e, w_l = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        unit_w = 2.9 / Q_INT
        bx = 4.6
        balance = _balance([(P_ORANGE, w_p, 0.75), (P_CYAN, w_e, 0.75), (P_YELLOW, w_l, 0.75)], x=bx, unit=unit_w, base=B4_FLOOR_Y)
        total_live = _bar_total([w_p, w_e, w_l], x=bx, unit=unit_w, label=_q_dot("int"), color=P_RED, base=B4_FLOOR_Y)
        tokens = {key: math_label(_q_dot(key), size=BODY_FONT_SIZE, color=color) for key, color in (("p", P_ORANGE), ("e", P_CYAN), ("l", P_YELLOW))}
        tokens["p"].move_to(np.array([bx - STACK_W / 2 - 0.9, B4_FLOOR_Y + Q_PEOPLE * unit_w / 2, 0.0]))
        tokens["e"].move_to(np.array([bx - STACK_W / 2 - 0.9, B4_FLOOR_Y + (Q_PEOPLE + Q_DEVICES / 2) * unit_w, 0.0]))
        tokens["l"].move_to(np.array([bx - STACK_W / 2 - 0.9, B4_FLOOR_Y + (Q_PEOPLE + Q_DEVICES + Q_LIGHTS / 2) * unit_w, 0.0]))

        def office_heat(rt, shown=("p", "e", "l")):
            cyc = _cycles(rt)
            out = []
            if "p" in shown:
                out.append(ripples(people_at, r_max=0.3, rings=2, color=P_ORANGE, cycles=cyc))
            if "e" in shown:
                out.append(ripples(device_at, r_max=0.24, rings=2, color=P_CYAN, cycles=cyc))
            if "l" in shown:
                out.append(ripples(bulb_at, r_max=0.3, rings=2, color=P_RED, down=True, cycles=cyc))
            return out

        self.add(*[f["air"] for f in floors])
        self.play(FadeIn(shells), FadeIn(construction), FadeIn(glass), LaggedStart(*[FadeIn(w["group"]) for w in workers], FadeIn(fixtures), lag_ratio=0.08), run_time=1.6)
        self.play(Create(wp_brace), FadeIn(ten), run_time=0.5)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6 + 0.5)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sources"))

        self.add(balance["axis"], *balance["bars"], total_live)
        for k, (key, tracker, watts, color) in enumerate((("p", w_p, Q_PEOPLE, P_ORANGE), ("e", w_e, Q_DEVICES, P_CYAN), ("l", w_l, Q_LIGHTS, P_YELLOW))):
            self.add(balance["values"][k])
            self.play(tracker.animate.set_value(watts), FadeIn(tokens[key]), *office_heat(1.5, (key,)), run_time=1.5)
        self.play(FadeOut(VGroup(wp_brace, ten)), run_time=0.3)
        hold_for(self, self.NARRATION, "sources", used=4.8, during=office_heat)

        row, box, items = math_panel([
            ("qi", r"\dot{Q}_{\mathrm{i}}", P_CYAN), (None, "=", P_WHITE),
            ("pers", r"\dot{Q}_{\mathrm{i,p}}", P_ORANGE), (None, "+", P_WHITE),
            ("ger", r"\dot{Q}_{\mathrm{i,e}}", P_CYAN), (None, "+", P_WHITE),
            ("licht", r"\dot{Q}_{\mathrm{i,l}}", P_YELLOW), (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])
        numbers = math_label(
            rf"\dot{{Q}}_{{\mathrm{{i}}}} = {label_number(Q_PEOPLE)}\,\mathrm{{W}} + {label_number(Q_DEVICES)}\,\mathrm{{W}} + {label_number(Q_LIGHTS)}\,\mathrm{{W}} = {label_number(Q_INT)}\,\mathrm{{W}}",
            np.array([-2.6, B4_FLOOR_Y - 0.58, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN)
        total = math_label(r"\dot{Q}_{\mathrm{C}} = \dot{Q}_{\mathrm{T}} + \dot{Q}_{\mathrm{V}} + \dot{Q}_{\mathrm{S}} + \dot{Q}_{\mathrm{i}}",
                           np.array([-2.6, B4_FLOOR_Y - 0.58, 0.0]), size=BODY_FONT_SIZE, color=P_WHITE)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.play(FadeIn(row), Create(box), FadeIn(numbers), *office_heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "formula", during=office_heat)

        pulse_of = {"pers": (balance["bars"][0], "p"), "ger": (balance["bars"][1], "e"), "licht": (balance["bars"][2], "l")}
        for key, color in (("pers", P_ORANGE), ("ger", P_CYAN), ("licht", P_YELLOW), ("qi", P_CYAN)):
            ring = highlight_param(items, key, color=color)
            pulse = ([pulse_of[key][0].animate(rate_func=there_and_back).set_stroke(width=5.5)] if key in pulse_of else [])
            self.play(Create(ring), *pulse, run_time=0.5)
            if key == "qi":
                caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "qi"))
                hold_for(self, self.NARRATION, "qi", during=office_heat)
            else:
                self.play(*office_heat(0.45, (pulse_of[key][1],)), run_time=0.45)
            self.play(FadeOut(ring), run_time=0.22)

        wrap = lambda text: "\n".join(textwrap.wrap(text, 17))
        shade_chip = chip(wrap(tr("External shading first", "Zuerst außenliegender Sonnenschutz")), P_YELLOW, font_size=LABEL_FONT_SIZE)
        mass_chip = chip(wrap(tr("Available thermal mass", "Verfügbare Speichermasse")), P_PRIMARY, font_size=LABEL_FONT_SIZE)
        night_chip = chip(wrap(tr("Night ventilation", "Nachtlüftung")), P_CYAN, font_size=LABEL_FONT_SIZE)
        arch = VGroup(shade_chip, mass_chip, night_chip)
        for i, c in enumerate(arch):
            c.move_to(np.array([-0.35 + c.width / 2, 1.75 - 1.15 * i, 0.0]))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "shade"))
        self.play(FadeOut(numbers), run_time=0.3)
        self.play(FadeIn(shade_chip), run_time=0.5)
        hold_for(self, self.NARRATION, "shade", used=0.8, during=office_heat)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        self.play(FadeIn(total), run_time=0.5)
        self.play(Indicate(total, color=P_CYAN), run_time=0.6)
        hold_for(self, self.NARRATION, "outro", used=1.1, during=office_heat)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "arch"))
        self.play(FadeIn(mass_chip), FadeIn(night_chip), run_time=0.5)
        hold_for(self, self.NARRATION, "arch", used=0.5, during=office_heat)
        self.play(FadeOut(arch), run_time=0.4)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 5 — Mitigation & smart design

class Beat5_Mitigation(Scene):
    NARRATION = [
        ("intro",
         "Smart design cuts the load before the cooling technology must remove it.",
         "Intelligentes Design senkt die Last, bevor die Kühltechnik sie abführen muss."),
        ("high",
         "High loads from electrical devices and lighting first heat the office interior.",
         "Hohe Lasten elektrischer Geräte und der Beleuchtung heizen zuerst den Büroraum."),
        ("dim",
         "Controls dim lights to thirty percent and electrical device loads to forty percent.",
         "Steuerung dimmt Licht auf dreißig und Lasten elektrischer Geräte auf vierzig Prozent."),
        ("outro",
         r"Less internal heat gain means a smaller internal load $\dot{Q}_{\mathrm{i}}$ and so a smaller cooling load $\dot{Q}_{\mathrm{C}}$.",
         r"Weniger interne Wärmegewinne bedeuten eine kleinere interne Last $\dot{Q}_{\mathrm{i}}$ und damit eine kleinere Kühllast $\dot{Q}_{\mathrm{C}}$."),
        ("arch",
         "Architecture still leads: shading, available thermal mass and night ventilation come next.",
         "Architektur zuerst: Verschattung, verfügbare Speichermasse und Nachtlüftung folgen als Nächstes."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Mitigation & smart design", "Minderung & intelligentes Design"))
        din = _din_ref(_references.cite(("vdi-2078", "innere")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        C_HEAT_HOT, C_COOL, C_COOL_DIM, C_YELLOW = P_RED, P_CYAN, P_TEAL, P_YELLOW

        office = _office()
        rs, y_f, at = office["room"], office["y_f"], office["at"]
        warm_fill = rs["air"]
        seated = _worker(at(B3_PEOPLE_X["worker"]), y_f, OFFICE_METRE)
        station = _station(at(B3_PEOPLE_X["station"]), y_f, OFFICE_METRE)
        rack = _figure("server-rack", unit=OFFICE_METRE, at=(at(B3_PEOPLE_X["rack"]), y_f), moving=False)
        fixture, bulb_c = _pendant(at(2.15), rs["y_c"], room_metre(rs["h"]))
        fixture_dim = _pendant(at(2.15), rs["y_c"], room_metre(rs["h"]), "lamp-dimmed")[0]
        beam = _light_rays(bulb_c, y_f + 0.02, [dx * OFFICE_METRE for dx in (-0.9, -0.3, 0.3, 0.9)], color=C_YELLOW)
        pieces = VGroup(seated["group"], station["group"], rack)
        laptop_heat, pc_heat = seated["laptop"], station["heat"]
        rack_heat = _spot("server-rack", "heat", unit=OFFICE_METRE, at=(at(B3_PEOPLE_X["rack"]), y_f))

        light_t, plug_t = LIGHT_SHARE, DEVICE_SHARE
        e_share, l_share = ValueTracker(1.0), ValueTracker(1.0)
        w_p, w_e, w_l = ValueTracker(Q_PEOPLE), ValueTracker(Q_DEVICES), ValueTracker(Q_LIGHTS)
        w_e.add_updater(lambda m: m.set_value(Q_DEVICES * e_share.get_value()))
        w_l.add_updater(lambda m: m.set_value(Q_LIGHTS * l_share.get_value()))
        unit_w = 2.6 / Q_INT
        bx = 3.3
        base_y = OFFICE_FLOOR_Y
        balance = _balance([(P_ORANGE, w_p, 0.75), (P_CYAN, w_e, 0.75), (P_YELLOW, w_l, 0.75)], x=bx, unit=unit_w, base=base_y)
        total_live = math_readout(lambda: rf"{_q_dot('int')} = {label_number(w_p.get_value() + w_e.get_value() + w_l.get_value())}\,\mathrm{{W}}",
                                  np.array([bx, base_y + Q_INT * unit_w + 0.3, 0.0]), size=BODY_FONT_SIZE, color=C_HEAT_HOT, edge="center")
        ghost = Rectangle(width=STACK_W + 0.2, height=Q_INT * unit_w, stroke_width=1.6, color=P_WHITE, fill_opacity=0).move_to(np.array([bx, base_y + Q_INT * unit_w / 2, 0.0]))
        ghost.set_stroke(P_WHITE, opacity=0.45)
        delta = math_readout(lambda: rf"\Delta\dot{{Q}}_{{\mathrm{{C}}}} = -{label_number(Q_INT - (w_p.get_value() + w_e.get_value() + w_l.get_value()))}\,\mathrm{{W}}",
                             np.array([bx, base_y + Q_INT * unit_w + 0.78, 0.0]), size=BODY_FONT_SIZE, color=C_COOL, edge="center")

        _slider_half = 0.52
        light_label = Text(tr("Light", "Licht"), font_size=LABEL_FONT_SIZE, color=C_YELLOW)
        light_track = Line(LEFT * _slider_half, RIGHT * _slider_half, color=P_WHITE, stroke_width=5)
        light_fill = Line(LEFT * _slider_half, RIGHT * _slider_half, color=C_YELLOW, stroke_width=5)
        light_knob = Dot(color=C_YELLOW, radius=0.1)
        light_pct = Text("100%", font_size=LABEL_FONT_SIZE, color=C_YELLOW)
        plug_label = Text(tr("Devices", "Geräte"), font_size=LABEL_FONT_SIZE, color=C_HEAT_HOT)
        plug_track = Line(LEFT * _slider_half, RIGHT * _slider_half, color=P_WHITE, stroke_width=5)
        plug_fill = Line(LEFT * _slider_half, RIGHT * _slider_half, color=C_HEAT_HOT, stroke_width=5)
        plug_knob = Dot(color=C_HEAT_HOT, radius=0.1)
        plug_pct = Text("100%", font_size=LABEL_FONT_SIZE, color=C_HEAT_HOT)
        ctrl_panel = RoundedRectangle(width=7.4, height=0.82, corner_radius=0, color=C_COOL_DIM, stroke_width=2,
                                      fill_color=_theme_module.CHROME_FILL, fill_opacity=0.95).move_to(np.array([OFFICE_C[0], OFFICE_FLOOR_Y - 0.36 * OFFICE_METRE - 0.65, 0.0]))
        ctrl_title = Text(tr("Smart load control", "Smarte Laststeuerung"), font_size=LABEL_FONT_SIZE, color=C_COOL).move_to(ctrl_panel.get_top() + DOWN * 0.17)
        light_track.move_to(ctrl_panel.get_center() + LEFT * 1.8 + DOWN * 0.12)
        light_fill.put_start_and_end_on(light_track.get_start(), light_track.get_end())
        light_knob.move_to(light_track.get_end())
        light_label.next_to(light_track, LEFT, buff=0.2)
        light_pct.next_to(light_track, RIGHT, buff=0.26)
        plug_track.move_to(ctrl_panel.get_center() + RIGHT * 1.9 + DOWN * 0.12)
        plug_fill.put_start_and_end_on(plug_track.get_start(), plug_track.get_end())
        plug_knob.move_to(plug_track.get_end())
        plug_label.next_to(plug_track, LEFT, buff=0.2)
        plug_pct.next_to(plug_track, RIGHT, buff=0.26)

        tags = VGroup(
            _tag(tr("Devices", "Geräte"), C_HEAT_HOT, (pc_heat[0] - 0.1, y_f + 2.62), [pc_heat + UP * 0.1], dots=[laptop_heat + UP * 0.1, rack_heat + UP * 0.3]),
            _tag(tr("Lighting", "Beleuchtung"), C_YELLOW, (bulb_c[0] + 1.15, bulb_c[1] + 0.2), [bulb_c + RIGHT * 0.05]),
        )

        self.add(warm_fill, w_e, w_l)
        self.play(FadeIn(rs["shell"]), FadeIn(rs["construction"]), run_time=1.0)
        self.play(FadeIn(rs["glass"]), FadeIn(pieces), run_time=1.0)
        self.play(FadeIn(tags), FadeIn(fixture), FadeIn(beam), run_time=0.9)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.0 + 1.0 + 0.9)

        light_on = ValueTracker(1.0)
        plug_on = ValueTracker(1.0)
        heat_spots = {"laptop": laptop_heat, "pc": pc_heat, "rack": rack_heat, "person": [seated["chest"]]}

        def room_heat(rt):
            cyc = _cycles(rt)
            anims = [ripples(heat_spots["person"], r_max=0.55, color=P_ORANGE, cycles=cyc),
                     ripples([heat_spots["laptop"], heat_spots["pc"], heat_spots["rack"]], r_max=0.3 + 0.5 * plug_on.get_value(), color=C_HEAT_HOT, cycles=cyc),
                     ripples([bulb_c], r_max=0.25 + 0.6 * light_on.get_value(), color=C_HEAT_HOT, down=True, cycles=cyc)]
            if light_on.get_value() > 0.5:
                anims.append(pulse_flashes([[bulb_c, r.get_end()] for r in beam], C_YELLOW, repeats=max(1, int(rt / 1.6)), width=3.5))
            return anims

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "high"))
        self.add(balance["axis"], *balance["bars"], *balance["values"], total_live)
        self.play(warm_fill.animate.set_fill(C_HEAT_HOT, opacity=0.2), FadeIn(ghost), *room_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "high", used=1.4, during=room_heat)

        self.play(FadeIn(ctrl_panel), FadeIn(ctrl_title), FadeIn(light_label), Create(light_track), Create(light_fill), FadeIn(light_knob), FadeIn(light_pct),
                  FadeIn(plug_label), Create(plug_track), Create(plug_fill), FadeIn(plug_knob), FadeIn(plug_pct), run_time=1.1)

        light_target = light_track.point_from_proportion(light_t)
        plug_target = plug_track.point_from_proportion(plug_t)
        light_share = ValueTracker(100.0)
        plug_share = ValueTracker(100.0)
        light_pct_anchor = light_pct.get_left()
        plug_pct_anchor = plug_pct.get_left()
        light_pct_live = always_redraw(lambda: Text(f"{light_share.get_value():.0f}%", font_size=LABEL_FONT_SIZE, color=C_YELLOW).move_to(light_pct_anchor, aligned_edge=LEFT))
        plug_pct_live = always_redraw(lambda: Text(f"{plug_share.get_value():.0f}%", font_size=LABEL_FONT_SIZE, color=C_HEAT_HOT).move_to(plug_pct_anchor, aligned_edge=LEFT))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dim"))
        self.remove(light_pct, plug_pct)
        self.add(light_pct_live, plug_pct_live)
        self.play(
            light_knob.animate.move_to(light_target),
            plug_knob.animate.move_to(plug_target),
            UpdateFromAlphaFunc(light_fill, lambda m, a: m.put_start_and_end_on(light_track.get_start(), light_track.point_from_proportion(1.0 - a * (1.0 - light_t)))),
            UpdateFromAlphaFunc(plug_fill, lambda m, a: m.put_start_and_end_on(plug_track.get_start(), plug_track.point_from_proportion(1.0 - a * (1.0 - plug_t)))),
            light_share.animate.set_value(light_t * 100),
            plug_share.animate.set_value(plug_t * 100),
            l_share.animate.set_value(light_t), e_share.animate.set_value(plug_t),
            beam.animate.set_stroke(opacity=0.18),
            FadeOut(fixture), FadeIn(fixture_dim),
            warm_fill.animate.set_fill(C_COOL, opacity=0.08),
            light_on.animate.set_value(light_t), plug_on.animate.set_value(plug_t),
            run_time=2.6,
        )
        hold_for(self, self.NARRATION, "dim", during=room_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        self.add(delta)
        self.play(*room_heat(0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "outro", used=0.6, during=room_heat)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "arch"))
        hold_for(self, self.NARRATION, "arch", during=room_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion
