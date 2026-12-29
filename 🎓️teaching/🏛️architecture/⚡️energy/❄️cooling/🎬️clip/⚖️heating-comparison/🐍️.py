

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
body_text = _manim_module.body_text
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
PASTEL_GREY = _manim_module.PASTEL_GREY
SAFE_LEFT = _manim_module.SAFE_LEFT
SAFE_RIGHT = _manim_module.SAFE_RIGHT
fitted_staffage = _manim_module.fitted_staffage
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
window_blind = _manim_module.window_blind
window_frame = _manim_module.window_frame
lower_blinds = _manim_module.lower_blinds
blind_lowering = _manim_module.blind_lowering
sun_corona = _manim_module.sun_corona
sun_beams = _manim_module.sun_beams
sun_beams_pulses = _manim_module.sun_beams_pulses
sun_beams_stopped = _manim_module.sun_beams_stopped
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
house_ground = _manim_module.house_ground
house_interior = _manim_module.house_interior
heat_haze = _manim_module.heat_haze
shine = _manim_module.shine
section_material = _manim_module.section_material
construction_layers = _manim_module.construction_layers
WALL_LAYERS = _manim_module.WALL_LAYERS
FLOOR_LAYERS = _manim_module.FLOOR_LAYERS
ROOM_WALL_M = _manim_module.ROOM_WALL_M
ROOM_FLOOR_M = _manim_module.ROOM_FLOOR_M
chip = _manim_module.chip
pulse_flashes = _manim_module.pulse_flashes
ripples = _manim_module.ripples
droplets = _manim_module.droplets
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
furnish = _manim_module.furnish
color_ramp = _manim_module.color_ramp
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
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
load_vo_timing = _manim_module.load_vo_timing

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Heizwärmebedarf vs. Kühllast"

# Shared layout anchors — one house, one ground line and one right-hand column for every beat so
# winter / summer / cooling stay visually continuous.
HOUSE_SCALE = 1.2
HOUSE_CENTER = np.array([1.4, -0.63, 0.0])
THERM_BOTTOM = np.array([5.2, -1.78, 0.0])
THERM_HEIGHT = 2.6
THERM_RANGE_C = (15.0, 40.0)
BAR_X = 4.65
BAR_W = 0.62
BAR_LABEL_X = 5.12
_sunlit = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️")._sunlit
ELEV_WINTER, ELEV_SUMMER = 20.0, 38.0
SUN_REACH = {False: 4.6, True: 3.6}
COOLER_RATE = 45.0
TOASTER_RATE = 12.0
LAPTOP_RATE = 24.0
CAST_MARGIN_M = 0.05
MOUNT_TOP_FRACTION = 0.88
WALL_GAP = 0.06
LOSS_TRACK = 1.1
ETA_USED = 0.9

Q_L_KWH = float(round(_example.Q_LOSS_KWH_PER_A, -3))
Q_SOL_KWH = float(_example.Q_SOL_KWH_PER_A)
Q_INT_KWH = float(_example.Q_INT_KWH_PER_A)
Q_H_KWH = Q_L_KWH - ETA_USED * (Q_SOL_KWH + Q_INT_KWH)
KWH_UNIT = 2.2 / Q_L_KWH

THETA_LIMIT_C = float(_example.THETA_I_SUMMER_C)
THETA_OUT_C = float(_example.THETA_E_SUMMER_C)
THETA_SUPPLY_C = 18.0
_WINDOW_AREA_M2 = next(area for name, area, _u, _d in _example.ENVELOPE if name == "Fenster")
LOAD_ORDER = ("T", "V", "S", "i")
LOADS_W = {
    "T": float(round(_example.UA_OPAQUE_W_K * 10.0, -1)),
    "V": float(round(_example.Q_SENS_SUMMER_W, -1) + round(_example.Q_LAT_SUMMER_W, -1)),
    "S": float(round(_WINDOW_AREA_M2 * _example.F_F * _example.F_C_BLIND * _example.G_PERP * 800.0, -1)),
    "i": 1200.0 + 420.0 + 400.0,
}
LOADS_TOTAL_W = sum(LOADS_W.values())
LOAD_COLORS = {"T": P_ORANGE, "V": P_CYAN, "S": P_YELLOW, "i": P_RED}
LOAD_BAR_UNIT = 4.5 / LOADS_TOTAL_W

_SEASON_CASTS = {
    False: {"table": "cooling-heating-comparison-table-winter", "toaster": "shared-toaster-winter", "lamp": "shared-lamp-winter",
            "person": "shared-person-winter", "worker": "heating-internal-gains-office-worker", "shelf": "heating-calculation-bookshelf-winter",
            "sofa": "heating-calculation-sofa-winter"},
    True: {"table": "cooling-heating-comparison-table-summer", "toaster": "cooling-heating-comparison-toaster-summer", "lamp": "shared-lamp-summer",
           "person": "cooling-internal-gains-standing", "worker": "cooling-internal-gains-seated-worker", "shelf": "ventilation-furnishing-bookshelf",
           "sofa": "ventilation-furnishing-sofa"},
}
ROOM_AT_M = {"sofa": 0.45, "cat": 2.55, "person": 3.45, "table": 4.15, "shelf": 6.7, "lamp_low": 4.95, "worker": 1.7, "reader": 4.3, "lamp_up": 3.5}


#region Speech pace
def _until(scene, second: float, during=None):
    """⏳ Keep the picture until this second of the running clause, so that the next reveal meets its spoken word; ``during`` builds the motion for the seconds left."""
    left = second - (float(scene.renderer.time) - scene._vo_caption_t0)
    if left <= 0.05:
        return
    if during:
        scene.play(*during(left), run_time=left)
    else:
        scene.wait(left, frozen_frame=False)
#endregion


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
    """🏠 The shared two-storey section house at the anchor with its detailed windows, its interior air for heat tinting, the grade line, the upper floor level and the metre every piece uses."""
    house = detail_house_windows(house_section(HOUSE_CENTER, scale=HOUSE_SCALE))
    air = house_interior(house)
    house["air"] = air
    house["metre"] = room_metre(house["storey_height"])
    house["grade"] = float(house["floor"].get_bottom()[1])
    house["upper"] = float(house["level_1"].get_top()[1])
    return house


def _at(house, metres: float) -> float:
    """📐 World x of a point ``metres`` right of the inner face of the left wall."""
    return house["x_l"] + metres * house["metre"]


def _outdoor_staffage(house):
    """🧍 Winter street life at the house metre: a park bench and a still passer-by beside it (catalog casts, cold clear environment)."""
    grade, metre = house["grade"], house["metre"]
    bench = staffage("heating-internal-gains-bench-night", unit=metre, anchor=np.array([-5.65, grade, 0.0]))
    walker = staffage("heating-internal-gains-passer-by-night", unit=metre, anchor=np.array([-4.75, grade, 0.0]))
    return {"still": bench, "walker": walker, "group": VGroup(bench, walker)}


def _furniture(house, *, summer: bool):
    """🛋️ The rooms at the house metre: sofa, bookshelf and — in winter — the cat in the sun patch; every piece is a catalog cast placed by its real bounds."""
    casts, metre, ground = _SEASON_CASTS[summer], house["metre"], house["y_f"]
    sofa = furnish(casts["sofa"], metre, ground, left=_at(house, ROOM_AT_M["sofa"]))
    shelf = furnish(casts["shelf"], metre, ground, right=_at(house, ROOM_AT_M["shelf"]))
    pieces = [sofa, shelf]
    if not summer:
        pieces.append(furnish("heating-calculation-cat-winter", metre, ground, left=_at(house, ROOM_AT_M["cat"])))
    return VGroup(*pieces)


def _centred_on(base, make, *, rests: bool = False):
    """🎯 Build a cast centred over ``base`` and resting on its top edge.

    https://docs.manim.community/en/stable/reference/manim.mobject.mobject.Mobject.html#manim.mobject.mobject.Mobject.get_center
    """
    probe = make(ORIGIN)
    return make(np.array([base.get_center()[0] - probe.get_center()[0], base.get_top()[1] - probe.get_bottom()[1], 0.0]))


def _internal_gains(house, *, overheated: bool = False):
    """💡 Occupants, kitchen toaster and pendant lamps at the house metre — the internal heat sources of the example house.

    A standing person and the toaster on the kitchen table downstairs, a seated worker at her desk and a reader upstairs, a pendant lamp in each room. People and devices play their transients faster than real time through ``rate``.
    See ``🧍️staffage`` in the visuals package: casts ``cooling-heating-comparison-*`` in its manifest.
    """
    casts, metre = _SEASON_CASTS[overheated], house["metre"]
    ground, upper = house["y_f"], house["upper"]
    person = staffage_motion(casts["person"], unit=metre, anchor=np.array([_at(house, ROOM_AT_M["person"]), ground, 0.0]))
    table = furnish(casts["table"], metre, ground, left=_at(house, ROOM_AT_M["table"]))
    toaster = _centred_on(table, lambda at: staffage_motion(casts["toaster"], unit=metre, rate=TOASTER_RATE, anchor=at))
    kitchen = VGroup(table, toaster)
    worker = staffage_motion(casts["worker"], unit=metre, rate=LAPTOP_RATE, anchor=np.array([_at(house, ROOM_AT_M["worker"]), upper, 0.0]))
    reader = furnish("ventilation-need-reader-upright", metre, upper, left=_at(house, ROOM_AT_M["reader"]))
    device = VGroup(worker)
    deck_bottom = float(house["level_1"].get_bottom()[1])
    lamp_low = staffage(casts["lamp"], unit=metre).align_to(np.array([0.0, deck_bottom, 0.0]), UP)
    lamp_low.set_x(_at(house, ROOM_AT_M["lamp_low"]))
    roof_x = _at(house, ROOM_AT_M["lamp_up"])
    inset = 0.05 * HOUSE_SCALE
    roof_y = house["top_left"][1] - inset + (house["roof_peak"][1] - 0.12 * HOUSE_SCALE - house["top_left"][1] + inset) * (
        (roof_x - house["top_left"][0]) / (house["roof_peak"][0] - house["top_left"][0]))
    lamp_up = staffage(casts["lamp"], unit=metre).align_to(np.array([0.0, roof_y, 0.0]), UP)
    lamp_up.set_x(roof_x)
    warm = [person.get_center() + UP * 0.12, worker.get_center() + RIGHT * 0.1, reader.get_center() + RIGHT * 0.05, toaster.get_center()]
    bulbs = [lamp_low.get_bottom() + UP * 0.1, lamp_up.get_bottom() + UP * 0.1]
    return {
        "person": person, "device": device, "kitchen": kitchen, "reader": reader, "lamps": VGroup(lamp_low, lamp_up),
        "sources": VGroup(device, person, kitchen, reader, lamp_low, lamp_up),
        "warm": warm, "bulbs": bulbs,
    }


def _gain_heat(gains, run_time: float, *, color=P_ORANGE):
    """🔥 Long-wave heat from every internal source — ripples from people and devices, down from the lamps."""
    cycles = max(1.0, run_time / 1.3)
    return [ripples(gains["warm"], r_max=0.42, color=color, cycles=cycles),
            ripples(gains["bulbs"], r_max=0.4, color=P_RED, down=True, cycles=cycles)]


def _gain_tag(label, house):
    """🏷️ Place the internal-gains tag on the floor level left of the house — below the floor it would run into the caption."""
    return label.move_to(np.array([house["bottom_left"][0] - 0.55 - label.width / 2, house["y_f"] + 0.25 * HOUSE_SCALE, 0.0]))


def _tag(text: str, color, at, *, size: float = LABEL_FONT_SIZE, side: float = 1.0, leader_to=None):
    """🔖 One label beside ``at`` (right for ``side`` > 0, left otherwise) with an optional thin leader to ``leader_to`` that ends in a dot."""
    label = Text(text, font_size=size, color=color).next_to(np.array([at[0], at[1], 0.0]), RIGHT if side > 0 else LEFT, buff=0.1)
    if leader_to is None:
        return label
    target = np.array(leader_to, dtype=float)
    start = label.get_left() + LEFT * 0.07 if target[0] < label.get_center()[0] else label.get_right() + RIGHT * 0.07
    return VGroup(label, Line(start, target, color=color, stroke_width=1.3, stroke_opacity=0.8), Dot(target, radius=0.04, color=color))


def _callout(text, color, at, targets):
    """📍 Two-line chip at ``at`` with a thin leader to every point in ``targets`` — the lever it names."""
    tag = chip(text.replace(" ", "\n", 1), color, font_size=LABEL_FONT_SIZE).move_to(at)
    side = lambda point: tag.get_right() if point[0] > at[0] else tag.get_left()
    leaders = VGroup(*[Line(side(point), point, color=color, stroke_width=1.4, stroke_opacity=0.8) for point in targets])
    return VGroup(tag, leaders)


def _eta_note(column):
    """🧮 The utilisation factor that turns the gross gains into the usable ones, right of the foot of the balance column."""
    name = Text(tr("usable share", "nutzbarer Anteil"), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE)
    value = math_label(rf"\eta={label_number(ETA_USED, 1)}", at=np.array([BAR_LABEL_X, column["base"] + 0.12, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="left")
    name.next_to(value, UP, buff=0.07, aligned_edge=LEFT)
    return VGroup(name, value)


def _drop_callout(text, color, at, target):
    """📌 Two-line chip at ``at`` whose leader drops from its left corner straight to ``target`` — a lever named from above, clear of everything beside the house."""
    tag = chip(text.replace(" ", "\n", 1), color, font_size=LABEL_FONT_SIZE).move_to(at)
    tag.shift(RIGHT * (float(target[0]) + 0.1 - float(tag.get_left()[0])))
    start = np.array([float(target[0]), float(tag.get_bottom()[1]), 0.0])
    return VGroup(tag, Line(start, target, color=color, stroke_width=1.4, stroke_opacity=0.8))


def _flows(streams, run_time: float, *, waves: int = 3, speed: float = 0.7):
    """💨 Continuous particle streams for ``run_time`` seconds."""
    return flow_animation(streams, waves=waves, cycles=max(0.5, speed * run_time))


def _loss_tracks(house):
    """🧱 Heat tracks leaving the warm house in winter through windows, walls and both roof slopes; their number and spacing follow the six envelope parts and every tip ends clear of the balance column."""
    x_l, x_r = house["bottom_left"][0], house["bottom_right"][0]
    tracks = [(np.array([x_l + 0.5, w["center"][1], 0.0]), LEFT) for w in house["windows"]]
    tracks += [(np.array([x_r - 0.5, y, 0.0]), RIGHT) for y in (house["y_f"] + 0.5, house["y_c"] - 0.55)]
    peak = house["roof_peak"]
    for eave, side in ((house["top_left"], 1.0), (house["top_right"], -1.0)):
        along = peak - eave
        normal = np.array([-along[1], along[0], 0.0]) * side
        normal = normal / np.linalg.norm(normal)
        tracks.append((eave + 0.45 * along - normal * 0.3, normal))
    return VGroup(*[smooth_path([a, a + d * 0.5 + UP * 0.03, a + d * LOSS_TRACK]) for a, d in tracks])


def _bounce_paths(house):
    """🔁 Short U-turn tracks that run from the room air to the inner wall face and back — heat that cannot leave the insulated envelope: two at the right wall, one at the left wall between the windows and two under the roof slopes."""
    x_l, x_r, k = house["x_l"], house["x_r"], HOUSE_SCALE
    slab = house["level_1"]
    corner = np.array([x_l, float(house["top_left"][1]) - 0.06 * k, 0.0])
    peak = house["roof_peak"] + DOWN * 0.14 * k
    under = lambda x: corner[1] + (peak[1] - corner[1]) * (1.0 - abs(x - peak[0]) / (peak[0] - corner[0]))

    def turn(start, ahead, side, reach, width=0.18):
        """↩️ Straight in, half a circle, straight back: every point lies between ``start`` and ``reach``."""
        start, r = np.array([*start, 0.0]), width / 2
        legs, bend = np.linspace(0.0, reach - r, 5), np.linspace(0.0, PI, 7)[1:-1]
        return smooth_path([*[start + ahead * s for s in legs], *[start + ahead * (reach - r + r * np.sin(a)) + side * r * (1.0 - np.cos(a)) for a in bend],
                            *[start + ahead * s + side * width for s in legs[::-1]]])

    paths = [turn((x_r - 0.95, y), RIGHT, UP, 0.88) for y in (house["y_f"] + 1.09, float(slab.get_top()[1]) + 0.7)]
    paths.append(turn((x_l + 0.9, float(slab.get_bottom()[1]) - 0.26), LEFT, UP, 0.83))
    for x in (peak[0] - 0.95, peak[0] + 0.95):
        top = min(under(x), under(x + 0.2)) - 0.05
        paths.append(turn((x, top - 0.7), UP, RIGHT, 0.7, width=0.2))
    return VGroup(*paths)


def _therm_y(th_height: float, temp: float) -> float:
    """📏 Height of a temperature on the shared thermometer: where its column ends above the bulb centre."""
    bulb, stem = 0.09375 * th_height, th_height - 0.09375 * th_height
    lo, hi = THERM_RANGE_C
    return THERM_BOTTOM[1] + 0.35 * bulb + (stem - 0.08 * th_height) * (temp - lo) / (hi - lo)


def _room_thermometer(temp: ValueTracker):
    """🌡️ Physical Fundamentals thermometer whose column, colour and reading follow the room temperature; on its left a green comfort band up to the limit of the room and a dashed limit line mark where overheating starts, on its right a live excess readout names how far the room is above it."""
    lo, hi = THERM_RANGE_C
    ramp = color_ramp([(0.0, P_CYAN), (0.42, P_GREEN), (0.62, P_YELLOW), (1.0, P_RED)])
    th = thermometer_glyph(THERM_BOTTOM, height=THERM_HEIGHT, level=(temp.get_value() - lo) / (hi - lo), ramp=ramp)
    th["column"].add_updater(lambda m: th["level"].set_value((temp.get_value() - lo) / (hi - lo)))
    half = 0.125 * THERM_HEIGHT / 2
    x_left, x_right = THERM_BOTTOM[0] - half, THERM_BOTTOM[0] + half
    title = Text(tr("Room temperature", "Raumtemperatur"), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([THERM_BOTTOM[0] + 0.17, THERM_BOTTOM[1] + THERM_HEIGHT + 0.28, 0.0]))
    y_low, y_lim = _therm_y(THERM_HEIGHT, THETA_LIMIT_C - 4.0), _therm_y(THERM_HEIGHT, THETA_LIMIT_C)
    band = Rectangle(width=0.1, height=y_lim - y_low, stroke_width=0, fill_color=P_GREEN, fill_opacity=0.55).move_to(np.array([x_left - 0.08, (y_low + y_lim) / 2, 0.0]))
    comfort = Text(tr("comfort", "Komfort"), font_size=LABEL_FONT_SIZE - 2, color=P_GREEN).move_to(np.array([x_left - 0.66, (y_low + y_lim) / 2 - 0.2, 0.0]))
    limit = VGroup(DashedLine([x_left - 0.4, y_lim, 0], [x_right + 0.1, y_lim, 0], color=P_GREEN, stroke_width=2.0, dash_length=0.07),
                   math_label(rf"{label_number(THETA_LIMIT_C)}\,\mathrm{{°C}}", at=np.array([x_left - 0.45, y_lim + 0.02, 0.0]), size=LABEL_FONT_SIZE, color=P_GREEN, edge="right"))
    read = math_readout(lambda: rf"{label_number(temp.get_value())}\,\mathrm{{°C}}", lambda: np.array([x_right + 0.2, _therm_y(THERM_HEIGHT, temp.get_value()) + 0.1, 0.0]),
                        size=SUBTITLE_FONT_SIZE, color=P_WHITE, edge="left")
    over = math_readout(lambda: rf"\Delta={label_number(max(0.0, temp.get_value() - THETA_LIMIT_C))}\,\mathrm{{K}}",
                        lambda: np.array([x_right + 0.2, _therm_y(THERM_HEIGHT, temp.get_value()) - 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_RED, edge="left")
    return {"static": VGroup(th["group"], title, band, comfort), "column": th["column"], "read": read, "over": over, "limit": limit}


def _coil_panel(outdoor: ValueTracker, supply: ValueTracker):
    """🧾 Chrome panel of the ventilation unit at the top left: its name, the outdoor air temperature, the supply temperature behind the cooling coil and the sensible difference Δθ — three live readouts — and the latent row for the condensate; ``leader`` runs to the unit.

    https://docs.manim.community/en/stable/reference/manim.mobject.mobject.always_redraw.html
    """
    centre = np.array([-4.3, 1.735, 0.0])
    frame = window_frame(4.5, 1.66, color=P_PRIMARY).move_to(centre)
    x_l, x_r = centre[0] - 2.05, centre[0] + 2.0
    ys = [centre[1] + 0.64 - 0.32 * i for i in range(5)]
    title = Text(tr("Ventilation unit with cooling coil", "Lüftungsgerät mit Kühlregister"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([centre[0], ys[0], 0.0]))
    names = VGroup(*[Text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([x_l, y, 0.0]), aligned_edge=LEFT) for text, color, y in (
        (tr("Outdoor air", "Außenluft"), P_ORANGE, ys[1]), (tr("Supply air", "Zuluft"), P_CYAN, ys[2]),
        (tr("sensible", "sensibel"), P_YELLOW, ys[3]), (tr("latent", "latent"), P_BLUE, ys[4]))])
    live = VGroup(
        math_readout(lambda: rf"{label_number(outdoor.get_value())}\,\mathrm{{°C}}", np.array([x_r, ys[1] - 0.08, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE, edge="right"),
        math_readout(lambda: rf"{label_number(supply.get_value())}\,\mathrm{{°C}}", np.array([x_r, ys[2] - 0.08, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="right"),
        math_readout(lambda: rf"\Delta\theta={label_number(max(0.0, outdoor.get_value() - supply.get_value()))}\,\mathrm{{K}}", np.array([x_r, ys[3] - 0.08, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW, edge="right"))
    latent = Text(tr("condensate", "Kondensat"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(np.array([x_r, ys[4], 0.0]), aligned_edge=RIGHT)
    return {"frame": frame, "title": title, "names": names, "live": live, "latent": latent, "rows": ys,
            "static": VGroup(frame, title), "bottom": frame.get_bottom()}


def _tech_wall(house, wall_x: float, top: float):
    """🏛️ The plant wall of the cooling unit: a layered masonry section standing on a slab at the grade line, its inner face on ``wall_x`` where the unit hangs; construction shown as layer lines only.

    https://www.detail.de/de_en/baukonstruktion
    """
    metre, grade, floor = house["metre"], house["grade"], house["y_f"]
    thick = ROOM_WALL_M * metre
    wall = section_material(Rectangle(width=thick, height=top - floor)).move_to(np.array([wall_x - thick / 2, (top + floor) / 2, 0.0]))
    slab_h, slab_w = (floor - grade), 1.1
    slab = section_material(Rectangle(width=slab_w, height=slab_h)).move_to(np.array([wall_x - thick + slab_w / 2 - 0.2, (floor + grade) / 2, 0.0]))
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    lines = VGroup(construction_layers(box(wall), WALL_LAYERS, "right"), construction_layers(box(slab), FLOOR_LAYERS, "top"))
    return VGroup(wall, slab, lines)


DUCT_W = 0.11


def _duct(points, color):
    """🚰 One continuous sheet-metal duct of constant width ``DUCT_W`` along the corner ``points``: a coloured wall around a dark clear section, mitred at every bend."""
    run = [np.array([x, y, 0.0]) for x, y in points]
    wall = VMobject(color=color, stroke_width=100 * DUCT_W, joint_type=LineJointType.MITER).set_points_as_corners(run)
    clear = VMobject(color=P_DEEP_DARK, stroke_width=100 * DUCT_W - 4.0, joint_type=LineJointType.MITER).set_points_as_corners(run)
    return VGroup(wall, clear).set_z_index(5)


def _build_ahu(house: dict):
    """🌀 Lüftungsgerät hanging high on a layered plant wall beside the house (top at ``MOUNT_TOP_FRACTION`` of a storey) — fan, cooling coil and the four air paths of DIN EN 16798-3.

    Außenluft → Kühlregister → Zuluft through the wall below the lower window and along the floor, Abluft from under the roof through the wall above the upper window → fan → Fortluft above. Every
    run is one duct of constant width that passes the wall beside the closed windows; the paths inside feed ``flow_guides`` + ``flow_animation`` so the air visibly moves and changes colour at the coil.
    """
    floor_y = house["bottom_left"][1]
    win_lo, win_hi = house["windows"]
    wx = win_lo["outer"]
    storey = house["storey_height"]
    metres = house["metre"]
    k = HOUSE_SCALE
    ventilator = staffage_motion("ventilation-mechanical-mvhr", unit=metres, rate=0.0)
    coil = staffage("physics-fundamentals-evaporator", unit=metres).next_to(ventilator, RIGHT, buff=0.03 * metres, aligned_edge=DOWN)
    unit = VGroup(ventilator, coil)
    margin = CAST_MARGIN_M * metres
    unit.shift(np.array([-3.0 - unit.get_left()[0], floor_y + MOUNT_TOP_FRACTION * storey - (unit.get_top()[1] - margin), 0.0]))
    wall_x = unit.get_left()[0] + margin - WALL_GAP
    casing_top = unit.get_top()[1] - margin
    wall = _tech_wall(house, wall_x, floor_y + storey)
    fan_center = ventilator.get_center()
    coil_c = coil.get_center()

    lo_y, hi_y = win_lo["center"][1], win_hi["center"][1]
    inner = house["x_l"]
    casing_l, casing_r, coil_r = unit.get_left()[0] + margin, ventilator.get_right()[0] - margin, float(coil.get_right()[0])
    supply_y, extract_y = floor_y + 0.18 * k, win_hi["lintel"] + 0.115 * k
    x_exhaust, x_extract, x_drop = casing_l + 0.12, casing_r - 0.06, coil_r + 0.45
    exhaust_y = extract_y - 0.2
    runs = {
        "outdoor": [(casing_l - 1.25, coil_c[1]), (casing_l, coil_c[1])],
        "supply": [(coil_r, coil_c[1]), (x_drop, coil_c[1]), (x_drop, supply_y), (inner, supply_y)],
        "extract": [(inner, extract_y), (x_extract, extract_y), (x_extract, casing_top)],
        "exhaust": [(x_exhaust, casing_top), (x_exhaust, exhaust_y)],
    }
    ducts = VGroup(*[_duct(points, color) for points, color in ((runs["outdoor"], P_ORANGE), (runs["supply"], P_CYAN), (runs["extract"], P_RED), (runs["exhaust"], P_ORANGE))])

    def lane(points, offset):
        return VMobject().set_points_as_corners([np.array([x + offset, y + offset, 0.0]) for x, y in points])

    room_jet = smooth_path([np.array([x, y, 0.0]) for x, y in ((inner, supply_y), (inner + 0.7 * k, supply_y - 0.05 * k), (inner + 2.4 * k, floor_y + 0.12 * k))])
    room_pull = smooth_path([np.array([x, y, 0.0]) for x, y in ((inner + 2.4 * k, hi_y + 0.55 * k), (inner + 1.1 * k, hi_y + 0.5 * k), (inner, extract_y))])
    sampled = lambda path: [tuple(path.point_from_proportion(u)[:2]) for u in np.linspace(0.0, 1.0, 14)]
    supply_paths = VGroup(*[lane([*runs["outdoor"], (coil_c[0], coil_c[1]), *runs["supply"], *sampled(room_jet)[1:]], dy) for dy in (0.018, -0.018)]).set_stroke(width=1.5)
    extract_paths = VGroup(*[lane([*sampled(room_pull), *runs["extract"][1:], (x_extract, fan_center[1]), (x_exhaust, fan_center[1]), *runs["exhaust"], (x_exhaust, exhaust_y + 0.25)], dx)
                             for dx in (0.018, -0.018)]).set_stroke(width=1.5)

    labels = VGroup(
        Text(tr("Outdoor air", "Außenluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(
            np.array([runs["outdoor"][0][0] + 0.2, coil_c[1], 0.0]), DOWN, buff=0.2),
        Text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(np.array([wx + 0.75 * k, lo_y + 0.32 * k, 0.0])),
        Text(tr("Extract air", "Abluft"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([wx + 0.58 * k, hi_y + 0.3 * k, 0.0])),
        Text(tr("Exhaust air", "Fortluft"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(
            np.array([x_exhaust - DUCT_W / 2, exhaust_y - 0.12, 0.0]), LEFT, buff=0.12),
        wall, ducts,
    )
    unit_label = Text(tr("Ventilation unit\nwith cooling coil", "Lüftungsgerät\nmit Kühlregister"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY, line_spacing=0.8)
    unit_label.move_to(np.array([-5.3, unit.get_top()[1] + 0.95, 0.0]))
    unit_leader = Line(unit_label.get_right() + RIGHT * 0.1, unit.get_corner(UL) + DOWN * 0.2 * unit.height,
                       color=P_PRIMARY, stroke_width=1.4, stroke_opacity=0.7)
    return {
        "unit": unit, "coil": coil, "coil_c": coil_c, "ventilator": ventilator,
        "supply_paths": supply_paths, "extract_paths": extract_paths,
        "labels": labels, "outdoor_labels": VGroup(labels[0], labels[3]), "unit_label": VGroup(unit_label, unit_leader), "top": (x_exhaust, exhaust_y), "ducts": ducts, "runs": runs,
    }


def _condensate(coil, run_time_fn=None):
    """💧 Condensate falling from the cooling coil into its drip tray: droplets that fall and fade, driven by scene time."""
    base = np.array([coil.get_center()[0], coil.get_bottom()[1] - 0.02, 0.0])
    clock = [0.0]
    drops = VGroup(*[Ellipse(width=0.06, height=0.09, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.9) for _ in range(5)])
    tray = Line(base + LEFT * 0.25 + DOWN * 0.34, base + RIGHT * 0.25 + DOWN * 0.34, color=P_BLUE, stroke_width=2.6)

    def fall(group, dt):
        clock[0] += dt
        for i, drop in enumerate(group):
            u = (clock[0] * 0.8 + i / len(group)) % 1.0
            drop.move_to(base + np.array([(i - 2) * 0.09, -0.34 * u, 0.0]))
            drop.set_fill(opacity=0.9 * min(1.0, (1.0 - u) * 3))

    drops.add_updater(fall)
    fall(drops, 0.0)
    return {"drops": drops, "tray": tray, "group": VGroup(drops, tray)}

#endregion


#region Load stack
def _load_stack():
    """🧮 The four loads of the example house as one horizontal stack under the formula, to scale (``LOAD_BAR_UNIT`` units per watt): transmission, ventilation (sensible + latent), solar with blinds and internal gains, each with its symbol and watts — in two staggered rows below the bar, the second row on a leader, so neighbouring labels never touch — and the total at the end.

    Values come from the running example: opaque envelope 68 W/K · 10 K, ventilation 450 W sensible + 810 W latent, windows with blinds, and the office internal gains of the internal-gains video.
    """
    x, y = -6.4, 1.75
    segments, labels = {}, {}
    for i, key in enumerate(LOAD_ORDER):
        watts = LOADS_W[key]
        width = watts * LOAD_BAR_UNIT
        centre = x + width / 2
        segment = Rectangle(width=width, height=0.34, stroke_width=1.2, stroke_color=P_DEEP_DARK, fill_color=LOAD_COLORS[key], fill_opacity=0.85).move_to(np.array([centre, y, 0.0]))
        row_y = y - (0.5 if i % 2 == 0 else 0.95)
        text = math_label(rf"\dot{{Q}}_{{\mathrm{{{key}}}}}={label_number(watts)}\,\mathrm{{W}}", at=np.array([centre, row_y, 0.0]), size=LABEL_FONT_SIZE, color=LOAD_COLORS[key])
        parts = [text]
        if i % 2:
            parts.append(Line([centre, y - 0.17, 0], [centre, row_y + 0.2, 0], color=LOAD_COLORS[key], stroke_width=1.3, stroke_opacity=0.8))
        segments[key], labels[key] = segment, VGroup(*parts)
        x += width
    total = math_label(rf"=\,{label_number(LOADS_TOTAL_W)}\,\mathrm{{W}}", at=np.array([x + 0.12, y, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="left")
    return {"segments": segments, "labels": labels, "total": total}
#endregion


#region Balance column
def _balance_column(origin_y: float):
    """📊 The annual heating-demand column of the example house: a dashed frame at the loss Q_l (kWh/a), the solar and internal gains stacked from its top, the demand Q_h left at its base — all driven by three trackers so the numbers count while the blocks grow.

    ``used`` slides the gains from their gross to their usable value (η = 0.9): the blocks shrink to η·Q and their labels switch to η·Q_S and η·Q_i, so the demand Q_h = Q_l − η·(Q_S + Q_i) always meets the lower block exactly.
    """
    base = origin_y
    top = base + Q_L_KWH * KWH_UNIT
    sol, inn, used = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
    x_mid = BAR_X
    usable = lambda: 1.0 - (1.0 - ETA_USED) * used.get_value()
    solar_kwh, internal_kwh = lambda: sol.get_value() * usable(), lambda: inn.get_value() * usable()
    demand_kwh = lambda: Q_L_KWH - solar_kwh() - internal_kwh()

    def block(lo, hi, color):
        shown = (hi - lo) * KWH_UNIT > 2e-3
        return Rectangle(width=BAR_W, height=max(1e-3, (hi - lo) * KWH_UNIT), stroke_width=1.2 if shown else 0, stroke_color=color, fill_color=color,
                         fill_opacity=0.78 if shown else 0.0).move_to(np.array([x_mid, base + (lo + hi) / 2 * KWH_UNIT, 0.0]))

    frame = DashedVMobject(Rectangle(width=BAR_W, height=top - base, stroke_width=2.0, color=P_WHITE), num_dashes=46).move_to(np.array([x_mid, (top + base) / 2, 0.0]))
    demand = always_redraw(lambda: block(0.0, demand_kwh(), P_ORANGE))
    solar = always_redraw(lambda: block(Q_L_KWH - solar_kwh(), Q_L_KWH, P_YELLOW))
    internal = always_redraw(lambda: block(Q_L_KWH - solar_kwh() - internal_kwh(), Q_L_KWH - solar_kwh(), P_RED))

    def label(sub, value_fn, anchor_fn, color, raw_fn=None):
        flipped = lambda: used.get_value() > 0.5 and raw_fn is not None
        head = lambda: r"\eta\,Q" if flipped() else "Q"
        shown = lambda: value_fn() if flipped() or raw_fn is None else raw_fn()
        return math_readout(lambda: rf"{head()}_{{\mathrm{{{sub}}}}}={label_number(round(shown()))}", lambda: np.array([BAR_LABEL_X, anchor_fn(), 0.0]),
                            size=LABEL_FONT_SIZE, color=color, edge="left")

    y_of = lambda kwh: base + kwh * KWH_UNIT
    loss_label = math_label(rf"Q_{{\mathrm{{l}}}}={label_number(Q_L_KWH)}\,\mathrm{{kWh/a}}", at=np.array([BAR_LABEL_X - 0.06, y_of(Q_L_KWH) + 0.3, 0.0]), size=LABEL_FONT_SIZE - 4, color=P_WHITE, edge="left")
    sol_label = label("S", solar_kwh, lambda: y_of(Q_L_KWH - solar_kwh() / 2), P_YELLOW, sol.get_value)
    int_label = label("i", internal_kwh, lambda: min(y_of(Q_L_KWH - solar_kwh() - internal_kwh() / 2), y_of(Q_L_KWH - solar_kwh() / 2) - 0.36), P_RED, inn.get_value)
    dem_label = label("h", demand_kwh, lambda: y_of(demand_kwh() / 2), P_ORANGE)
    return {"frame": frame, "demand": demand, "solar": solar, "internal": internal, "sol": sol, "inn": inn, "used": used,
            "loss_label": loss_label, "sol_label": sol_label, "int_label": int_label, "dem_label": dem_label,
            "base": base, "top": top, "demand_kwh": demand_kwh, "solar_kwh": solar_kwh, "internal_kwh": internal_kwh}

#endregion


def _watt_card(center):
    """👤 One readable card with the two everyday watt anchors of the narration: a standing person doing light work and a laptop, each with its heat output.

    @see ../../../🏗️authoring/🎨️visuals/🧍️staffage/🗂️catalog — the person and laptop assets
    """
    frame = window_frame(2.75, 1.5, color=P_ORANGE).move_to(center)
    rows = VGroup()
    for cast, lines, dy, size in (("shared-person-winter", ((tr(r"\text{light work}", r"\text{leichte Arbeit}"), 0.12), (r"120\,\mathrm{W}", -0.2)), 0.33, 0.6),
                                  ("shared-laptop-winter", ((r"\text{Laptop}\;\;60\,\mathrm{W}", 0.0),), -0.4, 0.4)):
        icon = fitted_staffage(cast, width=0.55, height=size).move_to(center + np.array([-0.95, dy, 0.0]))
        rows.add(icon, *[math_label(src, at=center + np.array([-0.52, dy + shift, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left") for src, shift in lines])
    return VGroup(frame, rows)


def _design_load_card(center):
    """🧾 Card for the design heating load: a power in W with its own small bar of losses only, apart from the yearly balance in kWh/a."""
    foot = center + np.array([0.0, -0.45, 0.0])
    bar = Rectangle(width=0.28, height=0.9, stroke_width=1.2, stroke_color=P_ORANGE, fill_color=P_ORANGE, fill_opacity=0.78).move_to(foot, aligned_edge=DOWN)
    names = VGroup(*[Text(line, font_size=LABEL_FONT_SIZE - 2, color=color) for line, color in (
        (tr("Design heating load", "Auslegungsheizlast"), P_WHITE), (tr("without gains", "ohne Gewinne"), P_WHITE), (tr("power in W", "Leistung in W"), P_ORANGE))])
    names.arrange(DOWN, buff=0.14, aligned_edge=LEFT).next_to(bar, RIGHT, buff=0.16)
    VGroup(bar, names).move_to(center)
    frame = window_frame(bar.width + names.width + 0.48, 1.3, color=P_WHITE).move_to(center)
    return {"frame": frame, "bar": bar, "names": names, "group": VGroup(frame, bar, names)}


#region Beat 1 — Winter helpful gains

class Beat1_WinterGains(Scene):
    NARRATION = [
        ("intro",
         "Let us start with winter. Free heat gains are welcome then, because they lower the heating demand.",
         "Beginnen wir mit dem Winter. Da sind kostenlose Wärmegewinne willkommen, denn sie senken den Heizwärmebedarf."),
        ("solar",
         "The sun shines in through the windows. These solar gains heat the rooms for free.",
         "Durch die Fenster scheint die Sonne herein. Diese solaren Gewinne heizen die Räume kostenlos."),
        ("internal",
         "In the room itself internal gains are added: from people, from devices such as the laptop and from light.",
         "Im Raum selbst kommen interne Gewinne dazu: von Personen, von Geräten wie dem Laptop und vom Licht."),
        ("outro",
         "Together they cover part of the heating demand to DIN TS 18599. A design heating load to DIN EN 12831 Part 1 usually omits them.",
         "Nach DIN TS 18599 decken sie einen Teil des Heizwärmebedarfs. Eine Auslegungsheizlast nach DIN EN 12831 Teil 1 lässt sie meist weg."),
    ]
    TOPIC_ENDS = ("outro",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("In winter: welcome free heat", "Im Winter: Erwünschte kostenlose Wärme"))
        din = _din_ref(_references.cite("!din-v-4108-6") + "\n" + _references.cite(("din-ts-18599-2", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        ground = house_ground(house, summer=False)
        street = _outdoor_staffage(house)
        furniture = _furniture(house, summer=False)
        losses = _loss_tracks(house)
        loss_streams = [(losses, P_ORANGE, P_CYAN)]
        loss_guides = flow_guides(losses, P_CYAN, opacity=0.2)
        column = _balance_column(house["grade"] + 0.1)
        self.add(house["air"])
        self.play(FadeIn(house["group"]), FadeIn(ground), FadeIn(street["group"]), FadeIn(furniture), run_time=1.4)
        self.add(column["demand"])
        self.play(FadeIn(column["frame"]), FadeIn(column["loss_label"]), FadeIn(column["dem_label"]), run_time=0.9)
        theta_e = math_label(r"\theta_{\mathrm{e}}=0\,\mathrm{°C}", at=np.array([-4.9, house["grade"] + 1.75, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN)
        theta_i = math_label(r"\theta_{\mathrm{i}}=20\,\mathrm{°C}", at=np.array([house["center"][0] - 0.2, 0.72, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        self.play(FadeIn(theta_e), FadeIn(theta_i), Create(loss_guides), run_time=0.5)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 0.9 + 0.5,
                 during=lambda rt: [_flows(loss_streams, rt)])

        beams = sun_beams(_sunlit(house, ELEV_WINTER), ELEV_WINTER, per_window=2, reach=SUN_REACH[False])
        sun = sun_corona(beams["sun_c"])
        solar_label = Text(tr("Solar gains", "Solare Gewinne"), font_size=BODY_FONT_SIZE, color=P_YELLOW).next_to(sun, UP, buff=0.25)
        patch_heat = [np.array([np.mean([p[0] for p in row]), floor + 0.05, 0.0]) for row, floor in zip(beams["lands"], beams["floors"])]

        def sun_heat(rt):
            return [_flows(loss_streams, rt), sun_beams_pulses(beams, rt), ripples(patch_heat, r_max=0.4, color=P_YELLOW, cycles=max(1.0, rt / 1.3))]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "solar"))
        self.play(FadeIn(sun, scale=0.7), FadeIn(solar_label), run_time=0.7)
        self.add(column["solar"])
        self.play(shine(beams), FadeIn(beams["patches"], run_time=1.0), run_time=1.6)
        column["sol_label"].add_updater(lambda m: m.set_opacity(float(np.clip(column["sol"].get_value() / 400.0, 0.0, 1.0))), call_updater=True)
        self.add(column["sol_label"])
        self.play(column["sol"].animate.set_value(Q_SOL_KWH), house["air"].animate.set_fill(P_ORANGE, opacity=0.08), run_time=1.4)
        hold_for(self, self.NARRATION, "solar", during=sun_heat)

        gains = _internal_gains(house)
        internal_label = Text(tr("Internal gains", "Interne Gewinne"), font_size=BODY_FONT_SIZE, color=P_ORANGE)
        _gain_tag(internal_label, house)
        anchor_row = _watt_card(np.array([5.5, 1.75, 0.0]))

        def all_heat(rt):
            return [*sun_heat(rt), *_gain_heat(gains, rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "internal"))
        self.add(column["internal"])
        _until(self, 0.9, sun_heat)
        self.play(FadeIn(internal_label), FadeIn(anchor_row), *sun_heat(1.5), run_time=1.5)
        self.play(LaggedStart(*[FadeIn(s) for s in gains["sources"]], lag_ratio=0.35), *sun_heat(1.8), run_time=1.8)
        column["int_label"].add_updater(lambda m: m.set_opacity(float(np.clip(column["inn"].get_value() / 400.0, 0.0, 1.0))), call_updater=True)
        self.add(column["int_label"])
        self.play(column["inn"].animate.set_value(Q_INT_KWH), *_gain_heat(gains, 1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "internal", during=all_heat)

        design = _design_load_card(np.array([5.42, 1.85, 0.0]))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        self.play(FadeOut(anchor_row), run_time=0.4)
        _until(self, 2.5, all_heat)
        self.play(FadeIn(_eta_note(column)), *all_heat(1.3), run_time=1.3)
        self.play(column["used"].animate.set_value(1.0), *all_heat(1.3), run_time=1.3)
        _until(self, 6.4, all_heat)
        self.play(FadeIn(design["frame"]), FadeIn(design["names"]), *all_heat(0.8), run_time=0.8)
        self.play(GrowFromEdge(design["bar"], DOWN), *all_heat(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "outro", during=all_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 2 — Summer overheating

class Beat2_SummerOverheat(Scene):
    NARRATION = [
        ("intro",
         "In summer exactly these gains become the problem, and the building overheats.",
         "Im Sommer werden genau diese Gewinne zum Problem, und das Gebäude überhitzt."),
        ("excess",
         "The solar gains now become excessive, and the internal gains keep adding heat inside the room.",
         "Die solaren Gewinne werden nun übermäßig, und die internen Gewinne führen im Raum weiter Wärme zu."),
        ("trap",
         r"This heat builds up in the insulated envelope, and the room temperature $\theta_{\mathrm{i}}$ climbs towards $35\,\mathrm{°C}$.",
         r"In der gedämmten Hülle staut sich diese Wärme, und die Raumtemperatur $\theta_{\mathrm{i}}$ steigt in Richtung $35\,\mathrm{°C}$."),
        ("outro",
         "So without cooling the room stays too warm on a hot summer day.",
         "Ohne Kühltechnik bleibt der Raum an einem heißen Sommertag also zu warm."),
    ]
    TOPIC_ENDS = ("outro",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("In summer: overheating behind glass", "Im Sommer: Überhitzung hinter Glas"))
        din = _din_ref(_references.cite(("din-4108-2", "abschn8")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        ground = house_ground(house, summer=True)
        furniture = _furniture(house, summer=True)
        haze = heat_haze(house, left=-6.6, right=-3.7)
        self.add(house["air"], house["group"], ground, furniture)
        theta_e = math_label(rf"\theta_{{\mathrm{{e}}}}={label_number(THETA_OUT_C)}\,\mathrm{{°C}}", at=np.array([-4.9, house["grade"] + 1.1, 0.0]),
                             size=LABEL_FONT_SIZE, color=P_RED)
        beams = sun_beams(_sunlit(house, ELEV_SUMMER), ELEV_SUMMER, per_window=3, reach=SUN_REACH[True], hot=True)
        sun = sun_corona(beams["sun_c"], color=P_ORANGE, scale=0.5)
        solar_label = Text(tr("Excessive\nsolar gains", "Übermäßige\nsolare Gewinne"), font_size=LABEL_FONT_SIZE, color=P_RED, line_spacing=0.8).next_to(sun, LEFT, buff=0.3)
        temp = ValueTracker(THETA_LIMIT_C)
        therm = _room_thermometer(temp)
        self.play(FadeIn(haze), FadeIn(theta_e), FadeIn(sun, scale=0.7), FadeIn(solar_label), run_time=0.8)
        self.play(shine(beams, lag=0.15), FadeIn(beams["patches"]), FadeIn(therm["static"]), FadeIn(therm["column"]), FadeIn(therm["read"]), FadeIn(therm["over"]), FadeIn(therm["limit"]), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 0.8 + 1.4,
                 during=lambda rt: [sun_beams_pulses(beams, rt), temp.animate(rate_func=linear).set_value(27)])

        gains = _internal_gains(house, overheated=True)
        internal_label = Text(tr("Internal gains", "Interne Gewinne"), font_size=BODY_FONT_SIZE, color=P_RED)
        _gain_tag(internal_label, house)
        patch_heat = [np.array([np.mean([p[0] for p in row]), floor + 0.05, 0.0]) for row, floor in zip(beams["lands"], beams["floors"])]

        def summer_heat(rt):
            return [*_gain_heat(gains, rt, color=P_RED), sun_beams_pulses(beams, rt),
                    ripples(patch_heat, r_max=0.45, color=P_RED, cycles=max(1.0, rt / 1.2))]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "excess"))
        _until(self, 2.3, lambda rt: [sun_beams_pulses(beams, rt)])
        self.play(LaggedStart(*[FadeIn(s) for s in gains["sources"]], lag_ratio=0.2), FadeIn(internal_label), run_time=1.6)
        hold_for(self, self.NARRATION, "excess", during=lambda rt: [*summer_heat(rt), temp.animate(rate_func=linear).set_value(29)])

        envelope = VMobject(color=P_ORANGE, stroke_width=4, stroke_opacity=0.9).set_points_as_corners(house["outer"]).set_z_index(5)
        envelope_tag = _tag(tr("insulated envelope", "gedämmte Hülle"), P_ORANGE, np.array([2.75, 2.35, 0.0]), side=1.0,
                            leader_to=np.array([2.2, 1.7, 0.0]))
        trapped = _bounce_paths(house)
        trap_streams = [(trapped, P_ORANGE, P_RED)]
        trap_guides = flow_guides(trapped, P_RED, opacity=0.25, tips=False)

        def trap_heat(rt):
            return [*summer_heat(rt), _flows(trap_streams, rt, waves=3, speed=0.9)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "trap"))
        self.play(Create(envelope), FadeIn(envelope_tag), Create(trap_guides), run_time=1.2)
        _until(self, 2.7, trap_heat)
        self.play(temp.animate.set_value(35), house["air"].animate.set_fill(P_RED, opacity=0.3), *trap_heat(3.4),
                  run_time=3.4, rate_func=linear)
        hold_for(self, self.NARRATION, "trap", during=trap_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        hold_for(self, self.NARRATION, "outro", during=trap_heat)

        therm["column"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat 3 — Cooling system activation

class Beat3_CoolingSystem(Scene):
    NARRATION = [
        ("intro",
         r"To make the room comfortable again we have to remove heat actively. We call this heat flow the cooling load $\dot{Q}_{\mathrm{C}}$.",
         r"Damit der Raum wieder komfortabel wird, müssen wir Wärme aktiv abführen. Diesen Wärmestrom nennen wir Kühllast $\dot{Q}_{\mathrm{C}}$."),
        ("vent",
         "Here a ventilation unit does this: it draws warm room air out at the top as extract air, cools outdoor air at the coil and supplies it at the bottom.",
         "Ein Lüftungsgerät saugt dafür oben die warme Raumluft als Abluft ab, kühlt Außenluft am Kühlregister und bläst sie unten als Zuluft ein."),
        ("coil",
         r"At the cooling coil the hot outdoor air is cooled from $32\,\mathrm{°C}$ to a supply temperature of $18\,\mathrm{°C}$, which is a $\Delta\theta$ of $14\,\mathrm{K}$.",
         r"Am Kühlregister wird die heiße Außenluft von $32\,\mathrm{°C}$ auf eine Zulufttemperatur von $18\,\mathrm{°C}$ gekühlt, das ist ein $\Delta\theta$ von $14\,\mathrm{K}$."),
        ("latent",
         r"This $\Delta\theta$ stands for the sensible heat, the heat we can feel. If moisture condenses along the way, latent heat is added.",
         r"Dieses $\Delta\theta$ steht für die sensible, also fühlbare Wärme. Kondensiert dabei Feuchte, kommt latente Wärme dazu."),
        ("free",
         r"If the outdoor air were already about $18\,\mathrm{°C}$, we would not need this chiller. Free ventilation would be enough then.",
         r"Wäre die Außenluft schon etwa $18\,\mathrm{°C}$ warm, brauchten wir diese Kühlmaschine nicht. Dann würde freie Lüftung reichen."),
        ("free_arch",
         "But we can still lower the load: shading keeps the sun out, and available thermal mass takes up heat.",
         "Die Last können wir aber trotzdem senken: Verschattung hält die Sonne draußen, und verfügbare Speichermasse nimmt Wärme auf."),
        ("cool_down",
         r"When the heat now flows out, the interior cools, and the thermometer sinks back towards $26\,\mathrm{°C}$.",
         r"Fließt die Wärme nun ab, kühlt der Innenraum, und das Thermometer sinkt wieder in Richtung $26\,\mathrm{°C}$."),
        ("outro",
         r"So the whole cooling load $\dot{Q}_{\mathrm{C}}$ is a sum of four loads: from transmission, ventilation, the sun and the internal sources.",
         r"Die ganze Kühllast $\dot{Q}_{\mathrm{C}}$ ist also eine Summe aus vier Lasten: aus der Transmission, der Lüftung, der Sonne und den internen Quellen."),
    ]
    TOPIC_ENDS = ("latent", "free_arch", "outro")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The cooling load as power to be removed", "Die Kühllast als abzuführende Leistung"))
        din = _din_ref(_references.cite(("vdi-2078", "kuehllast")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        house = _house()
        house["air"].set_fill(P_RED, opacity=0.3)
        ground = house_ground(house, summer=True)
        furniture = _furniture(house, summer=True)
        temp = ValueTracker(35)
        therm = _room_thermometer(temp)
        gains = _internal_gains(house, overheated=True)
        self.add(house["air"], house["group"], ground, furniture, gains["sources"], therm["static"], therm["column"], therm["read"], therm["over"], therm["limit"])
        q_arrow = Arrow(house["roof_peak"] + UP * 0.1, house["roof_peak"] + UP * 1.0, buff=0, color=P_RED, stroke_width=14, max_tip_length_to_length_ratio=0.42, max_stroke_width_to_length_ratio=20)
        q_tag = math_label(r"\dot{Q}_{\mathrm{C}}", at=house["roof_peak"] + UP * 0.55 + RIGHT * 0.5, size=BODY_FONT_SIZE, color=P_RED)
        self.play(*_gain_heat(gains, 1.8, color=P_RED), run_time=1.8)
        self.play(GrowArrow(q_arrow), *_gain_heat(gains, 1.2, color=P_RED), run_time=1.2)
        self.play(*_gain_heat(gains, 1.9, color=P_RED), run_time=1.9)
        self.play(FadeIn(q_tag), *_gain_heat(gains, 1.2, color=P_RED), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 6.1, during=lambda rt: _gain_heat(gains, rt, color=P_RED))

        ahu = _build_ahu(house)
        supply_guides = flow_guides(ahu["supply_paths"], P_CYAN, opacity=0.22, tips=False)
        extract_guides = flow_guides(ahu["extract_paths"], P_RED, opacity=0.22, tips=False)
        free = ValueTracker(0.0)
        outdoor = ValueTracker(THETA_OUT_C)
        coil_temp = ValueTracker(THETA_OUT_C)
        panel = _coil_panel(outdoor, coil_temp)
        unit_leader = Line(panel["bottom"] + LEFT * 0.7, ahu["unit"].get_corner(UL) + DOWN * 0.2 * ahu["unit"].height, color=P_PRIMARY, stroke_width=1.4, stroke_opacity=0.7)
        coil_c = ahu["coil_c"]

        def streams():
            supply = (ahu["supply_paths"], P_CYAN, P_CYAN) if free.get_value() > 0.5 else (ahu["supply_paths"], P_ORANGE, P_CYAN)
            return [(ahu["extract_paths"], P_RED, P_ORANGE), supply]

        def running(rt):
            air = flow_animation(streams(), waves=9, radius=0.042, cycles=rt / 3.2)
            air.mobject.set_z_index(6)
            return [air, *_gain_heat(gains, rt, color=P_RED)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vent"))
        self.play(FadeIn(ahu["unit"]), Create(supply_guides), Create(extract_guides),
                  FadeIn(ahu["labels"]), FadeIn(ahu["unit_label"]), run_time=1.6)
        self.play(*running(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "vent", used=1.6 + 2.2, during=running)

        ahu["ventilator"].rate = COOLER_RATE
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "coil"))
        self.play(FadeOut(ahu["unit_label"]), FadeIn(panel["static"]), Create(unit_leader), FadeIn(panel["names"][:3]), FadeIn(panel["live"]), *running(0.6), run_time=0.6)
        _until(self, 4.4, running)
        self.play(coil_temp.animate.set_value(THETA_SUPPLY_C), *running(2.4), run_time=2.4)
        hold_for(self, self.NARRATION, "coil", during=running)

        condensate = _condensate(ahu["coil"])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "latent"))
        _until(self, 2.8, running)
        self.play(FadeIn(condensate["group"]), FadeIn(panel["names"][3]), FadeIn(panel["latent"]), *running(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "latent", during=running)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "free"))
        free.set_value(1.0)
        self.play(outdoor.animate.set_value(THETA_SUPPLY_C), ahu["coil"].animate.set_opacity(0.3), FadeOut(condensate["group"]), FadeOut(panel["names"][3]),
                  FadeOut(panel["latent"]), *running(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "free", used=1.6, during=running)

        free.set_value(0.0)
        beams = sun_beams(_sunlit(house, ELEV_SUMMER), ELEV_SUMMER, per_window=3, reach=SUN_REACH[True], hot=True)
        sun = sun_corona(beams["sun_c"], color=P_ORANGE, scale=0.5)
        blinds = [window_blind(win, house["metre"]) for win in house["windows"]]
        for blind in blinds:
            blind_lowering(blind, 0.0)
        shade = VGroup(*[blind["group"] for blind in blinds])
        stops = sun_beams_stopped(beams, blinds)
        slab = Rectangle(width=house["level_1"].width, height=house["level_1"].height, stroke_width=0, fill_color=P_CYAN, fill_opacity=0.0).move_to(house["level_1"].get_center())
        slab.set_z_index(6)
        mass_chip = _drop_callout(tr("Available thermal mass", "Verfügbare Speichermasse"), P_CYAN, np.array([4.75, 1.95, 0.0]),
                                  house["level_1"].get_right() + RIGHT * 0.06)
        head = blinds[1]["head"]
        shade_chip = _callout(tr("External shading", "Außenliegender Sonnenschutz"), P_YELLOW, np.array([-1.4, 2.65, 0.0]), [])
        lead_x = float(house["eave_left"][0]) - 0.1
        shade_chip.add(VMobject(color=P_YELLOW, stroke_width=1.4, stroke_opacity=0.8).set_points_as_corners(
            [np.array([lead_x, float(shade_chip.get_bottom()[1]), 0.0]), np.array([lead_x, float(head.get_center()[1]), 0.0]), head.get_left()]))
        absorb = [house["level_1"].get_center() + RIGHT * dx + UP * 0.07 for dx in (-0.9, 0.0, 0.9)]
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "free_arch"))
        self.play(FadeOut(panel["static"]), FadeOut(panel["names"][:3]), FadeOut(panel["live"]), FadeOut(unit_leader), FadeOut(ahu["outdoor_labels"]), *running(0.5), run_time=0.5)
        self.play(outdoor.animate.set_value(THETA_OUT_C), ahu["coil"].animate.set_opacity(1.0), FadeIn(sun, scale=0.7), FadeIn(shade), shine(beams, lag=0.12), FadeIn(beams["patches"]), *running(1.1), run_time=1.1)
        heat_out = [np.array([b["head"].get_center()[0] - 0.05, window["center"][1], 0.0]) for b, window in zip(blinds, house["windows"])]
        _until(self, 2.2, running)
        self.add(beams["out"])
        self.play(lower_blinds(blinds, run_time=1.8), stage.transition("cooling.heating-comparison.shading.rays-to-blinds", source=beams["out"], target=stops), FadeOut(beams["in"], run_time=1.8),
                  FadeOut(beams["patches"], run_time=1.8), FadeIn(shade_chip), ripples(heat_out, r_max=0.4, color=P_ORANGE, facing=PI, cycles=1.5), *running(1.8), run_time=1.8)
        _until(self, 4.4, running)
        self.play(slab.animate.set_fill(P_CYAN, opacity=0.4), FadeIn(mass_chip), ripples(absorb, r_max=0.35, color=P_CYAN, down=True, cycles=1.5),
                  *running(1.5), run_time=1.5)
        hold_for(self, self.NARRATION, "free_arch", during=running)
        self.play(FadeOut(shade_chip), FadeOut(mass_chip), FadeOut(sun), FadeOut(stops), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cool_down"))
        self.play(*running(4.0), house["air"].animate.set_fill(P_CYAN, opacity=0.06), temp.animate.set_value(THETA_LIMIT_C),
                  FadeOut(q_arrow), FadeOut(q_tag), run_time=4.0)
        hold_for(self, self.NARRATION, "cool_down", used=4.0, during=running)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        formula = math_label(r"\dot{Q}_{\mathrm{C}}=\dot{Q}_{\mathrm{T}}+\dot{Q}_{\mathrm{V}}+\dot{Q}_{\mathrm{S}}+\dot{Q}_{\mathrm{i}}",
                             at=np.array([-6.4, 2.45, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN, edge="left")
        stack = _load_stack()
        _until(self, 0.9, running)
        self.play(FadeIn(formula), *running(1.2), run_time=1.2)
        _until(self, 3.5, running)
        pulses = {"T": lambda: ShowPassingFlash(VMobject(color=P_ORANGE, stroke_width=6).set_points_as_corners(house["outer"]), time_width=0.6),
                  "V": lambda: ShowPassingFlash(ahu["supply_paths"].copy().set_stroke(P_CYAN, width=6), time_width=0.6),
                  "S": lambda: Indicate(shade, color=P_YELLOW, scale_factor=1.0),
                  "i": lambda: ripples(gains["warm"], r_max=0.45, color=P_RED, cycles=1.0)}
        for key, length in zip(LOAD_ORDER, (1.3, 0.8, 0.8, 0.9)):
            self.play(GrowFromEdge(stack["segments"][key], LEFT), FadeIn(stack["labels"][key]), pulses[key](), *running(length), run_time=length)
        self.play(FadeIn(stack["total"]), *running(0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "outro", during=running)

        therm["column"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion
