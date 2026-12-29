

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
PASTEL_GREY = _manim_module.PASTEL_GREY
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
fade_through = _manim_module.fade_through
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
room_metre = _manim_module.room_metre
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
fitted_staffage = _manim_module.fitted_staffage
window_blind = _manim_module.window_blind
furnish_house = _manim_module.furnish_house
HOUSE_OCCUPANTS_SUMMER = _manim_module.HOUSE_OCCUPANTS_SUMMER
sun_glyph = _manim_module.sun_glyph
ripples = _manim_module.ripples
flow_animation = _manim_module.flow_animation
droplets = _manim_module.droplets
window_frame = _manim_module.window_frame
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
house_ground = _manim_module.house_ground
house_interior = _manim_module.house_interior
window_opening = _manim_module.window_opening
window_glyph = _manim_module.window_glyph
emphasize_casement = _manim_module.emphasize_casement
heat_haze = _manim_module.heat_haze
sun_beams = _manim_module.sun_beams
sun_beams_pulses = _manim_module.sun_beams_pulses
sun_beams_stopped = _manim_module.sun_beams_stopped
sun_corona = _manim_module.sun_corona
shine = _manim_module.shine
lower_blinds = _manim_module.lower_blinds
blind_lowering = _manim_module.blind_lowering
moon_glyph = _manim_module.moon_glyph
pulse_flashes = _manim_module.pulse_flashes
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Sommerstrategie"

AIR = semio_color("secondary")

HOUSE_SCALE = 1.1
DESK_CLEAR = 0.4
HOUSE_CENTER = np.array([-2.95, -0.82, 0.0])
PERSON_DX = -0.35
ELEV_SUMMER = 46.0
EAVE_CLEAR = 0.05
SUN_REACH = 2.2
SHARES = (1.0, 0.55, 0.40, 0.25, 0.12)
ROW_X0, ROW_LEN = -0.3, 3.8
ROW_YS = (2.08, 1.22, 0.36, -0.5, -1.35)
ROW_BAR_H = 0.24
ROW_COLORS = (P_RED, P_YELLOW, P_CYAN, P_ORANGE, P_RED)
BADGE_COLORS = (P_WHITE, P_PRIMARY, P_CYAN, P_ORANGE, P_RED)
CHIP_Y = -1.87
DUCT_W = 0.09
DUCT_AIR_R = 0.03
STAIR_W = 0.4
HEAT_REACH = 0.3
BOX_GAP = 0.35
ETA_WRG = float(_example.ETA_WRG)
OUTDOOR_MEAN_C, OUTDOOR_AMP_K, OUTDOOR_PEAK_H = 23.5, 8.5, 15.0
ROOM_LIMIT_C = float(_example.THETA_I_SUMMER_C)
DEC_STATES = ((float(_example.THETA_E_SUMMER_C), float(_example.X_OUT_SUMMER_G_KG)), (48.0, 8.6), (24.0, 8.6), (18.0, 11.0))
STATION_X = (-4.1, -1.5, 0.95, 3.6)
PROFILE_BOTTOM, PROFILE_HEIGHT = -2.38, 0.85
ROOM_RESPONSE = {"bare": {"gain": 1.0, "tau_h": 2.0, "offset_k": 4.0}, "managed": {"gain": 0.5, "tau_h": 10.0, "offset_k": 1.0}}

# ⏩ The sorption wheel clip runs in real time at 12 revolutions per hour (5 minutes per turn): the scene plays it 30 times faster, one turn in 10 s.
WHEEL_TIMELAPSE = 30.0
# ⏩ The collector clip start-up takes 300 s of sun and pump; the scene plays it 60 times faster, the absorber settles within the regeneration step.
COLLECTOR_RATE = 60.0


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

def _person(house, x):
    """🧍 Standing thermal occupant at rest, feet on the ground-floor slab."""
    cast = "cooling-internal-gains-standing"
    unit = room_metre(house["storey_height"])
    return staffage_motion(cast, unit=unit, anchor=np.array([x, house["bottom_left"][1], 0.0]))


def _blind_set(house):
    """🪟 One ``window_blind`` per window at the house metre, raised (head box and rail only) until it is lowered."""
    metre = room_metre(house["storey_height"])
    blinds = [window_blind(win, metre) for win in house["windows"]]
    for blind in blinds:
        blind_lowering(blind, 0.0)
    return blinds


def _blinds(house):
    """🕶️ External Raffstore on the outer face of each window at the house metre — head box on the lintel, real lamella pitch, never stretched to the window."""
    metre = room_metre(house["storey_height"])
    return VGroup(*[window_blind(win, metre)["group"] for win in house["windows"]])


def _streams(streams, rt: float, *, speed: float = 0.85, waves: int = 3, radius: float = 0.065):
    """💨 Continuous particle streams for ``rt`` seconds at a steady ``speed`` in passes per second."""
    return flow_animation([(list(p), *c) for p, *c in streams], waves=waves, cycles=speed * rt, radius=radius)


def _sunlit(house, elevation: float):
    """🌤️ The house with each window reduced to the band through which a sun ray at ``elevation`` degrees passes: rays aimed at it cross the glass, never the parapet below the sill nor the tip of the eaves above."""
    slope, tip = float(np.tan(np.radians(elevation))), min(house["outer"], key=lambda p: float(p[0]))
    windows = []
    for w in house["windows"]:
        low = w["sill"] + slope * (float(house["x_l"]) - float(w["outer"])) + 0.03
        high = min(w["lintel"], float(tip[1]) - slope * (float(w["outer"]) - float(tip[0])) - EAVE_CLEAR)
        windows.append({**w, "sill": low, "lintel": high, "center": np.array([w["center"][0], (low + high) / 2, 0.0])})
    return {**house, "windows": windows}


def _heat_spots(person, occupants):
    """🌡️ Every heat source of the overview house: the standing person, the seated worker and her laptop, the reader."""
    worker, reader = occupants
    metre = float(worker.height) / 1.418
    anchor = np.array([float(worker.get_left()[0]) + 0.232 * metre, float(worker.get_bottom()[1]), 0.0])
    return [person.get_center() + UP * 0.25 * person.height, anchor + np.array([0.12, 1.25, 0.0]) * metre, anchor + np.array([0.8, 0.85, 0.0]) * metre, reader.get_center() + UP * 0.25 * reader.height]


def _ring_pulse(boxed):
    """🔲 Pulse a chip or the question by its border alone: the text keeps its colour and nothing grows into a neighbour."""
    width = float(boxed[0].get_stroke_width())
    return boxed[0].animate(rate_func=there_and_back).set_stroke(width=3.2 * width)


def _step_badge(number: int, at, color):
    """🔢 A numbered disc that marks the place of a group in the order of the strategy."""
    disc = Circle(radius=0.14, color=color, stroke_width=2, fill_color=color, fill_opacity=1.0).move_to(at)
    return VGroup(disc, Text(str(number), font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(disc))


def _ride(token, link, color):
    """🛤️ Move the token along one arrow only: it fades out where it stood, fades in at the arrow's start and runs to its tip, so it never crosses a text."""
    old = token.get("dot")
    token["dot"] = Dot(link.route[0], radius=0.1, color=color, fill_opacity=1.0)
    path = VMobject().set_points_as_corners(link.route)
    leave = [FadeOut(old, scale=0.5, run_time=0.25)] if old is not None else []
    return AnimationGroup(*leave, Succession(FadeIn(token["dot"], scale=0.5, run_time=0.25), MoveAlongPath(token["dot"], path, run_time=0.85)))


def _through(win, *, inward: bool = False, dy: float = 0.0):
    """➡️ Particle track through one opening of the section house — from the room out, or reversed from outside in; ``dy`` picks the upper or lower half of the opening."""
    x, y, k = win["outer"], win["center"][1], HOUSE_SCALE
    y = y + dy
    pts = [(x + 1.15 * k, y - 0.12 * k), (x + 0.35 * k, y - 0.04 * k), (x - 0.18 * k, y + 0.02 * k), (x - 1.15 * k, y + 0.16 * k)]
    if inward:
        pts = pts[::-1]
    return smooth_path([np.array([px, py, 0.0]) for px, py in pts])


def _garden_window(house):
    """🪟 A second ground-floor window in the right wall, the outlet of the cross ventilation; ``cut`` opens the wall behind the glyph."""
    west, wall = house["windows"][0], float(house["wall"])
    x = float(house["bottom_right"][0]) - wall / 2
    glyph = window_glyph(x, west["sill"], west["lintel"], depth=west["depth"], wall=wall, inward=-1, color=P_CYAN)
    emphasize_casement(glyph, color=P_CYAN)
    cut = Rectangle(width=wall + 0.03, height=west["lintel"] - west["sill"], stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([x, west["center"][1], 0.0])).set_z_index(3)
    house["group"].add(cut, glyph["group"])
    return glyph


def _stairwell(house):
    """🪜 The way up of the stack ventilation, left of the people: the stairwell opening in the slab and an open hatch in the left roof slope, both ``STAIR_W`` wide around the axis ``x``."""
    x, half = float(house["center"][0]) - 0.92 * HOUSE_SCALE, STAIR_W * HOUSE_SCALE / 2
    slab, eave, peak = house["level_1"], house["eave_left"], house["roof_peak"]
    roof_y = lambda px: float(eave[1] + (peak[1] - eave[1]) * (px - eave[0]) / (peak[0] - eave[0]))
    drop = 0.14 * HOUSE_SCALE
    void = dict(stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0)
    well = Rectangle(width=2 * half, height=slab.height + 0.03, **void).move_to(np.array([x, slab.get_center()[1], 0.0])).set_z_index(3)
    hatch = Polygon(*[np.array([px, roof_y(px) + dy, 0.0]) for px, dy in ((x - half, 0.05), (x + half, 0.05), (x + half, -drop - 0.03), (x - half, -drop - 0.03))], **void).set_z_index(6)
    hinge = np.array([x + half, roof_y(x + half) + 0.02, 0.0])
    flap = Line(hinge, hinge + 2.1 * half * np.array([-0.97, 0.22, 0.0]), color=P_CYAN, stroke_width=3.2).set_z_index(7)
    return {"group": VGroup(well, hatch, flap), "x": x, "half": half, "roof_y": roof_y(x)}


def _air_routes(house, garden, stairs):
    """🧭 The air paths of the four measures: in and out through one side, across the ground floor above the heads, and up the stairwell to the roof hatch."""
    low, high = house["windows"]
    floor, inner, face = float(house["bottom_left"][1]), float(house["x_l"]), float(garden["outer"])
    quarter = 0.24 * (low["lintel"] - low["sill"])
    path = lambda points: smooth_path([np.array([x, y, 0.0]) for x, y in points])
    outside, mid, x, roof = low["outer"] - 0.95 * HOUSE_SCALE, low["center"][1], stairs["x"], stairs["roof_y"]
    head_room = floor + 1.0 * HOUSE_SCALE
    cross = [path([(outside, mid + dy), (low["outer"], mid + 0.06 + dy), (inner + 0.7, head_room + dy), (float(house["center"][0]) + 0.6, head_room + dy), (float(garden["center"][0]) - 0.1, mid + 0.12 + dy), (face + 0.5, mid + 0.05 + dy)]) for dy in (-0.04, 0.04)]
    stack = [path([(outside, mid - 0.15 + dy), (low["outer"], mid - 0.12 + dy), (x - 0.12, mid - 0.02 + dy), (x + dy, mid + 0.45), (x + dy, float(house["level_1"].get_center()[1])), (x + dy, roof - 0.35), (x - 0.06 + dy, roof), (x - 0.5, roof + 0.02 + dy), (x - 1.0, roof + 0.1 + dy)]) for dy in (-0.05, 0.05)]
    return {"in": VGroup(*[_through(win, inward=True, dy=-quarter) for win in (low, high)]), "out": VGroup(*[_through(win, dy=quarter) for win in (low, high)]),
            "cross": VGroup(*cross), "stack": VGroup(*stack)}


def _back_chip(prefix: str, src: str | None = None):
    """🔗 Back-link chip in the Lüftung blue — names the chapter of the Lüftung video the tool is explained in."""
    parts = [body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=AIR)]
    if src:
        parts.append(math_label(src, size=LABEL_FONT_SIZE + 1, color=AIR))
    content = VGroup(*parts).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=AIR)

def _rows():
    """📶 The staircase of the strategy, one row per step: badge and name above a bar track whose fill is the cooling load still left after that step, a dashed ghost of what the step removed, the live percentage and the step's tag; row 0 is the load without any measure.

    The shares are schematic (``SHARES``); every ``fill`` and ``pct`` follows its ``tracker``, so the bar a step plays shrinks from the share before it to its own.
    """
    spec = ((None, tr("Cooling load without measures", "Kühllast ohne Maßnahmen"), tr("schematic", "schematisch")),
            ("1", tr("Envelope + sun shading", "Hülle + Sonnenschutz"), tr("load falls", "Last sinkt")),
            ("2", tr("Window · cross · night", "Fenster · Quer · Nacht"), tr("free cooling", "freie Kühlung")),
            ("3", tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), tr("planned path", "geplanter Weg")),
            ("4", tr("Active cooling system", "Aktive Kühlanlage"), tr("final measure", "letzte Maßnahme")))
    rows = []
    for i, ((idx, name, tag), y, color, badge_color) in enumerate(zip(spec, ROW_YS, ROW_COLORS, BADGE_COLORS)):
        tracker = ValueTracker(SHARES[max(0, i - 1)])
        head = Text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([ROW_X0 + (0.38 if idx is not None else 0.0), y + 0.4, 0.0]), aligned_edge=LEFT)
        badge = VGroup()
        if idx is not None:
            disc = Circle(radius=0.14, color=badge_color, stroke_width=2, fill_color=badge_color, fill_opacity=1.0).move_to(np.array([ROW_X0 + 0.14, y + 0.4, 0.0]))
            badge = VGroup(disc, Text(idx, font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(disc))
        track = Rectangle(width=ROW_LEN, height=ROW_BAR_H, color=P_WHITE, stroke_width=1.6, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([ROW_X0 + ROW_LEN / 2, y, 0.0]))
        ghost = VGroup()
        if i:
            lo, hi = SHARES[i] * ROW_LEN, SHARES[i - 1] * ROW_LEN
            ghost = DashedVMobject(Rectangle(width=hi - lo, height=ROW_BAR_H - 0.04, color=color, stroke_width=1.6), num_dashes=24).move_to(np.array([ROW_X0 + (lo + hi) / 2, y, 0.0]))
        fill = always_redraw(lambda t=tracker, y=y, c=color: Rectangle(width=max(1e-3, t.get_value() * ROW_LEN - 0.06), height=ROW_BAR_H - 0.06, stroke_width=0, fill_color=c, fill_opacity=0.9).move_to(
            np.array([ROW_X0 + 0.03 + max(1e-3, t.get_value() * ROW_LEN - 0.06) / 2, y, 0.0])))
        pct = math_readout(lambda t=tracker: rf"{label_number(round(t.get_value() * 100))}\,\%", np.array([ROW_X0 + ROW_LEN + 0.15, y - 0.08, 0.0]), size=LABEL_FONT_SIZE, color=color, edge="left")
        tag_text = Text(tag, font_size=LABEL_FONT_SIZE, color=color if i else PASTEL_GREY).move_to(np.array([ROW_X0 + ROW_LEN + 0.95, y, 0.0]), aligned_edge=LEFT)
        rows.append({"tracker": tracker, "static": VGroup(head, badge, track, ghost, tag_text), "live": VGroup(fill, pct), "fill": fill, "pct": pct,
                     "head": head, "tag": tag_text, "track": track, "y": y, "color": color})
    return rows


def _hrv(house):
    """🌀 Ventilation unit with heat recovery under the eaves of the right wall and its four air paths, each one duct of constant width: outdoor and exhaust air run straight through the façade, the supply duct leaves to the left and opens in both storeys, the extract duct collects the air of both storeys beside the right wall.

    Returns the unit cast, the ``runs`` (corner points of every duct), the ``supply`` and ``extract`` flow paths from end to end and the drawn ducts; the unit comes from the catalog (``shared-mvhr-normal``) at the house metre.
    """
    metre = room_metre(house["storey_height"])
    x_r, face, below = float(house["x_r"]), float(house["bottom_right"][0]), float(house["level_1"].get_bottom()[1]) - 0.17
    unit = staffage("shared-mvhr-normal", unit=metre, anchor=ORIGIN)
    centre = np.array([x_r - 0.38, float(house["top_right"][1]) - 0.38, 0.0])
    unit.move_to(centre).set_z_index(6)
    left, right, bottom = float(unit.get_left()[0]), float(unit.get_right()[0]), float(unit.get_bottom()[1])
    y_top, y_low, outside = centre[1] + 0.08, centre[1] - 0.08, face + 0.24
    x_riser, x_open = left - 0.95, left - 1.4
    unit_top = float(unit.get_top()[1])
    y_inlet = unit_top + 0.26
    runs = {
        "outdoor": [(outside, y_top), (right, y_top)],
        "exhaust": [(right, y_low), (outside, y_low)],
        "supply": [(left, y_top), (x_open, y_top)],
        "supply_riser": [(x_riser, y_top), (x_riser, below)],
        "extract": [(centre[0], below), (centre[0], bottom)],
        "extract_inlet": [(centre[0], y_inlet), (centre[0], unit_top)],
    }
    colors = {"outdoor": P_RED, "exhaust": P_ORANGE, "supply": P_CYAN, "supply_riser": P_CYAN, "extract": P_YELLOW, "extract_inlet": P_YELLOW}
    line = lambda points: VMobject().set_points_as_corners([np.array([x, y, 0.0]) for x, y in points])
    outer = VGroup(*[line(points).set_stroke(colors[key], width=100 * DUCT_W) for key, points in runs.items()])
    inner = VGroup(*[line(points).set_stroke(P_DEEP_DARK, width=60 * DUCT_W) for points in runs.values()])
    ducts = VGroup(outer, inner).set_z_index(5)
    supply = VGroup(line([(outside, y_top), (x_open - 0.2, y_top)]), line([(outside, y_top), (x_riser, y_top), (x_riser, below - 0.16)]))
    extract = VGroup(line([(centre[0], below - 0.12), (centre[0], y_low), (outside + 0.1, y_low)]), line([(centre[0], y_inlet + 0.05), (centre[0], y_low), (outside + 0.1, y_low)]))
    return {"unit": unit, "runs": runs, "supply": supply, "extract": extract, "bodies": ducts, "centre": unit.get_center()}


def _cooler(house):
    """🧊 Ceiling-hung cooling unit (catalog split indoor unit, front view) in the ground-floor room and the two cold air jets it blows to either side, falling towards the floor."""
    metre = room_metre(house["storey_height"])
    deck_bottom = float(house["level_1"].get_bottom()[1])
    unit = staffage("optimization-extrema-cooler", unit=metre, anchor=ORIGIN)
    unit.move_to(np.array([house["center"][0] - 0.5, deck_bottom - 0.03 - unit.height / 2, 0.0]))
    base = unit.get_bottom()
    jets = VGroup(*[smooth_path([base + RIGHT * 0.2 * side + DOWN * 0.02, base + np.array([0.45 * side, -0.18, 0.0]), base + np.array([0.75 * side, -0.55, 0.0]), base + np.array([0.9 * side, -1.0, 0.0])])
                    for side in (-1.0, 1.0)])
    return {"unit": unit, "jets": jets}


def _night_sky(house):
    """🌙 Moon and a handful of stars over the left of the house for the night purge; the stars keep to a strip above the roof line and left of the ridge."""
    rng = np.random.default_rng(11)
    moon = moon_glyph(np.array([-6.1, 1.5, 0.0])).scale(1.6)
    stars = VGroup(*[Dot(np.array([rng.uniform(-6.6, -1.2), rng.uniform(1.85, 2.45), 0.0]), radius=0.025, color=P_WHITE, fill_opacity=0.7) for _ in range(14)])
    return VGroup(moon, stars)


def moist_air_enthalpy(theta_c: float, x_g_kg: float) -> float:
    """💧 Specific enthalpy of moist air in kJ/kg dry air: ``1.006·θ + x·(2501 + 1.86·θ)`` with ``x`` in kg/kg — what the desiccant wheel and the evaporative cooler conserve."""
    return 1.006 * theta_c + x_g_kg / 1000.0 * (2501.0 + 1.86 * theta_c)


def _profile():
    """📉 Live air-state profile under the sorption plant: the temperature (orange) and the humidity ratio (blue) at the four stations — outdoor air, behind the wheel, behind the exchanger, behind the evaporative cooler — as dots joined by segments that appear station by station; the heights share the baseline and are scaled to °C (10-50) and g/kg (8-16).

    The wheel and the evaporative cooler move along constant enthalpy (``moist_air_enthalpy``), the exchanger along constant humidity.
    """
    t_at = lambda t: PROFILE_BOTTOM + (t - 10.0) / 40.0 * PROFILE_HEIGHT
    x_at = lambda x: PROFILE_BOTTOM + (x - 8.0) / 8.0 * 0.9 * PROFILE_HEIGHT
    pts_t = [np.array([x, t_at(t), 0.0]) for x, (t, _x) in zip(STATION_X, DEC_STATES)]
    pts_x = [np.array([x, x_at(xx), 0.0]) for x, (_t, xx) in zip(STATION_X, DEC_STATES)]
    reading = lambda i, name, value, unit, at, edge, color: math_label(rf"{name} = {label_number(value, 1 if value % 1 else 0)}\,\mathrm{{{unit}}}", at=at, size=LABEL_FONT_SIZE - 3, color=color, edge=edge)
    ends = [VGroup(reading(i, r"\theta", DEC_STATES[i][0], "°C", pts_t[i] + np.array([dx, dy_t, 0.0]), edge, P_ORANGE), reading(i, "x", DEC_STATES[i][1], "g/kg", pts_x[i] + np.array([dx, dy_x, 0.0]), edge, P_BLUE))
            for i, dx, dy_t, dy_x, edge in ((0, -0.16, -0.1, -0.02, "right"), (3, 0.16, -0.15, 0.04, "left"))]
    theta = [Line(a, b, color=P_ORANGE, stroke_width=2.4) for a, b in zip(pts_t[:-1], pts_t[1:])]
    humid = [Line(a, b, color=P_BLUE, stroke_width=2.4) for a, b in zip(pts_x[:-1], pts_x[1:])]
    dots_t = [Dot(p, radius=0.055, color=P_ORANGE) for p in pts_t]
    dots_x = [Dot(p, radius=0.055, color=P_BLUE) for p in pts_x]
    return {"start": ends[0], "end": ends[1], "theta": theta, "humid": humid, "dots_t": dots_t, "dots_x": dots_x,
            "group": VGroup(*ends, *theta, *humid, *dots_t, *dots_x), "pts_t": pts_t, "pts_x": pts_x}


def _outdoor_c(hours):
    """🌡️ Outdoor air temperature over a summer day in °C: a sine with mean ``OUTDOOR_MEAN_C``, amplitude ``OUTDOOR_AMP_K`` and its peak at ``OUTDOOR_PEAK_H`` — 32 °C at 15 h, 15 °C at 3 h."""
    return OUTDOOR_MEAN_C + OUTDOOR_AMP_K * np.sin(2 * np.pi * (np.asarray(hours, dtype=float) - OUTDOOR_PEAK_H + 6.0) / 24.0)


def _room_c(hours, kind: str):
    """🏠 Steady-state room temperature over the day for a first-order room: the outdoor swing damped by ``1 / sqrt(1 + (ωτ)²)`` and delayed by ``atan(ωτ) / ω`` — a light room with solar gains (``bare``) against a shaded, heavy room opened at night (``managed``)."""
    r = ROOM_RESPONSE[kind]
    omega = 2 * np.pi / 24.0
    damping = r["gain"] / np.sqrt(1 + (omega * r["tau_h"]) ** 2)
    delay = np.arctan(omega * r["tau_h"]) / omega
    return OUTDOOR_MEAN_C + r["offset_k"] + damping * OUTDOOR_AMP_K * np.sin(omega * (np.asarray(hours, dtype=float) - OUTDOOR_PEAK_H + 6.0 - delay))


def _cross_hours() -> tuple[float, float]:
    """⏱️ The two hours at which the outdoor air crosses the room limit: it is cooler than the room before the first and after the second."""
    phase = np.arcsin((ROOM_LIMIT_C - OUTDOOR_MEAN_C) / OUTDOOR_AMP_K)
    return (OUTDOOR_PEAK_H - 6.0 + 24.0 * phase / (2 * np.pi), OUTDOOR_PEAK_H - 6.0 + 24.0 * (np.pi - phase) / (2 * np.pi))


def _day_axes(left, bottom, width, height, y_range, title, ticks=(0, 6, 12, 18, 24)):
    """📈 Small day chart frame: axes, hour ticks with numbers, the room-limit dashed line and a title; returns the mapper ``at(hour, °C)`` and the static group."""
    y0, y1 = y_range
    at = lambda h, t: np.array([left + h / 24.0 * width, bottom + (t - y0) / (y1 - y0) * height, 0.0])
    axes = VGroup(Line(at(0, y0), at(24, y0), color=P_WHITE, stroke_width=1.6), Line(at(0, y0), at(0, y1), color=P_WHITE, stroke_width=1.6))
    marks = VGroup(*[Line(at(h, y0), at(h, y0) + DOWN * 0.05, color=P_WHITE, stroke_width=1.4) for h in ticks],
                   *[Text(str(h), font_size=LABEL_FONT_SIZE - 4, color=P_WHITE).move_to(at(h, y0) + DOWN * 0.17) for h in ticks])
    limit = DashedLine(at(0, ROOM_LIMIT_C), at(24, ROOM_LIMIT_C), color=P_GREEN, stroke_width=1.8, dash_length=0.07)
    limit_tag = Text(f"{label_number(ROOM_LIMIT_C)}", font_size=LABEL_FONT_SIZE - 3, color=P_GREEN).move_to(at(0, ROOM_LIMIT_C) + LEFT * 0.17)
    head = Text(title, font_size=LABEL_FONT_SIZE - 2, color=P_WHITE).move_to(np.array([left + width / 2, bottom + height + 0.2, 0.0]))
    unit = VGroup(Text("h", font_size=LABEL_FONT_SIZE - 4, color=PASTEL_GREY).move_to(at(24, y0) + DOWN * 0.17 + RIGHT * 0.34),
                  Text("°C", font_size=LABEL_FONT_SIZE - 4, color=PASTEL_GREY).move_to(at(0, y1) + LEFT * 0.2 + UP * 0.02))
    return at, VGroup(axes, marks, limit, limit_tag, head, unit)


def _fill_between(at, hours, values, level, color, above: bool):
    """🎨 Translucent polygon between a curve and the horizontal ``level``, over the stretches where the curve is above (``above``) or below it; one polygon per stretch."""
    out, run = VGroup(), []
    flags = (values > level) if above else (values < level)
    for h, v, ok in zip(hours, values, flags):
        if ok:
            run.append((h, v))
        elif run:
            out.add(_poly(at, run, level, color))
            run = []
    if run:
        out.add(_poly(at, run, level, color))
    return out


def _poly(at, run, level, color):
    """🖍️ One closed stretch of ``_fill_between``: the curve points followed by the level line back."""
    pts = [at(h, v) for h, v in run] + [at(run[-1][0], level), at(run[0][0], level)]
    return Polygon(*pts, stroke_width=0, fill_color=color, fill_opacity=0.28)


def _outdoor_chart():
    """🌤️ Day profile of the outdoor air against the room limit at the top left of the decision chart: cyan where the air is cooler than the room (open), orange where it is warmer (close and shade); ``cursor(hour)`` builds the moving marker for the question."""
    at, frame = _day_axes(-6.45, 1.26, 2.95, 1.0, (14, 34), tr("Outdoor air over the day", "Außenluft über den Tag"))
    hours = np.linspace(0, 24, 97)
    values = _outdoor_c(hours)
    curve = VMobject(color=P_YELLOW, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, values)])
    fills = VGroup(_fill_between(at, hours, values, ROOM_LIMIT_C, P_CYAN, above=False), _fill_between(at, hours, values, ROOM_LIMIT_C, P_ORANGE, above=True))

    def cursor(hour: ValueTracker):
        def build():
            h = hour.get_value()
            v = float(_outdoor_c(h))
            col = P_CYAN if v < ROOM_LIMIT_C else P_ORANGE
            return VGroup(Line(at(h, 14), at(h, v), color=col, stroke_width=1.6), Dot(at(h, v), radius=0.06, color=col))

        return always_redraw(build)

    return {"frame": frame, "curve": curve, "fills": fills, "cursor": cursor, "static": VGroup(frame, fills, curve), "at": at}


def _mass_chart():
    """🧱 Room temperature over the day without measures (red, light room with sun) and with shading, thermal mass and night ventilation (cyan): the damped and delayed swing stays at the limit while the bare room reaches 35 °C — the picture behind \"close, shade, let the mass buffer\"."""
    at, frame = _day_axes(3.7, 1.26, 2.6, 1.0, (20, 38), tr("Room temperature", "Raumtemperatur"))
    hours = np.linspace(0, 24, 97)
    bare = VMobject(color=P_RED, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, _room_c(hours, "bare"))])
    managed = VMobject(color=P_CYAN, stroke_width=2.6).set_points_smoothly([at(h, v) for h, v in zip(hours, _room_c(hours, "managed"))])
    legend = VGroup(Text(tr("without", "ohne"), font_size=LABEL_FONT_SIZE - 3, color=P_RED), Text(tr("shading + mass", "Verschattung + Masse"), font_size=LABEL_FONT_SIZE - 3, color=P_CYAN)).arrange(RIGHT, buff=0.25)
    legend.move_to(np.array([3.7 + 2.6 / 2, 0.84, 0.0]))
    return {"frame": frame, "bare": bare, "managed": managed, "legend": legend, "static": VGroup(frame, bare, managed, legend), "at": at}


#endregion


#region Beat1 – Load first: shrink cooling before moving air
class Beat1_LastZuerstSenken(Scene):
    NARRATION = [
        ("intro",
         "That is why we plan summer comfort architecturally first: we lower the load, then we ventilate, and technology comes last.",
         "Sommerkomfort planen wir deshalb zuerst architektonisch: Wir senken die Last, dann lüften wir, und die Technik kommt zuletzt."),
        ("envelope",
         "Let us start with the cooling load. An insulated, airtight envelope with external shading already takes away the largest share.",
         "Beginnen wir bei der Kühllast. Eine gedämmte, dichte Hülle mit außenliegendem Sonnenschutz nimmt schon den größten Anteil weg."),
        ("natural",
         "We ventilate the rest with the measures of the ventilation video, chapter 4: window, cross, stack and night ventilation.",
         "Den Rest lüften wir mit den Maßnahmen aus dem Lüftungsvideo: Fensterlüftung, Querlüftung, Auftriebslüftung und Nachtlüftung."),
        ("reserve",
         "After that we plan supply and extract air with heat recovery, just as in chapter 5.",
         "Danach planen wir Zuluft und Abluft mit Wärmerückgewinnung, so wie in Kapitel 5."),
        ("ducts",
         "Because open windows recover no heat. In a passive house the ducts are therefore the main route.",
         "Denn offene Fenster gewinnen keine Wärme zurück. Im Passivhaus sind die Kanäle darum der Hauptweg."),
        ("cooling",
         "Only what architecture and ventilation cannot manage needs an active cooling system in the end.",
         "Erst was Architektur und Lüftung nicht schaffen, braucht zuletzt eine aktive Kühlanlage."),
    ]
    TOPIC_ENDS = ("envelope", "ducts")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Reduce the load first, then ventilate", "Erst die Last senken, dann lüften"))
        din = _din_ref(_references.cite(("din-4108-2", "abschn8")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        hs = detail_house_windows(house_section(HOUSE_CENTER, scale=HOUSE_SCALE))
        lo_win, up_win = hs["windows"]
        garden = _garden_window(hs)
        ground = house_ground(hs, summer=True)
        haze = heat_haze(hs, left=-6.7, right=-5.5)
        air = house_interior(hs)
        air.set_fill(P_RED, opacity=0.22)
        person = _person(hs, HOUSE_CENTER[0] + PERSON_DX * HOUSE_SCALE)
        occupants = furnish_house(hs, occupants=HOUSE_OCCUPANTS_SUMMER)["group"]
        occupants[0].shift(LEFT * DESK_CLEAR)
        beams = sun_beams(_sunlit(hs, ELEV_SUMMER), ELEV_SUMMER, per_window=3, reach=SUN_REACH, hot=True)
        sun = sun_corona(beams["sun_c"], color=P_ORANGE, scale=0.45)
        blinds = _blind_set(hs)
        shade = VGroup(*[blind["group"] for blind in blinds])
        stops = sun_beams_stopped(beams, blinds)
        envelope = VMobject(color=P_PRIMARY, stroke_width=5, stroke_opacity=0.95).set_points_as_corners(hs["outer"]).set_z_index(5)
        warm_spots = _heat_spots(person, occupants)
        rows = _rows()
        load = [row["tracker"] for row in rows]

        def heat(rt):
            return [ripples(warm_spots, r_max=HEAT_REACH, color=P_ORANGE, cycles=max(1.0, rt / 1.4))]

        def sunny(rt):
            return [*heat(rt), sun_beams_pulses(beams, rt)]

        chip_nat = _back_chip(tr("← Ventilation · Chapter 4: Window · Cross · Stack · Night", "← Lüftung · Kapitel 4: Fenster · Quer · Auftrieb · Nacht"))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5: Supply/exhaust air · heat recovery", "← Lüftung · Kapitel 5: Zu-/Abluft · Wärmerückgewinnung"))
        for back_chip in (chip_nat, chip_mech):
            back_chip.scale(0.94).move_to(np.array([hs["bottom_right"][0] + 0.3 + back_chip.width / 2, CHIP_Y, 0.0]))

        self.add(air)
        self.play(Create(hs["group"]), FadeIn(ground), run_time=1.5)
        self.play(FadeIn(person), FadeIn(occupants), FadeIn(sun, scale=0.7), shine(beams, lag=0.15), FadeIn(beams["patches"]), FadeIn(haze), run_time=1.6)
        self.play(FadeIn(rows[0]["static"]), FadeIn(rows[0]["live"]), *sunny(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.5 + 1.6 + 0.8, during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "envelope"))
        heat_out = [np.array([b["head"].get_center()[0] - 0.05, w["center"][1], 0.0]) for b, w in zip(blinds, hs["windows"])]
        _until(self, 1.4, sunny)
        self.play(Create(envelope), FadeIn(rows[1]["static"]), FadeIn(rows[1]["live"]), *sunny(1.3), run_time=1.3)
        _until(self, 3.0, sunny)
        self.play(FadeIn(shade), run_time=0.3)
        self.add(beams["out"])
        self.play(
            lower_blinds(blinds, run_time=1.8), stage.transition("cooling.summer-strategy.shading.rays-to-blinds", source=beams["out"], target=stops), FadeOut(beams["in"]), FadeOut(beams["patches"]),
            ripples(heat_out, r_max=0.4, color=P_ORANGE, facing=PI, cycles=1.5),
            air.animate.set_fill(P_RED, opacity=0.12), *heat(1.8),
            run_time=1.8,
        )
        self.play(load[1].animate.set_value(SHARES[1]), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "envelope", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "natural"))
        night = _night_sky(hs)
        stairs = _stairwell(hs)
        routes = _air_routes(hs, garden, stairs)
        measures = (
            (1.1, [(routes["in"], P_CYAN, P_BLUE), (routes["out"], P_ORANGE, P_RED)]),
            (0.8, [(routes["cross"], P_CYAN, P_ORANGE)]),
            (0.9, [(routes["stack"], P_CYAN, P_RED)]),
            (1.1, [(routes["cross"], P_CYAN, P_ORANGE), (routes["stack"], P_CYAN, P_RED)]),
        )
        lanes = [VGroup(*[flow_guides(paths, start) for paths, start, _end in streams]) for _length, streams in measures]
        open_sashes = [window_opening(w, fraction=0.7).set_z_index(5) for w in hs["windows"]]
        garden_open = window_opening(garden, fraction=0.7).set_z_index(5)
        self.play(FadeIn(rows[2]["static"]), FadeIn(rows[2]["live"]), FadeIn(chip_nat), FadeOut(haze), *heat(0.8), run_time=0.8)
        _until(self, 2.6, heat)
        self.play(*[FadeOut(w["sash"]) for w in hs["windows"]], *[FadeIn(sash) for sash in open_sashes], *heat(0.7), run_time=0.7)
        steps = (
            [],
            [FadeOut(garden["sash"]), FadeIn(garden_open)],
            [FadeIn(stairs["group"])],
            [FadeOut(sun), FadeOut(stops), FadeIn(night), lower_blinds(blinds, run_time=1.1, raise_up=True), air.animate.set_fill(P_CYAN, opacity=0.08)],
        )
        for k, (extra, (length, streams)) in enumerate(zip(steps, measures)):
            if k == 0:
                _until(self, 3.4, heat)
            if k in (1, 2):
                self.play(FadeOut(lanes[k - 1]), *extra, run_time=0.25)
            self.play(*([FadeOut(lanes[k - 1])] if k == 3 else []), FadeIn(lanes[k]), *(extra if k == 3 else []), _streams(streams, length, speed=1.05, waves=4), *heat(length),
                      load[2].animate(rate_func=linear).set_value(interpolate(SHARES[1], SHARES[2], (k + 1) / len(measures))), run_time=length)

        def purge(rt):
            return [_streams(measures[-1][1], rt, speed=0.8, waves=4), *heat(rt)]

        hold_for(self, self.NARRATION, "natural", during=purge)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        hrv = _hrv(hs)
        wlabel = Text(tr(f"Heat recovery η = {label_number(ETA_WRG * 100)} %", f"Wärmerückgewinnung η = {label_number(ETA_WRG * 100)} %"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            np.array([hs["center"][0], hs["roof_peak"][1] + 0.55, 0.0]))
        wleader = Line(wlabel.get_corner(DR) + np.array([-0.5, -0.05, 0.0]), hrv["unit"].get_corner(UL) + np.array([0.03, 0.03, 0.0]), color=P_ORANGE, stroke_width=1.3, stroke_opacity=0.8)
        duct_flows = [(hrv["supply"], P_RED, P_CYAN), (hrv["extract"], P_YELLOW, P_ORANGE)]

        def ducts(rt):
            return [_streams(duct_flows, rt, speed=0.5, waves=6, radius=DUCT_AIR_R), *heat(rt)]

        crosses = VGroup(*[cross_mark(size=0.3).set_z_index(8).move_to(w["center"]) for w in (lo_win, up_win, garden)])
        self.play(FadeOut(night), FadeOut(lanes[-1]), FadeOut(stairs["group"]), *[FadeOut(sash) for sash in (*open_sashes, garden_open)], *[FadeIn(w["sash"]) for w in (*hs["windows"], garden)],
                  FadeIn(sun), lower_blinds(blinds, run_time=0.7), air.animate.set_fill(P_RED, opacity=0.08), run_time=0.7)
        self.play(FadeIn(hrv["unit"]), FadeIn(hrv["bodies"]), FadeIn(wlabel), Create(wleader), FadeIn(rows[3]["static"]), FadeIn(rows[3]["live"]), FadeIn(stops),
                  fade_through(stage.transition("cooling.summer-strategy.reserve.natural-to-mechanical-chip", source=chip_nat, target=chip_mech)), *heat(1.4), run_time=1.4)
        self.play(load[3].animate.set_value(SHARES[3]), *ducts(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "reserve", during=ducts)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ducts"))
        self.play(*[FadeIn(mark, scale=0.7) for mark in crosses], *ducts(0.8), run_time=0.8)
        _until(self, 3.6, ducts)
        self.play(ShowPassingFlash(hrv["supply"].copy().set_stroke(P_CYAN, width=5).set_z_index(7), time_width=0.5), ShowPassingFlash(hrv["extract"].copy().set_stroke(P_ORANGE, width=5).set_z_index(7), time_width=0.5), *ducts(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "ducts", during=ducts)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        cooler = _cooler(hs)
        badge = Circle(radius=0.14, color=BADGE_COLORS[4], stroke_width=2, fill_color=BADGE_COLORS[4], fill_opacity=1.0).move_to(cooler["unit"].get_right() + RIGHT * 0.22)
        clabel = VGroup(badge, Text("4", font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(badge))
        jet_flows = [(cooler["jets"], P_CYAN, P_BLUE)]

        def chill(rt):
            return [*ducts(rt)[:1], _streams(jet_flows, rt, speed=0.9, waves=3), *heat(rt)]

        _until(self, 2.4, ducts)
        self.play(FadeOut(wlabel), FadeOut(wleader), FadeIn(cooler["unit"]), FadeIn(clabel), FadeIn(rows[4]["static"]), FadeIn(rows[4]["live"]),
                  air.animate.set_fill(P_CYAN, opacity=0.05), *ducts(1.0), run_time=1.0)
        self.play(load[4].animate.set_value(SHARES[4]), *chill(1.2), run_time=1.2)
        self.play(Indicate(rows[4]["head"], color=P_RED, scale_factor=1.0), *chill(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "cooling", during=chill)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)

#endregion


#region Beat2 – Sorption-assisted cooling: engineering with material physics
class Beat2_SorptionsKuehlung(Scene):
    """🌞 Sorptionsgestützte Kühlung (DEC): Entfeuchten → Wärmetausch →
    Verdunsten, solar regeneriert — und die Hygiene ihrer feuchten Teile.

    https://de.wikipedia.org/wiki/Sorptionsgestützte_Klimatisierung
    """

    NARRATION = [
        ("intro",
         "A side note on this: sorption cooling is one of many methods. It dries the air, exchanges heat and evaporates water, without a chiller.",
         "Nebenbei: Sorptionskühlung ist eine unter vielen Methoden. Sie trocknet, tauscht Wärme und verdunstet Wasser, ohne Kältemaschine."),
        ("entfeuchten",
         "First the desiccant wheel dehumidifies the humid outdoor air. The sorption heat makes the dry air warmer at first.",
         "Zuerst entfeuchtet das Sorptionsrad die schwüle Außenluft. Die Sorptionswärme macht die trockene Luft dabei zunächst wärmer."),
        ("tauscher",
         "The plate heat exchanger passes this heat on to the extract air and so precools the dry air.",
         "Diese Wärme gibt der Plattenwärmetauscher an die Abluft ab und kühlt so die trockene Luft vor."),
        ("verdunsten",
         "Because the air is dry now, water may evaporate in it. This evaporative cooling lowers it to supply temperature.",
         "Weil die Luft jetzt trocken ist, darf in ihr Wasser verdunsten. Diese Verdunstungskühlung senkt sie auf Zulufttemperatur."),
        ("regeneration",
         "Finally solar heat regenerates the wheel: it drives the stored moisture out into the exhaust air. So the sun drives the cycle.",
         "Zuletzt regeneriert Solarwärme das Rad: Sie treibt die gespeicherte Feuchte in die Fortluft aus. So treibt die Sonne den Kreislauf an."),
        ("nachteil",
         "In the moist parts, however, germs can gather. That is why VDI 6022 asks for regular checks and cleaning.",
         "In den feuchten Teilen können sich aber Keime sammeln. Darum verlangt die VDI 6022 regelmäßige Kontrolle und Reinigung."),
    ]
    TOPIC_ENDS = ("intro", "regeneration")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Side note: sorption-assisted cooling (DEC)", "Nebenbemerkung: Sorptionsgestützte Kühlung (DEC)"))
        din = _din_ref(_references.cite(("vdi-6022-1", "hygiene")).replace(" · ", "\n", 1))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        aside = chip(tr("One of many methods", "Eine unter vielen Methoden"), P_YELLOW, font_size=LABEL_FONT_SIZE)
        aside.move_to(np.array([4.2, 2.35, 0.0]))
        self.play(FadeIn(caption), FadeIn(aside), run_time=0.3)

        y_sup, y_exh = 1.05, -0.25

        wheel_c = np.array([-2.9, 0.4, 0.0])
        wheel = fitted_staffage("cooling-summer-strategy-wheel", width=1.9, height=1.9, rate=0.0, loop=True).move_to(wheel_c)
        wheel_tag = Text(tr("Desiccant wheel", "Sorptionsrad"), font_size=LABEL_FONT_SIZE, color=P_ORANGE)
        wheel_tag.move_to(np.array([-3.1, -1.05, 0.0]))

        hx = fitted_staffage("cooling-summer-strategy-exchanger", width=1.5, height=1.9).move_to(np.array([-0.3, 0.4, 0.0])).set_z_index(-1)
        hx_tag = Text(tr("Plate heat\nexchanger", "Platten-\nwärmetauscher"), font_size=LABEL_FONT_SIZE, color=P_TEAL, line_spacing=0.8)
        hx_tag.move_to(np.array([0.05, -1.16, 0.0]))

        def _humidifier(pos):
            return fitted_staffage("cooling-summer-strategy-humidifier", width=0.9, height=1.05, rate=1.0, loop=True).move_to(pos)

        hum_sup = _humidifier(np.array([2.0, y_sup, 0.0]))
        hum_exh = _humidifier(np.array([2.0, y_exh, 0.0]))
        hum_tag = Text(tr("Evaporative\ncooling", "Verdunstungs-\nkühlung"), font_size=LABEL_FONT_SIZE, color=P_BLUE, line_spacing=0.8)
        hum_tag.move_to(np.array([2.9, -1.22, 0.0]))

        heater_c = np.array([-1.5, y_exh, 0.0])
        heater = fitted_staffage("cooling-summer-strategy-heater", width=0.72, height=1.05, rate=0.0).move_to(heater_c)

        sun = sun_glyph(np.array([-5.0, -1.62, 0.0])).scale(0.34)
        collector = fitted_staffage("cooling-summer-strategy-collector", width=1.6, height=0.75, rate=0.0).move_to(np.array([-3.6, -1.8, 0.0]))
        sun_rays = VGroup(*[
            Arrow(np.array([-4.72, -1.69 - 0.1 * k, 0.0]), np.array([-4.35, -1.88 - 0.1 * k, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=2.4, max_tip_length_to_length_ratio=0.3)
            for k in (0, 1)
        ])
        solar_flow = smooth_path([collector.get_corner(UR) + LEFT * 0.1 + DOWN * 0.05, np.array([-2.35, -1.8, 0.0]), np.array([-2.04, -1.3, 0.0]), np.array([-2.0, -0.85, 0.0]),
                                  heater.get_left() + np.array([-0.03, -0.3, 0.0])])
        solar_duct = flow_guides(VGroup(solar_flow), P_YELLOW, opacity=0.5)
        collector_tag = Text(tr("Solar collector", "Solarkollektor"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        collector_tag.next_to(collector, DOWN, buff=0.08)
        solar_tag = Text(tr("Solar heat → heating coil", "Solarwärme → Heizregister"), font_size=LABEL_FONT_SIZE, color=P_YELLOW)
        solar_tag.move_to(np.array([0.0, -2.3, 0.0]))
        regen_read = math_label(r"70\,\mathrm{°C}", at=np.array([-1.5, 0.58, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        profile = _profile()
        heater_tag = Text(tr("Heating\ncoil", "Heiz-\nregister"), font_size=LABEL_FONT_SIZE - 2, color=P_RED, line_spacing=0.7).move_to(np.array([-1.42, -1.13, 0.0]))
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
        x_reads = VGroup(*[math_label(rf"{label_number(x_value, 1 if x_value % 1 else 0)}\,\mathrm{{g/kg}}", at=np.array([x - (0.45 if i == 0 else 0.0), y_sup + 0.28, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_BLUE)
                           for i, (x, (_t, x_value)) in enumerate(zip(STATION_X, DEC_STATES))])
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
            FadeIn(heater), FadeIn(heater_tag),
            Create(flow_guides(VGroup(*sup_seg1, *sup_seg2, *sup_seg3), P_CYAN, opacity=0.2)),
            Create(flow_guides(VGroup(*exh_seg1, *exh_seg2, *exh_seg3), P_TEAL, opacity=0.2)),
            FadeIn(end_tags[0]), FadeIn(end_tags[2]),
            run_time=2.6,
        )
        used = BEAT_SUBTITLE_FADE + 0.3 + 2.6
        for second, devices, tag, color in ((3.9, wheel, wheel_tag, P_ORANGE), (4.8, hx, hx_tag, P_TEAL), (5.8, VGroup(hum_sup, hum_exh), hum_tag, P_BLUE)):
            self.wait(max(0.05, second - used))
            ring = SurroundingRectangle(devices, buff=(0.1, 0.04), color=color, stroke_width=3).set_z_index(8)
            self.play(ShowPassingFlash(ring, time_width=1.6), Indicate(tag, color=P_WHITE, scale_factor=1.0), run_time=0.9)
            used = max(used + 0.05, second) + 0.9
        hold_for(self, self.NARRATION, "intro", used=used)

        def _spin(run_time):
            wheel.rate = WHEEL_TIMELAPSE
            return Wait(run_time)

        running = []

        def dec(rt):
            return [_streams(running, rt, speed=0.75, waves=5), _spin(rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "entfeuchten"))
        self.play(FadeIn(t_reads[0]), FadeIn(x_reads[0]), FadeIn(profile["start"]), FadeIn(profile["dots_t"][0]), FadeIn(profile["dots_x"][0]), run_time=0.4)
        running.append((sup_seg1, P_ORANGE, P_RED))
        self.play(*dec(2.6), run_time=2.6)
        _until(self, 4.4, dec)
        self.play(FadeIn(t_reads[1]), FadeIn(x_reads[1]), Create(profile["theta"][0]), Create(profile["humid"][0]), FadeIn(profile["dots_t"][1]), FadeIn(profile["dots_x"][1]), *dec(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "entfeuchten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "tauscher"))
        heat_down = VGroup(*[
            Arrow(np.array([x, y_sup - 0.25, 0.0]), np.array([x, y_exh + 0.25, 0.0]),
                  buff=0, color=P_YELLOW, stroke_width=3, max_tip_length_to_length_ratio=0.3)
            for x in (-0.8, -0.3, 0.2)
        ])
        running.append((sup_seg2, P_RED, P_YELLOW))
        _until(self, 0.9, dec)
        self.play(LaggedStart(*[GrowArrow(a) for a in heat_down], lag_ratio=0.3), *dec(2.4), run_time=2.4)
        self.play(FadeIn(t_reads[2]), FadeIn(x_reads[2]), Create(profile["theta"][1]), Create(profile["humid"][1]), FadeIn(profile["dots_t"][2]), FadeIn(profile["dots_x"][2]), *dec(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "tauscher", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "verdunsten"))
        running.append((sup_seg3, P_YELLOW, P_CYAN))
        _until(self, 1.2, dec)
        self.play(ShowPassingFlash(sup_seg3.copy().set_stroke(P_BLUE, width=5), time_width=0.5), *dec(2.4), run_time=2.4)
        _until(self, 4.4, dec)
        self.play(FadeIn(t_reads[3]), FadeIn(x_reads[3]), FadeIn(end_tags[1]), Create(profile["theta"][2]), Create(profile["humid"][2]), FadeIn(profile["dots_t"][3]), FadeIn(profile["end"]), FadeIn(profile["dots_x"][3]), *dec(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "verdunsten", during=dec)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "regeneration"))
        heater.rate = 3.0
        collector.rate = COLLECTOR_RATE
        self.play(FadeOut(profile["group"]), *dec(0.4), run_time=0.4)
        self.play(FadeIn(sun, scale=0.7), FadeIn(sun_rays), FadeIn(collector), FadeIn(collector_tag), *dec(0.8), run_time=0.8)
        running.append(([solar_flow], P_YELLOW, P_ORANGE))
        self.play(Create(solar_duct), FadeIn(solar_tag), *dec(1.4), run_time=1.4)
        running.extend([(exh_seg1, P_TEAL, P_BLUE), (exh_seg2, P_BLUE, P_ORANGE), (exh_seg3, P_ORANGE, P_RED)])
        self.play(ripples([heater.get_center()], r_max=0.6, color=P_RED, cycles=1.0), FadeIn(regen_read), *dec(1.6), run_time=1.6)
        self.play(FadeIn(end_tags[3]), *dec(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "regeneration", during=dec)

        def _microbe(pos, color):
            return VGroup(_manim_module.icon_glyph("microbe", color=color, width=0.3)).move_to(pos)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "nachteil"))
        strip_y, slot = -2.04, 0.55
        panel = Rectangle(
            width=10.0, height=0.82,
            color=P_BLUE, stroke_width=_theme_module.CHROME_BORDER, fill_color=_theme_module.CHROME_FILL, fill_opacity=0.94,
        ).move_to(np.array([0.0, strip_y, 0.0]))
        place_tag = Text(tr("moist parts:", "feuchte Teile:"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(np.array([-4.75, strip_y, 0.0]), aligned_edge=LEFT)
        germs = VGroup(*[_microbe([-2.4 + i * slot, strip_y, 0.0], P_TEAL) for i in range(6)])
        duty = Text(tr("VDI 6022: check regularly\nand clean", "VDI 6022: regelmäßig prüfen\nund reinigen"),
                    font_size=LABEL_FONT_SIZE, color=P_CYAN, line_spacing=0.8).move_to(np.array([2.9, strip_y, 0.0]))
        wiper = Line(DOWN * 0.3, UP * 0.3, color=P_CYAN, stroke_width=4).move_to(np.array([germs.get_left()[0] - 0.25, strip_y, 0.0]))
        way = germs.width + 0.5
        running[:] = [stream for stream in running if stream[0] != [solar_flow]]
        self.play(FadeOut(solar_all), *dec(0.4), run_time=0.4)
        self.play(FadeIn(panel), *dec(0.6), run_time=0.6)
        _until(self, 1.9, dec)
        moist = [SurroundingRectangle(hum, buff=(0.1, 0.04), color=P_BLUE, stroke_width=3).set_z_index(8) for hum in (hum_sup, hum_exh)]
        self.play(FadeIn(place_tag), *[Create(ring) for ring in moist], *dec(0.8), run_time=0.8)
        self.play(LaggedStart(*[FadeIn(germ, scale=0.5) for germ in germs], lag_ratio=0.35), *dec(1.8), run_time=1.8)
        _until(self, 5.2, dec)
        self.play(FadeIn(duty), *dec(0.8), run_time=0.8)
        self.play(FadeIn(wiper), *dec(0.3), run_time=0.3)
        self.play(LaggedStart(*[Indicate(germ, color=P_ORANGE, scale_factor=1.15) for germ in germs], lag_ratio=0.2), *dec(1.4), run_time=1.4)
        self.play(wiper.animate(rate_func=linear).shift(RIGHT * way),
                  LaggedStart(*[FadeOut(germ, run_time=0.25) for germ in germs], lag_ratio=0.8), *dec(1.4), run_time=1.4)
        clean = Text(tr("clean", "sauber"), font_size=LABEL_FONT_SIZE, color=P_TEAL).next_to(place_tag, RIGHT, buff=0.2)
        self.play(FadeOut(wiper), FadeIn(clean), *[FadeOut(ring) for ring in moist], *dec(0.4), run_time=0.4)
        hold_for(self, self.NARRATION, "nachteil", during=dec)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – The operating rule: natural first, machines last
class Beat3_KomfortStrategie(Scene):
    NARRATION = [
        ("intro",
         "All these control variables now become an operating rule that we can follow every day.",
         "Aus all diesen Stellgrößen wird nun eine Betriebsregel, der wir jeden Tag folgen können."),
        ("question",
         "It always starts with the same question: is the outdoor air cooler than the room?",
         "Am Anfang steht immer dieselbe Frage: Ist die Außenluft kühler als der Raum?"),
        ("yes",
         "If yes, we ventilate naturally as in chapter 4: we choose opening and path, cross or stack, and outdoor air carries the heat away.",
         "Wenn ja, lüften wir natürlich, wie in Kapitel 4: Wir wählen Öffnung und Weg, quer oder mit Auftrieb, und Außenluft trägt die Wärme ab."),
        ("no",
         "If not, we close and shade. The thermal mass buffers the heat until the night window opens again.",
         "Wenn nein, schließen und verschatten wir. Die Speichermasse puffert die Wärme, bis das Nachtfenster wieder aufgeht."),
        ("reserve",
         "Only what we cannot manage this way goes to supply and extract air with heat recovery from chapter 5 on ventilation.",
         "Nur was wir damit nicht schaffen, geht an Zuluft und Abluft mit Wärmerückgewinnung aus Kapitel 5 der Lüftung."),
        ("cooling",
         "If that is not enough either, we plan an active cooling system as the last measure.",
         "Reicht auch das nicht, planen wir als letzte Maßnahme eine aktive Kühlanlage."),
        ("close",
         "So the order always stays the same: architecture first, outdoor air next, active cooling last.",
         "So bleibt die Reihenfolge immer gleich: Architektur zuerst, Außenluft danach, aktive Kühlung zuletzt."),
    ]
    TOPIC_ENDS = ("no", "close")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Strategy: free cooling first", "Strategie: freie Kühlung zuerst"))
        din = _din_ref(_references.cite(("din-en-16798-1", "kategorien")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        start = chip(tr("Summer day", "Sommertag"), P_WHITE).move_to(np.array([0.0, 2.42, 0.0]))
        diamond = Polygon(np.array([0.0, 0.75, 0.0]), np.array([2.4, 0.0, 0.0]), np.array([0.0, -0.75, 0.0]), np.array([-2.4, 0.0, 0.0]), color=P_YELLOW, stroke_width=2.2)
        q_text = Text(tr("Outdoor air cooler\nthan the room?", "Außenluft kühler\nals der Raum?"), font_size=LABEL_FONT_SIZE, color=P_YELLOW, line_spacing=0.7).move_to(diamond.get_center())
        question = VGroup(diamond, q_text).move_to(np.array([0.0, 1.1, 0.0]))

        branch_x, box_y, sub_y, row_y = 3.95, 0.0, -0.79, -1.72
        yes_box = chip(tr("Ventilate naturally", "Natürlich lüften"), P_CYAN).move_to(np.array([-branch_x, box_y, 0.0]))
        yes_sub = chip(tr("Opening · air path · schedule", "Öffnung · Luftweg · Zeitplan"), P_PRIMARY, font_size=LABEL_FONT_SIZE).move_to(np.array([-branch_x, sub_y, 0.0]))
        no_box = chip(tr("Close + shade", "Schließen + verschatten"), P_ORANGE).move_to(np.array([branch_x, box_y, 0.0]))
        no_sub = chip(tr("Thermal mass buffers", "Speichermasse puffert"), P_PRIMARY, font_size=LABEL_FONT_SIZE).move_to(np.array([branch_x, sub_y, 0.0]))
        mech = chip(tr("Supply/exhaust air with heat recovery", "Zu-/Abluft mit Wärmerückgewinnung"), P_ORANGE)
        cool = chip(tr("Active cooling system", "Aktive Kühlanlage"), P_RED)
        goal = chip(tr("Comfort", "Komfort"), P_GREEN)
        VGroup(mech, cool, goal).arrange(RIGHT, buff=2 * BOX_GAP).move_to(np.array([0.0, row_y, 0.0]))

        def _link(points, color=P_WHITE):
            """➡️ Arrow along ``points``: straight runs before the last corner, a tip on the last one; ``route`` keeps the corners for the token."""
            points = [np.array(p, dtype=float) for p in points]
            points[0] = points[0] + 0.04 * normalize(points[1] - points[0])
            points[-1] = points[-1] - 0.04 * normalize(points[-1] - points[-2])
            heading = normalize(points[-1] - points[-2])
            back, side = points[-1] - 0.14 * heading, 0.075 * np.array([-heading[1], heading[0], 0.0])
            arrow = VGroup(VMobject(color=color, stroke_width=3).set_points_as_corners([*points[:-1], back]),
                           Polygon(points[-1], back + side, back - side, stroke_width=0, fill_color=color, fill_opacity=1.0))
            arrow.route = points
            return arrow

        lane_y = (float(no_sub.get_bottom()[1]) + float(mech.get_top()[1])) / 2
        join_x = float(mech.get_right()[0]) - 0.6
        links = VGroup(
            _link([start.get_bottom(), diamond.get_top()]),
            _link([diamond.get_left(), yes_box.get_top()], P_CYAN),
            _link([diamond.get_right(), no_box.get_top()], P_ORANGE),
            _link([yes_box.get_bottom(), yes_sub.get_top()], P_CYAN),
            _link([no_box.get_bottom(), no_sub.get_top()], P_ORANGE),
            _link([yes_sub.get_bottom(), np.array([-branch_x, mech.get_top()[1], 0.0])], P_PRIMARY),
            _link([no_sub.get_bottom(), np.array([branch_x, lane_y, 0.0]), np.array([join_x, lane_y, 0.0]), np.array([join_x, mech.get_top()[1], 0.0])], P_PRIMARY),
            _link([mech.get_right(), cool.get_left()], P_ORANGE),
            _link([cool.get_right(), goal.get_left()], P_GREEN),
        )
        yes_lbl = Text(tr("yes", "ja"), font_size=LABEL_FONT_SIZE, color=P_CYAN).next_to(links[1].get_center(), DR, buff=0.12)
        no_lbl = Text(tr("no", "nein"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(links[2].get_center(), DL, buff=0.12)
        token = {}

        day = _outdoor_chart()
        mass = _mass_chart()
        hour = ValueTracker(0.0)
        cursor = day["cursor"](hour)
        first_cross, second_cross = _cross_hours()
        chip_nat = _back_chip(tr("← Ventilation · Chapter 4", "← Lüftung · Kapitel 4")).move_to(np.array([0.0, sub_y, 0.0]))
        chip_mech = _back_chip(tr("← Ventilation · Chapter 5", "← Lüftung · Kapitel 5")).move_to(np.array([0.0, sub_y, 0.0]))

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
        self.play(FadeIn(day["static"]), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.2 + 2.6 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "question"))
        self.play(FadeIn(cursor), _ride(token, links[0], P_YELLOW), run_time=1.1)
        self.play(_ring_pulse(question), hour.animate(rate_func=linear).set_value(5.0), run_time=1.2)
        hold_for(self, self.NARRATION, "question", used=1.1 + 1.2 + 0.35, during=lambda rt: [hour.animate(rate_func=linear).set_value(24.0)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "yes"))
        self.play(
            _ride(token, links[1], P_CYAN), _ring_pulse(yes_box),
            *dim_chip(no_box, 0.3), *dim_chip(no_sub, 0.3),
            FadeIn(chip_nat), hour.animate.set_value((first_cross + 0.0) / 2 + 0.0),
            run_time=1.2,
        )
        _until(self, 3.9)
        self.play(_ride(token, links[3], P_CYAN), _ring_pulse(yes_sub), run_time=1.5)
        hold_for(self, self.NARRATION, "yes")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "no"))
        self.play(
            *dim_chip(no_box, 1.0), *dim_chip(no_sub, 1.0),
            _ride(token, links[2], P_ORANGE), hour.animate.set_value(15.0),
            run_time=0.9,
        )
        self.play(_ring_pulse(no_box), run_time=1.2)
        _until(self, 2.5)
        self.play(FadeIn(mass["static"]), run_time=0.8)
        self.play(_ride(token, links[4], P_ORANGE), _ring_pulse(no_sub), run_time=1.4)
        hold_for(self, self.NARRATION, "no", during=lambda rt: [hour.animate(rate_func=linear).set_value(22.0)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "reserve"))
        self.play(FadeOut(chip_nat), run_time=0.3)
        _until(self, 1.6)
        self.play(_ride(token, links[6], P_ORANGE), _ring_pulse(mech), FadeIn(chip_mech), run_time=1.6)
        _until(self, 4.3)
        self.play(_ring_pulse(chip_mech), run_time=1.0)
        hold_for(self, self.NARRATION, "reserve")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "cooling"))
        self.play(_ring_pulse(mech), run_time=1.0)
        _until(self, 2.0)
        self.play(_ride(token, links[7], P_RED), _ring_pulse(cool), run_time=1.4)
        hold_for(self, self.NARRATION, "cooling")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "close"))
        self.play(
            _ride(token, links[8], P_GREEN), _ring_pulse(goal),
            run_time=1.2,
        )
        self.play(FadeOut(token["dot"]), *[dim for box in (yes_box, yes_sub, no_box, no_sub, mech, cool, goal) for dim in dim_chip(box, 0.3)], run_time=0.4)
        order = (
            (2.0, (no_box, no_sub), _step_badge(1, no_box.get_left() + LEFT * 0.27, P_ORANGE)),
            (3.3, (yes_box, yes_sub, mech), _step_badge(2, yes_box.get_left() + LEFT * 0.27, P_CYAN)),
            (4.6, (cool,), _step_badge(3, cool.get_bottom() + DOWN * 0.22, P_RED)),
        )
        for second, group, badge in order:
            _until(self, second)
            self.play(*[dim for box in group for dim in dim_chip(box, 1.0)], FadeIn(badge, scale=0.6), run_time=0.35)
            self.play(*[_ring_pulse(box) for box in group], run_time=0.8)
        self.play(*dim_chip(goal, 1.0), run_time=0.3)
        hold_for(self, self.NARRATION, "close")
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
