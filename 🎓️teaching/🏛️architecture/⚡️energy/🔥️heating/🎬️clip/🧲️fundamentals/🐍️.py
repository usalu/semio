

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
_clock = importlib.import_module("🎓️teaching.🧰️interop.🕐️clock.🐍️")



_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
room_metre = _manim_module.room_metre
furnish = _manim_module.furnish
pose_animation = _manim_module.pose_animation
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
section_assembly = _manim_module.section_assembly
construction_layers = _manim_module.construction_layers
WALL_LAYERS = _manim_module.WALL_LAYERS
FLOOR_LAYERS = _manim_module.FLOOR_LAYERS
ROOF_LAYERS = _manim_module.ROOF_LAYERS
P_DEEP_DARK = _manim_module.P_DEEP_DARK
PASTEL_WHITE = _manim_module.PASTEL_WHITE
PASTEL_CYAN = _manim_module.PASTEL_CYAN
PASTEL_ORANGE = _manim_module.PASTEL_ORANGE
PASTEL_YELLOW = _manim_module.PASTEL_YELLOW
PASTEL_RED = _manim_module.PASTEL_RED
PASTEL_BLUE = _manim_module.PASTEL_BLUE
PASTEL_GREEN = _manim_module.PASTEL_GREEN
PASTEL_PURPLE = _manim_module.PASTEL_PURPLE
fit_band = _manim_module.fit_band
watt_anchor = _manim_module.watt_anchor
radiation_ray = _manim_module.radiation_ray
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
staffage = _manim_module.staffage
staffage_motion = _manim_module.staffage_motion
moon_glyph = _manim_module.moon_glyph
thermometer_glyph = _manim_module.thermometer_glyph
meter = _manim_module.meter
set_meter = _manim_module.set_meter
chip = _manim_module.chip
cross_mark = _manim_module.cross_mark
dim_arrow = _manim_module.dim_arrow
highlight_param = _manim_module.highlight_param
math_label = _manim_module.math_label
math_panel = _manim_module.math_panel
label_number = _manim_module.label_number
place_math = _manim_module.place_math
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent module title — written once on Beat1, self.add()'ed on later beats.
TITLE_DE = "Modul 1: Die Grundlagen der Bauphysik"


#region The through-line: one exterior wall between a heated room and a winter night
# Conduction, convection and radiation are three ways the *same* heat leaves the
# same room. Beats 1–5 redraw this one section — the Physical Fundamentals room
# slabs, radiator and occupant, a plastered brick wall, a snowy night outside —
# and only change the mechanism drawn on it. The occupant stands between the
# side wall and the radiator so the radiator's rays and the room-air loop never
# cross the figure. Coordinates are design units; ``_stage(scale=…)``
# shrinks the whole section about ``STAGE_PIVOT`` when a beat needs the
# formula band, and ``stage["p"]`` / ``stage["fit"]`` map later drawings onto it.
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
THETA_I, THETA_E = int(_example.THETA_I_WINTER_C), int(_example.THETA_E_WINTER_C)
FLOOR_Y, CEIL_Y = -1.25, 1.75
SLAB = 0.22
ROOF = 0.5
SIDE_WALL = 0.2
ROOM_X0, WALL_X0, WALL_X1, OUT_X1 = -6.3, -0.24, 0.24, 6.3
LABEL_Y = -1.70
STAGE_PIVOT = np.array([0.0, 2.0, 0.0])
RADIATOR_X = -4.6
RADIATOR_PANEL_M = 0.6
BLEED_X = 7.4
_ROOM_METRE = room_metre(CEIL_Y - FLOOR_Y)
RADIATOR = (RADIATOR_X - 0.58 * _ROOM_METRE, FLOOR_Y + 0.1 * _ROOM_METRE,
            RADIATOR_X + 0.55 * _ROOM_METRE, FLOOR_Y + 0.72 * _ROOM_METRE)
RAD_EMIT = (RADIATOR[2] + 0.04, FLOOR_Y + 0.35)
OCCUPANT_X = -5.72
HOT = PASTEL_RED
STARS = ((2.1, 1.62), (3.0, 1.08), (3.9, 1.68), (4.4, 0.25), (5.9, 0.62), (2.6, 0.12), (5.2, -0.15), (6.0, 1.62))
PASSER_X = 5.78


#region Wall build-ups shared by the stage and Beats 5-9
R_SI, R_SE = 0.13, 0.04
PLASTER = semio_color("light-5-7")
BRICK = PASTEL_ORANGE
INSULATION = PASTEL_YELLOW
WALL_1960 = (
    ("Innenputz", 0.015, 0.70, PLASTER, "plaster"),
    ("Vollziegel", 0.365, 0.75, BRICK, "masonry"),
    ("Außenputz", 0.020, 0.87, PLASTER, "render"),
)
WALL_SANIERT = WALL_1960[:2] + (("Dämmung", 0.20, 0.035, INSULATION, "insulation"),) + WALL_1960[2:]
STAGE_WALL_LAYERS = tuple((kind, d / sum(layer[1] for layer in WALL_1960)) for _n, d, _lam, _c, kind in WALL_1960)


def _wall_terms(layers) -> list[float]:
    """🧮 Resistances in heat-flow order, R_si, every d/λ, R_se — rounded to the shown two decimals (DIN EN ISO 6946)."""
    return [round(r, 2) for r in (R_SI, *[layer[1] / layer[2] for layer in layers], R_SE)]


def _wall_profile(layers, theta_i: float, theta_e: float):
    """🌡️ Temperatures at the surfaces of every layer, inside air to outside air — q = Δθ / R_T crosses each resistance, so θ falls in proportion to R.

    https://www.beuth.de/de/norm/din-en-iso-6946/283056289
    """
    terms = np.array(_wall_terms(layers))
    drops = (theta_i - theta_e) * np.cumsum(terms) / terms.sum()
    return [float(theta_i - d) for d in (0.0, *drops)]
#endregion


def _box(x0, y0, x1, y1, **style):
    """▭ Axis-aligned polygon from two design corners."""
    return Polygon(
        np.array([x0, y0, 0.0]), np.array([x1, y0, 0.0]),
        np.array([x1, y1, 0.0]), np.array([x0, y1, 0.0]), **style,
    )


def _brick_wall():
    """🧱 Uniform exterior cut material with a separate thermal analysis tint."""
    y0, y1 = FLOOR_Y - SLAB, CEIL_Y + ROOF
    core = section_material(_box(WALL_X0, y0, WALL_X1, y1))
    tint = VGroup(*[
        _box(WALL_X0 + k * (WALL_X1 - WALL_X0) / 16, y0,
             WALL_X0 + (k + 1) * (WALL_X1 - WALL_X0) / 16, y1,
             stroke_width=0, fill_color=interpolate_color(ManimColor(HOT), ManimColor(PASTEL_BLUE), (k + 0.5) / 16),
             fill_opacity=0.0)
        for k in range(16)
    ])
    return {"core": core, "tint": tint, "group": VGroup(core, tint)}


def _radiator(p, scale: float):
    """🔲 Catalog panel radiator seen from the front, standing on the floor slab, with the heat of its panel washed over the face — hotter at the flow inlet under the top grille."""
    cast = staffage("shared-radiator-front-winter", unit=_ROOM_METRE * scale, anchor=p(RADIATOR_X, FLOOR_Y))
    x0, x1, y1 = float(cast.get_left()[0]), float(cast.get_right()[0]), float(cast.get_top()[1])
    y0 = y1 - RADIATOR_PANEL_M * _ROOM_METRE * scale
    rows = 8
    face = [_box(x0, y0 + k * (y1 - y0) / rows, x1, y0 + (k + 1) * (y1 - y0) / rows, stroke_width=0,
                 fill_color=interpolate_color(ManimColor(PASTEL_ORANGE), ManimColor(PASTEL_RED), (k + 0.5) / rows), fill_opacity=0.6)
            for k in range(rows)]
    grille = VGroup(*[Line(np.array([x0 + 0.08 * scale + k * (x1 - x0 - 0.16 * scale) / 11, y1 - 0.05 * scale, 0.0]),
                           np.array([x0 + 0.08 * scale + k * (x1 - x0 - 0.16 * scale) / 11, y1 - 0.13 * scale, 0.0]),
                           color=P_DEEP_DARK, stroke_width=1.3, stroke_opacity=0.75) for k in range(12)])
    return VGroup(cast, *face, grille)


def _passer_by(p, scale: float):
    """🚶 Catalog passer-by standing in the snow outside, turned to the house — the true-metre person for the cold side."""
    return staffage_motion("heating-fundamentals-passer-by", unit=_ROOM_METRE * scale, anchor=p(PASSER_X, FLOOR_Y), mirror=True)


def _occupant(p, scale: float, x=OCCUPANT_X):
    """🧍 Handcrafted occupant in the animated thermal view, breathing on the floor."""
    return staffage_motion("shared-person-winter", unit=_ROOM_METRE * scale, anchor=p(x, FLOOR_Y))


BACKGROUND_OPACITY = 0.5


def _bookshelf(p, scale: float):
    """📚 Catalog bookshelf against the room's left wall at the stage metre, behind the occupant and clear of every flow path.

    @see ../../../🏗️authoring/🎨️visuals/🐍️.py — ``furnish``
    """
    foot = p(ROOM_X0, FLOOR_Y)
    shelf = furnish("ventilation-furnishing-bookshelf", _ROOM_METRE * scale, foot[1], left=foot[0] + 0.02)
    for part in shelf.family_members_with_points():
        part.set_fill(opacity=part.get_fill_opacity() * BACKGROUND_OPACITY)
        part.set_stroke(opacity=part.get_stroke_opacity() * BACKGROUND_OPACITY)
    return shelf


def _night_sky():
    """🌙 Physical Fundamentals crescent and a few stars over the snow."""
    moon = moon_glyph(np.array([5.25, 1.35, 0.0]), color=semio_color("light-7-9"))
    stars = VGroup(*[
        Dot(np.array([x, y, 0.0]), radius=0.025, color=PASTEL_WHITE, fill_opacity=0.8) for x, y in STARS
    ])
    return VGroup(moon, stars)


def _snow_cap(x0: float, x1: float, y: float, height: float):
    """❄️ Drifted snow cover resting on ``y`` from ``x0`` to ``x1`` — a gently undulating top edge, flat underside."""
    xs = np.linspace(x0, x1, max(4, int((x1 - x0) / 0.1)))
    top = [np.array([x, y + height * (0.55 + 0.45 * np.sin(2.1 * x + 0.7 * np.sin(5.3 * x))), 0.0]) for x in xs]
    cap = VMobject(stroke_width=0, fill_color=semio_color("light-8-9"), fill_opacity=0.92)
    cap.set_points_as_corners([np.array([x0, y, 0.0]), *top, np.array([x1, y, 0.0]), np.array([x0, y, 0.0])])
    return cap


def _ground():
    """❄️ Ground outside — frozen soil in the cut, level with the floor slab, under a drifted snow cover."""
    soil = _box(WALL_X1, FLOOR_Y - SLAB, BLEED_X, FLOOR_Y, stroke_width=0, fill_color=semio_color("dark-5-7"), fill_opacity=1.0)
    line = Line(np.array([WALL_X1, FLOOR_Y, 0.0]), np.array([BLEED_X, FLOOR_Y, 0.0]), color=P_PRIMARY, stroke_width=2.2)
    return VGroup(soil, _snow_cap(WALL_X1, BLEED_X, FLOOR_Y, 0.09), line)


def _haze():
    """🌫️ Soft temperature field behind the section: warm air banked under the ceiling, chilled air along the inner wall face, a cold night rising off the snow."""
    rows, cols = 8, 6
    height = (CEIL_Y - FLOOR_Y) / rows
    warm = [_box(ROOM_X0, FLOOR_Y + k * height, WALL_X0, FLOOR_Y + (k + 1) * height, stroke_width=0, fill_color=PASTEL_ORANGE,
                 fill_opacity=0.03 + 0.11 * (k + 0.5) / rows) for k in range(rows)]
    reach = 0.7
    chill = [_box(WALL_X0 - (k + 1) * reach / cols, FLOOR_Y, WALL_X0 - k * reach / cols, CEIL_Y, stroke_width=0, fill_color=PASTEL_BLUE,
                  fill_opacity=0.12 * (1 - (k + 0.5) / cols)) for k in range(cols)]
    top, sky = CEIL_Y + ROOF, 8
    night = [_box(WALL_X1, FLOOR_Y + k * (top - FLOOR_Y) / sky, BLEED_X, FLOOR_Y + (k + 1) * (top - FLOOR_Y) / sky, stroke_width=0,
                  fill_color=PASTEL_BLUE, fill_opacity=0.11 * (1 - (k + 0.5) / sky)) for k in range(sky)]
    return VGroup(*warm, *chill, *night)


def _stage(*, scale: float = 1.0):
    """🏠 Heated room | layered exterior wall, floor and roof | winter night — the section Beats 1–5 share."""
    room = _box(ROOM_X0, FLOOR_Y, WALL_X0, CEIL_Y, stroke_width=0, fill_opacity=0.0)
    night = _box(WALL_X1, FLOOR_Y, OUT_X1, CEIL_Y + ROOF, stroke_width=0, fill_opacity=0.0)
    floor = section_material(_box(ROOM_X0 - SIDE_WALL, FLOOR_Y - SLAB, WALL_X0, FLOOR_Y))
    ceiling = section_material(_box(ROOM_X0 - SIDE_WALL, CEIL_Y, WALL_X0, CEIL_Y + ROOF))
    side = section_material(_box(ROOM_X0 - SIDE_WALL, FLOOR_Y, ROOM_X0, CEIL_Y))
    snow = _ground()
    wall = _brick_wall()
    sky = _night_sky()
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    detail = VGroup(
        construction_layers(box(floor), FLOOR_LAYERS, "top"),
        construction_layers(box(ceiling), ROOF_LAYERS, "bottom"),
        construction_layers(box(side), WALL_LAYERS, "right"),
        construction_layers(box(wall["core"]), STAGE_WALL_LAYERS, "left"),
    )

    def p(x, y):
        return STAGE_PIVOT + scale * np.array([x, y - STAGE_PIVOT[1], 0.0])

    radiator = _radiator(p, scale)
    occupant = _occupant(p, scale)
    shelf = _bookshelf(p, scale)
    passer = _passer_by(p, scale)
    haze = _haze()
    roof_snow = _snow_cap(ROOM_X0 - SIDE_WALL, WALL_X1, CEIL_Y + ROOF, 0.07)

    ti = Text(tr(f"inside {THETA_I} °C", f"innen {THETA_I} °C"), font_size=BODY_FONT_SIZE, color=PASTEL_ORANGE)
    ti.move_to(np.array([(ROOM_X0 + WALL_X0) / 2, LABEL_Y, 0.0]))
    te = Text(tr(f"example winter day\noutside {THETA_E} °C", f"Beispiel-Wintertag\naußen {THETA_E} °C"), font_size=BODY_FONT_SIZE, color=PASTEL_BLUE, line_spacing=0.6)
    te.move_to(np.array([(WALL_X1 + OUT_X1) / 2, LABEL_Y, 0.0]))
    dth = place_math(_dtheta_label(THETA_I - THETA_E), np.array([0.0, ti.get_bottom()[1], 0.0]), "center")

    shell = VGroup(room, night, floor, ceiling, side, snow)
    material = section_assembly(floor, ceiling, side, wall["core"])
    construction = VGroup(haze, room, night, snow, material, detail, wall["tint"], roof_snow)
    group = VGroup(construction, sky, ti, te, dth)
    group.scale(scale, about_point=STAGE_PIVOT)
    group.add(shelf, radiator, occupant, passer)

    def fit(mob):
        return mob.scale(scale, about_point=STAGE_PIVOT)

    return {
        "room": room, "night": night, "shell": shell, "wall": wall, "radiator": radiator,
        "material": material, "detail": detail, "construction": construction,
        "occupant": occupant, "sky": sky, "ti": ti, "te": te, "dth": dth,
        "furniture": VGroup(shelf, radiator, occupant, passer, sky), "shelf": shelf, "passer": passer, "haze": haze,
        "group": group, "p": p, "fit": fit, "s": scale,
    }


def _show_stage(scene, stage, *, labels=True, run_time: float = 1.4):
    """🎬 Draw the section in a fixed order: spaces, slabs and wall, then furniture and labels."""
    scene.play(FadeIn(stage["construction"]), run_time=run_time)
    extra = [FadeIn(stage["ti"]), FadeIn(stage["te"])] if labels else []
    scene.play(FadeIn(stage["furniture"]), *extra, run_time=0.8)
    return run_time + 0.8


def _warmth(stage, run_time: float):
    """♨️ The heated radiator — long-wave ripples rising off its top while a clause is read."""
    top = stage["p"]((RADIATOR[0] + RADIATOR[2]) / 2, RADIATOR[3])
    w = (RADIATOR[2] - RADIATOR[0]) * stage["s"]
    centers = [top + RIGHT * dx * w + UP * 0.03 for dx in (-0.28, 0.0, 0.28)]
    return [ripples(centers, r_max=0.42 * stage["s"], color=HOT, cycles=max(1.0, run_time / 1.3))]
#endregion


#region Particles with a colour along the path
def _path(points):
    """〰️ Smooth track through design points."""
    return smooth_path([(x, y, 0.0) for x, y in points])


def _knots_color(knots):
    """🎨 Piecewise colour over ``t`` in [0, 1] from ``(t, colour)`` knots."""
    ts = [k[0] for k in knots]
    cs = [ManimColor(k[1]) for k in knots]

    def color(t):
        i = int(np.clip(np.searchsorted(ts, t) - 1, 0, len(ts) - 2))
        u = float(np.clip((t - ts[i]) / max(1e-6, ts[i + 1] - ts[i]), 0.0, 1.0))
        return interpolate_color(cs[i], cs[i + 1], u)

    return color


def _chord_t(points, index):
    """📏 Arc-length fraction of ``points[index]`` along the polyline — knots for ``_knots_color``."""
    pts = np.array(points, dtype=float)
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    return float(np.sum(seg[:index]) / np.sum(seg))


def _loop_flow(path, color_fn, *, cycles: float, n: int = 12, radius: float = 0.06):
    """🔁 ``flow_animation`` particles on a closed loop — coloured by ``color_fn(t)``, no fade at the seam."""
    parts = VGroup(*[Ellipse(width=radius * 2.8, height=radius * 1.15, stroke_width=0, fill_opacity=0.0)
                     for _ in range(n)])

    def update(group, alpha):
        for k, dot in enumerate(group):
            t = (alpha * cycles + k / n) % 1.0
            pos, ahead = path.point_from_proportion(t), path.point_from_proportion((t + 0.01) % 1.0)
            dot.move_to(pos)
            dot.set_angle(float(np.arctan2(ahead[1] - pos[1], ahead[0] - pos[0])))
            dot.set_fill(color_fn(t), opacity=0.92)

    return UpdateFromAlphaFunc(parts, update, remover=True, rate_func=linear)
#endregion


#region Mechanism drawings on the section
RISE_PTS = [(RADIATOR_X, -0.48), (RADIATOR_X, 0.55), (RADIATOR_X + 0.25, 1.27), (RADIATOR_X + 0.9, 1.50),
            (-2.5, 1.52)]
RETURN_PTS = [(-1.65, -1.08), (-3.2, -1.08), (-3.75, -1.0), (-3.95, -0.72), (-4.25, -0.5), (RADIATOR_X, -0.48)]


LOOP_CENTRE = (-2.78, 0.22)
AIR_THETA = (31.0, 24.0, 17.0, 17.0, 31.0)
AIR_PRESSURE_PA = 101325.0
AIR_GAS_CONSTANT = 287.05


def _loop_points(factor: float = 1.0):
    """⭕ Room air loop: rise at the radiator, ceiling run, sink at the cold wall, return on the floor — scaled about the roll's centre for the nested streamlines."""
    pts = [*RISE_PTS, (-1.45, 1.47), (-1.02, 1.12), (-0.96, 0.40), (-0.96, -0.45), (-1.08, -0.92), *RETURN_PTS]
    cx, cy = LOOP_CENTRE
    return [(cx + factor * (x - cx), cy + factor * (y - cy)) for x, y in pts]


def _loop_knots(pts):
    """📍 Arc-length fractions where the air is warmest (radiator outlet), cooling (end of the ceiling run), coldest (foot of the wall) and rewarming (floor return)."""
    return (0.0, _chord_t(pts, 5), _chord_t(pts, 9), _chord_t(pts, 12), 1.0)


def _loop(stage, factor: float = 1.0):
    """🌀 Closed room-air loop and its temperature colouring (warm ➜ cooled at the wall ➜ rewarmed)."""
    pts = _loop_points(factor)
    path = stage["fit"](_path(pts))
    ts = _loop_knots(pts)
    color = _knots_color([(ts[0], HOT), (ts[1], PASTEL_ORANGE), (ts[2], PASTEL_BLUE), (ts[3], PASTEL_BLUE), (ts[4], HOT)])
    return path, color


def _air_theta(t: float) -> float:
    """🌡️ Air temperature in °C of a parcel at arc fraction ``t`` of the roll — 31 °C at the radiator outlet, 24 °C under the ceiling, 17 °C at the wall's foot."""
    return float(np.interp(t, _loop_knots(_loop_points()), AIR_THETA))


def _air_density(theta: float) -> float:
    """⚖️ Density of dry air in kg/m³ at ``theta`` °C and 1013 hPa, from the ideal-gas law ρ = p / (R·T).

    https://en.wikipedia.org/wiki/Density_of_air
    """
    return AIR_PRESSURE_PA / (AIR_GAS_CONSTANT * (theta + 273.15))


def _stream(path, color_fn, clock, gate, *, n: int, period: float, reach=None, radius: float = 0.06):
    """💧 Particles on a closed streamline driven by one scene clock — no pops between plays; ``gate`` (0–1) fades them in, ``reach`` (0–1) is how far round the roll the flow has got."""
    parts = VGroup(*[Ellipse(width=radius * 2.8, height=radius * 1.15, stroke_width=0, fill_opacity=0.0) for _ in range(n)])

    def update(group):
        base, g = clock.get_value() / period, gate.get_value()
        edge = 1.0 if reach is None else reach.get_value()
        for k, dot in enumerate(group):
            t = (base + k / n) % 1.0
            pos, ahead = path.point_from_proportion(t), path.point_from_proportion((t + 0.01) % 1.0)
            dot.move_to(pos)
            dot.set_angle(float(np.arctan2(ahead[1] - pos[1], ahead[0] - pos[0])))
            dot.set_fill(color_fn(t), opacity=0.92 * g * float(np.clip((edge - t) / 0.05, 0.0, 1.0)))

    parts.add_updater(update)
    return parts


def _loop_arrows(path, color_fn, ts):
    """🔺 Small arrowheads at the arc fractions ``ts`` of a streamline, pointing along the flow in the local air colour."""
    heads = VGroup()
    for t in ts:
        pos, ahead = path.point_from_proportion(t), path.point_from_proportion((t + 0.01) % 1.0)
        head = Triangle(fill_color=color_fn(t), fill_opacity=0.8, stroke_width=0).scale(0.075)
        head.rotate(float(np.arctan2(ahead[1] - pos[1], ahead[0] - pos[0])) - PI / 2).move_to(pos)
        heads.add(head)
    heads.arc_ts = list(ts)
    return heads


LOOP_INNER = 0.74
ARROW_TS = (0.1, 0.27, 0.5, 0.64, 0.82, 0.95)


def _streamline(path, color_fn, n: int = 40, width: float = 2.0):
    """〰️ A streamline drawn as ``n`` short strokes in the local air colour; each stroke knows its arc fraction (``arc_ts``) for ``_reveal``."""
    drawing = VGroup(*[Line(path.point_from_proportion(i / n), path.point_from_proportion((i + 1) / n), color=color_fn((i + 0.5) / n),
                            stroke_width=width) for i in range(n)])
    drawing.arc_ts = [(i + 0.5) / n for i in range(n)]
    return drawing


def _reveal(group, reach, peak: float):
    """🔦 Show the parts of nested streamline groups (``arc_ts``) that the flow front ``reach`` (0–1 arc fraction) has passed."""
    def update(g):
        edge = reach.get_value()
        for sub in g:
            for m, t in zip(sub, sub.arc_ts):
                m.set_opacity(peak * float(np.clip((edge - t) / 0.05, 0.0, 1.0)))

    group.add_updater(update)
    return group


def _parcel_progress(reach, clock, period: float):
    """📍 Arc fraction of the air parcel that rides the flow front until the roll is closed, then circles on with the scene clock."""
    state = {}

    def progress():
        edge = reach.get_value()
        if edge < 1.0:
            return float(np.clip(edge, 0.0, 1.0))
        state.setdefault("start", clock.get_value())
        return (1.0 + (clock.get_value() - state["start"]) / period) % 1.0

    return progress


def _parcel(stage, path, color_fn, progress, gate, card_z: int = 20):
    """🎈 One air parcel on the roll with a live card of its temperature and its density from the ideal-gas law — warm air is light, cold air is heavy."""
    p = stage["p"]
    marker = VGroup(Circle(radius=0.17, stroke_width=0, fill_opacity=0.25), Circle(radius=0.085, stroke_color=PASTEL_WHITE, stroke_width=2.2, fill_opacity=0.95))

    def follow(m):
        t = float(np.clip(progress(), 0.0, 0.999))
        m[0].set_fill(color_fn(t), opacity=0.25 * gate.get_value())
        m[1].set_fill(color_fn(t), opacity=0.95 * gate.get_value()).set_stroke(opacity=gate.get_value())
        m.move_to(path.point_from_proportion(t))

    marker.add_updater(follow)
    follow(marker)
    centre = p(3.55, 1.05)
    panel = RoundedRectangle(corner_radius=0.1, width=2.9, height=1.55, stroke_color=semio_color("gray"), stroke_width=1.6,
                             fill_color=P_DEEP_DARK, fill_opacity=0.94).move_to(centre)
    title = Text(tr("Air parcel", "Luftpaket"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(centre + UP * 0.5 + LEFT * 0.3)
    swatch = Circle(radius=0.09, stroke_color=PASTEL_WHITE, stroke_width=2.0, fill_opacity=0.95).move_to(centre + UP * 0.5 + RIGHT * 1.15)
    card = VGroup(panel, title, swatch)

    def fade(m):
        g = gate.get_value()
        panel.set_fill(opacity=0.94 * g).set_stroke(opacity=g)
        title.set_opacity(g)
        swatch.set_fill(color_fn(float(np.clip(progress(), 0.0, 0.999))), opacity=0.95 * g).set_stroke(opacity=g)

    card.add_updater(fade)
    fade(card)
    left = centre[0] - 1.25
    theta = _live(lambda: rf"\theta = {label_number(_air_theta(progress()))}\,\mathrm{{°C}}", np.array([left, centre[1] - 0.02, 0.0]),
                  size=BODY_FONT_SIZE, color=PASTEL_WHITE, gate=gate)
    rho = _live(lambda: rf"\rho = {label_number(_air_density(_air_theta(progress())), 2)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}}",
                np.array([left, centre[1] - 0.5, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE, gate=gate)
    lives = VGroup(theta, rho).set_z_index(card_z + 1)
    card.set_z_index(card_z)
    return {"marker": marker, "card": card, "lives": lives}


def _downdraught(stage):
    """🧊 Cold boundary layer sliding down the inner wall face — thin under the ceiling, thickest at the floor where the air has cooled most."""
    rows, p = 12, stage["p"]
    slices = []
    for k in range(rows):
        top, bottom = CEIL_Y - (CEIL_Y - FLOOR_Y) * k / rows, CEIL_Y - (CEIL_Y - FLOOR_Y) * (k + 1) / rows
        width = 0.04 + 0.2 * (k + 0.5) / rows
        slices.append(Polygon(p(WALL_X0, top), p(WALL_X0 - width, top), p(WALL_X0 - width, bottom), p(WALL_X0, bottom),
                              stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.05 + 0.09 * (k + 0.5) / rows))
    return VGroup(*slices)


def _wind(stage):
    """🌬️ Wind lanes: in from the right, up along the facade, away into the night."""
    lanes = []
    for k, off in enumerate((0.0, 0.24, 0.48)):
        pts = [(6.1, -0.95 + 0.35 * k), (3.0, -0.95 + 0.35 * k), (1.5 + off, -0.65 + 0.25 * k),
               (0.98 + off, 0.05), (0.98 + off, 0.85), (1.45 + off, 1.35), (2.35 + off, 1.62)]
        lanes.append(stage["fit"](_path(pts)))
    return lanes


def _through(stage, ys=(-0.45, 0.25, 0.95)):
    """🛣️ Conduction lanes across the masonry, inner face to outer face."""
    return [stage["fit"](_path([(WALL_X0 + 0.15, y), (WALL_X1 - 0.15, y)])) for y in ys]


def _ir_rays(stage, pairs):
    """🔴 Infrared rays between surfaces — straight, evenly placed lines."""
    p = stage["p"]
    return VGroup(*[radiation_ray(p(*a), p(*b), color=PASTEL_YELLOW, stroke_width=2.2) for a, b in pairs])


def _ir_paths(stage, pairs):
    """🛤️ Ray endpoints on the stage — the tracks ``pulse_flashes`` runs along."""
    return [[stage["p"](*a), stage["p"](*b)] for a, b in pairs]


def _ir_glow(stage, pairs, run_time: float, *, pulses: bool = True):
    """✨ Long-wave emission: ripples off every emitting surface, bright packets running along the rays."""
    p, cycles = stage["p"], max(1.0, run_time / 1.3)
    anims = []
    if any(a[0] < 0 for a, _b in pairs):
        anims.append(ripples([p(RAD_EMIT[0], y) for y in (FLOOR_Y + 0.2, FLOOR_Y + 0.48)], r_max=0.5 * stage["s"],
                             color=HOT, cycles=cycles, facing=0.0))
    if any(a[0] > 0 for a, _b in pairs):
        anims.append(ripples([p(WALL_X1 + 0.03, y) for y in (-0.45, 0.45, 1.35)], r_max=0.45 * stage["s"],
                             color=PASTEL_BLUE, cycles=cycles, facing=0.0))
    if pulses:
        anims.append(pulse_flashes(_ir_paths(stage, pairs), PASTEL_YELLOW, repeats=max(1, int(run_time / 1.3)),
                                   width=6.0))
    return anims


INNER_RAYS = [(RAD_EMIT, (WALL_X0 - 0.02, y)) for y in (-0.90, -0.15, 0.60, 1.35)]
OUTER_RAYS = [((WALL_X1 + 0.02, y), (WALL_X1 + 2.02, y + 0.80)) for y in (-0.75, -0.15, 0.45, 1.05)]
#endregion


#region Wall temperature
def _tint_wall(stage, opacity: float = 0.22):
    """🌡️ Animation that colours the masonry warm inside ➜ cold outside — the gradient conduction runs down."""
    return stage["wall"]["tint"].animate.set_fill(opacity=opacity)


def _dim(mobs, opacity: float):
    """🌫️ Dim strokes, and only fills that are already visible — curved guides never fill in."""
    target = mobs.copy()
    for m in target.get_family():
        m.set_stroke(opacity=min(opacity, m.get_stroke_opacity()))
        if m.get_fill_opacity() > 0:
            m.set_fill(opacity=min(opacity, m.get_fill_opacity()))
    return pose_animation(mobs, target)
#endregion


#region Route strip
def _route_strip(active: int | None = None):
    """🧭 Leitung · Konvektion · Strahlung — which of the three a beat is on."""
    names = (tr("Conduction", "Leitung"), tr("Convection", "Konvektion"), tr("Radiation", "Strahlung"))
    colors = (PASTEL_RED, PASTEL_CYAN, PASTEL_YELLOW)
    strip = VGroup(*[
        chip(n, c if active == i else P_PRIMARY, font_size=LABEL_FONT_SIZE)
        for i, (n, c) in enumerate(zip(names, colors))
    ]).arrange(RIGHT, buff=0.5)
    strip.move_to(np.array([-1.3, -2.16, 0.0]))
    if active is not None:
        for i, boxed in enumerate(strip):
            if i != active:
                boxed[0].set_stroke(opacity=0.35)
                boxed[1].set_fill(opacity=0.35)
    return strip
#endregion


#region Typeset symbols
def _dtheta_src(kelvin: float) -> str:
    """🔺 LaTeX source of the driving temperature difference."""
    return rf"\Delta\theta = {label_number(kelvin)}\,\mathrm{{K}}"


def _dtheta_label(kelvin: float):
    """🔤 Typeset Δθ label for the section's centre slot."""
    return math_label(_dtheta_src(kelvin), size=BODY_FONT_SIZE, color=PASTEL_YELLOW)


def _q_token(sub: str, color: str):
    """🔣 Typeset heat-flow symbol Q̇ with an upright mechanism index (k conduction, c convection, r radiation)."""
    return math_label(rf"\dot{{Q}}_{{\mathrm{{{sub}}}}}", size=FORMULA_FONT_SIZE, color=color)


UNIT_R = r"\frac{\mathrm{m^{2}\,K}}{\mathrm{W}}"
UNIT_U = r"\frac{\mathrm{W}}{\mathrm{m^{2}\,K}}"
UNIT_LAM = r"\frac{\mathrm{W}}{\mathrm{m\,K}}"
#endregion

#region Live readouts
_cache = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🗃️cache.🐍️")
_READOUT_CACHE = _cache.BoundedCache("heating.readout", max_entries=256, max_bytes=16 << 20, sizeof=_cache.mobject_bytes)


def _live(fn, at, *, size=None, color=PASTEL_WHITE, edge="left", gate=None):
    """📟 ``math_readout`` that reuses the typeset box while ``fn()`` returns the same source; ``gate`` (a 0–1 tracker) fades it.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.mobject_update_utils.html
    """
    def build():
        source = fn()
        label = _READOUT_CACHE.get_or_build(_cache.scoped_key("heating.readout", source, size, color), lambda: math_label(source, size=size, color=color))
        shown = place_math(label.copy(), np.array(at() if callable(at) else at, dtype=float), edge)
        return shown if gate is None else shown.set_opacity(float(gate.get_value()))

    return always_redraw(build)
#endregion


#region Shared glyphs
def _flow_arrow(start, end, color, width=4):
    """➡️ Plain directed heat arrow."""
    return Arrow(
        np.array(start, dtype=float), np.array(end, dtype=float),
        buff=0, color=color, stroke_width=width, max_tip_length_to_length_ratio=0.22,
    )


def _layer(width, height, color, opacity, label, *, center=ORIGIN, font_size=LABEL_FONT_SIZE, kind=None, per_metre=1.0):
    """🧅 One construction layer — the unit R_T is summed over. No inline tag:

    columns as thin as 0.26 units (an outer render coat) can never fit a
    readable label under themselves without it overlapping the next column;
    see ``_layer_tag`` for a name pulled out on a leader line instead.
    """
    layer = Rectangle(
        width=width, height=height, color=color, stroke_width=2,
        fill_color=color, fill_opacity=opacity,
    ).move_to(center)
    if kind:
        layer.add(_manim_module.layer_texture(kind, (layer.get_left()[0], layer.get_right()[0], layer.get_bottom()[1], layer.get_top()[1]), per_metre, color))
    return layer


def _layer_tag(layer, name, color, *, above: bool, reach: float = 0.55, dx: float = 0.0):
    """🏷️ A layer's name and thickness on a leader line from its outer edge, above or below the wall section, in the layer's own colour."""
    from manim import DOWN, UP, Line

    edge = layer.get_top() if above else layer.get_bottom()
    anchor = edge + (UP if above else DOWN) * reach + np.array([dx, 0.0, 0.0])
    leader = Line(edge, anchor, color=color, stroke_width=1.6, stroke_opacity=0.8)
    text = Text(name, font_size=LABEL_FONT_SIZE, color=color)
    text.next_to(anchor, UP if above else DOWN, buff=0.08)
    return VGroup(leader, text)


DIN_REF_MAX_WIDTH = 6.4


def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the same empty top-right corner.

    Every section of Module 1 names the norm it is built on (mostly
    DIN EN ISO 6946 for building-component heat transfer; DIN EN 12831-1 where
    the beat is really about the heating load). Dim so it reads as a footnote,
    never competing with the diagram.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    if ref.width > DIN_REF_MAX_WIDTH:
        ref.scale(DIN_REF_MAX_WIDTH / ref.width)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Beat1 – Heat crosses from warm to cold, and only that way
class Beat1_DreiWegeDerWaerme(Scene):
    NARRATION = [
        ("intro",
         "Before we calculate how much heat a building loses, we need to see how heat moves at all.",
         "Bevor wir berechnen, wie viel Wärme ein Gebäude verliert, sehen wir uns an, wie Wärme sich überhaupt bewegt."),
        ("setup",
         "Here is the whole problem in one picture: a heated room at twenty degrees, our example winter day at zero degrees, and the exterior wall in between.",
         "Das ganze Problem in einem Bild: ein beheizter Raum bei zwanzig Grad, unser Beispiel-Wintertag bei null Grad — dazwischen die Außenwand."),
        ("driver",
         r"That temperature difference $\Delta\theta = 20\,\mathrm{K}$, indoors minus outdoors, is the only driver. No difference, no heat flow.",
         r"Diese Temperaturdifferenz $\Delta\theta = 20\,\mathrm{K}$, innen minus außen, ist der einzige Antrieb. Kein Unterschied, kein Wärmestrom."),
        ("direction",
         "Energy always crosses from warm toward cold. The wall warms on the inside and stays cold on the outside, and the gap closes a little.",
         "Energie wandert immer von warm nach kalt. Die Wand wird innen warm und bleibt außen kalt — der Unterschied wird etwas kleiner."),
        ("never",
         "Never the other way on its own: the second law of thermodynamics — which is why a building has to be heated.",
         "Von allein nie umgekehrt: der zweite Hauptsatz der Thermodynamik — darum muss ein Gebäude beheizt werden."),
        ("three",
         "Heat makes that crossing in exactly three ways, and the whole module is built on them.",
         "Wärme macht diesen Übergang auf genau drei Wegen — auf ihnen baut das ganze Modul auf."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Section 1.1 — How heat moves", "Abschnitt 1.1 — Wie Wärme sich bewegt"))
        din = _din_ref(tr("2nd law of thermodynamics", "2. Hauptsatz der Thermodynamik"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        stage = _stage()
        p = stage["p"]
        ti_cool = Text(tr("inside 19 °C", "innen 19 °C"), font_size=BODY_FONT_SIZE, color=PASTEL_ORANGE).move_to(stage["ti"])
        te_warm = Text(tr("outside 1 °C", "außen 1 °C"), font_size=BODY_FONT_SIZE, color=PASTEL_BLUE).move_to(stage["te"])
        dt = ValueTracker(0.0)
        haze_levels = [(m, m.get_fill_opacity()) for m in stage["haze"]]
        stage["haze"].set_opacity(0.0)
        stage["haze"].add_updater(lambda _g: [m.set_fill(opacity=o * min(1.0, dt.get_value() / (THETA_I - THETA_E))) for m, o in haze_levels])
        ramp = lambda v: interpolate_color(ManimColor(PASTEL_BLUE), ManimColor(PASTEL_ORANGE), v)
        level_in, level_out, thermo_gate = ValueTracker(THETA_I / 25), ValueTracker(THETA_E / 25), ValueTracker(0.0)
        thermo_in = thermometer_glyph(p(-1.45, -0.16), height=0.95, ramp=ramp, tracker=level_in, gate=thermo_gate)
        thermo_out = thermometer_glyph(p(2.35, -0.16), height=0.95, ramp=ramp, tracker=level_out, gate=thermo_gate)
        dth_live = _live(
            lambda: _dtheta_src(dt.get_value()),
            np.array([stage["wall"]["core"].get_center()[0], stage["ti"].get_bottom()[1], 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="center",
        )
        heat_lanes = [stage["fit"](_path([(-3.75, y), (4.6, y)])) for y in (-0.85, -0.3, 0.8, 1.35)]
        heat_guides = flow_guides(heat_lanes, HOT, opacity=0.18)
        reverse = _flow_arrow(p(2.8, 0.25), p(-2.4, 0.25), PASTEL_BLUE)
        no_mark = VGroup(
            Circle(radius=0.37, color=PASTEL_RED, stroke_width=5),
            Line(UP * 0.26 + LEFT * 0.26, DOWN * 0.26 + RIGHT * 0.26, color=PASTEL_RED, stroke_width=5),
        ).move_to(p(0.0, 0.25))
        routes = _route_strip()
        law = chip(tr("The second law of thermodynamics", "Der zweite Hauptsatz der Thermodynamik"),
                   PASTEL_YELLOW, font_size=LABEL_FONT_SIZE).move_to(routes)

        def heat(rt):
            return [flow_animation([(heat_lanes, HOT, PASTEL_BLUE)], waves=4, radius=0.07, cycles=rt / 2.6),
                    *_warmth(stage, rt)]

        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "setup"))
        _show_stage(self, stage)
        self.add(thermo_in["column"], thermo_out["column"])
        self.play(FadeIn(thermo_in["group"]), FadeIn(thermo_out["group"]), thermo_gate.animate.set_value(1.0), *_warmth(stage, 0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "setup", during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "driver"))
        self.add(dth_live)
        self.play(dt.animate.set_value(THETA_I - THETA_E), *_warmth(stage, 0.8), run_time=0.8)
        self.play(Indicate(dth_live, color=PASTEL_YELLOW, scale_factor=1.2), *_warmth(stage, 0.9), run_time=0.9)
        hold_for(self, self.NARRATION, "driver", during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "direction"))
        self.play(Create(heat_guides), *_warmth(stage, 0.6), run_time=0.6)
        self.play(*heat(3.2), _tint_wall(stage), run_time=3.2)
        self.play(*heat(2.4), morphs.transition("heating.fundamentals.direction.indoor-readout", source=stage["ti"], target=ti_cool), morphs.transition("heating.fundamentals.direction.outdoor-readout", source=stage["te"], target=te_warm),
                  dt.animate.set_value(18), level_in.animate.set_value(19 / 25), level_out.animate.set_value(1 / 25), run_time=2.4)
        hold_for(self, self.NARRATION, "direction", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "never"))
        self.play(GrowArrow(reverse), *heat(0.8), run_time=0.8)
        self.play(Create(no_mark), reverse.animate.set_stroke(color=PASTEL_WHITE, opacity=0.22), FadeIn(law), *heat(0.7),
                  run_time=0.7)
        hold_for(self, self.NARRATION, "never", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "three"))
        self.play(FadeOut(reverse), FadeOut(no_mark), FadeOut(law), *heat(0.5), run_time=0.5)
        self.play(LaggedStart(*[FadeIn(c, shift=UP * 0.14) for c in routes], lag_ratio=0.22), *heat(1.4),
                  run_time=1.4)
        hold_for(self, self.NARRATION, "three", during=heat)

        stage["haze"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Conduction: a magnifier on the brick, particles pass the vibration on
LENS_C = (0.0, 0.25)
LENS_R = 1.5
LENS_WALL = 0.95


def _smoothstep(u):
    """〽️ Smooth 0→1 ramp."""
    u = float(np.clip(u, 0.0, 1.0))
    return u * u * (3.0 - 2.0 * u)


def _lens(stage):
    """🔍 Magnifier on the wall: air | brick lattice | air, clipped to the lens circle."""
    c = stage["p"](*LENS_C)
    r = LENS_R * stage["s"]
    w = LENS_WALL * stage["s"]
    disc = Circle(radius=r, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(c)

    def band(x0, x1, color, opacity):
        rect = Rectangle(width=x1 - x0, height=2 * r + 0.2).move_to(c + np.array([(x0 + x1) / 2, 0.0, 0.0]))
        return Intersection(disc.copy(), rect, stroke_width=0, fill_color=color, fill_opacity=opacity)

    solid_color = semio_color("dark-5-7")
    bands = VGroup(band(-r, -w, P_DEEP_DARK, 0.0), band(-w, w, solid_color, 1.0), band(w, r, P_DEEP_DARK, 0.0))
    rim = Circle(radius=r, color=semio_color("light-gray"), stroke_width=7).move_to(c)
    tip = c + r * np.array([np.cos(-0.87), np.sin(-0.87), 0.0])
    handle = Line(tip, tip + 0.75 * np.array([np.cos(-0.87), np.sin(-0.87), 0.0]), color=semio_color("light-gray"), stroke_width=12)
    return {"disc": disc, "bands": bands, "rim": rim, "handle": handle, "c": c, "r": r, "w": w,
            "group": VGroup(disc, bands, rim, handle)}


def _lattice(lens, *, seed: int = 4):
    """⚛️ Bonded particles inside the brick plus free air particles on both sides of the lens."""
    c, r, w = lens["c"], lens["r"], lens["w"]
    xs = np.linspace(-0.80 * w / LENS_WALL, 0.80 * w / LENS_WALL, 6)
    ys = np.arange(-1.2, 1.21, 0.3) * r / LENS_R
    homes, index = [], {}
    for j, y in enumerate(ys):
        for i, x in enumerate(xs):
            if np.hypot(x, y) < r - 0.2:
                index[(i, j)] = len(homes)
                homes.append((c + np.array([x, y, 0.0]), (x - xs[0]) / (xs[-1] - xs[0])))
    pairs = [(index[a], index[b]) for a in index for b in ((a[0] + 1, a[1]), (a[0], a[1] + 1)) if b in index]
    dots = VGroup(*[Dot(h, radius=0.065, color=PASTEL_BLUE) for h, _xn in homes])
    bond_color = semio_color("gray-600")
    bonds = VGroup(*[Line(homes[a][0], homes[b][0], color=bond_color, stroke_width=1.6, stroke_opacity=0.55)
                     for a, b in pairs])
    rng = np.random.default_rng(seed)
    air = []
    for side in (-1, 1):
        while sum(1 for a in air if a[1] == side) < 7:
            x = side * float(rng.uniform(w + 0.12, r - 0.12))
            y = float(rng.uniform(-r + 0.2, r - 0.2))
            if np.hypot(x, y) < r - 0.15:
                air.append((c + np.array([x, y, 0.0]), side, float(rng.uniform(0, TAU))))
    air_dots = VGroup(*[Dot(h, radius=0.05, color=HOT if side < 0 else PASTEL_BLUE) for h, side, _ph in air])
    phases = rng.uniform(0, TAU, size=len(homes))
    return {"homes": homes, "pairs": pairs, "dots": dots, "bonds": bonds, "air": air, "air_dots": air_dots,
            "phases": phases, "index": index, "group": VGroup(bonds, dots, air_dots)}


class Beat2_Waermeleitung(Scene):
    NARRATION = [
        ("label",
         "The first way is conduction, and it happens inside the solid masonry itself.",
         "Der erste Weg ist die Wärmeleitung — sie passiert im festen Mauerwerk selbst."),
        ("lattice",
         "Under the magnifier the brick is a lattice of particles, each one bound to its place.",
         "Unter der Lupe ist der Ziegel ein Gitter aus Teilchen, jedes fest an seinen Platz gebunden."),
        ("relay",
         "The warm side makes them vibrate harder, and each one knocks its neighbour into motion. The energy travels along the chain.",
         "Die warme Seite lässt sie stärker schwingen, und jedes stößt seinen Nachbarn an. Die Energie wandert die Kette entlang."),
        ("stayput",
         "But watch one particle: it never leaves its place. Only the energy moves through the wall, not the material.",
         "Aber sehen Sie ein Teilchen an: es verlässt seinen Platz nie. Nur die Energie wandert durch die Wand, nicht das Material."),
        ("symbol",
         r"That heat flow through the solid is called $\dot{Q}_{\mathrm{k}}$.",
         r"Diesen Wärmestrom durch den Feststoff nennen wir $\dot{Q}_{\mathrm{k}}$."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Conduction — energy without material transport", "Wärmeleitung — Energie ohne Materialtransport"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)

        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=0)
        lens = _lens(stage)
        lat = _lattice(lens)
        marker = DashedVMobject(Circle(radius=0.32, color=semio_color("light-gray"), stroke_width=3).move_to(lens["c"]), num_dashes=16)
        lane = _path([(-1.25, 2.44), (1.25, 2.44)])
        energy = flow_guides([lane], HOT, opacity=0.45, width=3.0)
        energy_tag = Text(tr("Energy", "Energie"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).next_to(energy, LEFT, buff=0.2)
        lane_k = _path([(-0.55, 0.25), (0.55, 0.25)])
        energy_k = flow_guides([lane_k], HOT, opacity=0.45, width=3.0)

        def flow(rt, track=lane):
            return [flow_animation([([track], HOT, PASTEL_BLUE)], waves=3, radius=0.07, cycles=rt / 1.4)]

        clock = _clock.scene_timer()
        front = ValueTracker(0.0)
        cold, hot = ManimColor(PASTEL_BLUE), ManimColor(HOT)

        def temp(xn):
            return (1.0 - 0.85 * xn) * _smoothstep((front.get_value() - xn) / 0.3)

        def jiggle(group):
            t = clock.get_value()
            for dot, (home, xn), ph in zip(lat["dots"], lat["homes"], lat["phases"]):
                tk = temp(xn)
                amp, om = 0.012 + 0.06 * tk, 8.0 + 16.0 * tk
                dot.move_to(home + amp * np.array([np.sin(om * t + ph), np.cos(1.3 * om * t + 0.7 * ph), 0.0]))
                dot.set_fill(interpolate_color(cold, hot, tk), opacity=1.0)
            for line, (a, b) in zip(lat["bonds"], lat["pairs"]):
                line.put_start_and_end_on(lat["dots"][a].get_center(), lat["dots"][b].get_center())
            for dot, (home, side, ph) in zip(lat["air_dots"], lat["air"]):
                amp, om = (0.12, 11.0) if side < 0 else (0.05, 5.0)
                dot.move_to(home + amp * np.array([np.sin(om * t + ph), np.cos(0.8 * om * t + 2 * ph), 0.0]))

        profile = _wall_profile(WALL_1960, THETA_I, THETA_E)
        surface_in = Text(tr("surface\n", "Oberfläche\n") + f"{profile[1]:.1f} °C".replace(".", tr(".", ",")), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE,
                          line_spacing=0.7).move_to(p(-2.45, 0.25))
        surface_out = Text(tr("surface\n", "Oberfläche\n") + f"{profile[-2]:.1f} °C".replace(".", tr(".", ",")), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE,
                           line_spacing=0.7).move_to(p(2.45, 0.25))
        half = 0.8 * lens["w"] / LENS_WALL
        sweep = Rectangle(width=0.6 * half, height=2.4 * lens["r"] / LENS_R, stroke_width=0, fill_color=PASTEL_YELLOW, fill_opacity=0.0)

        def advance(band):
            xn = float(np.clip(front.get_value() - 0.15, 0.0, 1.0))
            live = min(1.0, 4 * front.get_value()) * float(np.clip((1.35 - front.get_value()) / 0.15, 0.0, 1.0))
            band.move_to(np.array([lens["c"][0] - half + 2 * half * xn, lens["c"][1], 0.0]))
            band.set_fill(opacity=0.2 * live)

        sweep.add_updater(advance)
        watched = lat["index"][(1, len({k[1] for k in lat["index"]}) // 2)]
        home_w = lat["homes"][watched][0]
        watch_ring = Circle(radius=0.15, color=PASTEL_GREEN, stroke_width=2.5).move_to(home_w)
        watch_tag = Text(tr("stays in place", "bleibt am Platz"), font_size=LABEL_FONT_SIZE, color=PASTEL_GREEN).move_to(p(-2.75, 1.35))
        watch_lead = Line(watch_tag.get_right() + RIGHT * 0.08, watch_ring.get_left(), color=PASTEL_GREEN,
                          stroke_width=1.4, stroke_opacity=0.7)

        _show_stage(self, stage, run_time=1.2)
        self.play(FadeIn(routes), Create(marker), *_warmth(stage, 0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.8,
                 during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lattice"))
        self.add(clock)
        self.play(morphs.transition("heating.fundamentals.lattice.marker-to-lens", source=marker, target=lens["rim"]), FadeIn(lens["disc"]), FadeIn(lens["bands"]),
                  FadeIn(lens["handle"]), run_time=1.0)
        lat["group"].add_updater(jiggle)
        self.play(FadeIn(lat["group"]), run_time=0.8)
        hold_for(self, self.NARRATION, "lattice")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "relay"))
        self.play(Create(energy), FadeIn(energy_tag), run_time=0.6)
        self.add(sweep)
        self.play(FadeIn(surface_in), FadeIn(surface_out), run_time=0.4)
        self.play(front.animate.set_value(1.35), _tint_wall(stage), *flow(3.6), run_time=3.6, rate_func=linear)
        hold_for(self, self.NARRATION, "relay", during=flow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "stayput"))
        self.play(Create(watch_ring), FadeIn(watch_tag), Create(watch_lead), *flow(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "stayput", during=flow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "symbol"))
        lat["group"].clear_updaters()
        sweep.clear_updaters()
        token = _q_token("k", PASTEL_RED).move_to(p(-1.5, 0.25))
        self.remove(sweep)
        self.play(FadeOut(surface_in), FadeOut(surface_out), FadeOut(watch_ring), FadeOut(watch_tag), FadeOut(watch_lead), FadeOut(energy_tag),
                  FadeOut(lens["group"]), morphs.transition("heating.fundamentals.symbol.lattice-to-k", source=lat["group"], target=token),
                  morphs.transition("heating.fundamentals.symbol.energy-to-k-label", source=energy, target=energy_k), run_time=1.4)
        self.play(*flow(0.8, lane_k), run_time=0.8)
        hold_for(self, self.NARRATION, "symbol", during=lambda rt: flow(rt, lane_k))

        clock.clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Convection: the room air loop carries the heat from the radiator to the cold wall
class Beat3_Konvektion(Scene):
    NARRATION = [
        ("label",
         "The second way is convection: moving air carries the heat with it.",
         "Der zweite Weg ist die Konvektion: bewegte Luft trägt die Wärme mit sich."),
        ("heater",
         "At the radiator the air warms, becomes lighter and rises. Under the ceiling it flows toward the outer wall.",
         "Am Heizkörper erwärmt sich die Luft, wird leichter und steigt auf. Unter der Decke strömt sie zur Außenwand."),
        ("wall",
         "At the cold outer wall the air hands over its heat, becomes heavier and sinks.",
         "An der kalten Außenwand gibt die Luft ihre Wärme ab, wird schwerer und sinkt."),
        ("floor",
         "Along the floor it flows back to the radiator — a closed loop that keeps carrying heat to the wall.",
         "Am Boden strömt sie zurück zum Heizkörper — eine geschlossene Walze, die laufend Wärme an die Wand trägt."),
        ("symbol",
         r"Heat carried by moving air is $\dot{Q}_{\mathrm{c}}$. Exchanging room air with outdoor air is ventilation — that is the Ventilation video.",
         r"Wärme, die bewegte Luft trägt, nennen wir $\dot{Q}_{\mathrm{c}}$. Den Luftaustausch mit außen zeigt das Lüftungsvideo."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Convection — moving air carries the heat", "Konvektion — bewegte Luft trägt die Wärme"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)

        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=1)
        clock = _clock.scene_timer()
        gate, reach = ValueTracker(0.0), ValueTracker(0.0)
        rise = stage["fit"](_path([*RISE_PTS, (-1.45, 1.47)]))
        loop, loop_color = _loop(stage)
        inner, _ = _loop(stage, LOOP_INNER)
        ts = _loop_knots(_loop_points())
        rise_guide = flow_guides([rise], HOT, opacity=0.25, visible=False)
        loop_guide = loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, opacity=0.0).set_fill(opacity=0)
        lines = VGroup(_streamline(loop, loop_color), _streamline(inner, loop_color))
        heads = VGroup(_loop_arrows(loop, loop_color, ARROW_TS), _loop_arrows(inner, loop_color, ARROW_TS))
        _reveal(lines, reach, 0.34)
        _reveal(heads, reach, 0.85)
        streams = VGroup(_stream(loop, loop_color, clock, gate, n=18, period=7.0, reach=reach),
                         _stream(inner, loop_color, clock, gate, n=11, period=9.0, reach=reach))
        down = _downdraught(stage)
        panel = stage["radiator"][0]
        glow = RoundedRectangle(corner_radius=0.12, width=panel.width + 0.2, height=RADIATOR_PANEL_M * _ROOM_METRE * stage["s"] + 0.2,
                                stroke_width=0, fill_color=PASTEL_RED, fill_opacity=0.3).move_to(
            np.array([panel.get_center()[0], panel.get_top()[1] - RADIATOR_PANEL_M * _ROOM_METRE * stage["s"] / 2, 0.0])).set_z_index(-1)
        warm_tag = Text(tr("warm, light", "warm, leicht"), font_size=LABEL_FONT_SIZE, color=HOT).move_to(p(-3.0, 0.55))
        cold_tag = Text(tr("cold, heavy", "kalt, schwer"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(p(-2.2, -0.2))
        card_gate = ValueTracker(0.0)
        parcel = _parcel(stage, loop, loop_color, _parcel_progress(reach, clock, 7.0), card_gate)
        down.set_opacity(0.0)

        _show_stage(self, stage, run_time=1.2)
        self.add(clock, lines, heads, streams, parcel["lives"])
        self.play(FadeIn(routes), *_warmth(stage, 0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.6,
                 during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "heater"))
        self.add(parcel["marker"], parcel["card"])
        self.play(FadeIn(glow), FadeIn(warm_tag), Create(rise_guide), gate.animate.set_value(1.0), card_gate.animate.set_value(1.0), run_time=0.6)
        self.play(reach.animate.set_value(ts[1] + 0.02), *_warmth(stage, 4.0), run_time=4.0, rate_func=linear)
        hold_for(self, self.NARRATION, "heater", during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wall"))
        self.play(morphs.transition("heating.fundamentals.wall.rise-to-loop", source=rise_guide, target=loop_guide), FadeIn(cold_tag),
                  down.animate.set_opacity(1.0), reach.animate.set_value(ts[1] + 0.12), run_time=0.8)
        self.play(reach.animate.set_value(ts[2] + 0.02), *_warmth(stage, 4.5), run_time=4.5, rate_func=linear)
        hold_for(self, self.NARRATION, "wall", during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "floor"))
        self.play(reach.animate.set_value(1.06), *_warmth(stage, 4.0), run_time=4.0, rate_func=linear)
        hold_for(self, self.NARRATION, "floor", during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "symbol"))
        token = _q_token("c", PASTEL_CYAN).move_to(p(-2.8, 0.3))
        self.play(morphs.transition("heating.fundamentals.symbol.loop-to-c", source=loop_guide, target=token), FadeOut(warm_tag), FadeOut(cold_tag), FadeOut(glow),
                  card_gate.animate.set_value(0.0), down.animate.set_opacity(0.0), *_warmth(stage, 1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "symbol", during=lambda rt: _warmth(stage, rt))

        for mob in (streams, lines, heads, parcel["marker"], parcel["card"]):
            mob.clear_updaters()
        clock.clear_updaters()

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 – Radiation: surface to surface, with or without air
def _room_air(stage, n: int = 30, seed: int = 9):
    """💨 Free air particles drifting in the room, kept clear of the radiator, the occupant and the rays' labels."""
    rng = np.random.default_rng(seed)
    x0, y0, x1, y1 = RADIATOR
    pts = []
    while len(pts) < n:
        x, y = float(rng.uniform(ROOM_X0 + 0.2, WALL_X0 - 0.15)), float(rng.uniform(FLOOR_Y + 0.15, CEIL_Y - 0.15))
        if x0 - 0.15 < x < x1 + 0.15 and y < y1 + 0.15:
            continue
        if abs(x - OCCUPANT_X) < 0.5 and y < 0.45:
            continue
        if abs(x - (-3.0)) < 1.05 and abs(y - 0.95) < 0.4:
            continue
        pts.append((x, y))
    dots = VGroup(*[Dot(stage["p"](x, y), radius=0.035, color=semio_color("light-5-9"), fill_opacity=0.85) for x, y in pts])
    homes = [d.get_center() for d in dots]
    phases = rng.uniform(0, TAU, size=(n, 2))
    clock = _clock.scene_timer()

    def drift(group):
        t = clock.get_value()
        for d, h, (a, b) in zip(group, homes, phases):
            d.move_to(h + 0.07 * np.array([np.sin(2.3 * t + a), np.cos(1.9 * t + b), 0.0]))

    dots.add_updater(drift)
    return dots, clock


SPECTRUM_RAINBOW = (PASTEL_PURPLE, PASTEL_BLUE, PASTEL_CYAN, PASTEL_GREEN, PASTEL_YELLOW, PASTEL_ORANGE, PASTEL_RED)
PLANCK_C2_MK = 1.438776877e-2
SUN_K, ROOM_K = 5800.0, 293.15


def _planck(um, kelvin: float):
    """☀️ Spectral radiance of a black body at ``kelvin``, up to a constant factor, at wavelengths ``um`` in µm: λ⁻⁵ / (exp(c₂ / λT) − 1); its peak sits at b / T (Wien).

    https://en.wikipedia.org/wiki/Planck%27s_law
    """
    metres = np.asarray(um, dtype=float) * 1e-6
    return metres ** -5 / np.expm1(PLANCK_C2_MK / (metres * kelvin))


def _planck_unit(kelvin: float, um):
    """📈 The black-body curve of ``kelvin`` at wavelengths ``um``, scaled to its own maximum of 1."""
    grid = np.geomspace(0.1, 200.0, 4000)
    return _planck(um, kelvin) / _planck(grid, kelvin).max()


def _planck_mark(kelvin: float, x_of, base_y: float, height: float, color: str, name: str, peak_text: str):
    """🌈 One black-body curve with its area, its Wien maximum dropped to the wavelength axis and a name tag above the peak."""
    um = np.geomspace(0.2, 50.0, 220)
    values = _planck_unit(kelvin, um)
    points = [np.array([x_of(u), base_y + height * v, 0.0]) for u, v in zip(um, values)]
    curve = VMobject(color=color, stroke_width=3.4).set_points_smoothly(points)
    fill = VMobject(stroke_width=0, fill_color=color, fill_opacity=0.2).set_points_as_corners(
        [np.array([x_of(um[0]), base_y, 0.0]), *points, np.array([x_of(um[-1]), base_y, 0.0])])
    top = np.array([x_of(2.897771955e3 / kelvin), base_y + height, 0.0])
    drop = DashedLine(top, np.array([top[0], base_y, 0.0]), color=color, stroke_width=2.0, dash_length=0.1).set_stroke(opacity=0.8)
    note = VGroup(Text(name, font_size=LABEL_FONT_SIZE, color=color),
                  Text(peak_text, font_size=LABEL_FONT_SIZE - 3, color=color)).arrange(DOWN, buff=0.05).move_to(top + UP * 0.42)
    mark = VGroup(fill, curve, drop, note)
    mark.curve, mark.fill, mark.drop, mark.note = curve, fill, drop, note
    return mark


def _spectrum():
    """🌈 Wavelength strip from UV over visible light to infrared with the two black-body curves on it: the sun peaks at 0.5 µm, room surfaces at 9.9 µm.

    https://en.wikipedia.org/wiki/Wien%27s_displacement_law
    """
    x0, x1, y, h = -4.4, 4.4, -0.2, 0.38
    lo, span = -0.7, 2.4

    def X(um):
        return x0 + (np.log10(um) - lo) / span * (x1 - x0)

    def band(a, b, color, opacity):
        return _box(X(a), y, X(b), y + h, stroke_width=0, fill_color=color, fill_opacity=opacity)

    visible_edges = np.geomspace(0.38, 0.78, len(SPECTRUM_RAINBOW) + 1)
    ir_edges = np.geomspace(0.78, 50.0, 7)
    bands = VGroup(
        band(0.2, 0.38, PASTEL_PURPLE, 0.28),
        *[band(visible_edges[k], visible_edges[k + 1], SPECTRUM_RAINBOW[k], 0.9) for k in range(len(SPECTRUM_RAINBOW))],
        *[band(ir_edges[k], ir_edges[k + 1], PASTEL_RED, 0.6 - 0.07 * k) for k in range(6)],
    )
    ticks = VGroup(*[
        VGroup(Line(np.array([X(um), y, 0.0]), np.array([X(um), y - 0.09, 0.0]), color=P_PRIMARY, stroke_width=1.6),
               math_label(label_number(um, 1 if um < 1 else 0), np.array([X(um), y - 0.55, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY))
        for um in (0.2, 1.0, 10.0, 50.0)
    ])
    names = VGroup(
        Text("UV", font_size=LABEL_FONT_SIZE, color=PASTEL_PURPLE).move_to(np.array([X(0.26), y + h + 0.28, 0.0])),
        Text(tr("visible light", "sichtbares Licht"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([X(0.7), y + h + 0.28, 0.0])),
        Text(tr("infrared = thermal radiation", "Infrarot = Wärmestrahlung"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([X(6.0), y + h + 0.28, 0.0])),
    )
    axis = math_label(tr(r"\text{wavelength}\;\lambda\;\text{in}\;\mu\mathrm{m}\quad(\text{electromagnetic waves})",
                         r"\text{Wellenlänge}\;\lambda\;\text{in}\;\mu\mathrm{m}\quad(\text{elektromagnetische Wellen})"),
                      np.array([0.0, y - 1.0, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY)
    heading = Text(tr("Light and heat are the same kind of wave", "Licht und Wärmestrahlung sind dieselbe Wellenart"),
                   font_size=BODY_FONT_SIZE, color=PASTEL_YELLOW).move_to(np.array([0.0, y + 2.9, 0.0]))
    marks = VGroup(
        _planck_mark(SUN_K, X, y + h + 0.55, 1.0, PASTEL_YELLOW, tr("Sun (5800 K): short-wave", "Sonne (5800 K): kurzwellig"),
                     tr("maximum at 0.5 µm", "Maximum bei 0,5 µm")),
        _planck_mark(ROOM_K, X, y + h + 0.55, 1.0, PASTEL_ORANGE, tr("Room surfaces (20 °C): long-wave", "Raumflächen (20 °C): langwellig"),
                     tr("maximum at 9.9 µm", "Maximum bei 9,9 µm")),
    )
    panel = RoundedRectangle(corner_radius=0.15, width=10.6, height=4.5, stroke_color=P_PRIMARY, stroke_width=1.6,
                             fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([0.0, y + 1.0, 0.0]))
    base = VGroup(bands, ticks, names, axis, heading)
    for m in (panel, base, marks):
        m.set_z_index(901)
    panel.set_z_index(900)
    return {"panel": panel, "base": base, "marks": marks, "group": VGroup(panel, base, marks)}


class Beat4_Strahlung(Scene):
    NARRATION = [
        ("label",
         "The third way is radiation, and it is the odd one out.",
         "Der dritte Weg ist die Strahlung — und sie fällt aus der Reihe."),
        ("waves",
         "Every warm surface emits invisible infrared radiation: the radiator to the wall, the outer wall to the cold night sky.",
         "Jede warme Oberfläche sendet unsichtbare Infrarotstrahlung aus: der Heizkörper an die Wand, die Außenwand an den Nachthimmel."),
        ("light",
         "Thermal radiation is an electromagnetic wave, just like light — only with a longer wavelength: infrared.",
         "Wärmestrahlung ist eine elektromagnetische Welle wie das Licht — nur mit größerer Wellenlänge: Infrarot."),
        ("short",
         "The hot sun radiates short-wave, our room surfaces radiate long-wave.",
         "Die heiße Sonne strahlt kurzwellig, unsere Raumflächen strahlen langwellig."),
        ("vacuum",
         "Now take the air away in thought. Without air there is no convection.",
         "Nehmen wir gedanklich die Luft weg: ohne Luft gibt es keine Konvektion mehr."),
        ("still",
         "The radiation still arrives — it needs no medium. That is how the sun's heat crosses empty space to reach us.",
         "Die Strahlung kommt trotzdem an — sie braucht kein Medium. So erreicht uns auch die Sonnenwärme durch das leere Weltall."),
        ("symbol",
         r"This heat flow is $\dot{Q}_{\mathrm{r}}$.",
         r"Diesen Wärmestrom nennen wir $\dot{Q}_{\mathrm{r}}$."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Radiation — needs no medium", "Strahlung — braucht kein Medium"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)

        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=2)
        air, air_clock = _room_air(stage)
        air_tag = Text(tr("Room air", "Raumluft"), font_size=LABEL_FONT_SIZE, color=semio_color("light-5-9")).move_to(p(-3.0, 0.95))
        inner = _ir_rays(stage, INNER_RAYS)
        outer = _ir_rays(stage, OUTER_RAYS)
        sky_tag = Text(tr("cold night sky", "kalter Nachthimmel"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(p(4.0, 1.7))
        loop, _ = _loop(stage)
        loop_guide = DashedVMobject(loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, opacity=0.5), num_dashes=46)
        no_air = Text(tr("no air,\nno convection", "ohne Luft\nkeine Konvektion"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED,
                      line_spacing=0.8).move_to(air_tag)
        no_mark = cross_mark(PASTEL_RED, size=0.16).move_to(p(-2.45, 1.52))
        both = INNER_RAYS + OUTER_RAYS

        def glow(rt, pairs=both, pulses=True):
            return _ir_glow(stage, pairs, rt, pulses=pulses)

        self.add(air_clock)
        _show_stage(self, stage, run_time=1.2)
        self.play(FadeIn(routes), FadeIn(air), FadeIn(air_tag), run_time=0.8)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.8,
                 during=lambda rt: glow(rt, INNER_RAYS, False))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "waves"))
        self.play(LaggedStart(*[Create(r) for r in inner], lag_ratio=0.15), *glow(1.2, INNER_RAYS, False), run_time=1.2)
        self.play(*glow(1.3, INNER_RAYS), _tint_wall(stage, 0.14), run_time=1.3)
        self.play(LaggedStart(*[Create(r) for r in outer], lag_ratio=0.15), FadeIn(sky_tag), *glow(1.2, INNER_RAYS),
                  run_time=1.2)
        self.play(*glow(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "waves", during=glow)

        spec = _spectrum()
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "light"))
        self.play(FadeIn(spec["panel"]), FadeIn(spec["base"]), run_time=1.2)
        hold_for(self, self.NARRATION, "light", used=1.2 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "short"))
        self.play(LaggedStart(*[AnimationGroup(Create(m.curve), FadeIn(m.fill), Create(m.drop), FadeIn(m.note, shift=DOWN * 0.1)) for m in spec["marks"]],
                              lag_ratio=0.5), run_time=1.4)
        hold_for(self, self.NARRATION, "short", used=1.4 + 0.35)
        self.play(FadeOut(spec["group"]), run_time=0.6)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vacuum"))
        self.play(Create(loop_guide), *glow(0.8, pulses=False), run_time=0.8)
        air.clear_updaters()
        self.play(LaggedStart(*[FadeOut(d, scale=0.3) for d in air], lag_ratio=0.03),
                  morphs.transition("heating.fundamentals.vacuum.air-tag-to-none", source=air_tag, target=no_air), *glow(1.6, pulses=False), run_time=1.6)
        self.play(Create(no_mark), loop_guide.animate.set_stroke(opacity=0.15), *glow(0.6, pulses=False), run_time=0.6)
        hold_for(self, self.NARRATION, "vacuum", during=lambda rt: glow(rt, pulses=False))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "still"))
        self.play(*glow(2.6), run_time=2.6)
        hold_for(self, self.NARRATION, "still", during=glow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "symbol"))
        token = _q_token("r", PASTEL_YELLOW).move_to(p(-3.0, 0.95))
        self.play(morphs.transition("heating.fundamentals.symbol.surfaces-to-r", source=VGroup(inner, outer), target=token),
                  FadeOut(loop_guide), FadeOut(no_mark), FadeOut(no_air), FadeOut(sky_tag),
                  *glow(1.2, pulses=False), run_time=1.2)
        hold_for(self, self.NARRATION, "symbol", during=lambda rt: glow(rt, pulses=False))
        air_clock.clear_updaters()

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 – The three ways in series through one wall
SUMMARY_SCALE = 0.86
ZONE_TAG_Y = CEIL_Y + ROOF + 0.2
CARD_BOX = (1.45, 6.62, -1.45, 2.52)
CARD_PER_M = 5.2
CARD_FILM_IN, CARD_FILM_OUT = 0.5, 0.3
CARD_ZERO_Y, CARD_PER_K = -0.30, 0.09
CARD_BAR_Y = (-1.00, -0.64)


def _card_x(layers):
    """📐 Left edges on the profile card: stub start, film start, wall face, every layer's outer face, film end, stub end — the air films get a fixed illustrative width."""
    x = [2.45, 2.85, 2.85 + CARD_FILM_IN]
    for layer in layers:
        x.append(x[-1] + layer[1] * CARD_PER_M)
    return [*x, x[-1] + CARD_FILM_OUT, x[-1] + CARD_FILM_OUT + 0.5]


def _card_nodes(layers):
    """📈 (x, θ) corners of the temperature profile on the card: flat in the air, a drop across each film, a kink at every layer boundary."""
    xs, thetas = _card_x(layers), _wall_profile(layers, THETA_I, THETA_E)
    nodes = [(xs[0], thetas[0]), (xs[1], thetas[0])]
    nodes += [(x, th) for x, th in zip(xs[2:-2], thetas[1:-1])]
    return [*nodes, (xs[-2], thetas[-1]), (xs[-1], thetas[-1])]


def _profile_card(stage):
    """📊 Zoom card beside the wall: the temperature profile through the 1960 wall at its own scale, layer bar underneath — the same heat flow q = Δθ / R_T crosses every station, so each layer drops by its share of R."""
    x0, x1, y0, y1 = CARD_BOX
    xs, thetas = _card_x(WALL_1960), _wall_profile(WALL_1960, THETA_I, THETA_E)
    y_of = lambda theta: CARD_ZERO_Y + CARD_PER_K * theta
    panel = RoundedRectangle(corner_radius=0.12, width=x1 - x0, height=y1 - y0, stroke_color=semio_color("gray"), stroke_width=1.6,
                             fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(np.array([(x0 + x1) / 2, (y0 + y1) / 2, 0.0]))
    wall_top, wall_bottom = stage["p"](WALL_X1, CEIL_Y + ROOF), stage["p"](WALL_X1, FLOOR_Y)
    zoom = VGroup(Line(wall_top, np.array([x0, y1 - 0.12, 0.0]), color=semio_color("gray"), stroke_width=1.4),
                  Line(wall_bottom, np.array([x0, y0 + 0.12, 0.0]), color=semio_color("gray"), stroke_width=1.4))
    title = Text(tr("Temperature profile in the wall", "Temperaturverlauf in der Wand"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(
        np.array([(x0 + x1) / 2, y1 - 0.27, 0.0]))
    u = 1.0 / sum(_wall_terms(WALL_1960))
    q = u * (THETA_I - THETA_E)
    flux = math_label(rf"q = U\,\Delta\theta = {label_number(u, 2)}\,{UNIT_U}\cdot {label_number(THETA_I - THETA_E)}\,\mathrm{{K}}"
                      rf" = {label_number(q, 1)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}",
                      np.array([(x0 + x1) / 2, y1 - 0.63, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_RED)
    grid = VGroup(*[Line(np.array([xs[0], y_of(k), 0.0]), np.array([xs[-1], y_of(k), 0.0]), color=P_PRIMARY, stroke_width=1.0, stroke_opacity=0.3)
                    for k in (0, 10, 20)])
    ticks = VGroup(*[math_label(label_text, np.array([xs[0] - 0.15, y_of(k), 0.0]), size=LABEL_FONT_SIZE - 3, color=P_PRIMARY, edge="right")
                     for k, label_text in ((0, "0"), (10, "10"), (20, r"20\,\mathrm{°C}"))])
    nodes = [np.array([x, y_of(th), 0.0]) for x, th in _card_nodes(WALL_1960)]
    profile = VMobject(color=PASTEL_WHITE, stroke_width=4)
    profile.set_points_as_corners(nodes)
    station = [1, 2, len(nodes) - 3, len(nodes) - 2]
    dots = VGroup(*[Dot(nodes[i], radius=0.065, color=PASTEL_YELLOW) for i in station])
    tagged = (1, 2)
    offsets = [np.array([-0.62, -0.22, 0.0]), np.array([0.62, 0.22, 0.0])]
    shown = [thetas[1], thetas[-2]]
    tags = VGroup(*[Text(f"{th:.1f} °C".replace(".", tr(".", ",")) if abs(th - round(th)) > 0.05 else f"{th:.0f} °C", font_size=LABEL_FONT_SIZE,
                         color=PASTEL_ORANGE if th > 10 else PASTEL_BLUE).move_to(nodes[station[i]] + off) for i, off, th in zip(tagged, offsets, shown)])
    by0, by1 = CARD_BAR_Y
    film = lambda xa, xb: _box(xa, by0, xb, by1, stroke_width=0, fill_color=PASTEL_GREEN, fill_opacity=0.5)
    cols = []
    for k, (_n, _d, _lam, color, kind) in enumerate(WALL_1960):
        col = _box(xs[2 + k], by0, xs[3 + k], by1, stroke_width=1.4, stroke_color=color, fill_color=color, fill_opacity=0.3)
        cols.append(col)
    bar = VGroup(film(xs[1], xs[2]), *cols, film(xs[-3], xs[-2]))
    films = VGroup(math_label(r"R_{\mathrm{si}}", np.array([(xs[1] + xs[2]) / 2, by0 - 0.24, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_GREEN),
                   math_label(r"R_{\mathrm{se}}", np.array([(xs[-3] + xs[-2]) / 2, by0 - 0.24, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_GREEN))
    names = VGroup(Text(tr("masonry", "Mauerwerk"), font_size=LABEL_FONT_SIZE - 3, color=BRICK).move_to(np.array([(xs[3] + xs[4]) / 2, (by0 + by1) / 2, 0.0])))
    frame = VGroup(panel, zoom, title, flux).set_z_index(900)
    axes = VGroup(grid, ticks, names).set_z_index(901)
    for mob in (profile, dots, tags, bar, films):
        mob.set_z_index(902)
    return {"frame": frame, "axes": axes, "bar": bar, "profile": profile, "dots": dots, "tags": tags, "films": films,
            "path": nodes, "group": VGroup(frame, axes, bar, profile, dots, tags, films)}

class Beat5_Zusammenfassung(Scene):
    NARRATION = [
        ("recap",
         "At a real exterior wall all three ways work together — one after another.",
         "An einer echten Außenwand arbeiten alle drei Wege zusammen — hintereinander."),
        ("sum",
         "Inside, convection and radiation bring the heat to the wall, the wall conducts it through, and outside wind and radiation carry it off.",
         "Innen bringen Konvektion und Strahlung die Wärme an die Wand, die Wand leitet sie durch, außen tragen Wind und Strahlung sie fort."),
        ("k", r"Inside the wall only conduction works: $\dot{Q}_{\mathrm{k}}$.", r"In der Wand wirkt nur die Leitung: $\dot{Q}_{\mathrm{k}}$."),
        ("c", r"At both surfaces moving air carries the heat: $\dot{Q}_{\mathrm{c}}$.", r"An beiden Oberflächen trägt bewegte Luft die Wärme: $\dot{Q}_{\mathrm{c}}$."),
        ("r", r"Next to it the surfaces radiate: $\dot{Q}_{\mathrm{r}}$.", r"Daneben strahlen die Oberflächen: $\dot{Q}_{\mathrm{r}}$."),
        ("profile",
         "The same heat flow passes every station. The temperature drops in steps: twenty, sixteen point three, one point one, zero degrees.",
         "Derselbe Wärmestrom läuft durch alle Stationen. Die Temperatur fällt in Stufen: 20, 16,3, 1,1 und 0 Grad."),
        ("standard",
         r"Heat transfer at the surface: $R_{\mathrm{si}}$ and $R_{\mathrm{se}}$ combine radiation and convection into one resistance.",
         r"Wärmeübergang: $R_{\mathrm{si}}$ und $R_{\mathrm{se}}$ fassen Strahlung und Konvektion zusammen."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Summary — three paths, one heat flow", "Zusammenfassung — drei Wege, ein Wärmestrom"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "recap"))
        self.play(FadeIn(caption), run_time=0.3)

        stage = _stage(scale=SUMMARY_SCALE)
        p = stage["p"]
        zone_tags = VGroup(
            Text(tr("Convection + radiation", "Konvektion + Strahlung"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(p(-3.5, ZONE_TAG_Y)),
            Text(tr("Conduction", "Leitung"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(p(0.0, ZONE_TAG_Y)),
            Text(tr("Convection + radiation", "Konvektion + Strahlung"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(p(3.5, ZONE_TAG_Y)),
        )
        loop, loop_color = _loop(stage)
        loop_guide = loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, opacity=0.0).set_fill(opacity=0)
        lanes = _wind(stage)
        wind_guides = flow_guides(lanes, PASTEL_CYAN, opacity=0.28, width=1.8, visible=False)
        inner = _ir_rays(stage, INNER_RAYS)
        outer = _ir_rays(stage, OUTER_RAYS)
        wall_lanes = _through(stage)
        through = flow_guides(wall_lanes, HOT, opacity=0.5, width=2.6)

        def heat(rt):
            return [_loop_flow(loop, loop_color, cycles=rt / 7.0, n=14),
                    flow_animation([(lanes, PASTEL_BLUE, PASTEL_PURPLE)], waves=6, radius=0.06, cycles=rt / 4.0),
                    flow_animation([(wall_lanes, HOT, PASTEL_BLUE)], waves=2, radius=0.06, cycles=rt / 1.6),
                    *_ir_glow(stage, INNER_RAYS + OUTER_RAYS, rt)]

        eq, eq_box, items = math_panel([
            ("ci", r"\dot{Q}_{\mathrm{c,si}}", PASTEL_CYAN), (None, "+", PASTEL_WHITE), ("ri", r"\dot{Q}_{\mathrm{r,si}}", PASTEL_YELLOW),
            (None, "=", PASTEL_WHITE), ("k", r"\dot{Q}_{\mathrm{k}}", PASTEL_RED), (None, "=", PASTEL_WHITE),
            ("ce", r"\dot{Q}_{\mathrm{c,se}}", PASTEL_CYAN), (None, "+", PASTEL_WHITE), ("re", r"\dot{Q}_{\mathrm{r,se}}", PASTEL_YELLOW),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])

        card = _profile_card(stage)
        iso = _din_ref(_references.cite(("din-en-iso-6946", "rse")))
        surf_note = math_label(
            tr(r"\text{Heat transfer:}\;R_{\mathrm{si}}\;\text{and}\;R_{\mathrm{se}}\;\text{combine radiation and convection}",
               r"\text{Wärmeübergang:}\;R_{\mathrm{si}}\;\text{und}\;R_{\mathrm{se}}\;\text{fassen Strahlung und Konvektion zusammen}"),
            np.array([0.0, 2.95, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_GREEN)
        surf_box = SurroundingRectangle(surf_note, color=PASTEL_GREEN, buff=0.14, corner_radius=0.1, stroke_width=2)

        def passing(rt):
            return [pulse_flashes([card["path"]], HOT, repeats=max(1, int(rt / 1.8)), width=6.0)]

        _show_stage(self, stage, run_time=1.2)
        self.play(FadeIn(zone_tags, shift=DOWN * 0.1), *_warmth(stage, 0.6), run_time=0.6)
        hold_for(self, self.NARRATION, "recap", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.6,
                 during=lambda rt: _warmth(stage, rt))

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sum"))
        self.play(Create(loop_guide), LaggedStart(*[Create(r) for r in inner], lag_ratio=0.15), run_time=1.0)
        self.play(Create(through), _tint_wall(stage), run_time=0.8)
        self.play(Create(wind_guides), LaggedStart(*[Create(r) for r in outer], lag_ratio=0.15), run_time=1.0)
        self.play(*heat(3.0), run_time=3.0)
        self.play(FadeIn(eq), Create(eq_box), *heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "sum", during=heat)

        for key, keys, visual, color in (
            ("k", ("k",), through, PASTEL_RED),
            ("c", ("ci", "ce"), VGroup(loop_guide, wind_guides), PASTEL_CYAN),
            ("r", ("ri", "re"), VGroup(inner, outer), PASTEL_YELLOW),
        ):
            rings = VGroup(*[highlight_param(items, k, color=color) for k in keys])
            caption = swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            self.play(Create(rings), Indicate(visual, color=color, scale_factor=1.04), *heat(0.7), run_time=0.7)
            hold_for(self, self.NARRATION, key, during=heat)
            self.play(FadeOut(rings), *heat(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "profile"))
        self.play(_dim(VGroup(loop_guide, wind_guides, inner, outer, through), 0.1),
                  _dim(VGroup(stage["shelf"], stage["radiator"], stage["occupant"], stage["passer"]), 0.3),
                  FadeIn(card["frame"]), run_time=0.6)
        self.play(FadeIn(card["axes"]), LaggedStart(*[FadeIn(c) for c in card["bar"]], lag_ratio=0.2), run_time=0.9)
        self.play(Create(card["profile"]), run_time=1.6)
        self.play(LaggedStart(FadeIn(card["dots"][0], scale=0.5), AnimationGroup(FadeIn(card["dots"][1], scale=0.5), FadeIn(card["tags"][0])),
                              AnimationGroup(FadeIn(card["dots"][2], scale=0.5), FadeIn(card["tags"][1])), FadeIn(card["dots"][3], scale=0.5), lag_ratio=0.35), run_time=0.7)
        hold_for(self, self.NARRATION, "profile", during=passing)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "standard"))
        self.play(FadeIn(iso), FadeIn(surf_note), Create(surf_box), *passing(0.5), run_time=0.8)
        self.play(FadeIn(card["films"], shift=DOWN * 0.1), Indicate(surf_box, color=PASTEL_GREEN, scale_factor=1.05), *passing(0.9),
                  run_time=0.9)
        hold_for(self, self.NARRATION, "standard", during=passing)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat6 – Three mechanisms collapse into one building-element number
class Beat6_VonWegenZuZahlen(Scene):
    NARRATION = [
        ("bridge",
         "So far we have three separate mechanisms. No engineer sizes a heating system that way.",
         "Bisher haben wir drei getrennte Mechanismen. So legt kein Ingenieur eine Heizung aus."),
        ("merge",
         "For any real building element the three are measured together and collapsed into one number that describes the whole construction.",
         "Für jedes reale Bauteil werden die drei gemeinsam erfasst und zu einer Zahl zusammengefasst, die den ganzen Aufbau beschreibt."),
        ("layers",
         "And a real wall is never one material. Plaster, masonry, insulation and render each resist the heat flow differently.",
         "Eine echte Wand ist nie ein Material: Putz, Mauerwerk, Dämmung und Außenputz bremsen den Wärmestrom unterschiedlich stark."),
        ("plan",
         "So the plan is two steps: first add up how strongly the layers resist, then turn that resistance into the number we actually use.",
         "Der Plan hat zwei Schritte: erst addieren, wie stark die Schichten bremsen, dann diesen Widerstand in die Kennzahl umrechnen."),
    ]

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Section 1.2 — From three paths to one characteristic value", "Abschnitt 1.2 — Von drei Wegen zu einem Kennwert"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "bridge"))
        self.play(FadeIn(caption), run_time=0.3)

        tokens = VGroup(
            _q_token("k", PASTEL_RED),
            _q_token("c", PASTEL_CYAN),
            _q_token("r", PASTEL_YELLOW),
        ).arrange(DOWN, buff=0.62)
        tokens.move_to(np.array([-5.9, 1.05, 0.0]))

        funnel = VGroup(*[
            _flow_arrow(
                tok.get_right() + RIGHT * 0.18,
                np.array([-4.75, 1.05, 0.0]),
                PASTEL_WHITE, width=3,
            )
            for tok in tokens
        ])
        one = chip(tr("one component value", "ein Bauteil-Kennwert"), P_PRIMARY)
        one.move_to(np.array([-3.05, 1.05, 0.0]))

        stack = _wall_section(np.array([2.2, 0.0, 0.0]), WALL_SANIERT, 7.0, 2.1)
        cols = list(stack)[1:-1]
        zone_h = 2.4
        warm = Rectangle(width=1.1, height=zone_h, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.10).next_to(stack, LEFT, buff=0)
        cold = Rectangle(width=1.5, height=zone_h, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.10).next_to(stack, RIGHT, buff=0)
        zones = VGroup(warm, cold)
        tags = VGroup(
            _layer_tag(cols[0], tr("Plaster 1.5 cm", "Putz 1,5 cm"), PLASTER, above=True, dx=-0.35),
            _layer_tag(cols[1], tr("Masonry 36.5 cm", "Mauerwerk 36,5 cm"), BRICK, above=False, reach=0.45, dx=-0.5),
            _layer_tag(cols[2], tr("Insulation 20 cm", "Dämmung 20 cm"), INSULATION, above=False, reach=0.9, dx=0.2),
            _layer_tag(cols[3], tr("External plaster 2 cm", "Außenputz 2 cm"), PLASTER, above=True, dx=0.35),
        )
        sides = VGroup(
            Text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(warm.get_bottom() + UP * 0.25),
            Text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(cold.get_bottom() + UP * 0.25),
        )
        lanes = [_path([(warm.get_left()[0] + 0.2, y), (cold.get_right()[0] - 0.2, y)]) for y in (-0.5, 0.0, 0.5)]

        def flow(rt):
            return [flow_animation([(lanes, HOT, PASTEL_BLUE)], waves=3, radius=0.06, cycles=rt / 3.0)]

        steps = VGroup(
            chip(tr("1 Add the layers → R", "1 Schichten addieren → R"), PASTEL_YELLOW, font_size=LABEL_FONT_SIZE),
            chip(tr("2 Convert R → the characteristic value", "2 R umrechnen → den Kennwert"), PASTEL_ORANGE, font_size=LABEL_FONT_SIZE),
        ).arrange(DOWN, buff=0.24)
        steps.move_to(np.array([-4.1, -1.35, 0.0]))

        fit_band(VGroup(tokens, funnel, one, zones, stack, tags, sides, steps))

        hold_for(self, self.NARRATION, "bridge", used=BEAT_SUBTITLE_FADE + 0.3)

        self.play(LaggedStart(*[FadeIn(t, shift=RIGHT * 0.2) for t in tokens], lag_ratio=0.18), run_time=1.3)
        hold_for(self, self.NARRATION, "bridge", used=1.3 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "merge"))
        self.play(LaggedStart(*[GrowArrow(a) for a in funnel], lag_ratio=0.15), run_time=1.2)
        self.play(FadeIn(one, scale=0.85), run_time=0.9)
        hold_for(self, self.NARRATION, "merge", used=1.2 + 0.9 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "layers"))
        self.play(FadeIn(zones), LaggedStart(*[FadeIn(l, shift=DOWN * 0.15) for l in stack], lag_ratio=0.2), run_time=1.8)
        self.play(LaggedStart(*[FadeIn(g) for g in (*tags, *sides)], lag_ratio=0.12), *flow(0.9), run_time=0.9)
        hold_for(self, self.NARRATION, "layers", used=1.8 + 0.9 + 0.35, during=flow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "plan"))
        self.play(LaggedStart(*[FadeIn(s, shift=UP * 0.12) for s in steps], lag_ratio=0.25), *flow(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "plan", used=1.4 + 0.35, during=flow)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat7 – Thermal resistance R = d / lambda
#region Beat7 material data
B7_UNIT_M = 0.15
B7_D0 = 0.24
B7_LAM_KS = 1.0
B7_LAM_INS = 0.035


def _lam_digits(lam: float) -> int:
    """🔢 Decimal places for λ — three in the insulation range, one for masonry."""
    return 3 if lam < 0.1 else (2 if lam < 0.95 else 1)


def _r_digits(r: float) -> int:
    """🎚️ Decimal places for a thermal resistance — two below ten, one above."""
    return 2 if r < 9.95 else 1
#endregion


class Beat7_Waermedurchlasswiderstand(Scene):
    NARRATION = [
        ("intro",
         "Step one: how strongly does a single layer resist the heat flow? Watch the temperature fall across it.",
         "Schritt eins: wie stark bremst eine einzelne Schicht den Wärmestrom? Sehen wir, wie die Temperatur über sie abfällt."),
        ("gradient",
         "For one layer, the drop from 20 °C to 0 °C is unchanged. Poorer insulation passes more heat through that same drop.",
         "Über eine Schicht fällt die Temperatur von 20 °C auf 0 °C. Ein schlecht dämmendes Material lässt dabei mehr Wärme durch."),
        ("formula",
         r"That resisting power is the thermal resistance $R$: the thickness $d$ divided by the conductivity $\lambda$.",
         r"Diese Bremswirkung ist der Wärmedurchlasswiderstand $R$: die Dicke $d$ geteilt durch die Wärmeleitfähigkeit $\lambda$."),
        ("d",
         r"Make the layer thicker and the same temperature drop is spread over more distance. $R$ rises, and the heat flow falls.",
         r"Wird die Schicht dicker, verteilt sich derselbe Temperaturabfall auf mehr Strecke. $R$ steigt, der Wärmestrom sinkt."),
        ("lam",
         r"The conductivity $\lambda$ is the material itself. Swapping masonry for insulation cuts $\lambda$ roughly thirtyfold, so $R$ jumps even at the same thickness.",
         r"Die Wärmeleitfähigkeit $\lambda$ ist das Material selbst. Mauerwerk gegen Dämmung senkt $\lambda$ rund dreißigmal — $R$ springt hoch, bei gleicher Dicke."),
        ("sum",
         r"A real construction just adds the layers up: the total resistance $R_{\mathrm{T}}$ is the sum of every layer's own resistance.",
         r"Ein realer Aufbau addiert einfach: der Gesamtwiderstand $R_{\mathrm{T}}$ ist die Summe der Widerstände aller Schichten."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Thermal resistance R", "Wärmedurchlasswiderstand R"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        cy, layer_h = 1.0, 1.7
        x0 = -1.8
        y_hi, y_lo = cy + 0.62, cy - 0.62
        y_dim = cy - layer_h / 2 - 0.28
        zone_l, zone_r, zone_h = -5.6, 5.6, layer_h + 0.7

        d_m, lam, ins = ValueTracker(B7_D0), ValueTracker(B7_LAM_KS), ValueTracker(0.0)
        lam_on, d_on, r_on, flow_on = (ValueTracker(0.0) for _ in range(4))

        def x1():
            return x0 + d_m.get_value() / B7_UNIT_M

        def r_val():
            return d_m.get_value() / lam.get_value()

        def q_frac():
            return min(1.0, 0.9 * B7_D0 / r_val())

        def mat_color():
            return interpolate_color(ManimColor(BRICK), ManimColor(INSULATION), ins.get_value())

        per_m = 1.0 / B7_UNIT_M
        tint_on = ValueTracker(0.0)

        def texture(kind, weight):
            return _manim_module.layer_texture(kind, (x0, x1(), cy - layer_h / 2, cy + layer_h / 2), per_m, mat_color()).set_stroke(
                opacity=0.65 * weight * tint_on.get_value()).set_z_index(3)

        tex_block = always_redraw(lambda: texture("block", 1.0 - ins.get_value()))
        tex_wool = always_redraw(lambda: texture("insulation", ins.get_value()))

        def fit_layer(m):
            m.stretch_to_fit_width(x1() - x0)
            m.move_to(np.array([(x0 + x1()) / 2, cy, 0.0]))
            m.set_stroke(mat_color())
            m.set_fill(mat_color(), opacity=0.1)

        layer = Rectangle(width=x1() - x0, height=layer_h, stroke_width=2.5)
        fit_layer(layer)
        layer.add_updater(fit_layer)
        layer.set_z_index(2)
        warm_c, cold_c = ManimColor(PASTEL_ORANGE), ManimColor(PASTEL_BLUE)
        tint = always_redraw(lambda: VGroup(*[
            Rectangle(width=(x1() - x0) / 14, height=layer_h, stroke_width=0, fill_color=interpolate_color(cold_c, warm_c, 1 - (k + 0.5) / 14),
                      fill_opacity=0.3 * tint_on.get_value()).move_to(np.array([x0 + (k + 0.5) * (x1() - x0) / 14, cy, 0.0])) for k in range(14)]).set_z_index(1))

        warm_zone = Rectangle(width=x0 - zone_l, height=zone_h, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.10)
        warm_zone.move_to(np.array([(zone_l + x0) / 2, cy, 0.0]))
        cold_zone = always_redraw(lambda: Rectangle(
            width=zone_r - x1(), height=zone_h, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.10,
        ).move_to(np.array([(x1() + zone_r) / 2, cy, 0.0])))
        zone_names = VGroup(
            Text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([zone_l + 0.75, cy - zone_h / 2 + 0.24, 0.0])),
            Text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([zone_r - 0.75, cy - zone_h / 2 + 0.24, 0.0])),
        )

        def flow_band():
            half = flow_on.get_value() * (0.10 + 0.52 * q_frac())
            return Polygon(
                np.array([zone_l + 0.3, cy - half, 0.0]), np.array([zone_r - 0.3, cy - half, 0.0]),
                np.array([zone_r - 0.3, cy + half, 0.0]), np.array([zone_l + 0.3, cy + half, 0.0]),
                stroke_width=0, fill_color=PASTEL_RED, fill_opacity=0.18 * flow_on.get_value(),
            ).set_z_index(1)

        band = always_redraw(flow_band)
        band_tag = Text(tr("Heat flow", "Wärmestrom"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED)
        band_tag.move_to(np.array([zone_l + 0.95, cy + zone_h / 2 - 0.24, 0.0]))

        mat = Text(tr("Sand-lime brick", "Kalksandstein"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE)
        mat.next_to(np.array([x0, cy + layer_h / 2, 0.0]), UP, buff=0.16, aligned_edge=LEFT)
        ins_tag = Text(tr("Insulation", "Dämmung"), font_size=LABEL_FONT_SIZE, color=INSULATION)
        ins_tag.next_to(np.array([x0, cy + layer_h / 2, 0.0]), UP, buff=0.16, aligned_edge=LEFT)
        lam_live = _live(
            lambda: (rf"\lambda = {label_number(lam_on.get_value() * lam.get_value(), _lam_digits(lam.get_value()))}"
                     rf"\,{UNIT_LAM}"),
            np.array([mat.get_right()[0] + 0.32, mat.get_bottom()[1], 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_ORANGE,
        )

        warm_face = Line(np.array([x0 - 1.5, y_hi, 0.0]), np.array([x0, y_hi, 0.0]), color=PASTEL_ORANGE, stroke_width=3)
        cold_face = Line(np.array([x1(), y_lo, 0.0]), np.array([x1() + 1.5, y_lo, 0.0]), color=PASTEL_BLUE, stroke_width=3)
        cold_face.add_updater(lambda m: m.put_start_and_end_on(
            np.array([x1(), y_lo, 0.0]), np.array([x1() + 1.5, y_lo, 0.0])))
        grad = Line(np.array([x0, y_hi, 0.0]), np.array([x1(), y_lo, 0.0]), color=PASTEL_WHITE, stroke_width=4)
        grad.add_updater(lambda m: m.put_start_and_end_on(
            np.array([x0, y_hi, 0.0]), np.array([x1(), y_lo, 0.0])))
        grad.set_z_index(4)
        ti = Text("20 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE)
        ti.next_to(warm_face.get_start(), UP, buff=0.12)
        te = Text("0 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE)
        te.add_updater(lambda m: m.next_to(np.array([x1() + 1.5, y_lo, 0.0]), DOWN, buff=0.12))

        d_brace = always_redraw(lambda: dim_arrow(
            np.array([x0, y_dim, 0.0]), np.array([x1(), y_dim, 0.0]), color=PASTEL_CYAN,
        ))
        d_live = _live(
            lambda: rf"d = {label_number(d_on.get_value() * d_m.get_value(), 2)}\,\mathrm{{m}}",
            lambda: np.array([(x0 + x1()) / 2, y_dim - 0.42, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )

        r_live = _live(
            lambda: (rf"R = \frac{{d}}{{\lambda}} = \frac{{{label_number(r_on.get_value() * d_m.get_value(), 2)}\,\mathrm{{m}}}}"
                     rf"{{{label_number(r_on.get_value() * lam.get_value(), _lam_digits(lam.get_value()))}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m\,K}}}}}}"
                     rf" = {label_number(r_on.get_value() * r_val(), _r_digits(r_val()))}\,{UNIT_R}"),
            np.array([3.20, -0.62, 0.0]),
            size=LABEL_FONT_SIZE + 2, color=PASTEL_YELLOW, edge="center",
        )

        eq, eq_box, items = math_panel([
            ("r", "R", PASTEL_YELLOW), (None, "=", PASTEL_WHITE),
            ("frac", r"\frac{\textcolor{semio_secondary}{d}}{\textcolor{semio_tertiary}{\lambda}}".replace("semio_secondary", semio_color("secondary")).replace("semio_tertiary", semio_color("tertiary")), PASTEL_WHITE),
            (None, rf"\quad[R] = {UNIT_R}", P_PRIMARY),
        ], color=PASTEL_YELLOW)
        frac = items["frac"][0]
        parts = {"d": frac[0], "lam": frac[2]}

        sum_note = math_label(
            r"R_{\mathrm{T}} = R_{\mathrm{si}} + R_{1} + R_{2} + \ldots + R_{\mathrm{se}}",
            np.array([x0, -1.22, 0.0]), size=BODY_FONT_SIZE, color=P_PRIMARY, edge="left",
        )
        heat_lanes = [_path([(zone_l + 0.4, y), (zone_r - 0.4, y)]) for y in (cy - 0.27, cy, cy + 0.27)]

        def heat(rt):
            q = B7_D0 / B7_LAM_KS / r_val()
            lanes = heat_lanes if q > 0.3 else heat_lanes[1:2]
            return [flow_animation([(lanes, HOT, PASTEL_BLUE)], waves=max(1, round(4 * q)), radius=0.06,
                                   cycles=rt / 2.8 * max(q, 0.35))]

        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        self.add(lam_live, cold_zone, tint, tex_block, tex_wool)
        self.play(FadeIn(warm_zone), FadeIn(zone_names), Create(layer), FadeIn(mat), lam_on.animate.set_value(1.0), tint_on.animate.set_value(1.0), run_time=1.1)
        self.play(Create(warm_face), Create(cold_face), FadeIn(ti), FadeIn(te), run_time=1.0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gradient"))
        self.play(Create(grad), run_time=1.0)
        self.add(band)
        self.play(flow_on.animate.set_value(1.0), FadeIn(band_tag), *heat(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "gradient", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.add(d_live)
        self.play(Create(d_brace), d_on.animate.set_value(1.0), *heat(0.9), run_time=0.9)
        self.play(FadeIn(eq), Create(eq_box), *heat(1.0), run_time=1.0)
        self.add(r_live)
        self.play(r_on.animate.set_value(1.0), *heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "formula", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "d"))
        ring_d = highlight_param(parts, "d", color=PASTEL_CYAN)
        self.play(Create(ring_d), *heat(0.4), run_time=0.4)
        self.play(d_m.animate.set_value(2 * B7_D0), *heat(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "d", during=heat)
        self.play(FadeOut(ring_d), *heat(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lam"))
        ring_l = highlight_param(parts, "lam", color=PASTEL_ORANGE)
        self.play(Create(ring_l), *heat(0.4), run_time=0.4)
        self.play(
            morphs.transition("heating.fundamentals.lam.material-to-insulation", source=mat, target=ins_tag),
            lam.animate.set_value(B7_LAM_INS), ins.animate.set_value(1.0), *heat(1.9),
            run_time=1.9,
        )
        self.play(
            Indicate(grad, color=PASTEL_RED, scale_factor=1.0),
            Indicate(band_tag, color=PASTEL_RED, scale_factor=1.15), *heat(0.7),
            run_time=0.7,
        )
        hold_for(self, self.NARRATION, "lam", during=heat)
        self.play(FadeOut(ring_l), *heat(0.25), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sum"))
        self.play(FadeIn(sum_note, shift=UP * 0.12), *heat(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "sum", during=heat)

        for mob in (layer, cold_face, grad, te):
            mob.clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat8 – U = 1 / R_T, the number the standard actually reports
#region Beat8 wall build-ups
B8_UNIT_PER_M = 6.2
B8_MIN_W = 0.08
B8_FILM_W = 0.05
B8_WALL_H = 1.85
B8_LEAK_MAX = 1.10
B8_PROFILE_Y = (-0.45, 0.45)


def _wall_section(center, layers, per_metre: float = B8_UNIT_PER_M, height: float = B8_WALL_H):
    """🏚️ Wall section drawn to scale — films, then one column per layer at its real thickness with its material texture (mortar courses, mineral-wool fibre); ``edges`` lists the x of both film faces and every layer boundary."""
    film = lambda: Rectangle(
        width=B8_FILM_W, height=height, stroke_width=0, fill_color=PASTEL_GREEN, fill_opacity=0.55,
    )
    cols = [
        Rectangle(
            width=max(B8_MIN_W, layer[1] * per_metre), height=height, color=layer[3], stroke_width=1.6,
            fill_color=layer[3], fill_opacity=0.3,
        )
        for layer in layers
    ]
    section = VGroup(film(), *cols, film()).arrange(RIGHT, buff=0.0).move_to(center)
    for col, layer in zip(cols, layers):
        col.add(_manim_module.layer_texture(layer[4], (col.get_left()[0], col.get_right()[0], col.get_bottom()[1], col.get_top()[1]),
                                            per_metre, layer[3]))
    section.edges = [section[0].get_left()[0], *[m.get_right()[0] for m in section]]
    return section


def _wall_profile_line(stack, layers, cy):
    """📉 White temperature profile across a ``_wall_section``: flat in the air, a drop over each film, a kink at every layer boundary — most of the drop sits in the layer with the largest R."""
    lo, hi = B8_PROFILE_Y
    thetas = _wall_profile(layers, THETA_I, THETA_E)
    corners = [np.array([x, cy + lo + (hi - lo) * th / THETA_I, 0.0]) for x, th in zip(stack.edges, thetas)]
    corners = [corners[0] + LEFT * 0.45, *corners, corners[-1] + RIGHT * 0.45]
    line = VMobject(color=PASTEL_WHITE, stroke_width=3.4).set_points_as_corners(corners).set_z_index(6)
    dots = VGroup(*[Dot(corners[i], radius=0.055, color=PASTEL_YELLOW) for i in (2, len(corners) - 3)]).set_z_index(7)
    return line, dots
#endregion


class Beat8_UWert(Scene):
    NARRATION = [
        ("intro",
         "Step two. Resistance is useful, but engineers quote the opposite: how easily heat gets through.",
         "Schritt zwei. Der Widerstand ist nützlich, aber angegeben wird das Gegenteil: wie leicht Wärme hindurchkommt."),
        ("total",
         r"First the total resistance $R_{\mathrm{T}}$: the air films $R_{\mathrm{si}}$ and $R_{\mathrm{se}}$ plus every layer $\frac{d}{\lambda}$ in between.",
         r"Zuerst der Gesamtwiderstand $R_{\mathrm{T}}$: die Luftschichten $R_{\mathrm{si}}$ und $R_{\mathrm{se}}$ plus alle Schichten $\frac{d}{\lambda}$ dazwischen."),
        ("flip",
         r"Invert that total and you get the U-value, the thermal transmittance: $U = \frac{1}{R_{\mathrm{T}}}$.",
         r"Kehrt man diese Summe um, erhält man den U-Wert, den Wärmedurchgangskoeffizienten: $U = \frac{1}{R_{\mathrm{T}}}$."),
        ("unit",
         "Its unit is watts per square metre and kelvin: the heat flow through one square metre for one kelvin of temperature difference.",
         "Seine Einheit ist Watt pro Quadratmeter und Kelvin: der Wärmestrom durch einen Quadratmeter bei einem Kelvin Temperaturunterschied."),
        ("old",
         r"An uninsulated solid wall from 1960 has $U = 1.43\,\mathrm{W/(m^{2}K)}$. It loses a lot of heat.",
         r"Eine ungedämmte Massivwand von 1960 hat $U = 1{,}43\,\mathrm{W/(m^{2}K)}$ — sie verliert viel Wärme."),
        ("new",
         r"The same wall with 20 cm of insulation reaches $U = 0.16\,\mathrm{W/(m^{2}K)}$: roughly nine times less heat flow.",
         r"Dieselbe Wand mit 20 cm Dämmung erreicht $U = 0{,}16\,\mathrm{W/(m^{2}K)}$ — rund neunmal weniger Wärmestrom."),
        ("meaning",
         "A low U-value is the goal. Every part of the building envelope is judged by this one number.",
         "Ein kleiner U-Wert ist das Ziel. Jedes Bauteil der Gebäudehülle wird an dieser einen Zahl gemessen."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("U-value — how easily heat passes through", "U-Wert — wie leicht Wärme hindurchgeht"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        def _card(cx, layers, tag, tag_color):
            stack = _wall_section(np.array([cx, 1.05, 0.0]), layers)
            label = Text(tag, font_size=LABEL_FONT_SIZE, color=tag_color)
            label.next_to(stack, UP, buff=0.18)
            terms = _wall_terms(layers)
            on = [ValueTracker(0.0) for _ in terms]
            u_on = ValueTracker(0.0)

            def r_now():
                return sum(t.get_value() * r for t, r in zip(on, terms))

            def u_now():
                return u_on.get_value() / sum(terms)

            r_src = lambda: (
                r"R_{\mathrm{T}} = \left("
                + " + ".join(label_number(t.get_value() * r, 2) for t, r in zip(on, terms))
                + rf"\right)\,{UNIT_R} = {label_number(r_now(), 2)}\,{UNIT_R}"
            )
            u_src = lambda: (rf"U = \frac{{1}}{{R_{{\mathrm{{T}}}}}} = \frac{{1}}{{{label_number(r_now(), 2)}\,{UNIT_R}}}"
                             rf" = {label_number(u_now(), 2)}\,{UNIT_U}")
            r_live = _live(r_src, np.array([cx, -0.2, 0.0]), size=LABEL_FONT_SIZE - 2, color=P_PRIMARY, edge="center")
            u_live = _live(u_src, np.array([cx, -0.85, 0.0]), size=LABEL_FONT_SIZE - 2, color=tag_color, edge="center")
            right = stack.get_right()[0] + 0.06
            share = 1.0 / sum(terms) / U_1960
            lanes = [_path([(right, 1.05 + dy), (right + B8_LEAK_MAX, 1.05 + dy)]) for dy in (-0.62, -0.21, 0.20, 0.61)]
            lanes = lanes if share > 0.5 else lanes[1:3]

            def leak(rt):
                return [flow_animation([(lanes, tag_color, PASTEL_BLUE)], waves=max(1, round(4 * share)), radius=0.06,
                                       cycles=rt / 1.4 * max(share, 0.4))]

            zone_h = B8_WALL_H + 0.1
            warm = Rectangle(width=1.25, height=zone_h, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.10).next_to(stack, LEFT, buff=0)
            cold = Rectangle(width=B8_LEAK_MAX + 0.35, height=zone_h, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.10).next_to(stack, RIGHT, buff=0)
            temps = VGroup(
                Text("20 °C", font_size=LABEL_FONT_SIZE - 2, color=PASTEL_ORANGE).move_to(warm.get_top() + DOWN * 0.22),
                Text("0 °C", font_size=LABEL_FONT_SIZE - 2, color=PASTEL_BLUE).move_to(cold.get_top() + DOWN * 0.22),
            )
            zones = VGroup(warm, cold, temps)
            profile, pdots = _wall_profile_line(stack, layers, 1.05)
            return {"stack": stack, "label": label, "on": on, "u_on": u_on, "r_live": r_live, "u_live": u_live, "profile": profile, "pdots": pdots,
                    "guides": flow_guides(lanes, tag_color, opacity=0.3), "leak": leak, "card": VGroup(zones, stack, label)}

        U_1960 = 1.0 / sum(_wall_terms(WALL_1960))
        old = _card(-3.4, WALL_1960, tr("Old building 1960 — uninsulated", "Altbau 1960 — ungedämmt"), PASTEL_RED)
        new = _card(2.8, WALL_SANIERT, tr("Renovated — 20 cm insulation", "saniert — 20 cm Dämmung"), PASTEL_CYAN)

        films = VGroup(
            math_label(r"R_{\mathrm{si}}", size=LABEL_FONT_SIZE, color=PASTEL_GREEN).next_to(old["stack"], LEFT, buff=0.14),
            math_label(r"R_{\mathrm{se}}", size=LABEL_FONT_SIZE, color=PASTEL_GREEN).next_to(old["stack"], RIGHT, buff=0.14),
        )

        r_eq, r_box, r_items = math_panel([
            ("rges", r"R_{\mathrm{T}}", P_PRIMARY), (None, "=", PASTEL_WHITE),
            ("rsi", r"R_{\mathrm{si}}", PASTEL_GREEN), (None, "+", PASTEL_WHITE),
            (None, r"\Sigma\,\frac{d}{\lambda}", PASTEL_YELLOW), (None, "+", PASTEL_WHITE),
            ("rse", r"R_{\mathrm{se}}", PASTEL_GREEN),
            (None, rf"\quad[R_{{\mathrm{{T}}}}] = {UNIT_R}", P_PRIMARY),
        ], color=P_PRIMARY, edge_buff=1.86)
        u_eq, u_box, u_items = math_panel([
            ("u", "U", PASTEL_ORANGE), (None, "=", PASTEL_WHITE),
            (None, r"\frac{1}{R_{\mathrm{T}}}", P_PRIMARY),
            (None, rf"\quad[U] = {UNIT_U}", P_PRIMARY),
        ], color=PASTEL_ORANGE, edge_buff=1.86)
        meaning = Text(tr("U: heat flow per m² and per kelvin of temperature difference", "U: Wärmestrom je m² und je Kelvin Temperaturunterschied"),
                       font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([0.0, 2.85, 0.0]))

        def count_layers(card, step, during=lambda rt: []):
            for col, tracker in zip(card["stack"], card["on"]):
                self.play(
                    Indicate(col, color=PASTEL_YELLOW, scale_factor=1.0),
                    tracker.animate.set_value(1.0), *during(step),
                    run_time=step,
                )

        def both(rt):
            return [*old["leak"](rt), *new["leak"](rt)]

        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        self.play(FadeIn(old["card"]), run_time=1.0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "total"))
        self.play(FadeIn(films), FadeIn(r_eq), Create(r_box), run_time=1.0)
        self.add(old["r_live"])
        count_layers(old, 0.5)
        hold_for(self, self.NARRATION, "total", used=1.0 + 5 * 0.5 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "flip"))
        self.play(
            morphs.transition("heating.fundamentals.flip.r-equation-to-u", source=r_eq, target=u_eq), morphs.transition("heating.fundamentals.flip.r-box-to-u", source=r_box, target=u_box),
            FadeOut(films),
            run_time=1.3,
        )
        hold_for(self, self.NARRATION, "flip", used=1.3 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unit"))
        self.play(FadeIn(meaning, shift=UP * 0.1), run_time=0.8)
        hold_for(self, self.NARRATION, "unit", used=0.8 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "old"))
        self.add(old["u_live"])
        self.play(old["u_on"].animate.set_value(1.0), Create(old["guides"]), Create(old["profile"]), FadeIn(old["pdots"]), run_time=1.8)
        hold_for(self, self.NARRATION, "old", during=old["leak"])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "new"))
        self.play(FadeIn(new["card"]), *old["leak"](0.8), run_time=0.8)
        self.add(new["r_live"])
        count_layers(new, 0.35, old["leak"])
        self.add(new["u_live"])
        self.play(new["u_on"].animate.set_value(1.0), Create(new["guides"]), Create(new["profile"]), FadeIn(new["pdots"]), *old["leak"](1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "new", during=both)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "meaning"))
        ring = highlight_param(u_items, "u", color=PASTEL_ORANGE)
        self.play(Create(ring), Indicate(new["u_live"], color=PASTEL_CYAN, scale_factor=1.12), *both(1.0),
                  run_time=1.0)
        hold_for(self, self.NARRATION, "meaning", during=both)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat9 – Q̇ = U · A · Δθ, and what each factor actually does
#region Beat9 example facade
B9_UNIT_PER_M = 0.25
B9_W, B9_H = 12.0, 6.0
B9_U_OLD, B9_U_NEW = 1.43, 0.16
B9_Q_FULL = 4500.0
B9_WIN_W, B9_WIN_H = 2.0, 1.5
B9_FACADE_LEFT, B9_FACADE_CY = -4.60, 1.00
B9_WIN_C = (-4.15, 1.20)
B9_CALLOUT_X = -6.2


def _facade_window(center, unit_per_m: float):
    """🪟 Window elevation set into the facade at the facade's own scale: opaque backing that interrupts the courses, frame, glass, sash cross and sill, all inside the wall around it.

    https://www.detail.de/de_en/fenster
    """
    win_c = np.array([*center[:2], 0.0])
    win_w, win_h = B9_WIN_W * unit_per_m, B9_WIN_H * unit_per_m
    backing = Rectangle(width=win_w, height=win_h, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(win_c)
    glass = Rectangle(width=win_w - 0.08, height=win_h - 0.08, stroke_width=0, fill_color=PASTEL_CYAN, fill_opacity=0.30).move_to(win_c)
    frame = Rectangle(width=win_w, height=win_h, color=PASTEL_WHITE, stroke_width=2.2).move_to(win_c)
    sash = VGroup(
        Line(win_c + UP * (win_h / 2 - 0.04), win_c + DOWN * (win_h / 2 - 0.04), color=PASTEL_WHITE, stroke_width=1.2),
        Line(win_c + LEFT * (win_w / 2 - 0.04), win_c + RIGHT * (win_w / 2 - 0.04), color=PASTEL_WHITE, stroke_width=1.2),
    )
    sill = Line(win_c + DOWN * win_h / 2 + LEFT * (win_w / 2 + 0.03), win_c + DOWN * win_h / 2 + RIGHT * (win_w / 2 + 0.03),
                color=PASTEL_WHITE, stroke_width=3)
    return {"backing": backing, "glass": glass, "frame": frame, "sash": sash, "sill": sill, "center": win_c,
            "width": win_w, "height": win_h, "group": VGroup(backing, glass, frame, sash, sill)}
#endregion


def _facade_cells(left: float, bottom: float, window):
    """🔲 Centres (column, row, point) of every 1 m² cell of the widest facade (24 m × 6 m) except those whose centre lies behind the window opening."""
    cells = []
    half_w, half_h = window["width"] / 2, window["height"] / 2
    for i in range(int(2 * B9_W)):
        for j in range(int(B9_H)):
            c = np.array([left + (i + 0.5) * B9_UNIT_PER_M, bottom + (j + 0.5) * B9_UNIT_PER_M, 0.0])
            if abs(c[0] - window["center"][0]) < half_w and abs(c[1] - window["center"][1]) < half_h:
                continue
            cells.append((i, j, c))
    return cells


def _flow_glyph(centre):
    """⊙ Heat leaving the wall towards the viewer, drawn as an arrow seen head-on: ring and dot; ``size`` is the scale it currently carries, ``centre`` its anchor."""
    glyph = VGroup(Circle(radius=0.07, color=PASTEL_RED, stroke_width=1.6), Dot(radius=0.022, color=PASTEL_RED)).move_to(centre)
    glyph[0].set_stroke(opacity=0.0)
    glyph[1].set_fill(opacity=0.0)
    glyph.size, glyph.centre = 1.0, np.array(centre, dtype=float)
    return glyph


class Beat9_WaermestromFormel(Scene):
    NARRATION = [
        ("intro",
         "Now we can finally count watts. The heat flow through any building element takes three factors.",
         "Jetzt können wir endlich Watt zählen. Der Wärmestrom durch ein Bauteil braucht drei Faktoren."),
        ("formula",
         r"The heat flow $\dot{Q}$ equals the U-value $U$ times the area $A$ times the temperature difference $\Delta\theta$.",
         r"Der Wärmestrom $\dot{Q}$ ist gleich U-Wert $U$ mal Fläche $A$ mal Temperaturdifferenz $\Delta\theta$."),
        ("u",
         r"$U$ is the quality of the construction — the one number we just built out of the layers.",
         r"$U$ ist die Qualität des Aufbaus — die Zahl, die wir gerade aus den Schichten gebaut haben."),
        ("a",
         r"$A$ is how much of that construction there is. Double the wall area and you double the loss.",
         r"$A$ ist, wie viel von diesem Aufbau vorhanden ist. Doppelte Wandfläche, doppelter Verlust."),
        ("dt",
         r"$\Delta\theta$ is the driver from the very first beat. Double the temperature difference and the loss doubles again.",
         r"$\Delta\theta$ ist der Antrieb aus dem ersten Beat. Doppelte Temperaturdifferenz, wieder doppelter Verlust."),
        ("power",
         r"$U$ is the main construction lever. Compactness and the indoor setpoint also matter — but insulation is the factor you choose in the wall itself.",
         r"$U$ ist der Haupthebel im Aufbau. Auch Kompaktheit und Raumtemperatur zählen; Dämmung wählt man in der Wand."),
        ("outro",
         r"Uninsulated, this wall loses about $2\,060\,\mathrm{W}$, like a heater at full power. Insulated, only about $230\,\mathrm{W}$ remain.",
         r"Ungedämmt verliert diese Wand rund $2\,060\,\mathrm{W}$ — wie ein Heizlüfter auf voller Stufe. Gedämmt bleiben nur rund $230\,\mathrm{W}$."),
    ]

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat flow through a component", "Wärmestrom durch ein Bauteil"))
        din = _din_ref(_references.cite("din-en-12831-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        fl, fcy = B9_FACADE_LEFT, B9_FACADE_CY
        fh = B9_H * B9_UNIT_PER_M
        w_geo, w_on, h_on = ValueTracker(B9_W), ValueTracker(0.0), ValueTracker(0.0)
        u_t, dt_t = ValueTracker(0.0), ValueTracker(0.0)

        def fr():
            return fl + w_geo.get_value() * B9_UNIT_PER_M

        def area():
            return w_on.get_value() * w_geo.get_value() * h_on.get_value() * B9_H

        def q_now():
            return u_t.get_value() * area() * dt_t.get_value()

        def fit_facade(m):
            m.stretch_to_fit_width(fr() - fl)
            m.move_to(np.array([(fl + fr()) / 2, fcy, 0.0]))

        facade = Rectangle(
            width=fr() - fl, height=fh, color=PASTEL_WHITE, stroke_width=2.5,
            fill_color=P_PRIMARY, fill_opacity=0.12,
        )
        fit_facade(facade)
        facade.add_updater(fit_facade)
        courses = always_redraw(lambda: VGroup(*[
            Line(np.array([fl, fcy - fh / 2 + k * B9_UNIT_PER_M, 0.0]), np.array([fr(), fcy - fh / 2 + k * B9_UNIT_PER_M, 0.0]),
                 color=PASTEL_WHITE, stroke_width=1.0, stroke_opacity=0.22)
            for k in range(1, int(B9_H))
        ], *[
            Line(np.array([fl + k * B9_UNIT_PER_M, fcy - fh / 2, 0.0]), np.array([fl + k * B9_UNIT_PER_M, fcy + fh / 2, 0.0]),
                 color=PASTEL_WHITE, stroke_width=1.0, stroke_opacity=0.22)
            for k in range(1, int(round(w_geo.get_value())))
        ]))

        fw = _facade_window(B9_WIN_C, B9_UNIT_PER_M)
        win_c = fw["center"]
        glass, window = fw["glass"], fw["group"]
        callout = np.array([B9_CALLOUT_X, win_c[1], 0.0])
        win_tag = Text(tr("Window", "Fenster"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(callout)
        win_leader = Line(win_tag.get_right() + RIGHT * 0.1, win_c + LEFT * (fw["width"] / 2 + 0.05), color=PASTEL_CYAN, stroke_width=1.6)
        win_dims = math_label(rf"{label_number(B9_WIN_W, 1)}\,\mathrm{{m}} \cdot {label_number(B9_WIN_H, 1)}\,\mathrm{{m}}",
                              callout + DOWN * 0.5, size=LABEL_FONT_SIZE - 2, color=PASTEL_CYAN, edge="center")
        win_area = math_label(rf"A = {label_number(B9_WIN_W * B9_WIN_H, 1)}\,\mathrm{{m^{{2}}}}",
                              callout + DOWN * 0.9, size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="center")

        w_dim = always_redraw(lambda: dim_arrow(
            np.array([fl, fcy - fh / 2 - 0.25, 0.0]), np.array([fr(), fcy - fh / 2 - 0.25, 0.0]), color=PASTEL_CYAN,
        ))
        h_dim = dim_arrow(
            np.array([fl - 0.25, fcy - fh / 2, 0.0]), np.array([fl - 0.25, fcy + fh / 2, 0.0]), color=PASTEL_CYAN,
        )
        w_live = _live(
            lambda: rf"{label_number(w_on.get_value() * w_geo.get_value())}\,\mathrm{{m}}",
            lambda: np.array([(fl + fr()) / 2, fcy - fh / 2 - 0.62, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )
        h_live = _live(
            lambda: rf"{label_number(h_on.get_value() * B9_H)}\,\mathrm{{m}}",
            np.array([fl - 0.42, fcy - 0.08, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="right",
        )
        a_live = _live(
            lambda: rf"A = {label_number(area())}\,\mathrm{{m^{{2}}}}",
            lambda: np.array([(fl + fr()) / 2, fcy + 0.22, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )
        u_live = _live(
            lambda: rf"U = {label_number(u_t.get_value(), 2)}\,{UNIT_U}",
            lambda: np.array([(fl + fr()) / 2, fcy - 0.40, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_ORANGE, edge="center",
        )

        ti = Text(tr("inside 20 °C", "innen 20 °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE)
        ti.next_to(np.array([fl, fcy + fh / 2, 0.0]), UP, buff=0.16, aligned_edge=LEFT)
        te = Text(tr("outside 0 °C", "außen 0 °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE)
        te.move_to(np.array([fl, fcy - fh / 2 - 1.10, 0.0]), aligned_edge=LEFT)
        te_cold = Text(tr("outside −20 °C", "außen −20 °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(te, aligned_edge=LEFT)
        te_back = Text(tr("outside 0 °C", "außen 0 °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(te, aligned_edge=LEFT)
        dt_live = _live(
            lambda: _dtheta_src(dt_t.get_value()),
            np.array([te_cold.get_right()[0] + 0.40, te.get_bottom()[1], 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_BLUE,
        )

        q_gauge = meter(tr("Heat flow", "Wärmestrom"), length=2.2, thickness=0.55, color=PASTEL_RED)
        q_gauge["group"].move_to(np.array([3.10, 0.95, 0.0]))
        set_meter(q_gauge, 0.0)
        q_gauge["fill"].add_updater(lambda m: set_meter(q_gauge, min(1.0, q_now() / B9_Q_FULL)))
        q_live = _live(
            lambda: (rf"\dot{{Q}} = U \cdot A \cdot \Delta\theta = {label_number(u_t.get_value(), 2)}\,{UNIT_U}"
                     rf" \cdot {label_number(area())}\,\mathrm{{m^{{2}}}} \cdot {label_number(dt_t.get_value())}\,\mathrm{{K}}"
                     rf" = {label_number(q_now())}\,\mathrm{{W}}"),
            np.array([2.00, -0.72, 0.0]),
            size=LABEL_FONT_SIZE, color=PASTEL_RED, edge="center",
        )

        eq, eq_box, items = math_panel([
            ("q", r"\dot{Q}", PASTEL_WHITE), (None, "=", PASTEL_WHITE),
            ("u", "U", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", PASTEL_CYAN), (None, r"\cdot", PASTEL_WHITE),
            ("dt", r"\Delta\theta", PASTEL_BLUE),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ])

        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3)

        self.add(courses)
        self.play(Create(facade), FadeIn(window), FadeIn(win_tag), FadeIn(win_leader), FadeIn(ti), FadeIn(te), run_time=1.0)
        self.add(w_live, h_live, a_live)
        self.play(
            Create(w_dim), Create(h_dim),
            w_on.animate.set_value(1.0), h_on.animate.set_value(1.0),
            run_time=1.4,
        )

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.play(FadeIn(eq), Create(eq_box), FadeIn(q_gauge["track"]), FadeIn(q_gauge["label"]), run_time=1.0)
        self.add(q_gauge["fill"], u_live, dt_live, q_live)
        self.play(u_t.animate.set_value(B9_U_OLD), run_time=0.9)
        self.play(dt_t.animate.set_value(THETA_I - THETA_E), run_time=0.9)
        hold_for(self, self.NARRATION, "formula", used=1.0 + 0.9 + 0.9 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "u"))
        ring_u = highlight_param(items, "u", color=PASTEL_ORANGE)
        self.play(Create(ring_u), Indicate(facade, color=PASTEL_ORANGE), run_time=0.9)
        hold_for(self, self.NARRATION, "u", used=0.9 + 0.35)
        self.play(FadeOut(ring_u), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a"))
        ring_a = highlight_param(items, "a", color=PASTEL_CYAN)
        self.play(Create(ring_a), FadeIn(win_dims), FadeIn(win_area), Indicate(glass, color=PASTEL_CYAN, scale_factor=1.0), run_time=0.4)
        self.play(w_geo.animate.set_value(2 * B9_W), run_time=1.5)
        hold_for(self, self.NARRATION, "a", used=0.4 + 1.5 + 0.35)
        self.play(w_geo.animate.set_value(B9_W), FadeOut(ring_a), run_time=1.0)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dt"))
        ring_dt = highlight_param(items, "dt", color=PASTEL_BLUE)
        self.play(Create(ring_dt), run_time=0.4)
        self.play(
            morphs.transition("heating.fundamentals.dt.outdoor-to-cold", source=te, target=te_cold),
            dt_t.animate.set_value(2 * (THETA_I - THETA_E)),
            run_time=1.4,
        )
        hold_for(self, self.NARRATION, "dt", used=0.4 + 1.4 + 0.35)
        self.play(
            morphs.transition("heating.fundamentals.dt.cold-back", source=te_cold, target=te_back),
            dt_t.animate.set_value(THETA_I - THETA_E),
            FadeOut(ring_dt),
            run_time=1.0,
        )

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "power"))
        lever = chip(tr("Lever in the wall: insulate to cut U", "Hebel in der Wand: U dämmen"), PASTEL_GREEN, font_size=LABEL_FONT_SIZE)
        lever.move_to(np.array([fl + B9_W * B9_UNIT_PER_M / 2, -1.30, 0.0]))
        self.play(
            Indicate(items["u"], color=PASTEL_GREEN, scale_factor=1.25),
            FadeIn(lever, shift=UP * 0.12),
            run_time=1.1,
        )
        skin = Rectangle(width=B9_W * B9_UNIT_PER_M + 0.1, height=fh + 0.1, stroke_color=INSULATION, stroke_width=7, fill_opacity=0.0).move_to(facade)
        self.play(
            Create(skin),
            u_t.animate.set_value(B9_U_NEW),
            run_time=1.5,
        )
        hold_for(self, self.NARRATION, "power", used=1.1 + 1.5 + 0.35)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        anchor = watt_anchor(2060, compare="heater", title=tr("uninsulated", "ungedämmt"), color=PASTEL_RED)
        anchor.scale(0.68).move_to(np.array([5.20, 0.60, 0.0]))
        self.play(FadeIn(anchor, shift=LEFT * 0.15), run_time=1.1)
        hold_for(self, self.NARRATION, "outro", used=1.1 + 0.35)

        for mob in (facade, q_gauge["fill"]):
            mob.clear_updaters()
        courses.clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
