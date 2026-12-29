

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
CONTENT_TOP = _manim_module.CONTENT_TOP
chip = _manim_module.chip
stacked_bar = _manim_module.stacked_bar
side_labels = _manim_module.side_labels
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
house_section = _manim_module.house_section
detail_house_windows = _manim_module.detail_house_windows
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
staffage_height = _manim_module.staffage_height
furnish = _manim_module.furnish
sun_glyph = _manim_module.sun_glyph
shine = _manim_module.shine
pulse_flashes = _manim_module.pulse_flashes
ripples = _manim_module.ripples
window_opening = _manim_module.window_opening
window_card = _manim_module.window_card
labeled_axes = _manim_module.labeled_axes
math_row = _manim_module.math_row
in_place = _manim_module.in_place
thermometer_glyph = _manim_module.thermometer_glyph
clock_glyph = _manim_module.clock_glyph
meter = _manim_module.meter
set_meter = _manim_module.set_meter
bind_meter = _manim_module.bind_meter
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
dim_arrow = _manim_module.dim_arrow
highlight_param = _manim_module.highlight_param
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
_scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
daylight = _scenery.daylight
glow = _scenery.glow
warm_top = _scenery.warm_top
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
load_vo_timing = _manim_module.load_vo_timing

# 🗣️ Measured clause durations live in vo_timing.json.
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ One persistent chapter title — written once on Beat 1, re-added on later beats.
TITLE_DE = "Die Energiebilanz des Gebäudes"

# Carried over unchanged from the Ventilation, Heating and Cooling series so a viewer who
# watched those recognises each flow by its colour before reading its label.
LOSS_BLUE = semio_color("secondary")     # Transmission — 3_heating/2_conduction
VENT_BLUE = semio_color("secondary")     # Lüftung — 2_ventilation/
VENT_BLOCK = interpolate_color(ManimColor(VENT_BLUE), ManimColor(semio_color("dark")), 0.35).to_hex()  # its block in the loss stack, one step darker than the wall
SOLAR_YELLOW = semio_color("warning")  # Solare Gewinne — 3_heating/5_solar_heat_gain
INT_ORANGE = semio_color("tertiary")    # Interne Gewinne — 3_heating/4_internal_heat_gain
ETA_GREEN = semio_color("success")     # Ausnutzungsgrad
DEMAND_RED = semio_color("primary")    # Was die Anlage liefern muss

HOUSE_SCALE = 0.8
PANEL = {"size": FORMULA_FONT_SIZE - 4, "edge_buff": 1.86}


#region Example house
# One set of numbers for the whole chapter, taken from the running example (areas, U-values, volume,
# air change, heat capacity of air), so every bar and readout below is a product of drawn quantities.
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
SURFACE_SLUGS = ("wall", "roof", "windows", "floor")
_ENVELOPE = {name: (area, u) for name, area, u, _delta in _example.ENVELOPE}
_GROUND_DELTA = {name: delta for name, _a, _u, delta in _example.ENVELOPE}["Boden"]
_SURFACE_COLORS = (("Außenwand", LOSS_BLUE), ("Dach", semio_color("info")), ("Fenster", interpolate_color(ManimColor(LOSS_BLUE), ManimColor(P_WHITE), 0.6).to_hex()), ("Boden", semio_color("gray")))


def _surfaces_at(d_theta: float):
    """🧱 The four envelope surfaces at an indoor-outdoor difference; the floor always sees the ground at its own difference."""
    return [(n, _ENVELOPE[n][0], _ENVELOPE[n][1], _GROUND_DELTA if n == "Boden" else d_theta, c) for n, c in _SURFACE_COLORS]


def eta_heat(gamma: float, a: float = 2.0) -> float:
    """🔋 Utilisation factor of the gains η = (1 − γᵃ) / (1 − γᵃ⁺¹) with γ = Q_g / Q_l (DIN V 4108-6, 6.5)."""
    return a / (a + 1.0) if abs(gamma - 1.0) < 1e-9 else (1.0 - gamma ** a) / (1.0 - gamma ** (a + 1.0))


def _eta_cool(gamma: float, a: float = 2.0) -> float:
    """❄️ Utilisation factor of the losses η_c = (1 − γ⁻ᵃ) / (1 − γ⁻⁽ᵃ⁺¹⁾) with γ = Q_g / Q_l."""
    return a / (a + 1.0) if abs(gamma - 1.0) < 1e-9 else (1.0 - gamma ** -a) / (1.0 - gamma ** -(a + 1.0))


D_THETA_MONTH, D_THETA_JAN, D_THETA_JUL = 10.0, _example.D_THETA_WINTER_K, 6.0
D_THETA = D_THETA_MONTH
SURFACES = _surfaces_at(D_THETA_MONTH)
A_HUELLE = sum(a for _n, a, _u, _d, _c in SURFACES)
DU_WB = 0.05
DU_WB_UNPROVEN = 0.10
V_NET, N_AIR, RHO_C = _example.V_NET_M3, _example.N_AIR_PER_H, _example.C_LUFT_WH_M3_K
T_MONTH = 744.0
PHI_SURFACES = [u * a * d for _n, a, u, d, _c in SURFACES]
PHI_WB = DU_WB * A_HUELLE * D_THETA
PHI_V = V_NET * N_AIR * RHO_C * D_THETA
BAR_UNIT = 3.0 / (sum(PHI_SURFACES) + PHI_WB + PHI_V)


def loss_kwh(d_theta: float) -> float:
    """📉 Monthly losses Q_l = Q_T + Q_V in kWh."""
    phi = sum(u * a * d for _n, a, u, d, _c in _surfaces_at(d_theta)) + DU_WB * A_HUELLE * d_theta + V_NET * N_AIR * RHO_C * d_theta
    return phi * T_MONTH / 1000.0


A_WINDOW, G_VALUE, F_S = _ENVELOPE["Fenster"][0], _example.G_PERP, _example.F_S_WINTER
F_C, F_F, F_W = _example.F_C_NONE, _example.F_F, _example.F_W
I_S, I_S_JAN, I_S_JUL = 65.0, 26.0, 54.0
Q_I_SPEC, STOREYS, A_STOREY, DAYS = 45.0, 2, 80.0, 31.0
A_NET = STOREYS * A_STOREY
Q_INTERN = Q_I_SPEC * A_NET * DAYS / 1000.0


def solar_kwh(i_s: float) -> float:
    """☀️ Solar gains Q_S = A · I_s · g⊥ · F_S · F_C · F_F · F_W in kWh, every factor from the running example."""
    return A_WINDOW * G_VALUE * F_S * F_C * F_F * F_W * i_s


Q_SOLAR = solar_kwh(I_S)
Q_L, Q_G = loss_kwh(D_THETA_MONTH), Q_SOLAR + Q_INTERN
ETA_H = eta_heat(Q_G / Q_L)
Q_USABLE = ETA_H * Q_G
Q_L_JAN, Q_G_JAN = loss_kwh(D_THETA_JAN), solar_kwh(I_S_JAN) + Q_INTERN
ETA_JAN = eta_heat(Q_G_JAN / Q_L_JAN)
Q_USABLE_JAN = ETA_JAN * Q_G_JAN
Q_L_JUL, Q_G_JUL = loss_kwh(D_THETA_JUL), solar_kwh(I_S_JUL) + Q_INTERN
ETA_C = _eta_cool(Q_G_JUL / Q_L_JUL)
#endregion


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
#endregion


#region Shared visual motifs
# The through-line house: the Physical Fundamentals section every Heating and
# Cooling video draws, now carrying the four balance flows across one dashed
# envelope. Every beat of this chapter builds on the same geometry.

def _pts(*coords):
    """📍 Points on the z = 0 plane."""
    return [np.array([x, y, 0.0]) for x, y in coords]


def _home(center, scale: float = HOUSE_SCALE):
    """🏠 Section house plus the geometry every flow, person and label hangs on."""
    center = np.array(center, dtype=float)
    hs = detail_house_windows(house_section(center, scale))
    bl, br, tl, tr, peak = hs["bottom_left"], hs["bottom_right"], hs["top_left"], hs["top_right"], hs["roof_peak"]
    eave_l, eave_r = tl + LEFT * 0.26 * scale, tr + RIGHT * 0.26 * scale
    pad = 0.02 * scale
    roof_drop = 0.14 * scale
    left_top = hs["roof_wall_tops"]["left"][1] + RIGHT * pad
    right_top = hs["roof_wall_tops"]["right"][0] + LEFT * pad
    air = Polygon(
        np.array([hs["x_l"] + pad, hs["y_f"] + pad, 0.0]),
        np.array([hs["x_r"] - pad, hs["y_f"] + pad, 0.0]),
        right_top,
        peak + DOWN * (roof_drop + pad),
        left_top,
        stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.0,
    ).set_z_index(-1)
    return {
        "hs": hs, "group": hs["group"], "air": air, "scale": scale, "cx": float(center[0]),
        "x_l": float(bl[0]), "x_r": float(br[0]), "floor_y": float(bl[1]),
        "mid_y": float(hs["level_1"].get_center()[1]), "top_y": float(tl[1]),
        "peak": peak, "eave_l": eave_l, "eave_r": eave_r,
        "lo": hs["windows"][0], "up": hs["windows"][1],
    }


def _roof(H, side: str, u: float):
    """📐 Point on a roof slope (``u`` runs eave → ridge) and the unit normal pointing out of the house."""
    eave = H["eave_l"] if side == "l" else H["eave_r"]
    p = eave + (H["peak"] - eave) * u
    d = (H["peak"] - eave) if side == "l" else (eave - H["peak"])
    d = d / np.linalg.norm(d)
    return p, np.array([-d[1], d[0], 0.0])


def _envelope(H, off: float = 0.1, color=P_PRIMARY):
    """⭕ Dashed thermal envelope following the house shape at a constant distance — the boundary every balance flow crosses."""
    corners = _manim_module.envelope_points(H["hs"], off * H["scale"], floor=True)
    return DashedVMobject(Polygon(*corners, color=color, stroke_width=2.6), num_dashes=90, dashed_ratio=0.55)


def _metre(H) -> float:
    """🧮 Manim units per real metre at the storey scale."""
    return room_metre(H["mid_y"] - H["floor_y"])


def _stand(H, x: float):
    """🧍 Breathing thermal occupant at true scale, feet on the slab's top edge at ``x``."""
    return staffage_motion("shared-person-winter", unit=_metre(H), anchor=np.array([x, H["floor_y"], 0.0]))


def _heater(H):
    """♨️ Thermal panel radiator in side view at the storey metre, hung on the outer wall under the ground-floor window."""
    return staffage("shared-radiator-winter", unit=_metre(H), anchor=np.array([H["hs"]["x_l"] + 0.02, H["floor_y"], 0.0]))


def _residents(H, *, sunny: bool = False):
    """🛋️ Everyday life on the loss side — an occupant and the radiator downstairs, a catalog bookshelf and a reader upstairs left of where the heat-loss paths enter, all at the storey metre; ``sunny`` moves both to the inner wall, out of the sun."""
    unit = _metre(H)
    upper = H["mid_y"]
    if sunny:
        shelf = furnish("ventilation-furnishing-bookshelf", unit, upper, right=H["hs"]["x_r"] - 0.04)
        reader = furnish("ventilation-need-reader-upright", unit, upper, right=float(shelf.get_left()[0]) - 0.15)
    else:
        shelf = furnish("ventilation-furnishing-bookshelf", unit, upper, left=H["hs"]["x_l"] + 0.95)
        reader = furnish("ventilation-need-reader-upright", unit, upper, left=float(shelf.get_right()[0]) + 0.35)
    return VGroup(_stand(H, H["cx"] + 0.05), _heater(H), shelf, reader)


def _gains(H):
    """💡 The internal sources of both storeys — downstairs an occupant, a desk with its computer and a pendant lamp, upstairs a reader on a chair with a pendant lamp under the roof — each with its warm point; the window side stays free for the radiator and the sun."""
    cx, fy = H["cx"], H["floor_y"]
    unit = _metre(H)
    slab = H["hs"]["level_1"]
    person = _stand(H, cx - 0.1)
    desk = furnish("shared-desk", unit, fy, right=H["hs"]["x_r"] - 0.2 * unit)
    desk_x = float(desk.get_left()[0])
    screen = np.array([desk_x + 0.6 * unit, fy + 1.0 * unit, 0.0])
    lamp_group = staffage("shared-lamp-winter", unit=unit)
    lamp_group.shift(np.array([desk_x - 0.12, float(slab.get_bottom()[1]), 0.0]) - lamp_group.get_top())
    reader = furnish("ventilation-need-reader-upright", unit, float(slab.get_top()[1]), right=H["hs"]["x_r"] - 0.9 * unit, mirror=True)
    upper_lamp = staffage("shared-lamp-winter", unit=unit)
    lamp_dx = 0.2 * H["scale"]
    slope = float(H["peak"][1] - H["top_y"]) / float(H["eave_r"][0] - H["peak"][0])
    upper_lamp.shift(np.array([cx + lamp_dx, float(H["peak"][1]) - 0.14 * H["scale"] - slope * lamp_dx, 0.0]) - upper_lamp.get_top())
    return {
        "person": person, "lamp": lamp_group, "device": desk, "screen": screen, "reader": reader, "upper_lamp": upper_lamp,
        "sources": VGroup(person, desk, lamp_group, reader, upper_lamp),
        "people": [warm_top(person), warm_top(reader)],
        "bulbs": [lamp_group.get_bottom() + UP * 0.06, upper_lamp.get_bottom() + UP * 0.06],
        "ground_sources": [person.get_center() + UP * 0.08, screen, lamp_group.get_bottom()],
        "upper_sources": [reader.get_center() + UP * 0.08, upper_lamp.get_bottom()],
    }


def _open_sash(H):
    """🪟 The ground-floor casement in its open position, drawn on the layer of the closed one — the two are exchanged when the window opens or closes."""
    window = H["lo"]
    return window_opening(window, fraction=0.8).set_z_index(max(4, window["group"].z_index))


def _life(H, up, down=()):
    """🔥 Heat ripples of warm things in the house as one living mobject and the tracker that turns them up and down; everything created in one scene radiates in the same beat."""
    level = ValueTracker(0.0)
    return level, glow(H["hs"], up, down, reach=0.36, level=level.get_value)


def _gain_life(H, G):
    """💡 The living ripples of the internal sources, one tracker each for people, devices and lamps so the narration can name them one after the other."""
    return [_life(H, G["people"]), _life(H, [G["screen"]]), _life(H, (), G["bulbs"])]


def _levels(life, value: float):
    """🎚️ Turn every ripple of ``life`` to one strength."""
    return [level.animate.set_value(value) for level, _glow in life]


def _paths(H, reach: float = 1.15):
    """🧭 Guide curves of the balance flows — each one crosses the envelope exactly where its physics does."""
    xl, xr, fy, my = H["x_l"], H["x_r"], H["floor_y"], H["mid_y"]
    lo_y, up_y = H["lo"]["center"][1], H["up"]["center"][1]
    walls = [smooth_path(_pts((xr - 0.6, y - 0.04), (xr, y), (xr + reach * 0.5, y + 0.04), (xr + reach, y + 0.1)))
             for y in (my - 0.2, my + 0.68)]
    roofs = []
    for u in (0.3, 0.72):
        p, n = _roof(H, "r", u)
        roofs.append(smooth_path([p - n * 0.6, p - n * 0.1, p + n * 0.4, p + n * 0.8]))
    return {
        "trans": walls + roofs, "wall": walls, "roof": roofs,
        "win": [smooth_path(_pts((xl + 0.55, y), (xl, y + 0.02), (xl - reach * 0.5, y - 0.02), (xl - reach, y + 0.06)))
                for y in (lo_y, up_y)],
        "floor": [smooth_path(_pts((x, fy + 0.4), (x, fy + 0.05), (x + 0.04, fy - 0.18), (x, fy - 0.32)))
                  for x in (H["cx"] - 0.5, H["cx"] + 0.5)],
        "vent_at": np.array([xl - reach, lo_y - 0.1, 0.0]),
    }


def _stream(paths, color, rt: float, *, color_end=None, period: float = 1.5, waves: int = 3):
    """💨 One coloured particle stream for ``rt`` seconds."""
    return flow_animation([(list(paths), color, color_end)], waves=waves, radius=0.06, cycles=max(1.0, rt / period))


def _solar(H, reach: float):
    """☀️ Spring sun at ``reach`` from the house and its rays, all of one direction, through both windows onto the floor behind each."""
    rays = daylight(H["hs"], _scenery.SEASON_ELEVATION["spring"], _scenery.SEASON_OFFSETS["spring"], reach=reach)
    return {"sun": sun_glyph(rays["sun_c"]).scale(0.42), "rays": rays, "group": rays["group"], "paths": rays["paths"]}


def _shaded(H, S):
    """⛱️ What a canopy above each window takes from the sun: the highest ray of every window ends on it, and the upper part of the glass lies in its shade.

    A neighbouring building between the sun and the house takes the lowest ray of the lower window on its roof.

    Returns the canopies, the shaded strips of glass, the shortened rays with their full counterparts, the neighbour with the ray it takes, and the light paths that are left.
    """
    rays, depth = S["rays"], 0.26 * H["scale"]
    slope = -rays["dir"][1] / rays["dir"][0]
    canopies = VGroup(*[Line(np.array([w["outer"], w["lintel"] + 0.02, 0.0]), np.array([w["outer"] - depth, w["lintel"] + 0.02, 0.0]), color=P_WHITE, stroke_width=4.6) for w in (H["lo"], H["up"])])
    strips = VGroup(*[Line(np.array([w["outer"], w["lintel"], 0.0]), np.array([w["outer"], w["lintel"] + 0.02 - depth * slope, 0.0]), color=semio_color("gray"), stroke_width=7.5) for w in (H["lo"], H["up"])]).set_z_index(3)
    paths, stopped, full = [], [], []
    for k, (start, hit, land) in enumerate(S["paths"]):
        w = (H["lo"], H["up"])[k // 3]
        over = (w["lintel"] + 0.02 - hit[1]) / slope
        if over < depth:
            end = hit + np.array([-over, over * slope, 0.0])
            stopped.append(rays["out"][k].copy().put_start_and_end_on(start, end))
            full.extend([rays["out"][k], rays["in"][k]])
            paths.append([start, (start + end) / 2, end])
        else:
            paths.append([start, hit, land])
    start, hit, _land = S["paths"][2]
    corner = float(start[0]) + 0.84
    roof = float(start[1]) - slope * 0.79
    landing = np.array([start[0] + 0.79, roof, 0.0])
    neighbour = _neighbour(-6.85, corner, float(H["group"].get_bottom()[1]), roof)
    caught = rays["out"][2].copy().put_start_and_end_on(start, landing)
    return {"canopies": canopies, "strips": strips, "stopped": VGroup(*stopped), "full": VGroup(*full),
            "neighbour": neighbour, "caught": caught, "lost": VGroup(rays["out"][2], rays["in"][2]),
            "paths": [*paths[:2], [start, (start + landing) / 2, landing], *paths[3:]]}


def _neighbour(x0: float, x1: float, base: float, roof: float):
    """🏘️ Street view of a flat-roofed neighbouring building from ``x0`` to ``x1`` on the ground at ``base``: body, roof slab, door and two windows."""
    gray, height = semio_color("gray"), roof - base
    box = lambda x, y, w, h, opacity: Rectangle(width=w, height=h, color=P_WHITE, stroke_width=1.6, fill_color=gray, fill_opacity=opacity).move_to(np.array([x, y, 0.0]))
    body = box((x0 + x1) / 2, base + height / 2, x1 - x0, height, 0.35)
    slab = Line(np.array([x0, roof - 0.03, 0.0]), np.array([x1, roof - 0.03, 0.0]), color=P_WHITE, stroke_width=4.6)
    door = box(x0 + 0.4, base + 0.36 * height, 0.3, 0.72 * height, 0.7)
    windows = [box(x0 + share * (x1 - x0), base + 0.56 * height, 0.36, 0.32 * height, 0.7) for share in (0.5, 0.79)]
    return VGroup(body, slab, door, *windows).set_z_index(-0.5)


def _shine(S, lag: float = 0.25):
    """🔦 Draw every ray of the sun, outside the glass first, then on through it."""
    return shine(S["rays"], lag=lag)


def _sunshine(paths, rt: float):
    """⚡ Light pulses running down the rays while a subtitle is read."""
    return pulse_flashes(paths, SOLAR_YELLOW, repeats=max(1, int(rt / 1.5)))


def _tag(name: str, sym: str, color):
    """🏷️ Flow label — a short word plus the balance symbol that later lands in the formula."""
    word = body_text(name, font_size=LABEL_FONT_SIZE, color=color)
    symbol = math_label(sym, size=BODY_FONT_SIZE, color=color)
    return VGroup(word, symbol).arrange(RIGHT, buff=0.14)


def _sym(sym: str, color):
    """🔣 Bare balance symbol that travels from its flow into the formula."""
    return math_label(sym, size=BODY_FONT_SIZE, color=color)


def _lead(tag, point, *, side: str, color):
    """➖ Thin leader from a tag's inner edge to the physical element it names."""
    start = tag.get_right() + RIGHT * 0.08 if side == "left" else tag.get_left() + LEFT * 0.08
    return Line(start, np.array(point, dtype=float), color=color, stroke_width=1.4, stroke_opacity=0.55)


def _enter_formula(stage, transition, source, target):
    """🔀 A flow symbol appears as formula term while it keeps its place in the balance columns — nothing flies across the picture."""
    return in_place(stage.transition(transition, source=source.copy(), target=target))


def _surfaces(H):
    """🧱 Heavy colour overlays on the four envelope surfaces — the areas that become U · A."""
    hs = H["hs"]

    def thick(mob, color):
        return mob.copy().set_color(color).set_fill(opacity=0.85).set_stroke(width=1.5, opacity=0.95)

    colors = {n: c for n, _a, _u, _d, c in SURFACES}
    return {
        "Außenwand": VGroup(*[thick(hs["walls"][i], colors["Außenwand"]) for i in (0, 1)]),
        "Dach": thick(hs["roof"][0], colors["Dach"]),
        "Fenster": VGroup(*[Line(np.array([w["outer"], w["sill"], 0.0]), np.array([w["outer"], w["lintel"], 0.0]),
                                 color=colors["Fenster"], stroke_width=7.5) for w in hs["windows"]]),
        "Boden": thick(hs["floor"], colors["Boden"]),
    }


def _card(title: str, color, specs, *, x: float = 4.3, top: float = 1.85, width: float = 2.5, gap: float = 0.44, size: float = LABEL_FONT_SIZE):
    """🪪 Factor card — a framed title over live readouts that count up from the physical picture."""
    frame = RoundedRectangle(
        width=width, height=0.66 + gap * len(specs), corner_radius=0, color=color, stroke_width=_theme_module.CHROME_BORDER,
        fill_color=_theme_module.CHROME_FILL, fill_opacity=0.85,
    )
    frame.move_to(np.array([x + width / 2, top - frame.height / 2, 0.0])).set_z_index(-2)
    head_at = np.array([x + width / 2, top - 0.3, 0.0])
    rows = [math_readout(fn, np.array([x + 0.16, top - 0.62 - gap * (k + 0.55), 0.0]), size=size,
                         color=c, edge="left") for k, (fn, c) in enumerate(specs)]
    return {"frame": frame, "head_at": head_at, "rows": rows}


def _gauge(sym: str, color, at, tracker, *, length: float = 1.3, digits: int = 2):
    """📏 Horizontal 0–1 factor gauge — a typeset symbol, a track that fills with the tracker and its live value."""
    g = meter("x", length=length, thickness=0.2, color=color, vertical=False)
    g["track"].move_to(np.array(at, dtype=float))
    set_meter(g, 0.0)
    bind_meter(g, tracker)
    label = math_label(sym, size=BODY_FONT_SIZE, color=color).next_to(g["track"], LEFT, buff=0.14)
    read = math_readout(lambda: label_number(tracker.get_value(), digits),
                        np.array([g["track"].get_right()[0] + 0.14, float(at[1]) - 0.08, 0.0]),
                        size=LABEL_FONT_SIZE + 1, color=color, edge="left")
    return {"track": g["track"], "fill": g["fill"], "label": label, "read": read,
            "static": VGroup(g["track"], g["fill"], label)}


def _thermo_pair(x: float, bottom: float, *, height: float = 1.5, gap: float = 0.8):
    """🌡️ Indoor and outdoor thermometer — the Δθ span is the gap between their two column tops, read live."""
    t_in = thermometer_glyph(np.array([x, bottom, 0.0]), height=height, color=INT_ORANGE, level=0.0)
    t_out = thermometer_glyph(np.array([x + gap, bottom, 0.0]), height=height, color=LOSS_BLUE, level=0.0)
    names = VGroup(body_text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=INT_ORANGE),
                   body_text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=LOSS_BLUE))
    names[0].move_to(np.array([x, bottom - 0.33, 0.0]))
    names[1].move_to(np.array([x + gap, bottom - 0.33, 0.0]))

    def top(t):
        return float(t["column"].get_top()[1])

    def d_theta():
        return 40.0 * (t_in["level"].get_value() - t_out["level"].get_value())

    arrow = always_redraw(lambda: dim_arrow(
        np.array([x + gap / 2, top(t_out), 0.0]), np.array([x + gap / 2, top(t_in), 0.0]),
        color=P_BLUE).set_opacity(float(np.clip((top(t_in) - top(t_out)) / 0.12, 0.0, 1.0))))
    return {"in": t_in, "out": t_out, "names": names, "arrow": arrow, "d_theta": d_theta, "x_mid": x + gap / 2,
            "static": VGroup(t_in["group"], t_out["group"], names), "top": top, "bottom": bottom}


DIMMED = 0.3


def _veil(row):
    """🫥 Hide every piece of a typeset formula row until its box is drawn."""
    row.set_opacity(0)
    return row


def _outline(row, hi: int):
    """🌘 Bring in a veiled row as one complete formula: the pieces up to ``hi`` lit, the ones the narration has not reached yet dimmed."""
    return [m.animate.set_opacity(1 if k < hi else DIMMED) for k, m in enumerate(row.submobjects)]


def _terms(row, lo: int, hi: int):
    """🔡 Light the dimmed formula pieces ``lo`` to ``hi`` (exclusive), in reading order."""
    return [m.animate.set_opacity(1) for m in row.submobjects[lo:hi]]
#endregion


#region Beat 1 – Bilanzgrenze & Energieerhaltung

class Beat1_Bilanzgrenze(Scene):
    NARRATION = [
        ("intro",
         "Let us begin with the balance. In three videos we calculated single heat flows, now we bring them together in one house.",
         "Beginnen wir mit der Bilanz. In drei Videos haben wir einzelne Wärmeströme berechnet, jetzt fügen wir sie in einem Haus zusammen."),
        ("huelle",
         "For that we need a boundary. We draw it along the thermal envelope, once around the house.",
         "Dafür brauchen wir eine Grenze. Wir ziehen sie entlang der thermischen Hülle, einmal rund um das Haus."),
        ("fluesse",
         "Everything that crosses this line in the course of a year is an energy flow. We add up what goes in and what goes out.",
         "Alles, was diese Linie im Lauf eines Jahres überquert, ist ein Energiefluss. Wir summieren auf, was hineingeht und was hinausgeht."),
        ("erhaltung",
         "Energy is conserved here. If it is to stay equally warm inside, everything that flows out must be replaced.",
         "Dabei bleibt die Energie erhalten. Soll es innen gleich warm bleiben, muss alles ersetzt werden, was hinausfließt."),
        ("transmission",
         "Heat goes out through walls, roof, windows and floor. Over the year this transmission adds up to the energy $Q_T$.",
         "Hinaus geht Wärme durch Wände, Dach, Fenster und Boden. Diese Transmission ergibt über das Jahr die Energie $Q_T$."),
        ("lueftung",
         "We also lose heat when we ventilate. It leaves the house with the exhaust air, as the ventilation loss $Q_V$.",
         "Auch wenn wir lüften, geht Wärme verloren. Sie verlässt das Haus mit der Abluft, als Lüftungsverlust $Q_V$."),
        ("sonne",
         "On the other side heat comes in. The sun brings it for free, these are the solar gains $Q_S$.",
         "Auf der anderen Seite kommt Wärme herein. Die Sonne bringt sie kostenlos, das sind die solaren Gewinne $Q_S$."),
        ("intern",
         "Inside the house, people, devices and lighting warm us as well. They supply the internal gains $Q_i$.",
         "Im Haus selbst wärmen uns außerdem Personen, Geräte und Beleuchtung. Sie liefern die internen Gewinne $Q_i$."),
        ("rest",
         "What these free gains do not cover, the heating must supply, here the radiator under the window.",
         "Was diese freien Gewinne nicht decken, muss die Heizung liefern, hier der Heizkörper unter dem Fenster."),
        ("bedarf",
         "On the right are all losses $Q_l$, on the left the gains $Q_g$. What is missing is the heating demand $Q_h$, the useful energy the room still needs.",
         "Rechts stehen damit alle Verluste $Q_l$, links die Gewinne $Q_g$. Was fehlt, ist der Heizwärmebedarf $Q_h$, die Nutzenergie, die der Raum noch braucht."),
    ]
    TOPIC_ENDS = ("intro", "erhaltung", "intern")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("System boundary & energy conservation", "Bilanzgrenze & Energieerhaltung"))
        din = _din_ref(_references.cite("!din-v-4108-6"), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        H = _home(np.array([0.2, 0.14, 0.0]), 1.0)
        G = _gains(H)
        P = _paths(H)
        S = _solar(H, 2.7)
        rad = _heater(H)
        life = _gain_life(H, G)
        warm_rad = _life(H, [warm_top(rad)])
        envelope = _envelope(H)
        legend = {"t": np.array([5.3, 1.3, 0.0]), "v": np.array([5.3, 0.7, 0.0]),
                  "s": np.array([-5.3, 1.3, 0.0]), "i": np.array([-5.3, 0.7, 0.0])}
        tag_t = _tag("Transmission", r"Q_{T}", LOSS_BLUE)
        tag_v = _tag(tr("Ventilation", "Lüftung"), r"Q_{V}", VENT_BLUE)
        tag_s = _tag(tr("Solar gains", "Solare Gewinne"), r"Q_{S}", SOLAR_YELLOW)
        tag_i = _tag(tr("Internal gains", "Interne Gewinne"), r"Q_{i}", INT_ORANGE)
        tag_t.move_to(np.array([4.6, 0.55, 0.0]))
        tag_v.move_to(np.array([-4.65, float(H["lo"]["center"][1]), 0.0]))
        tag_s.move_to(np.array([-4.85, -0.15, 0.0]))
        tag_i.move_to(np.array([4.6, float(G["screen"][1]), 0.0]))
        by_surface = [("Außenwand", P["wall"]), ("Dach", P["roof"]), ("Fenster", P["win"]), ("Boden", P["floor"])]
        crossing = [path for _name, paths in by_surface for path in paths]
        guides = [flow_guides(paths, LOSS_BLUE, opacity=0.45) for _name, paths in by_surface]
        trans_g = VGroup(*guides)
        head_in = body_text(tr("in", "hinein"), font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(np.array([-5.3, 1.95, 0.0]))
        head_out = body_text(tr("out", "hinaus"), font_size=BODY_FONT_SIZE, color=P_WHITE).move_to(np.array([5.3, 1.95, 0.0]))
        rules = VGroup(*[Line(np.array([x - 0.6, 1.68, 0.0]), np.array([x + 0.6, 1.68, 0.0]), color=P_WHITE, stroke_width=1.6, stroke_opacity=0.6) for x in (-5.3, 5.3)])
        entry = {k: tag[1].copy().move_to(legend[k]) for k, tag in (("t", tag_t), ("v", tag_v), ("s", tag_s), ("i", tag_i))}
        lead_t = _lead(tag_t, P["trans"][0].point_from_proportion(0.85), side="right", color=LOSS_BLUE)
        lead_v = _lead(tag_v, np.array([H["x_l"] - 0.05, float(H["lo"]["center"][1]), 0.0]), side="left", color=VENT_BLUE)
        lead_i = _lead(tag_i, G["screen"] + RIGHT * 0.2, side="right", color=INT_ORANGE)

        def trans_flows(rt):
            return [_stream(crossing, LOSS_BLUE, rt, color_end=LOSS_BLUE)]

        self.add(H["air"])
        self.play(FadeIn(H["group"]), run_time=1.4)
        self.play(LaggedStart(*[FadeIn(m) for m in G["sources"]], lag_ratio=0.2),
                  H["air"].animate.set_fill(P_ORANGE, opacity=0.07), run_time=1.0)
        self.add(*[ring for _level, ring in (*life, warm_rad)])
        self.play(*_levels(life, 1.0), run_time=0.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 1.0 + 0.4)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "huelle"))
        self.wait(1.6)
        self.play(Create(envelope), run_time=2.6)
        hold_for(self, self.NARRATION, "huelle")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fluesse"))
        self.play(Indicate(envelope, color=P_YELLOW, scale_factor=1.0), FadeIn(trans_g), *trans_flows(1.4), run_time=1.4)
        self.play(*trans_flows(4.4), run_time=4.4)
        self.play(FadeIn(head_in, shift=RIGHT * 0.3), FadeIn(head_out, shift=RIGHT * 0.3), Create(rules), *trans_flows(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "fluesse", during=trans_flows)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "erhaltung"))
        self.play(H["air"].animate.set_fill(P_ORANGE, opacity=0.16), *trans_flows(3.6), run_time=3.6)
        self.play(Indicate(head_in, color=DEMAND_RED, scale_factor=1.0), *trans_flows(1.4), run_time=1.4)
        self.play(Indicate(head_out, color=LOSS_BLUE, scale_factor=1.0), H["air"].animate.set_fill(P_ORANGE, opacity=0.07), *trans_flows(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "erhaltung", during=trans_flows)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "transmission"))
        self.play(*trans_flows(1.0), run_time=1.0)
        self.play(LaggedStart(*[Succession(FadeIn(tint, run_time=0.4), Wait(0.2), FadeOut(tint, run_time=0.4)) for tint in (_surfaces(H)[name] for name, _paths_ in by_surface)], lag_ratio=0.8),
                  *trans_flows(3.6), run_time=3.6)
        self.play(FadeIn(tag_t), Create(lead_t), *trans_flows(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "transmission", during=trans_flows)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lueftung"))
        self.play(FadeOut(VGroup(trans_g, tag_t, lead_t)), FadeIn(entry["t"]), run_time=0.8)
        sash, ajar = H["lo"]["sash"], _open_sash(H)
        self.play(FadeOut(sash), FadeIn(ajar), run_time=1.0)
        self.play(H["air"].animate.set_fill(VENT_BLUE, opacity=0.22), run_time=2.4)
        self.play(FadeIn(tag_v), Create(lead_v), run_time=1.2)
        hold_for(self, self.NARRATION, "lueftung")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sonne"))
        self.play(FadeOut(VGroup(tag_v, lead_v)), FadeIn(entry["v"]), FadeOut(ajar), FadeIn(sash), H["air"].animate.set_fill(P_ORANGE, opacity=0.07), run_time=0.8)
        self.wait(0.8)
        self.play(FadeIn(S["sun"], scale=0.7), _shine(S), run_time=1.6)
        self.play(_sunshine(S["paths"], 1.2), run_time=1.2)
        self.play(FadeIn(tag_s), _sunshine(S["paths"], 1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "sonne", during=lambda rt: [_sunshine(S["paths"], rt)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "intern"))
        self.play(FadeOut(VGroup(S["sun"], S["group"], tag_s)), FadeIn(entry["s"]), *_levels(life, 0.0), run_time=0.8)
        self.wait(1.0)
        for level, _ring in life:
            self.play(level.animate.set_value(1.0), run_time=0.9)
        self.play(FadeIn(tag_i), Create(lead_i), run_time=1.4)
        hold_for(self, self.NARRATION, "intern")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "rest"))
        tag_h = _tag(tr("Heating demand", "Heizwärmebedarf"), r"Q_{h}", DEMAND_RED)
        tag_h.move_to(np.array([-5.05, H["floor_y"] + 0.17, 0.0]))
        lead_h = _lead(tag_h, np.array([float(rad.get_left()[0]), H["floor_y"] + 0.17, 0.0]), side="left", color=DEMAND_RED)

        self.play(FadeOut(VGroup(tag_i, lead_i)), FadeIn(entry["i"]), run_time=0.8)
        self.wait(0.9)
        self.play(FadeIn(rad), warm_rad[0].animate.set_value(1.0), FadeIn(tag_h), Create(lead_h), run_time=1.6)
        hold_for(self, self.NARRATION, "rest")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bedarf"))
        row, box, items = math_panel([
            ("qh", r"Q_{h}", DEMAND_RED), (None, "+", P_WHITE),
            ("quelle", r"Q_{g}", SOLAR_YELLOW), (None, "=", P_WHITE),
            ("senke", r"Q_{l}", LOSS_BLUE), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh/a}", P_PRIMARY),
        ], edge_buff=1.76)
        ahead = {key: item.copy().set_opacity(DIMMED) for key, item in items.items()}
        glue = [m for m in row if all(m is not v for v in items.values())]
        entry["h"] = tag_h[1].copy().move_to(np.array([-5.3, 0.1, 0.0]))
        self.play(FadeOut(VGroup(tag_h, lead_h)), FadeIn(entry["h"]), run_time=0.8)
        self.play(Create(box), *[FadeIn(g) for g in (*glue, *ahead.values())], run_time=1.0)
        self.play(_enter_formula(stage, "demand.recap.balance.sink-symbol-into-senke", entry["v"], items["senke"]), FadeOut(ahead["senke"]), Indicate(VGroup(entry["t"], entry["v"]), color=P_WHITE, scale_factor=1.0), run_time=1.6)
        self.play(_enter_formula(stage, "demand.recap.balance.source-symbol-into-quelle", entry["i"], items["quelle"]), FadeOut(ahead["quelle"]), Indicate(VGroup(entry["s"], entry["i"]), color=P_WHITE, scale_factor=1.0), run_time=1.6)
        self.play(_enter_formula(stage, "demand.recap.balance.heat-symbol-into-qh", entry["h"], items["qh"]), FadeOut(ahead["qh"]), Indicate(entry["h"], color=P_WHITE, scale_factor=1.0), run_time=1.6)
        ring = highlight_param(items, "qh", color=DEMAND_RED)
        self.play(Create(ring), run_time=0.6)
        hold_for(self, self.NARRATION, "bedarf")

        self.play(FadeOut(VGroup(caption, ring, box, row, envelope, rad, G["sources"], H["group"], H["air"], head_in, head_out, rules, *entry.values())),
                  *_levels([*life, warm_rad], 0.0), run_time=0.6)
        self.wait(0.4)

#endregion


#region Beat 2 – Die Verlustseite (Q_T + Q_V)

class Beat2_Verlustseite(Scene):
    NARRATION = [
        ("intro",
         "Let us look at the loss side more closely. Behind it are the two paths from the videos on heating and ventilation.",
         "Sehen wir uns die Verlustseite genauer an. Hinter ihr stehen die beiden Wege aus den Videos zu Heizung und Lüftung."),
        ("transmission",
         r"In transmission a heat flow $\dot{Q}$ passes through every surface. Together they are the load $\dot{Q}_T$, and times time this becomes the energy $Q_T$.",
         r"Bei der Transmission fließt durch jede Fläche ein Wärmestrom $\dot{Q}$. Zusammen sind sie die Last $\dot{Q}_T$, und mal Zeit wird daraus die Energie $Q_T$."),
        ("u",
         "How much heat flows depends first on the $U$-value. It gives the watts per square metre and kelvin, for this wall it is $0.24$.",
         "Wie viel Wärme fließt, hängt zuerst vom $U$-Wert ab. Er nennt die Watt je Quadratmeter und Kelvin, bei dieser Wand sind es $0{,}24$."),
        ("a",
         r"Then the area $A$ counts, that is how large the component is. Our outer wall has $209\;\mathrm{m^2}$.",
         r"Dann zählt die Fläche $A$, also wie groß das Bauteil ist. Unsere Außenwand hat $209\;\mathrm{m^2}$."),
        ("dt",
         r"The heat flow is driven by the temperature difference $\Delta\theta$ between inside and outside. In this transitional month it is $10\;\mathrm{K}$.",
         r"Angetrieben wird der Wärmestrom von der Temperaturdifferenz $\Delta\theta$ zwischen innen und außen. In diesem Übergangsmonat beträgt sie $10\;\mathrm{K}$."),
        ("t",
         r"Only the time $t$ in which this heat flows is still missing: our month has $744\;\mathrm{h}$.",
         r"Es fehlt nur noch die Zeit $t$, in der diese Wärme fließt: Unser Monat hat $744\;\mathrm{h}$."),
        ("wand",
         r"With this we calculate component by component. Through the $209\;\mathrm{m^2}$ of outer wall about $500\;\mathrm{W}$ flow at these $10\;\mathrm{K}$.",
         r"Damit rechnen wir Bauteil für Bauteil. Durch die $209\;\mathrm{m^2}$ Außenwand fließen bei diesen $10\;\mathrm{K}$ rund $500\;\mathrm{W}$."),
        ("dach",
         r"The roof has $89\;\mathrm{m^2}$ and is well insulated with $0.20\;\mathrm{W/(m^2K)}$. That is why it loses only about $180\;\mathrm{W}$.",
         r"Das Dach hat $89\;\mathrm{m^2}$ und ist mit $0{,}20\;\mathrm{W/(m^2K)}$ gut gedämmt. Darum verliert es nur etwa $180\;\mathrm{W}$."),
        ("fenster",
         r"The windows have only $30\;\mathrm{m^2}$, but a $U$-value of $1.10\;\mathrm{W/(m^2K)}$. About $330\;\mathrm{W}$ pass through them.",
         r"Die Fenster haben nur $30\;\mathrm{m^2}$, aber einen $U$-Wert von $1{,}10\;\mathrm{W/(m^2K)}$. Durch sie gehen etwa $330\;\mathrm{W}$."),
        ("boden",
         r"The floor has $80\;\mathrm{m^2}$ and $0.30\;\mathrm{W/(m^2K)}$. As the ground stays $10\;\mathrm{K}$ colder than the room all year round, it loses $240\;\mathrm{W}$.",
         r"Der Boden hat $80\;\mathrm{m^2}$ und $0{,}30\;\mathrm{W/(m^2K)}$. Weil das Erdreich das ganze Jahr $10\;\mathrm{K}$ kälter bleibt als der Raum, sind es $240\;\mathrm{W}$."),
        ("bruecken",
         "At edges, corners and junctions additional heat escapes. We call these places thermal bridges.",
         "An Kanten, Ecken und Anschlüssen entweicht zusätzlich Wärme. Diese Stellen nennen wir Wärmebrücken."),
        ("zuschlag",
         r"We account for them as a lump sum by adding the surcharge $\Delta U_{\mathrm{WB}}$ to every $U$-value.",
         r"Wir erfassen sie pauschal, indem wir auf jeden $U$-Wert den Zuschlag $\Delta U_{\mathrm{WB}}$ rechnen."),
        ("wb_wert",
         r"With a thermal-bridge verification it is $0.05\;\mathrm{W/(m^2K)}$. Without one we have to assume clearly more.",
         r"Mit einem Wärmebrückennachweis beträgt er $0{,}05\;\mathrm{W/(m^2K)}$. Ohne Nachweis müssen wir deutlich mehr ansetzen."),
        ("lueftung",
         r"The second flow is carried out by the air, the ventilation heat loss $Q_V$. We already built it up in the ventilation video.",
         r"Den zweiten Strom trägt die Luft hinaus, den Lüftungswärmeverlust $Q_V$. Aufgebaut haben wir ihn schon im Lüftungsvideo."),
        ("luftwechsel",
         r"The air change rate $n$ tells how often per hour the room air is replaced. At $0.5\;\mathrm{h^{-1}}$ it is half of it in one hour.",
         r"Der Luftwechsel $n$ gibt an, wie oft die Raumluft pro Stunde ausgetauscht wird. Bei $0{,}5\;\mathrm{h^{-1}}$ ist es in einer Stunde die Hälfte."),
        ("volumen",
         r"What is replaced is the whole air volume $V$ of the building, that is $440\;\mathrm{m^3}$.",
         r"Ausgetauscht wird das ganze Luftvolumen $V$ des Gebäudes, das sind $440\;\mathrm{m^3}$."),
        ("waermekap",
         r"The heat capacity $\rho\,c_p$ turns the air flow into heat. One cubic metre of air stores $0.34\;\mathrm{Wh}$ per kelvin.",
         r"Aus dem Luftstrom wird Wärme durch die Wärmekapazität $\rho\,c_p$. Ein Kubikmeter Luft speichert je Kelvin $0{,}34\;\mathrm{Wh}$."),
        ("dichte",
         r"It contains the density $\rho$, about $1.2\;\mathrm{kg/m^3}$ at $20\;^{\circ}\mathrm{C}$. Cold air is denser, at $5\;^{\circ}\mathrm{C}$ it is $1.27$. But the standard uses the fixed value.",
         r"Darin steckt die Dichte $\rho$, bei $20\;^{\circ}\mathrm{C}$ rund $1{,}2\;\mathrm{kg/m^3}$. Kalte Luft ist dichter, bei $5\;^{\circ}\mathrm{C}$ sind es $1{,}27$. Die Norm rechnet aber mit dem festen Wert."),
        ("lueft_block",
         r"If we add $\Delta\theta$ and $t$ as before, we get the second block of the losses, $Q_V$.",
         r"Nehmen wir $\Delta\theta$ und $t$ wie zuvor dazu, erhalten wir den zweiten Block der Verluste, $Q_V$."),
        ("senke_teile",
         "In the stack we see both parts: below, the transmission $Q_T$ with four surfaces and thermal bridges, above, the ventilation $Q_V$.",
         "Im Stapel sehen wir beide Teile: unten die Transmission $Q_T$ mit vier Flächen und den Wärmebrücken, oben die Lüftung $Q_V$ als eigenen Block."),
        ("summe",
         "Together they form the loss side of the balance, $Q_l = Q_T + Q_V$. That is all the heat the building loses.",
         "Zusammen ergeben sie die Verlustseite der Bilanz, $Q_l = Q_T + Q_V$. Das ist alle Wärme, die das Gebäude verliert."),
    ]
    TOPIC_ENDS = ("t", "boden", "wb_wert", "lueft_block")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The loss side: transmission & ventilation", "Die Verlustseite: Transmission & Lüftung"))
        din = _din_ref(_references.cite(("din-v-4108-6", "verluste")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        H = _home(np.array([-3.7, 0.0, 0.0]), 0.9)
        P = _paths(H, reach=0.8)
        hl = _surfaces(H)
        envelope = _envelope(H)
        by_surface = {"Außenwand": P["wall"], "Dach": P["roof"], "Fenster": P["win"], "Boden": P["floor"]}
        crossing = [path for paths in by_surface.values() for path in paths]
        colors = {n: c for n, _a, _u, _d, c in SURFACES}

        segments = [(tr({"Außenwand": "Exterior wall", "Dach": "Roof", "Fenster": "Windows", "Boden": "Floor"}[n], n), phi, c) for (n, _a, _u, _d, c), phi in zip(SURFACES, PHI_SURFACES)]
        segments += [(tr("Thermal bridges", "Wärmebrücken"), PHI_WB, P_ORANGE), (tr("Ventilation", "Lüftung"), PHI_V, VENT_BLOCK)]
        stack = stacked_bar(segments, base=np.array([1.35, -1.2, 0.0]), width=1.0, unit=BAR_UNIT)
        labels, leaders = side_labels(
            [(a, name, col) for a, (name, _v, col) in zip(stack["anchors"], segments)],
            x=2.3, align="left", min_gap=0.28, pad=0.06,
        )
        ledger = DashedVMobject(Rectangle(width=1.0, height=3.0, color=P_WHITE, stroke_width=1.6, stroke_opacity=0.5)
                                .move_to(np.array([1.35, -1.2 + 1.5, 0.0])), num_dashes=40)
        sym_t = _sym(r"Q_{T}", LOSS_BLUE).next_to(P["wall"][0].get_end(), RIGHT, buff=0.24)
        sym_v = _sym(r"Q_{V}", VENT_BLUE).next_to(P["vent_at"], LEFT, buff=0.1)

        def loss_flows(rt):
            return [_stream(crossing, LOSS_BLUE, rt)]

        def on(name, rt):
            return [_stream(by_surface[name], colors[name], rt)]

        residents = _residents(H)
        sash, ajar = H["lo"]["sash"], _open_sash(H)
        life = [_life(H, [warm_top(residents[k]) for k in (0, 1, 3)])]
        shut = [path for path in crossing if path is not P["win"][0]]
        past_open_window = lambda rt: [_stream(shut, LOSS_BLUE, rt)]
        self.add(H["air"])
        self.play(Create(H["group"]), FadeIn(residents), run_time=1.2)
        self.add(life[0][1])
        self.play(Create(envelope), H["air"].animate.set_fill(P_ORANGE, opacity=0.07), *_levels(life, 1.0),
                  FadeIn(sym_t), FadeIn(sym_v), FadeOut(sash), FadeIn(ajar), *past_open_window(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.2 + 1.6, during=past_open_window)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "transmission"))
        row_t, box_t, it_t = math_panel([
            ("qt", r"Q_{T}", LOSS_BLUE), (None, "=", P_WHITE),
            (None, r"\Sigma\,(", P_ORANGE), ("u", r"U", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("a", r"A", P_CYAN), (None, r")", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("dt", r"\Delta\theta", P_BLUE), (None, r"\cdot", P_WHITE),
            ("t", r"t", P_PRIMARY), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        self.add(_veil(row_t))
        steps, links = self._load_chain()
        self.play(FadeOut(sym_v), FadeOut(ajar), FadeIn(sash), FadeIn(steps[0]), *past_open_window(1.6), run_time=1.6)
        self.play(*loss_flows(1.8), run_time=1.8)
        self.play(GrowArrow(links[0][0]), FadeIn(links[0][1]), FadeIn(steps[1]), *loss_flows(1.6), run_time=1.6)
        self.play(*loss_flows(0.4), run_time=0.4)
        self.play(GrowArrow(links[1][0]), FadeIn(links[1][1]), FadeIn(steps[2]), *loss_flows(1.6), run_time=1.6)
        self.play(Create(box_t), *_outline(row_t, 3), *loss_flows(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "transmission", during=loss_flows)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "u"))
        ex = _card("", LOSS_BLUE, [
            (lambda: rf"U = {label_number(0.24, 2)}\,\mathrm{{W/(m^{{2}}K)}}", P_ORANGE),
            (lambda: rf"A = {label_number(209)}\,\mathrm{{m^{{2}}}}", P_CYAN),
        ])
        ex_head = body_text(tr("Exterior wall", "Außenwand"), font_size=LABEL_FONT_SIZE, color=LOSS_BLUE).move_to(ex["head_at"])
        ring_u = highlight_param(it_t, "u", color=P_ORANGE)
        ring_a = highlight_param(it_t, "a", color=P_CYAN)
        self.play(FadeOut(VGroup(*steps, *[part for link in links for part in link])), run_time=0.6)
        self.play(Create(hl["Außenwand"]), FadeIn(VGroup(ex["frame"], ex_head)), Create(ring_u),
                  *_terms(row_t, 3, 4), *on("Außenwand", 1.6), run_time=1.6)
        self.play(*on("Außenwand", 4.2), run_time=4.2)
        self.play(FadeIn(ex["rows"][0]), *on("Außenwand", 1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "u", during=lambda rt: on("Außenwand", rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a"))
        self.play(in_place(stage.transition("demand.recap.loss.ring-u-to-a", source=ring_u, target=ring_a)), *_terms(row_t, 4, 7),
                  *on("Außenwand", 1.6), run_time=1.6)
        self.play(*on("Außenwand", 2.4), run_time=2.4)
        self.play(FadeIn(ex["rows"][1]), *on("Außenwand", 1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "a", during=lambda rt: on("Außenwand", rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dt"))
        th = _thermo_pair(-1.2, -0.85, height=2.4, gap=1.5)
        dth_read = math_readout(lambda: rf"\Delta\theta = {label_number(th['d_theta']())}\,\mathrm{{K}}",
                                lambda: np.array([th["x_mid"], th["top"](th["in"]) + 0.14, 0.0]),
                                size=LABEL_FONT_SIZE, color=P_BLUE, edge="center")
        ring_dt = highlight_param(it_t, "dt", color=P_BLUE)
        self.play(FadeOut(VGroup(sym_t, hl["Außenwand"], ex["frame"], ex_head)),
                  *[FadeOut(r) for r in ex["rows"]], in_place(stage.transition("demand.recap.loss.ring-a-to-dt", source=ring_a, target=ring_dt)), run_time=0.8)
        self.add(th["in"]["column"], th["out"]["column"], dth_read, th["arrow"])
        self.play(FadeIn(th["static"]), *_terms(row_t, 7, 9),
                  th["in"]["level"].animate.set_value(0.75), th["out"]["level"].animate.set_value(0.5), run_time=3.2)
        hold_for(self, self.NARRATION, "dt")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "t"))
        clk = clock_glyph(np.array([-0.1, 0.35, 0.0]), r=0.95, color=P_PRIMARY)
        t_tr = ValueTracker(0.0)
        t_card = _card("", P_PRIMARY, [(lambda: rf"t = {label_number(t_tr.get_value())}\,\mathrm{{h}}", P_PRIMARY)], x=1.5, top=0.95, width=2.9)
        t_head = body_text(tr("Hours per month", "Stunden im Monat"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(t_card["head_at"])
        ring_t = highlight_param(it_t, "t", color=P_PRIMARY)
        self.add(*t_card["rows"])
        self.play(FadeOut(th["static"]), *[FadeOut(m) for m in (th["in"]["column"], th["out"]["column"], dth_read, th["arrow"])],
                  in_place(stage.transition("demand.recap.loss.ring-dt-to-t", source=ring_dt, target=ring_t)), run_time=0.6)
        self.play(FadeIn(clk["group"]), FadeIn(VGroup(t_card["frame"], t_head)), *_terms(row_t, 9, 12), run_time=0.8)
        self.play(Rotate(clk["hand"], angle=-TAU * 8, about_point=clk["center"], rate_func=linear),
                  t_tr.animate.set_value(T_MONTH), run_time=4.0)
        hold_for(self, self.NARRATION, "t", during=lambda rt: [
            Rotate(clk["hand"], angle=-TAU * rt / 0.5, about_point=clk["center"], rate_func=linear)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wand"))
        u_s, a_s, d_s = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        card = _card("", P_ORANGE, [
            (lambda: rf"U = {label_number(u_s.get_value(), 2)}\,\mathrm{{W/(m^{{2}}K)}}", P_ORANGE),
            (lambda: rf"A = {label_number(a_s.get_value())}\,\mathrm{{m^{{2}}}}", P_CYAN),
            (lambda: rf"\Delta\theta = {label_number(d_s.get_value())}\,\mathrm{{K}}", P_BLUE),
            (lambda: rf"\dot{{Q}} = {label_number(u_s.get_value() * a_s.get_value() * d_s.get_value())}\,\mathrm{{W}}", P_WHITE),
        ])
        heads = [body_text(tr({"Außenwand": "Exterior wall", "Dach": "Roof", "Fenster": "Windows", "Boden": "Floor"}[n], n), font_size=LABEL_FONT_SIZE, color=c).move_to(card["head_at"]) for n, _a, _u, _d, c in SURFACES]
        self.play(FadeOut(VGroup(clk["group"], t_card["frame"], t_head, ring_t)), *[FadeOut(r) for r in t_card["rows"]], run_time=0.5)
        self.play(FadeIn(ledger), run_time=0.5)
        self.wait(1.4)
        previous, settle = None, (1.0, 5.4, 5.0, 7.0)
        for k, (name, area, u, d_k, color) in enumerate(SURFACES):
            if k:
                caption = swap_caption(self, caption, subtitle_text(self.NARRATION, ("wand", "dach", "fenster", "boden")[k]))
            enter = [FadeIn(heads[0]), FadeIn(card["frame"])] if k == 0 else [in_place(stage.transition(f"demand.recap.loss.surface-head-{SURFACE_SLUGS[k - 1]}-to-{SURFACE_SLUGS[k]}", source=heads[k - 1], target=heads[k]))]
            leave = [FadeOut(hl[previous]), *[FadeOut(row) for row in card["rows"]]] if previous else []
            self.play(FadeIn(hl[name]), *leave, *enter, *on(name, 1.2), run_time=1.2)
            for tracker, value in ((u_s, u), (a_s, area), (d_s, d_k)):
                tracker.set_value(value)
            for row in card["rows"]:
                row.update()
            self.play(LaggedStart(*[FadeIn(row) for row in card["rows"][:3]], lag_ratio=0.5), *on(name, 1.4), run_time=1.4)
            self.play(*on(name, settle[k]), run_time=settle[k])
            self.play(FadeIn(card["rows"][3]), in_place(stage.transition(f"demand.recap.loss.surface-{SURFACE_SLUGS[k]}-into-stack", source=hl[name], target=stack["bars"][k])), FadeIn(labels[k]), Create(leaders[k]),
                      *on(name, 1.2), run_time=1.2)
            hold_for(self, self.NARRATION, ("wand", "dach", "fenster", "boden")[k], during=lambda rt, n=name: on(n, rt))
            previous = name

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bruecken"))
        xl, xr = H["x_l"], H["x_r"]
        spots = [H["hs"]["bottom_left"], H["hs"]["bottom_right"], H["hs"]["top_left"], H["hs"]["top_right"],
                 np.array([xl, H["mid_y"], 0.0]), np.array([xr, H["mid_y"], 0.0]), H["peak"],
                 *[np.array([w["outer"], y, 0.0]) for w in H["hs"]["windows"] for y in (w["sill"], w["lintel"])]]
        dots = VGroup(*[Dot(np.array(p, dtype=float), radius=0.075, color=P_ORANGE) for p in spots]).set_z_index(5)
        self.play(FadeOut(VGroup(card["frame"], heads[-1], hl["Boden"])), *[FadeOut(r) for r in card["rows"]],
                  LaggedStart(*[GrowFromCenter(d) for d in dots], lag_ratio=0.1), run_time=1.6)
        sparks = lambda rt: [ripples([np.array(p, dtype=float) for p in spots[:7]], r_max=0.3, color=P_ORANGE,
                                     cycles=max(1.0, rt / 1.4))]
        hold_for(self, self.NARRATION, "bruecken", during=sparks)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "zuschlag"))
        du_t = ValueTracker(0.0)
        du_g = meter(tr("Thermal bridges", "Wärmebrücken"), length=2.2, thickness=0.26, color=P_ORANGE, vertical=False)
        du_g["group"].move_to(np.array([5.65, 1.2, 0.0]))
        bind_meter(du_g, du_t)
        du_read = math_readout(lambda: rf"\Delta U_{{WB}} = {label_number(DU_WB, 2)}",
                               np.array([5.65, 0.52, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_ORANGE, edge="center")
        du_unit = math_label(r"\mathrm{W/(m^{2}K)}", np.array([5.65, 0.14, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        row_t2, box_t2, it_t2 = math_panel([
            ("qt", r"Q_{T}", LOSS_BLUE), (None, "=", P_WHITE),
            (None, r"\Sigma\,(", P_ORANGE), ("u", r"(U+\Delta U_{WB})", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("a", r"A", P_CYAN), (None, r")", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("dt", r"\Delta\theta", P_BLUE), (None, r"\cdot", P_WHITE),
            ("t", r"t", P_PRIMARY), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        ring_u2 = highlight_param(it_t2, "u", color=P_ORANGE)
        self.play(*sparks(1.4), run_time=1.4)
        self.play(FadeIn(du_g["group"]), Create(ring_u2),
                  stage.transition("demand.recap.loss.formula-box-with-bridges", source=box_t, target=box_t2), in_place(stage.transition("demand.recap.loss.formula-with-bridges", source=row_t, target=row_t2)), run_time=1.6)
        hold_for(self, self.NARRATION, "zuschlag", during=sparks)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wb_wert"))
        self.play(*sparks(1.4), run_time=1.4)
        self.play(du_t.animate.set_value(1 / 3), FadeIn(du_read), FadeIn(du_unit), run_time=1.4)
        self.play(in_place(stage.transition("demand.recap.loss.bridge-dots-into-stack-bar", source=dots, target=stack["bars"][4])), FadeIn(labels[4]), Create(leaders[4]), run_time=1.4)
        self.remove(*dots, dots)
        self.wait(0.8)
        more = du_g["track"].copy().set_stroke(width=0).set_fill(P_ORANGE, opacity=0.4)
        more.stretch_to_fit_width(du_g["track"].width / 3).move_to(du_g["track"].get_center()).set_z_index(du_g["track"].z_index)
        unproven = VGroup(body_text(tr("without verification", "ohne Nachweis"), font_size=LABEL_FONT_SIZE - 2, color=P_ORANGE),
                          math_label(label_number(DU_WB_UNPROVEN, 2), size=LABEL_FONT_SIZE, color=P_ORANGE)).arrange(RIGHT, buff=0.16).move_to(np.array([5.65, -0.42, 0.0]))
        self.play(GrowFromEdge(more, LEFT), FadeIn(unproven), run_time=1.2)
        hold_for(self, self.NARRATION, "wb_wert")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lueftung"))
        v_card = _card("", VENT_BLUE, [
            (lambda: rf"n = {label_number(N_AIR, 1)}\,\mathrm{{h^{{-1}}}}", P_YELLOW),
            (lambda: rf"V = {label_number(V_NET)}\,\mathrm{{m^{{3}}}}", P_YELLOW),
            (lambda: rf"\rho\,c_{{p}} = {label_number(RHO_C, 2)}\,\mathrm{{Wh/(m^{{3}}K)}}", P_GREEN),
            (lambda: rf"\rho \approx {label_number(1.2, 1)}\,\mathrm{{kg/m^{{3}}}}", P_GREEN),
            (lambda: rf"\dot{{Q}}_{{V}} = {label_number(PHI_V)}\,\mathrm{{W}}", P_WHITE),
        ], size=LABEL_FONT_SIZE - 2)
        v_head = body_text(tr("Ventilation", "Lüftung"), font_size=LABEL_FONT_SIZE, color=VENT_BLUE).move_to(v_card["head_at"])
        vol = H["air"].copy().set_fill(VENT_BLUE, opacity=0.3).set_z_index(-1)
        half = self._half_volume(H).set_fill(VENT_BLUE, opacity=0.3).set_stroke(width=0).set_z_index(-1)
        hour = clock_glyph(np.array([-6.2, 1.45, 0.0]), r=0.34, color=VENT_BLUE)
        hour_tag = math_label(r"1\,\mathrm{h}", size=LABEL_FONT_SIZE, color=VENT_BLUE).next_to(hour["group"], DOWN, buff=0.12)
        row_v, box_v, it_v = math_panel([
            ("qv", r"Q_{V}", VENT_BLUE), (None, "=", P_WHITE),
            ("n", r"n", P_YELLOW), (None, r"\cdot", P_WHITE),
            ("v", r"V", P_YELLOW), (None, r"\cdot", P_WHITE),
            ("rc", r"\rho\,c_{p}", P_GREEN), (None, r"\cdot", P_WHITE),
            ("dt", r"\Delta\theta", P_BLUE), (None, r"\cdot", P_WHITE),
            ("t", r"t", P_PRIMARY), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        ring_n = highlight_param(it_v, "n", color=P_YELLOW)
        ring_v = highlight_param(it_v, "v", color=P_YELLOW)
        ring_rc = highlight_param(it_v, "rc", color=P_GREEN)
        self.add(_veil(row_v))
        self.play(FadeOut(VGroup(du_g["group"], more, unproven, du_unit, ring_u2, row_t2)), FadeOut(du_read), FadeOut(sash), FadeIn(ajar), run_time=0.8)
        self.play(stage.transition("demand.recap.loss.formula-box-to-ventilation", source=box_t2, target=box_v), FadeIn(sym_v), *_outline(row_v, 2), run_time=1.6)
        hold_for(self, self.NARRATION, "lueftung")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "luftwechsel"))
        self.play(FadeIn(VGroup(v_card["frame"], v_head)), Create(ring_n), *_terms(row_v, 2, 3), run_time=1.6)
        self.wait(2.4)
        self.play(FadeIn(v_card["rows"][0]), FadeIn(hour["group"]), FadeIn(hour_tag), run_time=1.0)
        self.play(self._fill_up(half), Rotate(hour["hand"], angle=-TAU, about_point=hour["center"]), run_time=2.4, rate_func=linear)
        hold_for(self, self.NARRATION, "luftwechsel", during=lambda rt: [self._fill_up(half), Rotate(hour["hand"], angle=-TAU, about_point=hour["center"], rate_func=linear)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "volumen"))
        self.play(FadeOut(half), FadeOut(hour["group"]), FadeOut(hour_tag), FadeIn(vol), in_place(stage.transition("demand.recap.loss.ring-n-to-v", source=ring_n, target=ring_v)), *_terms(row_v, 3, 5), run_time=1.6)
        self.wait(1.4)
        self.play(FadeIn(v_card["rows"][1]), run_time=0.8)
        hold_for(self, self.NARRATION, "volumen")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "waermekap"))
        self.play(in_place(stage.transition("demand.recap.loss.ring-v-to-rc", source=ring_v, target=ring_rc)), *_terms(row_v, 5, 7), run_time=1.6)
        self.wait(3.8)
        self.play(FadeIn(v_card["rows"][2]), run_time=0.8)
        hold_for(self, self.NARRATION, "waermekap")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dichte"))
        self.wait(2.6)
        self.play(FadeIn(v_card["rows"][3]), run_time=1.2)
        self.wait(5.4)
        cold = math_label(label_number(1.27, 2), size=LABEL_FONT_SIZE - 2, color=P_BLUE)
        cold.move_to(np.array([6.12 + cold.width / 2, float(v_card["rows"][3].get_center()[1]), 0.0]))
        struck = Line(cold.get_corner(DL) + DL * 0.03, cold.get_corner(UR) + UR * 0.03, color=P_RED, stroke_width=3)
        self.play(FadeIn(cold), run_time=0.8)
        self.wait(1.2)
        self.play(Create(struck), cold.animate.set_opacity(0.45), run_time=0.8)
        hold_for(self, self.NARRATION, "dichte")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lueft_block"))
        self.play(FadeOut(VGroup(ring_rc, cold, struck)), FadeIn(v_card["rows"][4]), *_terms(row_v, 7, 12), run_time=1.4)
        self.play(in_place(stage.transition("demand.recap.loss.ventilation-volume-into-stack", source=vol, target=stack["bars"][5])), FadeIn(labels[5]), Create(leaders[5]), run_time=1.4)
        self.play(FadeOut(vol), FadeOut(ajar), FadeIn(sash), run_time=0.8)
        hold_for(self, self.NARRATION, "lueft_block")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "senke_teile"))
        shift = LEFT * 1.4
        bars_s = stack["bars"].copy().shift(shift)
        brace_t = Brace(VGroup(*bars_s[:5]), LEFT, color=LOSS_BLUE, buff=0.12)
        brace_v = Brace(bars_s[5], LEFT, color=VENT_BLUE, buff=0.12)
        brace_all = Brace(bars_s, LEFT, color=LOSS_BLUE, buff=0.95)
        lab_t = _sym(r"Q_{T}", LOSS_BLUE).next_to(brace_t, LEFT, buff=0.1)
        lab_v = _sym(r"Q_{V}", VENT_BLUE).next_to(brace_v, LEFT, buff=0.1)
        lab_all = _sym(r"Q_{l}", LOSS_BLUE).next_to(brace_all, LEFT, buff=0.1)
        scale_group = VGroup(stack["bars"], labels, leaders, ledger)
        row_s, box_s, it_s = math_panel([
            ("senke", r"Q_{l}", LOSS_BLUE), (None, "=", P_WHITE),
            ("qt", r"Q_{T}", LOSS_BLUE), (None, "+", P_WHITE),
            ("qv", r"Q_{V}", VENT_BLUE), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        glue = [m for m in row_s if all(m is not v for v in it_s.values())]
        self.play(FadeOut(VGroup(H["group"], residents, H["air"], envelope, sym_v, v_card["frame"], v_head, row_v, box_v)), *_levels(life, 0.0),
                  *[FadeOut(r) for r in v_card["rows"]],
                  scale_group.animate.shift(shift), run_time=1.4)
        self.play(GrowFromCenter(brace_t), GrowFromCenter(brace_v), FadeIn(lab_t), FadeIn(lab_v), run_time=1.4)
        hold_for(self, self.NARRATION, "senke_teile")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "summe"))
        self.play(GrowFromCenter(brace_all), FadeIn(lab_all), run_time=1.2)
        self.play(Create(box_s), *[FadeIn(g) for g in glue],
                  in_place(stage.transition("demand.recap.loss.label-sink-into-sum", source=lab_all, target=it_s["senke"])), in_place(stage.transition("demand.recap.loss.label-transmission-into-sum", source=lab_t, target=it_s["qt"])),
                  in_place(stage.transition("demand.recap.loss.label-ventilation-into-sum", source=lab_v, target=it_s["qv"])), run_time=1.4)
        hold_for(self, self.NARRATION, "summe")

        self.play(FadeOut(VGroup(caption, box_s, row_s, brace_t, brace_v, brace_all, lab_t, lab_v, lab_all, scale_group)),
                  run_time=0.6)
        self.wait(0.4)

    @staticmethod
    def _load_chain():
        """🔗 From the heat flow of one surface to the energy of a month — three equal cards in the units W, W and kWh, joined by the sum over the surfaces and the product with the time."""
        entries = ((tr("heat flow per surface", "Wärmestrom je Fläche"), r"\dot{Q}\;\mathrm{in}\;\mathrm{W}"), (tr("load", "Last"), r"\dot{Q}_{T}\;\mathrm{in}\;\mathrm{W}"),
                   (tr("energy", "Energie"), r"Q_{T}\;\mathrm{in}\;\mathrm{kWh}"))
        steps = [window_card(body_text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE), math_label(sym, size=BODY_FONT_SIZE, color=LOSS_BLUE), color=LOSS_BLUE, width=3.6, height=0.84)
                 .move_to(np.array([3.2, y, 0.0])) for (name, sym), y in zip(entries, (1.9, 0.62, -0.66))]
        links = []
        for upper, lower, sign in zip(steps, steps[1:], (r"\Sigma", r"\cdot\; t")):
            arrow = Arrow(upper.get_bottom(), np.array([upper.get_bottom()[0], lower.get_top()[1], 0.0]), buff=0.05, color=P_WHITE, stroke_width=3, tip_length=0.14, max_tip_length_to_length_ratio=1.0)
            links.append((arrow, math_label(sign, size=BODY_FONT_SIZE, color=P_WHITE).next_to(arrow, RIGHT, buff=0.2)))
        return steps, links

    @staticmethod
    def _fill_up(shape):
        """🪣 Let a volume rise from the floor to its full height at constant width."""
        height, low, x = float(shape.height), float(shape.get_bottom()[1]), float(shape.get_x())

        def step(mob, alpha):
            mob.stretch_to_fit_height(max(0.01, height * alpha))
            mob.move_to(np.array([x, low + mob.height / 2, 0.0]))

        return UpdateFromAlphaFunc(shape, step)

    @staticmethod
    def _half_volume(H):
        """🌬️ Half of the room volume measured from the floor — the share the air change n = 0.5 per hour exchanges."""
        corners = H["air"].get_vertices()
        low, wall_top, peak = float(corners[:, 1].min()), float(corners[2][1]), float(corners[:, 1].max())
        x0, x1 = float(corners[:, 0].min()), float(corners[:, 0].max())
        height = N_AIR * ((wall_top - low) + 0.5 * (peak - wall_top))
        return Polygon(*_pts((x0, low), (x1, low), (x1, low + height), (x0, low + height)))

#endregion


#region Beat 3 – Die Gewinnseite & der Ausnutzungsgrad

class Beat3_Gewinnseite(Scene):
    NARRATION = [
        ("intro",
         "Opposite the losses we now place the other pan of the scales: the heat the building gets for free.",
         "Den Verlusten stellen wir jetzt die andere Waagschale gegenüber: die Wärme, die das Gebäude kostenlos bekommt."),
        ("solar",
         "First there is the sun. Its radiation enters the house through the glazing and becomes the solar gain $Q_S$.",
         "Da ist zuerst die Sonne. Ihre Strahlung dringt durch die Verglasung ins Haus und wird zum solaren Gewinn $Q_S$."),
        ("fenster",
         r"How much radiation comes in is determined first by the window area $A$, in our house $30\;\mathrm{m^2}$.",
         r"Wie viel Strahlung hereinkommt, bestimmt als Erstes die Fensterfläche $A$, in unserem Haus $30\;\mathrm{m^2}$."),
        ("einstrahlung",
         r"Every square metre of this façade receives the irradiation $I_s$. In this spring month that is $65\;\mathrm{kWh/m^2}$.",
         r"Auf jeden Quadratmeter dieser Fassade trifft die Einstrahlung $I_s$. In diesem Frühjahrsmonat sind das $65\;\mathrm{kWh/m^2}$."),
        ("gwert",
         r"Only a part of it passes through the glass. Which share that is, the total solar energy transmittance $g_\perp$ tells us, here $0.6$.",
         r"Durch das Glas kommt aber nur ein Teil davon. Welcher Anteil das ist, sagt der Gesamtenergiedurchlassgrad $g_\perp$, hier $0{,}6$."),
        ("fs",
         "Overhangs and neighbouring buildings take sun away as well. That is what the shading factor $F_S$ stands for, $0.8$ as in the heating video.",
         "Auch Überhänge und Nachbargebäude nehmen uns Sonne weg. Dafür steht der Verschattungsfaktor $F_S$, wie im Heizungsvideo $0{,}8$."),
        ("weitere",
         "Then there are sun protection $F_C = 1$, the reduction factor for the frame $F_F = 0.70$ and oblique incidence $F_W = 0.90$.",
         "Dazu kommen der Sonnenschutz $F_C = 1$, der Abminderungsfaktor für den Rahmen $F_F = 0{,}70$ und der schräge Einfall $F_W = 0{,}90$."),
        ("solar_block",
         r"If we multiply everything, we get the solar heat gain $Q_S$ for the month, $590\;\mathrm{kWh}$.",
         r"Multiplizieren wir alles miteinander, erhalten wir für den Monat den solaren Wärmegewinn $Q_S$ von $590\;\mathrm{kWh}$."),
        ("intern",
         "Then there are the internal gains $Q_i$. Their heat is given off by people, devices and lighting in the house.",
         "Dazu kommen die internen Gewinne $Q_i$. Die Wärme dafür geben Personen, Geräte und Beleuchtung im Haus ab."),
        ("q_i",
         r"For a single-family house DIN TS 18599 part 10 sets a flat value of $q_i = 45\;\mathrm{Wh/(m^2\,d)}$ for this.",
         r"Für ein Einfamilienhaus setzt DIN TS 18599 Teil 10 dafür pauschal $q_i = 45\;\mathrm{Wh/(m^2\,d)}$ an."),
        ("a_n",
         r"They apply to every square metre of useful area $A_N$. Our house has two storeys of $80\;\mathrm{m^2}$ each, together $160\;\mathrm{m^2}$.",
         r"Sie gelten für jeden Quadratmeter Nutzfläche $A_N$. Unser Haus hat zwei Geschosse, jedes misst $80\;\mathrm{m^2}$, zusammen also $160\;\mathrm{m^2}$."),
        ("t_i",
         r"Over the 31 days of the month this heat adds up until we reach $Q_i = 223\;\mathrm{kWh}$. With that the second block of the gains is in place too.",
         r"Über die 31 Tage des Monats sammelt sich diese Wärme an, bis wir bei $Q_i = 223\;\mathrm{kWh}$ sind. Damit steht auch der zweite Block der Gewinne."),
        ("eta",
         "Both blocks together are our gains. But not every free kilowatt-hour actually helps us.",
         "Beide Blöcke zusammen sind unsere Gewinne. Doch nicht jede freie Kilowattstunde hilft uns auch."),
        ("eta_h",
         r"How much helps is given by the utilisation factor $\eta$. It depends on the ratio $\gamma = Q_g / Q_l$ and falls the more gains there are per losses.",
         r"Wie viel hilft, sagt der Ausnutzungsgrad $\eta$. Er hängt vom Verhältnis $\gamma = Q_g / Q_l$ ab und sinkt, je mehr Gewinne auf die Verluste kommen."),
        ("wert",
         r"In our month $\eta$ is about $0.86$. This share of the free heat the building really uses.",
         r"In unserem Monat liegt $\eta$ bei rund $0{,}86$. Diesen Anteil der freien Wärme nutzt das Gebäude tatsächlich."),
        ("ueberhitzung",
         "The rest arrives when no heat is needed. It only overheats the room.",
         "Der Rest fällt an, wenn gerade keine Wärme gebraucht wird. Er überhitzt nur den Raum."),
        ("bilanz",
         r"So the usable gains $\eta \cdot Q_g$ cover a part of the losses $Q_l$. What is still missing above them, the heating supplies.",
         r"Die nutzbaren Gewinne $\eta \cdot Q_g$ decken also einen Teil der Verluste $Q_l$. Was darüber noch fehlt, liefert die Heizung."),
        ("bilanz_qh",
         r"Exactly this rest is the heating demand, $Q_h = Q_l - \eta \cdot Q_g$. It is the useful energy that arrives in the room.",
         r"Genau dieser Rest ist der Heizwärmebedarf, $Q_h = Q_l - \eta \cdot Q_g$. Er ist die Nutzenergie, die am Raum ankommt."),
    ]
    TOPIC_ENDS = ("intro", "solar_block", "t_i", "wert")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The gain side & the utilisation factor", "Die Gewinnseite & der Ausnutzungsgrad"))
        din = _din_ref(_references.cite(("din-v-4108-6", "gewinne"), ("din-ts-18599-10", "intern")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        H = _home(np.array([-2.5, 0.0, 0.0]), 0.9)
        P = _paths(H, reach=0.8)
        G = _gains(H)
        S = _solar(H, 2.1)
        shade = _shaded(H, S)
        rad = _heater(H)
        life = _gain_life(H, G)
        warm_rad = _life(H, [warm_top(rad)])
        envelope = _envelope(H)

        base_y, unit, width = -0.9, 2.9 / Q_L, 1.0
        x_sink, x_gain = 0.95, 2.35

        def block(x, y0, value, color, opacity=0.85):
            h = value * unit
            return Rectangle(width=width, height=h, color=color, fill_color=color, fill_opacity=opacity,
                             stroke_width=1.2).move_to(np.array([x, base_y + y0 * unit + h / 2, 0.0]))

        sink = block(x_sink, 0.0, Q_L, LOSS_BLUE)
        sink.set_fill(interpolate_color(ManimColor(P_DEEP_DARK), ManimColor(LOSS_BLUE), 0.6), opacity=1.0)
        ground = Line(np.array([x_sink - 0.75, base_y, 0.0]), np.array([x_gain + 0.75, base_y, 0.0]),
                      color=P_WHITE, stroke_width=2, stroke_opacity=0.5)
        cap_sink = math_label(r"Q_{l}", np.array([x_sink, base_y - 0.38, 0.0]), size=BODY_FONT_SIZE, color=LOSS_BLUE)
        cap_gain = math_label(r"Q_{g}", np.array([x_gain, base_y - 0.38, 0.0]), size=BODY_FONT_SIZE, color=SOLAR_YELLOW)

        def loss_flows(rt):
            return [_stream([*P["trans"], *P["win"], *P["floor"]], LOSS_BLUE, rt)]

        self.add(H["air"])
        self.play(Create(H["group"]), run_time=1.2)
        self.play(FadeIn(G["sources"]), run_time=0.6)
        self.add(*[ring for _level, ring in (*life, warm_rad)])
        self.play(Create(envelope), Create(ground), GrowFromEdge(sink, DOWN), FadeIn(cap_sink), *_levels(life, 1.0),
                  H["air"].animate.set_fill(P_ORANGE, opacity=0.07),
                  *loss_flows(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.2 + 0.6 + 1.4, during=loss_flows)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "solar"))
        g_t, fs_t = ValueTracker(0.0), ValueTracker(0.0)
        g_g = _gauge(r"g_{\perp}", P_ORANGE, np.array([5.45, 1.85, 0.0]), g_t)
        fs_g = _gauge(r"F_{S}", P_TEAL, np.array([5.45, 1.85, 0.0]), fs_t)
        s_card = _card("", P_YELLOW, [
            (lambda: rf"A = {label_number(A_WINDOW)}\,\mathrm{{m^{{2}}}}", P_CYAN),
            (lambda: rf"I_{{s}} = {label_number(I_S)}\,\mathrm{{kWh/m^{{2}}}}", P_YELLOW),
            (lambda: rf"g_{{\perp}} = {label_number(G_VALUE, 2)}", P_ORANGE),
            (lambda: rf"F_{{S}} = {label_number(F_S, 2)}", P_TEAL),
            (lambda: rf"Q_{{S}} = {label_number(Q_SOLAR)}\,\mathrm{{kWh}}", SOLAR_YELLOW),
        ], top=1.45)
        glass = VGroup(*[Line(np.array([w["outer"], w["sill"], 0.0]), np.array([w["outer"], w["lintel"], 0.0]),
                              color=P_CYAN, stroke_width=7.5) for w in (H["lo"], H["up"])])
        patches = VGroup(*[Rectangle(width=0.55, height=0.07, stroke_width=0, fill_color=SOLAR_YELLOW, fill_opacity=0.9)
                           .move_to(np.array([float(np.mean([p[0] for p in lands])), y + 0.04, 0.0]))
                           for lands, y in ((S["rays"]["lands"][1:2], H["floor_y"]), (S["rays"]["lands"][4:6], float(H["hs"]["level_1"].get_top()[1])))]).set_z_index(-0.5)
        solar_block = block(x_gain, 0.0, Q_SOLAR, SOLAR_YELLOW)
        row_s, box_s, it_s = math_panel([
            ("qs", r"Q_{S}", SOLAR_YELLOW), (None, "=", P_WHITE),
            ("a", r"A", P_CYAN), (None, r"\cdot", P_WHITE),
            ("i", r"I_{s}", P_YELLOW), (None, r"\cdot", P_WHITE),
            ("g", r"g_{\perp}", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("f", r"F_{S}", P_TEAL), (None, r"\cdot", P_WHITE), (None, r"F_{C}", P_TEAL), (None, r"\cdot", P_WHITE),
            (None, r"F_{F}", P_TEAL), (None, r"\cdot", P_WHITE), (None, r"F_{W}", P_TEAL),
            (None, rf"\quad F_{{C}}={label_number(F_C)},", P_PRIMARY), (None, rf"F_{{F}}={label_number(F_F, 2)},", P_PRIMARY), (None, rf"F_{{W}}={label_number(F_W, 2)}", P_PRIMARY),
        ], **PANEL)
        ring_a = highlight_param(it_s, "a", color=P_CYAN)
        ring_i = highlight_param(it_s, "i", color=P_YELLOW)
        ring_g = highlight_param(it_s, "g", color=P_ORANGE)
        ring_f = highlight_param(it_s, "f", color=P_TEAL)
        sunny = lambda rt: [_sunshine(S["paths"], rt)]
        shaded_sun = lambda rt: [_sunshine(shade["paths"], rt)]
        gone = [*shade["full"], *shade["lost"]]
        self.add(_veil(row_s))
        self.play(FadeIn(S["sun"], scale=0.7), _shine(S), Create(glass), run_time=1.6)
        self.play(*sunny(2.6), run_time=2.6)
        self.play(Create(box_s), *_outline(row_s, 2), *sunny(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "solar", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fenster"))
        s_head = body_text(tr("Solar gains", "Solare Gewinne"), font_size=LABEL_FONT_SIZE, color=SOLAR_YELLOW).move_to(s_card["head_at"])
        self.play(FadeIn(s_card["frame"]), FadeIn(s_head), Create(ring_a), *_terms(row_s, 2, 3),
                  *sunny(1.6), run_time=1.6)
        self.play(*sunny(2.8), run_time=2.8)
        self.play(FadeIn(s_card["rows"][0]), *sunny(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "fenster", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "einstrahlung"))
        self.play(in_place(stage.transition("demand.recap.gain.ring-a-to-i", source=ring_a, target=ring_i)), *_terms(row_s, 3, 5),
                  *sunny(1.6), run_time=1.6)
        self.play(*sunny(4.0), run_time=4.0)
        self.play(FadeIn(s_card["rows"][1]), *sunny(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "einstrahlung", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gwert"))
        self.play(FadeIn(g_g["static"]), in_place(stage.transition("demand.recap.gain.ring-i-to-g", source=ring_i, target=ring_g)), *_terms(row_s, 5, 7),
                  *sunny(1.6), run_time=1.6)
        self.play(*sunny(4.4), run_time=4.4)
        self.play(g_t.animate.set_value(G_VALUE), FadeIn(s_card["rows"][2]), *sunny(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "gwert", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "fs"))
        self.play(FadeOut(g_g["static"]), FadeIn(fs_g["static"]), Create(shade["canopies"]), FadeIn(shade["strips"]), FadeOut(shade["full"]), FadeIn(shade["stopped"]), in_place(stage.transition("demand.recap.gain.ring-g-to-f", source=ring_g, target=ring_f)),
                  *_terms(row_s, 7, 9), run_time=1.6)
        self.play(FadeIn(shade["neighbour"]), FadeOut(shade["lost"]), FadeIn(shade["caught"]), run_time=1.0)
        self.play(*shaded_sun(3.4), run_time=3.4)
        self.play(fs_t.animate.set_value(F_S), FadeIn(s_card["rows"][3]), *shaded_sun(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "fs", during=shaded_sun)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "weitere"))
        self.play(FadeOut(fs_g["static"]), FadeOut(ring_f), *shaded_sun(1.2), run_time=1.2)
        for lead, factor, value in ((0.6, 9, 15), (2.8, 11, 16), (2.0, 13, 17)):
            self.play(*shaded_sun(lead), run_time=lead)
            self.play(*_terms(row_s, factor, factor + 2), *_terms(row_s, value, value + 1), *shaded_sun(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "weitere", during=shaded_sun)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "solar_block"))
        self.play(FadeIn(patches), *shaded_sun(1.0), run_time=1.0)
        self.play(*shaded_sun(2.8), run_time=2.8)
        self.play(in_place(stage.transition("demand.recap.gain.patches-into-solar-block", source=patches, target=solar_block)), FadeIn(cap_gain), FadeIn(s_card["rows"][4]),
                  *shaded_sun(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "solar_block", during=shaded_sun)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "intern"))
        an_t, t_t, qi_t = [ValueTracker(0.0) for _ in range(3)]
        i_card = _card("", INT_ORANGE, [
            (lambda: rf"q_{{i}} = {label_number(Q_I_SPEC)}\,\mathrm{{Wh/(m^{{2}}\,d)}}", P_ORANGE),
            (lambda: rf"A_{{N}} = {label_number(an_t.get_value())}\,\mathrm{{m^{{2}}}}", P_CYAN),
            (lambda: rf"t = {label_number(t_t.get_value())}\,\mathrm{{d}}", P_PRIMARY),
            (lambda: rf"Q_{{i}} = {label_number(qi_t.get_value())}\,\mathrm{{kWh}}", INT_ORANGE),
        ], top=1.85)
        floor_tops = (H["floor_y"], float(H["hs"]["level_1"].get_top()[1]))
        span_x0, span_x1 = float(H["hs"]["x_l"]), float(H["hs"]["x_r"])
        band = lambda top, thick, color, opacity: Rectangle(width=span_x1 - span_x0, height=thick, stroke_width=0, fill_color=color,
                                                            fill_opacity=opacity).move_to(np.array([(span_x0 + span_x1) / 2, top + thick / 2, 0.0]))
        tile_w = _metre(H)
        count = int((span_x1 - span_x0) / tile_w)
        tiles = lambda top, color: VGroup(*[Rectangle(width=0.93 * (span_x1 - span_x0) / count, height=0.06, stroke_width=0, fill_color=color, fill_opacity=0.95)
                                            .move_to(np.array([span_x0 + (i + 0.5) * (span_x1 - span_x0) / count, top + 0.03, 0.0])) for i in range(count)])
        floors = VGroup(*[tiles(top, P_CYAN) for top in floor_tops]).set_z_index(-0.5)
        one = floors[0][1].copy().set_fill(INT_ORANGE)
        one_tag = math_label(rf"{label_number(Q_I_SPEC)}\,\mathrm{{Wh}}", np.array([float(one.get_center()[0]) + 0.05, floor_tops[0] + 0.3, 0.0]), size=LABEL_FONT_SIZE, color=INT_ORANGE)
        storey_tags = VGroup(*[math_label(rf"{label_number(A_STOREY)}\,\mathrm{{m^{{2}}}}", np.array([span_x1 + 0.32, top + 0.06, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="left") for top in floor_tops])
        heat_pack = VGroup(*[band(top, 0.12, INT_ORANGE, 0.9) for top in floor_tops]).set_z_index(-0.5)
        landings = [(np.array(src, dtype=float), top) for sources, top in zip((G["ground_sources"], G["upper_sources"]), floor_tops) for src in sources]
        spread = lambda: self._heat_spread([[src[0] for src in sources] for sources in (G["ground_sources"], G["upper_sources"])], floor_tops, span_x0, span_x1,
                                           t_t.get_value() / DAYS)
        intern_block = block(x_gain, 0.0, Q_INTERN, INT_ORANGE)
        row_i, box_i, it_i = math_panel([
            ("qi", r"Q_{i}", INT_ORANGE), (None, "=", P_WHITE),
            ("q", r"q_{i}", P_ORANGE), (None, r"\cdot", P_WHITE),
            ("a", r"A_{N}", P_CYAN), (None, r"\cdot", P_WHITE),
            ("t", r"t", P_PRIMARY), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        ring_q = highlight_param(it_i, "q", color=P_ORANGE)
        ring_an = highlight_param(it_i, "a", color=P_CYAN)
        ring_t = highlight_param(it_i, "t", color=P_PRIMARY)
        self.add(_veil(row_i))
        self.play(FadeOut(VGroup(s_card["frame"], s_head, glass, shade["canopies"], shade["strips"], shade["stopped"], shade["neighbour"], shade["caught"], patches, S["sun"], *[ray for ray in (*S["rays"]["out"], *S["rays"]["in"]) if ray not in gone], row_s)),
                  *[FadeOut(r) for r in s_card["rows"]], *_levels(life, 0.0), run_time=0.8)
        self.play(stage.transition("demand.recap.gain.formula-box-to-internal", source=box_s, target=box_i), run_time=1.6)
        self.play(*_outline(row_i, 2), life[0][0].animate.set_value(1.0), run_time=1.0)
        self.play(life[1][0].animate.set_value(1.0), run_time=1.0)
        self.play(life[2][0].animate.set_value(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "intern")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "q_i"))
        i_head = body_text(tr("Internal gains", "Interne Gewinne"), font_size=LABEL_FONT_SIZE, color=INT_ORANGE).move_to(i_card["head_at"])
        self.play(FadeIn(i_card["frame"]), FadeIn(i_head), Create(ring_q), *_terms(row_i, 2, 3), run_time=1.6)
        self.wait(2.8)
        self.play(FadeIn(i_card["rows"][0]), FadeIn(one), FadeIn(one_tag, shift=UP * 0.1), run_time=1.0)
        hold_for(self, self.NARRATION, "q_i")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a_n"))
        self.play(in_place(stage.transition("demand.recap.gain.ring-q-to-an", source=ring_q, target=ring_an)), FadeOut(one), FadeOut(one_tag), *_terms(row_i, 3, 5), run_time=1.6)
        self.wait(1.4)
        self.add(i_card["rows"][1])
        for k, (floor, tag) in enumerate(zip(floors, storey_tags), start=1):
            self.play(LaggedStart(*[FadeIn(tile) for tile in floor], lag_ratio=0.25), FadeIn(tag), an_t.animate.set_value(k * A_STOREY), run_time=1.6)
        hold_for(self, self.NARRATION, "a_n")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "t_i"))
        self.play(in_place(stage.transition("demand.recap.gain.ring-an-to-t", source=ring_an, target=ring_t)), FadeOut(floors), FadeOut(storey_tags), *_terms(row_i, 5, 8), run_time=1.6)
        self.add(i_card["rows"][2], i_card["rows"][3])
        growing = always_redraw(spread)
        self.add(growing)
        self.play(t_t.animate.set_value(DAYS), qi_t.animate.set_value(Q_INTERN), self._heat_rain(landings, 4.2), run_time=4.2, rate_func=linear)
        self.remove(growing)
        self.add(heat_pack)
        self.play(FadeOut(ring_t), run_time=0.8)
        self.play(in_place(stage.transition("demand.recap.gain.heat-pack-into-internal-block", source=heat_pack, target=intern_block)),
                  solar_block.animate.move_to(np.array([x_gain, base_y + (Q_INTERN + Q_SOLAR / 2) * unit, 0.0])), run_time=1.6)
        self.play(FadeOut(heat_pack), run_time=0.6)
        hold_for(self, self.NARRATION, "t_i")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "eta"))
        self.play(FadeOut(VGroup(i_card["frame"], i_head, G["sources"], H["group"], H["air"], envelope, box_i, row_i)),
                  *[FadeOut(r) for r in i_card["rows"]], *_levels(life, 0.0), run_time=1.0)
        self.play(Indicate(VGroup(intern_block, solar_block), color=P_WHITE, scale_factor=1.0), run_time=1.4)
        hold_for(self, self.NARRATION, "eta")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "eta_h"))
        gamma_t = ValueTracker(0.02)
        graph = self._eta_graph(gamma_t)
        ratio = math_row([(None, r"\gamma", P_WHITE), (None, "=", P_WHITE), (None, r"Q_{g}", SOLAR_YELLOW), (None, r"/", P_WHITE), (None, r"Q_{l}", LOSS_BLUE)], font_size=BODY_FONT_SIZE, buff=0.14)[0]
        quotient = math_label(rf"=\;{label_number(Q_G)}\;/\;{label_number(Q_L)}\;\approx\;{label_number(Q_G / Q_L, 2)}", size=BODY_FONT_SIZE, color=P_WHITE)
        VGroup(ratio, quotient).arrange(RIGHT, buff=0.2).move_to(np.array([-3.3, 2.3, 0.0]))
        usable = block(x_gain, 0.0, Q_USABLE, ETA_GREEN)
        waste = block(x_gain, Q_USABLE, Q_G - Q_USABLE, P_RED, 0.6)
        spill = DashedLine(np.array([x_gain - 0.65, base_y + Q_G * unit, 0.0]),
                           np.array([x_gain + 0.65, base_y + Q_G * unit, 0.0]), color=P_RED, stroke_width=2)
        spill_note = body_text(tr("Overheating", "Überhitzung"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(
            np.array([3.95, base_y + (Q_USABLE + (Q_G - Q_USABLE) / 2) * unit, 0.0]))
        row_e, box_e, it_e = math_panel([
            ("eta", r"\eta", ETA_GREEN), (None, r"\cdot", P_WHITE),
            ("quelle", r"Q_{g}", SOLAR_YELLOW),
            (None, rf"\;\approx\;{label_number(ETA_H, 2)}\;\cdot\;{label_number(Q_G)}\,\mathrm{{kWh}}\;\approx\;{label_number(Q_USABLE)}\,\mathrm{{kWh}}", P_WHITE),
        ], **PANEL)
        ring_eta = highlight_param(it_e, "eta", color=ETA_GREEN)
        self.add(_veil(row_e))
        self.play(FadeIn(graph["frame"]), run_time=1.0)
        self.play(Create(graph["curve"]), run_time=2.0)
        self.add(graph["dot"])
        self.wait(0.6)
        self.play(FadeIn(ratio), run_time=0.8)
        self.wait(1.0)
        self.play(gamma_t.animate.set_value(1.8), run_time=2.4)
        self.play(Create(box_e), *_outline(row_e, 3), Create(ring_eta), run_time=1.4)
        hold_for(self, self.NARRATION, "eta_h")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wert"))
        self.play(FadeIn(quotient), gamma_t.animate.set_value(Q_G / Q_L), run_time=1.8)
        self.play(Create(graph["guides"]), FadeIn(graph["reading"]), run_time=1.2)
        self.play(*_terms(row_e, 3, 4), run_time=0.8)
        self.play(stage.transition("demand.recap.gain.blocks-into-usable-and-waste", source=VGroup(intern_block, solar_block), target=VGroup(usable, waste)), Create(spill),
                  run_time=1.4)
        self.remove(intern_block, solar_block)
        hold_for(self, self.NARRATION, "wert")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "ueberhitzung"))
        self.play(*[FadeOut(m) for m in (graph["frame"], graph["curve"], graph["dot"], graph["guides"], graph["reading"], ratio, quotient, ring_eta)], run_time=0.8)
        self.add(H["air"])
        self.play(Create(H["group"]), Create(envelope), FadeIn(G["sources"]),
                  H["air"].animate.set_fill(P_RED, opacity=0.16), FadeIn(spill_note), *_levels(life, 1.0), run_time=1.6)
        hold_for(self, self.NARRATION, "ueberhitzung")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz"))
        cap_sum = math_label(r"\eta\cdot Q_{g}+Q_{h}", np.array([x_gain, base_y - 0.38, 0.0]), size=BODY_FONT_SIZE, color=P_WHITE)
        demand = block(x_gain, Q_USABLE, Q_L - Q_USABLE, DEMAND_RED)
        level = DashedLine(np.array([x_sink + 0.65, base_y + Q_L * unit, 0.0]),
                           np.array([x_gain + 0.65, base_y + Q_L * unit, 0.0]), color=P_WHITE, stroke_width=1.8,
                           stroke_opacity=0.55)
        lab_use = math_label(rf"\eta\cdot Q_{{g}}", np.array([3.0, base_y + Q_USABLE / 2 * unit - 0.07, 0.0]),
                             size=LABEL_FONT_SIZE + 1, color=ETA_GREEN, edge="left")
        lab_dem = math_label(r"Q_{h}", np.array([3.0, base_y + (Q_USABLE + (Q_L - Q_USABLE) / 2) * unit - 0.07, 0.0]),
                             size=BODY_FONT_SIZE, color=DEMAND_RED, edge="left")
        row_b, box_b, it_b = math_panel([
            ("qh", r"Q_{h}", DEMAND_RED), (None, "=", P_WHITE),
            ("senke", r"Q_{l}", LOSS_BLUE), (None, "−", P_WHITE),
            ("eta", r"\eta", ETA_GREEN), (None, r"\cdot", P_WHITE),
            ("quelle", r"Q_{g}", SOLAR_YELLOW), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        ring_h = highlight_param(it_b, "qh", color=DEMAND_RED)
        self.play(FadeOut(VGroup(spill, spill_note, waste, cap_gain)),
                  H["air"].animate.set_fill(P_ORANGE, opacity=0.07), run_time=0.8)
        self.play(FadeIn(lab_use), run_time=1.0)
        self.wait(1.2)
        self.play(Create(level), run_time=1.2)
        self.wait(0.8)
        self.play(FadeIn(rad), in_place(stage.transition("demand.recap.gain.radiator-into-demand", source=rad, target=demand)), FadeIn(cap_sum), FadeIn(lab_dem), warm_rad[0].animate.set_value(1.0), run_time=1.6)
        hold_for(self, self.NARRATION, "bilanz")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "bilanz_qh"))
        self.play(stage.transition("demand.recap.gain.formula-box-to-balance", source=box_e, target=box_b), in_place(stage.transition("demand.recap.gain.formula-to-balance", source=row_e, target=row_b)),
                  in_place(stage.transition("demand.recap.gain.demand-label-into-qh", source=lab_dem, target=it_b["qh"])), run_time=1.4)
        self.play(Create(ring_h), run_time=0.6)
        hold_for(self, self.NARRATION, "bilanz_qh")

        self.play(FadeOut(VGroup(caption, ring_h, box_b, row_b, sink, cap_sink, cap_sum, usable, demand, lab_use, lab_dem,
                                 level, ground, rad, envelope, H["group"], H["air"], G["sources"])), *_levels([*life, warm_rad], 0.0), run_time=0.6)
        self.wait(0.4)

    @staticmethod
    def _heat_spread(sources, tops, x0: float, x1: float, share: float):
        """🟧 Heat lying on both floors after ``share`` of the month: it starts under every source, runs sideways until the floor is covered and gets thicker with every hour."""
        group = VGroup()
        for xs, top in zip(sources, tops):
            edges = sorted(xs)
            reach = max([edges[0] - x0, x1 - edges[-1], *[(b - a) / 2 for a, b in zip(edges, edges[1:])]]) * min(1.0, share / 0.7)
            spans = []
            for x in edges:
                lo, hi = max(x0, x - reach - 0.02), min(x1, x + reach + 0.02)
                if spans and lo <= spans[-1][1]:
                    spans[-1][1] = hi
                else:
                    spans.append([lo, hi])
            thick = 0.03 + 0.09 * share
            group.add(*[Rectangle(width=hi - lo, height=thick, stroke_width=0, fill_color=INT_ORANGE, fill_opacity=0.9).move_to(np.array([(lo + hi) / 2, top + thick / 2, 0.0]))
                        for lo, hi in spans])
        return group.set_z_index(-0.5)

    @staticmethod
    def _heat_rain(landings, seconds: float, *, drops: int = 3, period: float = 1.4):
        """🌧️ Heat packets falling from every internal source onto the floor below it, all sources in the same rhythm."""
        dots = VGroup(*[Dot(src, radius=0.045, color=INT_ORANGE, stroke_width=0) for src, _top in landings for _ in range(drops)]).set_z_index(2)

        def fall(group, alpha):
            ramp = min(1.0, alpha * 10, (1.0 - alpha) * 10)
            for k, dot in enumerate(group):
                src, top = landings[k // drops]
                u = (alpha * seconds / period + (k % drops) / drops) % 1.0
                dot.move_to(np.array([src[0], src[1] + (top + 0.05 - src[1]) * u ** 1.4, 0.0]))
                dot.set_fill(INT_ORANGE, opacity=ramp * min(1.0, u / 0.15, (1.0 - u) / 0.08))

        return UpdateFromAlphaFunc(dots, fall, remover=True, rate_func=linear)

    @staticmethod
    def _eta_graph(gamma):
        """📈 Utilisation factor η over the ratio γ of gains to losses — a live dot follows ``gamma`` along the curve, two guides read the value of the month."""
        axes = labeled_axes((-5.4, -0.95, 0.0), x_len=4.2, y_len=2.7, color=P_WHITE)
        at = lambda g, e: axes["pt"](g / 2.0, e / 1.1)
        ticks = VGroup(*[math_label(label_number(g, 1), at(g, 0.0) + DOWN * 0.3, size=LABEL_FONT_SIZE - 2, color=P_WHITE) for g in (0.5, 1.0, 1.5, 2.0)],
                       *[math_label(label_number(e, 1), at(0.0, e) + LEFT * 0.3 + DOWN * 0.07, size=LABEL_FONT_SIZE - 2, color=P_WHITE) for e in (0.5, 1.0)])
        names = VGroup(math_label(r"\gamma", at(2.0, 0.0) + RIGHT * 0.22, size=BODY_FONT_SIZE, color=P_WHITE), math_label(r"\eta", at(0.0, 1.1) + LEFT * 0.28, size=BODY_FONT_SIZE, color=ETA_GREEN))
        xs = np.linspace(0.001, 2.0, 90)
        curve = VMobject(color=ETA_GREEN, stroke_width=3.5).set_points_as_corners([at(x, eta_heat(x)) for x in xs])
        dot = always_redraw(lambda: Dot(at(gamma.get_value(), eta_heat(gamma.get_value())), radius=0.08, color=P_WHITE))
        g_end = Q_G / Q_L
        guides = VGroup(DashedLine(at(g_end, 0.0), at(g_end, ETA_H), color=P_WHITE, stroke_width=1.8, stroke_opacity=0.7),
                        DashedLine(at(g_end, ETA_H), at(0.0, ETA_H), color=ETA_GREEN, stroke_width=1.8, stroke_opacity=0.9))
        reading = math_label(rf"\eta \approx {label_number(ETA_H, 2)}", size=BODY_FONT_SIZE, color=ETA_GREEN).next_to(at(g_end, ETA_H), RIGHT, buff=0.25).shift(UP * 0.16)
        return {"frame": VGroup(axes["group"], ticks, names), "curve": curve, "dot": dot, "guides": guides, "reading": reading}

#endregion


#region Beat 4 – Dieselbe Bilanz im Sommer

class Beat4_WinterUndSommer(Scene):
    NARRATION = [
        ("intro",
         "This balance now runs through the whole year. Only the two pans of the scales change their height.",
         "Diese Bilanz läuft nun durch das ganze Jahr. Dabei ändern nur die beiden Waagschalen ihre Höhe."),
        ("januar",
         r"In January it is as cold outside as on the example winter day, with $\Delta\theta = 20\;\mathrm{K}$, and the sun is low.",
         r"Im Januar ist es draußen so kalt wie am Beispiel-Wintertag, mit $\Delta\theta = 20\;\mathrm{K}$, und die Sonne steht tief."),
        ("januar_schalen",
         r"That is why the loss pan $Q_l$ is high and the gain pan small. In return almost all gains are used, $\eta$ is about $0.98$.",
         r"Deshalb ist die Verlustschale $Q_l$ hoch und die Gewinnschale klein. Dafür werden fast alle Gewinne genutzt, $\eta$ liegt bei rund $0{,}98$."),
        ("januar_luecke",
         "A gap remains between the two pans, and this gap is the heating demand $Q_h$.",
         "Zwischen den beiden Schalen bleibt eine Lücke, und diese Lücke ist der Heizwärmebedarf $Q_h$."),
        ("juli",
         r"In July the picture tips over: the sun is high, and between $20\,\mathrm{°C}$ outside and $26\,\mathrm{°C}$ in the room there are only $\Delta\theta = 6\;\mathrm{K}$.",
         r"Im Juli kippt das Bild: Die Sonne steht hoch, und zwischen $20\,\mathrm{°C}$ draußen und $26\,\mathrm{°C}$ im Raum liegen nur $\Delta\theta = 6\;\mathrm{K}$."),
        ("juli_schalen",
         r"With it the losses shrink as well, and they count only with $\eta_c$ of about $0.53$. Sun and internal loads, however, supply more heat.",
         r"Damit schrumpfen auch die Verluste, und sie zählen nur mit $\eta_c$ von rund $0{,}53$. Sonne und interne Lasten liefern dagegen mehr Wärme."),
        ("juli_ueberschuss",
         r"Now the gains are larger than the usable losses $\eta_c \cdot Q_l$. So the gap opens on the other side.",
         r"Nun sind die Gewinne größer als die nutzbaren Verluste $\eta_c \cdot Q_l$. Die Lücke öffnet sich deshalb auf der anderen Seite."),
        ("juli_kuehlen",
         r"This surplus is what we have to remove. It is called cooling demand, $Q_c = Q_g - \eta_c \cdot Q_l$.",
         r"Diesen Überschuss müssen wir abführen. Er heißt Kältebedarf, $Q_c = Q_g - \eta_c \cdot Q_l$."),
        ("beide",
         "Building and physics are the same in both cases, only the sign is reversed.",
         "Gebäude und Physik sind in beiden Fällen gleich, nur das Vorzeichen kehrt sich um."),
        ("groessen",
         r"For heating we counted the annual demand $Q_h$, for cooling the design load $\dot{Q}_C$. These are two quantities for one and the same envelope.",
         r"Beim Heizen haben wir den Jahresbedarf $Q_h$ gezählt, beim Kühlen die Auslegungslast $\dot{Q}_C$. Das sind zwei Größen für ein und dieselbe Hülle."),
    ]
    TOPIC_ENDS = ("januar_luecke", "juli_kuehlen")

    def construct(self):
        apply_scene_style(self)
        stage = _morph.stage(self, TRANSITIONS)

        subtitle = section_heading(tr("The same balance, two seasons", "Dieselbe Bilanz, zwei Jahreszeiten"))
        din = _din_ref(_references.cite(("din-v-4108-6", "ausnutzung"), ("din-ts-18599-2", "nutzenergie")), subtitle)
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        season, climate, eta_t, rise, gap_open = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        home = _home(np.array([-3.72, 0.086, 0.0]), 0.78)
        people = _residents(home, sunny=True)
        life = [_life(home, [warm_top(people[k]) for k in (0, 3)]), _life(home, [warm_top(people[1])])]

        def mix(a, b, t):
            return a + (b - a) * t.get_value()

        base_y, unit, width = -0.85, 2.9 / Q_L_JAN, 1.25
        x_loss, x_gain = -1.1, 1.15
        mid_x = (x_loss + x_gain) / 2

        def loss_h():
            return mix(Q_L_JAN, Q_L_JUL, climate) * mix(1.0, ETA_C, season)

        def gain_h():
            return mix(Q_USABLE_JAN, Q_G_JUL, climate)

        def column(x, height, color_fn, opacity):
            def build():
                h = max(0.02, height() * unit * rise.get_value())
                c = color_fn()
                return Rectangle(width=width, height=h, color=c, fill_color=c, fill_opacity=opacity,
                                 stroke_width=1.2).move_to(np.array([x, base_y + h / 2, 0.0]))
            return always_redraw(build)

        loss_col = column(x_loss, loss_h, lambda: LOSS_BLUE, 0.55)
        gain_col = column(x_gain, gain_h,
                          lambda: interpolate_color(ManimColor(ETA_GREEN), ManimColor(SOLAR_YELLOW), climate.get_value()), 0.85)

        def gap():
            lo, hi = sorted((loss_h(), gain_h()))
            y0, y1, shown = base_y + lo * unit, base_y + hi * unit, gap_open.get_value()
            if y1 - y0 < 0.08 or shown < 0.02:
                return VGroup()
            at = mid_x + (0.2 if y1 - y0 > 0.6 else 0.0)
            measure = [dim_arrow(np.array([at, y0, 0.0]), np.array([at, y1, 0.0]), color=DEMAND_RED)] if y1 - y0 > 0.6 else [
                Arrow(np.array([at, y + side * 0.34, 0.0]), np.array([at, y, 0.0]), buff=0, color=DEMAND_RED, stroke_width=3, tip_length=0.14, max_tip_length_to_length_ratio=1.0) for y, side in ((y1, 1), (y0, -1))]
            parts = VGroup(
                Rectangle(width=x_gain - x_loss - width, height=y1 - y0, stroke_width=0, fill_color=DEMAND_RED,
                          fill_opacity=0.3).move_to(np.array([mid_x, (y0 + y1) / 2, 0.0])),
                DashedLine(np.array([x_loss + width / 2, y1, 0.0]), np.array([x_gain - width / 2, y1, 0.0]),
                           color=P_WHITE, stroke_width=1.6, stroke_opacity=0.6),
                DashedLine(np.array([x_loss + width / 2, y0, 0.0]), np.array([x_gain - width / 2, y0, 0.0]),
                           color=P_WHITE, stroke_width=1.6, stroke_opacity=0.6),
                *measure,
            )
            for part in parts.family_members_with_points():
                part.set_stroke(opacity=part.get_stroke_opacity() * shown, family=False).set_fill(opacity=part.get_fill_opacity() * shown, family=False)
            return parts

        gap_live = always_redraw(gap)
        ground = Line(np.array([x_loss - 0.75, base_y, 0.0]), np.array([x_gain + 0.75, base_y, 0.0]),
                      color=P_WHITE, stroke_width=2, stroke_opacity=0.5)
        reads = [math_readout(lambda height=height: rf"{label_number(height() * rise.get_value())}\,\mathrm{{kWh}}",
                              lambda x=x, height=height: np.array([x, base_y + height() * unit * rise.get_value() + 0.13, 0.0]), size=LABEL_FONT_SIZE - 3, color=color, edge="center")
                 for x, height, color in ((x_loss, loss_h, LOSS_BLUE), (x_gain, gain_h, P_WHITE))]
        ghosts = VGroup(*[DashedVMobject(Rectangle(width=width, height=value * unit, color=P_WHITE, stroke_width=1.4, stroke_opacity=0.45).move_to(np.array([x, base_y + value * unit / 2, 0.0])), num_dashes=48)
                          for x, value in ((x_loss, Q_L_JAN), (x_gain, Q_USABLE_JAN))])
        ghost_tag = body_text(tr("January", "Januar"), font_size=LABEL_FONT_SIZE, color=P_WHITE).set_opacity(0.6).move_to(np.array([x_loss, base_y + Q_L_JAN * unit - 0.25, 0.0]))
        cap_loss = math_label(r"Q_{l}", np.array([x_loss, base_y - 0.38, 0.0]), size=BODY_FONT_SIZE, color=LOSS_BLUE)
        cap_gain = math_label(r"\eta\cdot Q_{g}", np.array([x_gain, base_y - 0.38, 0.0]),
                              size=BODY_FONT_SIZE, color=ETA_GREEN)
        cap_loss_k = math_label(r"\eta_{c}\cdot Q_{l}", np.array([x_loss, base_y - 0.38, 0.0]),
                                size=BODY_FONT_SIZE, color=LOSS_BLUE)
        cap_gain_k = math_label(r"Q_{g}", np.array([x_gain, base_y - 0.38, 0.0]),
                                size=BODY_FONT_SIZE, color=SOLAR_YELLOW)
        gap_lab_h = math_label(r"Q_{h}", np.array([mid_x - 0.2, base_y + (Q_L_JAN + Q_USABLE_JAN) / 2 * unit - 0.07, 0.0]),
                               size=BODY_FONT_SIZE, color=DEMAND_RED)
        gap_lab_k = math_label(r"Q_{c}", np.array([mid_x + 0.32, base_y + Q_G_JUL * unit + 0.24, 0.0]),
                               size=BODY_FONT_SIZE, color=DEMAND_RED)

        dawn = ValueTracker(0.0)
        boxes = [(float(p.get_left()[0]), float(p.get_right()[0]), float(p.get_bottom()[1]), float(p.get_top()[1])) for p in people]

        def light():
            m = climate.get_value()
            low, high = "january", "july"
            offsets = [a + (b - a) * m for a, b in zip(_scenery.SEASON_OFFSETS[low], _scenery.SEASON_OFFSETS[high])]
            return daylight(home["hs"], mix(_scenery.SEASON_ELEVATION[low], _scenery.SEASON_ELEVATION[high], climate), offsets, reach=1.5, gap=0.36, boxes=boxes)

        def sky():
            m, on, rays = climate.get_value(), dawn.get_value(), light()
            strength = (0.45 + 0.55 * m) * on
            rays["out"].set_stroke(opacity=0.9 * strength)
            rays["in"].set_stroke(opacity=0.45 * strength)
            return VGroup(sun_glyph(rays["sun_c"]).scale(0.26 + 0.08 * m, about_point=rays["sun_c"]).set_opacity((0.6 + 0.4 * m) * on), rays["group"])

        sun_live = always_redraw(sky)
        sunny = lambda rt: [_sunshine(light()["paths"], rt)]
        card = _card("", P_PRIMARY, [
            (lambda: rf"\Delta\theta = {label_number(mix(D_THETA_JAN, D_THETA_JUL, climate))}\,\mathrm{{K}}", P_BLUE),
            (lambda: rf"I_{{s}} = {label_number(mix(I_S_JAN, I_S_JUL, climate))}\,\mathrm{{kWh/m^{{2}}}}", P_YELLOW),
        ], x=3.5, top=1.85, width=2.9)
        season_chip = body_text(tr("January", "Januar"), font_size=BODY_FONT_SIZE, color=LOSS_BLUE).move_to(card["head_at"])
        season_chip_j = body_text(tr("July", "Juli"), font_size=BODY_FONT_SIZE, color=P_RED).move_to(card["head_at"])
        result_chip = chip(tr("Heating demand", "Heizwärmebedarf"), DEMAND_RED).move_to(np.array([4.95, -0.85, 0.0]))
        result_chip_k = chip(tr("Cooling demand", "Kältebedarf"), DEMAND_RED).move_to(result_chip)
        eta_g = _gauge(r"\eta", ETA_GREEN, np.array([4.75, -0.1, 0.0]), eta_t)
        eta_c_tag = math_label(r"\eta_{c}", size=BODY_FONT_SIZE, color=ETA_GREEN).next_to(eta_g["track"], LEFT, buff=0.14)

        row_w, box_w, it_w = math_panel([
            ("qh", r"Q_{h}", DEMAND_RED), (None, "=", P_WHITE),
            ("senke", r"Q_{l}", LOSS_BLUE), (None, "−", P_WHITE),
            ("eta", r"\eta", ETA_GREEN), (None, r"\cdot", P_WHITE),
            ("quelle", r"Q_{g}", SOLAR_YELLOW), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        row_k, box_k, it_k = math_panel([
            ("qk", r"Q_{c}", DEMAND_RED), (None, "=", P_WHITE),
            ("quelle", r"Q_{g}", SOLAR_YELLOW), (None, "−", P_WHITE),
            ("eta", r"\eta_{c}", ETA_GREEN), (None, r"\cdot", P_WHITE),
            ("senke", r"Q_{l}", LOSS_BLUE), (None, r"\quad Q\;\mathrm{in}\;\mathrm{kWh}", P_PRIMARY),
        ], **PANEL)
        ring_h = highlight_param(it_w, "qh", color=DEMAND_RED)
        ring_k = highlight_param(it_k, "qk", color=DEMAND_RED)

        self.play(Create(home["group"]), run_time=1.2)
        self.add(*[ring for _level, ring in life])
        self.play(FadeIn(people), Create(ground), FadeIn(cap_loss), FadeIn(cap_gain), FadeIn(season_chip), *_levels(life, 1.0), run_time=0.8)
        self.add(loss_col, gain_col, *reads)
        self.play(rise.animate.set_value(1.0), run_time=2.0)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 4.0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "januar"))
        self.add(sun_live)
        self.play(FadeIn(card["frame"]), run_time=1.0)
        self.wait(2.4)
        self.play(FadeIn(card["rows"][0]), run_time=0.8)
        self.wait(1.0)
        self.play(FadeIn(card["rows"][1]), dawn.animate.set_value(1.0), run_time=1.4)
        hold_for(self, self.NARRATION, "januar", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "januar_schalen"))
        self.play(*sunny(0.8), run_time=0.8)
        self.play(Indicate(cap_loss, color=P_WHITE, scale_factor=1.0), *sunny(1.4), run_time=1.4)
        self.play(*sunny(0.6), run_time=0.6)
        self.play(Indicate(cap_gain, color=P_WHITE, scale_factor=1.0), *sunny(1.4), run_time=1.4)
        self.play(*sunny(2.6), run_time=2.6)
        eta_t.set_value(ETA_JAN)
        VGroup(eta_g["fill"], eta_g["read"]).update()
        self.play(FadeIn(eta_g["static"]), FadeIn(eta_g["read"]), *sunny(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "januar_schalen", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "januar_luecke"))
        self.play(*sunny(1.2), run_time=1.2)
        self.add(gap_live)
        self.play(gap_open.animate.set_value(1.0), *sunny(1.6), run_time=1.6)
        self.play(FadeIn(gap_lab_h), FadeIn(result_chip), Create(box_w), FadeIn(row_w), Create(ring_h), run_time=1.4)
        hold_for(self, self.NARRATION, "januar_luecke", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "juli"))
        self.play(FadeOut(VGroup(gap_lab_h, ring_h, box_w, row_w, result_chip, eta_g["static"])), FadeOut(eta_g["read"]), gap_open.animate.set_value(0.0), *_levels(life[1:], 0.0), run_time=1.0)
        eta_t.set_value(1.0)
        VGroup(eta_g["fill"], eta_g["read"]).update()
        self.play(climate.animate.set_value(1.0), FadeIn(ghosts), in_place(stage.transition("demand.recap.seasons.season-chip-to-summer", source=season_chip, target=season_chip_j)),
                  in_place(stage.transition("demand.recap.seasons.shell-gain-to-summer", source=cap_gain, target=cap_gain_k)), run_time=2.8, rate_func=smooth)
        self.play(FadeIn(ghost_tag), run_time=0.5)
        hold_for(self, self.NARRATION, "juli", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "juli_schalen"))
        self.play(FadeIn(VGroup(eta_g["track"], eta_g["fill"], eta_c_tag)), FadeIn(eta_g["read"]), run_time=0.8)
        self.play(season.animate.set_value(1.0), eta_t.animate.set_value(ETA_C),
                  in_place(stage.transition("demand.recap.seasons.shell-loss-to-summer", source=cap_loss, target=cap_loss_k)), run_time=4.2, rate_func=smooth)
        hold_for(self, self.NARRATION, "juli_schalen", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "juli_ueberschuss"))
        self.play(*sunny(4.6), run_time=4.6)
        self.play(FadeIn(gap_lab_k), gap_open.animate.set_value(1.0), run_time=1.6)
        hold_for(self, self.NARRATION, "juli_ueberschuss", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "juli_kuehlen"))
        self.play(*sunny(2.4), run_time=2.4)
        self.play(FadeIn(result_chip_k), run_time=0.8)
        self.play(Create(box_k), FadeIn(row_k), Create(ring_k), run_time=1.2)
        hold_for(self, self.NARRATION, "juli_kuehlen", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "beide"))
        win_chip, sum_chip = (window_card(body_text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE), body_text(text, font_size=LABEL_FONT_SIZE, color=color), color=color, width=3.75, height=1.0)
                              .move_to(np.array([4.85, y, 0.0])) for name, text, color, y in (
                                  (tr("Winter", "Winter"), tr("losses > usable gains", "Verluste > nutzbare Gewinne"), LOSS_BLUE, 1.2),
                                  (tr("Summer", "Sommer"), tr("gains > usable losses", "Gewinne > nutzbare Verluste"), P_RED, -0.1)))
        self.play(FadeOut(VGroup(card["frame"], season_chip_j, result_chip_k, eta_g["track"], eta_g["fill"], eta_c_tag, ring_k)), *[FadeOut(r) for r in card["rows"]],
                  FadeOut(eta_g["read"]), run_time=0.8)
        self.play(FadeIn(win_chip), FadeIn(sum_chip), run_time=1.4)
        hold_for(self, self.NARRATION, "beide", during=sunny)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "groessen"))
        H = _home(np.array([-1.4, -0.15, 0.0]), 1.05)
        envelope = _envelope(H)
        sign_h, sign_k = (window_card(body_text(name, font_size=LABEL_FONT_SIZE, color=P_WHITE), math_label(sym, size=BODY_FONT_SIZE + 2, color=color), color=color, width=3.6, height=1.05)
                          .move_to(np.array([4.2, y, 0.0])) for name, sym, color, y in (
                              (tr("Heating: annual demand", "Heizen: Jahresbedarf"), r"Q_{h}\;\mathrm{in}\;\mathrm{kWh/a}", DEMAND_RED, 0.95),
                              (tr("Cooling: design load", "Kühlen: Auslegungslast"), r"\dot{Q}_{C}\;\mathrm{in}\;\mathrm{kW}", P_CYAN, -0.55)))
        self.remove(gap_live)
        self.play(FadeOut(VGroup(box_k, row_k, win_chip, sum_chip, cap_loss_k, cap_gain_k, gap_lab_k, ground, ghosts, ghost_tag, home["group"], people)),
                  *_levels(life, 0.0), dawn.animate.set_value(0.0), *[FadeOut(m) for m in (loss_col, gain_col, *reads)], run_time=1.0)
        self.remove(sun_live)
        residents = _residents(H)
        life = [_life(H, [warm_top(residents[k]) for k in (0, 1, 3)])]
        self.add(H["air"], life[0][1])
        self.play(Create(H["group"]), Create(envelope), FadeIn(residents), *_levels(life, 1.0), H["air"].animate.set_fill(P_ORANGE, opacity=0.07), run_time=1.4)
        self.play(FadeIn(sign_h), run_time=1.0)
        self.play(FadeIn(sign_k), run_time=1.2)
        self.wait(0.8)
        self.play(Indicate(envelope, color=P_PRIMARY, scale_factor=1.0), run_time=1.6)
        hold_for(self, self.NARRATION, "groessen")

        self.play(FadeOut(VGroup(caption, sign_h, sign_k, envelope, H["group"], residents, H["air"])), *_levels(life, 0.0), run_time=0.6)
        self.wait(0.4)

#endregion
