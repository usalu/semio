

import functools
import importlib
import json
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
window_frame = _manim_module.window_frame
house_ground = _manim_module.house_ground
equation_row = _manim_module.equation_row
formula_panel = _manim_module.formula_panel
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_readout = _manim_module.math_readout
PANEL_EDGE = 1.8
math_panel = functools.partial(_manim_module.math_panel, edge_buff=PANEL_EDGE)
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
in_place = _manim_module.in_place
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
load_vo_timing = _manim_module.load_vo_timing
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
room_section = _manim_module.real_room_section
sun_glyph = _manim_module.sun_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
radiation_ray = _manim_module.radiation_ray
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
window_blind = _manim_module.window_blind
room_metre = _manim_module.room_metre
furnish = _manim_module.furnish
furnish_house = _manim_module.furnish_house
HOUSE_OCCUPANTS_SUMMER = _manim_module.HOUSE_OCCUPANTS_SUMMER
staffage = _manim_module.staffage
dim_arrow = _manim_module.dim_arrow
stacked_bar = _manim_module.stacked_bar
flow_animation = _manim_module.flow_animation
flow_guides = _manim_module.flow_guides
smooth_path = _manim_module.smooth_path
SAFE_LEFT = _manim_module.SAFE_LEFT
SAFE_TOP = _manim_module.SAFE_TOP
SAFE_RIGHT = _manim_module.SAFE_RIGHT

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Solare Einstrahlung"

# Mid-screen anchor for facade / charts / sections.
CONTENT_CENTER = UP * 0.25
WORKER_INSET_M = 1.2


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
_heating_solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.☀️solar-gains.🐍️")


def solar_cooling_example(area: float | None = None) -> dict[str, float]:
    """🪟 Apply the earlier heating window (or ``area`` of glazing) to the summer design irradiance and the external blind ``F_C`` of DIN 4108-2."""
    values = {"area": _heating_solar.WIN_A if area is None else area, "glass_share": _heating_solar.FF_GLASS,
              "glass_transmittance": _heating_solar.G_VALUE, "shading": _heating_solar.FC_BLIND, "irradiance": 800.0}
    values["load"] = values["area"] * values["glass_share"] * values["glass_transmittance"] * values["shading"] * values["irradiance"]
    return values


def _sun(pos):
    """🌞 The Heating series' sun — disc, soft corona and ring of ray ticks — at the size every Cooling part uses."""
    return _heating_solar._sun(pos)


#region Summer house
HOUSE_SCALE = 1.1
HOUSE_CENTER = np.array([-2.55, -0.35, 0.0])
SUN_HOUSE = np.array([-6.3, 2.4, 0.0])
BAND_EDGES_UM = (0.4, 0.75)
PLANCK_H, LIGHT_C, BOLTZMANN_K = 6.62607015e-34, 299792458.0, 1.380649e-23


def solar_band_shares(temperature: float = 5800.0) -> tuple[float, float, float]:
    """🌈 Shares of the sun's radiated energy in the ultraviolet (below 0.4 µm), visible (0.4 to 0.75 µm) and infrared (above 0.75 µm) band — Planck's law of a black body at ``temperature`` integrated numerically.

    https://en.wikipedia.org/wiki/Planck%27s_law
    """
    lam = np.logspace(np.log10(0.02), np.log10(200.0), 20000) * 1e-6
    radiance = lam ** -5 / np.expm1(PLANCK_H * LIGHT_C / (lam * BOLTZMANN_K * temperature))
    cumulative = np.concatenate([[0.0], np.cumsum(0.5 * (radiance[1:] + radiance[:-1]) * np.diff(lam))])
    below = [float(np.interp(edge * 1e-6, lam, cumulative) / cumulative[-1]) for edge in BAND_EDGES_UM]
    return below[0], below[1] - below[0], 1.0 - below[1]


def spectrum_strip(shares, center, width: float):
    """📊 One bar split into the ultraviolet, visible and infrared share of the sun's energy, with the band names above and the 0.4 / 0.75 µm limits below."""
    names = (tr("UV", "UV"), tr("visible light", "sichtbares Licht"), tr("infrared (heat)", "Infrarot (Wärme)"))
    colors = (P_BLUE, P_YELLOW, P_ORANGE)
    center = np.array(center, dtype=float)
    left, height = center[0] - width / 2, 0.34
    parts, cursor = [], left
    for name, share, color in zip(names, shares, colors):
        w = width * share
        seg = Rectangle(width=w, height=height, stroke_width=1.2, stroke_color=color, fill_color=color, fill_opacity=0.85).move_to([cursor + w / 2, center[1], 0])
        inner = Text(f"{label_number(100 * share)} %", font_size=LABEL_FONT_SIZE - 3, color=P_DEEP_DARK).move_to(seg)
        tag = Text(name, font_size=LABEL_FONT_SIZE - 3, color=color).next_to(seg, UP, buff=0.1)
        parts += [seg, inner, tag]
        cursor += w
    edges = [left + width * shares[0], left + width * (shares[0] + shares[1])]
    ticks = [Text(f"{tr('0.4', '0,4')} µm" if i == 0 else f"{tr('0.75', '0,75')} µm", font_size=LABEL_FONT_SIZE - 3, color=GREY_B).next_to(np.array([x, center[1] - height / 2, 0.0]), DOWN, buff=0.1)
             for i, x in enumerate(edges)]
    note = Text(tr("share of the sun's radiant energy (5800 K)", "Anteil an der Strahlungsenergie der Sonne (5800 K)"), font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    note.next_to(np.array([center[0], center[1] - height / 2 - 0.4, 0.0]), DOWN, buff=0.0)
    return VGroup(*parts, *ticks, note)


def house_beams(house, sun_c) -> dict:
    """☀️ Nine parallel sun rays at the facing side of ``house`` — three onto the roof slope, two into each window and two onto the wall between — each with its start, hit, entry and landing point; ``roof_facing`` is the direction of the slope's outward normal."""
    eave, peak = house["eave_left"], house["roof_peak"]
    along = (peak - eave) / np.linalg.norm(peak - eave)
    roof_normal = np.array([-along[1], along[0], 0.0])
    lower, upper = house["windows"]
    x_wall = float(house["bottom_left"][0])

    centre = np.array([x_wall, (lower["lintel"] + upper["sill"]) / 2, 0.0])

    def window_ys(win):
        low, high = lit_band(win["sill"], win["lintel"], win["wall"], centre - np.array(sun_c, dtype=float), margin=0.06)
        return [low + f * (high - low) for f in (0.6, 0.05)]

    gap = (lower["lintel"], upper["sill"])
    specs = [("roof", eave + (peak - eave) * u, roof_normal, None) for u in (0.3, 0.5, 0.7)]
    specs += [("window", np.array([x_wall, y, 0.0]), np.array([-1.0, 0.0, 0.0]), upper) for y in window_ys(upper)]
    specs += [("wall", np.array([x_wall, float(gap[0] + f * (gap[1] - gap[0])), 0.0]), np.array([-1.0, 0.0, 0.0]), None) for f in (0.3, 0.7)]
    specs += [("window", np.array([x_wall, y, 0.0]), np.array([-1.0, 0.0, 0.0]), lower) for y in window_ys(lower)]
    aim, starts = _heating_solar._parallel_starts(sun_c, [s[1] for s in specs], gap=0.62)
    decks = {id(lower): float(house["y_f"]), id(upper): float(house["level_1"].get_top()[1])}
    rays = []
    for (kind, hit, normal, win), start in zip(specs, starts):
        enter = land = None
        if win is not None:
            enter = hit + aim * (win["wall"] / aim[0])
            land = enter + aim * ((decks[id(win)] - enter[1]) / aim[1])
        rays.append({"kind": kind, "hit": hit, "normal": normal, "start": start, "enter": enter, "land": land})
    return {"rays": rays, "direction": aim, "roof_facing": float(np.arctan2(roof_normal[1], roof_normal[0]))}


TAG_CLEAR = 0.48


def irradiance_panel(beams: dict, metre: float) -> dict:
    """📐 One square metre of the façade, upright on the wall between the windows, with the beam tube that falls on it — the picture of "W per m²"."""
    walls = [r for r in beams["rays"] if r["kind"] == "wall"]
    aim = beams["direction"]
    mid = sum(r["hit"] for r in walls) / len(walls)
    a, b = mid + DOWN * metre / 2, mid + UP * metre / 2
    reach = 0.8 * min(float(np.linalg.norm(r["hit"] - r["start"])) for r in walls)
    tube = Polygon(a, b, b - aim * reach, a - aim * reach, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.14).set_z_index(0)
    plate = Line(a, b, color=P_YELLOW, stroke_width=6).set_z_index(6)
    across = np.array([-aim[1], aim[0], 0.0])
    across = across if across[1] > 0 else -across
    lowest = min(float(np.dot(r["hit"] - mid, across)) for r in beams["rays"])
    tag = math_label(r"1\,\mathrm{m^2}", mid - aim * reach * 0.5 + across * (lowest - TAG_CLEAR), size=LABEL_FONT_SIZE, color=P_YELLOW).set_z_index(8)
    return {"group": VGroup(tube, plate, tag), "anchor": mid, "plate": plate, "tube": tube}
#endregion


#region Summer room
SUN_ROOM = np.array([-6.3, 2.2, 0.0])
ROOM_METRE = 1.05
ROOM_X_L = -5.0
ROOM_Y_C = 0.5
ROOM_CLEAR_M = (4.9, 2.5)
SILL_M = 0.6
WORKER_INSET_M, GUEST_INSET_M = 1.9, 3.4
CASCADE_X0, CASCADE_DX, CASCADE_W = 3.7, 0.9, 0.52
CASCADE_BASE, CASCADE_UNIT = -1.1, 1.0
SLOT_C = np.array([2.2, 0.32, 0.0])
RESULT_AT = np.array([6.75, 2.2, 0.0])
GLASS_SPLIT = (("direct", _heating_solar.SHARE_T, P_YELLOW), ("inward", _heating_solar.SHARE_IN, P_ORANGE),
               ("outward", _heating_solar.SHARE_OUT, P_RED), ("reflected", _heating_solar.SHARE_R, P_WHITE))


def irradiance_card(center, *, width: float, size: float = FORMULA_FONT_SIZE):
    """🌞 Readable card of the design irradiance: its symbol, the value and a note — per square metre of façade on the wide card, the peak of the west façade on the narrow one."""
    value = VGroup(math_label(r"I_{\mathrm{s,max}}", size=size, color=P_YELLOW), math_label(rf"=\;800\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", size=size, color=P_YELLOW)).arrange(DOWN if width < 3 else RIGHT, buff=0.12 if width < 3 else 0.2)
    note = Text(tr("design value:\npeak of the\nwest façade", "Bemessungswert:\nhöchste Spitze\nder Westfassade") if width < 3 else tr("on every square metre of façade", "auf jeden Quadratmeter Fassade"),
                font_size=LABEL_FONT_SIZE - 2, color=P_WHITE, line_spacing=0.8)
    body = VGroup(value, note).arrange(DOWN, buff=0.16)
    return VGroup(window_frame(width, body.height + 0.4, color=P_YELLOW), body).move_to(np.array(center, dtype=float))


def summer_room() -> dict:
    """🏠 Office section at the room metre — clear 4.9 × 2.5 m with the 1.2 × 1.6 m window on its sill height — and the parallel direction of the sun (high summer position) onto the middle of the glass.

    https://www.detail.de/de_en/sonnenschutz
    """
    w, h = ROOM_CLEAR_M[0] * ROOM_METRE, ROOM_CLEAR_M[1] * ROOM_METRE
    room = room_section(np.array([ROOM_X_L + w / 2, ROOM_Y_C, 0.0]), w=w, h=h,
                        window=(SILL_M / ROOM_CLEAR_M[1], (SILL_M + _heating_solar.WIN_H) / ROOM_CLEAR_M[1]))
    window = room["windows"][0]
    mid = np.array([window["outer"], (room["win_lo"] + room["win_hi"]) / 2, 0.0])
    aim = (mid - SUN_ROOM) / np.linalg.norm(mid - SUN_ROOM)
    return {"room": room, "metre": room_metre(room["h"]), "window": window, "direction": aim,
            "elevation": float(np.degrees(np.arcsin(-aim[1])))}


def lit_band(low: float, high: float, wall: float, aim, margin: float = 0.05) -> tuple[float, float]:
    """🔆 Heights on the outer face between which a ray along ``aim`` crosses the whole wall inside the opening, from over the inner sill edge to under the lintel."""
    return low + margin - wall * float(aim[1] / aim[0]), high - margin


def reach_short_of_sun(start, heading, length: float, sun_c, gap: float = 0.62) -> float:
    """↗️ Length of a reflected ray from ``start`` along the unit ``heading``, at most ``length``, that ends before it comes nearer than ``gap`` to the sun's centre."""
    to_sun = np.asarray(sun_c, dtype=float) - np.asarray(start, dtype=float)
    along = float(np.dot(to_sun, heading))
    inside = gap ** 2 - (float(np.dot(to_sun, to_sun)) - along ** 2)
    return length if along <= 0 or inside <= 0 else min(length, along - float(np.sqrt(inside)))


def floor_patch_m(built: dict) -> tuple[float, float]:
    """🟨 Where the sun lands on the floor, in metres from the window's inner face: the near end belongs to the ray over the inner sill edge, the far end to the ray under the head."""
    room, aim, metre, wall = built["room"], built["direction"], built["metre"], built["window"]["wall"]
    cot = float(aim[0] / -aim[1])
    return tuple(float((y - room["y_f"]) / metre * cot) - wall / metre for y in lit_band(room["win_lo"], room["win_hi"], wall, aim))


def cascade_levels(example: dict) -> list[float]:
    """🪜 Effective glazing area in m² after each factor of the solar load: ``A``, ``A·F_F``, ``A·F_F·F_C`` and ``A·F_F·F_C·g⊥`` — multiplied by ``I_s,max`` the last one is ``Q̇_S`` in W."""
    return [float(v) for v in np.cumprod([example["area"], example["glass_share"], example["shading"], example["glass_transmittance"]])]
#endregion


#region 3D sun path
# One solar model drives both halves of Beat 1: the sun's 3D position over the
# cube house AND the time cursor of the orientation curves on the chart, whose
# values come from the clear-day table, never from hand-tuned bells.
def _cav_proj(x, y, z):
    """📐 Cavalier projection — south face true, north depth recedes up-left, so that the west face is visible."""
    return np.array([x - 0.42 * y, z + 0.26 * y, 0.0])


CLEAR_DAY = json.loads((Path(__file__).resolve().parent / "📈️clear-day" / "🔣️.json").read_text(encoding="utf-8"))
SUNRISE_H, SUNSET_H = (int(clock[:2]) + int(clock[3:]) / 60 for clock in (CLEAR_DAY["sunrise"], CLEAR_DAY["sunset"]))
LATITUDE = np.radians(CLEAR_DAY["latitudeDeg"])
DECLINATION = np.arctan(-np.cos(np.radians(15.0 * (SUNSET_H - 12.0))) / np.tan(LATITUDE))
DESIGN_FACADE = "west"


def _sun_angles(h: float):
    """🧭 Solar elevation α and azimuth φ (0 = south, −east/+west) at solar time ``h`` on the clear day; the declination follows from the time of sunset.

    https://en.wikipedia.org/wiki/Solar_zenith_angle
    """
    turn = np.radians(15.0 * (np.clip(h, SUNRISE_H, SUNSET_H) - 12.0))
    up = np.sin(LATITUDE) * np.sin(DECLINATION) + np.cos(LATITUDE) * np.cos(DECLINATION) * np.cos(turn)
    west, south = np.cos(DECLINATION) * np.sin(turn), np.sin(LATITUDE) * np.cos(DECLINATION) * np.cos(turn) - np.cos(LATITUDE) * np.sin(DECLINATION)
    return float(np.arcsin(up)), float(np.arctan2(west, south))


def monotone_slopes(xs, ys):
    """📐 Knot slopes of the monotone cubic through ``ys``: flat at every local extreme, a weighted harmonic mean elsewhere, so the curve never overshoots a table value.

    https://en.wikipedia.org/wiki/Monotone_cubic_interpolation
    """
    step, rise = np.diff(xs), np.diff(ys) / np.diff(xs)
    slopes = np.zeros(len(xs))
    for k in range(1, len(xs) - 1):
        if rise[k - 1] * rise[k] > 0:
            a, b = 2 * step[k] + step[k - 1], step[k] + 2 * step[k - 1]
            slopes[k] = (a + b) / (a / rise[k - 1] + b / rise[k])
    return slopes


@functools.cache
def _clear_day_knots(name: str, part: str):
    """🪢 Table hours, values in W/m² and slopes of one orientation, closed with zero at sunrise and sunset; ``part`` is ``beam`` or ``total`` (beam plus diffuse)."""
    row = CLEAR_DAY["orientations"][name]
    values = np.array(row["beam"], dtype=float) + (np.array(row["diffuse"], dtype=float) if part == "total" else 0.0)
    hours = np.array(CLEAR_DAY["solarTimeH"], dtype=float)
    lit = (hours > SUNRISE_H) & (hours < SUNSET_H)
    xs, ys = np.concatenate([[SUNRISE_H], hours[lit], [SUNSET_H]]), np.concatenate([[0.0], values[lit], [0.0]])
    return xs, ys, monotone_slopes(xs, ys)


def clear_day_irradiance(name: str, h: float, part: str = "total") -> float:
    """📈 Irradiance in W/m² on one orientation at solar time ``h``, read from the clear-day table of 4 July at 50° N."""
    if not SUNRISE_H < h < SUNSET_H:
        return 0.0
    xs, ys, slopes = _clear_day_knots(name, part)
    k = int(np.searchsorted(xs, h, side="right")) - 1
    step = xs[k + 1] - xs[k]
    t = (h - xs[k]) / step
    return float((1 + 2 * t) * (1 - t) ** 2 * ys[k] + t * (1 - t) ** 2 * step * slopes[k] + t * t * (3 - 2 * t) * ys[k + 1] + t * t * (t - 1) * step * slopes[k + 1])


def clear_day_peak(name: str) -> tuple[float, float]:
    """⛰️ Solar time and value in W/m² of the highest table entry of one orientation."""
    xs, ys, _ = _clear_day_knots(name, "total")
    top = int(np.argmax(ys))
    return float(xs[top]), float(ys[top])
#endregion

#endregion


#region Beat1 – Maximum Solar Irradiance (I_s,max)
class Beat1_SolarIrradiance(Scene):
    NARRATION = [
        ("intro",
         "The largest summer heat source is still missing: direct solar radiation.",
         "Die größte sommerliche Wärmequelle fehlt jetzt noch: die direkte Sonnenstrahlung."),
        ("em",
         "Sunlight is an electromagnetic wave. Visible light and infrared heat radiation carry its energy to the building.",
         "Sonnenlicht ist eine elektromagnetische Welle. Sichtbares Licht und infrarote Wärmestrahlung tragen seine Energie zum Gebäude."),
        ("irradiance",
         r"How much of it arrives is described by the irradiance. Everything starts with its maximum $I_{\mathrm{s,max}}$, in watts per square metre.",
         r"Wie viel davon ankommt, beschreibt die Bestrahlungsstärke. Alles beginnt mit ihrem Maximum $I_{\mathrm{s,max}}$, in Watt pro Quadratmeter."),
        ("chart",
         "On a clear day in July the sun moves across the sky and draws curves: east in the morning, south at noon, west in the afternoon.",
         "An einem klaren Julitag wandert die Sonne über den Himmel und zeichnet Kurven: Ost am Morgen, Süd am Mittag, West am Nachmittag."),
        ("roof",
         "North stays low, and the roof gets the most. For a window, however, the façade it sits in is what counts.",
         "Nord bleibt niedrig, und am meisten bekommt das Dach. Für ein Fenster zählt aber die Fassade, in der es sitzt."),
        ("imax",
         r"Our window faces west. As the design value $I_{\mathrm{s,max}}$ we take its peak in the afternoon, about $800\,\mathrm{W/m^2}$.",
         r"Unser Fenster liegt im Westen. Als Bemessungswert $I_{\mathrm{s,max}}$ nehmen wir seine Spitze am Nachmittag, rund $800\,\mathrm{W/m^2}$."),
    ]
    TOPIC_ENDS = ("em", "imax")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Direct solar radiation", "Direkte Sonnenstrahlung"))
        din = _din_ref(_references.cite(("vdi-2078", "solar"), CLEAR_DAY["source"]["referenceId"]))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        house = detail_house_windows(house_section(HOUSE_CENTER, scale=HOUSE_SCALE))
        building = house["group"]
        metre = room_metre(house["storey_height"])
        ground = house_ground(house, summer=True, left=SAFE_LEFT, right=0.4)
        occupants = furnish_house(house, occupants=HOUSE_OCCUPANTS_SUMMER, rate=0.5)["group"]
        sun = _sun(SUN_HOUSE)
        beams = house_beams(house, SUN_HOUSE)
        aim = beams["direction"]
        outside = VGroup(*[_heating_solar._soft_ray(b["start"], b["hit"], width=2.4, opacity=0.85).set_z_index(1) for b in beams["rays"]])
        inside = VGroup(*[_heating_solar._soft_ray(b["enter"], b["land"], width=2.2, opacity=0.6, fade=False).set_z_index(1) for b in beams["rays"] if b["land"] is not None])
        through = VGroup(*[radiation_ray(b["hit"], b["enter"], color=P_YELLOW, stroke_width=1.8).set_stroke(opacity=0.55).set_z_index(5) for b in beams["rays"] if b["land"] is not None])
        glints = VGroup(*[radiation_ray(b["hit"], b["hit"] + _heating_solar._reflect(aim, b["normal"]) * 0.55, color=P_WHITE, stroke_width=1.6).set_stroke(opacity=0.45).set_z_index(5)
                          for b in beams["rays"] if b["land"] is None])
        rays = VGroup(outside, through, inside, glints)
        window_paths = [[b["start"], b["hit"], b["enter"], b["land"]] for b in beams["rays"] if b["land"] is not None]
        surface_paths = [[b["start"], b["hit"]] for b in beams["rays"] if b["land"] is None]

        def surface_spots(kind):
            return [b["hit"] for b in beams["rays"] if b["kind"] == kind]

        floor_spots = [b["land"] + UP * 0.03 for b in beams["rays"] if b["land"] is not None]

        def sunshine(rt):
            n = max(1, int(rt / 1.6))
            cycles = max(1.0, rt / 1.3)
            return [pulse_flashes(window_paths + surface_paths, P_YELLOW, repeats=n),
                    ripples(floor_spots[::2], r_max=0.5, color=P_ORANGE, cycles=cycles),
                    ripples(surface_spots("roof"), r_max=0.4, color=P_RED, cycles=cycles, facing=beams["roof_facing"]),
                    ripples(surface_spots("wall"), r_max=0.35, color=P_RED, cycles=cycles, facing=PI)]

        def heat(rt):
            n = max(1, int(rt / 1.6))
            return [pulse_flashes(window_paths + surface_paths, P_ORANGE, repeats=n, width=3.0)]

        band = solar_band_shares()
        strip = spectrum_strip(band, np.array([3.4, 0.95, 0.0]), 5.4)
        em_label = Text(tr("Light + heat radiation:\nelectromagnetic wave", "Licht + Wärmestrahlung:\nelektromagnetische Welle"),
                        font_size=LABEL_FONT_SIZE, color=P_YELLOW, line_spacing=0.8).move_to(np.array([3.4, 2.0, 0.0]))

        panel = irradiance_panel(beams, metre)
        irr_anchor = irradiance_card(np.array([3.5, 0.5, 0.0]), width=4.2)

        axes = Axes(
            x_range=[4, 20, 4],
            y_range=[0, 1000, 200],
            x_length=5.0,
            y_length=3.0,
            axis_config={"color": P_WHITE, "stroke_width": 2},
            tips=False,
        ).move_to(RIGHT * 3.7 + CONTENT_CENTER + UP * 0.14)

        x_labels = VGroup(*[
            Text(str(h), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(h, 0), DOWN, buff=0.14)
            for h in (4, 8, 12, 16, 20)
        ])
        y_labels = VGroup(*[
            Text(str(v), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(axes.c2p(4, v), LEFT, buff=0.14)
            for v in (200, 400, 600, 800, 1000)
        ])
        y_axis_name = math_label(tr(r"\text{Irradiance}\;\text{in}\;\mathrm{W/m^{2}}", r"\text{Bestrahlungsstärke}\;\text{in}\;\mathrm{W/m^{2}}"),
                                 size=LABEL_FONT_SIZE + 2, color=P_PRIMARY)
        y_axis_name.next_to(axes.c2p(4, 1000), UP, buff=0.62, aligned_edge=LEFT).shift(LEFT * 0.4)
        x_axis_name = Text(tr("Solar time in h (clear day, 4 July, 50° north)", "Sonnenzeit in h (klarer Tag, 4. Juli, 50° Nord)"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY)
        x_axis_name.next_to(axes.c2p(12, 0), DOWN, buff=0.4)

        cube_c = np.array([-3.85, -1.1, 0.0])
        cs, ch, orbit = 0.68, 0.84, 2.5

        def CV(x, y, z):
            return cube_c + _cav_proj(x, y, z)

        a0, b0, c0, d0 = CV(-cs, -cs, 0), CV(cs, -cs, 0), CV(cs, cs, 0), CV(-cs, cs, 0)
        a1, b1, c1, d1 = CV(-cs, -cs, ch), CV(cs, -cs, ch), CV(cs, cs, ch), CV(-cs, cs, ch)
        faces = {
            "south": Polygon(a0, b0, b1, a1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "east": Polygon(b0, c0, c1, b1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "west": Polygon(d0, a0, a1, d1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "north": Polygon(c0, d0, d1, c1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
            "roof": Polygon(a1, b1, c1, d1, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0),
        }
        solid_edges = VGroup(*[
            Line(p, q, color=P_WHITE, stroke_width=2.4)
            for p, q in ((a0, b0), (a0, d0), (a0, a1), (b0, b1), (d0, d1),
                         (a1, b1), (b1, c1), (c1, d1), (d1, a1))
        ])
        hidden_edges = VGroup(*[
            DashedLine(p, q, color=P_WHITE, stroke_width=1.4, dash_length=0.1, stroke_opacity=0.45)
            for p, q in ((c0, d0), (c0, b0), (c0, c1))
        ])
        face_tags = VGroup(
            Text("S", font_size=BODY_FONT_SIZE, color=P_CYAN).move_to((a0 + b0) / 2 + LEFT * 0.4 + UP * 0.17),
            Text("W", font_size=BODY_FONT_SIZE, color=P_GREEN).move_to((a0 + d0 + d1 + a1) / 4),
        )
        north_dir = _cav_proj(0, 1, 0)
        north_dir = north_dir / np.linalg.norm(north_dir)
        compass_base = np.array([-5.85, 1.25, 0.0])
        compass = VGroup(
            Arrow(compass_base, compass_base + north_dir * 0.75, buff=0,
                  color=P_TEAL, stroke_width=2.5, max_tip_length_to_length_ratio=0.22),
            Text("N", font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(compass_base + north_dir * 1.0),
        )
        cube = VGroup(*faces.values(), solid_edges, hidden_edges, face_tags)

        def sun_screen(h):
            a, p = _sun_angles(h)
            return cube_c + orbit * _cav_proj(-np.cos(a) * np.sin(p), -np.cos(a) * np.cos(p), np.sin(a))

        horizon = VMobject(stroke_width=0, fill_color=P_WHITE, fill_opacity=0.05).set_points_smoothly(
            [cube_c + orbit * _cav_proj(np.sin(t), np.cos(t), 0.0) for t in np.linspace(0, TAU, 49)])
        sun_path = DashedVMobject(
            VMobject(color=P_YELLOW, stroke_width=1.6, stroke_opacity=0.5).set_points_smoothly(
                [sun_screen(h) for h in np.linspace(SUNRISE_H, SUNSET_H, 33)]
            ),
            num_dashes=40,
        )
        path_tags = VGroup(
            Text(tr("East", "Ost"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(cube_c + orbit * RIGHT, RIGHT, buff=0.2).shift(UP * 0.1),
            Text(tr("South", "Süd"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).move_to(cube_c + 0.62 * orbit * _cav_proj(0, -1, 0)),
            Text("West", font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(cube_c + orbit * LEFT, DOWN, buff=0.14),
        )

        h_tr = ValueTracker(SUNRISE_H)
        roof_beam = max(CLEAR_DAY["orientations"]["roof"]["beam"])
        for name, face in faces.items():
            face.add_updater(lambda m, name=name: m.set_fill(
                P_YELLOW,
                opacity=0.75 * clear_day_irradiance(name, h_tr.get_value(), "beam") / roof_beam,
            ))

        colors = {"roof": P_YELLOW, "east": P_ORANGE, "south": P_CYAN, "west": P_GREEN, "north": P_WHITE}
        live_curves = VGroup(*[
            always_redraw(lambda n=n: axes.plot(
                lambda x: clear_day_irradiance(n, x),
                x_range=[4.0, float(np.clip(h_tr.get_value(), 4.06, 20.0))],
                color=colors[n], stroke_width=2.8,
            ))
            for n in colors
        ])
        time_cursor = always_redraw(lambda: DashedLine(
            axes.c2p(np.clip(h_tr.get_value(), 4.0, 20.0), 0),
            axes.c2p(np.clip(h_tr.get_value(), 4.0, 20.0), 1000),
            color=P_WHITE, stroke_width=1.2, dash_length=0.08, stroke_opacity=0.35,
        ))
        label_spots = {"roof": (12, 986), "east": (5.3, 700), "south": (12, 660), "west": (18.7, 700), "north": (10.0, 215)}
        letters = {"roof": tr("roof", "Dach"), "east": tr("E", "O"), "south": "S", "west": "W", "north": "N"}
        curve_labels = VGroup(*[Text(letters[n], font_size=BODY_FONT_SIZE, color=colors[n]).move_to(axes.c2p(*label_spots[n])) for n in colors])

        design = solar_cooling_example()["irradiance"]
        peak_hour, peak_value = clear_day_peak(DESIGN_FACADE)
        peak_line = DashedLine(axes.c2p(4, design), axes.c2p(20, design), color=P_YELLOW, stroke_width=1.6, dash_length=0.1, stroke_opacity=0.75)
        peak_dot = Dot(axes.c2p(peak_hour, peak_value), radius=0.07, color=P_YELLOW)
        eq_row, eq_box, eq_items = math_panel([
            ("i", r"I_{\mathrm{s,max}}", P_YELLOW), (None, r"\approx", P_WHITE),
            (None, rf"{label_number(design)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", P_YELLOW),
        ], size=BODY_FONT_SIZE, color=P_YELLOW)
        VGroup(eq_row, eq_box).shift(LEFT * 0.75)

        self.play(Create(building), FadeIn(ground), FadeIn(occupants), run_time=1.6)
        self.play(FadeIn(sun, scale=0.7), run_time=1.0)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.6 + 1.0)
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "em"))
        self.play(Succession(LaggedStart(*[Create(m, rate_func=linear) for m in outside], lag_ratio=0.1, run_time=0.9),
                             LaggedStart(*[Create(m, rate_func=linear) for m in (*through, *inside, *glints)], lag_ratio=0.05, run_time=0.5)),
                  FadeIn(em_label), FadeIn(strip), run_time=1.4)
        hold_for(self, self.NARRATION, "em", used=1.4, during=lambda rt: [*sunshine(rt), *heat(rt)])
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "irradiance"))
        self.play(FadeOut(em_label), FadeOut(strip), run_time=0.4)
        _until(self, 1.9, sunshine)
        self.play(FadeIn(irr_anchor), FadeIn(panel["group"]), *sunshine(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "irradiance", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "chart"))
        self.play(FadeOut(irr_anchor), FadeOut(panel["group"]), run_time=0.4)
        self.play(
            Create(axes), LaggedStart(*[FadeIn(m) for m in (*x_labels, *y_labels, y_axis_name, x_axis_name)], lag_ratio=0.06),
            FadeOut(rays), FadeOut(ground), FadeOut(occupants), run_time=0.9,
        )
        freeze_drawables(building)
        self.play(
            in_place(stage.transition("cooling.solar-radiation.geometry.building-to-cube", source=building, target=cube)),
            AnimationGroup(Create(sun_path), rate_func=squish_rate_func(smooth, 0.5, 1.0)), FadeIn(horizon, rate_func=squish_rate_func(smooth, 0.5, 1.0)),
            in_place(sun.animate.scale(0.55).move_to(sun_screen(SUNRISE_H)).build()),
            run_time=1.4,
        )
        key = VGroup(*[VGroup(Line(ORIGIN, RIGHT * 0.3, color=colors[n], stroke_width=3), Text(name, font_size=LABEL_FONT_SIZE - 1, color=colors[n])).arrange(RIGHT, buff=0.08)
                       for n, name in (("roof", tr("roof", "Dach")), ("east", tr("east", "Ost")), ("south", tr("south", "Süd")), ("west", tr("west", "West")), ("north", tr("north", "Nord")))]).arrange(RIGHT, buff=0.24)
        key.move_to(np.array([axes.c2p(12, 0)[0], axes.c2p(4, 1000)[1] + 0.3, 0.0]))
        self.play(FadeIn(path_tags), FadeIn(compass), FadeIn(key), run_time=0.4)
        sun.add_updater(lambda m: m.move_to(sun_screen(h_tr.get_value())))

        def clock():
            quarters = int(round(h_tr.get_value() * 4))
            return rf"{quarters // 4}{{\,:\,}}{quarters % 4 * 15:02d}"

        sun_read = math_readout(
            lambda: tr(rf"\text{{solar time}}\;{clock()}\quad\alpha = {label_number(np.degrees(_sun_angles(h_tr.get_value())[0]))}°",
                       rf"\text{{Sonnenzeit}}\;{clock()}\quad\alpha = {label_number(np.degrees(_sun_angles(h_tr.get_value())[0]))}°"),
            np.array([cube_c[0], 2.05, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW, edge="center",
        )
        self.add(live_curves, time_cursor, sun_read)
        self.play(h_tr.animate(rate_func=linear).set_value(SUNSET_H), run_time=4.2)

        static_curves = VGroup(*[
            axes.plot(lambda x, n=n: clear_day_irradiance(n, x), x_range=[4.0, 20.0], color=colors[n], stroke_width=2.8)
            for n in colors
        ])
        curve_of = dict(zip(colors, static_curves))

        def stress(*names):
            return [mob.animate.set_stroke(opacity=1.0 if n in names else 0.3, width=4.5 if n in names else 2.8) for n, mob in curve_of.items()]

        self.remove(live_curves, time_cursor)
        self.add(static_curves)
        self.play(LaggedStart(*[FadeIn(lbl) for lbl in curve_labels], lag_ratio=0.12), run_time=0.9)
        hold_for(self, self.NARRATION, "chart")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "roof"))
        self.play(*stress("north"), run_time=0.6)
        _until(self, 1.9)
        self.play(*stress("roof"), h_tr.animate.set_value(12.0), run_time=1.2)
        hold_for(self, self.NARRATION, "roof")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "imax"))
        self.play(*stress("west"), h_tr.animate.set_value(peak_hour), run_time=1.4)
        sun.clear_updaters()
        for face in faces.values():
            face.clear_updaters()
        _until(self, 2.4)
        self.play(Create(eq_box), run_time=0.5)
        self.play(in_place(stage.transition("cooling.solar-radiation.equation.sun-to-irradiance", source=sun, target=eq_items["i"])), run_time=1.0)

        ring = highlight_param(eq_items, "i", color=P_YELLOW)
        self.play(Create(ring), run_time=0.5)
        _until(self, 4.4)
        self.play(FadeIn(peak_dot), Flash(peak_dot.get_center(), color=P_YELLOW, line_length=0.14, flash_radius=0.16), run_time=0.7)
        _until(self, 6.2)
        self.play(Create(peak_line), FadeIn(eq_row[1]), FadeIn(eq_row[2]), run_time=0.8)
        hold_for(self, self.NARRATION, "imax")
        self.play(FadeOut(ring), FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 – Final Solar Cooling Load (Q̇_S)
class Beat5_SolarCoolingLoad(Scene):
    NARRATION = [
        ("intro",
         r"Now $I_{\mathrm{s,max}}$ becomes the solar cooling load. For this we still need area, glass share, shading and total solar energy transmittance.",
         r"Aus $I_{\mathrm{s,max}}$ wird nun die solare Kühllast. Dafür brauchen wir noch Fläche, Glasanteil, Sonnenschutz und Gesamtenergiedurchlassgrad."),
        ("area",
         "First, the window opening gives us the area $A$, from width and height.",
         "Die Fensteröffnung liefert uns zuerst die Fläche $A$, aus Breite und Höhe."),
        ("ff",
         r"But no radiation comes through the frame. That is why only the glass share $F_{\mathrm{F}}$ counts.",
         r"Durch den Rahmen kommt aber keine Strahlung. Deshalb zählt nur der Glasanteil $F_{\mathrm{F}}$."),
        ("fc",
         r"If there is shading on the outside, it lowers the load once more by the factor $F_{\mathrm{C}}$.",
         r"Hängt außen ein Sonnenschutz davor, senkt er die Last noch einmal mit dem Faktor $F_{\mathrm{C}}$."),
        ("g",
         r"Of the remaining radiation the glazing lets only the share $g_\perp$ into the room.",
         r"Von der übrigen Strahlung lässt die Verglasung nur den Anteil $g_\perp$ in den Raum."),
        ("irr",
         r"Finally we multiply everything by the irradiance $I_{\mathrm{s,max}}$, the peak on the west façade.",
         r"Zuletzt nehmen wir alles mal mit der Bestrahlungsstärke $I_{\mathrm{s,max}}$, der Spitze an der Westfassade."),
        ("result",
         r"Together this gives the solar cooling load $\dot{Q}_{\mathrm{S}}$, about $97\,\mathrm{W}$ for this window.",
         r"Zusammen ergibt das die solare Kühllast $\dot{Q}_{\mathrm{S}}$, für dieses Fenster etwa $97\,\mathrm{W}$."),
        ("meaning",
         "This is exactly the heat flow that the cooling system has to remove actively.",
         "Genau diesen Wärmestrom muss die Kühltechnik aktiv abführen."),
    ]
    TOPIC_ENDS = ("result",)

    def construct(self):
        apply_scene_style(self)
        example = solar_cooling_example()
        levels = cascade_levels(example)
        built = summer_room()
        room, metre, window, aim = built["room"], built["metre"], built["window"], built["direction"]
        y_f, gx = room["y_f"], window["outer"]

        subtitle = section_heading(tr("Solar cooling load", "Solare Kühllast"))
        din = _din_ref(_references.cite(("din-4108-2", "fc")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        sun = _sun(SUN_ROOM)
        ground = house_ground({"floor": room["floor"], "storey_height": 0.6 * room["h"]}, summer=True, left=SAFE_LEFT, right=room["x_l"] - room["wall"])
        worker = furnish("cooling-internal-gains-seated-worker", metre, room["y_f"], left=room["x_l"] + WORKER_INSET_M * metre, rate=0.5)
        guest = furnish("cooling-internal-gains-standing", metre, y_f, left=room["x_l"] + GUEST_INSET_M * metre, rate=0.5)
        shelf = furnish("ventilation-furnishing-bookshelf", metre, y_f, right=room["x_r"] - 0.05 * metre)
        occupants = VGroup(worker, guest, shelf)

        sun_low, sun_high = lit_band(room["win_lo"], room["win_hi"], window["wall"], aim)
        hits = [np.array([gx, y, 0.0]) for y in np.linspace(sun_high, sun_low, 6)]
        _, starts = _heating_solar._parallel_starts(SUN_ROOM, hits, gap=0.62)
        enters = [h + aim * (window["wall"] / aim[0]) for h in hits]
        lands = [e + aim * ((y_f - e[1]) / aim[1]) for e in enters]
        ray_paths = [[s, h, e, p] for s, h, e, p in zip(starts, hits, enters, lands)]
        outside = VGroup(*[_heating_solar._soft_ray(s, h, width=2.4, opacity=0.85).set_z_index(1) for s, h in zip(starts, hits)])
        through = VGroup(*[radiation_ray(h, e, color=P_YELLOW, stroke_width=1.8).set_stroke(opacity=0.55).set_z_index(5) for h, e in zip(hits, enters)])
        inside = VGroup(*[_heating_solar._soft_ray(e, p, width=2.2, opacity=0.6, fade=False).set_z_index(1) for e, p in zip(enters, lands)])
        patch = VGroup(Polygon(enters[0], enters[-1], lands[-1], lands[0], stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.1),
                       Line(lands[-1], lands[0], color=P_ORANGE, stroke_width=6, stroke_opacity=0.9).shift(UP * 0.03))
        warm_spots = [p + UP * 0.03 for p in lands[::2]]

        def solar_load(rt, r_max=0.75, paths=ray_paths):
            return [ripples(warm_spots, r_max=r_max, color=P_ORANGE, cycles=max(1.0, rt / 1.3)),
                    pulse_flashes(paths, P_YELLOW, repeats=max(1, int(rt / 1.6)))]

        eq_row, eq_box, eq_items = math_panel([
            ("q", r"\dot{Q}_{\mathrm{S}}", P_YELLOW), (None, "=", P_WHITE),
            ("A", "A", P_BLUE), (None, r"\cdot", P_WHITE),
            ("ff", r"F_{\mathrm{F}}", P_WHITE), (None, r"\cdot", P_WHITE),
            ("fv", r"F_{\mathrm{C}}", P_TEAL), (None, r"\cdot", P_WHITE),
            ("g", r"g_\perp", P_RED), (None, r"\cdot", P_WHITE),
            ("i", r"I_{\mathrm{s,max}}", P_YELLOW),
            (None, r"\quad\dot{Q}_{\mathrm{S}}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ], color=P_YELLOW, buff=0.12)

        w_win, h_win = _heating_solar.WIN_W, _heating_solar.WIN_H
        ow, oh = w_win * metre, h_win * metre
        ox0, ox1, oy0, oy1 = SLOT_C[0] - ow / 2, SLOT_C[0] + ow / 2, SLOT_C[1] - oh / 2, SLOT_C[1] + oh / 2
        frame_t = _heating_solar.FRAME_FACE * metre
        opening = Rectangle(width=ow, height=oh, color=P_BLUE, stroke_width=3).move_to(SLOT_C)
        opening_fill = Rectangle(width=ow, height=oh, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.3).move_to(SLOT_C)
        w_dim = dim_arrow([ox0, oy1 + 0.28, 0], [ox1, oy1 + 0.28, 0], color=P_BLUE)
        h_dim = dim_arrow([ox0 - 0.28, oy0, 0], [ox0 - 0.28, oy1, 0], color=P_BLUE)
        w_lbl = math_label(rf"{label_number(w_win, 1)}\,\mathrm{{m}}", np.array([SLOT_C[0], oy1 + 0.56, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE)
        h_lbl = math_label(rf"{label_number(h_win, 1)}\,\mathrm{{m}}", np.array([ox0 - 0.5, SLOT_C[1], 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="right")
        frame_bands = _heating_solar._bands(ox0, ox1, oy0, oy1, frame_t, color=P_WHITE, stroke_width=1.5, fill_color=P_WHITE, fill_opacity=0.45)
        glass_card = Rectangle(width=(w_win - 2 * _heating_solar.FRAME_FACE) * metre, height=(h_win - 2 * _heating_solar.FRAME_FACE) * metre,
                               color=P_CYAN, fill_color=P_CYAN, fill_opacity=0.18, stroke_width=2).move_to(SLOT_C)
        frame_detail = _heating_solar._frame_detail(ox0, ox1, oy0, oy1, frame_t)
        card = VGroup(opening, w_dim, h_dim, w_lbl, h_lbl)
        w_on, h_on, share_tr = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(1.0)
        a_read = VGroup(
            math_readout(lambda: rf"A = {label_number(w_on.get_value() * w_win, 1)}\,\mathrm{{m}} \cdot {label_number(h_on.get_value() * h_win, 1)}\,\mathrm{{m}}",
                         np.array([SLOT_C[0], oy0 - 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="center"),
            math_readout(lambda: rf"= {label_number(w_on.get_value() * h_on.get_value() * example['area'], 2)}\,\mathrm{{m^2}}",
                         np.array([SLOT_C[0], oy0 - 0.62, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="center"))
        ff_read = math_readout(
            lambda: rf"F_{{\mathrm{{F}}}} = \frac{{{label_number(share_tr.get_value() * example['area'], 2)}\,\mathrm{{m^2}}}}{{{label_number(example['area'], 2)}\,\mathrm{{m^2}}}}"
                    rf" = {label_number(share_tr.get_value(), 2)}",
            np.array([SLOT_C[0] - 0.15, oy0 - 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE, edge="center")

        a_tr, ff_tr, fc_tr, g_tr, i_tr = (ValueTracker(v) for v in (0.0, 1.0, 1.0, 1.0, 0.0))
        shown = [ValueTracker(0.0) for _ in range(4)]
        col_x = [CASCADE_X0 + CASCADE_DX * k for k in range(4)]
        col_color = (P_BLUE, P_WHITE, P_TEAL, P_RED)

        def level(k):
            return example["area"] * a_tr.get_value() * float(np.prod([t.get_value() for t in (ff_tr, fc_tr, g_tr)[:k]]))

        def stairs():
            group = VGroup()
            tint = interpolate_color(ManimColor(P_BLUE), ManimColor(P_ORANGE), min(1.0, i_tr.get_value() / (0.25 * example["irradiance"])))
            for k, x in enumerate(col_x):
                vis = float(np.clip(shown[k].get_value(), 0.0, 1.0))
                if vis < 1e-3:
                    continue
                h = max(level(k) * CASCADE_UNIT, 1e-3)
                group.add(Rectangle(width=CASCADE_W, height=h, stroke_width=1.2, stroke_color=tint, fill_color=tint,
                                    fill_opacity=0.85 * vis).move_to([x, CASCADE_BASE + h / 2, 0]))
                lost = (level(k - 1) - level(k)) * CASCADE_UNIT if k else 0.0
                if lost > 1e-3:
                    group.add(Rectangle(width=CASCADE_W, height=lost, stroke_width=1.2, stroke_color=col_color[k], fill_color=col_color[k],
                                        fill_opacity=0.25 * vis).move_to([x, CASCADE_BASE + h + lost / 2, 0]))
            return group

        def value_src(k):
            irr = i_tr.get_value()
            return rf"{label_number(level(k), 2)}\,\mathrm{{m^2}}" if irr <= 0.0 else rf"{label_number(level(k) * irr)}\,\mathrm{{W}}"

        def value_at(k):
            return np.array([col_x[k], CASCADE_BASE + max(level(max(k - 1, 0)), level(k)) * CASCADE_UNIT + 0.24, 0.0])

        track = always_redraw(stairs)
        values = [math_readout(lambda k=k: value_src(k), lambda k=k: value_at(k), size=LABEL_FONT_SIZE - 2, color=col_color[k], edge="center") for k in range(4)]
        axis = Line([col_x[0] - 0.45, CASCADE_BASE, 0], [col_x[-1] + 0.45, CASCADE_BASE, 0], color=P_WHITE, stroke_width=2)
        heads = [math_label(src, np.array([x, CASCADE_BASE - 0.3, 0.0]), size=LABEL_FONT_SIZE + 1, color=c)
                 for x, src, c in zip(col_x, ("A", r"F_{\mathrm{F}}", r"F_{\mathrm{C}}", r"g_\perp"), col_color)]
        head_area = Text(tr("effective glazing area", "wirksame Glasfläche"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([(col_x[0] + col_x[-1]) / 2, 1.62, 0.0]))
        head_power = Text(tr("power into the room", "Leistung im Raum"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).move_to(head_area)

        sash = window["sash"][0]
        frame = SurroundingRectangle(sash, buff=0.04, corner_radius=0, color=P_WHITE, stroke_width=2.4)
        blind_glyph = window_blind(window, metre)
        blind, slats = blind_glyph["group"], blind_glyph["slats"]
        lbl_blind = Text(tr("Venetian blind", "Raffstore"), font_size=LABEL_FONT_SIZE, color=P_TEAL)
        lbl_blind.move_to(np.array([max(blind.get_center()[0], SAFE_LEFT + lbl_blind.width / 2 + 0.05), room["floor"].get_bottom()[1] - 0.42, 0.0]))
        blind_leader = Line(np.array([blind.get_center()[0], lbl_blind.get_top()[1] + 0.05, 0.0]), blind.get_bottom() + DOWN * 0.04,
                            color=P_TEAL, stroke_width=1.4, stroke_opacity=0.8)

        self.play(Create(room["group"]), FadeIn(ground), FadeIn(occupants), run_time=1.8)
        self.play(FadeIn(sun, scale=0.7), run_time=0.7)
        self.play(LaggedStart(*[Succession(Create(a, rate_func=linear), Create(b, rate_func=linear), Create(c, rate_func=linear))
                                for a, b, c in zip(outside, through, inside)], lag_ratio=0.2), run_time=1.6)
        self.play(room["air"].animate.set_fill(P_RED, opacity=0.08), FadeIn(patch), *solar_load(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.8 + 0.7 + 1.6 + 1.6, during=solar_load)

        def factor_read(src, color):
            return math_readout(src, np.array([SLOT_C[0], oy1 + 0.95, 0.0]), size=LABEL_FONT_SIZE + 1, color=color, edge="center")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "area"))
        values[0].add_updater(lambda m: m.set_opacity(float(np.clip(level(0) / 0.2, 0.0, 1.0))), call_updater=True)
        self.add(track, axis, values[0])
        ring = highlight_param(eq_items, "A", color=P_BLUE)
        self.play(Create(opening), FadeIn(opening_fill), *solar_load(1.2), run_time=1.2)
        _until(self, 2.2, solar_load)
        self.play(Create(eq_box), *[FadeIn(part) for part in eq_row[:3]], run_time=0.7)
        self.add(a_read)
        self.play(Create(w_dim), FadeIn(w_lbl), w_on.animate.set_value(1.0), run_time=0.7)
        self.play(Create(h_dim), FadeIn(h_lbl), h_on.animate.set_value(1.0), Indicate(room["glass"], color=P_BLUE, scale_factor=1.0),
                  a_tr.animate.set_value(1.0), shown[0].animate.set_value(1.0), FadeIn(heads[0]), FadeIn(head_area), Create(ring), run_time=0.9)
        hold_for(self, self.NARRATION, "area", during=solar_load)
        self.play(FadeOut(ring), run_time=0.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ff"))
        ring = highlight_param(eq_items, "ff", color=P_WHITE)
        self.play(FadeOut(a_read), FadeOut(opening_fill), run_time=0.4)
        self.play(FadeIn(frame_bands), FadeIn(frame_detail), FadeIn(glass_card), Create(frame), *solar_load(1.2), run_time=1.2)
        _until(self, 3.0, solar_load)
        self.add(values[1])
        self.play(FadeIn(ff_read), FadeIn(eq_row[3]), FadeIn(eq_row[4]),
                  ff_tr.animate.set_value(example["glass_share"]), share_tr.animate.set_value(example["glass_share"]),
                  shown[1].animate.set_value(1.0), FadeIn(heads[1]), Create(ring), *solar_load(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "ff", during=solar_load)
        self.play(FadeOut(ring), run_time=0.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fc"))
        ring = highlight_param(eq_items, "fv", color=P_TEAL)
        sx0, sx1, sy = 1.3, 2.84, 0.45
        scale_line = VGroup(Line([sx0, sy, 0], [sx1, sy, 0], color=P_WHITE, stroke_width=2),
                            *[Line([x, sy - 0.1, 0], [x, sy + 0.1, 0], color=P_WHITE, stroke_width=2) for x in (sx0, sx1)])
        end_l = VGroup(math_label("0", size=LABEL_FONT_SIZE), Text(tr("fully\nprotected", "voll\ngeschützt"), font_size=LABEL_FONT_SIZE - 3, color=GREY_B, line_spacing=0.8)).arrange(DOWN, buff=0.06)
        end_r = VGroup(math_label("1", size=LABEL_FONT_SIZE), Text(tr("no\nprotection", "ohne\nSchutz"), font_size=LABEL_FONT_SIZE - 3, color=GREY_B, line_spacing=0.8)).arrange(DOWN, buff=0.06)
        end_l.next_to(np.array([sx0, sy, 0.0]), DOWN, buff=0.14)
        end_r.next_to(np.array([sx1, sy, 0.0]), DOWN, buff=0.14)

        def sx(v):
            return sx0 + v * (sx1 - sx0)

        marker = Triangle(stroke_width=0, fill_color=P_TEAL, fill_opacity=1.0).scale(0.13).rotate(PI).move_to([sx(example["shading"]), sy + 0.22, 0])
        marker_lbl = math_label(rf"F_{{\mathrm{{C}}}} = {label_number(example['shading'], 2)}", np.array([sx(example["shading"]), sy + 0.5, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_TEAL)
        slot_ff = VGroup(card, frame_bands, frame_detail, glass_card, frame)
        rays_now = VGroup(outside, through, inside)
        strikes = []
        blind_ys = np.linspace(room["win_hi"] - 0.2, room["win_lo"] + 0.2, 6)
        _, blind_starts = _heating_solar._parallel_starts(SUN_ROOM, [np.array([gx, y, 0.0]) for y in blind_ys], gap=0.62)
        for y, start in zip(blind_ys, blind_starts):
            point = np.array([gx, y, 0.0])
            found = _heating_solar._first_slat_hit(slats, point, aim)
            if found is not None:
                strikes.append((start, *found))
        blocked = VGroup(*[_heating_solar._soft_ray(start, q, width=2.4, opacity=0.85).set_z_index(1) for start, q, _ in strikes])

        def face_normal(index):
            outer_end, inner_end = slats[index]
            axis_dir = (inner_end - outer_end) / np.linalg.norm(inner_end - outer_end)
            normal = np.array([-axis_dir[1], axis_dir[0], 0.0])
            return normal if float(np.dot(normal, -aim)) > 0 else -normal

        away = [aim - 2 * float(np.dot(aim, face_normal(i))) * face_normal(i) for _, _, i in strikes]
        reach = min(reach_short_of_sun(q, heading, 1.3, SUN_ROOM) for (_, q, _), heading in zip(strikes, away))
        bounced = VGroup(*[radiation_ray(q, q + heading * reach, color=P_YELLOW, stroke_width=2.2)
                           .set_stroke(opacity=0.55).set_z_index(5) for (_, q, _), heading in zip(strikes, away)])
        bounce_paths = [[b.get_start(), b.get_end(), r.get_end()] for b, r in zip(blocked, bounced)]
        residual_rays = []
        for _, _, i in strikes:
            tip = slats[i][1]
            y_glass = tip[1] + aim[1] * (gx - tip[0]) / aim[0]
            if sun_low <= y_glass <= sun_high:
                residual_rays.append(radiation_ray(tip, tip + aim * ((y_f - tip[1]) / aim[1]), color=P_YELLOW, stroke_width=1.4)
                                     .set_stroke(opacity=0.35).set_z_index(1))
        residual = VGroup(*residual_rays)
        rest_paths = [[r.get_start(), r.get_end()] for r in residual]
        blind.shift(UP * 1.1).set_opacity(0)
        self.add(blind)
        self.play(FadeOut(slot_ff), FadeOut(ff_read), run_time=0.4)
        self.play(blind.animate.shift(DOWN * 1.1).set_opacity(1), FadeIn(lbl_blind, shift=UP * 0.12), FadeIn(blind_leader),
                  FadeOut(outside), FadeOut(through), FadeOut(inside), FadeOut(patch), Create(blocked), run_time=1.6)
        self.play(LaggedStart(*[Create(b, rate_func=linear) for b in bounced], lag_ratio=0.08),
                  LaggedStart(*[Create(r) for r in residual], lag_ratio=0.1), run_time=1.0)

        def shaded(rt):
            return [ripples(warm_spots[:1], r_max=0.45, color=P_ORANGE, cycles=max(1.0, rt / 1.3)),
                    pulse_flashes(bounce_paths, P_YELLOW, repeats=max(1, int(rt / 1.6))),
                    pulse_flashes(rest_paths, P_YELLOW, repeats=max(1, int(rt / 1.6)), width=2.5)]

        _until(self, 3.1, shaded)
        self.add(values[2])
        self.play(FadeIn(scale_line), FadeIn(end_l), FadeIn(end_r), FadeIn(marker), FadeIn(marker_lbl), FadeIn(eq_row[5]), FadeIn(eq_row[6]),
                  fc_tr.animate.set_value(example["shading"]), shown[2].animate.set_value(1.0), FadeIn(heads[2]), Create(ring), *shaded(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "fc", during=shaded)
        self.play(FadeOut(ring), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "g"))
        ring = highlight_param(eq_items, "g", color=P_RED)
        g_bar = stacked_bar([(name, share, color) for name, share, color in GLASS_SPLIT], base=np.array([1.5, SLOT_C[1] - 0.85, 0.0]), width=0.4, unit=1.7, opacity=0.8)
        g_names = {"direct": tr("direct 50 %", "direkt 50 %"), "inward": tr("inward 10 %", "innen 10 %"),
                   "outward": tr("outward 20 %", "außen 20 %"), "reflected": tr("reflected 20 %", "refl. 20 %")}
        g_txt = VGroup(*[Text(g_names[name], font_size=LABEL_FONT_SIZE - 3, color=color).next_to(seg, RIGHT, buff=0.1)
                         for (name, _, color), seg in zip(GLASS_SPLIT, g_bar["bars"])])
        g_brace = Brace(VGroup(g_bar["bars"][0], g_bar["bars"][1]), LEFT, color=P_RED, buff=0.08)
        g_sym = math_label(rf"g_\perp = {label_number(example['glass_transmittance'], 2)}", np.array([1.7, g_bar["top"][1] + 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        slot_g = VGroup(g_bar["bars"], g_txt, g_brace, g_sym)
        glass_pane = window["sash"][0]
        crossings = [np.array([gx, tip_y, 0.0]) for tip_y in [slats[i][1][1] + aim[1] * (gx - slats[i][1][0]) / aim[0] for _, _, i in strikes]
                     if room["win_lo"] + 0.05 <= tip_y <= room["win_hi"] - 0.05]
        glass_stubs = VGroup(*[radiation_ray(c, c + np.array([-aim[0], aim[1], 0.0]) * 0.42, color=P_WHITE, stroke_width=1.6).set_stroke(opacity=0.6).set_z_index(5) for c in crossings])
        in_glass = np.array([window["outer"] + window["wall"] * 0.55, (room["win_lo"] + room["win_hi"]) / 2, 0.0])
        out_glass = np.array([window["outer"] + window["wall"] * 0.30, (room["win_lo"] + room["win_hi"]) / 2, 0.0])

        def glass_heat(rt):
            cycles = max(1.0, rt / 1.4)
            return [*shaded(rt), ripples([in_glass + RIGHT * 0.02], r_max=0.5, color=P_ORANGE, cycles=cycles, facing=0.0),
                    ripples([out_glass + LEFT * 0.02], r_max=0.8, color=P_RED, cycles=cycles, facing=PI)]

        self.play(glass_pane.animate.set_fill(P_RED, opacity=0.55), FadeIn(glass_stubs), *shaded(1.2), run_time=1.2)
        _until(self, 2.0, glass_heat)
        self.play(*[FadeOut(part) for part in (scale_line, end_l, end_r, marker, marker_lbl)], *glass_heat(0.4), run_time=0.4)
        self.play(FadeIn(slot_g), FadeIn(eq_row[7]), FadeIn(eq_row[8]), g_tr.animate.set_value(example["glass_transmittance"]), shown[3].animate.set_value(1.0),
                  FadeIn(heads[3]), Create(ring), *glass_heat(1.3), run_time=1.3)
        self.add(values[3])
        hold_for(self, self.NARRATION, "g", during=glass_heat)
        self.play(FadeOut(ring), run_time=0.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "irr"))
        ring = highlight_param(eq_items, "i", color=P_YELLOW)
        irr_card = irradiance_card(SLOT_C + LEFT * 0.25, width=2.3, size=LABEL_FONT_SIZE)
        self.play(FadeOut(slot_g), FadeOut(head_area), run_time=0.4)
        _until(self, 1.4, shaded)
        self.play(FadeIn(irr_card), FadeIn(head_power), FadeIn(eq_row[9]), FadeIn(eq_row[10]), i_tr.animate.set_value(example["irradiance"]), Create(ring), *shaded(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "irr", during=shaded)
        self.play(FadeOut(ring), run_time=0.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "result"))
        result = math_label(
            rf"\dot{{Q}}_{{\mathrm{{S}}}} = {label_number(example['area'], 2)}\,\mathrm{{m^2}} \cdot {label_number(example['glass_share'], 2)}"
            rf" \cdot {label_number(example['shading'], 2)} \cdot {label_number(example['glass_transmittance'], 2)}"
            rf" \cdot {label_number(example['irradiance'])}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^2}}}} \approx {label_number(round(example['load']))}\,\mathrm{{W}}",
            RESULT_AT, size=LABEL_FONT_SIZE, color=P_YELLOW, edge="right")
        ring = highlight_param(eq_items, "q", color=P_YELLOW)
        ring_col = SurroundingRectangle(values[3], buff=0.08, corner_radius=0, color=P_YELLOW, stroke_width=3)
        _until(self, 1.0, shaded)
        self.play(Create(ring), room["air"].animate.set_fill(P_RED, opacity=0.16), *shaded(1.3), run_time=1.3)
        _until(self, 3.4, shaded)
        self.play(FadeIn(result), Create(ring_col), *shaded(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "result", during=shaded)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "meaning"))
        diffuser = staffage("cooling-system-sizing-diffuser", unit=metre, anchor=np.array([room["x_l"] + 2.5 * metre, room["y_c"], 0.0]))
        diffuser.shift(UP * (room["y_c"] - diffuser.get_top()[1]))
        out_y = room["y_c"] - 0.12 * metre
        cool = VGroup(*[smooth_path([np.array([*p, 0.0]) for p in pts]) for pts in (
            [(diffuser.get_center()[0] - 0.2, out_y - 0.05), (room["x_l"] + 1.5 * metre, room["y_c"] - 0.35 * metre), (room["x_l"] + 0.95 * metre, y_f + 0.55 * metre)],
            [(diffuser.get_center()[0] - 0.12, out_y - 0.05), (room["x_l"] + 1.9 * metre, room["y_c"] - 0.5 * metre), (room["x_l"] + 1.2 * metre, y_f + 0.35 * metre)],
            [(diffuser.get_center()[0] + 0.2, out_y - 0.05), (room["x_l"] + 3.1 * metre, room["y_c"] - 0.4 * metre), (room["x_l"] + 3.2 * metre, y_f + 1.9 * metre)],
        )])
        chip = VGroup(Text(tr("cooling removes", "Kühlung führt ab"), font_size=LABEL_FONT_SIZE - 2, color=P_CYAN),
                      math_label(rf"\dot{{Q}}_{{\mathrm{{S}}}} \approx {label_number(round(example['load']))}\,\mathrm{{W}}", size=LABEL_FONT_SIZE + 2, color=P_YELLOW)).arrange(DOWN, buff=0.1).move_to(SLOT_C + LEFT * 0.15 + UP * 0.15)

        def cooled(rt):
            return [flow_animation([(cool, P_CYAN, P_ORANGE)], waves=3, radius=0.05, cycles=max(1.0, rt / 2.6)), *shaded(rt)]

        self.play(FadeOut(irr_card), run_time=0.35)
        self.play(FadeIn(diffuser), FadeIn(chip), run_time=0.6)
        hold_for(self, self.NARRATION, "meaning", during=cooled)
        self.play(FadeOut(ring), FadeOut(ring_col), FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
