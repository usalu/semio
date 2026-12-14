"""🔥 Heating Module 4 — Interne Wärmegewinne.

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
watt_anchor = _manim_module.watt_anchor
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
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

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent topic title — Write once on Beat1, self.add() on later beats.
TITLE_DE = "Modul 4: Interne Wärmegewinne"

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
OFFICE_M = {"worker": 1.0, "box": 2.3, "server": 2.75, "lamp": 3.4, "shelf": 5.0}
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
B1_HOUSE_C = np.array([-0.2, -0.62, 0.0])
B1_HOUSE_SCALE = 1.4
B1_MOON = np.array([-5.5, 2.15, 0.0])
B1_THERMO_X = -3.95
B1_STARS = ((-6.3, 2.45), (-4.3, 2.5), (-3.4, 1.65), (-6.2, 0.95), (-4.4, 0.95),
            (3.5, 2.5), (5.0, 2.1), (6.2, 2.5), (4.2, 1.35), (5.9, 0.75))
B1_DIN_AT = np.array([4.7, 1.55, 0.0])
B1_FLAKES = 34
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
    bench = staffage("heating-internal-gains-bench-night", unit=metre, anchor=np.array([-5.55, ground_y, 0.0]))
    car = staffage("heating-internal-gains-car-parked", unit=metre, anchor=np.array([5.0, ground_y, 0.0]))
    walker = staffage_motion("heating-internal-gains-passer-by-night", unit=metre, anchor=np.array([-4.55, ground_y, 0.0]))
    return {"still": VGroup(ground, snow, drifts, bench, car), "walker": walker, "ground_y": ground_y}


def _snowfall(ground_y: float):
    """🌨️ Flakes drifting down either side of the house; the updater follows scene time so the fall never restarts between plays."""
    rng = np.random.default_rng(7)
    xs = np.concatenate([rng.uniform(-6.7, -4.9, B1_FLAKES // 2), rng.uniform(3.2, 6.7, B1_FLAKES - B1_FLAKES // 2)])
    phase, speed = rng.uniform(0, 1, B1_FLAKES), rng.uniform(0.05, 0.11, B1_FLAKES)
    top = 3.4
    flakes = VGroup(*[Dot(radius=0.028, color=PASTEL_WHITE, fill_opacity=0.75) for _ in range(B1_FLAKES)])
    clock = [0.0]

    def drift(group, dt):
        clock[0] += dt
        for i, flake in enumerate(group):
            u = (phase[i] + clock[0] * speed[i]) % 1.0
            flake.move_to(np.array([xs[i] + 0.12 * np.sin(2 * PI * (clock[0] * 0.3 + phase[i])), top - u * (top - ground_y), 0.0]))
            clear = 1.0 if xs[i] < 0 else float(np.clip((abs(flake.get_center()[1] - B1_DIN_AT[1]) - 0.2) / 0.3, 0.0, 1.0))
            flake.set_fill(opacity=0.75 * clear)

    flakes.add_updater(drift)
    drift(flakes, 0.0)
    return flakes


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
        _tag(tr("People", "Personen"), COLOR_PEOPLE, (x_l + 1.25 * metre, deck_top + 1.55 * metre), [worker["head"] + DOWN * 0.1]),
        _tag(tr("Devices", "Geräte"), COLOR_EQUIP, (x_r - 2.4 * metre, deck_top + 1.1 * metre), [laptop, server_c]),
        _tag(tr("People", "Personen"), COLOR_PEOPLE, (stander.get_center()[0], deck_bottom - 0.22), [stander.get_top() + DOWN * 0.1]),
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
         "Outside it is cold — the envelope is losing heat.",
         "Draußen ist es kalt — die Hülle verliert Wärme."),
        ("inside",
         "Inside, people, devices, and lights already make free heat.",
         "Drinnen erzeugen Personen, Geräte und Licht schon freie Wärme."),
        ("din",
         r"Those internal gains $Q_{\mathrm{i}}$ cut the annual heating demand $Q_{\mathrm{h}}$ in DIN V 4108-6. A design heating load after DIN EN 12831-1 usually ignores them.",
         r"Die internen Gewinne $Q_{\mathrm{i}}$ senken den Heizwärmebedarf $Q_{\mathrm{h}}$ nach DIN V 4108-6. Die Heizlast nach DIN EN 12831-1 lässt sie meist weg."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Cold outdoor air vs. internal sources", "Kalte Außenluft vs. interne Quellen"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "winter"))
        self.play(FadeIn(caption), run_time=0.3)

        house = house_section(B1_HOUSE_C, scale=B1_HOUSE_SCALE)
        air = _house_air(house)
        context = _winter_context(house)
        flakes = _snowfall(context["ground_y"])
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

        self.add(air, flakes)
        self.play(FadeIn(house["group"]), FadeIn(context["still"]), FadeIn(context["walker"]), FadeIn(moon, shift=DOWN * 0.15),
                  FadeIn(stars, lag_ratio=0.1), FadeIn(therm["group"]), FadeIn(therm["column"]), FadeIn(theta_e_live), run_time=1.4)
        self.play(therm["level"].animate.set_value((THETA_E_C + 11) / 40), theta_e.animate.set_value(THETA_E_C), air.animate.set_fill(COLOR_HEAT, opacity=0.08),
                  FadeIn(loss_guides), *loss_flow(2.0), run_time=2.0)
        hold_for(self, self.NARRATION, "winter", used=1.4 + 2.0, during=loss_flow)

        gains = _house_gains(house)

        def all_heat(rt):
            return [*loss_flow(rt), *_house_heat(gains, rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "inside"))
        self.play(LaggedStart(FadeIn(gains["people"]), FadeIn(gains["devices"]), FadeIn(gains["light"]), lag_ratio=0.35),
                  LaggedStart(*[FadeIn(t) for t in gains["tags"]], lag_ratio=0.3), FadeIn(theta_i_live), *loss_flow(1.6), run_time=1.6)
        self.play(LaggedStart(*[Create(r) for r in gains["rays"]], lag_ratio=0.1),
                  air.animate.set_fill(COLOR_HEAT, opacity=0.14), *loss_flow(1.6),
                  ripples(gains["warm"], r_max=0.35, color=COLOR_HEAT, cycles=1), run_time=1.6)
        hold_for(self, self.NARRATION, "inside", during=all_heat)

        din_tag = Text(_references.designation("din-v-4108-6"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to(B1_DIN_AT)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "din"))
        self.play(FadeIn(din_tag, shift=LEFT * 0.2), *all_heat(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "din", during=all_heat)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 — Persons Q̇_i,p
B2_SPLIT_UNIT = 3.4 / PHI_P_TOTAL_W
B2_SPLIT_AT = np.array([4.65, -0.38, 0.0])
B2_SPLIT_LIFT = 1.28


def _split_bar(sensible: ValueTracker, lift: ValueTracker):
    """⚖️ Horizontal bar of a seated person's 120 W: the sensible share that warms the room and the latent share carried off as vapour, ``lift`` above its resting height."""
    left = B2_SPLIT_AT[0] - 1.7

    def y():
        return B2_SPLIT_AT[1] + lift.get_value()

    def sensible_bar():
        w = max(0.002, sensible.get_value() * B2_SPLIT_UNIT)
        return Rectangle(width=w, height=0.34, stroke_width=1.2, color=COLOR_PEOPLE, fill_color=COLOR_PEOPLE, fill_opacity=0.78).move_to(
            np.array([left + w / 2, y(), 0.0]))

    def latent_bar():
        w0 = sensible.get_value() * B2_SPLIT_UNIT
        w = max(0.002, (PHI_P_TOTAL_W - PHI_P_W) * B2_SPLIT_UNIT * sensible.get_value() / PHI_P_W)
        return Rectangle(width=w, height=0.34, stroke_width=1.2, color=PASTEL_CYAN, fill_color=PASTEL_CYAN, fill_opacity=0.42).move_to(
            np.array([left + w0 + w / 2, y(), 0.0]))

    return always_redraw(sensible_bar), always_redraw(latent_bar), left


class Beat2_PersonenPhiP(Scene):
    NARRATION = [
        ("person",
         "One seated person already sheds sensible heat into the room.",
         "Eine sitzende Person gibt schon fühlbare Wärme in den Raum ab."),
        ("power",
         "That load is about eighty watts — roughly two thirds of a seated person's full output.",
         "Diese Last liegt bei etwa achtzig Watt — rund zwei Drittel einer sitzenden Person."),
        ("phi_p",
         r"We call the heat from persons $\dot{Q}_{\mathrm{i,p}}$ — a heat flow as a load at the room, unit watt.",
         r"Wir nennen die Personenwärme $\dot{Q}_{\mathrm{i,p}}$ — ein Wärmestrom als Last am Raum, Einheit Watt."),
    ]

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

        sensible, lift = ValueTracker(0.0), ValueTracker(B2_SPLIT_LIFT)
        sensible_bar, latent_bar, bar_left = _split_bar(sensible, lift)
        up = UP * B2_SPLIT_LIFT
        sensible_tag = Text(tr("sensible", "fühlbar"), font_size=LABEL_FONT_SIZE, color=COLOR_PEOPLE).move_to(np.array([bar_left + 0.9, B2_SPLIT_AT[1] - 0.45, 0.0])).shift(up)
        latent_tag = Text(tr("latent (vapour)", "latent (Dampf)"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(np.array([bar_left + 2.55, B2_SPLIT_AT[1] - 0.45, 0.0])).shift(up)
        total_tag = Text(tr("total output 120 W", "Gesamtabgabe 120 W"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([B2_SPLIT_AT[0], B2_SPLIT_AT[1] + 0.42, 0.0])).shift(up)
        sensible_w = math_label(rf"{label_number(PHI_P_W)}\,\mathrm{{W}}", size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([bar_left + 0.5 * PHI_P_W * B2_SPLIT_UNIT, B2_SPLIT_AT[1], 0.0]))
        latent_w = math_label(rf"{label_number(PHI_P_TOTAL_W - PHI_P_W)}\,\mathrm{{W}}", size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([bar_left + (PHI_P_W + 0.5 * (PHI_P_TOTAL_W - PHI_P_W)) * B2_SPLIT_UNIT, B2_SPLIT_AT[1], 0.0]))

        self.add(room["air"])
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(lamp), FadeIn(server),
                  FadeIn(socket["glyph"]), run_time=1.3)
        self.add(sensible_bar, latent_bar)
        self.play(*body_heat(1.6), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.05), sensible.animate.set_value(PHI_P_W),
                  FadeIn(sensible_tag), FadeIn(latent_tag), FadeIn(total_tag), run_time=1.6)
        hold_for(self, self.NARRATION, "person", used=1.3 + 1.6, during=body_heat)

        phi_p = ValueTracker(0.0)
        readout_at = np.array([office["at"](2.1), room["y_c"] - 0.55, 0.0])
        phi_p_live = _live(lambda: _watts("p", phi_p), readout_at, size=BODY_FONT_SIZE, color=COLOR_PEOPLE)
        leader = Line(readout_at + LEFT * 0.08, chest + UP * 0.05, color=COLOR_PEOPLE, stroke_width=1.4, stroke_opacity=0.6)
        anchor = watt_anchor(PHI_P_W, compare="seated", title=tr("a seated person", "eine sitzende Person"), color=PASTEL_YELLOW)
        anchor.move_to(np.array([4.65, 1.45, 0.0]))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "power"))
        self.add(phi_p_live)
        self.play(phi_p.animate.set_value(PHI_P_W), FadeIn(leader), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.1),
                  *body_heat(1.4), run_time=1.4)
        self.play(FadeIn(anchor, shift=LEFT * 0.25), lift.animate.set_value(0.0), *[m.animate.shift(-up) for m in (sensible_tag, latent_tag, total_tag)],
                  *body_heat(1.4), run_time=1.4)
        self.play(FadeIn(sensible_w), FadeIn(latent_w), *body_heat(0.8), run_time=0.8)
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
         "Plug loads join in — laptop and rack equipment warm the room.",
         "Steckdosenlasten kommen dazu — Laptop und Geräte wärmen den Raum."),
        ("spark",
         "Electricity becomes heat the moment it leaves the wall socket.",
         "Strom wird Wärme, sobald er die Steckdose verlässt."),
        ("phi_e",
         r"That equipment heat is $\dot{Q}_{\mathrm{i,e}}$ — again in watts.",
         r"Diese Geräteabwärme heißt $\dot{Q}_{\mathrm{i,e}}$ — wieder in Watt."),
    ]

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

        self.add(room["air"], total, *balance["bars"], balance["values"][0], total_live)
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(lamp), FadeIn(server), FadeIn(socket["glyph"]),
                  FadeIn(balance["axis"]), FadeIn(token_p), p_w.animate.set_value(PHI_P_W), run_time=1.2)
        self.play(*warm_heat(1.4), FadeIn(lap_tag), FadeIn(server_tag), Create(ticks), run_time=1.4)
        hold_for(self, self.NARRATION, "desk", used=1.2 + 1.4, during=warm_heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "spark"))
        server.rate = SERVER_WARM_RATE
        self.play(Create(cable_lines), Flash(out, color=COLOR_EQUIP, flash_radius=0.28, line_length=0.16), *warm_heat(0.9), run_time=0.9)
        self.add(balance["values"][1], balance["values"][2])
        self.play(*device_heat(1.3), Flash(lap_at, color=COLOR_HEAT, flash_radius=0.3, line_length=0.12), lap_w.animate.set_value(PHI_E_LAPTOP_W),
                  run_time=1.3)
        self.play(*device_heat(1.3), Flash(server_at, color=COLOR_EQUIP, flash_radius=0.5, line_length=0.16),
                  dev_w.animate.set_value(PHI_E_DEVICE_W), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.08),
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
         "Lighting shines onto the floor — and most of it becomes heat.",
         "Beleuchtung strahlt auf den Boden — und der Großteil wird Wärme."),
        ("waves",
         "Warm plumes rise from the lit patch back into the room air.",
         "Warme Schwaden steigen vom beleuchteten Fleck zurück in die Raumluft."),
        ("phi_l",
         r"Lighting heat is $\dot{Q}_{\mathrm{i,l}}$. Together: $\dot{Q}_{\mathrm{i,p}} + \dot{Q}_{\mathrm{i,e}} + \dot{Q}_{\mathrm{i,l}}$.",
         r"Lichtwärme ist $\dot{Q}_{\mathrm{i,l}}$. Zusammen: $\dot{Q}_{\mathrm{i,p}} + \dot{Q}_{\mathrm{i,e}} + \dot{Q}_{\mathrm{i,l}}$."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat from lighting", "Beleuchtungswärme"))
        din = _din_ref(_references.cite(("din-v-4108-6", "intern"), ("din-ts-18599-10", "intern")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "lamp"))
        self.play(FadeIn(caption), run_time=0.3)

        office = _office()
        room, y_f, at = office["room"], office["y_f"], office["at"]
        server, socket = _server(office, 0.0), _socket(office)
        lamp = _pendant(office, "heating-internal-gains-pendant-lamp-warm-up", rate=LAMP_WARM_RATE)
        bulb = _spot(lamp, 0.5, 0.15)
        reach = 0.8 * OFFICE_METRE
        rays = _light_rays(bulb, y_f + 0.02, (-reach, -reach / 2, 0.0, reach / 2, reach))
        floor_patch = Ellipse(width=2 * reach * 1.15, height=0.14, stroke_width=0, fill_color=COLOR_LIGHT, fill_opacity=0.35)
        floor_patch.move_to(np.array([bulb[0], y_f + 0.07, 0.0]))
        spots = [np.array([bulb[0] + dx * OFFICE_METRE, y_f + 0.1, 0.0]) for dx in (-0.25, 0.25, 0.6)]
        plumes = [smooth_path([p, p + np.array([0.12, 0.4, 0.0]), p + np.array([-0.1, 0.8, 0.0]),
                               p + np.array([0.05, 1.25, 0.0])]) for p in spots]

        def light(rt):
            return [ripples([bulb], r_max=0.8, color=PASTEL_RED, down=True, cycles=_cycles(rt)),
                    pulse_flashes(_ray_paths(rays), COLOR_LIGHT, repeats=max(1, round(rt / 1.6)), width=3.5)]

        def light_heat(rt):
            cyc = _cycles(rt, 1.5)
            return [*light(rt), ripples(spots, r_max=0.35, color=COLOR_HEAT, cycles=cyc),
                    flow_animation([(plumes, COLOR_HEAT, PASTEL_RED)], waves=3, radius=0.055, cycles=cyc)]

        p_w, lap_w, dev_w, l_w = (ValueTracker(0.0) for _ in range(4))
        balance = _balance([("p", COLOR_PEOPLE, p_w, 0.78), ("l", COLOR_EQUIP, lap_w, 0.78), ("s", COLOR_EQUIP, dev_w, 0.5), ("lamp", COLOR_LIGHT, l_w, 0.78)])
        total = ValueTracker(0.0)
        total.add_updater(lambda t: t.set_value(p_w.get_value() + lap_w.get_value() + dev_w.get_value() + l_w.get_value()))
        total_live = _sum_live(total, r"\Sigma")
        tokens = VGroup(_token("p", 0.0, PHI_P_W), _token("e", PHI_P_W, PHI_P_W + PHI_E_W))
        token_l = _token("l", PHI_P_W + PHI_E_W, PHI_INT_W)
        phi_l = ValueTracker(0.0)
        phi_l_at = np.array([at(1.5), room["y_c"] - 0.4, 0.0])
        phi_l_live = _live(lambda: _watts("l", phi_l), phi_l_at, size=BODY_FONT_SIZE, color=COLOR_LIGHT)
        phi_l.add_updater(lambda t: t.set_value(l_w.get_value()))

        self.add(room["air"], total, *balance["bars"], balance["axis"], *balance["values"][:3], total_live)
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(office["worker"]["group"]), FadeIn(office["shelf"]), FadeIn(server), FadeIn(socket["glyph"]),
                  FadeIn(balance["axis"]), FadeIn(tokens), p_w.animate.set_value(PHI_P_W), lap_w.animate.set_value(PHI_E_LAPTOP_W),
                  dev_w.animate.set_value(PHI_E_DEVICE_W), run_time=1.0)
        self.play(FadeIn(lamp, shift=DOWN * 0.15), run_time=0.7)
        self.add(phi_l, phi_l_live, balance["values"][3])
        self.play(
            LaggedStart(*[Create(r) for r in rays], lag_ratio=0.08),
            FadeIn(floor_patch),
            l_w.animate.set_value(PHI_L_W), FadeIn(token_l),
            run_time=1.3,
        )
        self.play(*light(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "lamp", used=1.0 + 0.7 + 1.3 + 1.4, during=light)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "waves"))
        self.play(*light_heat(1.5), room["air"].animate.set_fill(COLOR_HEAT, opacity=0.08), run_time=1.5)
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
B5_PLAN_C = np.array([-3.9, 0.60, 0.0])
B5_PLAN_UNIT = 0.66
PLAN_WALL_M = 0.36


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
    shelf = staffage("heating-internal-gains-plan-shelf", unit=unit, anchor=np.array([left + 4.55 * unit, top - 0.15 * unit, 0.0]))
    server = staffage("heating-internal-gains-plan-server", unit=unit, anchor=np.array([left + 3.2 * unit, top - 1.0 * unit, 0.0]))
    lamp = staffage("heating-internal-gains-plan-lamp", unit=unit, anchor=np.array([left + 3.0 * unit, top - 2.0 * unit, 0.0]))
    return {"floor": floor, "walls": walls, "glazing": glazing, "furniture": VGroup(worker, shelf, server, lamp),
            "group": VGroup(floor, walls, glazing, worker, shelf, server, lamp)}
#endregion


class Beat5_SummeUndDichte(Scene):
    NARRATION = [
        ("sources",
         "Persons, equipment, and lighting are the three internal sources.",
         "Personen, Geräte und Beleuchtung sind die drei internen Quellen."),
        ("sum",
         r"$\dot{Q}_{\mathrm{i}}$ equals $\dot{Q}_{\mathrm{i,p}} + \dot{Q}_{\mathrm{i,e}} + \dot{Q}_{\mathrm{i,l}}$ — the total free heat in watts.",
         r"$\dot{Q}_{\mathrm{i}}$ ist $\dot{Q}_{\mathrm{i,p}} + \dot{Q}_{\mathrm{i,e}} + \dot{Q}_{\mathrm{i,l}}$ — die gesamte freie Wärme in Watt."),
        ("density",
         r"Divide by the net floor area $A_{\mathrm{N}}$ to get watts per square metre.",
         r"Geteilt durch die Nettogrundfläche $A_{\mathrm{N}}$ ergibt Watt pro Quadratmeter."),
        ("din",
         r"Tabulated in DIN/TS 18599-10 — over the heating season it becomes $Q_{\mathrm{i}}$.",
         r"Tabellarisch in DIN/TS 18599-10 — über die Heizperiode wird daraus $Q_{\mathrm{i}}$."),
    ]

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
                    ripples([bulb], r_max=0.45, color=PASTEL_RED, down=True, cycles=cyc)]

        p_w, lap_w, dev_w, l_w = (ValueTracker(0.0) for _ in range(4))
        balance = _balance([("p", COLOR_PEOPLE, p_w, 0.78), ("l", COLOR_EQUIP, lap_w, 0.78), ("s", COLOR_EQUIP, dev_w, 0.5), ("lamp", COLOR_LIGHT, l_w, 0.78)])
        total = ValueTracker(0.0)
        total.add_updater(lambda t: t.set_value(p_w.get_value() + lap_w.get_value() + dev_w.get_value() + l_w.get_value()))
        total_live = _sum_live(total, r"\dot{Q}_{\mathrm{i}}")
        tokens = VGroup(_token("p", 0.0, PHI_P_W), _token("e", PHI_P_W, PHI_P_W + PHI_E_W), _token("l", PHI_P_W + PHI_E_W, PHI_INT_W))

        self.add(room["air"], total, *balance["bars"], balance["axis"], total_live)
        self.play(*[FadeIn(m) for m in _shell(office)], FadeIn(seated["group"]), FadeIn(office["shelf"]), FadeIn(server), FadeIn(lamp),
                  FadeIn(socket["glyph"]), FadeIn(balance["axis"]), run_time=1.2)
        steps = ((p_w, PHI_P_W, [seated["chest"]], COLOR_PEOPLE, tokens[0]),
                 (None, PHI_E_W, [seated["lap"], server_at], COLOR_EQUIP, tokens[1]),
                 (l_w, PHI_L_W, [bulb], COLOR_LIGHT, tokens[2]))
        for (tracker, watts, points, color, token), shown in zip(steps, ((0,), (1, 2), (3,))):
            self.add(*[balance["values"][i] for i in shown])
            moves = [tracker.animate.set_value(watts)] if tracker is not None else [lap_w.animate.set_value(PHI_E_LAPTOP_W), dev_w.animate.set_value(PHI_E_DEVICE_W)]
            self.play(*moves, FadeIn(token), *[Flash(p, color=color, flash_radius=0.35, line_length=0.14) for p in points],
                      *room_heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "sources", used=1.2 + 3.0, during=room_heat)

        row, box, items = math_panel(_sum_parts(["p", "e", "l"], lead="int"), edge_buff=FORMULA_EDGE_BUFF)
        targets = [items[f"phi_{k}"] for k in ("p", "e", "l")]
        rest = VGroup(*[m for m in row if all(m is not t for t in targets)])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sum"))
        self.play(
            stage.transition("heating.internal-gains.sum.source-tokens-into-formula", source=tokens, target=targets),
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
        self.play(stage.transition("heating.internal-gains.sum.subtitle-to-density", source=subtitle, target=density_sub), run_time=0.7)
        subtitle = density_sub

        row2, box2, items2 = math_panel([
            ("q_int", r"q_{\mathrm{i}}", COLOR_HEAT),
            (None, "=", PASTEL_WHITE),
            ("frac", rf"\frac{{{_q_dot('int')}}}{{\textcolor{{{PASTEL_CYAN}}}{{A_{{\mathrm{{N}}}}}}}}", PASTEL_WHITE),
            (None, r"\quad[q_{\mathrm{i}}] = \frac{\mathrm{W}}{\mathrm{m^{2}}}", PASTEL_WHITE),
        ], edge_buff=FORMULA_EDGE_BUFF)
        self.play(stage.transition("heating.internal-gains.sum.formula-to-density", source=row, target=row2), stage.transition("heating.internal-gains.sum.formula-box-to-density", source=box, target=box2), run_time=1.4)
        row, box, items = row2, box2, {**items2, "a_n": items2["frac"][0][2]}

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
            np.array([floor_rect.get_center()[0], floor_rect.get_bottom()[1] + 0.42, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )
        q_on = ValueTracker(0.0)
        q_live = _live(
            lambda: (rf"q_{{\mathrm{{i}}}} = \frac{{{label_number(total.get_value())}\,\mathrm{{W}}}}"
                     rf"{{{label_number(area())}\,\mathrm{{m^{{2}}}}}}"
                     rf" = {label_number(q_on.get_value() * total.get_value() / max(area(), 1e-6), 1)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}"),
            np.array([0.35, 0.75, 0.0]),
            size=BODY_FONT_SIZE, color=COLOR_HEAT, edge="center",
        )

        gone = [room["air"], *_shell(office), seated["group"], office["shelf"], server, lamp, socket["glyph"]]
        self.play(*[FadeOut(m) for m in gone], FadeIn(plan["group"]), FadeIn(plan_tag), run_time=1.1)
        self.add(w_live, d_live, a_live)
        self.play(
            Create(w_dim), Create(d_dim),
            w_on.animate.set_value(1.0), d_on.animate.set_value(1.0),
            run_time=1.2,
        )
        ring = highlight_param(items, "a_n", color=PASTEL_CYAN)
        self.play(Create(ring), run_time=0.45)
        hold_for(self, self.NARRATION, "density")
        self.play(FadeOut(ring), run_time=0.25)

        ring = highlight_param(items, "q_int", color=COLOR_HEAT)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "din"))
        self.add(q_live)
        self.play(Create(ring), q_on.animate.set_value(1.0), run_time=1.2)
        hold_for(self, self.NARRATION, "din")
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
