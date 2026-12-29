

import functools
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
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
staffage_width = _manim_module.staffage_width
P_PRIMARY = _manim_module.P_PRIMARY
window_chip = _manim_module.window_chip
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_RED = _manim_module.P_RED
P_YELLOW = _manim_module.P_YELLOW
P_BLUE = _manim_module.P_BLUE
P_GREEN = _manim_module.P_GREEN
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
PANEL_EDGE = 1.8
math_panel = functools.partial(_manim_module.math_panel, edge_buff=PANEL_EDGE)
math_readout = _manim_module.math_readout
label_number = _manim_module.label_number
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
in_place = _manim_module.in_place
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
load_vo_timing = _manim_module.load_vo_timing
room_section = _manim_module.real_room_section
smooth_path = _manim_module.smooth_path
flow_animation = _manim_module.flow_animation
meter = _manim_module.meter
set_meter = _manim_module.set_meter
staffage = _manim_module.staffage
fitted_staffage = _manim_module.fitted_staffage
furnish = _manim_module.furnish
room_metre = _manim_module.room_metre
window_blind = _manim_module.window_blind
blind_lowering = _manim_module.blind_lowering
dim_arrow = _manim_module.dim_arrow
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
SAFE_LEFT = _manim_module.SAFE_LEFT
SAFE_RIGHT = _manim_module.SAFE_RIGHT

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

# 🏔️ Persistent module title — self.add()'ed on every beat.
TITLE_DE = "Systemauslegung"

# Mid-screen anchor for rooms / ducts (clear of title + formula/caption).
CONTENT_CENTER = UP * 0.1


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


def _squished(kind, mob, run_time: float, **kw):
    """🎯 A reveal of 0.6 s at the start of a longer play, so that the motion around it keeps its rhythm."""
    return kind(mob, rate_func=squish_rate_func(smooth, 0.0, min(1.0, 0.6 / run_time)), **kw)


def _speak_formula(scene, row, box, steps, during=None):
    """🧮 Let a formula arrive with its words: ``steps`` are ``(second, part indices)`` of the running clause, and the empty frame never stands alone."""
    for k, (second, parts) in enumerate(steps):
        _until(scene, second, during)
        now = float(scene.renderer.time) - scene._vo_caption_t0
        left = max(0.6, steps[k + 1][0] - now if k + 1 < len(steps) else 0.9)
        frame = [_squished(Create, box, left)] if k == 0 and box is not None else []
        scene.play(*[_squished(FadeIn, row[i], left) for i in parts], *frame, *(during(left) if during else []), run_time=left)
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


#region Running example
# 🧮 The outdoor airflow q_v,R (minimum air change 0.5 1/h) and the duct velocity v_m belong to the Lüftung video (chapter 2 ``2_ventilation/2_luftmenge``,
# chapter 5 ``2_ventilation/5_mechanische_lueftung``). The solar load is part 4's ``A · F_F · F_C · g_⊥ · I_s,max`` with
# the factors of ``☀️solar-radiation`` Beat 5 on the 30 m² of glazing of the running example house; the room is the
# running example's summer indoor temperature, the supply air leaves the coil at 18 °C.
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
_solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")
Q_V_R_OUTDOOR = _example.V_DOT_M3_S
V_M = 2.5
RHO_AIR, CP_AIR = _example.RHO_AIR_KG_M3, 1.0
THETA_ROOM, THETA_SUPPLY = _example.THETA_I_SUMMER_C, 18.0
D_THETA = THETA_ROOM - THETA_SUPPLY
A_GLAZING = next(area for name, area, _u, _d in _example.ENVELOPE if name == "Fenster")
_SOLAR_LOAD = _solar.solar_cooling_example(A_GLAZING)
F_F, F_C, G_TOT, I_S_MAX = (_SOLAR_LOAD[k] for k in ("glass_share", "shading", "glass_transmittance", "irradiance"))
W_SOLAR = round(_SOLAR_LOAD["load"], -1)
Q_V_R_SOLAR = W_SOLAR / 1000.0 / (RHO_AIR * CP_AIR * D_THETA)
FACTOR = Q_V_R_SOLAR / Q_V_R_OUTDOOR
A_OUTDOOR, A_SOLAR = Q_V_R_OUTDOOR / V_M, Q_V_R_SOLAR / V_M
R_OUTDOOR, R_SOLAR = (float(np.sqrt(a / np.pi)) for a in (A_OUTDOOR, A_SOLAR))

AIR = semio_color("secondary")
#endregion


#region Shared visual motifs

ROOM_METRE = 0.92
ROOM_X_L = -5.85
ROOM_Y_C = 0.2
ROOM_CLEAR_M = (5.0, 2.5)
CHW_SUPPLY_C, CHW_RETURN_C = 6.0, 12.0
INSET_Z = 2.0
INSET_BOX = (0.0, 6.75, 0.86, 2.62)
SIDE_GAP = 0.15
TEMP_ROW_H, CARD_ROW_H, CHIP_W = 0.72, 1.1, 2.35
BLIND_GAP_M, BLIND_LOWERED = 0.04, 0.7
DIFFUSER_M = 3.0
OCCUPANTS_M = {"shelf": 0.05, "worker": 1.3, "guest": 3.4}
DUCT_H = 0.23


def air_room(y_c: float = ROOM_Y_C) -> dict:
    """🏢 Office section at the room metre around the height ``y_c`` — clear 5.0 × 2.5 m, solid left wall, glazed right wall — with ``at(xm, ym)`` mapping metres from the left inner face and the floor to scene points."""
    w, h = ROOM_CLEAR_M[0] * ROOM_METRE, ROOM_CLEAR_M[1] * ROOM_METRE
    room = room_section(np.array([ROOM_X_L + w / 2, y_c, 0.0]), w=w, h=h, window=(0.24, 0.88), window_side="right")
    metre = room_metre(room["h"])

    def at(xm: float, ym: float):
        return np.array([room["x_l"] + xm * metre, room["y_f"] + ym * metre, 0.0])

    return {"room": room, "metre": metre, "at": at, "roof_top": room["y_c"] + room["ceiling_t"]}


def air_ducts(built: dict) -> dict:
    """🌬️ Supply and extract duct of the roof unit in section: the supply leaves the coil to the right, drops through the slab and ends flush on the diffuser; the extract rises outside the solid left wall from a grille under the ceiling into the unit — with the unit's two casts at the room metre and the two air paths."""
    room, metre, at, roof = built["room"], built["metre"], built["at"], built["roof_top"]
    half = DUCT_H / 2
    x_e = room["x_l"] - room["wall"] - 0.18
    unit = furnish("ventilation-mechanical-mvhr", metre, roof, left=x_e + 0.45, rate=0.5)
    coil = furnish("physics-fundamentals-cooling-coil", metre, roof, left=float(unit.get_right()[0]) + 0.01 * metre)
    port_y = roof + 0.3 * float(unit.height)
    x_d = float(at(DIFFUSER_M, 0)[0])
    g_lo, g_hi = float(at(0, 2.05)[1]), float(at(0, 2.3)[1])
    x_ar, x_al = float(coil.get_right()[0]), float(unit.get_left()[0])
    fill = lambda color: interpolate_color(ManimColor(P_DEEP_DARK), ManimColor(color), 0.16)
    supply = Polygon([x_ar, port_y + half, 0], [x_d + half, port_y + half, 0], [x_d + half, room["y_c"], 0],
                     [x_d - half, room["y_c"], 0], [x_d - half, port_y - half, 0], [x_ar, port_y - half, 0],
                     fill_color=fill(P_CYAN), fill_opacity=1, stroke_color=P_CYAN, stroke_width=2)
    y_g = (g_lo + g_hi) / 2
    extract = Polygon([room["x_l"], y_g + half, 0], [x_e + half, y_g + half, 0], [x_e + half, port_y - half, 0], [x_al, port_y - half, 0],
                      [x_al, port_y + half, 0], [x_e - half, port_y + half, 0], [x_e - half, y_g - half, 0], [room["x_l"], y_g - half, 0],
                      fill_color=fill(P_ORANGE), fill_opacity=1, stroke_color=P_ORANGE, stroke_width=2)
    for duct in (supply, extract):
        duct.set_z_index(6)
    diffuser = staffage("cooling-system-sizing-diffuser", unit=metre, anchor=np.array([x_d, room["y_c"], 0.0]))
    diffuser.shift(UP * (room["y_c"] - float(diffuser.get_top()[1])))
    supply_path = smooth_path([np.array(p, dtype=float) for p in ((x_ar, port_y, 0), (x_d - 0.35, port_y, 0), (x_d, port_y - 0.2, 0), (x_d, room["y_c"] - 0.12, 0), (x_d, room["y_c"] - 0.3, 0))])
    extract_path = smooth_path([np.array(p, dtype=float) for p in ((room["x_l"] + 0.02, (g_lo + g_hi) / 2, 0), (x_e, (g_lo + g_hi) / 2, 0), (x_e, port_y, 0), (x_al, port_y, 0))])
    return {"unit": unit, "coil": coil, "supply": supply, "extract": extract, "diffuser": diffuser, "port_y": port_y,
            "supply_path": supply_path, "extract_path": extract_path, "x_d": x_d, "x_e": x_e,
            "box": (x_al, x_ar, roof, roof + float(unit.height))}


def air_jets(built: dict) -> tuple[VGroup, VGroup]:
    """💨 Two supply jets (cool air spreading under the ceiling to the window, dropping between worker and guest) and one extract stream (warm air leaving along the ceiling to the grille), as smooth paths inside the room."""
    at = built["at"]
    supply = [[(3.0, 2.38), (3.6, 2.3), (4.3, 1.9), (4.45, 0.9), (4.1, 0.35)], [(3.0, 2.38), (2.95, 1.6), (3.0, 0.9), (2.95, 0.3)]]
    extract = [[(3.6, 1.85), (2.6, 2.25), (1.4, 2.3), (0.3, 2.2), (0.03, 2.18)]]
    make = lambda sets: VGroup(*[smooth_path([at(*p) for p in pts]) for pts in sets])
    return make(supply), make(extract)


def sun_blind(room: dict, metre: float) -> dict:
    """🪟 Raffstore of the glazed right wall from the shared ``window_blind``, pulled to ``BLIND_GAP_M`` of the outer wall face and lowered only ``BLIND_LOWERED`` of the opening — head box on the lintel, never longer than window plus head box. https://www.detail.de/de_en/sonnenschutz"""
    blind = window_blind(room["windows"][0], metre)
    blind["group"].shift(RIGHT * (room["x_r"] + room["wall"] + BLIND_GAP_M * metre - float(blind["head"].get_left()[0])))
    return blind_lowering(blind, BLIND_LOWERED)


def furnish_air_room(built: dict) -> dict:
    """🪑 Worker, standing guest, bookshelf and lowered blind of the office section with the two warm heads their heat rises from."""
    room, metre, at = built["room"], built["metre"], built["at"]
    y_f = room["y_f"]
    worker = furnish("cooling-internal-gains-seated-worker", metre, y_f, left=float(at(OCCUPANTS_M["worker"], 0)[0]), rate=0.5)
    guest = furnish("cooling-internal-gains-standing", metre, y_f, left=float(at(OCCUPANTS_M["guest"], 0)[0]), rate=0.5)
    shelf = furnish("ventilation-furnishing-bookshelf", metre, y_f, left=float(at(OCCUPANTS_M["shelf"], 0)[0]))
    return {"group": VGroup(worker, guest, shelf, sun_blind(room, metre)["group"]), "heads": [at(1.95, 1.2), at(3.58, 1.75)]}


def volume_flow_panel():
    """🧾 Bottom formula panel of the volume-flow beat: ``Q̇ = ρ · c_p · Δθ · q_v,R`` with its addressable factors."""
    return math_panel([
        ("qv", r"\dot{Q}_{\mathrm{V,sens}}", P_CYAN), (None, "=", P_WHITE),
        ("rho", r"\rho_{\mathrm{a}}", P_GREEN), (None, r"\cdot", P_WHITE),
        ("cp", r"c_{p,\mathrm{a}}", P_GREEN), (None, r"\cdot", P_WHITE),
        ("dth", r"\Delta\theta", P_BLUE), (None, r"\cdot", P_WHITE),
        ("qvr", r"q_{v,\mathrm{R}}", P_YELLOW),
        (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{kW}", P_PRIMARY),
    ])


def ahu_inset(built: dict, ducts: dict) -> dict:
    """🔍 Zoom card of the roof unit at ``INSET_Z`` times the room metre with its own scale bar: outdoor air through unit and cooling coil to the 18 °C supply, chilled water at 6 and 12 °C — what the true-metre unit is too small to show."""
    x0, x1, y0, y1 = INSET_BOX
    metre = built["metre"] * INSET_Z
    card = Rectangle(width=x1 - x0, height=y1 - y0, stroke_width=_theme_module.CHROME_BORDER, color=P_PRIMARY).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0])
    floor_y = y0 + 0.26
    unit = furnish("ventilation-mechanical-mvhr", metre, floor_y, left=x0 + 1.05, rate=0.5)
    coil = furnish("physics-fundamentals-cooling-coil", metre, floor_y, left=float(unit.get_right()[0]) + 0.01 * metre)
    mid = floor_y + 0.45 * float(unit.height)
    column = x0 + 3.05
    title = Text(tr("Ventilation unit with cooling coil", "Lüftungsgerät mit Kühlregister"), font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY)
    title.move_to([column + title.width / 2, y1 - 0.24, 0])
    scale_len, scale_y = 0.5 * metre, y0 + 0.2
    scale = VGroup(Line([column, scale_y, 0], [column + scale_len, scale_y, 0], color=P_WHITE, stroke_width=2),
                   Line([column, scale_y - 0.05, 0], [column, scale_y + 0.05, 0], color=P_WHITE, stroke_width=2),
                   Line([column + scale_len, scale_y - 0.05, 0], [column + scale_len, scale_y + 0.05, 0], color=P_WHITE, stroke_width=2))
    scale_tag = Text(f"0{tr('.', ',')}5 m", font_size=LABEL_FONT_SIZE - 3, color=P_WHITE).next_to(scale, RIGHT, buff=0.12)
    zoom_tag = Text(f"× {INSET_Z}".replace(".", tr(".", ",")), font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY).next_to(scale_tag, RIGHT, buff=0.3)
    path = [smooth_path([np.array([x0 + 0.1, mid + dy, 0.0]), np.array([float(unit.get_left()[0]), mid + dy, 0.0]),
                         np.array([float(coil.get_right()[0]) + 0.1, mid + dy, 0.0]), np.array([float(coil.get_right()[0]) + 0.55, mid + dy, 0.0])])
            for dy in (-0.14, 0.14)]
    out_arrow = np.array([float(coil.get_right()[0]) + 0.55, mid, 0.0])
    return {"card": card, "unit": unit, "coil": coil, "title": title, "scale": VGroup(scale, scale_tag, zoom_tag), "paths": VGroup(*path),
            "mid": mid, "right": float(coil.get_right()[0]), "out": out_arrow, "metre": metre}


def ahu_labels(inset: dict) -> dict:
    """🏷️ Texts of the zoom card on the right of the unit — supply air and chilled water beside their arrow and leader, outdoor air on the left — padded to the card edges."""
    x0, _x1, y0, _y1 = INSET_BOX
    out, mid = inset["out"], inset["mid"]
    label_x, y_chw = float(out[0]) + 0.15, y0 + 0.55
    zuluft = VGroup(Text(tr("supply air", "Zuluft"), font_size=LABEL_FONT_SIZE - 2, color=P_CYAN),
                    math_label(rf"{label_number(THETA_SUPPLY)}\,\mathrm{{°C}}", size=BODY_FONT_SIZE, color=P_CYAN)).arrange(RIGHT, buff=0.14)
    zuluft.move_to(np.array([label_x + zuluft.width / 2, mid + 0.12, 0.0]))
    chw = VGroup(Text(tr("chilled water", "Kaltwasser"), font_size=LABEL_FONT_SIZE - 2, color=P_BLUE),
                 math_label(rf"{label_number(CHW_SUPPLY_C)}\,\mathrm{{°C}}\to{label_number(CHW_RETURN_C)}\,\mathrm{{°C}}", size=BODY_FONT_SIZE, color=P_BLUE)).arrange(RIGHT, buff=0.14)
    chw.move_to(np.array([label_x + chw.width / 2, y_chw, 0.0]))
    leader = Line(np.array([inset["right"], y_chw, 0.0]), np.array([label_x - 0.05, y_chw, 0.0]), color=P_BLUE, stroke_width=1.3, stroke_opacity=0.7)
    outdoor = Text(tr("outdoor\nair", "Außen-\nluft"), font_size=LABEL_FONT_SIZE - 3, color=P_ORANGE, line_spacing=0.8)
    outdoor.move_to(np.array([x0 + 0.1 + outdoor.width / 2, mid + 0.5, 0.0]))
    air = Arrow(out - RIGHT * 0.55, out, buff=0, stroke_width=4, color=P_CYAN, max_tip_length_to_length_ratio=0.2)
    return {"zuluft": zuluft, "chw": chw, "leader": leader, "outdoor": outdoor, "air": air}


def side_panels(q_tr, delta_tr, card_lift: float = 0.0) -> dict:
    """🧭 Right-hand explanation grid under the zoom card, edge to edge on ``INSET_BOX`` with ``SIDE_GAP`` between its rows: temperature chips with the lift over their arrow, the two air-property cards, and — in the same slot once the properties are explained — the volume-flow card; ``card_lift`` raises the card row. ``texts`` lists each card frame with the texts it must keep padded inside."""
    x0, x1, y0, _y1 = INSET_BOX
    temp_y = y0 - SIDE_GAP - TEMP_ROW_H / 2
    card_top = y0 - 2 * SIDE_GAP - TEMP_ROW_H + card_lift
    card_y = card_top - CARD_ROW_H / 2

    def chip(sym_en, sym_de, value, color, left):
        frame = Rectangle(width=CHIP_W, height=TEMP_ROW_H, color=color, stroke_width=_theme_module.CHROME_BORDER)
        body = VGroup(math_label(tr(sym_en, sym_de), size=BODY_FONT_SIZE + 2, color=color), math_label(value, size=BODY_FONT_SIZE + 2, color=color)).arrange(RIGHT, buff=0.16)
        return VGroup(frame, body).move_to(np.array([(x0 + CHIP_W / 2) if left else (x1 - CHIP_W / 2), temp_y, 0.0]))

    t_supply = chip(r"\theta_{\mathrm{sup}}", r"\theta_{\mathrm{Zu}}", rf"{label_number(THETA_SUPPLY)}\,\mathrm{{°C}}", P_CYAN, True)
    t_room = chip(r"\theta_{\mathrm{i}}", r"\theta_{\mathrm{i}}", rf"{label_number(THETA_ROOM)}\,\mathrm{{°C}}", P_ORANGE, False)
    temp_arrow = Arrow(np.array([x0 + CHIP_W + 0.15, temp_y - 0.1, 0.0]), np.array([x1 - CHIP_W - 0.15, temp_y - 0.1, 0.0]), buff=0, stroke_width=4, max_tip_length_to_length_ratio=0.12, color=P_BLUE)
    delta_read = math_readout(lambda: rf"\Delta\theta = {label_number(delta_tr.get_value())}\,\mathrm{{K}}", np.array([(x0 + x1) / 2, temp_y + 0.12, 0.0]), size=BODY_FONT_SIZE, color=P_BLUE, edge="center")

    def card(title, body, center_x, width):
        frame = Rectangle(width=width, height=CARD_ROW_H, color=P_PRIMARY, stroke_width=_theme_module.CHROME_BORDER).move_to(np.array([center_x, card_y, 0.0]))
        content = VGroup(Text(title, font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY), body).arrange(DOWN, buff=0.1).move_to(frame.get_center())
        return VGroup(frame, content)

    half = (x1 - x0 - SIDE_GAP) / 2
    rho = card(tr("Air density at 20 °C", "Luftdichte bei 20 °C"),
               math_label(tr(r"\rho_{\mathrm{a}} \approx 1.2\,\frac{\mathrm{kg}}{\mathrm{m^{3}}}", r"\rho_{\mathrm{a}} \approx 1{,}2\,\frac{\mathrm{kg}}{\mathrm{m^{3}}}"), size=LABEL_FONT_SIZE + 1, color=P_GREEN), x0 + half / 2, half)
    cp = card(tr("Specific heat capacity", "spez. Wärmekapazität"),
              math_label(tr(r"c_{p,\mathrm{a}} = 1.0\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}}", r"c_{p,\mathrm{a}} = 1{,}0\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}}"), size=LABEL_FONT_SIZE + 1, color=P_GREEN), x1 - half / 2, half)
    q_frame = Rectangle(width=x1 - x0, height=CARD_ROW_H, color=P_PRIMARY, stroke_width=_theme_module.CHROME_BORDER).move_to(np.array([(x0 + x1) / 2, card_y, 0.0]))
    q_title = Text(tr("Volume flow", "Volumenstrom"), font_size=LABEL_FONT_SIZE - 2, color=P_PRIMARY).move_to(np.array([(x0 + x1) / 2, card_top - 0.16 - 0.1, 0.0]))
    row_y = card_top - CARD_ROW_H + 0.16 + 0.2
    q_live = math_readout(lambda: rf"q_{{v,\mathrm{{R}}}} = {label_number(q_tr.get_value(), 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}", np.array([x0 + 0.27 * (x1 - x0), row_y, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW, edge="center")
    q_cool = math_readout(lambda: rf"\dot{{Q}}_{{\mathrm{{V,sens}}}} = {label_number(RHO_AIR * CP_AIR * D_THETA * q_tr.get_value(), 2)}\,\mathrm{{kW}}", np.array([x0 + 0.73 * (x1 - x0), row_y, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="center")
    return {"t_supply": t_supply, "t_room": t_room, "temp_arrow": temp_arrow, "delta_read": delta_read, "rho": rho, "cp": cp,
            "q_card": VGroup(q_frame, q_title), "q_live": q_live, "q_cool": q_cool,
            "texts": [(t_supply[0], [t_supply[1]]), (t_room[0], [t_room[1]]), (rho[0], [rho[1]]), (cp[0], [cp[1]]), (q_frame, [q_title, q_live, q_cool])]}


BALANCE_HALF, BALANCE_MAX_TILT, BALANCE_DROP = 3.6, 0.2, 1.0
BALANCE_PIVOT, BALANCE_FOOT_Y, PAN_W, PAN_H = np.array([0.0, 2.2, 0.0]), -0.95, 2.9, 1.15
FORMULA_ROOM_LIFT = 0.45
DUCT_PITCH, DUCT_UNITS_PER_M = 0.12, 6.3


def balance_tilt(flow: float, target: float, max_tilt: float = BALANCE_MAX_TILT) -> float:
    """⚖️ Beam angle in radians (positive = the load side is down): the unmet share of the load, ``1 - flow / target``, times ``max_tilt`` — zero exactly when the cooling power equals the load."""
    return float(max_tilt * (1.0 - np.clip(flow / target, 0.0, 1.0)))


def balance_ends(pivot, angle: float, half: float = BALANCE_HALF) -> tuple[np.ndarray, np.ndarray]:
    """📐 Left and right end of a balance beam of half length ``half`` about ``pivot``, turned by ``angle`` so that the right end sinks for positive angles."""
    arm = half * np.array([np.cos(angle), -np.sin(angle), 0.0])
    pivot = np.array(pivot, dtype=float)
    return pivot - arm, pivot + arm


def balance_stand() -> VGroup:
    """🗼 Stand of the balance: the fulcrum's tip under the beam on a post down to a foot plate."""
    fulcrum = Triangle(stroke_width=0, fill_color=P_PRIMARY, fill_opacity=1).scale(0.2)
    fulcrum.shift(BALANCE_PIVOT + DOWN * 0.03 - fulcrum.get_top())
    foot = np.array([BALANCE_PIVOT[0], BALANCE_FOOT_Y, 0.0])
    return VGroup(Line(fulcrum.get_bottom(), foot, color=P_PRIMARY, stroke_width=7), Line(foot + LEFT * 0.8, foot + RIGHT * 0.8, color=P_PRIMARY, stroke_width=7), fulcrum)


def fraction_rings(fraction, keys: dict) -> dict:
    """🎯 Ring per term of a typeset fraction: padded around the term, but never over the fraction line."""
    bar = float(fraction[1].get_center()[1])
    rings = {}
    for key, (term, color) in keys.items():
        x0, x1, y0, y1 = float(term.get_left()[0]) - 0.07, float(term.get_right()[0]) + 0.07, float(term.get_bottom()[1]) - 0.07, float(term.get_top()[1]) + 0.07
        y0, y1 = (max(y0, bar + 0.035), y1) if y0 + y1 > 2 * bar else (y0, min(y1, bar - 0.035))
        ring = Rectangle(width=x1 - x0, height=y1 - y0, color=color, stroke_width=2.5).move_to(np.array([(x0 + x1) / 2, (y0 + y1) / 2, 0.0]))
        ring._layout_zone = "formula"
        rings[key] = ring
    return rings


def duct_grid(radius: float, pitch: float = DUCT_PITCH) -> np.ndarray:
    """⊙ Centres of a hexagonal grid inside a duct cross-section of ``radius`` — one dot per equal share of the area, so the dot count follows the area at one air velocity."""
    rows = int(radius / (pitch * np.sqrt(3) / 2)) + 1
    points = [(x, y) for j in range(-rows, rows + 1) for y in [j * pitch * np.sqrt(3) / 2]
              for x in [(i + 0.5 * (j % 2)) * pitch for i in range(-int(radius / pitch) - 1, int(radius / pitch) + 2)]
              if np.hypot(x, y) <= radius - 0.1 * pitch]
    return np.array(points)


def _back_chip(prefix: str, src: str | None = None, color: str = AIR):
    """🔗 Back-link chip — names the chapter or part and the quantity a value is taken from (Lüftung blue by default)."""
    parts = [body_text(prefix, font_size=LABEL_FONT_SIZE + 1, color=color)]
    if src:
        parts.append(math_label(src, size=LABEL_FONT_SIZE + 1, color=color))
    content = VGroup(*parts).arrange(RIGHT, buff=_theme_module.UI_SPACING)
    return window_chip(content, color=color)


def _name(src: str, word: str, color: str):
    """🏷️ Typeset symbol with a small German word beside it — the name above a factor meter."""
    return VGroup(math_label(src, size=BODY_FONT_SIZE, color=color),
                  body_text(word, font_size=LABEL_FONT_SIZE, color=P_WHITE)).arrange(RIGHT, buff=0.18, aligned_edge=DOWN)


def _row(name, x0: float, y: float, length: float, color: str, frac):
    """📏 Horizontal 0→1 meter at ``(x0, y)`` with its name above; ``frac()`` drives the fill every frame."""
    g = meter("·", length=length, thickness=0.26, color=color, vertical=False)
    g["track"].move_to(np.array([x0 + length / 2, y, 0.0]))
    set_meter(g, 0.0)
    g["fill"].add_updater(lambda m: set_meter(g, frac()))
    name.move_to(np.array([x0, y + 0.13 + 0.17 + name.height / 2, 0.0]))
    name.shift(RIGHT * (x0 - name.get_left()[0]))
    return {"track": g["track"], "fill": g["fill"], "name": name, "x_end": x0 + length, "y": y,
            "group": VGroup(g["track"], g["fill"], name)}


def _ramp(tracker, to: float, *, rate_func=smooth):
    """⏩ Move a tracker to ``to`` — one animation, so it can run beside other animations."""
    start = tracker.get_value()
    return UpdateFromAlphaFunc(tracker, lambda m, a: m.set_value(start + (to - start) * a), rate_func=rate_func)


def _hide(scene, *mobs, run_time: float = 0.6):
    """🫥 Fade out what has been explained; live readouts stop first."""
    for mob in mobs:
        for part in mob.get_family():
            part.clear_updaters()
    scene.play(*[FadeOut(m) for m in mobs], run_time=run_time)

#endregion


#region Beat2 – Thermodynamic Volume-Flow Equation
class Beat2_VolumeFlowEquation(Scene):
    NARRATION = [
        ("intro",
         "For this we use the supply and extract system from chapter 5 on ventilation: its cooled supply air carries the load away.",
         "Dafür nutzen wir die Anlage für Zuluft und Abluft aus Kapitel 5 der Lüftung: Ihre gekühlte Zuluft führt die Last ab."),
        ("formula",
         r"How much sensible heat it removes is given by the heat flow $\dot{Q}_{\mathrm{V,sens}}$: density times heat capacity times temperature lift times airflow.",
         r"Wie viel sensible Wärme sie abführt, sagt der Wärmestrom $\dot{Q}_{\mathrm{V,sens}}$: Dichte mal Wärmekapazität mal Temperaturhub mal Luftstrom."),
        ("air",
         r"We know the density $\rho_{\mathrm{a}}$ and the heat capacity $c_{p,\mathrm{a}}$ of air from the ventilation video. The density holds for air at $20\,\mathrm{°C}$.",
         r"Die Dichte $\rho_{\mathrm{a}}$ und die Wärmekapazität $c_{p,\mathrm{a}}$ der Luft kennen wir aus dem Lüftungsvideo. Die Dichte gilt für Luft bei $20\,\mathrm{°C}$."),
        ("dth",
         r"$\Delta\theta$ is the temperature lift between room air and cooled supply air. From $26\,\mathrm{°C}$ to $18\,\mathrm{°C}$ this is $8\,\mathrm{K}$.",
         r"$\Delta\theta$ ist der Temperaturhub zwischen Raumluft und gekühlter Zuluft. Von $26\,\mathrm{°C}$ auf $18\,\mathrm{°C}$ sind das $8\,\mathrm{K}$."),
        ("qvr",
         r"That leaves $q_{v,\mathrm{R}}$, our design variable. It says how much air we have to move, in cubic metres per second.",
         r"Bleibt $q_{v,\mathrm{R}}$, unsere Entwurfsgröße. Sie sagt, wie viel Luft wir bewegen müssen, in Kubikmetern pro Sekunde."),
    ]
    TOPIC_ENDS = ("formula", "qvr")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Convective cooling power of the supply air", "Konvektive Kühlleistung der Zuluft"))
        din = _din_ref(_references.cite(("vdi-2078", "zuluft")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        built = air_room()
        room = built["room"]
        ducts = air_ducts(built)
        inset = ahu_inset(built, ducts)
        supply_jets, extract_jets = air_jets(built)
        furnished = furnish_air_room(built)
        furnishings, heads = furnished["group"], furnished["heads"]

        q_tr = ValueTracker(0.10)
        delta_tr = ValueTracker(0.0)
        ducts["unit"].add_updater(lambda m: setattr(m, "rate", 0.2 + 6.0 * q_tr.get_value()))
        inset["unit"].add_updater(lambda m: setattr(m, "rate", 0.2 + 6.0 * q_tr.get_value()))

        side = side_panels(q_tr, delta_tr)
        labels = ahu_labels(inset)
        t_supply, t_room, temp_arrow, delta_read = side["t_supply"], side["t_room"], side["temp_arrow"], side["delta_read"]
        rho_card, cp_card, q_card, q_live, q_cool = side["rho"], side["cp"], side["q_card"], side["q_live"], side["q_cool"]
        air_label = Text(tr("Supply air", "Zuluft"), font_size=LABEL_FONT_SIZE - 2, color=P_CYAN).move_to(np.array([ducts["x_d"] + 0.65, ducts["port_y"] + 0.34, 0.0]))
        exhaust_label = Text(tr("Extract air", "Abluft"), font_size=LABEL_FONT_SIZE - 2, color=P_ORANGE)
        exhaust_label.move_to(np.array([ducts["box"][0] - 0.05 + exhaust_label.width / 2 - 0.25, ducts["box"][3] + 0.42, 0.0]))
        exhaust_leader = Line(exhaust_label.get_bottom() + DOWN * 0.03, np.array([ducts["x_e"], ducts["port_y"] + DUCT_H / 2, 0.0]), color=P_ORANGE, stroke_width=1.2, stroke_opacity=0.7)
        zoom_box = SurroundingRectangle(VGroup(ducts["unit"], ducts["coil"]), color=P_PRIMARY, corner_radius=0, buff=0.04, stroke_width=1.6)
        zoom_line = DashedLine(zoom_box.get_corner(UR), np.array([INSET_BOX[0], INSET_BOX[3], 0.0]), color=P_PRIMARY, stroke_width=1.4, dash_length=0.1, stroke_opacity=0.6)
        inset_air, zuluft_read, chw_read, chw_leader, out_air = labels["air"], labels["zuluft"], labels["chw"], labels["leader"], labels["outdoor"]

        system_chip = _back_chip(tr("← Ventilation · Chapter 5: Supply/extract system", "← Lüftung · Kapitel 5: Zu-/Abluftsystem")).move_to(np.array([3.375, 3.0, 0.0]))

        eq, eq_box, items = volume_flow_panel()

        def air(rt):
            return [flow_animation([(VGroup(ducts["supply_path"]), P_CYAN, P_BLUE), (supply_jets, P_CYAN, P_ORANGE), (VGroup(ducts["extract_path"]), P_ORANGE, P_RED),
                                    (extract_jets, P_ORANGE, P_RED), (inset["paths"], P_ORANGE, P_CYAN)], waves=3, radius=0.05, cycles=max(1.0, rt / 2.6)),
                    ripples(heads, r_max=0.5, color=P_ORANGE, cycles=max(1.0, rt / 1.5))]

        self.play(Create(room["group"]), FadeIn(furnishings), run_time=1.5)
        self.play(FadeIn(ducts["unit"]), FadeIn(ducts["coil"]), FadeIn(ducts["diffuser"]), Create(ducts["supply"]), Create(ducts["extract"]),
                  FadeIn(air_label), FadeIn(exhaust_label), Create(exhaust_leader), run_time=1.2)
        self.play(Create(zoom_box), Create(zoom_line), FadeIn(inset["card"]), FadeIn(inset["unit"]), FadeIn(inset["coil"]), FadeIn(inset["title"]), FadeIn(inset["scale"]),
                  FadeIn(out_air), FadeIn(system_chip), run_time=1.2)
        self.add(delta_read)
        self.play(FadeIn(inset_air), FadeIn(zuluft_read), FadeIn(chw_read), Create(chw_leader), FadeIn(t_supply), FadeIn(t_room), FadeIn(temp_arrow),
                  delta_tr.animate.set_value(D_THETA), *air(1.6), run_time=1.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.5 + 1.2 + 1.2 + 1.6, during=air)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        _speak_formula(self, eq, eq_box, ((3.3, (0, 1)), (4.7, (2,)), (5.4, (3, 4)), (6.4, (5, 6)), (7.3, (7, 8, 9))), air)
        hold_for(self, self.NARRATION, "formula", during=air)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "air"))
        rings = [highlight_param(items, k, color=P_GREEN) for k in ("rho", "cp")]
        self.play(*[Create(r) for r in rings], FadeIn(rho_card), FadeIn(cp_card), *air(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "air", during=air)
        self.play(*[FadeOut(r) for r in rings], *air(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dth"))
        ring = highlight_param(items, "dth", color=P_BLUE)
        self.play(Create(ring), Indicate(temp_arrow, color=P_WHITE, scale_factor=1.0), Indicate(delta_read, color=P_WHITE, scale_factor=1.0), *air(0.7), run_time=0.7)
        hold_for(self, self.NARRATION, "dth", during=air)
        self.play(FadeOut(ring), *air(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "qvr"))
        ring = highlight_param(items, "qvr", color=P_YELLOW)
        self.play(Create(ring), FadeOut(rho_card), FadeOut(cp_card), *air(0.35), run_time=0.35)
        self.add(q_live, q_cool)
        self.play(FadeIn(q_card), *air(0.35), run_time=0.35)

        def sweep(rt):
            return [*air(rt), Succession(q_tr.animate(run_time=rt * 0.4, rate_func=smooth).set_value(0.18), q_tr.animate(run_time=rt * 0.3, rate_func=smooth).set_value(0.06),
                                         q_tr.animate(run_time=rt * 0.3, rate_func=smooth).set_value(0.10))]

        hold_for(self, self.NARRATION, "qvr", during=sweep)
        self.play(FadeOut(ring), *air(0.25), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.4)
        self.wait(0.5)
#endregion


#region Beat3 – Isolate Required Airflow q_v,R
class Beat3_IsolateAirflow(Scene):
    NARRATION = [
        ("intro",
         r"We find this amount of air through a balance: the cooling power of the supply air must match the solar cooling load $\dot{Q}_{\mathrm{S}}$ through the glazing.",
         r"Diese Luftmenge finden wir über ein Gleichgewicht: Die Kühlleistung der Zuluft muss der solaren Kühllast $\dot{Q}_{\mathrm{S}}$ durch die Verglasung entsprechen."),
        ("substitute",
         r"Since $\dot{Q}_{\mathrm{V,sens}}$ equals $\dot{Q}_{\mathrm{S}}$, we solve for $q_{v,\mathrm{R}}$: load divided by density, heat capacity and temperature lift.",
         r"Weil also $\dot{Q}_{\mathrm{V,sens}}$ gleich $\dot{Q}_{\mathrm{S}}$ ist, stellen wir nach $q_{v,\mathrm{R}}$ um: Last geteilt durch Dichte, Wärmekapazität und Temperaturhub."),
        ("qvr",
         r"On the left there is now the wanted quantity $q_{v,\mathrm{R}}$ in cubic metres per second, the same as on the right in the first formula.",
         r"Links steht jetzt die gesuchte Größe $q_{v,\mathrm{R}}$ in Kubikmetern pro Sekunde, dieselbe wie rechts in der ersten Formel."),
        ("qstr",
         r"In the numerator $\dot{Q}_{\mathrm{S}}$ replaces $\dot{Q}_{\mathrm{V,sens}}$, because in the balance both are equal.",
         r"Im Zähler ersetzt $\dot{Q}_{\mathrm{S}}$ das $\dot{Q}_{\mathrm{V,sens}}$, denn in der Bilanz sind beide gleich."),
        ("rho",
         r"In the denominator the air properties from the first formula remain, $\rho_{\mathrm{a}}$ and $c_{p,\mathrm{a}}$.",
         r"Im Nenner bleiben die Kennwerte der Luft aus der ersten Formel, $\rho_{\mathrm{a}}$ und $c_{p,\mathrm{a}}$."),
        ("dth",
         r"And the same temperature lift $\Delta\theta$ of $8\,\mathrm{K}$ completes the denominator.",
         r"Und derselbe Temperaturhub $\Delta\theta$ von $8\,\mathrm{K}$ schließt den Nenner ab."),
        ("result",
         "This volume flow is the design value of the supply air for the sensible load. The latent part needs dehumidification in addition.",
         "Dieser Volumenstrom ist der Auslegungswert der Zuluft für die sensible Last. Der latente Anteil braucht zusätzlich eine Entfeuchtung."),
        ("load",
         r"Now we insert the load from part 4 for all windows of the house: after glass share, shading and glazing, about $1510\,\mathrm{W}$ remain from $30\,\mathrm{m^2}$.",
         r"Nun setzen wir die Last aus Teil 4 ein, für alle Fenster des Hauses: Nach Glasanteil, Sonnenschutz und Verglasung liefern $30\,\mathrm{m^2}$ noch rund $1510\,\mathrm{W}$."),
        ("compare",
         r"This takes $0.157\,\mathrm{m^3/s}$, a good two and a half times the outdoor airflow of $0.061\,\mathrm{m^3/s}$ from the ventilation video.",
         r"Dafür sind $0{,}157\,\mathrm{m^3/s}$ nötig, gut zweieinhalbmal so viel wie der Außenluftstrom von $0{,}061\,\mathrm{m^3/s}$ aus dem Lüftungsvideo."),
        ("duct",
         r"As in chapter 5 the duct follows from airflow divided by velocity. It only gets larger: $0.0629\,\mathrm{m^2}$ instead of $0.0244\,\mathrm{m^2}$.",
         r"Der Kanal folgt wie in Kapitel 5 aus Luftstrom durch Geschwindigkeit. Er wird nur größer: $0{,}0629\,\mathrm{m^2}$ statt $0{,}0244\,\mathrm{m^2}$."),
    ]
    TOPIC_ENDS = ("dth", "result", "duct")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Balance: cooling power = cooling load", "Gleichgewicht: Kühlleistung = Kühllast"))
        din = _din_ref(_references.cite(("vdi-2078", "zuluft")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        q_tr = ValueTracker(0.0)
        beam = Line(LEFT * BALANCE_HALF, RIGHT * BALANCE_HALF, color=P_WHITE, stroke_width=4)
        stand = balance_stand()
        left_pan = Rectangle(width=PAN_W, height=PAN_H, color=P_CYAN, stroke_width=2.5, fill_color=P_CYAN, fill_opacity=0.12)
        right_pan = Rectangle(width=PAN_W, height=PAN_H, color=P_YELLOW, stroke_width=2.5, fill_color=P_YELLOW, fill_opacity=0.12)
        left_txt = VGroup(
            math_label(r"\dot{Q}_{\mathrm{V,sens}}", size=FORMULA_FONT_SIZE, color=P_CYAN),
            Text(tr("Cooling power", "Kühlleistung"), font_size=BODY_FONT_SIZE, color=P_CYAN),
        ).arrange(DOWN, buff=0.08)
        right_txt = VGroup(
            math_label(r"\dot{Q}_{\mathrm{S}}", size=FORMULA_FONT_SIZE, color=P_YELLOW),
            Text(tr("Cooling load", "Kühllast"), font_size=BODY_FONT_SIZE, color=P_YELLOW),
        ).arrange(DOWN, buff=0.08)
        fan = fitted_staffage("ventilation-mechanical-duct-fan", width=0.8, height=0.8, rate=0.5, loop=True)
        weight_sun = _solar._sun(ORIGIN).scale(0.55)
        strings = VGroup(*[Line(ORIGIN, ORIGIN, color=P_WHITE, stroke_width=1.6, stroke_opacity=0.7) for _ in range(4)])
        eq_mark = Text("=", font_size=FORMULA_FONT_SIZE, color=P_WHITE).move_to(BALANCE_PIVOT + UP * 0.45)
        eq_mark.set_opacity(0)

        def arrange(_mob=None):
            tilt = balance_tilt(q_tr.get_value(), Q_V_R_SOLAR)
            left_end, right_end = balance_ends(BALANCE_PIVOT, tilt)
            beam.put_start_and_end_on(left_end, right_end)
            for pan, txt, end, weight, k in ((left_pan, left_txt, left_end, fan, 0), (right_pan, right_txt, right_end, weight_sun, 1)):
                pan.move_to(end + DOWN * (BALANCE_DROP + PAN_H / 2))
                txt.move_to(pan)
                weight.move_to(pan.get_top() + UP * (0.05 + weight.height / 2))
                for j, side in enumerate((-1, 1)):
                    strings[2 * k + j].put_start_and_end_on(end, pan.get_top() + RIGHT * side * (PAN_W / 2 - 0.15))
            fan.rate = 0.3 + 6.0 * q_tr.get_value()

        controller = VMobject()
        controller.add_updater(arrange)
        arrange()
        balance = VGroup(stand, beam, strings, left_pan, right_pan, left_txt, right_txt, fan, weight_sun, eq_mark)

        start_eq, start_box, start_items = math_panel([
            ("qv", r"\dot{Q}_{\mathrm{V,sens}}", P_CYAN), (None, "=", P_WHITE),
            ("rho", r"\rho_{\mathrm{a}}", P_GREEN), (None, r"\cdot", P_WHITE),
            ("cp", r"c_{p,\mathrm{a}}", P_GREEN), (None, r"\cdot", P_WHITE),
            ("dth", r"\Delta\theta", P_BLUE), (None, r"\cdot", P_WHITE),
            ("qvr", r"q_{v,\mathrm{R}}", P_YELLOW),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{kW}", P_PRIMARY),
        ], color=P_CYAN)
        start_panel = VGroup(start_box, start_eq)

        final_parts = [
            ("qvr", r"q_{v,\mathrm{R}}", P_CYAN), (None, "=", P_WHITE),
            ("frac",
             rf"\frac{{\textcolor{{{P_YELLOW}}}{{\dot{{Q}}_{{\mathrm{{S}}}}}}}}"
             rf"{{\textcolor{{{P_GREEN}}}{{\rho_{{\mathrm{{a}}}} \cdot c_{{p,\mathrm{{a}}}}}} \cdot \textcolor{{{P_BLUE}}}{{\Delta\theta}}}}",
             P_WHITE),
            (None, r"\quad q_{v,\mathrm{R}}\;\text{in}\;\frac{\mathrm{m^{3}}}{\mathrm{s}}", P_PRIMARY),
        ]

        self.add(controller)
        self.play(FadeIn(balance), run_time=1.4)
        self.play(_ramp(q_tr, Q_V_R_SOLAR), run_time=2.4)
        self.play(eq_mark.animate.set_opacity(1), *[pan.animate(rate_func=there_and_back).set_stroke(width=6) for pan in (left_pan, right_pan)], run_time=0.8)
        self.play(FadeIn(start_eq), Create(start_box), run_time=1.2)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 1.4 + 2.4 + 0.8 + 1.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "substitute"))
        controller.clear_updaters()
        self.play(FadeOut(balance), run_time=0.8)
        built = air_room(ROOM_Y_C + FORMULA_ROOM_LIFT)
        ducts, furnished = air_ducts(built), furnish_air_room(built)
        supply_jets, extract_jets = air_jets(built)
        q_need, lift = ValueTracker(Q_V_R_SOLAR), ValueTracker(D_THETA)
        side = side_panels(q_need, lift, card_lift=0.87)
        flow_tag = math_label(r"q_{v,\mathrm{R}}", np.array([ducts["x_d"] + 0.62, ducts["port_y"] + 0.12, 0.0]), size=BODY_FONT_SIZE, color=P_CYAN)
        sun_tag = math_label(r"\dot{Q}_{\mathrm{S}}", np.array([float(furnished["group"].get_right()[0]) + 0.32, built["room"]["center"][1] + 0.35, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW)
        office = VGroup(built["room"]["group"], furnished["group"], *[ducts[k] for k in ("unit", "coil", "diffuser", "supply", "extract")], flow_tag, sun_tag)

        def air(rt):
            return [flow_animation([(VGroup(ducts["supply_path"]), P_CYAN, P_BLUE), (supply_jets, P_CYAN, P_ORANGE), (VGroup(ducts["extract_path"]), P_ORANGE, P_RED),
                                    (extract_jets, P_ORANGE, P_RED)], waves=3, radius=0.05, cycles=max(1.0, rt / 2.6)),
                    ripples(furnished["heads"], r_max=0.5, color=P_ORANGE, cycles=max(1.0, rt / 1.5))]

        self.play(start_panel.animate.scale(0.9).move_to(np.array([3.35, 2.6, 0.0])), run_time=0.5)
        self.play(FadeIn(office), run_time=0.3)

        bridge = VGroup(
            math_label(r"\dot{Q}_{\mathrm{V,sens}} = \dot{Q}_{\mathrm{S}}", size=BODY_FONT_SIZE, color=P_YELLOW),
            math_label(tr(r"↓\;\text{solve for}\;q_{v,\mathrm{R}}", r"↓\;\text{umstellen nach}\;q_{v,\mathrm{R}}"), size=LABEL_FONT_SIZE, color=P_PRIMARY),
        ).arrange(DOWN, buff=0.12)
        bridge.next_to(start_panel, DOWN, buff=0.24)

        final_eq, final_box, final_items = math_panel(final_parts, color=P_CYAN)
        final_frac = final_items["frac"][0]
        tinted = lambda color: VGroup(*[m for m in final_frac[2].family_members_with_points() if len(m.fill_rgbas) and np.allclose(m.fill_rgbas[0][:3], ManimColor(color).to_rgb(), atol=0.01)])
        final_rings = {"qvr": highlight_param(final_items, "qvr", color=P_CYAN),
                       **fraction_rings(final_frac, {"qstr": (final_frac[0], P_YELLOW), "rho": (tinted(P_GREEN), P_GREEN), "dth": (tinted(P_BLUE), P_BLUE)})}
        self.play(FadeIn(bridge), *air(0.7), run_time=0.7)
        _until(self, 4.7, air)
        self.play(FadeIn(final_eq), Create(final_box), *air(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "substitute", during=air)

        start_links = {
            "qvr": ("qvr",),
            "qstr": ("qv",),
            "rho": ("rho", "cp"),
            "dth": ("dth",),
        }
        scene_tags = {"qvr": (flow_tag,), "qstr": (sun_tag, bridge[0])}
        explain = {"rho": (side["rho"], side["cp"]), "dth": (side["t_supply"], side["t_room"], side["temp_arrow"], side["delta_read"].clear_updaters())}
        for key, color in (("qvr", P_CYAN), ("qstr", P_YELLOW), ("rho", P_GREEN), ("dth", P_BLUE)):
            ring = VGroup(final_rings[key], *[highlight_param(start_items, sk, color=color) for sk in start_links[key]],
                          *[SurroundingRectangle(tag, color=color, buff=0.08, corner_radius=0, stroke_width=2.5) for tag in scene_tags.get(key, ())])
            cards = VGroup(*explain.get(key, ()))
            caption = swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            self.play(*[Create(part) for part in ring], FadeIn(cards), *air(1.2), run_time=1.2)
            hold_for(self, self.NARRATION, key, during=air)
            self.play(FadeOut(ring), FadeOut(cards), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "result"))
        hold_for(self, self.NARRATION, "result", during=air)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "load"))
        ff, fv, g, i = (ValueTracker(v) for v in (1.0, 1.0, 1.0, I_S_MAX))

        def q_live():
            return A_GLAZING * round(ff.get_value(), 2) * round(fv.get_value(), 2) * round(g.get_value(), 2) * i.get_value()

        load_line = math_readout(
            lambda: (rf"\dot{{Q}}_{{\mathrm{{S}}}} = {label_number(A_GLAZING)}\,\mathrm{{m^{{2}}}} \cdot {label_number(ff.get_value(), 2)}"
                     rf" \cdot {label_number(fv.get_value(), 2)} \cdot {label_number(g.get_value(), 2)}"
                     rf" \cdot {label_number(i.get_value())}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}} \approx {label_number(round(q_live(), -1))}\,\mathrm{{W}}"),
            np.array([-6.4, 0.9, 0.0]), size=FORMULA_FONT_SIZE, color=P_YELLOW, edge="left",
        )
        solar_chip = _back_chip(tr("← Part 4:", "← Teil 4:"),r"\dot{Q}_{\mathrm{S}}", P_YELLOW).move_to(np.array([-4.2, 2.3, 0.0]))
        full_load = q_live()
        load_bar = always_redraw(lambda: Rectangle(width=12.8 * q_live() / full_load, height=0.34, stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.75).move_to(np.array([-6.4, 0.15, 0.0]), aligned_edge=LEFT))
        load_frame = Rectangle(width=12.8, height=0.34, color=P_WHITE, stroke_width=1.4, stroke_opacity=0.5).move_to(np.array([-6.4, 0.15, 0.0]), aligned_edge=LEFT)
        step = {"text": None}

        def name_step(text):
            fresh = Text(text, font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([-6.4, -0.35, 0.0]), aligned_edge=LEFT)
            old, step["text"] = step["text"], fresh
            return [FadeIn(fresh)] if old is None else [Succession(FadeOut(old), FadeIn(fresh))]

        self.play(FadeOut(start_panel), FadeOut(bridge), FadeOut(office), run_time=0.4)
        self.play(FadeIn(solar_chip), run_time=0.3)
        self.play(FadeIn(load_line), FadeIn(load_frame), FadeIn(load_bar), *name_step(tr("all windows, calculated with the peak of the west façade", "alle Fenster, gerechnet mit der Spitze der Westfassade")), run_time=0.7)
        for second, tracker, target, text in ((3.6, ff, F_F, tr("only the glass, not the frame", "nur das Glas, nicht der Rahmen")), (4.7, fv, F_C, tr("external blind", "außenliegender Sonnenschutz")),
                                              (5.8, g, G_TOT, tr("share that passes the glazing", "Anteil, den die Verglasung durchlässt"))):
            _until(self, second)
            self.play(_ramp(tracker, target), *name_step(text), run_time=1.1)
        hold_for(self, self.NARRATION, "load")
        self.play(FadeOut(load_bar), FadeOut(load_frame), FadeOut(step["text"]), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "compare"))
        x0, y_h, y_s, length, full = -6.2, 0.55, -0.36, 3.6, 0.18
        k_h, k_s = ValueTracker(0.0), ValueTracker(0.0)
        h_row = _row(_name(r"q_{v,\mathrm{R}}", tr("Outdoor air", "Außenluft"), AIR), x0, y_h, length, AIR, lambda: k_h.get_value() * Q_V_R_OUTDOOR / full)
        s_row = _row(_name(r"q_{v,\mathrm{R}}", tr("Solar load", "Solarlast"), P_YELLOW), x0, y_s, length, P_YELLOW,
                     lambda: k_s.get_value() * Q_V_R_SOLAR / full)
        h_read = math_readout(lambda: rf"{label_number(Q_V_R_OUTDOOR * k_h.get_value(), 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}",
                              np.array([h_row["x_end"] + 0.25, y_h, 0.0]), size=BODY_FONT_SIZE, color=AIR)
        s_read = math_readout(lambda: rf"{label_number(Q_V_R_SOLAR * k_s.get_value(), 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}",
                              np.array([s_row["x_end"] + 0.25, y_s, 0.0]), size=BODY_FONT_SIZE, color=P_YELLOW)
        outdoor_chip = _back_chip(tr("← Ventilation · Chapter 2:", "← Lüftung · Kapitel 2:"), r"q_{v,\mathrm{R}}").move_to(np.array([-4.2, 2.3, 0.0]))
        factor = VGroup(
            math_label(rf"\frac{{{label_number(Q_V_R_SOLAR, 3)}}}{{{label_number(Q_V_R_OUTDOOR, 3)}}} \approx {label_number(FACTOR, 1)}",
                       size=BODY_FONT_SIZE, color=P_ORANGE),
        )
        factor_box = SurroundingRectangle(factor, color=P_ORANGE, corner_radius=0, buff=_theme_module.UI_SPACING, stroke_width=_theme_module.CHROME_BORDER)
        factor_group = VGroup(factor_box, factor).move_to(np.array([2.6, (y_h + y_s) / 2, 0.0]))
        num_eq, num_box, _ = math_panel([
            ("qvr", r"q_{v,\mathrm{R}}", P_CYAN), (None, "=", P_WHITE),
            ("frac", rf"\frac{{{label_number(W_SOLAR / 1000, 2)}\,\mathrm{{kW}}}}"
                     rf"{{{label_number(RHO_AIR, 1)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}} \cdot {label_number(CP_AIR, 1)}\,\frac{{\mathrm{{kJ}}}}{{\mathrm{{kg\,K}}}} \cdot {label_number(D_THETA)}\,\mathrm{{K}}}}",
             P_WHITE),
            (None, "=", P_WHITE), (None, rf"{label_number(Q_V_R_SOLAR, 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}", P_CYAN),
        ], color=P_CYAN)
        self.play(FadeOut(load_line), in_place(stage.transition("cooling.system-sizing.airflow.solar-to-outdoor-chip", source=solar_chip, target=outdoor_chip)),
                  in_place(stage.transition("cooling.system-sizing.airflow.final-to-numeric-equation", source=final_eq, target=num_eq)), stage.transition("cooling.system-sizing.airflow.final-to-numeric-box", source=final_box, target=num_box), run_time=0.9)
        self.play(FadeIn(h_row["group"], shift=UP * 0.1), FadeIn(s_row["group"], shift=UP * 0.1), run_time=0.6)
        self.add(h_read, s_read)
        self.play(_ramp(k_s, 1.0), run_time=1.4)
        self.play(_ramp(k_h, 1.0), run_time=1.2)
        self.play(FadeIn(factor_group, shift=LEFT * 0.2), run_time=0.7)
        for second, named, color in ((5.9, h_row["name"], AIR), (7.6, h_read, AIR), (10.2, outdoor_chip, AIR)):
            _until(self, second)
            self.play(ShowPassingFlash(SurroundingRectangle(named, buff=0.08, color=color, stroke_width=3), time_width=1.6), run_time=0.9)
        hold_for(self, self.NARRATION, "compare")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "duct"))
        units_per_m, k_c = DUCT_UNITS_PER_M, ValueTracker(0.0)
        cy, cx_h, cx_s = 1.05, 1.5, 5.3
        clock = ValueTracker(0.0)
        clock.add_updater(lambda m, dt: m.increment_value(dt))
        disc_h = always_redraw(lambda: Circle(radius=max(0.01, R_OUTDOOR * units_per_m * k_c.get_value()), color=AIR, stroke_width=3,
                                              fill_color=AIR, fill_opacity=0.18).move_to(np.array([cx_h, cy, 0.0])))
        disc_s = always_redraw(lambda: Circle(radius=max(0.01, R_SOLAR * units_per_m * k_c.get_value()), color=P_YELLOW,
                                              stroke_width=3, fill_color=P_YELLOW, fill_opacity=0.18).move_to(np.array([cx_s, cy, 0.0])))

        def flow_dots(cx, radius, color):
            grid = duct_grid(radius * units_per_m)

            def draw():
                live = radius * units_per_m * k_c.get_value()
                dots = VGroup()
                for gx, gy in grid:
                    r = float(np.hypot(gx, gy))
                    if r > live - 0.1 * DUCT_PITCH:
                        continue
                    pulse = 0.5 + 0.5 * np.sin(2 * PI * (1.1 * clock.get_value() - r / (radius * units_per_m)))
                    dots.add(Dot(np.array([cx + gx, cy + gy, 0.0]), radius=0.025 + 0.02 * pulse, color=color).set_opacity(0.35 + 0.6 * pulse))
                return dots

            return always_redraw(draw)

        dots_h, dots_s = flow_dots(cx_h, R_OUTDOOR, AIR), flow_dots(cx_s, R_SOLAR, P_YELLOW)
        diameters = [2 * r * units_per_m for r in (R_OUTDOOR, R_SOLAR)]
        dims = VGroup(*[VGroup(dim_arrow([cx - d / 2, cy + d / 2 + 0.25, 0], [cx + d / 2, cy + d / 2 + 0.25, 0], color=c),
                               Text(f"Ø {label_number(2000 * r)} mm", font_size=LABEL_FONT_SIZE, color=c).move_to(np.array([cx, cy + d / 2 + 0.55, 0.0])))
                        for cx, r, d, c in ((cx_h, R_OUTDOOR, diameters[0], AIR), (cx_s, R_SOLAR, diameters[1], P_YELLOW))])
        tag_h = VGroup(body_text(tr("Outdoor air", "Außenluft"), font_size=LABEL_FONT_SIZE, color=AIR),
                       math_readout(lambda: rf"A = {label_number(A_OUTDOOR * k_c.get_value(), 4)}\,\mathrm{{m^{{2}}}}",
                                    np.array([cx_h, -0.48, 0.0]), size=LABEL_FONT_SIZE + 1, color=AIR, edge="center"))
        tag_h[0].move_to(np.array([cx_h, -0.1, 0.0]))
        tag_s = VGroup(body_text(tr("Solar load", "Solarlast"), font_size=LABEL_FONT_SIZE, color=P_YELLOW),
                       math_readout(lambda: rf"A = {label_number(A_SOLAR * k_c.get_value(), 4)}\,\mathrm{{m^{{2}}}}",
                                    np.array([cx_s, -0.48, 0.0]), size=LABEL_FONT_SIZE + 1, color=P_YELLOW, edge="center"))
        tag_s[0].move_to(np.array([cx_s, -0.1, 0.0]))
        same_v = VGroup(Text(tr("same\nvelocity", "gleiche\nGeschwindigkeit"), font_size=LABEL_FONT_SIZE - 3, color=P_TEAL, line_spacing=0.8),
                        math_label(tr(r"v_{\mathrm{m}} = 2.5\,\frac{\mathrm{m}}{\mathrm{s}}", r"v_{\mathrm{m}} = 2{,}5\,\frac{\mathrm{m}}{\mathrm{s}}"), size=LABEL_FONT_SIZE, color=P_TEAL)).arrange(DOWN, buff=0.08).move_to(np.array([3.27, cy, 0.0]))
        duct_chip = _back_chip(tr("← Ventilation · Chapter 5:", "← Lüftung · Kapitel 5:"), r"A = q_{v,\mathrm{R}} / v_{\mathrm{m}}").move_to(np.array([-3.4, 2.3, 0.0]))
        area_eq, area_box, _ = math_panel([
            ("A", "A", P_BLUE), (None, "=", P_WHITE),
            ("frac", rf"\frac{{\textcolor{{{P_CYAN}}}{{q_{{v,\mathrm{{R}}}}}}}}{{\textcolor{{{P_TEAL}}}{{v_{{\mathrm{{m}}}}}}}}", P_WHITE),
            (None, "=", P_WHITE),
            ("val", rf"\frac{{{label_number(Q_V_R_SOLAR, 3)}\,\frac{{\mathrm{{m^{{3}}}}}}{{\mathrm{{s}}}}}}{{{label_number(V_M, 1)}\,\frac{{\mathrm{{m}}}}{{\mathrm{{s}}}}}} \approx {label_number(A_SOLAR, 4)}\,\mathrm{{m^{{2}}}}",
             P_BLUE),
        ], color=P_BLUE)
        self.play(in_place(stage.transition("cooling.system-sizing.airflow.outdoor-to-duct-chip", source=outdoor_chip, target=duct_chip)), in_place(stage.transition("cooling.system-sizing.airflow.numeric-to-area-equation", source=num_eq, target=area_eq)),
                  stage.transition("cooling.system-sizing.airflow.numeric-to-area-box", source=num_box, target=area_box), FadeOut(factor_group), run_time=0.9)
        _until(self, 2.4)
        self.play(FadeIn(same_v), run_time=0.7)
        _until(self, 4.3)
        self.add(clock, disc_h, disc_s, dots_h, dots_s, tag_h, tag_s)
        self.play(_ramp(k_c, 1.0), run_time=2.4)
        self.play(FadeIn(dims), run_time=0.7)
        hold_for(self, self.NARRATION, "duct")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
