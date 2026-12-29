"""🔥 Heating — Interne Wärmegewinne.

Built on the generate-manim-tutorial template:
fixed type scale, typeset ``math_panel`` formulas with units, German ``caption_bar``
subtitles, and ``hold_for`` timing.

Beat 1 draws a snowed-in winter house with catalog staffage at its own metre; Beats 2 to 5 share one
furnished 5 m office section (window wall, seated worker, tower server, pendant lamp, bookshelf) so the
three internal sources build one balance bar, and Beat 5 turns the same office into its 5 m × 4 m plan.
Heat keeps moving while a subtitle is read — ripples for long-wave heat, particles for air and electricity,
pulses for light.
https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html
"""

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))


import numpy as np
from manim import *


_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
SUBTITLE_FONT_SIZE = _manim_module.SUBTITLE_FONT_SIZE
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
furnish = _manim_module.furnish
P_PRIMARY = _manim_module.P_PRIMARY
PASTEL_PINK = _manim_module.PASTEL_PINK
PASTEL_WHITE = _manim_module.PASTEL_WHITE
PASTEL_CYAN = _manim_module.PASTEL_CYAN
PASTEL_ORANGE = _manim_module.PASTEL_ORANGE
PASTEL_YELLOW = _manim_module.PASTEL_YELLOW
PASTEL_RED = _manim_module.PASTEL_RED
PASTEL_BLUE = _manim_module.PASTEL_BLUE
PASTEL_GREEN = _manim_module.PASTEL_GREEN
highlight_param = _manim_module.highlight_param
dim_arrow = _manim_module.dim_arrow
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
place_math = _manim_module.place_math
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
load_vo_timing = _manim_module.load_vo_timing
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)
watt_anchor = _manim_module.watt_anchor
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
label_number = _manim_module.label_number
house_section = _manim_module.house_section
section_material = _manim_module.section_material


def room_section(center, *, w, h, **kwargs):
    """🏠 Heating room with real wall thickness and the established 0.26 slabs."""
    return _manim_module.real_room_section(center, w=w, h=h, slab=0.26, **kwargs)

staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
moon_glyph = _manim_module.moon_glyph
thermometer_glyph = _manim_module.thermometer_glyph
ripples = _manim_module.ripples
smooth_path = _manim_module.smooth_path
flow_animation = _manim_module.flow_animation
flow_guides = _manim_module.flow_guides
pulse_flashes = _manim_module.pulse_flashes
in_place = _manim_module.in_place

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent topic title — Write once on Beat1, self.add() on later beats.
TITLE_DE = "Interne Wärmegewinne"

COLOR_PEOPLE = PASTEL_PINK
COLOR_EQUIP = PASTEL_CYAN
COLOR_LIGHT = PASTEL_YELLOW
COLOR_HEAT = PASTEL_ORANGE

# Default formula_panel edge_buff is 1.7 — keep clear of a two-line caption_bar.
FORMULA_EDGE_BUFF = 1.85

# Example office occupancy (DIN V 18599-10 style point loads) — one source per beat.
DESK_SURFACE_M = 0.72
SERVER_WARM_RATE = 30.0
LAMP_WARM_RATE = 12.0
PHI_P_W = 80.0
PHI_E_LAPTOP_W, PHI_E_DEVICE_W = 60.0, 90.0
PHI_E_W = PHI_E_LAPTOP_W + PHI_E_DEVICE_W
PHI_L_W = 60.0
PHI_INT_W = PHI_P_W + PHI_E_W + PHI_L_W
PHI_P_TOTAL_W = 120.0
ROOM_W_M, ROOM_D_M = 5.0, 4.0


#region Shared

#region Physical Fundamentals stage
def _cycles(run_time: float, period: float = 1.3) -> int:
    """🔁 Whole loops for a looping animation, so particles continue seamlessly into the next play."""
    return max(1, round(run_time / period))


def _spot(group, fx: float, fy: float):
    """📍 Point at fractions of a figure's bounding box — where its heat leaves."""
    return np.array([group.get_left()[0] + fx * group.width, group.get_bottom()[1] + fy * group.height, 0.0])


def _worker(anchor, unit: float):
    """🧑‍💻 Handcrafted seated office worker typing, in the animated thermal view, with the points heat leaves from."""
    group = staffage_motion("heating-internal-gains-office-worker", unit=unit, anchor=anchor)
    return {"group": group, "chest": _spot(group, 0.45, 0.62), "head": group.get_top(), "lap": _spot(group, 0.72, 0.62)}


def _plume(top, ceiling_y: float, *, spread: float = 0.08):
    """♨️ Two warm-air tracks rising off a head or a warm patch up toward the ceiling."""
    top = np.array(top, dtype=float)
    return [smooth_path([top + UP * 0.06 + RIGHT * dx, top + UP * 0.4 + RIGHT * (0.12 + dx),
                         top + UP * 0.8 + LEFT * (0.05 - dx), np.array([top[0] + 0.1 + dx, ceiling_y, 0.0])])
            for dx in (-spread, spread)]


def _light_rays(bulb, floor_y: float, dxs, *, color=COLOR_LIGHT):
    """💡 Straight light rays from a bulb down to the lit floor."""
    bulb = np.array(bulb, dtype=float)
    return VGroup(*[Line(bulb, np.array([bulb[0] + dx, floor_y, 0.0]), color=color, stroke_width=1.8,
                         stroke_opacity=0.6) for dx in dxs])


def _ray_paths(rays):
    """🛤️ Corner lists of each ray for ``pulse_flashes``."""
    return [[r.get_start(), r.get_end()] for r in rays]


def _twinkle(stars, run_time: float):
    """✨ Stars dim and brighten at their own pace, starting and ending fully lit."""
    rates = [1 + (i * 2) % 3 for i in range(len(stars))]
    turns = max(1, round(run_time / 2.4))

    def update(group, alpha):
        for star, rate in zip(group, rates):
            star.set_fill(opacity=0.9 - 0.6 * np.sin(PI * alpha * rate * turns) ** 2)

    return UpdateFromAlphaFunc(stars, update)


def _tag(text: str, color, at, anchors):
    """🏷️ Label with a thin leader and an anchor dot per source it names, in the source colour; each leader leaves the label where it faces its source."""
    label = Text(text, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([*at, 0.0][:3], dtype=float))
    half = np.array([label.width, label.height, 0.0]) / 2 + 0.07
    starts = [label.get_center() + np.clip(np.array(a, dtype=float) - label.get_center(), -half, half) for a in anchors]
    leaders = VGroup(*[Line(s, np.array(a, dtype=float), color=color, stroke_width=1.4, stroke_opacity=0.65) for s, a in zip(starts, anchors)])
    dots = VGroup(*[Dot(np.array(a, dtype=float), radius=0.035, color=color) for a in anchors])
    return VGroup(label, leaders, dots)
#endregion


#region Typeset symbols
def _q_dot(sub: str) -> str:
    """🔣 LaTeX source of an internal-gain load Q̇_i with an upright index (p, e, l; ``int`` is the sum Q̇_i)."""
    return r"\dot{Q}_{\mathrm{i}}" if sub == "int" else rf"\dot{{Q}}_{{\mathrm{{i,{sub}}}}}"


def _watts(sub: str, tracker) -> str:
    """⚡ Live ``Q̇_i,x = … W`` source read from a tracker."""
    return rf"{_q_dot(sub)} = {label_number(tracker.get_value())}\,\mathrm{{W}}"


def _sum_parts(keys, *, lead=None):
    """🧮 Panel parts ``[lead =] Q̇_i,p + Q̇_i,e + …  [Q̇_i] = W`` for ``math_panel``."""
    colors = {"p": COLOR_PEOPLE, "e": COLOR_EQUIP, "l": COLOR_LIGHT, "int": PASTEL_WHITE}
    parts = [(f"phi_{lead}", _q_dot(lead), colors[lead]), (None, "=", PASTEL_WHITE)] if lead else []
    for i, k in enumerate(keys):
        if i:
            parts.append((None, "+", PASTEL_WHITE))
        parts.append((f"phi_{k}", _q_dot(k), colors[k]))
    parts.append((None, r"\quad[\dot{Q}_{\mathrm{i}}] = \mathrm{W}", PASTEL_WHITE))
    return parts
#endregion

#region Live readouts
_cache = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🗃️cache.🐍️")
_READOUT_CACHE = _cache.BoundedCache("heating.readout", max_entries=256, max_bytes=16 << 20, sizeof=_cache.mobject_bytes)


def _live(fn, at, *, size=None, color=PASTEL_WHITE, edge="left"):
    """📟 ``math_readout`` that reuses the typeset box while ``fn()`` returns the same source.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.mobject_update_utils.html
    """
    def build():
        source = fn()
        label = _READOUT_CACHE.get_or_build(_cache.scoped_key("heating.readout", source, size, color), lambda: math_label(source, size=size, color=color))
        return place_math(label.copy(), np.array(at() if callable(at) else at, dtype=float), edge)

    return always_redraw(build)
#endregion



def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Same size, colour, opacity and corner as ``_din_ref`` in the other Heating
    modules. Internal gains are tabulated in DIN V 18599-10, so every beat that
    does not already print that standard in its diagram footnotes it here.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region The office section shared by Beat2 to Beat5
OFFICE_H = 3.3
OFFICE_METRE = room_metre(OFFICE_H)
OFFICE_C = np.array([-1.95, 0.90, 0.0])
OFFICE_FLOOR_Y = float(OFFICE_C[1] - OFFICE_H / 2)
OFFICE_M = {"worker": 1.0, "box": 2.3, "server": 2.75, "lamp": 3.54, "shelf": 5.0}
STACK_X, STACK_W = 3.35, 0.9
STACK_UNIT = 2.9 / PHI_INT_W


def _office():
    """🏢 The 5 m wide heating office in section: window wall, seated worker, bookshelf and the metre every piece shares.

    @see ../../../🏗️authoring/🎨️visuals/🐍️.py — ``real_room_section`` and ``furnish``
    """
    room = room_section(OFFICE_C, w=ROOM_W_M * OFFICE_METRE, h=OFFICE_H)
    y_f = room["y_f"]

    def at(metres):
        return room["x_l"] + metres * OFFICE_METRE

    worker = _worker(np.array([at(OFFICE_M["worker"]), y_f, 0.0]), OFFICE_METRE)
    shelf = furnish("ventilation-furnishing-bookshelf", OFFICE_METRE, y_f, right=at(OFFICE_M["shelf"]))
    return {"room": room, "y_f": y_f, "at": at, "worker": worker, "shelf": shelf}


def _shell(office):
    """🧱 Room parts that fade in and out as one — air, cut material, layer lines and glazing."""
    room = office["room"]
    return [room["shell"], room["construction"], room["glass"]]


def _server(office, rate: float):
    """🖥️ Tower server standing on the office floor, running its power-up clip at ``rate``."""
    return staffage_motion("heating-internal-gains-tower-server", unit=OFFICE_METRE,
                           anchor=np.array([office["at"](OFFICE_M["server"]), office["y_f"], 0.0]), rate=rate)


def _pendant(office, cast: str, rate=None):
    """💡 Pendant lamp hanging from the ceiling slab at the lamp position, static or playing its clip at ``rate``."""
    anchor = np.array([office["at"](OFFICE_M["lamp"]), office["room"]["y_c"], 0.0])
    lamp = staffage(cast, unit=OFFICE_METRE, anchor=anchor) if rate is None else staffage_motion(cast, unit=OFFICE_METRE, anchor=anchor, rate=rate)
    lamp.shift(UP * (office["room"]["y_c"] - lamp.get_top()[1]))
    return lamp


def _balance(parts):
    """📊 Stacked balance bar of ``(key, colour, tracker, opacity)`` segments growing from the office floor line, with a live watt value beside each segment."""
    def height(tracker):
        return max(0.002, tracker.get_value() * STACK_UNIT)

    def low(i):
        return sum(t.get_value() for _k, _c, t, _o in parts[:i]) * STACK_UNIT

    bars, values = VGroup(), VGroup()
    for i, (_key, color, tracker, opacity) in enumerate(parts):
        bar = Rectangle(width=STACK_W, height=0.002, color=color, stroke_width=1.2, fill_color=color, fill_opacity=opacity)
        bar.add_updater(lambda m, i=i, t=tracker: m.stretch_to_fit_height(height(t)).move_to(
            np.array([STACK_X, OFFICE_FLOOR_Y + low(i) + height(t) / 2, 0.0])))
        bars.add(bar)
        values.add(_live(lambda t=tracker: rf"{label_number(t.get_value())}\,\mathrm{{W}}",
                         lambda b=bar: b.get_right() + RIGHT * 0.2, size=LABEL_FONT_SIZE, color=color))
    axis = Line(np.array([STACK_X - STACK_W / 2 - 0.12, OFFICE_FLOOR_Y, 0.0]),
                np.array([STACK_X + STACK_W / 2 + 0.12, OFFICE_FLOOR_Y, 0.0]), color=PASTEL_WHITE, stroke_width=2.4, stroke_opacity=0.7)
    return {"bars": bars, "values": values, "axis": axis}


def _token(key: str, lo_w: float, hi_w: float):
    """🔖 Symbol ``Q̇_i,x`` beside the stack at the middle of the watts ``lo_w`` to ``hi_w`` it stands for."""
    colors = {"p": COLOR_PEOPLE, "e": COLOR_EQUIP, "l": COLOR_LIGHT}
    return math_label(_q_dot(key), size=BODY_FONT_SIZE, color=colors[key]).move_to(
        np.array([STACK_X - STACK_W / 2 - 0.5, OFFICE_FLOOR_Y + (lo_w + hi_w) / 2 * STACK_UNIT, 0.0]))


def _sum_live(tracker, label: str):
    """∑ Live total above the stack — ``label`` is the shown symbol or sum sign."""
    return _live(lambda: rf"{label} = {label_number(tracker.get_value())}\,\mathrm{{W}}",
                 lambda: np.array([STACK_X, OFFICE_FLOOR_Y + tracker.get_value() * STACK_UNIT + 0.3, 0.0]),
                 size=BODY_FONT_SIZE, color=COLOR_HEAT, edge="center")


def _socket(office):
    """🔌 Floor box in the screed beside the desk — where the cables leave the slab."""
    at = np.array([office["at"](OFFICE_M["box"]), office["y_f"], 0.0])
    plate = Rectangle(width=0.30, height=0.06, stroke_width=1.2, color=COLOR_EQUIP, fill_color=COLOR_EQUIP, fill_opacity=0.9)
    plate.move_to(at + UP * 0.03)
    return {"glyph": plate, "out": at + UP * 0.06}


def _cables(office, server, socket):
    """🪢 Supply cables from the floor box — one straight to the server's near side, one up the desk's far leg and along the desk top to the laptop; neither crosses chair, legs, shelf or the person.

    @see ../🧪️tests/🐍️.py — the keep-out contract
    """
    y_f, seated = office["y_f"], office["worker"]
    out, lap_at = socket["out"], seated["lap"]
    desk_end = np.array([float(seated["group"].get_right()[0]), y_f, 0.0])
    return [
        smooth_path([out, out + np.array([0.12, 0.04, 0.0]), np.array([server.get_left()[0] - 0.02, y_f + 0.14, 0.0]), server.get_left()]),
        smooth_path([out, out + np.array([0.0, 0.22, 0.0]), desk_end + np.array([0.06, 0.55, 0.0]), desk_end + np.array([0.02, 0.98, 0.0]),
                     lap_at + np.array([0.28, -0.08, 0.0]), lap_at + DOWN * 0.1]),
    ]
#endregion


#region Beat1 — Winter house & free internal gains
#region Beat1 stage
B1_HOUSE_C = np.array([-0.45, -0.42, 0.0])
B1_HOUSE_SCALE = 1.36
B1_MOON = np.array([-5.5, 2.15, 0.0])
B1_THERMO_X = -4.0
B1_STARS = ((-6.6, 2.7), (-4.3, 2.5), (-3.7, 1.55), (-6.4, 1.05), (-4.6, 0.95), (-2.5, 2.75), (1.9, 2.8), (3.0, 1.9), (6.5, 2.75), (4.6, 2.85))
B1_BALANCE_X, B1_BALANCE_BASE, B1_BALANCE_H = (4.3, 6.05), -0.1, 1.9
THETA_E_C, THETA_I_C = -5, 20


def _house_air(house):
    """🌫️ Interior air of the section house, tinted as the rooms warm up."""
    t = 0.1
    air = Polygon(
        house["bottom_left"] + RIGHT * t + UP * 0.02, house["bottom_right"] + LEFT * t + UP * 0.02,
        house["top_right"] + LEFT * t + DOWN * 0.06, house["roof_peak"] + DOWN * 0.18,
        house["top_left"] + RIGHT * t + DOWN * 0.06,
        stroke_width=0, fill_color=COLOR_HEAT, fill_opacity=0.0,
    )
    air.set_z_index(-1)
    return air


def _winter_context(house):
    """❄️ Snow on the ground and roof, a park bench, a parked car and a shivering passer-by at the house's own metre."""
    metre = room_metre(house["storey_height"])
    ground_y = float(house["floor"].get_bottom()[1])
    ground = VGroup(
        Rectangle(width=13.6, height=0.16, stroke_width=0, fill_color=PASTEL_WHITE, fill_opacity=0.16).move_to(np.array([0.0, ground_y - 0.08, 0.0])),
        Line(np.array([-6.8, ground_y, 0.0]), np.array([6.8, ground_y, 0.0]), color=PASTEL_WHITE, stroke_width=2.2, stroke_opacity=0.55),
    )
    el, peak, er = house["eave_left"], house["roof_peak"], house["eave_right"]
    cap = 0.075
    snow = Polygon(el, peak, er, er + UP * cap, peak + UP * cap, el + UP * cap, stroke_width=0, fill_color=PASTEL_WHITE, fill_opacity=0.9)
    drifts = VGroup(*[Ellipse(width=w, height=0.16, stroke_width=0, fill_color=PASTEL_WHITE, fill_opacity=0.5).move_to(np.array([x, ground_y + 0.02, 0.0]))
                      for x, w in ((house["bottom_left"][0] - 0.1, 0.9), (house["bottom_right"][0] + 0.2, 1.1))])
    bench = staffage("heating-internal-gains-bench-night", unit=metre, anchor=np.array([-6.0, ground_y, 0.0]))
    car = staffage("heating-internal-gains-car-parked", unit=metre, anchor=np.array([5.0, ground_y, 0.0]))
    walker = staffage_motion("heating-internal-gains-passer-by-night", unit=metre, anchor=np.array([-4.95, ground_y, 0.0]))
    return {"still": VGroup(ground, snow, drifts, bench, car), "walker": walker, "ground_y": ground_y}


def _balance_pair():
    """⚖️ Two bars of the yearly loss of the example house: after DIN V 4108-6 the internal gains Q_i take their share off the top and only Q_h is left for the heating, after DIN EN 12831-1 the heating load counts the whole loss.

    @see ../../../🏗️authoring/📏️running-example/🐍️.py — the numbers
    """
    unit, base = B1_BALANCE_H / _example.Q_LOSS_KWH_PER_A, B1_BALANCE_BASE
    share = _example.Q_INT_KWH_PER_A * unit
    columns = []
    for x, name, norm in zip(B1_BALANCE_X, (tr("heating demand", "Heizwärmebedarf"), tr("heating load", "Heizlast")), ("din-v-4108-6", "din-en-12831-1")):
        head = VGroup(Text(name, font_size=16, color=PASTEL_WHITE), Text(_references.designation(norm).split(":")[0], font_size=13, color=P_PRIMARY)).arrange(DOWN, buff=0.08)
        head.move_to(np.array([x, base - 0.34, 0.0]))
        columns.append({"x": x, "head": head, "floor": Line([x - 0.55, base, 0], [x + 0.55, base, 0], color=PASTEL_WHITE, stroke_width=2)})
    bar = lambda x, low, height, color, opacity: Rectangle(width=1.0, height=height, stroke_width=1.4, stroke_color=color, fill_color=color, fill_opacity=opacity).move_to([x, low + height / 2, 0])
    demand, load = columns
    demand["full"] = bar(demand["x"], base, B1_BALANCE_H, PASTEL_RED, 0.7)
    demand["rest"] = bar(demand["x"], base, B1_BALANCE_H - share, PASTEL_RED, 0.7)
    demand["gain"] = bar(demand["x"], base + B1_BALANCE_H - share, share, COLOR_HEAT, 0.85)
    demand["labels"] = VGroup(math_label(r"Q_{\mathrm{h}}", [demand["x"], base + (B1_BALANCE_H - share) / 2 - 0.08, 0], size=BODY_FONT_SIZE, color=PASTEL_WHITE),
                              math_label(r"-Q_{\mathrm{i}}", [demand["x"] + 0.58, base + B1_BALANCE_H - share / 2 - 0.08, 0], size=BODY_FONT_SIZE, color=COLOR_HEAT, edge="left"))
    load["full"] = bar(load["x"], base, B1_BALANCE_H, PASTEL_RED, 0.7)
    load["labels"] = Text(tr("without\ngains", "ohne\nGewinne"), font_size=13, color=PASTEL_WHITE).move_to([load["x"], base + B1_BALANCE_H / 2, 0])
    return demand, load


def _envelope_losses(house):
    """🧱 Heat tracks leaving through windows, walls and both roof slopes — warm inside, cold outside."""
    x_l, x_r = house["bottom_left"][0], house["bottom_right"][0]
    tracks = [(np.array([x_l + 0.45, w["center"][1], 0.0]), LEFT) for w in house["windows"]]
    tracks += [(np.array([x_r - 0.45, y, 0.0]), RIGHT) for y in (house["y_f"] + 0.55, house["y_c"] - 0.55)]
    peak = house["roof_peak"]
    for eave, side in ((house["top_left"], 1.0), (house["top_right"], -1.0)):
        along = peak - eave
        normal = np.array([-along[1], along[0], 0.0]) * side
        tracks.append((eave + 0.45 * along - normal / np.linalg.norm(normal) * 0.3, normal / np.linalg.norm(normal)))
    return [smooth_path([a, a + d * 0.55 + UP * 0.03, a + d * 1.4]) for a, d in tracks]


def _house_gains(house):
    """👪 Seated worker at the upstairs desk, standing person, tower server, sofa and pendant lamp at the house metre — with labelled leaders."""
    metre = room_metre(house["storey_height"])
    x_l, x_r = house["x_l"], house["x_r"]
    ground, deck_top = house["y_f"], float(house["level_1"].get_top()[1])
    deck_bottom = float(house["level_1"].get_bottom()[1])
    worker = _worker(np.array([x_l + 1.35 * metre, deck_top, 0.0]), metre)
    server = staffage_motion("heating-internal-gains-tower-server", unit=metre, anchor=np.array([x_r - 0.8 * metre, deck_top, 0.0]), rate=SERVER_WARM_RATE)
    sofa = furnish("ventilation-furnishing-sofa", metre, ground, left=x_l + 0.12 * metre)
    stander = staffage_motion("shared-person-winter", unit=metre, anchor=np.array([x_l + 2.9 * metre, ground, 0.0]))
    lamp = staffage_motion("heating-internal-gains-pendant-lamp-warm-up", unit=metre, anchor=np.array([x_l + 4.4 * metre, deck_bottom, 0.0]), rate=LAMP_WARM_RATE)
    lamp.shift(UP * (deck_bottom - lamp.get_top()[1]))
    bulb = _spot(lamp, 0.5, 0.15)
    rays = _light_rays(bulb, ground + 0.02, (-0.5, -0.17, 0.17, 0.5))
    laptop = worker["lap"]
    server_c = server.get_center()
    stander_c = _spot(stander, 0.5, 0.6)
    tags = VGroup(
        _tag(tr("Person", "Person"), COLOR_PEOPLE, (x_l + 1.35 * metre, deck_top + 1.95 * metre), [worker["head"] + UP * 0.05]),
        _tag(tr("Devices", "Geräte"), COLOR_EQUIP, (x_r - 1.9 * metre, deck_top + 1.35 * metre), [laptop + RIGHT * 0.06, server.get_top() + UP * 0.05]),
        _tag(tr("Person", "Person"), COLOR_PEOPLE, (stander.get_center()[0] - 1.05 * metre, ground + 1.62 * metre), [_spot(stander, 0.2, 0.9) + LEFT * 0.03]),
        _tag(tr("Light", "Licht"), COLOR_LIGHT, (bulb[0] + 1.0, bulb[1] - 0.02), [bulb + RIGHT * 0.05]),
    )
    return {
        "people": VGroup(worker["group"], stander), "devices": VGroup(server, sofa), "light": lamp, "tags": tags, "rays": rays,
        "warm": [worker["chest"], laptop, stander_c, server_c], "bulb": bulb,
        "pieces": {"worker": worker["group"], "stander": stander, "server": server, "sofa": sofa, "lamp": lamp},
        "levels": {"worker": deck_top, "server": deck_top, "stander": ground, "sofa": ground, "lamp": deck_bottom},
    }


def _house_heat(gains, run_time: float):
    """🌡️ Heat from the gains — ripples off people and devices, down from the lamp, light pulsing to the floor."""
    cyc = _cycles(run_time)
    return [ripples(gains["warm"], r_max=0.35, color=COLOR_HEAT, cycles=cyc),
            ripples([gains["bulb"]], r_max=0.42, color=PASTEL_RED, down=True, cycles=cyc),
            pulse_flashes(_ray_paths(gains["rays"]), COLOR_LIGHT, repeats=max(1, round(run_time / 1.6)), width=3.5)]
#endregion


class Beat1_WinterInterneGewinne(Scene):
    NARRATION = [
        ("winter",
         "So far we only know losses. It is cold outside, and heat keeps leaving through the envelope.",
         "Bis jetzt kennen wir nur Verluste. Draußen ist es kalt, und durch die Hülle geht laufend Wärme hinaus."),
        ("inside",
         "Inside, however, free heat already appears before we even start heating: from people, from devices and from the lights.",
         "Drinnen entsteht aber schon freie Wärme, bevor wir überhaupt heizen: durch Personen, durch Geräte und durch das Licht."),
        ("din",
         r"Internal gains $Q_{\mathrm{i}}$ cut the heating demand $Q_{\mathrm{h}}$ after DIN V 4108-6. The heating load after DIN EN 12831-1 usually leaves them out.",
         r"Interne Gewinne $Q_{\mathrm{i}}$ senken nach DIN V 4108 Teil 6 den Heizwärmebedarf $Q_{\mathrm{h}}$. Die Heizlast nach DIN EN 12831 Teil 1 lässt sie meist weg."),
    ]
    TOPIC_ENDS = ("inside",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Cold outdoor air vs. internal sources", "Kalte Außenluft vs. interne Quellen"))
        house = house_section(B1_HOUSE_C, scale=B1_HOUSE_SCALE)
        air = _house_air(house)
        context = _winter_context(house)
        moon = moon_glyph(B1_MOON, color=PASTEL_WHITE).scale(1.8)
        stars = VGroup(*[Dot(np.array([x, y, 0.0]), radius=0.03, color=PASTEL_WHITE, fill_opacity=0.9)
                         for x, y in B1_STARS])
        therm = thermometer_glyph(np.array([B1_THERMO_X, context["ground_y"] + 0.12, 0.0]), height=1.5, color=PASTEL_BLUE, level=(4.0 + 11) / 40)
        theta_e = ValueTracker(4.0)
        theta_e_live = _live(
            lambda: rf"\theta_{{\mathrm{{e}}}} = {label_number(theta_e.get_value())}\,\mathrm{{°C}}",
            np.array([B1_THERMO_X, context["ground_y"] + 1.95, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_BLUE, edge="center",
        )
        theta_i_live = _live(
            lambda: rf"\theta_{{\mathrm{{i}}}} = {THETA_I_C}\,\mathrm{{°C}}",
            np.array([B1_HOUSE_C[0], house["y_c"] + 0.5, 0.0]), size=BODY_FONT_SIZE, color=COLOR_HEAT, edge="center",
        )
        losses = _envelope_losses(house)
        loss_guides = flow_guides(losses, PASTEL_RED, opacity=0.4, width=2.2)

        def loss_flow(rt):
            return [flow_animation([(losses, PASTEL_RED, PASTEL_BLUE)], waves=4, radius=0.065,
                                   cycles=_cycles(rt, 1.6)), _twinkle(stars, rt)]

        self.add(air)
        self.play(FadeIn(subtitle), FadeIn(house["group"]), FadeIn(context["still"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "winter"))
        self.play(FadeIn(caption), run_time=0.3)
        self.play(FadeIn(context["walker"]), FadeIn(moon, shift=DOWN * 0.15),
                  FadeIn(stars, lag_ratio=0.1), FadeIn(therm["group"]), FadeIn(therm["column"]), FadeIn(theta_e_live), run_time=1.4)
        self.play(therm["level"].animate.set_value((THETA_E_C + 11) / 40), theta_e.animate.set_value(THETA_E_C), air.animate.set_fill(COLOR_HEAT, opacity=0.08),
                  FadeIn(loss_guides), *loss_flow(2.0), run_time=2.0)
        hold_for(self, self.NARRATION, "winter", used=1.4 + 2.0, during=loss_flow)

        gains = _house_gains(house)

        def all_heat(rt):
            return [*loss_flow(rt), *_house_heat(gains, rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "inside"))
        self.play(*loss_flow(3.0), run_time=3.0)
        self.play(LaggedStart(FadeIn(gains["people"]), FadeIn(gains["devices"]), FadeIn(gains["light"]), lag_ratio=0.35),
                  LaggedStart(*[FadeIn(t) for t in gains["tags"]], lag_ratio=0.3), FadeIn(theta_i_live), *loss_flow(2.6), run_time=2.6)
        self.play(LaggedStart(*[Create(r) for r in gains["rays"]], lag_ratio=0.1),
                  air.animate.set_fill(COLOR_HEAT, opacity=0.14), *loss_flow(1.2),
                  ripples(gains["warm"], r_max=0.35, color=COLOR_HEAT, cycles=1), run_time=1.2)
        hold_for(self, self.NARRATION, "inside", during=all_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "din"))
        demand, load = _balance_pair()
        self.play(FadeIn(demand["head"]), Create(demand["floor"]), GrowFromEdge(demand["full"], DOWN), *all_heat(1.2), run_time=1.2)
        self.play(FadeIn(demand["gain"]), demand["full"].animate.stretch_to_fit_height(demand["rest"].height, about_edge=DOWN), FadeIn(demand["labels"]), *all_heat(1.4), run_time=1.4)
        self.play(*all_heat(4.6), run_time=4.6)
        self.play(FadeIn(load["head"]), Create(load["floor"]), GrowFromEdge(load["full"], DOWN), FadeIn(load["labels"]), *all_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "din", during=all_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 — Persons Q̇_i,p
B2_SPLIT_UNIT = 3.4 / PHI_P_TOTAL_W
B2_SPLIT_AT = np.array([4.75, 0.72, 0.0])
B2_SPLIT_H = 0.62


def _split_bar(total: ValueTracker):
    """⚖️ Horizontal bar of the 120 W of light work while seated that fills with ``total``: the sensible share that warms the room and, from 80 W on, the latent share carried off as vapour."""
    left = B2_SPLIT_AT[0] - PHI_P_TOTAL_W * B2_SPLIT_UNIT / 2

    def part(low, high, color, opacity):
        def build():
            w = float(np.clip(total.get_value(), low, high) - low) * B2_SPLIT_UNIT
            bar = Rectangle(width=max(0.002, w), height=B2_SPLIT_H, stroke_width=1.2, color=color, fill_color=color, fill_opacity=opacity)
            return bar.set_opacity(0.0 if w < 1e-3 else 1.0).set_fill(opacity=0.0 if w < 1e-3 else opacity).move_to([left + low * B2_SPLIT_UNIT + w / 2, B2_SPLIT_AT[1], 0.0])
        return always_redraw(build)

    return part(0.0, PHI_P_W, COLOR_PEOPLE, 0.78), part(PHI_P_W, PHI_P_TOTAL_W, PASTEL_CYAN, 0.42), left


class Beat2_PersonenPhiP(Scene):
    NARRATION = [
        ("person",
         "Let us begin with the people. Even someone who is only sitting at a desk gives off heat that we can feel, also called sensible heat.",
         "Fangen wir bei den Personen an. Schon ein Mensch, der nur am Schreibtisch sitzt, gibt fühlbare Wärme ab, auch sensible Wärme genannt."),
        ("power",
         "That is about 80 W. Seated with light work, a person gives off about 120 W in total, only two thirds of it sensible, the rest as vapour.",
         "Das sind etwa 80 W. Bei leichter Arbeit im Sitzen gibt ein Mensch rund 120 W ab: zwei Drittel davon fühlbar, der Rest steckt im Dampf."),
        ("phi_p",
         r"We call this sensible heat from people $\dot{Q}_{\mathrm{i,p}}$. It is a heat flow and acts as a load at the room, so we measure it in watts.",
         r"Diese fühlbare Personenwärme nennen wir $\dot{Q}_{\mathrm{i,p}}$. Sie ist ein Wärmestrom und wirkt als Last am Raum, darum messen wir sie in Watt."),
    ]
    TOPIC_ENDS = ("power",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat from people", "Personenabwärme"))
        din = _din_ref(_references.cite(("din-v-4108-6", "intern"), ("din-ts-18599-10", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "person"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, seated, y_f = office["room"], office["worker"], office["y_f"]
        lamp = _pendant(office, "shared-lamp-off-winter")
        server, socket = _server(office, 0.0), _socket(office)
        chest = seated["chest"]
        plume = _plume(seated["head"], room["y_c"] - 0.08)

        def body_heat(rt):
            cyc = _cycles(rt, 1.4)
            return [ripples([chest], r_max=0.7, color=COLOR_HEAT, cycles=cyc),
                    flow_animation([(plume, COLOR_HEAT, PASTEL_RED)], waves=4, radius=0.055, cycles=cyc)]

        self.add(room["air"])
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(lamp), FadeIn(server),
                  FadeIn(socket["glyph"]), run_time=1.3)
        readout_at = np.array([office["at"](1.78), room["y_c"] - 0.55, 0.0])
        heat_tag = Text(tr("sensible heat", "fühlbare Wärme"), font_size=LABEL_FONT_SIZE, color=COLOR_HEAT).move_to(readout_at + DOWN * 0.38, aligned_edge=LEFT)
        leader = Line(heat_tag.get_corner(DL) + DOWN * 0.06, chest + RIGHT * 0.12 + UP * 0.12, color=COLOR_PEOPLE, stroke_width=1.4, stroke_opacity=0.6)
        self.play(*body_heat(2.4), run_time=2.4)
        self.play(FadeIn(heat_tag), Create(leader), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.05), *body_heat(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "person", used=1.3 + 2.4 + 1.6, during=body_heat)

        phi_p, total = ValueTracker(0.0), ValueTracker(0.0)
        phi_p_live = _live(lambda: _watts("p", phi_p), readout_at, size=BODY_FONT_SIZE, color=COLOR_PEOPLE)
        sensible_bar, latent_bar, bar_left = _split_bar(total)
        y_bar = float(B2_SPLIT_AT[1])
        mid_s, mid_l = bar_left + 0.5 * PHI_P_W * B2_SPLIT_UNIT, bar_left + (PHI_P_W + PHI_P_TOTAL_W) / 2 * B2_SPLIT_UNIT
        frame = Rectangle(width=PHI_P_TOTAL_W * B2_SPLIT_UNIT, height=B2_SPLIT_H, stroke_width=1.4, color=PASTEL_WHITE, stroke_opacity=0.6).move_to(B2_SPLIT_AT)
        total_tag = VGroup(Text(tr("light work, seated", "leichte Arbeit im Sitzen"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE),
                           math_label(rf"{label_number(PHI_P_TOTAL_W)}\,\mathrm{{W}}", size=BODY_FONT_SIZE + 2, color=PASTEL_WHITE)).arrange(DOWN, buff=0.12).move_to([B2_SPLIT_AT[0], y_bar + 0.88, 0.0])
        sensible_w = math_label(rf"{label_number(PHI_P_W)}\,\mathrm{{W}}", [mid_s, y_bar - 0.08, 0.0], size=BODY_FONT_SIZE, color=PASTEL_WHITE)
        latent_w = math_label(rf"{label_number(PHI_P_TOTAL_W - PHI_P_W)}\,\mathrm{{W}}", [mid_l, y_bar - 0.08, 0.0], size=BODY_FONT_SIZE, color=PASTEL_WHITE)
        sensible_tag = Text(tr("sensible", "fühlbar"), font_size=LABEL_FONT_SIZE, color=COLOR_PEOPLE).move_to([mid_s, y_bar - 0.56, 0.0])
        latent_tag = Text(tr("vapour", "Dampf"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to([mid_l, y_bar - 0.56, 0.0])
        thirds = VGroup(*[Line([bar_left + k * PHI_P_TOTAL_W * B2_SPLIT_UNIT / 3, y_bar - B2_SPLIT_H / 2, 0], [bar_left + k * PHI_P_TOTAL_W * B2_SPLIT_UNIT / 3, y_bar - B2_SPLIT_H / 2 + 0.13, 0],
                               color=PASTEL_WHITE, stroke_width=1.6, stroke_opacity=0.7) for k in (1, 2)])
        ratio = math_label(rf"\frac{{{label_number(PHI_P_W)}\,\mathrm{{W}}}}{{{label_number(PHI_P_TOTAL_W)}\,\mathrm{{W}}}} = \frac{{2}}{{3}}", [B2_SPLIT_AT[0], y_bar - 1.2, 0.0], size=BODY_FONT_SIZE + 4, color=COLOR_PEOPLE)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "power"))
        self.add(phi_p_live)
        self.play(phi_p.animate.set_value(PHI_P_W), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.1), *body_heat(1.4), run_time=1.4)
        self.play(*body_heat(0.5), run_time=0.5)
        self.add(sensible_bar, latent_bar)
        self.play(Create(frame), FadeIn(total_tag[0]), *body_heat(0.8), run_time=0.8)
        self.play(*body_heat(1.1), run_time=1.1)
        self.play(total.animate.set_value(PHI_P_TOTAL_W), FadeIn(total_tag[1]), *body_heat(1.5), run_time=1.5)
        self.play(FadeIn(thirds), FadeIn(sensible_tag), FadeIn(sensible_w), FadeIn(ratio), *body_heat(1.2), run_time=1.2)
        self.play(*body_heat(0.9), run_time=0.9)
        self.play(FadeIn(latent_tag), FadeIn(latent_w), *body_heat(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "power", during=body_heat)

        row, box, items = math_panel(_sum_parts(["p"]), edge_buff=FORMULA_EDGE_BUFF)
        ring = highlight_param(items, "phi_p", color=COLOR_PEOPLE)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "phi_p"))
        self.play(Create(row), Create(box), *body_heat(1.0), run_time=1.0)
        self.play(Create(ring), *body_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "phi_p", during=body_heat)
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 — Equipment Q̇_i,e
class Beat3_GeraetePhiE(Scene):
    NARRATION = [
        ("desk",
         "Beside the person the same office also holds devices on the wall socket. Laptop and server warm the room as well.",
         "Neben der Person stehen im selben Büro auch Geräte, die an der Steckdose hängen. Laptop und Server wärmen den Raum ebenfalls."),
        ("spark",
         "For as soon as the electricity leaves the socket it turns into heat: first in the laptop, then in the server, 150 W together.",
         "Denn sobald der Strom die Steckdose verlässt, wird er zu Wärme: zuerst im Laptop, dann im Server, zusammen 150 W."),
        ("phi_e",
         r"This heat from the equipment gets the symbol $\dot{Q}_{\mathrm{i,e}}$, and we count it in watts too.",
         r"Diese Abwärme der Geräte bekommt das Zeichen $\dot{Q}_{\mathrm{i,e}}$, und auch sie zählen wir in Watt."),
    ]
    TOPIC_ENDS = ("spark",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat from equipment", "Geräteabwärme"))
        din = _din_ref(_references.cite(("din-v-4108-6", "intern"), ("din-ts-18599-10", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "desk"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, seated, y_f, at = office["room"], office["worker"], office["y_f"], office["at"]
        lamp = _pendant(office, "shared-lamp-off-winter")
        server, socket = _server(office, 0.0), _socket(office)
        lap_at, server_at = seated["lap"], server.get_center() + UP * 0.12
        cables = _cables(office, server, socket)
        out = socket["out"]
        cable_lines = VGroup(*[c.copy().set_stroke(COLOR_EQUIP, width=1.8, opacity=0.55) for c in cables])

        def warm_heat(rt):
            cyc = _cycles(rt)
            return [ripples([seated["chest"]], r_max=0.55, color=COLOR_HEAT, cycles=cyc),
                    ripples([lap_at, server_at], r_max=0.5, color=COLOR_HEAT, cycles=cyc)]

        def device_heat(rt):
            return [*warm_heat(rt), flow_animation([(cables, COLOR_EQUIP, COLOR_HEAT)], waves=4, radius=0.045,
                                                   cycles=_cycles(rt), streak=False)]

        p_w, lap_w, dev_w = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        balance = _balance([("p", COLOR_PEOPLE, p_w, 0.78), ("l", COLOR_EQUIP, lap_w, 0.78), ("s", COLOR_EQUIP, dev_w, 0.5)])
        total = ValueTracker(0.0)
        total.add_updater(lambda t: t.set_value(p_w.get_value() + lap_w.get_value() + dev_w.get_value()))
        total_live = _sum_live(total, r"\Sigma")
        token_p, token_e = _token("p", 0.0, PHI_P_W), _token("e", PHI_P_W, PHI_P_W + PHI_E_W)
        lap_tag = Text(tr("Laptop", "Laptop"), font_size=LABEL_FONT_SIZE, color=COLOR_EQUIP).move_to(lap_at + UP * 0.75)
        server_tag = Text(tr("Server", "Server"), font_size=LABEL_FONT_SIZE, color=COLOR_EQUIP).move_to(server_at + UP * 0.62)
        ticks = VGroup(Line(lap_tag.get_bottom() + DOWN * 0.04, lap_at + UP * 0.12, color=COLOR_EQUIP, stroke_width=1.4, stroke_opacity=0.6),
                       Line(server_tag.get_bottom() + DOWN * 0.04, server_at + UP * 0.12, color=COLOR_EQUIP, stroke_width=1.4, stroke_opacity=0.6))

        self.add(room["air"])
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(lamp), FadeIn(server), FadeIn(socket["glyph"]),
                  FadeIn(balance["axis"]), run_time=0.9)
        self.add(total, *balance["bars"], balance["values"][0], total_live)
        self.play(FadeIn(token_p), p_w.animate.set_value(PHI_P_W), ripples([seated["chest"]], r_max=0.5, color=COLOR_HEAT, cycles=1), run_time=0.9)
        server.rate = SERVER_WARM_RATE
        self.play(*warm_heat(2.6), run_time=2.6)
        self.play(FadeIn(lap_tag), FadeIn(server_tag), Create(ticks), *warm_heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "desk", used=0.9 + 0.9 + 2.6 + 1.4, during=warm_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "spark"))
        at_line = np.array([at(0.42), room["y_c"] - 0.42, 0.0])
        turned = ValueTracker(0.0)
        becomes = _live(lambda: rf"\textcolor{{{COLOR_EQUIP}}}{{{label_number(turned.get_value())}\,\mathrm{{W}}\;\text{{{tr('electricity', 'Strom')}}}}} \to {label_number(turned.get_value())}\,\mathrm{{W}}\;\text{{{tr('heat', 'Wärme')}}}",
                        at_line, size=LABEL_FONT_SIZE, color=COLOR_HEAT)
        turned.add_updater(lambda v: v.set_value(lap_w.get_value() + dev_w.get_value()))
        self.play(Create(cable_lines), Flash(out, color=COLOR_EQUIP, flash_radius=0.28, line_length=0.16), *warm_heat(0.9), run_time=0.9)
        self.play(*device_heat(2.7), run_time=2.7)
        self.add(turned, becomes, balance["values"][1])
        self.play(*device_heat(1.5), Flash(lap_at, color=COLOR_HEAT, flash_radius=0.3, line_length=0.12), lap_w.animate.set_value(PHI_E_LAPTOP_W), run_time=1.5)
        self.play(*device_heat(0.6), dev_w.animate(rate_func=linear).set_value(0.4 * PHI_E_DEVICE_W), run_time=0.6)
        self.add(balance["values"][2])
        self.play(*device_heat(1.3), Flash(server_at, color=COLOR_HEAT, flash_radius=0.5, line_length=0.16),
                  dev_w.animate(rate_func=linear).set_value(PHI_E_DEVICE_W), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.08),
                  FadeIn(token_e), run_time=1.3)
        hold_for(self, self.NARRATION, "spark", during=device_heat)

        row, box, items = math_panel(_sum_parts(["p", "e"]), edge_buff=FORMULA_EDGE_BUFF)
        ring = highlight_param(items, "phi_e", color=COLOR_EQUIP)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "phi_e"))
        self.play(Create(row), Create(box), *device_heat(1.3), run_time=1.3)
        self.play(Create(ring), *device_heat(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "phi_e", during=device_heat)
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 — Lighting Q̇_i,l
class Beat4_BeleuchtungPhiL(Scene):
    NARRATION = [
        ("lamp",
         "The light joins in as the third source. The lamp shines onto the floor, and most of it becomes heat.",
         "Als dritte Quelle kommt das Licht dazu. Die Lampe strahlt auf den Boden, und der Großteil davon wird zu Wärme."),
        ("waves",
         "We can see that at the lit patch. It warms up, and from there warm plumes rise back into the room air.",
         "Das sehen wir am beleuchteten Fleck. Er erwärmt sich, und von dort steigen warme Schwaden zurück in die Raumluft."),
        ("phi_l",
         r"For the heat from lighting we write $\dot{Q}_{\mathrm{i,l}}$. So our sum now holds all three parts.",
         r"Für die Wärme der Beleuchtung schreiben wir $\dot{Q}_{\mathrm{i,l}}$. Damit stehen in unserer Summe jetzt alle drei Teile."),
    ]
    TOPIC_ENDS = ("waves",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat from lighting", "Beleuchtungswärme"))
        din = _din_ref(_references.cite(("din-v-4108-6", "intern"), ("din-ts-18599-10", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "lamp"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, y_f, at = office["room"], office["y_f"], office["at"]
        server, socket = _server(office, SERVER_WARM_RATE), _socket(office)
        lamp = _pendant(office, "heating-internal-gains-pendant-lamp-warm-up", rate=LAMP_WARM_RATE)
        bulb = _spot(lamp, 0.5, 0.15)
        reach = 0.5 * OFFICE_METRE
        rays = _light_rays(bulb, y_f + 0.02, (-reach, -reach / 2, 0.0, reach / 2, reach))
        floor_patch = Ellipse(width=2 * reach * 1.15, height=0.14, stroke_width=0, fill_color=COLOR_LIGHT, fill_opacity=0.35)
        floor_patch.move_to(np.array([bulb[0], y_f + 0.07, 0.0]))
        spots = [np.array([bulb[0] + dx * OFFICE_METRE, y_f + 0.1, 0.0]) for dx in (-0.32, 0.0, 0.32)]
        plumes = [smooth_path([p, p + np.array([0.12, 0.4, 0.0]), p + np.array([-0.1, 0.8, 0.0]),
                               p + np.array([0.05, 1.35, 0.0])]) for p in spots]
        others = [office["worker"]["chest"], office["worker"]["lap"], server.get_center() + UP * 0.12]

        def steady(rt):
            return [ripples(others, r_max=0.45, color=COLOR_HEAT, cycles=_cycles(rt))]

        def light(rt):
            return [*steady(rt), ripples([bulb], r_max=0.45, color=COLOR_HEAT, down=True, cycles=_cycles(rt)),
                    pulse_flashes(_ray_paths(rays), COLOR_LIGHT, repeats=max(1, round(rt / 1.6)), width=3.5)]

        def light_heat(rt):
            return [*light(rt), ripples(spots, r_max=0.35, color=COLOR_HEAT, cycles=_cycles(rt)),
                    flow_animation([(plumes, COLOR_HEAT, PASTEL_RED)], waves=3, radius=0.055, cycles=_cycles(rt))]

        p_w, lap_w, dev_w, l_w = (ValueTracker(0.0) for _ in range(4))
        balance = _balance([("p", COLOR_PEOPLE, p_w, 0.78), ("l", COLOR_EQUIP, lap_w, 0.78), ("s", COLOR_EQUIP, dev_w, 0.5), ("lamp", COLOR_LIGHT, l_w, 0.78)])
        total = ValueTracker(0.0)
        total.add_updater(lambda t: t.set_value(p_w.get_value() + lap_w.get_value() + dev_w.get_value() + l_w.get_value()))
        total_live = _sum_live(total, r"\Sigma")
        tokens = VGroup(_token("p", 0.0, PHI_P_W), _token("e", PHI_P_W, PHI_P_W + PHI_E_W))
        token_l = _token("l", PHI_P_W + PHI_E_W, PHI_INT_W)
        phi_l = ValueTracker(0.0)
        phi_l_at = np.array([at(1.35), room["y_c"] - 0.4, 0.0])
        phi_l_lead = Line(phi_l_at + np.array([1.42, 0.05, 0.0]), lamp.get_corner(UL) + np.array([0.0, -0.62 * lamp.height, 0.0]), color=COLOR_LIGHT, stroke_width=1.4, stroke_opacity=0.65)
        phi_l_live = _live(lambda: _watts("l", phi_l), phi_l_at, size=BODY_FONT_SIZE, color=COLOR_LIGHT)
        phi_l.add_updater(lambda t: t.set_value(l_w.get_value()))

        self.add(room["air"])
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(office["worker"]["group"]), FadeIn(office["shelf"]), FadeIn(server), FadeIn(socket["glyph"]),
                  FadeIn(balance["axis"]), run_time=0.9)
        for tracker, watts in ((p_w, PHI_P_W), (lap_w, PHI_E_LAPTOP_W), (dev_w, PHI_E_DEVICE_W)):
            tracker.set_value(watts)
        total.update()
        self.add(total, *balance["bars"], total_live, *balance["values"][:3])
        self.play(FadeIn(tokens), FadeIn(lamp, shift=DOWN * 0.15), *steady(0.9), run_time=0.9)
        self.add(phi_l, phi_l_live, balance["values"][3])
        self.play(LaggedStart(*[Create(r) for r in rays], lag_ratio=0.08), FadeIn(floor_patch), FadeIn(phi_l_lead), l_w.animate.set_value(PHI_L_W), FadeIn(token_l),
                  *steady(1.5), run_time=1.5)
        self.play(*light(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "lamp", used=0.9 + 0.9 + 1.5 + 1.3, during=light)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "waves"))
        self.play(*light_heat(1.5), floor_patch.animate.set_fill(COLOR_HEAT, opacity=0.6), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.08), run_time=1.5)
        hold_for(self, self.NARRATION, "waves", during=light_heat)

        row, box, items = math_panel(_sum_parts(["p", "e", "l"]), edge_buff=FORMULA_EDGE_BUFF)
        ring = highlight_param(items, "phi_l", color=COLOR_LIGHT)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "phi_l"))
        self.play(Create(row), Create(box), *light_heat(1.5), run_time=1.5)
        self.play(Create(ring), *light_heat(1.5), run_time=1.5)
        hold_for(self, self.NARRATION, "phi_l", during=light_heat)
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 — Sum Q̇_i and specific load density
#region Beat5 layout
B5_PLAN_C = np.array([-4.4, 0.72, 0.0])
B5_PLAN_UNIT = 0.66
PLAN_WALL_M = 0.36
PLAN_LABEL_GAP = 0.06


def _plan(unit: float):
    """🗺️ Furnished 5 m × 4 m office plan at ``unit`` Manim units per metre, centred on the origin — cut walls, the window gap in the left wall and the same worker, shelf, server and lamp as the section."""
    pw, pd, t = ROOM_W_M * unit, ROOM_D_M * unit, PLAN_WALL_M * unit
    floor = Rectangle(width=pw, height=pd, stroke_width=0, fill_color=PASTEL_CYAN, fill_opacity=0.08)
    gap = (0.7 * unit, 0.7 * unit + 1.6 * unit)
    top_y, bottom_y = pd / 2, -pd / 2
    walls = VGroup(
        section_material(Rectangle(width=pw + 2 * t, height=t)).move_to(np.array([0.0, top_y + t / 2, 0.0])),
        section_material(Rectangle(width=pw + 2 * t, height=t)).move_to(np.array([0.0, bottom_y - t / 2, 0.0])),
        section_material(Rectangle(width=t, height=pd - 0.0)).move_to(np.array([pw / 2 + t / 2, 0.0, 0.0])),
        section_material(Rectangle(width=t, height=gap[0])).move_to(np.array([-pw / 2 - t / 2, bottom_y + gap[0] / 2, 0.0])),
        section_material(Rectangle(width=t, height=pd - gap[1])).move_to(np.array([-pw / 2 - t / 2, top_y - (pd - gap[1]) / 2, 0.0])),
    )
    glass_x = -pw / 2 - t / 2
    glazing = VGroup(*[Line(np.array([glass_x + dx, bottom_y + gap[0], 0.0]), np.array([glass_x + dx, bottom_y + gap[1], 0.0]),
                            color=PASTEL_CYAN, stroke_width=w) for dx, w in ((-t * 0.32, 1.6), (0.0, 2.6), (t * 0.32, 1.6))])
    left, top = -pw / 2, top_y
    worker = staffage("heating-internal-gains-plan-worker", unit=unit, anchor=np.array([left + 1.3 * unit, top - 0.95 * unit, 0.0]))
    shelf = staffage("heating-internal-gains-plan-shelf", unit=unit, anchor=np.array([left + 4.20 * unit, top - 0.15 * unit, 0.0]))
    server = staffage("heating-internal-gains-plan-server", unit=unit, anchor=np.array([left + 3.2 * unit, top - 1.0 * unit, 0.0]))
    lamp = staffage("heating-internal-gains-plan-lamp", unit=unit, anchor=np.array([left + 3.0 * unit, top - 2.0 * unit, 0.0]))
    return {"floor": floor, "walls": walls, "glazing": glazing, "furniture": VGroup(worker, shelf, server, lamp),
            "group": VGroup(floor, walls, glazing, worker, shelf, server, lamp)}


def _plan_grid(floor, unit: float, label):
    """▦ Square-metre grid over ``floor`` whose lines stop ``PLAN_LABEL_GAP`` before the box of ``label`` and go on behind it."""
    low, high = floor.get_corner(DL), floor.get_corner(UR)
    keep = (label.get_corner(DL) - PLAN_LABEL_GAP, label.get_corner(UR) + PLAN_LABEL_GAP)
    grid = VGroup()
    for across, along, count in ((0, 1, ROOM_W_M), (1, 0, ROOM_D_M)):
        for k in range(1, int(count)):
            at = low[across] + k * unit
            hit = keep[0][across] < at < keep[1][across]
            runs = [(low[along], keep[0][along]), (keep[1][along], high[along])] if hit else [(low[along], high[along])]
            for a, b in runs:
                if b > a:
                    ends = np.zeros((2, 3))
                    ends[:, across], ends[:, along] = at, (a, b)
                    grid.add(Line(*ends, color=PASTEL_CYAN, stroke_width=1.0, stroke_opacity=0.4))
    return grid
#endregion


class Beat5_SummeUndDichte(Scene):
    NARRATION = [
        ("sources",
         "Now we stack them up: first the people, then the equipment and last the lighting. These are the three internal sources.",
         "Stapeln wir sie nun aufeinander: zuerst die Personen, dann die Geräte und zuletzt die Beleuchtung. Das sind die drei internen Quellen."),
        ("sum",
         r"If we add $\dot{Q}_{\mathrm{i,p}}$, $\dot{Q}_{\mathrm{i,e}}$ and $\dot{Q}_{\mathrm{i,l}}$, we get $\dot{Q}_{\mathrm{i}}$, the total free heat in watts.",
         r"Addieren wir $\dot{Q}_{\mathrm{i,p}}$, $\dot{Q}_{\mathrm{i,e}}$ und $\dot{Q}_{\mathrm{i,l}}$, erhalten wir $\dot{Q}_{\mathrm{i}}$, also die gesamte freie Wärme in Watt."),
        ("density",
         r"Now we look at the same room from above. We divide the sum by its useful area $A_{\mathrm{N}}$ and get watts per square metre.",
         r"Jetzt schauen wir von oben auf denselben Raum. Wir teilen die Summe durch seine Nutzfläche $A_{\mathrm{N}}$ und bekommen Watt pro Quadratmeter."),
        ("din",
         r"Such values are tabulated in DIN/TS 18599-10. Over the whole heating season this heat flow then becomes the energy $Q_{\mathrm{i}}$.",
         r"Solche Werte stehen in DIN TS 18599 Teil 10. Über die ganze Heizperiode wird aus diesem Wärmestrom dann die Energie $Q_{\mathrm{i}}$."),
    ]
    TOPIC_ENDS = ("sum", "density")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Sum and load density", "Summe und Lastdichte"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "sources"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, seated, y_f = office["room"], office["worker"], office["y_f"]
        server = _server(office, SERVER_WARM_RATE)
        lamp = _pendant(office, "heating-internal-gains-pendant-lamp-warm-up", rate=LAMP_WARM_RATE)
        bulb = _spot(lamp, 0.5, 0.15)
        server_at = server.get_center() + UP * 0.12
        socket = _socket(office)
        warm = [seated["chest"], seated["lap"], server_at]

        def room_heat(rt):
            cyc = _cycles(rt)
            return [ripples(warm, r_max=0.45, color=COLOR_HEAT, cycles=cyc),
                    ripples([bulb], r_max=0.45, color=COLOR_HEAT, down=True, cycles=cyc)]

        p_w, lap_w, dev_w, l_w = (ValueTracker(0.0) for _ in range(4))
        balance = _balance([("p", COLOR_PEOPLE, p_w, 0.78), ("l", COLOR_EQUIP, lap_w, 0.78), ("s", COLOR_EQUIP, dev_w, 0.5), ("lamp", COLOR_LIGHT, l_w, 0.78)])
        total = ValueTracker(0.0)
        total.add_updater(lambda t: t.set_value(p_w.get_value() + lap_w.get_value() + dev_w.get_value() + l_w.get_value()))
        total_live = _sum_live(total, r"\dot{Q}_{\mathrm{i}}")
        tokens = VGroup(_token("p", 0.0, PHI_P_W), _token("e", PHI_P_W, PHI_P_W + PHI_E_W), _token("l", PHI_P_W + PHI_E_W, PHI_INT_W))

        self.add(room["air"])
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(server), FadeIn(lamp),
                  FadeIn(socket["glyph"]), FadeIn(balance["axis"]), run_time=1.2)
        self.add(total, *balance["bars"], total_live)
        self.play(*room_heat(0.7), run_time=0.7)
        steps = ((p_w, PHI_P_W, [seated["chest"]], COLOR_PEOPLE, tokens[0]),
                 (None, PHI_E_W, [seated["lap"], server_at], COLOR_EQUIP, tokens[1]),
                 (l_w, PHI_L_W, [bulb], COLOR_LIGHT, tokens[2]))
        for (tracker, watts, points, color, token), shown in zip(steps, ((0,), (1, 2), (3,))):
            self.add(*[balance["values"][i] for i in shown])
            moves = [tracker.animate.set_value(watts)] if tracker is not None else [lap_w.animate.set_value(PHI_E_LAPTOP_W), dev_w.animate.set_value(PHI_E_DEVICE_W)]
            self.play(*moves, FadeIn(token), *[Flash(p, color=color, flash_radius=0.35, line_length=0.14) for p in points],
                      *room_heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "sources", used=1.2 + 0.7 + 3.0, during=room_heat)

        row, box, items = math_panel(_sum_parts(["p", "e", "l"], lead="int"), edge_buff=FORMULA_EDGE_BUFF)
        targets = [items[f"phi_{k}"] for k in ("p", "e", "l")]
        rest = VGroup(*[m for m in row if all(m is not t for t in targets)])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sum"))
        self.play(
            in_place(stage.transition("heating.internal-gains.sum.source-tokens-into-formula", source=tokens.copy(), target=targets)),
            FadeIn(rest), Create(box), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.1),
            *room_heat(1.6), run_time=1.6,
        )
        self.remove(rest, *targets)
        self.add(row)
        ring = highlight_param(items, "phi_int", color=PASTEL_ORANGE)
        self.play(Create(ring), *room_heat(0.45), run_time=0.45)
        hold_for(self, self.NARRATION, "sum", during=room_heat)
        self.play(FadeOut(ring), run_time=0.25)

        density_sub = section_heading(tr("Specific load density (DIN/TS 18599-10:2025-10)", "Spezifische Lastdichte (DIN/TS 18599-10:2025-10)"))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "density"))
        self.play(in_place(stage.transition("heating.internal-gains.sum.subtitle-to-density", source=subtitle, target=density_sub)), run_time=0.7)
        subtitle = density_sub

        row2, box2, items2 = math_panel([
            ("q_int", r"q_{\mathrm{i}}", COLOR_HEAT),
            (None, "=", PASTEL_WHITE),
            ("frac", rf"\frac{{{_q_dot('int')}}}{{\textcolor{{{PASTEL_CYAN}}}{{A_{{\mathrm{{N}}}}}}}}", PASTEL_WHITE),
            (None, r"\quad[q_{\mathrm{i}}] = \frac{\mathrm{W}}{\mathrm{m^{2}}}", PASTEL_WHITE),
        ], edge_buff=FORMULA_EDGE_BUFF)

        plan = _plan(B5_PLAN_UNIT)
        plan["group"].move_to(B5_PLAN_C)
        floor_rect = plan["floor"]
        plan_tag = Text(tr("Office floor plan", "Grundriss Büro"), font_size=LABEL_FONT_SIZE, color=GREY_B)
        plan_tag.next_to(plan["walls"], UP, buff=0.14)
        w_dim = dim_arrow(floor_rect.get_corner(DL) + DOWN * (PLAN_WALL_M * B5_PLAN_UNIT + 0.2), floor_rect.get_corner(DR) + DOWN * (PLAN_WALL_M * B5_PLAN_UNIT + 0.2), color=PASTEL_CYAN)
        d_dim = dim_arrow(floor_rect.get_corner(DR) + RIGHT * (PLAN_WALL_M * B5_PLAN_UNIT + 0.2), floor_rect.get_corner(UR) + RIGHT * (PLAN_WALL_M * B5_PLAN_UNIT + 0.2), color=PASTEL_CYAN)
        w_on, d_on = ValueTracker(0.0), ValueTracker(0.0)

        def area():
            return w_on.get_value() * ROOM_W_M * d_on.get_value() * ROOM_D_M

        w_live = _live(
            lambda: rf"{label_number(w_on.get_value() * ROOM_W_M)}\,\mathrm{{m}}",
            np.array([floor_rect.get_center()[0], floor_rect.get_bottom()[1] - PLAN_WALL_M * B5_PLAN_UNIT - 0.52, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )
        d_live = _live(
            lambda: rf"{label_number(d_on.get_value() * ROOM_D_M)}\,\mathrm{{m}}",
            np.array([floor_rect.get_right()[0] + PLAN_WALL_M * B5_PLAN_UNIT + 0.45, floor_rect.get_center()[1] - 0.08, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_CYAN,
        )
        a_live = _live(
            lambda: rf"A_{{\mathrm{{N}}}} = {label_number(area())}\,\mathrm{{m^{{2}}}}",
            np.array([floor_rect.get_center()[0] - 0.35, floor_rect.get_bottom()[1] + 0.42, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )
        q_on = ValueTracker(0.0)
        q_live = _live(
            lambda: (rf"q_{{\mathrm{{i}}}} = \frac{{{label_number(total.get_value())}\,\mathrm{{W}}}}"
                     rf"{{{label_number(area())}\,\mathrm{{m^{{2}}}}}}"
                     rf" = {label_number(q_on.get_value() * total.get_value() / max(area(), 1e-6), 1)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}"),
            np.array([0.2, 1.35, 0.0]),
            size=BODY_FONT_SIZE + 2, color=COLOR_HEAT, edge="center",
        )

        tile = Square(side_length=B5_PLAN_UNIT, color=COLOR_HEAT, stroke_width=2.2, fill_color=COLOR_HEAT, fill_opacity=0.4).move_to(floor_rect.get_corner(DR) + np.array([-0.5, 0.5, 0.0]) * B5_PLAN_UNIT)
        tile_at = np.array([0.2, 0.42, 0.0])
        tile_tag = math_label(rf"\text{{{tr('per', 'je')}}}\;1\,\mathrm{{m^{{2}}}}\text{{:}}\;{label_number(PHI_INT_W / (ROOM_W_M * ROOM_D_M), 1)}\,\mathrm{{W}}", tile_at, size=BODY_FONT_SIZE, color=COLOR_HEAT)
        season = math_label(rf"\dot{{Q}}_{{\mathrm{{i}}}} \;\to\; \text{{{tr('heating season', 'Heizperiode')}}} \;\to\; Q_{{\mathrm{{i}}}}\;\text{{in}}\;\frac{{\mathrm{{kWh}}}}{{\mathrm{{a}}}}", [0.15, -0.42, 0.0], size=LABEL_FONT_SIZE - 1, color=PASTEL_WHITE)

        gone = [room["air"], *_shell(office), seated["group"], office["shelf"], server, lamp, socket["glyph"]]
        self.play(*[FadeOut(m) for m in gone], run_time=0.5)
        self.play(FadeIn(plan["group"]), FadeIn(plan_tag), run_time=0.7)
        self.add(w_live, d_live, a_live)
        self.play(
            Create(w_dim), Create(d_dim),
            w_on.animate.set_value(1.0), d_on.animate.set_value(1.0),
            run_time=1.2,
        )
        self.play(in_place(stage.transition("heating.internal-gains.sum.formula-to-density", source=row, target=row2)), stage.transition("heating.internal-gains.sum.formula-box-to-density", source=box, target=box2), run_time=1.4)
        row, box, items = row2, box2, {**items2, "a_n": items2["frac"][0][2]}
        ring = highlight_param(items, "a_n", color=PASTEL_CYAN)
        self.play(Create(ring), run_time=0.45)
        hold_for(self, self.NARRATION, "density")
        self.play(FadeOut(ring), run_time=0.25)

        ring = highlight_param(items, "q_int", color=COLOR_HEAT)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "din"))
        self.add(q_live)
        self.play(Create(ring), q_on.animate.set_value(1.0), run_time=1.2)
        self.play(FadeIn(_plan_grid(floor_rect, B5_PLAN_UNIT, a_live)), FadeIn(tile, scale=1.2), FadeIn(tile_tag), run_time=0.9)
        self.wait(2.6)
        self.play(FadeIn(season), run_time=1.4)
        hold_for(self, self.NARRATION, "din")
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
