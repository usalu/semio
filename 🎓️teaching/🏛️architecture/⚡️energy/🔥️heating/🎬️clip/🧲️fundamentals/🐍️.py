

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
PARTITION_LAYERS = _manim_module.PARTITION_LAYERS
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
load_vo_timing = _manim_module.load_vo_timing
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)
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
# and only change the mechanism drawn on it. The radiator hangs in side view on
# the partition opposite the exterior wall, so the room-air loop and the
# radiator's rays cross the whole free room; the occupant lives in the next room
# behind that partition, where no flow path passes. Coordinates are design
# units; ``_stage(scale=…)`` shrinks the whole section about ``STAGE_PIVOT``
# when a beat needs the
# formula band, and ``stage["p"]`` / ``stage["fit"]`` map later drawings onto it.
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
THETA_I, THETA_E = int(_example.THETA_I_WINTER_C), int(_example.THETA_E_WINTER_C)
FLOOR_Y, CEIL_Y = -1.25, 1.75
SLAB = 0.22
ROOF = 0.5
PARTITION = 0.2
ROOM_X0, WALL_X0, WALL_X1, OUT_X1 = -4.9, -0.24, 0.24, 6.3
LABEL_Y = -1.86
STAGE_PIVOT = np.array([0.0, 2.0, 0.0])
BLEED_X = 8.6
_ROOM_METRE = room_metre(CEIL_Y - FLOOR_Y)
RADIATOR = (ROOM_X0, FLOOR_Y + 0.1 * _ROOM_METRE, ROOM_X0 + 0.135 * _ROOM_METRE, FLOOR_Y + 0.71 * _ROOM_METRE)
RADIATOR_X = (RADIATOR[0] + RADIATOR[2]) / 2
OCCUPANT_X = -6.52
HOT = PASTEL_RED
STARS = ((5.85, 2.08), (6.6, 1.45), (4.9, 0.6), (6.45, 0.7), (4.7, -0.15), (6.75, 0.05), (6.3, 1.8))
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
    """🔲 Catalog panel radiator in side view, hung on the partition with its feet on the floor slab — the section cuts the room, so the panel is seen from its narrow side."""
    return staffage("shared-radiator-winter", unit=_ROOM_METRE * scale, anchor=p(ROOM_X0, FLOOR_Y))


def _rings(centres, clock, gate, *, r_max: float, color, start: float, sweep: float, rings: int = 3, period: float = 1.5):
    """♨️ Long-wave rings that spread from warm points for as long as the scene clock runs, so they neither blink nor restart between clauses; ``start`` and ``sweep`` keep them off the surface behind the source and ``gate`` (0–1) fades them."""
    centres = [np.array(c, dtype=float) for c in centres]
    arcs = VGroup(*[Arc(radius=0.05, start_angle=start, angle=sweep, arc_center=c, color=color, stroke_width=2, stroke_opacity=0.0)
                    for c in centres for _ in range(rings)])

    def update(group):
        base = clock.get_value() / period
        for i, arc in enumerate(group):
            u = (base + (i % rings) / rings) % 1.0
            arc.become(Arc(radius=0.05 + r_max * u, start_angle=start, angle=sweep, arc_center=centres[i // rings], color=color,
                           stroke_width=2, stroke_opacity=0.7 * (1.0 - u) * min(1.0, u / 0.12) * gate.get_value()))

    return arcs.add_updater(update)


def _halo(p, scale: float, clock, gate):
    """🔥 The heat of the radiator: rings off its room-side top edge, open towards the room and never through the partition."""
    return _rings([p(RADIATOR[2], RADIATOR[3] - 0.16)], clock, gate, r_max=0.5 * scale, color=HOT, start=-0.42 * PI, sweep=0.92 * PI)


def _passer_by(p, scale: float):
    """🚶 Catalog passer-by standing in the snow outside, turned to the house — the true-metre person for the cold side."""
    return staffage_motion("heating-fundamentals-passer-by", unit=_ROOM_METRE * scale, anchor=p(PASSER_X, FLOOR_Y), mirror=True)


def _occupant(p, scale: float, x=OCCUPANT_X):
    """🧍 Handcrafted occupant in the animated thermal view, breathing on the floor."""
    return staffage_motion("shared-person-winter", unit=_ROOM_METRE * scale, anchor=p(x, FLOOR_Y))


BACKGROUND_OPACITY = 0.5


def _bookshelf(p, scale: float):
    """📚 Catalog bookshelf in the next room, its back against the partition, at the stage metre and clear of every flow path.

    @see ../../../🏗️authoring/🎨️visuals/🐍️.py — ``furnish``
    """
    foot = p(ROOM_X0 - PARTITION, FLOOR_Y)
    shelf = furnish("ventilation-furnishing-bookshelf", _ROOM_METRE * scale, foot[1], right=foot[0] - 0.02)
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
    """❄️ Ground outside — frozen soil in the cut with two horizontal layer lines, level with the floor slab, under a drifted snow cover."""
    bottom = FLOOR_Y - SLAB
    soil = _box(WALL_X1, bottom, BLEED_X, FLOOR_Y, stroke_width=0, fill_color=semio_color("dark-5-7"), fill_opacity=1.0)
    layers = VGroup(*[Line(np.array([WALL_X1, bottom + SLAB * f, 0.0]), np.array([BLEED_X, bottom + SLAB * f, 0.0]), color=semio_color("gray"),
                           stroke_width=1.1, stroke_opacity=0.6) for f in (1 / 3, 2 / 3)])
    line = Line(np.array([WALL_X1, FLOOR_Y, 0.0]), np.array([BLEED_X, FLOOR_Y, 0.0]), color=PASTEL_WHITE, stroke_width=1.6, stroke_opacity=0.7)
    return VGroup(soil, layers, _snow_cap(WALL_X1, BLEED_X, FLOOR_Y, 0.09), line)


def _haze():
    """🌫️ Soft temperature field behind the section: warm air banked under the ceiling, chilled air along the inner wall face, a cold night rising off the snow."""
    rows, cols = 8, 6
    height = (CEIL_Y - FLOOR_Y) / rows
    warm = [_box(-BLEED_X, FLOOR_Y + k * height, WALL_X0, FLOOR_Y + (k + 1) * height, stroke_width=0, fill_color=PASTEL_ORANGE,
                 fill_opacity=0.03 + 0.11 * (k + 0.5) / rows) for k in range(rows)]
    reach = 0.7
    chill = [_box(WALL_X0 - (k + 1) * reach / cols, FLOOR_Y, WALL_X0 - k * reach / cols, CEIL_Y, stroke_width=0, fill_color=PASTEL_BLUE,
                  fill_opacity=0.12 * (1 - (k + 0.5) / cols)) for k in range(cols)]
    top, sky = CEIL_Y + ROOF, 8
    night = [_box(WALL_X1, FLOOR_Y + k * (top - FLOOR_Y) / sky, BLEED_X, FLOOR_Y + (k + 1) * (top - FLOOR_Y) / sky, stroke_width=0,
                  fill_color=PASTEL_BLUE, fill_opacity=0.11 * (1 - (k + 0.5) / sky)) for k in range(sky)]
    return VGroup(*warm, *chill, *night)


def _stage(*, scale: float = 1.0):
    """🏠 Next room | partition | heated room | layered exterior wall | winter night — the section Beats 1–5 share; floor, roof and ground run on past the frame."""
    room = _box(ROOM_X0, FLOOR_Y, WALL_X0, CEIL_Y, stroke_width=0, fill_opacity=0.0)
    night = _box(WALL_X1, FLOOR_Y, OUT_X1, CEIL_Y + ROOF, stroke_width=0, fill_opacity=0.0)
    floor = section_material(_box(-BLEED_X, FLOOR_Y - SLAB, WALL_X0, FLOOR_Y))
    ceiling = section_material(_box(-BLEED_X, CEIL_Y, WALL_X0, CEIL_Y + ROOF))
    side = section_material(_box(ROOM_X0 - PARTITION, FLOOR_Y, ROOM_X0, CEIL_Y))
    snow = _ground()
    wall = _brick_wall()
    sky = _night_sky()
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    detail = VGroup(
        construction_layers(box(floor), FLOOR_LAYERS, "top"),
        construction_layers(box(ceiling), ROOF_LAYERS, "bottom"),
        construction_layers(box(side), PARTITION_LAYERS, "right"),
        construction_layers(box(wall["core"]), STAGE_WALL_LAYERS, "left"),
    )

    def p(x, y):
        return STAGE_PIVOT + scale * np.array([x, y - STAGE_PIVOT[1], 0.0])

    radiator = _radiator(p, scale)
    occupant = _occupant(p, scale)
    shelf = _bookshelf(p, scale)
    passer = _passer_by(p, scale)
    haze = _haze()
    roof_snow = _snow_cap(-BLEED_X, WALL_X1, CEIL_Y + ROOF, 0.07)
    clock, halo_gate = _clock.scene_timer(), ValueTracker(0.0)
    halo = _halo(p, scale, clock, halo_gate)

    ti = Text(tr(f"inside {THETA_I} °C", f"innen {THETA_I} °C"), font_size=BODY_FONT_SIZE, color=PASTEL_ORANGE)
    ti.move_to(np.array([(ROOM_X0 + WALL_X0) / 2, LABEL_Y, 0.0]))
    te = Text(tr(f"outside {THETA_E} °C", f"außen {THETA_E} °C"), font_size=BODY_FONT_SIZE, color=PASTEL_BLUE)
    day = Text(tr("example winter day", "Beispiel-Wintertag"), font_size=LABEL_FONT_SIZE, color=semio_color("light-5-9"))
    VGroup(te, day).arrange(RIGHT, buff=0.35).move_to(np.array([3.35, LABEL_Y, 0.0]))
    dth = place_math(_dtheta_label(THETA_I - THETA_E), np.array([0.0, ti.get_bottom()[1], 0.0]), "center")

    shell = VGroup(room, night, floor, ceiling, side, snow)
    material = section_assembly(floor, ceiling, side, wall["core"])
    construction = VGroup(haze, room, night, snow, material, detail, wall["tint"], roof_snow)
    group = VGroup(construction, sky, ti, te, day, dth)
    group.scale(scale, about_point=STAGE_PIVOT)
    group.add(shelf, radiator, occupant, passer)

    def fit(mob):
        return mob.scale(scale, about_point=STAGE_PIVOT)

    return {
        "room": room, "night": night, "shell": shell, "wall": wall, "radiator": radiator,
        "material": material, "detail": detail, "construction": construction,
        "occupant": occupant, "sky": sky, "ti": ti, "te": te, "day": day, "dth": dth,
        "clock": clock, "halo": halo, "halo_gate": halo_gate,
        "furniture": VGroup(shelf, radiator, occupant, passer, sky), "shelf": shelf, "passer": passer, "haze": haze,
        "group": group, "p": p, "fit": fit, "s": scale,
    }


def _show_stage(scene, stage, *, labels=True, drawn=False, run_time: float = 1.4):
    """🎬 Draw the section in a fixed order: spaces, slabs and wall (``drawn``: they already came with the title), then furniture and labels; from then on the radiator gives off its heat without a break."""
    if not drawn:
        scene.play(FadeIn(stage["construction"]), run_time=run_time)
    scene.add(stage["clock"], stage["halo"])
    extra = [FadeIn(stage["ti"]), FadeIn(stage["te"]), FadeIn(stage["day"])] if labels else []
    scene.play(FadeIn(stage["furniture"]), stage["halo_gate"].animate.set_value(1.0), *extra, run_time=0.8)
    if drawn:
        scene.wait(run_time)
    return run_time + 0.8


def _still(stage, *more):
    """🛑 Freeze the scene clock, the radiator's rings and every further live drawing at the end of a beat."""
    for mob in (stage["halo"], stage["clock"], *more):
        mob.clear_updaters()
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
RISE_PTS = [(-4.79, -0.34), (-4.78, 0.55), (-4.52, 1.24), (-3.85, 1.50),
            (-2.5, 1.52)]
RETURN_PTS = [(-1.65, -1.06), (-3.1, -1.07), (-4.15, -1.07), (-4.5, -0.98), (-4.64, -0.7), (-4.79, -0.34)]


LOOP_CENTRE = (-2.86, 0.22)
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
ARROW_TS = (0.1, 0.27, 0.5, 0.64, 0.8, 0.9)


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
    centre = p(2.75, 1.0)
    panel = RoundedRectangle(corner_radius=0.1, width=3.2, height=1.95, stroke_color=semio_color("gray"), stroke_width=1.6,
                             fill_color=P_DEEP_DARK, fill_opacity=0.94).move_to(centre)
    title = Text(tr("Air parcel", "Luftpaket"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE)
    title.move_to(centre + UP * 0.66 + LEFT * 1.25, aligned_edge=LEFT)
    swatch = Circle(radius=0.09, stroke_color=PASTEL_WHITE, stroke_width=2.0, fill_opacity=0.95).move_to(centre + UP * 0.66 + RIGHT * 1.2)
    card = VGroup(panel, title, swatch)

    def fade(m):
        g = gate.get_value()
        panel.set_fill(opacity=0.94 * g).set_stroke(opacity=g)
        title.set_opacity(g)
        swatch.set_fill(color_fn(float(np.clip(progress(), 0.0, 0.999))), opacity=0.95 * g).set_stroke(opacity=g)

    card.add_updater(fade)
    fade(card)
    left = centre[0] - 1.25
    theta = _live(lambda: rf"\theta = {label_number(_air_theta(progress()))}\,\mathrm{{°C}}", np.array([left, centre[1] + 0.1, 0.0]),
                  size=BODY_FONT_SIZE, color=PASTEL_WHITE, gate=gate)
    rho = _live(lambda: rf"\rho = {label_number(_air_density(_air_theta(progress())), 2)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}}",
                np.array([left, centre[1] - 0.52, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE, gate=gate)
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
    """🌬️ Wind lanes: in from the right in front of the passer-by, up along the facade, away into the night."""
    lanes = []
    for k, off in enumerate((0.0, 0.24, 0.48)):
        pts = [(4.9, -0.95 + 0.35 * k), (3.0, -0.95 + 0.35 * k), (1.5 + off, -0.65 + 0.25 * k),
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


def _pulses(stage, pairs, run_time: float):
    """✨ Bright packets running along the rays, surface to surface."""
    return [pulse_flashes(_ir_paths(stage, pairs), PASTEL_YELLOW, repeats=max(1, int(run_time / 1.3)), width=6.0)]


def _wall_emission(stage, gate):
    """🌌 The outer wall face gives off its own long-wave heat to the night — rings that only open outwards."""
    return _rings([stage["p"](WALL_X1 + 0.03, y) for y in (-0.45, 0.45, 1.35)], stage["clock"], gate, r_max=0.45 * stage["s"],
                  color=PASTEL_BLUE, start=-PI / 2, sweep=PI)


INNER_RAYS = [((RADIATOR[2] + 0.03, a), (WALL_X0 - 0.02, b)) for a, b in ((-0.90, -0.45), (-0.78, 0.13), (-0.66, 0.71), (-0.54, 1.30))]
OUTER_RAYS = [((WALL_X1 + 0.02, y), (WALL_X1 + 2.02, y + 0.80)) for y in (-0.75, -0.15, 0.45, 1.05)]
#endregion


#region Wall temperature
def _tint_wall(stage, opacity: float = 0.22):
    """🌡️ Animation that colours the masonry warm inside ➜ cold outside — the gradient conduction runs down."""
    return stage["wall"]["tint"].animate.set_fill(opacity=opacity)


def _lines_to(mobs, opacity: float):
    """🌫️ Bring drawn lines to one stroke opacity without ever filling a closed curve — what a clause does not talk about steps back."""
    return [m.animate.set_stroke(opacity=opacity) for m in mobs]
#endregion


#region Route strip
ROUTE_COLORS = (PASTEL_RED, PASTEL_CYAN, PASTEL_YELLOW)


def _route_strip(active: int | None = None):
    """🧭 Leitung · Konvektion · Strahlung in three equal boxes under the heading — each keeps its colour through the module, the ones a beat is not about are dimmed."""
    names = (tr("Conduction", "Leitung"), tr("Convection", "Konvektion"), tr("Radiation", "Strahlung"))
    labels = [Text(n, font_size=LABEL_FONT_SIZE, color=c) for n, c in zip(names, ROUTE_COLORS)]
    width, height = max(t.width for t in labels) + 0.36, max(t.height for t in labels) + 0.22
    strip = VGroup(*[VGroup(Rectangle(width=width, height=height, stroke_color=c, stroke_width=2.4, fill_color=c, fill_opacity=0.08), t)
                     for t, c in zip(labels, ROUTE_COLORS)])
    for box, label in strip:
        label.move_to(box)
    strip.arrange(RIGHT, buff=0.2).move_to(np.array([-6.83, 2.93, 0.0]), aligned_edge=LEFT)
    if active is not None:
        for i, (box, label) in enumerate(strip):
            if i != active:
                box.set_stroke(opacity=0.3).set_fill(opacity=0.0)
                label.set_opacity(0.35)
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
def _split_readout(readout, digits: int):
    """🔢 A temperature readout as its words with unit and its digits — the words morph, the digits cross-fade, so no blended number ever shows."""
    glyphs = [glyph for glyph in readout if glyph.get_fill_opacity() > 0]
    cut = len(glyphs) - 2
    return VGroup(*glyphs[:cut - digits], *glyphs[cut:]), VGroup(*glyphs[cut - digits:cut])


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


def _air_pockets(bounds, *, seed: int = 5, per_unit: float = 9.0, radii=(0.03, 0.07)):
    """🫧 Small hollow circles for the still air enclosed in insulation, scattered without touching each other or the edges of ``bounds`` = (x0, x1, y0, y1); the only drawing an insulation layer carries besides its tint."""
    x0, x1, y0, y1 = bounds
    rng, found = np.random.default_rng(seed), []
    wanted = int((x1 - x0) * (y1 - y0) * per_unit)
    for _ in range(wanted * 12):
        if len(found) >= wanted:
            break
        r = float(rng.uniform(*radii))
        margin = r + 0.04
        if x1 - x0 <= 2 * margin or y1 - y0 <= 2 * margin:
            continue
        x, y = float(rng.uniform(x0 + margin, x1 - margin)), float(rng.uniform(y0 + margin, y1 - margin))
        if all(np.hypot(x - a, y - b) > r + c + 0.05 for a, b, c in found):
            found.append((x, y, r))
    return VGroup(*[Circle(radius=r, stroke_color=PASTEL_CYAN, stroke_width=1.3, stroke_opacity=0.65, fill_opacity=0.0).move_to(np.array([x, y, 0.0])) for x, y, r in found])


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
         "Let us start with the basics. Before we calculate how much heat a building loses, we look at how heat moves at all.",
         "Fangen wir mit den Grundlagen an. Bevor wir berechnen, wie viel Wärme ein Gebäude verliert, sehen wir uns an, wie sie sich überhaupt bewegt."),
        ("setup",
         "Here is the whole problem in one picture: a heated room at 20 °C, our example winter day at 0 °C, and the exterior wall in between.",
         "Hier steht das ganze Problem in einem Bild: ein Raum mit 20 °C, draußen unser Wintertag mit 0 °C und dazwischen die Außenwand."),
        ("driver",
         r"Indoors minus outdoors gives the temperature difference $\Delta\theta = 20\,\mathrm{K}$. It is the only driver: without a difference there is no heat flow.",
         r"Innen minus außen ergibt die Temperaturdifferenz $\Delta\theta = 20\,\mathrm{K}$. Sie ist der einzige Antrieb: Ohne Unterschied gibt es keinen Wärmestrom."),
        ("direction",
         "This driver always acts from warm to cold. The wall warms on the inside, stays cold on the outside, and the difference shrinks a little.",
         "Dieser Antrieb wirkt immer von warm nach kalt. Die Wand wird dabei innen warm und bleibt außen kalt, und der Unterschied wird etwas kleiner."),
        ("never",
         "The reverse never happens on its own, says the second law of thermodynamics. That is why the heating has to replace the loss.",
         "Umgekehrt geschieht das nie von allein, so sagt es der zweite Hauptsatz der Thermodynamik. Deshalb muss die Heizung den Verlust ersetzen."),
        ("three",
         "For this crossing heat has exactly three ways: conduction, convection and radiation. Everything that follows builds on these three.",
         "Für ihren Übergang hat die Wärme genau drei Wege: Leitung, Konvektion und Strahlung. Auf diesen drei Wegen baut alles Weitere auf."),
    ]
    TOPIC_ENDS = ("driver", "never")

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
        dt = ValueTracker(0.0)
        haze_levels = [(m, m.get_fill_opacity()) for m in stage["haze"]]
        stage["haze"].set_opacity(0.0)
        stage["haze"].add_updater(lambda _g: [m.set_fill(opacity=o * min(1.0, dt.get_value() / (THETA_I - THETA_E))) for m, o in haze_levels])
        ramp = lambda v: interpolate_color(ManimColor(PASTEL_BLUE), ManimColor(PASTEL_ORANGE), v)
        level_in, level_out, gate_in, gate_out = ValueTracker(THETA_I / 25), ValueTracker(THETA_E / 25), ValueTracker(0.0), ValueTracker(0.0)
        thermo_in = thermometer_glyph(p(-2.2, -0.12), height=0.8, ramp=ramp, tracker=level_in, gate=gate_in)
        thermo_out = thermometer_glyph(p(3.0, -0.12), height=0.8, ramp=ramp, tracker=level_out, gate=gate_out)
        dth_live = _live(
            lambda: _dtheta_src(dt.get_value()),
            np.array([stage["wall"]["core"].get_center()[0], stage["ti"].get_bottom()[1], 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="center",
        )
        heat_lanes = [stage["fit"](_path([(-4.35, y), (4.6, y)])) for y in (-0.88, -0.45, 1.0, 1.4)]
        heat_guides = flow_guides(heat_lanes, HOT, opacity=0.18)
        reverse = _flow_arrow(p(1.75, 0.25), p(-1.65, 0.25), PASTEL_BLUE)
        no_mark = VGroup(
            Circle(radius=0.37, color=PASTEL_RED, stroke_width=5),
            Line(UP * 0.26 + LEFT * 0.26, DOWN * 0.26 + RIGHT * 0.26, color=PASTEL_RED, stroke_width=5),
        ).move_to(p(0.0, 0.25))
        routes = _route_strip()
        wall_frame = SurroundingRectangle(stage["wall"]["core"], color=PASTEL_RED, buff=0.05, stroke_width=3.5)
        law = chip(tr("The second law of thermodynamics", "Der zweite Hauptsatz der Thermodynamik"),
                   PASTEL_YELLOW, font_size=LABEL_FONT_SIZE).move_to(np.array([0.0, 2.75, 0.0]))
        makeup = Text(tr("heating replaces\nthe loss", "Heizung ersetzt\nden Verlust"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE,
                      line_spacing=0.7).move_to(p(-3.7, 0.3))
        through_lanes = _through(stage)
        through = flow_guides(through_lanes, HOT, opacity=0.8, width=3.0)
        loop, loop_color = _loop(stage)
        loop_gate = ValueTracker(0.0)
        roll = _stream(loop, loop_color, stage["clock"], loop_gate, n=18, period=7.0)
        rays = _ir_rays(stage, INNER_RAYS)

        def heat(rt):
            return [flow_animation([(heat_lanes, HOT, PASTEL_BLUE)], waves=4, radius=0.07, cycles=rt / 2.6)]

        def three_ways(rt):
            return [flow_animation([(through_lanes, HOT, PASTEL_BLUE)], waves=2, radius=0.06, cycles=rt / 1.6), *_pulses(stage, INNER_RAYS, rt)]

        shown = _show_stage(self, stage, labels=False)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + shown)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "setup"))
        self.wait(1.2)
        self.add(thermo_in["column"], thermo_out["column"])
        self.play(FadeIn(stage["ti"]), FadeIn(thermo_in["group"]), gate_in.animate.set_value(1.0), run_time=0.7)
        self.wait(1.4)
        self.play(FadeIn(stage["te"]), FadeIn(stage["day"]), FadeIn(thermo_out["group"]), gate_out.animate.set_value(1.0), run_time=0.7)
        self.wait(1.4)
        self.play(Create(wall_frame), run_time=0.6)
        hold_for(self, self.NARRATION, "setup")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "driver"))
        self.add(dth_live)
        self.play(FadeOut(wall_frame), dt.animate.set_value(THETA_I - THETA_E), run_time=1.6)
        self.play(Indicate(dth_live, color=PASTEL_YELLOW, scale_factor=1.2), run_time=0.9)
        hold_for(self, self.NARRATION, "driver")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "direction"))
        self.play(Create(heat_guides), run_time=0.6)
        self.play(*heat(3.2), _tint_wall(stage), run_time=3.2)
        (ti_words, ti_digits), (cool_words, cool_digits) = _split_readout(stage["ti"], 2), _split_readout(ti_cool, 2)
        back_words, back_digits = _split_readout(stage["ti"].copy(), 2)
        self.remove(stage["ti"])
        self.add(ti_words, ti_digits)
        self.play(*heat(2.4), morphs.transition("heating.fundamentals.direction.indoor-readout", source=ti_words, target=cool_words),
                  FadeOut(ti_digits, rate_func=squish_rate_func(smooth, 0.1, 0.45)), FadeIn(cool_digits, rate_func=squish_rate_func(smooth, 0.55, 0.9)),
                  dt.animate.set_value(19), level_in.animate.set_value(19 / 25), run_time=2.4)
        hold_for(self, self.NARRATION, "direction", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "never"))
        self.play(GrowArrow(reverse), *heat(0.8), run_time=0.8)
        self.play(Create(no_mark), reverse.animate.set_stroke(color=PASTEL_WHITE, opacity=0.22), FadeIn(law), *heat(0.7),
                  run_time=0.7)
        self.play(*heat(3.4), run_time=3.4)
        self.play(FadeIn(makeup, shift=UP * 0.1), Indicate(stage["radiator"], color=PASTEL_ORANGE, scale_factor=1.12),
                  morphs.transition("heating.fundamentals.never.indoor-restored", source=cool_words, target=back_words),
                  FadeOut(cool_digits, rate_func=squish_rate_func(smooth, 0.1, 0.45)), FadeIn(back_digits, rate_func=squish_rate_func(smooth, 0.55, 0.9)),
                  dt.animate.set_value(THETA_I - THETA_E), level_in.animate.set_value(THETA_I / 25), *heat(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "never", during=heat)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "three"))
        self.play(FadeOut(reverse), FadeOut(no_mark), FadeOut(law), FadeOut(makeup), FadeOut(heat_guides), FadeOut(thermo_in["group"]), FadeOut(thermo_out["group"]),
                  gate_in.animate.set_value(0.0), gate_out.animate.set_value(0.0), run_time=0.6)
        self.wait(1.8)
        self.add(roll)
        self.play(FadeIn(routes[0], shift=UP * 0.1), Create(through), run_time=0.9)
        self.play(FadeIn(routes[1], shift=UP * 0.1), loop_gate.animate.set_value(1.0), *three_ways(0.9)[:1], run_time=0.9)
        self.play(FadeIn(routes[2], shift=UP * 0.1), LaggedStart(*[Create(r) for r in rays], lag_ratio=0.15), *three_ways(0.9)[:1], run_time=0.9)
        hold_for(self, self.NARRATION, "three", during=three_ways)

        _still(stage, roll)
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
         "Let us look at the first way more closely: conduction. It happens inside the solid material, here in the masonry itself.",
         "Sehen wir uns den ersten Weg genauer an, die Wärmeleitung. Sie findet im festen Stoff statt, hier im Mauerwerk selbst."),
        ("lattice",
         "Under the magnifier we see what such a brick is made of: a lattice of particles, each of them bound firmly to its place.",
         "Unter der Lupe sehen wir, woraus so ein Ziegel besteht: aus einem Gitter von Teilchen, und jedes davon ist fest an seinen Platz gebunden."),
        ("relay",
         "On the warm side the particles vibrate harder, and each one knocks its neighbour. In this way the energy travels along the whole chain.",
         "Auf der warmen Seite schwingen die Teilchen stärker, und jedes stößt seinen Nachbarn an. So wandert die Energie die ganze Kette entlang."),
        ("stayput",
         "Let us follow a single particle: it never leaves its place. Only the energy moves through the wall, not the material.",
         "Verfolgen wir dabei ein einzelnes Teilchen: Es verlässt seinen Platz nie. Durch die Wand wandert nur die Energie, nicht das Material."),
        ("symbol",
         r"The heat flow that passes through the solid in this way gets its own symbol. We call it $\dot{Q}_{\mathrm{k}}$.",
         r"Der Wärmestrom, der so durch den Feststoff fließt, bekommt ein eigenes Zeichen. Wir nennen ihn $\dot{Q}_{\mathrm{k}}$."),
    ]
    TOPIC_ENDS = ("stayput",)

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Conduction — energy without material transport", "Wärmeleitung — Energie ohne Materialtransport"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=0)
        lens = _lens(stage)
        lat = _lattice(lens)
        marker = DashedVMobject(Circle(radius=0.32, color=semio_color("light-gray"), stroke_width=3).move_to(lens["c"]), num_dashes=16)
        lane = _path([(-1.0, 2.6), (1.4, 2.6)])
        energy = flow_guides([lane], HOT, opacity=0.45, width=3.0)
        energy_tag = Text(tr("Energy", "Energie"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).next_to(energy, RIGHT, buff=0.2)
        lane_k = _path([(-0.95, 0.25), (0.95, 0.25)])
        energy_k = flow_guides([lane_k], HOT, opacity=0.6, width=4.0)
        solid = SurroundingRectangle(stage["wall"]["core"], color=PASTEL_RED, buff=0.05, stroke_width=3.5)

        def flow(rt, track=lane):
            return [flow_animation([([track], HOT, PASTEL_BLUE)], waves=3, radius=0.07, cycles=rt / 1.4)]

        clock = stage["clock"]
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

        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(stage["construction"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)
        _show_stage(self, stage, drawn=True, run_time=1.2)
        self.play(FadeIn(routes), Create(solid), run_time=0.8)
        self.play(Create(marker), run_time=0.5)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 1.3)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "lattice"))
        self.play(FadeOut(solid), morphs.transition("heating.fundamentals.lattice.marker-to-lens", source=marker, target=lens["rim"]), FadeIn(lens["disc"]), FadeIn(lens["bands"]),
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
        self.play(*flow(2.0), run_time=2.0)
        lat["group"].clear_updaters()
        sweep.clear_updaters()
        token = _q_token("k", PASTEL_RED).move_to(p(-1.5, 0.25))
        self.remove(sweep)
        self.play(FadeOut(surface_in), FadeOut(surface_out), FadeOut(energy_tag),
                  FadeOut(VGroup(lens["group"], lat["group"], watch_lead, watch_ring, watch_tag)), morphs.transition("heating.fundamentals.symbol.lattice-to-k", source=energy.copy(), target=token),
                  morphs.transition("heating.fundamentals.symbol.energy-to-k-label", source=energy, target=energy_k), run_time=1.4)
        self.play(*flow(0.8, lane_k), run_time=0.8)
        hold_for(self, self.NARRATION, "symbol", during=lambda rt: flow(rt, lane_k))

        _still(stage)
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Convection: the room air loop carries the heat from the radiator to the cold wall
class Beat3_Konvektion(Scene):
    NARRATION = [
        ("label",
         "The second way is convection. Here the material does not stay in place, because moving air carries the heat with it.",
         "Der zweite Weg ist die Konvektion. Hier bleibt der Stoff nicht an seinem Platz, denn bewegte Luft trägt die Wärme mit sich."),
        ("heater",
         "It begins at the radiator: the air warms, becomes lighter and rises. Under the ceiling it flows on to the outer wall.",
         "Am Heizkörper beginnt es: Die Luft erwärmt sich, wird leichter und steigt auf. Unter der Decke strömt sie weiter zur Außenwand."),
        ("wall",
         "At the cold outer wall this is reversed. The air hands its heat to the wall, becomes heavier and sinks.",
         "An der kalten Außenwand kehrt sich das um. Die Luft gibt ihre Wärme an die Wand ab, wird dadurch schwerer und sinkt nach unten."),
        ("floor",
         "Along the floor it flows back to the radiator. This makes a closed loop that keeps carrying new heat to the wall.",
         "Am Boden strömt sie zum Heizkörper zurück. So entsteht eine geschlossene Walze, die laufend neue Wärme an die Wand trägt."),
        ("symbol",
         r"The heat that moving air carries in the room is called $\dot{Q}_{\mathrm{c}}$. How air is exchanged with outdoors is shown in the ventilation video.",
         r"Die Wärme, die bewegte Luft im Raum trägt, nennen wir $\dot{Q}_{\mathrm{c}}$. Wie Luft mit außen ausgetauscht wird, zeigt das Lüftungsvideo."),
    ]
    TOPIC_ENDS = ("floor",)

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Convection — moving air carries the heat", "Konvektion — bewegte Luft trägt die Wärme"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=1)
        clock = stage["clock"]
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
        air_gate, air_color = ValueTracker(0.0), ManimColor(semio_color("light-5-9"))
        room_air = _stream(loop, lambda _t: air_color, clock, air_gate, n=16, period=7.0)
        down = _downdraught(stage)
        down_on, down_levels = ValueTracker(0.0), [m.get_fill_opacity() for m in down]
        down.set_opacity(0.0)
        down.add_updater(lambda g: [m.set_fill(opacity=2.2 * o * down_on.get_value()) for m, o in zip(g, down_levels)])
        warm_tag = Text(tr("warm, light", "warm, leicht"), font_size=LABEL_FONT_SIZE, color=HOT).move_to(p(-3.2, 0.62))
        cold_tag = Text(tr("cold, heavy", "kalt, schwer"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(p(-2.5, -0.2))
        hand_lanes = [stage["fit"](_path([(-0.86, y), (WALL_X0 + 0.02, y)])) for y in (0.95, 0.35, -0.25, -0.85)]
        hand_guides = flow_guides(hand_lanes, PASTEL_ORANGE, opacity=0.55, width=2.4)

        def handover(rt):
            return [flow_animation([(hand_lanes, PASTEL_ORANGE, PASTEL_BLUE)], waves=2, radius=0.055, cycles=rt / 1.8)]

        card_gate = ValueTracker(0.0)
        parcel = _parcel(stage, loop, loop_color, _parcel_progress(reach, clock, 7.0), card_gate)

        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(stage["construction"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)
        _show_stage(self, stage, drawn=True, run_time=1.2)
        self.add(down, lines, heads, streams, parcel["lives"], room_air)
        self.play(FadeIn(routes), air_gate.animate.set_value(0.75), run_time=0.8)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "heater"))
        self.add(parcel["marker"], parcel["card"])
        self.play(FadeIn(warm_tag), Create(rise_guide), air_gate.animate.set_value(0.0), gate.animate.set_value(1.0), card_gate.animate.set_value(1.0), run_time=0.6)
        self.play(reach.animate.set_value(ts[1] + 0.02), run_time=4.0, rate_func=linear)
        hold_for(self, self.NARRATION, "heater")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "wall"))
        self.play(morphs.transition("heating.fundamentals.wall.rise-to-loop", source=rise_guide, target=loop_guide), FadeIn(cold_tag),
                  down_on.animate.set_value(1.0), reach.animate.set_value(ts[1] + 0.12), run_time=0.8)
        self.play(LaggedStart(*[Create(g) for g in hand_guides], lag_ratio=0.2), _tint_wall(stage, 0.3), reach.animate.set_value(ts[2] + 0.02), run_time=4.5, rate_func=linear)
        hold_for(self, self.NARRATION, "wall", during=handover)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "floor"))
        self.play(reach.animate.set_value(1.06), *handover(4.0), run_time=4.0, rate_func=linear)
        hold_for(self, self.NARRATION, "floor", during=handover)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "symbol"))
        token = _q_token("c", PASTEL_CYAN).move_to(p(-2.85, 0.25))
        carrier = Dot(parcel["marker"].get_center(), radius=0.085, color=PASTEL_CYAN)
        self.remove(loop_guide)
        self.play(FadeOut(warm_tag), FadeOut(cold_tag), run_time=0.4)
        self.play(*handover(1.4), run_time=1.4)
        self.play(morphs.transition("heating.fundamentals.symbol.loop-to-c", source=carrier, target=token),
                  card_gate.animate.set_value(0.0), *handover(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "symbol", during=handover)

        _still(stage, room_air, streams, lines, heads, down, parcel["marker"], parcel["card"])

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 – Radiation: surface to surface, with or without air
AIR_TAG_AT = (-3.45, 1.05)


def _room_air(stage, n: int = 30, seed: int = 9):
    """💨 Free air particles drifting in the room, kept clear of the radiator and the label."""
    rng = np.random.default_rng(seed)
    x0, y0, x1, y1 = RADIATOR
    pts = []
    while len(pts) < n:
        x, y = float(rng.uniform(ROOM_X0 + 0.2, WALL_X0 - 0.15)), float(rng.uniform(FLOOR_Y + 0.15, CEIL_Y - 0.15))
        if x0 - 0.15 < x < x1 + 0.15 and y < y1 + 0.15:
            continue
        if abs(x - AIR_TAG_AT[0]) < 1.05 and abs(y - AIR_TAG_AT[1]) < 0.4:
            continue
        pts.append((x, y))
    dots = VGroup(*[Dot(stage["p"](x, y), radius=0.035, color=semio_color("light-5-9"), fill_opacity=0.85) for x, y in pts])
    homes = [d.get_center() for d in dots]
    phases = rng.uniform(0, TAU, size=(n, 2))
    clock = stage["clock"]

    def drift(group):
        t = clock.get_value()
        for d, h, (a, b) in zip(group, homes, phases):
            d.move_to(h + 0.07 * np.array([np.sin(2.3 * t + a), np.cos(1.9 * t + b), 0.0]))

    dots.add_updater(drift)
    return dots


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
    x0, x1, y, h = -5.6, 5.6, -0.85, 0.42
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
               math_label(label_number(um, 1 if um < 1 else 0), np.array([X(um), y - 0.42, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY))
        for um in (0.2, 1.0, 10.0, 50.0)
    ])
    names = VGroup(
        Text("UV", font_size=LABEL_FONT_SIZE, color=PASTEL_PURPLE).move_to(np.array([X(0.26), y + h + 0.28, 0.0])),
        Text(tr("visible light", "sichtbares Licht"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([X(0.7), y + h + 0.28, 0.0])),
        Text(tr("infrared = thermal radiation", "Infrarot = Wärmestrahlung"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([X(6.0), y + h + 0.28, 0.0])),
    )
    axis = math_label(tr(r"\text{wavelength}\;\lambda\;\text{in}\;\mu\mathrm{m}\quad(\text{electromagnetic waves})",
                         r"\text{Wellenlänge}\;\lambda\;\text{in}\;\mu\mathrm{m}\quad(\text{elektromagnetische Wellen})"),
                      np.array([0.0, y - 0.92, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY)
    heading = Text(tr("Light and heat are the same kind of wave", "Licht und Wärmestrahlung sind dieselbe Wellenart"),
                   font_size=BODY_FONT_SIZE, color=PASTEL_YELLOW).move_to(np.array([0.0, 2.35, 0.0]))
    marks = VGroup(
        _planck_mark(SUN_K, X, y + h + 0.6, 1.0, PASTEL_YELLOW, tr("Sun (5800 K): short-wave", "Sonne (5800 K): kurzwellig"),
                     tr("maximum at 0.5 µm", "Maximum bei 0,5 µm")),
        _planck_mark(ROOM_K, X, y + h + 0.6, 1.0, PASTEL_ORANGE, tr("Room surfaces (20 °C): long-wave", "Raumflächen (20 °C): langwellig"),
                     tr("maximum at 9.9 µm", "Maximum bei 9,9 µm")),
    )
    base = VGroup(bands, ticks, names, axis, heading)
    return {"base": base, "marks": marks, "group": VGroup(base, marks)}


def _wave_row(clock, gate, *, y: float, amplitude: float, length: float, color: str, name: str):
    """〰️ One travelling electromagnetic wave with its name at the left and its wavelength λ measured from crest to crest — light and heat radiation drawn as the same thing with a different length (not to scale: the real ratio is about twenty)."""
    x0, x1, speed = -2.3, 5.4, 0.45
    k = 2 * PI / length
    wave = VMobject(stroke_color=color, stroke_width=3.4)
    xs = np.linspace(x0, x1, int((x1 - x0) / length * 24) + 1)

    def run(m):
        phase = clock.get_value() * speed
        m.set_points_smoothly([np.array([x, y + amplitude * np.cos(k * (x - x0 - phase)), 0.0]) for x in xs])
        m.set_stroke(opacity=gate.get_value())

    wave.add_updater(run)
    run(wave)
    label = Text(name, font_size=LABEL_FONT_SIZE, color=color, line_spacing=0.7).move_to(np.array([-5.6, y, 0.0]), aligned_edge=LEFT)
    y_dim = y + amplitude + 0.14
    left = x0 + 1.0
    span = VGroup(Line(np.array([left, y_dim, 0.0]), np.array([left + length, y_dim, 0.0]), color=PASTEL_WHITE, stroke_width=2.0),
                  *[Line(np.array([x, y_dim - 0.08, 0.0]), np.array([x, y_dim + 0.08, 0.0]), color=PASTEL_WHITE, stroke_width=2.0) for x in (left, left + length)])
    symbol = math_label(r"\lambda", np.array([left + length + 0.22, y_dim - 0.05, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE)
    return {"wave": wave, "marks": VGroup(label, span, symbol)}


def _sun_card():
    """☀️ The sun, empty space and the earth on one strip: three rays cross the gap in which there is no air at all."""
    x0, x1, y0, y1 = 2.65, 6.75, 0.98, 2.22
    frame = _box(x0, y0, x1, y1, stroke_color=semio_color("gray"), stroke_width=1.6, fill_color=P_DEEP_DARK, fill_opacity=1.0)
    y = 1.72
    sun = Circle(radius=0.24, stroke_width=0, fill_color=PASTEL_YELLOW, fill_opacity=1.0).move_to(np.array([x1 - 0.5, y, 0.0]))
    earth = Circle(radius=0.17, stroke_color=PASTEL_WHITE, stroke_width=1.6, fill_color=PASTEL_BLUE, fill_opacity=0.85).move_to(np.array([x0 + 0.5, y, 0.0]))
    paths = [[np.array([x1 - 0.84, y + d, 0.0]), np.array([x0 + 0.78, y + 0.7 * d, 0.0])] for d in (-0.16, 0.0, 0.16)]
    rays = VGroup(*[radiation_ray(a, b, color=PASTEL_YELLOW, stroke_width=2.2) for a, b in paths])
    names = VGroup(*[Text(t, font_size=LABEL_FONT_SIZE - 3, color=c).move_to(np.array([x, y0 + 0.24, 0.0])) for t, c, x in (
        (tr("Earth", "Erde"), PASTEL_BLUE, x0 + 0.5), (tr("empty space", "leeres Weltall"), PASTEL_WHITE, (x0 + x1) / 2), (tr("Sun", "Sonne"), PASTEL_YELLOW, x1 - 0.5))])
    return {"paths": paths, "body": VGroup(frame, sun, earth, names), "rays": rays, "group": VGroup(frame, sun, earth, names, rays)}


class Beat4_Strahlung(Scene):
    NARRATION = [
        ("label",
         "That leaves the third way, radiation. It is the odd one out, because it needs neither a lattice of particles nor moving air.",
         "Bleibt noch der dritte Weg, die Strahlung. Sie fällt aus der Reihe, denn sie braucht weder ein Teilchengitter noch bewegte Luft."),
        ("waves",
         "Every warm surface emits invisible infrared radiation: the radiator across to the wall, the outer wall out to the cold night sky.",
         "Jede warme Oberfläche sendet unsichtbare Infrarotstrahlung aus: der Heizkörper hinüber zur Wand, die Außenwand hinaus in den Himmel."),
        ("light",
         "This heat radiation is an electromagnetic wave, just like light. Only its wavelength is longer, and so it lies in the infrared.",
         "Diese Wärmestrahlung ist eine elektromagnetische Welle, genau wie das Licht. Nur ihre Wellenlänge ist größer, und darum liegt sie im Infrarot."),
        ("short",
         "The wavelength also separates the sources: the hot sun radiates short-wave, while our room surfaces radiate long-wave.",
         "Wie lang die Welle ist, unterscheidet auch die Quellen: Die heiße Sonne strahlt kurzwellig, unsere Raumflächen strahlen dagegen langwellig."),
        ("vacuum",
         "Back in the room we try a thought experiment: we take the air away. Without air there is no convection any more.",
         "Zurück im Raum machen wir ein Gedankenexperiment: Wir nehmen die Luft weg. Ohne Luft gibt es keine Konvektion mehr."),
        ("still",
         "The radiation still arrives, because it needs no medium. In just this way the heat of the sun reaches us through empty space.",
         "Die Strahlung kommt trotzdem an, denn sie braucht kein Medium. Genau so erreicht uns auch die Wärme der Sonne durch das leere Weltall."),
        ("symbol",
         r"So the third way gets its symbol as well: we call the heat flow by radiation $\dot{Q}_{\mathrm{r}}$.",
         r"Damit bekommt auch der dritte Weg sein Zeichen: Den Wärmestrom durch Strahlung nennen wir $\dot{Q}_{\mathrm{r}}$."),
    ]
    TOPIC_ENDS = ("waves", "short", "still")

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Radiation — needs no medium", "Strahlung — braucht kein Medium"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        stage = _stage()
        p = stage["p"]
        routes = _route_strip(active=2)
        air = _room_air(stage)
        air_tag = Text(tr("Room air", "Raumluft"), font_size=LABEL_FONT_SIZE, color=semio_color("light-5-9")).move_to(p(*AIR_TAG_AT))
        inner = _ir_rays(stage, INNER_RAYS)
        outer = _ir_rays(stage, OUTER_RAYS)
        sky_tag = Text(tr("cold night sky", "kalter Nachthimmel"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(p(3.85, 1.95))
        loop, _ = _loop(stage)
        loop_guide = DashedVMobject(loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, opacity=0.5), num_dashes=46)
        no_air = Text(tr("no air,\nno convection", "ohne Luft\nkeine Konvektion"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED,
                      line_spacing=0.7).move_to(p(-3.45, 0.95))
        no_mark = cross_mark(PASTEL_RED, size=0.16).move_to(p(-1.9, 1.52))
        emission_gate = ValueTracker(0.0)
        emission = _wall_emission(stage, emission_gate)
        both = INNER_RAYS + OUTER_RAYS

        def glow(rt, pairs=both):
            return _pulses(stage, pairs, rt)

        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(stage["construction"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "label"))
        self.play(FadeIn(caption), run_time=0.3)
        _show_stage(self, stage, drawn=True, run_time=1.2)
        self.add(emission)
        self.play(FadeIn(routes), FadeIn(air), FadeIn(air_tag), run_time=0.8)
        hold_for(self, self.NARRATION, "label", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 0.8)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "waves"))
        self.play(LaggedStart(*[Create(r) for r in inner], lag_ratio=0.15), run_time=1.2)
        self.play(*glow(1.6, INNER_RAYS), _tint_wall(stage, 0.14), run_time=1.6)
        self.play(*glow(2.1, INNER_RAYS), run_time=2.1)
        self.play(LaggedStart(*[Create(r) for r in outer], lag_ratio=0.15), FadeIn(sky_tag), emission_gate.animate.set_value(1.0),
                  run_time=1.2)
        self.play(*glow(1.3), run_time=1.3)
        hold_for(self, self.NARRATION, "waves", during=glow)

        spec = _spectrum()
        wave_gate = ValueTracker(0.0)
        light = _wave_row(stage["clock"], wave_gate, y=1.55, amplitude=0.2, length=0.36, color=PASTEL_YELLOW, name=tr("Light:\nshort wave", "Licht:\nkurze Welle"))
        infrared = _wave_row(stage["clock"], wave_gate, y=0.55, amplitude=0.2, length=2.0, color=PASTEL_RED, name=tr("Heat radiation:\nlong wave", "Wärmestrahlung:\nlange Welle"))
        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "light"))
        scenery = VGroup(stage["construction"], stage["furniture"], stage["ti"], stage["te"], stage["day"], air, air_tag, inner, outer, sky_tag)
        self.play(FadeOut(scenery), stage["halo_gate"].animate.set_value(0.0), emission_gate.animate.set_value(0.0), run_time=0.6)
        self.add(light["wave"], infrared["wave"])
        self.play(FadeIn(spec["base"]), wave_gate.animate.set_value(1.0), run_time=0.8)
        self.wait(1.5)
        self.play(FadeIn(light["marks"]), run_time=0.7)
        self.wait(1.0)
        self.play(FadeIn(infrared["marks"]), run_time=0.7)
        hold_for(self, self.NARRATION, "light")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "short"))
        self.play(FadeOut(light["marks"]), FadeOut(infrared["marks"]), wave_gate.animate.set_value(0.0), run_time=0.5)
        self.remove(light["wave"], infrared["wave"])
        for idle, mark in zip((2.2, 0.6), spec["marks"]):
            self.wait(idle)
            self.play(Create(mark.curve), FadeIn(mark.fill), Create(mark.drop), FadeIn(mark.note, shift=DOWN * 0.1), run_time=1.2)
        hold_for(self, self.NARRATION, "short")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "vacuum"))
        self.play(FadeOut(spec["group"]), run_time=0.5)
        self.play(FadeIn(scenery), stage["halo_gate"].animate.set_value(1.0), emission_gate.animate.set_value(1.0), run_time=0.7)
        self.play(Create(loop_guide), run_time=0.8)
        air.clear_updaters()
        medium, absence = ([glyph for glyph in label if glyph.get_fill_opacity() > 0] for label in (air_tag, no_air))
        word = slice(*tr((2, 5), (4, 8)))
        kept = word.stop - word.start
        prefix, air_word = VGroup(*medium[:-kept]), VGroup(*medium[-kept:])
        self.remove(air_tag)
        self.add(prefix, air_word)
        self.play(LaggedStart(*[FadeOut(d, scale=0.3) for d in air], lag_ratio=0.03),
                  FadeOut(prefix, rate_func=squish_rate_func(smooth, 0.0, 0.4)),
                  FadeIn(VGroup(*absence[:word.start], *absence[word.stop:]), rate_func=squish_rate_func(smooth, 0.6, 1.0)),
                  morphs.transition("heating.fundamentals.vacuum.air-tag-to-none", source=air_word, target=VGroup(*absence[word])), run_time=1.6)
        self.play(Create(no_mark), loop_guide.animate.set_stroke(opacity=0.3), run_time=0.6)
        hold_for(self, self.NARRATION, "vacuum")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "still"))
        self.play(*glow(2.6), run_time=2.6)
        space = _sun_card()
        self.play(FadeOut(stage["sky"]), FadeOut(sky_tag), run_time=0.4)
        self.play(FadeIn(space["body"]), run_time=0.6)
        self.play(Create(space["rays"]), *glow(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "still", during=lambda rt: [*glow(rt), pulse_flashes(space["paths"], PASTEL_WHITE, repeats=max(1, int(rt / 1.3)), width=5.0)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "symbol"))
        token = _q_token("r", PASTEL_YELLOW).move_to(p(-3.45, 0.95))
        self.play(FadeOut(loop_guide), FadeOut(no_mark), FadeOut(no_air), FadeOut(space["group"]), run_time=0.5)
        self.play(*glow(1.8), run_time=1.8)
        self.play(FadeIn(stage["sky"]), morphs.transition("heating.fundamentals.symbol.surfaces-to-r", source=inner[-1].copy(), target=token), run_time=1.2)
        hold_for(self, self.NARRATION, "symbol", during=glow)
        _still(stage, emission)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 – The three ways in series through one wall
SUMMARY_SCALE = 0.84
ZONE_TAG_Y = CEIL_Y + ROOF + 0.44
CARD_BOX = (-6.3, 6.3, -1.3, 2.5)
CARD_PER_M = 9.0
CARD_FILM_IN, CARD_FILM_OUT = 0.75, 0.5
CARD_AIR = 3.5
CARD_ZERO_Y, CARD_PER_K = -0.75, 0.12
CARD_BAR_Y = (-1.2, 2.05)


def _card_x(layers):
    """📐 Left edges on the profile sheet, centred on the wall: room air, film start, wall face, every layer's outer face, film end, outdoor air — the air films get a fixed illustrative width."""
    face = -sum(layer[1] for layer in layers) * CARD_PER_M / 2
    x = [face - CARD_FILM_IN - CARD_AIR, face - CARD_FILM_IN, face]
    for layer in layers:
        x.append(x[-1] + layer[1] * CARD_PER_M)
    return [*x, x[-1] + CARD_FILM_OUT, x[-1] + CARD_FILM_OUT + CARD_AIR]


def _card_nodes(layers):
    """📈 (x, θ) corners of the temperature profile on the sheet: flat in the air, a drop across each film, a kink at every layer boundary."""
    xs, thetas = _card_x(layers), _wall_profile(layers, THETA_I, THETA_E)
    nodes = [(xs[0], thetas[0]), (xs[1], thetas[0])]
    nodes += [(x, th) for x, th in zip(xs[2:-2], thetas[1:-1])]
    return [*nodes, (xs[-2], thetas[-1]), (xs[-1], thetas[-1])]


def _profile_card(stage):
    """📊 The exterior wall alone, large and to scale: room air, inner air film, plaster, masonry, render, outer air film, night air — with the temperature profile across them. The same heat flow q = Δθ / R_T crosses every station, so each one drops by its share of R.

    ``stage["p"]`` places the wall of the section the sheet grows out of (``origin``).
    """
    xs, thetas = _card_x(WALL_1960), _wall_profile(WALL_1960, THETA_I, THETA_E)
    y_of = lambda theta: CARD_ZERO_Y + CARD_PER_K * theta
    y0, y1 = CARD_BAR_Y
    origin = _box(stage["p"](WALL_X0, 0)[0], stage["p"](0, FLOOR_Y)[1], stage["p"](WALL_X1, 0)[0], stage["p"](0, CEIL_Y + ROOF)[1],
                  stroke_color=PASTEL_RED, stroke_width=3.0, fill_opacity=0.0)
    q = (THETA_I - THETA_E) / sum(_wall_terms(WALL_1960))
    zone = lambda xa, xb, color: _box(xa, y0, xb, y1, stroke_width=0, fill_color=color, fill_opacity=0.10)
    zones = VGroup(zone(xs[0], xs[1], PASTEL_ORANGE), zone(xs[-2], xs[-1], PASTEL_BLUE))
    film = lambda xa, xb: _box(xa, y0, xb, y1, stroke_width=0, fill_color=PASTEL_GREEN, fill_opacity=0.16)
    skins = VGroup(film(xs[1], xs[2]), film(xs[-3], xs[-2]))
    cols = VGroup(*[_box(xs[2 + k], y0, xs[3 + k], y1, stroke_width=1.6, stroke_color=color, fill_color=color, fill_opacity=0.28)
                    for k, (_n, _d, _lam, color, _kind) in enumerate(WALL_1960)])
    bar = VGroup(*cols, *skins)
    heads = VGroup(_zone_tag(True).move_to(np.array([(xs[0] + xs[2]) / 2, y1 + 0.3, 0.0])), _zone_tag(False).move_to(np.array([0.0, y1 + 0.3, 0.0])),
                   _zone_tag(True).move_to(np.array([(xs[-3] + xs[-1]) / 2, y1 + 0.3, 0.0])))
    names = VGroup(Text(tr("masonry", "Mauerwerk"), font_size=LABEL_FONT_SIZE, color=BRICK).move_to(np.array([xs[3] + 0.95, y0 + 0.26, 0.0])))
    axes = VGroup(heads, names)
    nodes = [np.array([x, y_of(th), 0.0]) for x, th in _card_nodes(WALL_1960)]
    profile = VMobject(color=PASTEL_WHITE, stroke_width=4.5).set_points_as_corners(nodes)
    station = [1, 2, len(nodes) - 3, len(nodes) - 2]
    dots = VGroup(*[Dot(nodes[i], radius=0.07, color=PASTEL_YELLOW) for i in station])
    shown = [thetas[0], thetas[1], thetas[-2], thetas[-1]]
    spots = [np.array([xs[0] + 0.5, y_of(shown[0]) - 0.28, 0.0]), nodes[station[1]] + np.array([0.75, 0.16, 0.0]),
             nodes[station[2]] + np.array([-0.62, -0.16, 0.0]), np.array([xs[-1] - 0.7, y_of(shown[3]) - 0.24, 0.0])]
    tags = VGroup(*[Text(f"{th:.1f} °C".replace(".", tr(".", ",")) if abs(th - round(th)) > 0.05 else f"{th:.0f} °C", font_size=BODY_FONT_SIZE,
                         color=PASTEL_ORANGE if th > 10 else PASTEL_BLUE).move_to(spot) for th, spot in zip(shown, spots)])
    flux = VGroup(*[VGroup(Text(tr("heat flow", "Wärmestrom"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED).move_to(np.array([x, 1.12, 0.0])),
                           math_label(rf"{label_number(q, 1)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", np.array([x, 0.68, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_RED))
                    for x in ((xs[0] + xs[1]) / 2 + 0.36, (xs[-2] + xs[-1]) / 2)])
    films = VGroup(math_label(r"R_{\mathrm{si}}", np.array([(xs[1] + xs[2]) / 2, y0 + 0.18, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE),
                   math_label(r"R_{\mathrm{se}}", np.array([(xs[-3] + xs[-2]) / 2, 1.35, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE))
    lanes = [_path([(xs[0] + 0.15, y), (xs[-1] - 0.15, y)]) for y in (-0.35, -0.02, 0.31)]
    for mob, z in ((bar, 1), (axes, 6), (profile, 7), (dots, 8), (tags, 8), (films, 8), (flux, 8)):
        mob.set_z_index(z)
    return {"origin": origin, "zones": zones, "axes": axes, "bar": bar, "cols": cols, "skins": skins, "profile": profile, "dots": dots, "tags": tags, "films": films,
            "flux": flux, "lanes": lanes, "path": nodes, "group": VGroup(zones, bar, axes, profile, dots, tags, films, flux)}


def _zone_tag(surface: bool):
    """🏷️ Which way the heat goes at a station, every mechanism in its own colour: convection and radiation at a surface, conduction in the wall."""
    if not surface:
        return Text(tr("Conduction", "Leitung"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED)
    parts = [Text(t, font_size=LABEL_FONT_SIZE, color=c) for t, c in ((tr("Convection", "Konvektion"), PASTEL_CYAN), ("+", PASTEL_WHITE), (tr("Radiation", "Strahlung"), PASTEL_YELLOW))]
    return VGroup(*parts).arrange(RIGHT, buff=0.14)


class Beat5_Zusammenfassung(Scene):
    NARRATION = [
        ("recap",
         "So far we have looked at the three ways one by one. At a real exterior wall they work together, one after another.",
         "Bisher haben wir die drei Wege einzeln betrachtet. An einer echten Außenwand arbeiten sie zusammen, und zwar hintereinander."),
        ("sum",
         "Inside, convection and radiation bring the heat to the wall. The wall conducts it through, and outside wind and radiation carry it off.",
         "Innen bringen Konvektion und Strahlung die Wärme an die Wand. Die Wand leitet sie hindurch, und außen tragen Wind und Strahlung sie fort."),
        ("k",
         r"Let us match this with the three symbols: inside the wall itself only conduction works, so $\dot{Q}_{\mathrm{k}}$.",
         r"Ordnen wir das den drei Zeichen zu: In der Wand selbst wirkt nur die Leitung, also $\dot{Q}_{\mathrm{k}}$."),
        ("c",
         r"At both surfaces, in contrast, moving air carries the heat, which is $\dot{Q}_{\mathrm{c}}$.",
         r"An den beiden Oberflächen trägt dagegen bewegte Luft die Wärme, das ist $\dot{Q}_{\mathrm{c}}$."),
        ("r",
         r"And at the same time these surfaces also radiate, which is $\dot{Q}_{\mathrm{r}}$.",
         r"Und gleichzeitig strahlen diese Oberflächen auch, das ist $\dot{Q}_{\mathrm{r}}$."),
        ("profile",
         "The same heat flow passes every station. On its way the temperature drops in steps, from 20 °C over 16.3 °C and 1.1 °C down to 0 °C.",
         "Durch alle Stationen läuft derselbe Wärmestrom. Dabei fällt die Temperatur in Stufen, von 20 °C über 16,3 °C und 1,1 °C bis auf 0 °C."),
        ("standard",
         r"At the surfaces radiation and convection act together. For the heat transfer we therefore combine them, inside as $R_{\mathrm{si}}$, outside as $R_{\mathrm{se}}$.",
         r"An den Oberflächen wirken Strahlung und Konvektion gemeinsam. Wir fassen sie deshalb zusammen, innen als $R_{\mathrm{si}}$, außen als $R_{\mathrm{se}}$."),
    ]
    TOPIC_ENDS = ("sum", "r")

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Summary — three paths, one heat flow", "Zusammenfassung — drei Wege, ein Wärmestrom"))
        stage = _stage(scale=SUMMARY_SCALE)
        VGroup(stage["ti"], stage["te"], stage["day"]).shift(UP * 0.09)
        p = stage["p"]
        zone_tags = VGroup(*[_zone_tag(surface).move_to(p(x, ZONE_TAG_Y)) for x, surface in ((-3.0, True), (0.0, False), (3.5, True))])
        loop, loop_color = _loop(stage)
        loop_guide = loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, opacity=0.0).set_fill(opacity=0)
        lanes = _wind(stage)
        wind_guides = flow_guides(lanes, PASTEL_CYAN, opacity=0.28, width=1.8, visible=False)
        inner = _ir_rays(stage, INNER_RAYS)
        outer = _ir_rays(stage, OUTER_RAYS)
        wall_lanes = _through(stage)
        through = flow_guides(wall_lanes, HOT, opacity=0.5, width=2.6)

        emission_gate, roll_gate = ValueTracker(0.0), ValueTracker(0.0)
        emission = _wall_emission(stage, emission_gate)
        roll = _stream(loop, loop_color, stage["clock"], roll_gate, n=18, period=7.0)

        def heat(rt, parts=("k", "c", "r")):
            flows = {"c": lambda: flow_animation([(lanes, PASTEL_BLUE, PASTEL_PURPLE)], waves=6, radius=0.06, cycles=rt / 4.0),
                     "k": lambda: flow_animation([(wall_lanes, HOT, PASTEL_BLUE)], waves=2, radius=0.06, cycles=rt / 1.6),
                     "r": lambda: _pulses(stage, INNER_RAYS + OUTER_RAYS, rt)[0]}
            return [flows[k]() for k in parts]

        eq, eq_box, items = math_panel([
            ("ci", r"\dot{Q}_{\mathrm{c,si}}", PASTEL_CYAN), (None, "+", PASTEL_WHITE), ("ri", r"\dot{Q}_{\mathrm{r,si}}", PASTEL_YELLOW),
            (None, "=", PASTEL_WHITE), ("k", r"\dot{Q}_{\mathrm{k}}", PASTEL_RED), (None, "=", PASTEL_WHITE),
            ("ce", r"\dot{Q}_{\mathrm{c,se}}", PASTEL_CYAN), (None, "+", PASTEL_WHITE), ("re", r"\dot{Q}_{\mathrm{r,se}}", PASTEL_YELLOW),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ], edge_buff=1.8)

        card = _profile_card(stage)
        iso = _din_ref(_references.cite(("din-en-iso-6946", "rse")))
        def passing(rt):
            return [flow_animation([(card["lanes"], HOT, PASTEL_BLUE)], waves=5, radius=0.07, cycles=rt / 4.5)]

        self.play(FadeIn(subtitle), FadeIn(stage["construction"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "recap"))
        self.play(FadeIn(caption), run_time=0.3)
        _show_stage(self, stage, drawn=True, run_time=1.2)
        self.add(emission, roll)
        self.play(LaggedStart(*[FadeIn(t, shift=DOWN * 0.1) for t in zone_tags], lag_ratio=0.4), run_time=1.2)
        hold_for(self, self.NARRATION, "recap", used=BEAT_SUBTITLE_FADE + 0.3 + 2.0 + 1.2)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "sum"))
        self.play(roll_gate.animate.set_value(1.0), LaggedStart(*[Create(r) for r in inner], lag_ratio=0.15), run_time=1.6)
        self.play(Create(through), _tint_wall(stage), *heat(1.4, ("k",)), run_time=1.4)
        self.play(Create(wind_guides), LaggedStart(*[Create(r) for r in outer], lag_ratio=0.15), emission_gate.animate.set_value(1.0), *heat(1.6, ("k",)), run_time=1.6)
        self.play(FadeIn(eq), Create(eq_box), *heat(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "sum", during=heat)

        shares = {"k": (("k",), through), "c": (("ci", "ce"), None), "r": (("ri", "re"), VGroup(inner, outer))}
        colors = {"k": PASTEL_RED, "c": PASTEL_CYAN, "r": PASTEL_YELLOW}
        for key, (terms, _drawing) in shares.items():
            rings = VGroup(*[highlight_param(items, k, color=colors[key]) for k in terms])
            caption = swap_caption(self, caption, subtitle_text(self.NARRATION, key))
            self.play(Create(rings), through.animate.set_opacity(0.9 if key == "k" else 0.12), *_lines_to((*inner, *outer), 0.9 if key == "r" else 0.1),
                      roll_gate.animate.set_value(1.0 if key == "c" else 0.12), emission_gate.animate.set_value(1.0 if key == "r" else 0.0),
                      zone_tags[1].animate.set_opacity(1.0 if key == "k" else 0.3),
                      *[tag[i].animate.set_opacity(1.0 if key == want else 0.3) for tag in (zone_tags[0], zone_tags[2]) for i, want in ((0, "c"), (1, None), (2, "r"))],
                      run_time=0.7)
            hold_for(self, self.NARRATION, key, during=lambda rt, key=key: heat(rt, (key,)))
            self.play(FadeOut(rings), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "profile"))
        self.play(Create(card["origin"]), run_time=0.5)
        self.play(FadeOut(VGroup(loop_guide, wind_guides, inner, outer, through, zone_tags, stage["construction"], stage["furniture"], stage["ti"], stage["te"], stage["day"])),
                  roll_gate.animate.set_value(0.0), emission_gate.animate.set_value(0.0), stage["halo_gate"].animate.set_value(0.0), run_time=0.6)
        self.play(FadeOut(card["origin"]), *[GrowFromPoint(col, card["origin"].get_center()) for col in card["cols"]], run_time=0.9)
        self.play(FadeIn(card["zones"]), FadeIn(card["skins"]), FadeIn(card["axes"]), run_time=0.6)
        self.play(FadeIn(card["flux"]), *passing(1.0), run_time=1.0)
        self.play(Create(card["profile"]), *passing(2.0), run_time=2.0)
        self.play(LaggedStart(*[AnimationGroup(FadeIn(d, scale=0.5), FadeIn(t)) for d, t in zip(card["dots"], card["tags"])], lag_ratio=0.9), *passing(5.2), run_time=5.2)
        hold_for(self, self.NARRATION, "profile", during=passing)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "standard"))
        self.play(FadeIn(iso), *[skin.animate.set_fill(opacity=0.45) for skin in card["skins"]], *passing(0.8), run_time=0.8)
        self.play(*[Indicate(head, color=PASTEL_GREEN, scale_factor=1.12) for head in (card["axes"][0][0], card["axes"][0][2])], *passing(1.4), run_time=1.4)
        self.play(*passing(3.4), run_time=3.4)
        self.play(FadeIn(card["films"], shift=DOWN * 0.1), *passing(1.2), run_time=1.2)
        hold_for(self, self.NARRATION, "standard", during=passing)
        _still(stage, emission, roll)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat6 – Three mechanisms collapse into one building-element number
class Beat6_VonWegenZuZahlen(Scene):
    NARRATION = [
        ("bridge",
         "So far conduction, convection and radiation stand side by side as three separate mechanisms. But no engineer sizes a heating system that way.",
         "Leitung, Konvektion und Strahlung stehen bisher getrennt nebeneinander. So legt aber kein Ingenieur eine Heizung aus."),
        ("merge",
         "For every real building element we therefore take the three together and merge them into one number that describes the whole construction.",
         "Für jedes reale Bauteil erfassen wir die drei deshalb gemeinsam und fassen sie zu einer Zahl zusammen, die den ganzen Aufbau beschreibt."),
        ("layers",
         "This construction is never just one material: plaster, masonry, insulation and render each slow the heat flow down differently.",
         "Dieser Aufbau besteht nie aus nur einem Material: Putz, Mauerwerk, Dämmung und Außenputz bremsen die Wärme unterschiedlich."),
        ("plan",
         "So our plan has two steps: first we add up how strongly the layers resist. Then we convert this resistance into the one value.",
         "Unser Plan hat darum zwei Schritte: Zuerst addieren wir die Widerstände der Schichten. Dann bilden wir daraus die Kennzahl."),
    ]
    TOPIC_ENDS = ("merge",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("Section 1.2 — From three paths to one characteristic value", "Abschnitt 1.2 — Von drei Wegen zu einem Kennwert"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        x_col = -4.72
        cy, wall_h, wall_x = 0.95, 2.6, 2.15
        ways = (("k", PASTEL_RED, tr("Conduction", "Leitung"), -1.55), ("c", PASTEL_CYAN, tr("Convection", "Konvektion"), 0.0), ("r", PASTEL_YELLOW, tr("Radiation", "Strahlung"), 1.55))
        tokens = VGroup(*[VGroup(_q_token(sub, color), Text(name, font_size=LABEL_FONT_SIZE, color=color)).arrange(DOWN, buff=0.14).move_to(np.array([x_col + dx, 1.95, 0.0]))
                          for sub, color, name, dx in ways])
        one = chip(tr("one component value", "ein Bauteil-Kennwert"), PASTEL_WHITE).move_to(np.array([x_col, 0.35, 0.0]))
        funnel = VGroup(*[_flow_arrow(np.array([tok.get_center()[0], tok.get_bottom()[1] - 0.12, 0.0]), np.array([x_col + 0.22 * (tok.get_center()[0] - x_col), one.get_top()[1] + 0.08, 0.0]),
                                      way[1], width=3) for tok, way in zip(tokens, ways)])
        step_texts = [Text(t, font_size=LABEL_FONT_SIZE, color=c) for t, c in ((tr("1  add the layers → R", "1  Schichten addieren → R"), PASTEL_YELLOW),
                                                                              (tr("2  convert R → one value", "2  R umrechnen → Kennwert"), PASTEL_ORANGE))]
        step_w = max(t.width for t in step_texts) + 0.44
        steps = VGroup(*[VGroup(Rectangle(width=step_w, height=0.5, stroke_color=t.get_color(), stroke_width=2.2, fill_opacity=0.0), t) for t in step_texts])
        for k, (box, text) in enumerate(steps):
            box.move_to(np.array([x_col, -0.85 - 0.68 * k, 0.0]))
            text.move_to(np.array([box.get_left()[0] + 0.22, box.get_center()[1], 0.0]), aligned_edge=LEFT)

        stack = _wall_section(np.array([wall_x, cy, 0.0]), WALL_SANIERT, 7.0, wall_h)
        cols = list(stack)[1:-1]
        left, right = stack.edges[0], stack.edges[-1]
        zone = lambda xa, xb, color: _box(xa, cy - wall_h / 2, xb, cy + wall_h / 2, stroke_width=0, fill_color=color, fill_opacity=0.10)
        zones = VGroup(zone(-2.05, left, PASTEL_ORANGE), zone(right, 6.35, PASTEL_BLUE))
        sides = VGroup(
            Text(tr(f"inside {THETA_I} °C", f"innen {THETA_I} °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([(-2.05 + left) / 2, cy + wall_h / 2 + 0.24, 0.0])),
            Text(tr(f"outside {THETA_E} °C", f"außen {THETA_E} °C"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([(right + 6.35) / 2, cy + wall_h / 2 + 0.24, 0.0])),
        )
        body = _box(left, cy - wall_h / 2, right, cy + wall_h / 2, stroke_color=PASTEL_WHITE, stroke_width=2.0, fill_color=PASTEL_WHITE, fill_opacity=0.06)
        arrow = lambda xa, xb, y, color: _flow_arrow(np.array([xa, y, 0.0]), np.array([xb, y, 0.0]), color, width=5)
        ways_drawn = VGroup(arrow(left + 0.5, right - 0.5, cy, PASTEL_RED),
                            VGroup(arrow(-1.8, left - 0.12, cy + 0.6, PASTEL_CYAN), arrow(right + 0.12, 6.1, cy + 0.6, PASTEL_CYAN)),
                            VGroup(arrow(-1.8, left - 0.12, cy - 0.6, PASTEL_YELLOW), arrow(right + 0.12, 6.1, cy - 0.6, PASTEL_YELLOW)))
        whole = Arrow(np.array([-1.8, cy, 0.0]), np.array([6.1, cy, 0.0]), buff=0, color=PASTEL_WHITE, stroke_width=14, max_tip_length_to_length_ratio=0.06, tip_length=0.42)
        chain, names, drops = _dimension_chain(stack, WALL_SANIERT, cy - wall_h / 2, _wall_profile(WALL_SANIERT, THETA_I, THETA_E))
        profile, pdots = _wall_profile_line(stack, WALL_SANIERT, cy, reach=(-1.0, 0.95), tail=1.3)
        lanes = [_path([(-1.85, y), (6.15, y)]) for y in (cy - 1.1, cy - 0.35, cy + 0.4)]

        def flow(rt):
            return [flow_animation([(lanes, HOT, PASTEL_BLUE)], waves=4, radius=0.06, cycles=rt / 4.5)]

        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(zones), FadeIn(sides), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "bridge"))
        self.play(FadeIn(caption), run_time=0.3)
        self.play(FadeIn(body), run_time=0.8)
        for token, drawn in zip(tokens, ways_drawn):
            parts = [drawn] if isinstance(drawn, Arrow) else list(drawn)
            self.play(FadeIn(token, shift=DOWN * 0.12), *[GrowArrow(a) for a in parts], run_time=0.8)
        hold_for(self, self.NARRATION, "bridge", used=BEAT_SUBTITLE_FADE + 0.3 + 0.8 + 2.4)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "merge"))
        self.play(LaggedStart(*[GrowArrow(a) for a in funnel], lag_ratio=0.15), run_time=1.0)
        self.play(FadeIn(one, scale=0.85), run_time=0.6)
        self.play(FadeOut(ways_drawn), run_time=0.4)
        self.play(GrowArrow(whole), run_time=1.0)
        hold_for(self, self.NARRATION, "merge")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "layers"))
        self.play(FadeOut(whole), VGroup(tokens, funnel).animate.set_opacity(0.35), run_time=0.5)
        self.play(FadeOut(body), FadeIn(stack[0]), FadeIn(stack[-1]), Create(chain[0]), run_time=0.5)
        self.wait(1.4)
        for col, name, size in zip(cols, names, chain[1]):
            self.play(FadeIn(col, shift=DOWN * 0.12), FadeIn(name), FadeIn(size), run_time=0.6)
        self.play(Create(profile), FadeIn(pdots), *flow(1.4), run_time=1.4)
        self.play(LaggedStart(*[FadeIn(d, shift=UP * 0.08) for d in drops], lag_ratio=0.25), *flow(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "layers", during=flow)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "plan"))
        self.play(*flow(1.6), run_time=1.6)
        self.play(FadeIn(steps[0], shift=RIGHT * 0.12), *flow(0.7), run_time=0.7)
        self.play(LaggedStart(*[Indicate(col, color=PASTEL_YELLOW, scale_factor=1.0) for col in cols], lag_ratio=0.35), *flow(1.8), run_time=1.8)
        self.play(FadeIn(steps[1], shift=RIGHT * 0.12), *flow(0.7), run_time=0.7)
        self.play(one[0].animate.set_stroke(PASTEL_ORANGE, width=5), one[1].animate.set_color(PASTEL_ORANGE), *flow(0.9), run_time=0.9)
        hold_for(self, self.NARRATION, "plan", during=flow)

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
         "For the first step we take a single layer. How strongly it resists the heat flow shows in the way the temperature falls across it.",
         "Für den ersten Schritt nehmen wir eine einzelne Schicht. Wie stark sie bremst, sehen wir am Temperaturabfall über ihre Dicke."),
        ("gradient",
         "From inside to outside it falls here from 20 °C to 0 °C. The poorer the insulation, the more heat flows through on the way.",
         "Von innen nach außen fällt sie hier von 20 °C auf 0 °C. Je schlechter das Material dämmt, desto mehr Wärme strömt dabei hindurch."),
        ("formula",
         r"This resisting effect is called thermal resistance $R$. We calculate it as the thickness $d$ divided by the conductivity $\lambda$.",
         r"Diese Bremswirkung heißt Wärmedurchlasswiderstand $R$. Wir berechnen ihn aus der Dicke $d$, geteilt durch die Wärmeleitfähigkeit $\lambda$."),
        ("d",
         "If we make the layer thicker, the same temperature drop is spread over more distance. So $R$ rises, and the heat flow falls.",
         "Machen wir die Schicht dicker, verteilt sich derselbe Temperaturabfall auf mehr Strecke. $R$ steigt also, und der Wärmestrom sinkt."),
        ("lam",
         r"Behind $\lambda$ is the material itself. With insulation instead of masonry $\lambda$ is about thirty times smaller, and $R$ jumps at the same thickness.",
         r"Hinter $\lambda$ steckt das Material selbst. Bei Dämmung statt Mauerwerk ist $\lambda$ rund dreißigmal kleiner, und $R$ springt hoch, bei gleicher Dicke."),
        ("sum",
         r"A real wall has several such layers, and we simply add up their resistances. That gives the total resistance $R_{\mathrm{T}}$ of the whole wall.",
         r"Eine echte Wand hat mehrere solcher Schichten, und wir addieren einfach ihre Widerstände. Das ergibt den Gesamtwiderstand $R_{\mathrm{T}}$ der ganzen Wand."),
    ]
    TOPIC_ENDS = ("gradient", "formula")

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Thermal resistance R", "Wärmedurchlasswiderstand R"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        cy, layer_h = 1.25, 2.1
        x0 = -2.4
        y_hi, y_lo = cy + 0.63, cy - 0.63
        y_dim = cy - layer_h / 2 - 0.2
        zone_l, zone_r, zone_h = -6.3, 6.3, layer_h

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

        tint_on = ValueTracker(0.0)
        wide = (x0, x0 + 2 * B7_D0 / B7_UNIT_M, cy - layer_h / 2, cy + layer_h / 2)
        pockets = _air_pockets(wide, per_unit=7.0).set_z_index(3)
        pocket_ink = [m.get_stroke_opacity() for m in pockets]
        pockets.add_updater(lambda g: [m.set_stroke(opacity=o * ins.get_value()) for m, o in zip(g, pocket_ink)])

        def fit_layer(m):
            m.stretch_to_fit_width(x1() - x0)
            m.move_to(np.array([(x0 + x1()) / 2, cy, 0.0]))
            m.set_stroke(mat_color())
            m.set_fill(mat_color(), opacity=0.16)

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
            Text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([zone_l + 0.18, cy - zone_h / 2 + 0.24, 0.0]), aligned_edge=LEFT),
            Text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([zone_r - 0.18, cy - zone_h / 2 + 0.24, 0.0]), aligned_edge=RIGHT),
        )

        def flow_band():
            half = flow_on.get_value() * (0.06 + 0.52 * q_frac())
            return Polygon(
                np.array([zone_l + 0.3, cy - half, 0.0]), np.array([zone_r - 0.3, cy - half, 0.0]),
                np.array([zone_r - 0.3, cy + half, 0.0]), np.array([zone_l + 0.3, cy + half, 0.0]),
                stroke_width=0, fill_color=PASTEL_RED, fill_opacity=0.18 * flow_on.get_value(),
            ).set_z_index(1)

        band = always_redraw(flow_band)
        band_tag = Text(tr("Heat flow", "Wärmestrom"), font_size=LABEL_FONT_SIZE, color=PASTEL_RED)
        band_tag.move_to(np.array([zone_l + 0.18, cy + zone_h / 2 - 0.24, 0.0]), aligned_edge=LEFT)

        mat = Text(tr("Sand-lime brick", "Kalksandstein"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE)
        mat.move_to(np.array([x0, cy + layer_h / 2 + 0.36, 0.0]), aligned_edge=LEFT)
        ins_tag = Text(tr("Insulation", "Dämmung"), font_size=LABEL_FONT_SIZE, color=INSULATION)
        ins_tag.move_to(np.array([x0, cy + layer_h / 2 + 0.36, 0.0]), aligned_edge=LEFT)
        lam_live = _live(
            lambda: (rf"\lambda = {label_number(lam.get_value(), _lam_digits(lam.get_value()))}"
                     rf"\,{UNIT_LAM}"),
            np.array([mat.get_right()[0] + 0.4, mat.get_center()[1] - 0.09, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_ORANGE, gate=lam_on,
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
            lambda: np.array([(x0 + x1()) / 2, y_dim - 0.44, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_CYAN, edge="center",
        )

        r_live = _live(
            lambda: (rf"R = \frac{{d}}{{\lambda}} = \frac{{{label_number(d_m.get_value(), 2)}\,\mathrm{{m}}}}"
                     rf"{{{label_number(lam.get_value(), _lam_digits(lam.get_value()))}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m\,K}}}}}}"
                     rf" = {label_number(r_val(), _r_digits(r_val()))}\,{UNIT_R}"),
            np.array([3.75, -0.42, 0.0]),
            size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="center", gate=r_on,
        )

        eq, eq_box, items = math_panel([
            ("r", "R", PASTEL_YELLOW), (None, "=", PASTEL_WHITE),
            ("frac", r"\frac{\textcolor{semio_secondary}{d}}{\textcolor{semio_tertiary}{\lambda}}".replace("semio_secondary", semio_color("secondary")).replace("semio_tertiary", semio_color("tertiary")), PASTEL_WHITE),
            (None, rf"\quad[R] = {UNIT_R}", P_PRIMARY),
        ], color=PASTEL_YELLOW, edge_buff=1.97)
        frac = items["frac"][0]
        parts = {"d": frac[0], "lam": frac[2]}

        whole = _wall_section(np.array([0.0, cy, 0.0]), WALL_SANIERT, 8.0, layer_h)
        parts_x = [(a + b) / 2 for a, b in zip(whole.edges, whole.edges[1:])]
        term_src = [r"R_{\mathrm{si}}", r"R_{1}", r"R_{2}", r"R_{3}", r"R_{4}", r"R_{\mathrm{se}}"]
        term_color = [PASTEL_GREEN, *[layer[3] for layer in WALL_SANIERT], PASTEL_GREEN]
        spots = _spread(parts_x, 0.62)
        y_top, y_tag = cy + layer_h / 2, cy + layer_h / 2 + 0.42
        term_tags = VGroup(*[VGroup(Line(np.array([a, y_top + 0.02, 0.0]), np.array([b, y_tag - 0.2, 0.0]), color=c, stroke_width=1.5),
                                    math_label(src, np.array([b, y_tag - 0.06, 0.0]), size=BODY_FONT_SIZE, color=c)) for a, b, src, c in zip(parts_x, spots, term_src, term_color)])
        whole_names = VGroup(*[Text(t, font_size=LABEL_FONT_SIZE, color=c).move_to(np.array([parts_x[i], cy, 0.0])) for i, t, c in (
            (2, tr("masonry", "Mauerwerk"), BRICK), (3, tr("insulation", "Dämmung"), INSULATION))])
        backing = BackgroundRectangle(whole_names[1], color=P_DEEP_DARK, fill_opacity=0.85, buff=0.07)
        zones_whole = VGroup(_box(zone_l, cy - layer_h / 2, whole.edges[0], y_top, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.10),
                             _box(whole.edges[-1], cy - layer_h / 2, zone_r, y_top, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.10))
        sum_row, sum_items = _manim_module.math_row([("total", r"R_{\mathrm{T}} \;=", PASTEL_WHITE), *[(f"t{k}", ("" if k == 0 else r"+\;") + src, c) for k, (src, c) in enumerate(zip(term_src, term_color))]],
                                                    font_size=FORMULA_FONT_SIZE)
        sum_row.move_to(np.array([0.0, -0.45, 0.0]))
        heat_lanes = [_path([(zone_l + 0.4, y), (zone_r - 0.4, y)]) for y in (cy - 0.27, cy, cy + 0.27)]

        def heat(rt):
            q = B7_D0 / B7_LAM_KS / r_val()
            lanes = heat_lanes if q > 0.3 else heat_lanes[1:2]
            return [flow_animation([(lanes, HOT, PASTEL_BLUE)], waves=max(1, round(4 * q)), radius=0.06,
                                   cycles=rt / 2.8 * max(q, 0.35))]

        self.add(cold_zone)
        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(warm_zone), FadeIn(zone_names), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)
        self.add(lam_live, tint, pockets)
        self.play(Create(layer), FadeIn(mat), lam_on.animate.set_value(1.0), tint_on.animate.set_value(1.0), run_time=1.1)
        self.play(Create(warm_face), FadeIn(ti), run_time=0.8)
        self.play(Create(grad), run_time=1.4)
        self.play(Create(cold_face), FadeIn(te), run_time=0.8)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 4.1)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gradient"))
        self.add(band)
        self.play(flow_on.animate.set_value(1.0), FadeIn(band_tag), *heat(1.4), run_time=1.4)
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
        self.play(*heat(1.8), run_time=1.8)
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
        for mob in (layer, cold_face, grad, te, pockets):
            mob.clear_updaters()
        self.play(FadeOut(VGroup(layer, warm_zone, cold_zone, zone_names, tint, pockets, warm_face, cold_face, grad, ti, te, ins_tag, lam_live, d_brace, d_live, r_live, band, band_tag)), run_time=0.7)
        self.play(FadeIn(zones_whole), LaggedStart(*[FadeIn(part, shift=DOWN * 0.1) for part in whole], lag_ratio=0.2), FadeIn(backing), FadeIn(whole_names), run_time=1.4)
        self.play(FadeIn(sum_items["total"]), run_time=0.4)
        for k, tag in enumerate(term_tags):
            self.play(Indicate(whole[k], color=PASTEL_YELLOW, scale_factor=1.0), Create(tag[0]), FadeIn(tag[1]), FadeIn(sum_items[f"t{k}"], shift=UP * 0.1), run_time=0.6)
        hold_for(self, self.NARRATION, "sum")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat8 – U = 1 / R_T, the number the standard actually reports
#region Beat8 wall build-ups
B8_UNIT_PER_M = 6.2
B8_MIN_W = 0.08
B8_FILM_W = 0.05
B8_WALL_H = 1.9
B8_CY = 1.5
B8_LEAK_MAX = 1.10
B8_PROFILE_Y = (-0.55, 0.62)


def _wall_section(center, layers, per_metre: float = B8_UNIT_PER_M, height: float = B8_WALL_H, *, foot: float = 0.0):
    """🏚️ Wall section drawn to scale — films, then one plain tinted column per layer at its real thickness, bounded by the layer lines; only insulation shows small air pockets, which leave the lowest ``foot`` free for a value. ``edges`` lists the x of both film faces and every layer boundary."""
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
    for k, (col, layer) in enumerate(zip(cols, layers)):
        if layer[4] == "insulation":
            col.add(_air_pockets((col.get_left()[0], col.get_right()[0], col.get_bottom()[1] + foot, col.get_top()[1]), seed=11 + k))
    section.edges = [section[0].get_left()[0], *[m.get_right()[0] for m in section]]
    return section


def _wall_profile_line(stack, layers, cy, *, reach=B8_PROFILE_Y, tail: float = 0.45):
    """📉 White temperature profile across a ``_wall_section``: flat in the air, a drop over each film, a kink at every layer boundary — most of the drop sits in the layer with the largest R. ``reach`` is the height of 0 °C and 20 °C around ``cy``."""
    lo, hi = reach
    thetas = _wall_profile(layers, THETA_I, THETA_E)
    corners = [np.array([x, cy + lo + (hi - lo) * th / THETA_I, 0.0]) for x, th in zip(stack.edges, thetas)]
    corners = [corners[0] + LEFT * tail, *corners, corners[-1] + RIGHT * tail]
    line = VMobject(color=PASTEL_WHITE, stroke_width=3.6).set_points_as_corners(corners).set_z_index(6)
    dots = VGroup(*[Dot(corners[i], radius=0.055, color=PASTEL_YELLOW) for i in (2, len(corners) - 3)]).set_z_index(7)
    return line, dots


def _spread(xs, gap: float):
    """↔️ Label positions as close as possible to ``xs`` (ascending) with at least ``gap`` between neighbours — thin layers push their labels apart evenly."""
    at = [float(x) for x in xs]
    for _ in range(400):
        for i in range(len(at) - 1):
            lack = gap - (at[i + 1] - at[i])
            if lack > 1e-6:
                at[i] -= lack / 2
                at[i + 1] += lack / 2
    return at


LAYER_NAMES = {"Innenputz": "Plaster", "Vollziegel": "Masonry", "Dämmung": "Insulation", "Außenputz": "Render"}
LAYER_NAMES_DE = {"Innenputz": "Innenputz", "Vollziegel": "Mauerwerk", "Dämmung": "Dämmung", "Außenputz": "Außenputz"}


def _plain_number(value: float, digits: int = 0) -> str:
    """🔢 ``label_number`` for plain text — without the braces that protect the decimal comma in LaTeX."""
    return label_number(value, digits).replace("{,}", ",")


def _layer_name(name: str) -> str:
    """🏷️ The layer's name in the language of the clip."""
    return tr(LAYER_NAMES[name], LAYER_NAMES_DE[name])


def _dimension_chain(stack, layers, y: float, thetas):
    """📏 Construction dimensions under a ``_wall_section`` as on a detail drawing: a chain line with a tick at every layer boundary, then per layer its name, its thickness and the share of the temperature drop it takes.

    https://www.detail.de/de_en/baukonstruktion
    """
    edges = stack.edges[1:-1]
    y_chain = y - 0.24
    line = VGroup(Line(np.array([edges[0], y_chain, 0.0]), np.array([edges[-1], y_chain, 0.0]), color=PASTEL_WHITE, stroke_width=1.6),
                  *[Line(np.array([x - 0.05, y_chain - 0.09, 0.0]), np.array([x + 0.05, y_chain + 0.09, 0.0]), color=PASTEL_WHITE, stroke_width=1.8) for x in edges])
    centres = [(a + b) / 2 for a, b in zip(edges, edges[1:])]
    spots = _spread(centres, 1.6)
    names, sizes, drops = VGroup(), VGroup(), VGroup()
    for layer, at, spot, warm, cold in zip(layers, centres, spots, thetas[1:-1], thetas[2:]):
        leader = Line(np.array([at, y_chain - 0.06, 0.0]), np.array([spot, y_chain - 0.3, 0.0]), color=layer[3], stroke_width=1.5)
        names.add(VGroup(leader, Text(_layer_name(layer[0]), font_size=LABEL_FONT_SIZE, color=layer[3]).move_to(np.array([spot, y_chain - 0.48, 0.0]))))
        thickness = 100 * layer[1]
        sizes.add(Text(f"{_plain_number(thickness, 0 if abs(thickness - round(thickness)) < 1e-6 else 1)} cm", font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([spot, y_chain - 0.84, 0.0])))
        drops.add(Text(f"−{_plain_number(warm - cold, 1)} K", font_size=LABEL_FONT_SIZE, color=PASTEL_YELLOW).move_to(np.array([spot, y_chain - 1.26, 0.0])))
    drops.add(math_label(r"\Delta\theta", np.array([spots[0] - 1.05, y_chain - 1.33, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_YELLOW))
    return (line, sizes), names, drops


def _resistance_table(layers):
    """🧾 The addition behind R_T, one line per station in heat-flow order: name, d / λ, resistance; ``rows`` appear with the station they belong to, ``total`` closes the sum."""
    x_name, x_calc, x_r = 0.7, 4.0, 6.2
    y, step = 2.62, 0.42
    head = VGroup(Text(tr("Station", "Station"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY).move_to(np.array([x_name, y, 0.0]), aligned_edge=LEFT),
                  math_label(r"d\,/\,\lambda", np.array([x_calc, y - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY),
                  math_label(rf"R\;\text{{in}}\;\mathrm{{m^{{2}}\,K/W}}", np.array([x_r, y - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right"))
    rule = lambda at: Line(np.array([x_name, at, 0.0]), np.array([x_r, at, 0.0]), color=P_PRIMARY, stroke_width=1.3)
    terms = _wall_terms(layers)
    entries = [(tr("Air film inside", "Luftschicht innen"), r"R_{\mathrm{si}}", PASTEL_GREEN),
               *[(_layer_name(layer[0]), rf"{label_number(layer[1], 3)}\,/\,{label_number(layer[2], 2)}", layer[3]) for layer in layers],
               (tr("Air film outside", "Luftschicht außen"), r"R_{\mathrm{se}}", PASTEL_GREEN)]
    rows = VGroup()
    for k, ((name, calc, color), value) in enumerate(zip(entries, terms)):
        at = y - 0.62 - k * step
        rows.add(VGroup(Text(name, font_size=LABEL_FONT_SIZE, color=color).move_to(np.array([x_name, at, 0.0]), aligned_edge=LEFT),
                        math_label(calc, np.array([x_calc, at - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=color),
                        math_label(label_number(value, 2), np.array([x_r, at - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="right")))
    end = y - 0.62 - len(entries) * step
    total = VGroup(rule(end + 0.14), math_label(r"R_{\mathrm{T}}", np.array([x_name, end - 0.17, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="left"),
                   math_label(label_number(sum(terms), 2), np.array([x_r, end - 0.17, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="right"))
    return {"head": VGroup(head, rule(y - 0.28)), "rows": rows, "total": total}


def _unit_tile(layers):
    """🟧 One square metre of the wall cut out as a block, its layers on the top and side faces, with the kelvin of difference across its depth and the heat that passes through it."""
    o, side, depth = np.array([1.9, 0.35, 0.0]), 1.75, np.array([1.05, 0.5, 0.0])
    r, u = RIGHT * side, UP * side
    total = sum(layer[1] for layer in layers)
    cuts = np.concatenate([[0.0], np.cumsum([layer[1] for layer in layers])]) / total
    style = dict(stroke_color=PASTEL_WHITE, stroke_width=1.2, fill_opacity=0.34)
    body = VGroup(*[Polygon(o + u + depth * a, o + r + u + depth * a, o + r + u + depth * b, o + u + depth * b, fill_color=layer[3], **style) for layer, a, b in zip(layers, cuts, cuts[1:])],
                  *[Polygon(o + r + depth * a, o + r + depth * b, o + r + u + depth * b, o + r + u + depth * a, fill_color=layer[3], **style) for layer, a, b in zip(layers, cuts, cuts[1:])],
                  Polygon(o, o + r, o + r + u, o + u, stroke_color=PASTEL_WHITE, stroke_width=2.2, fill_color=PLASTER, fill_opacity=0.16))
    dims = VGroup(dim_arrow(o + DOWN * 0.2, o + r + DOWN * 0.2, color=PASTEL_CYAN), math_label(r"1\,\mathrm{m}", o + r / 2 + DOWN * 0.55, size=LABEL_FONT_SIZE, color=PASTEL_CYAN),
                  dim_arrow(o + LEFT * 0.2, o + LEFT * 0.2 + u, color=PASTEL_CYAN), math_label(r"1\,\mathrm{m}", o + LEFT * 0.36 + u / 2 + DOWN * 0.07, size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="right"))
    kelvin = math_label(r"\Delta\theta = 1\,\mathrm{K}", o + r + depth + RIGHT * 0.3 + UP * 1.2, size=BODY_FONT_SIZE, color=PASTEL_YELLOW, edge="left")
    lanes = [_path([(o + r * fx + u * fy - depth * 0.55)[:2], (o + r * fx + u * fy + depth * 1.7)[:2]]) for fx, fy in ((0.55, 0.22), (0.8, 0.5), (0.45, 0.72))]
    flow = math_label(r"\dot{Q} = U \cdot 1\,\mathrm{m^{2}} \cdot 1\,\mathrm{K}", np.array([3.4, -0.62, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_ORANGE)
    return {"body": body, "dims": dims, "kelvin": kelvin, "lanes": lanes, "flow": flow, "group": VGroup(body, dims, kelvin, flow)}
#endregion


class Beat8_UWert(Scene):
    NARRATION = [
        ("intro",
         "This brings us to the second step. Resistance says how strongly the wall holds back. We want the opposite: how easily heat gets through.",
         "Damit sind wir beim zweiten Schritt. Der Widerstand sagt, wie stark die Wand bremst. Gesucht ist das Gegenteil: wie leicht Wärme durchkommt."),
        ("total",
         r"First we add up the total resistance $R_{\mathrm{T}}$ row by row: the air film $R_{\mathrm{si}}$, every layer with $d/\lambda$, and outside another air film, $R_{\mathrm{se}}$.",
         r"Zuerst addieren wir den Gesamtwiderstand $R_{\mathrm{T}}$: die Luftschicht innen $R_{\mathrm{si}}$, alle Schichten mit $d/\lambda$ und außen die Luftschicht $R_{\mathrm{se}}$."),
        ("flip",
         r"If we invert this sum, we get the U-value, in full the thermal transmittance: $U = 1/R_{\mathrm{T}}$.",
         r"Kehren wir diese Summe um, erhalten wir den U-Wert, mit vollem Namen den Wärmedurchgangskoeffizienten: $U = 1/R_{\mathrm{T}}$."),
        ("unit",
         "Its unit is watts per square metre and kelvin. It means the heat flow through one square metre of wall at one kelvin of difference.",
         "Seine Einheit ist Watt pro Quadratmeter und Kelvin: der Wärmestrom durch einen Quadratmeter Wand bei einem Kelvin Unterschied."),
        ("old",
         r"An uninsulated solid wall from 1960 comes to $U = 1.43\,\mathrm{W/(m^{2}K)}$ in this way. So it loses a lot of heat.",
         r"Eine ungedämmte Massivwand von 1960 kommt so auf $U = 1{,}43\,\mathrm{W/(m^{2}K)}$. Sie verliert also viel Wärme."),
        ("new",
         r"If we give the same wall 20 cm of insulation, the value falls to $U = 0.16\,\mathrm{W/(m^{2}K)}$. The heat flow is then roughly nine times smaller.",
         r"Geben wir derselben Wand 20 cm Dämmung, sinkt der Wert auf $U = 0{,}16\,\mathrm{W/(m^{2}K)}$. Der Wärmestrom ist damit rund neunmal kleiner."),
        ("meaning",
         "So our goal is a low U-value. Every part of the building envelope is judged by this one number.",
         "Unser Ziel ist also ein kleiner U-Wert. An dieser einen Zahl wird jedes Bauteil der Gebäudehülle gemessen."),
    ]
    TOPIC_ENDS = ("intro", "flip", "unit", "new")

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("U-value — how easily heat passes through", "U-Wert — wie leicht Wärme hindurchgeht"))
        din = _din_ref(_references.cite("din-en-iso-6946"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        def _card(cx, layers, tag, tag_color, warm_w, cold_w):
            stack = _wall_section(np.array([cx, B8_CY, 0.0]), layers, foot=0.34)
            label = Text(tag, font_size=LABEL_FONT_SIZE, color=tag_color).move_to(np.array([cx, B8_CY + B8_WALL_H / 2 + 0.28, 0.0]))
            terms = _wall_terms(layers)
            on = [ValueTracker(0.0) for _ in terms]
            u_on = ValueTracker(0.0)

            def r_now():
                return sum(t.get_value() * r for t, r in zip(on, terms))

            r_live = _live(lambda: rf"R_{{\mathrm{{T}}}} = {label_number(r_now(), 2)}\,{UNIT_R}", np.array([cx, 0.08, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="center")
            u_live = _live(lambda: rf"U = \frac{{1}}{{R_{{\mathrm{{T}}}}}} = {label_number(1.0 / sum(terms), 2)}\,{UNIT_U}",
                           np.array([cx, -0.58, 0.0]), size=BODY_FONT_SIZE, color=tag_color, edge="center", gate=u_on)
            right = stack.edges[-1] + 0.06
            share = 1.0 / sum(terms) / U_1960
            lanes = [_path([(right, B8_CY + dy), (right + B8_LEAK_MAX, B8_CY + dy)]) for dy in (-0.75, -0.4, -0.05, 0.3)]
            lanes = lanes if share > 0.5 else lanes[1:3]

            def leak(rt):
                return [flow_animation([(lanes, tag_color, PASTEL_BLUE)], waves=4 if share > 0.5 else 1, radius=0.06, cycles=rt / 1.5)]

            zone = lambda xa, xb, color: _box(xa, B8_CY - B8_WALL_H / 2, xb, B8_CY + B8_WALL_H / 2, stroke_width=0, fill_color=color, fill_opacity=0.10)
            a, b, top = stack.edges[0], stack.edges[-1], B8_CY + B8_WALL_H / 2 - 0.22
            zones = VGroup(zone(a - warm_w, a, PASTEL_ORANGE), zone(b, b + cold_w, PASTEL_BLUE),
                           Text(f"{THETA_I} °C", font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([a - warm_w + 0.12, B8_CY - B8_WALL_H / 2 + 0.22, 0.0]), aligned_edge=LEFT),
                           Text(f"{THETA_E} °C", font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([b + cold_w - 0.12, top, 0.0]), aligned_edge=RIGHT))
            shares = VGroup(*[math_label(rf"{label_number(r, 2)}", np.array([col.get_center()[0], B8_CY - B8_WALL_H / 2 + 0.16, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_WHITE).set_z_index(8)
                              if col.width > 0.6 else VGroup() for col, r in zip(stack, terms)])
            profile, pdots = _wall_profile_line(stack, layers, B8_CY)
            return {"stack": stack, "label": label, "on": on, "u_on": u_on, "r_live": r_live, "u_live": u_live, "profile": profile, "pdots": pdots, "shares": shares,
                    "guides": flow_guides(lanes, tag_color, opacity=0.3), "leak": leak, "card": VGroup(zones, stack, label)}

        U_1960 = 1.0 / sum(_wall_terms(WALL_1960))
        old = _card(-3.45, WALL_1960, tr("Old building 1960, uninsulated", "Altbau 1960, ungedämmt"), PASTEL_RED, 1.45, 1.5)
        new = _card(3.15, WALL_SANIERT, tr("Renovated, 20 cm insulation", "saniert, 20 cm Dämmung"), PASTEL_CYAN, 1.2, 1.5)

        films = VGroup(
            math_label(r"R_{\mathrm{si}}", size=BODY_FONT_SIZE, color=PASTEL_GREEN).next_to(old["stack"], LEFT, buff=0.16),
            math_label(r"R_{\mathrm{se}}", size=BODY_FONT_SIZE, color=PASTEL_GREEN).next_to(old["stack"], RIGHT, buff=0.16),
        )
        table, tile = _resistance_table(WALL_1960), _unit_tile(WALL_1960)
        contrast = VGroup(*[VGroup(math_label(symbol, np.array([1.1, y - 0.12, 0.0]), size=FORMULA_FONT_SIZE, color=color),
                                   Text(text, font_size=BODY_FONT_SIZE, color=color, line_spacing=0.7).move_to(np.array([1.75, y, 0.0]), aligned_edge=LEFT))
                            for symbol, text, y, color in (("R", tr("resistance: how strongly\nthe wall holds heat back", "Widerstand: wie stark\ndie Wand bremst"), 2.1, PASTEL_YELLOW),
                                                           ("U", tr("the opposite: how easily\nheat gets through", "das Gegenteil: wie leicht\nWärme hindurchkommt"), 0.75, PASTEL_ORANGE))])
        contrast.insert(1, Arrow(np.array([1.1, 1.72, 0.0]), np.array([1.1, 1.14, 0.0]), buff=0, color=PASTEL_WHITE, stroke_width=3, tip_length=0.16))

        r_eq, r_box, r_items = math_panel([
            ("rges", r"R_{\mathrm{T}}", P_PRIMARY), (None, "=", PASTEL_WHITE),
            ("rsi", r"R_{\mathrm{si}}", PASTEL_GREEN), (None, "+", PASTEL_WHITE),
            ("sum", r"\Sigma\,\frac{d}{\lambda}", PASTEL_YELLOW), (None, "+", PASTEL_WHITE),
            ("rse", r"R_{\mathrm{se}}", PASTEL_GREEN),
            (None, rf"\quad[R_{{\mathrm{{T}}}}] = {UNIT_R}", P_PRIMARY),
        ], color=P_PRIMARY, edge_buff=1.98)
        u_eq, u_box, u_items = math_panel([
            ("u", "U", PASTEL_ORANGE), (None, "=", PASTEL_WHITE),
            (None, r"\frac{1}{R_{\mathrm{T}}}", P_PRIMARY),
            (None, rf"\quad[U] = {UNIT_U}", P_PRIMARY),
        ], color=PASTEL_ORANGE, edge_buff=1.98)

        def count_layers(card, step, during=lambda rt: [], rows=None):
            for k, (col, tracker) in enumerate(zip(card["stack"], card["on"])):
                self.play(
                    Indicate(col, color=PASTEL_YELLOW, scale_factor=1.0), FadeIn(card["shares"][k]),
                    *([FadeIn(rows[k], shift=LEFT * 0.12)] if rows is not None else []),
                    tracker.animate.set_value(1.0), *during(step),
                    run_time=step,
                )

        def both(rt):
            return [*old["leak"](rt), *new["leak"](rt)]

        def through_tile(rt):
            return [flow_animation([(tile["lanes"], HOT, PASTEL_BLUE)], waves=2, radius=0.075, cycles=rt / 2.0)]

        self.play(FadeIn(old["card"]), run_time=1.0)
        self.play(FadeIn(contrast[0], shift=LEFT * 0.12), run_time=0.8)
        self.play(Create(old["guides"]), FadeIn(contrast[1]), FadeIn(contrast[2], shift=LEFT * 0.12), *old["leak"](1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.8, during=old["leak"])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "total"))
        self.play(FadeOut(contrast), run_time=0.4)
        self.play(FadeOut(old["guides"]), FadeIn(films), FadeIn(r_eq), Create(r_box), FadeIn(table["head"]), run_time=1.0)
        self.wait(1.2)
        self.add(old["r_live"])
        count_layers(old, 0.9, rows=table["rows"])
        self.play(FadeIn(table["total"]), run_time=0.6)
        hold_for(self, self.NARRATION, "total")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "flip"))
        self.play(table["rows"].animate.set_opacity(0.3), table["head"].animate.set_opacity(0.3), Indicate(table["total"][1:], color=PASTEL_YELLOW, scale_factor=1.15), run_time=0.8)
        self.play(
            morphs.transition("heating.fundamentals.flip.r-equation-to-u", source=r_eq, target=u_eq), morphs.transition("heating.fundamentals.flip.r-box-to-u", source=r_box, target=u_box),
            FadeOut(films),
            run_time=1.3,
        )
        hold_for(self, self.NARRATION, "flip")

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "unit"))
        self.play(FadeOut(VGroup(table["head"], table["rows"], table["total"])), run_time=0.4)
        self.play(FadeIn(tile["body"]), run_time=0.8)
        self.play(FadeIn(tile["dims"]), run_time=0.7)
        self.play(FadeIn(tile["kelvin"]), run_time=0.6)
        self.play(FadeIn(tile["flow"], shift=UP * 0.1), *through_tile(1.0), run_time=1.0)
        hold_for(self, self.NARRATION, "unit", during=through_tile)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "old"))
        self.play(Create(old["guides"]), Create(old["profile"]), FadeIn(old["pdots"]), run_time=1.8)
        self.play(*old["leak"](2.2), run_time=2.2)
        self.add(old["u_live"])
        self.play(old["u_on"].animate.set_value(1.0), *old["leak"](1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "old", during=old["leak"])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "new"))
        self.play(FadeOut(tile["group"]), *old["leak"](0.5), run_time=0.5)
        self.play(FadeIn(new["card"]), *old["leak"](0.8), run_time=0.8)
        self.add(new["r_live"])
        count_layers(new, 0.45, old["leak"])
        self.add(new["u_live"])
        self.play(new["u_on"].animate.set_value(1.0), Create(new["guides"]), Create(new["profile"]), FadeIn(new["pdots"]), *old["leak"](1.5), run_time=1.5)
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
B9_UNIT_PER_M = 0.27
B9_W, B9_H = 13.0, 6.0
B9_U_OLD, B9_U_NEW = 1.43, 0.16
B9_Q_FULL = 4500.0
B9_WIN_W, B9_WIN_H = 2.0, 1.5
B9_FACADE_LEFT, B9_FACADE_CY = -5.75, 1.45
B9_WIN_C = (-4.40, 1.855)
B9_WINDOWS = (B9_WIN_C, (-3.59, 1.045))
B9_WALL_AREA = B9_W * B9_H - len(B9_WINDOWS) * B9_WIN_W * B9_WIN_H
B9_SECTION_X, B9_SECTION_PER_M = 2.6, 2.6
B9_ZONE_W = 0.95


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
    """🔲 Centres (column, row, point) of every 1 m² cell of the widest facade (26 m × 6 m) except those whose centre lies behind the window opening."""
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


def _facade_module(left: float):
    """🏢 One facade of 13 m × 6 m in elevation: opaque wall, a faint 1 m² grid and its two windows, one per storey — the piece of wall that is doubled when A doubles."""
    u, w, h = B9_UNIT_PER_M, B9_W * B9_UNIT_PER_M, B9_H * B9_UNIT_PER_M
    bottom = B9_FACADE_CY - h / 2
    base = _box(left, bottom, left + w, bottom + h, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0)
    face = _box(left, bottom, left + w, bottom + h, stroke_color=PASTEL_WHITE, stroke_width=2.4, fill_color=PLASTER, fill_opacity=0.2)
    grid = VGroup(*[Line(np.array([left, bottom + k * u, 0.0]), np.array([left + w, bottom + k * u, 0.0])) for k in range(1, int(B9_H))],
                  *[Line(np.array([left + k * u, bottom, 0.0]), np.array([left + k * u, bottom + h, 0.0])) for k in range(1, int(B9_W))]).set_stroke(PASTEL_WHITE, 1.0, 0.16)
    shift = left - B9_FACADE_LEFT
    windows = VGroup(*[_facade_window((x + shift, y), u)["group"] for x, y in B9_WINDOWS])
    return VGroup(base, face, grid, windows)


def _growing_section(insulated):
    """🧱 The same wall cut open at the facade's height: plaster, masonry, render and, as ``insulated`` runs 0 → 1, the insulation pushing the render outwards; ``right()`` is the outer face."""
    bottom, top = B9_FACADE_CY - B9_H * B9_UNIT_PER_M / 2, B9_FACADE_CY + B9_H * B9_UNIT_PER_M / 2
    widths = lambda: [layer[1] * B9_SECTION_PER_M * (insulated.get_value() if layer[4] == "insulation" else 1.0) for layer in WALL_SANIERT]

    def build():
        x, columns = B9_SECTION_X, VGroup()
        for layer, w in zip(WALL_SANIERT, widths()):
            if w > 1e-3:
                columns.add(_box(x, bottom, x + w, top, stroke_color=layer[3], stroke_width=1.6, fill_color=layer[3], fill_opacity=0.32))
            x += w
        return columns

    masonry = B9_SECTION_X + sum(layer[1] for layer in WALL_SANIERT[:2]) * B9_SECTION_PER_M
    pockets = _air_pockets((masonry, masonry + WALL_SANIERT[2][1] * B9_SECTION_PER_M, bottom, top), seed=3, per_unit=14.0, radii=(0.025, 0.05))
    return {"columns": always_redraw(build), "pockets": pockets, "right": lambda: B9_SECTION_X + sum(widths()), "bottom": bottom, "top": top}


def _lever_symbols(center):
    """🌡️ The two other levers: the same four rooms spread out or packed compactly (area), and a thermometer turned down (temperature difference)."""
    size = 0.26
    rooms = lambda cells, at: VGroup(*[Square(size, stroke_color=PASTEL_CYAN, stroke_width=1.6, fill_color=PASTEL_CYAN, fill_opacity=0.35).move_to(at + np.array([x * size, y * size, 0.0])) for x, y in cells])
    spread = rooms([(-1.5, 0), (-0.5, 0), (0.5, 0), (1.5, 0)], center + np.array([-0.79, 0.72, 0.0]))
    packed = rooms([(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)], center + np.array([-0.79, -0.02, 0.0]))
    compact = VGroup(spread, packed, Text(tr("compactness", "Kompaktheit"), font_size=LABEL_FONT_SIZE, color=PASTEL_CYAN).move_to(center + np.array([-0.79, -0.62, 0.0])))
    at = center + np.array([0.96, 0.3, 0.0])
    tube = RoundedRectangle(width=0.2, height=1.0, corner_radius=0.1, stroke_color=PASTEL_WHITE, stroke_width=2).move_to(at + UP * 0.1)
    bulb = Circle(radius=0.17, stroke_color=PASTEL_WHITE, stroke_width=2, fill_color=PASTEL_RED, fill_opacity=1.0).move_to(at + DOWN * 0.45)
    column = Rectangle(width=0.09, height=0.55, stroke_width=0, fill_color=PASTEL_RED, fill_opacity=1.0).move_to(at + DOWN * 0.1)
    warmth = VGroup(tube, column, bulb, Text(tr("room\ntemperature", "Raum-\ntemperatur"), font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE, line_spacing=0.7).move_to(center + np.array([0.96, -0.74, 0.0])))
    return compact, warmth


class Beat9_WaermestromFormel(Scene):
    NARRATION = [
        ("intro",
         "With the U-value in hand we can finally count watts. For the heat flow through a building element we need just three factors.",
         "Mit dem U-Wert in der Hand können wir endlich Watt zählen. Für den Wärmestrom durch ein Bauteil brauchen wir genau drei Faktoren."),
        ("formula",
         r"We multiply the U-value $U$ by the area $A$ and by the temperature difference $\Delta\theta$. The result is the heat flow $\dot{Q}$ in watts.",
         r"Wir multiplizieren den U-Wert $U$ mit der Fläche $A$ und mit der Temperaturdifferenz $\Delta\theta$. Das Ergebnis ist der Wärmestrom $\dot{Q}$ in Watt."),
        ("u",
         "Here $U$ stands for the quality of the construction. It is the number we have just built from the single layers.",
         "Dabei steht $U$ für die Qualität des Aufbaus. Das ist die Zahl, die wir gerade aus den einzelnen Schichten gebildet haben."),
        ("a",
         "The area $A$ says how much of this construction there is. If we double the wall area, the loss doubles as well.",
         "Die Fläche $A$ sagt, wie viel von diesem Aufbau vorhanden ist. Verdoppeln wir die Wandfläche, verdoppelt sich auch der Verlust."),
        ("dt",
         r"And $\Delta\theta$ is the driver we know from the beginning. If the temperature difference doubles, the loss doubles again.",
         r"Und $\Delta\theta$ ist der Antrieb, den wir vom Anfang kennen. Wird die Temperaturdifferenz doppelt so groß, verdoppelt sich der Verlust wieder."),
        ("power",
         "The main lever in the construction is $U$, because in the wall we choose the insulation ourselves. Compactness and room temperature also count.",
         "Der Haupthebel im Aufbau ist $U$, denn in der Wand wählen wir die Dämmung selbst. Auch Kompaktheit und Raumtemperatur zählen."),
        ("outro",
         r"Uninsulated, this wall loses about $2\,060\,\mathrm{W}$, as much as a heater at full power. Insulated, only about $230\,\mathrm{W}$ remain.",
         r"Ungedämmt verliert diese Wand rund $2\,060\,\mathrm{W}$, so viel wie ein Heizgerät auf voller Stufe. Gedämmt bleiben davon nur rund $230\,\mathrm{W}$."),
    ]
    TOPIC_ENDS = ("formula", "dt", "power")

    def construct(self):
        morphs = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)

        subtitle = section_heading(tr("Heat flow through a component", "Wärmestrom durch ein Bauteil"))
        din = _din_ref(_references.cite("din-en-12831-1"))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        fl, fcy = B9_FACADE_LEFT, B9_FACADE_CY
        fw, fh = B9_W * B9_UNIT_PER_M, B9_H * B9_UNIT_PER_M
        bottom, top = fcy - fh / 2, fcy + fh / 2
        count, a_on = ValueTracker(1.0), ValueTracker(0.0)
        u_t, dt_t, insulated = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        windows_m2 = len(B9_WINDOWS) * B9_WIN_W * B9_WIN_H

        def area():
            return count.get_value() * B9_WALL_AREA

        def q_now():
            return u_t.get_value() * area() * dt_t.get_value()

        def fr():
            return fl + fw * count.get_value()

        twin = _facade_module(fl)
        twin.add_updater(lambda m: m.shift(RIGHT * (fr() - m.get_right()[0])))
        facade = _facade_module(fl).set_z_index(2)
        cell_x, cell_y = fl + 2 * B9_UNIT_PER_M, bottom + B9_UNIT_PER_M
        cell = _box(cell_x, cell_y, cell_x + B9_UNIT_PER_M, cell_y + B9_UNIT_PER_M, stroke_color=PASTEL_CYAN, stroke_width=2.4, fill_color=PASTEL_CYAN, fill_opacity=0.45).set_z_index(4)
        cell_tag = math_label(r"1\,\mathrm{m^{2}}", np.array([cell_x + B9_UNIT_PER_M + 0.1, cell_y + 0.03, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="left").set_z_index(4)
        cell_tag = VGroup(BackgroundRectangle(cell_tag, color=semio_color("dark-5-7"), fill_opacity=1.0, buff=0.05).set_z_index(3), cell_tag)
        view_tag = Text(tr("wall seen from outside", "Wand von außen"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([fl, top + 0.3, 0.0]), aligned_edge=LEFT)
        w_dim = always_redraw(lambda: dim_arrow(np.array([fl, bottom - 0.24, 0.0]), np.array([fr(), bottom - 0.24, 0.0]), color=PASTEL_CYAN))
        h_dim = dim_arrow(np.array([fl - 0.24, bottom, 0.0]), np.array([fl - 0.24, top, 0.0]), color=PASTEL_CYAN)
        w_live = _live(lambda: rf"{label_number(count.get_value() * B9_W)}\,\mathrm{{m}}", lambda: np.array([(fl + fr()) / 2, bottom - 0.6, 0.0]),
                       size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="center")
        h_live = math_label(rf"{label_number(B9_H)}\,\mathrm{{m}}", np.array([fl - 0.42, fcy + 0.1, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_CYAN, edge="right")
        a_live = _live(
            lambda: rf"A = {label_number(count.get_value() * B9_W * B9_H)}\,\mathrm{{m^{{2}}}} - {label_number(count.get_value() * windows_m2)}\,\mathrm{{m^{{2}}}} = {label_number(count.get_value() * B9_WALL_AREA)}\,\mathrm{{m^{{2}}}}",
            np.array([fl, bottom - 1.08, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_CYAN, gate=a_on,
        )
        win_note = Text(tr("windows have their own U-value", "Fenster haben ihren eigenen U-Wert"), font_size=LABEL_FONT_SIZE - 2, color=semio_color("light-5-9")).move_to(
            np.array([fl, bottom - 1.42, 0.0]), aligned_edge=LEFT)

        section = _growing_section(insulated)
        x_in = B9_SECTION_X - B9_ZONE_W
        x_out = B9_SECTION_X + sum(layer[1] for layer in WALL_SANIERT) * B9_SECTION_PER_M + B9_ZONE_W
        zone_in = _box(x_in, bottom, B9_SECTION_X, top, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.12)
        zone_out = always_redraw(lambda: _box(section["right"](), bottom, x_out, top, stroke_width=0, fill_color=PASTEL_BLUE, fill_opacity=0.12))
        cut_tag = Text(tr("the same wall cut open", "dieselbe Wand im Schnitt"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to(np.array([(x_in + x_out) / 2, top + 0.3, 0.0]))
        ti = Text("20 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to(np.array([x_in + B9_ZONE_W / 2, top - 0.22, 0.0]))
        te = Text("0 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(np.array([x_out - B9_ZONE_W / 2, top - 0.22, 0.0]))
        te_cold = Text("−20 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(te)
        te_back = Text("0 °C", font_size=LABEL_FONT_SIZE, color=PASTEL_BLUE).move_to(te)
        u_gate, dt_gate = ValueTracker(0.0), ValueTracker(0.0)
        u_live = _live(lambda: rf"U = {label_number(u_t.get_value(), 2)}\,{UNIT_U}", np.array([(x_in + x_out) / 2, bottom - 0.42, 0.0]),
                       size=BODY_FONT_SIZE, color=PASTEL_ORANGE, edge="center", gate=u_gate)
        dt_live = _live(lambda: _dtheta_src(dt_t.get_value()), np.array([(x_in + x_out) / 2, bottom - 1.02, 0.0]),
                        size=BODY_FONT_SIZE, color=PASTEL_BLUE, edge="center", gate=dt_gate)
        lanes = [_path([(x_in + 0.08, y), (x_out - 0.05, y)]) for y in (bottom + 0.22, bottom + 0.52, bottom + 0.82, bottom + 1.12)]

        def leak(rt):
            q = u_t.get_value() * dt_t.get_value() / (B9_U_OLD * (THETA_I - THETA_E))
            if q < 0.02:
                return []
            used = lanes if q > 0.5 else lanes[1:2]
            return [flow_animation([(used, HOT, PASTEL_BLUE)], waves=max(1, round(3 * q)), radius=0.055, cycles=rt / 2.4)]

        q_gauge = meter(tr("Heat flow", "Wärmestrom"), length=2.3, thickness=0.55, color=PASTEL_RED)
        q_gauge["group"].move_to(np.array([6.0, 1.3, 0.0]))
        q_gauge["label"].align_to(np.array([6.78, 0.0, 0.0]), RIGHT).set_y(top + 0.3)
        set_meter(q_gauge, 0.0)
        q_gauge["fill"].add_updater(lambda m: set_meter(q_gauge, min(1.0, q_now() / B9_Q_FULL)))
        q_gate = ValueTracker(0.0)
        q_live = _live(lambda: rf"{label_number(q_now())}\,\mathrm{{W}}", np.array([6.0, q_gauge["track"].get_bottom()[1] - 0.36, 0.0]),
                       size=BODY_FONT_SIZE, color=PASTEL_RED, edge="center", gate=q_gate)

        eq, eq_box, items = math_panel([
            ("q", r"\dot{Q}", PASTEL_RED), (None, "=", PASTEL_WHITE),
            ("u", "U", PASTEL_ORANGE), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", PASTEL_CYAN), (None, r"\cdot", PASTEL_WHITE),
            ("dt", r"\Delta\theta", PASTEL_BLUE),
            (None, r"\quad\dot{Q}\;\text{in}\;\mathrm{W}", P_PRIMARY),
        ], edge_buff=1.86)

        self.play(FadeIn(facade), FadeIn(view_tag), run_time=1.0)
        self.play(FadeIn(zone_in), FadeIn(section["columns"]), FadeIn(cut_tag), FadeIn(ti), FadeIn(te), run_time=1.0)
        self.add(zone_out)
        self.play(FadeIn(q_gauge["track"]), FadeIn(q_gauge["label"]), run_time=0.6)
        hold_for(self, self.NARRATION, "intro", used=BEAT_SUBTITLE_FADE + 0.3 + 2.6)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "formula"))
        self.play(FadeIn(eq), Create(eq_box), run_time=0.8)
        self.wait(0.7)
        self.add(u_live, dt_live, a_live, q_live, w_live)
        self.play(Indicate(items["u"], color=PASTEL_ORANGE, scale_factor=1.3), u_gate.animate.set_value(1.0), u_t.animate.set_value(B9_U_OLD), run_time=1.2)
        self.play(Indicate(items["a"], color=PASTEL_CYAN, scale_factor=1.3), Create(w_dim), Create(h_dim), FadeIn(h_live), a_on.animate.set_value(1.0), run_time=1.2)
        self.add(q_gauge["fill"])
        self.play(Indicate(items["dt"], color=PASTEL_BLUE, scale_factor=1.3), dt_gate.animate.set_value(1.0), q_gate.animate.set_value(1.0),
                  dt_t.animate.set_value(THETA_I - THETA_E), run_time=1.6)
        hold_for(self, self.NARRATION, "formula", during=leak)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "u"))
        ring_u = highlight_param(items, "u", color=PASTEL_ORANGE)
        self.play(Create(ring_u), *leak(0.5), run_time=0.5)
        self.play(LaggedStart(*[Indicate(col.copy(), color=PASTEL_YELLOW, scale_factor=1.0, remover=True) for col in section["columns"]], lag_ratio=0.5), *leak(1.8), run_time=1.8)
        hold_for(self, self.NARRATION, "u", during=leak)
        self.play(FadeOut(ring_u), run_time=0.25)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "a"))
        ring_a = highlight_param(items, "a", color=PASTEL_CYAN)
        self.play(Create(ring_a), FadeIn(cell), FadeIn(cell_tag), FadeIn(win_note), *leak(0.8), run_time=0.8)
        self.add(twin)
        self.play(*leak(2.4), run_time=2.4)
        self.play(count.animate.set_value(2.0), *leak(2.2), run_time=2.2)
        hold_for(self, self.NARRATION, "a", during=leak)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "dt"))
        self.play(count.animate.set_value(1.0), FadeOut(ring_a), FadeOut(cell), FadeOut(cell_tag), FadeOut(win_note), *leak(1.2), run_time=1.2)
        self.remove(twin)
        ring_dt = highlight_param(items, "dt", color=PASTEL_BLUE)
        self.play(Create(ring_dt), *leak(0.4), run_time=0.4)
        self.play(*leak(1.8), run_time=1.8)
        self.play(
            morphs.transition("heating.fundamentals.dt.outdoor-to-cold", source=te, target=te_cold),
            dt_t.animate.set_value(2 * (THETA_I - THETA_E)),
            run_time=1.4,
        )
        hold_for(self, self.NARRATION, "dt", during=leak)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "power"))
        self.play(
            morphs.transition("heating.fundamentals.dt.cold-back", source=te_cold, target=te_back),
            dt_t.animate.set_value(THETA_I - THETA_E),
            FadeOut(ring_dt),
            run_time=1.0,
        )
        ring_lever = highlight_param(items, "u", color=PASTEL_GREEN)
        lever = Text(tr("insulation", "Dämmung"), font_size=LABEL_FONT_SIZE, color=INSULATION)
        lever.move_to(np.array([B9_SECTION_X + 1.0 + 0.26, top + 0.3, 0.0]))
        self.play(Create(ring_lever), FadeOut(cut_tag), *leak(0.6), run_time=0.6)
        self.play(FadeIn(lever), insulated.animate.set_value(1.0), u_t.animate.set_value(B9_U_NEW), run_time=2.4)
        self.play(FadeIn(section["pockets"]), *leak(0.5), run_time=0.5)
        compact, warmth = _lever_symbols(np.array([-0.3, fcy, 0.0]))
        for symbol, key, color in ((compact, "a", PASTEL_CYAN), (warmth, "dt", PASTEL_BLUE)):
            self.play(FadeIn(symbol, shift=UP * 0.1), Indicate(items[key], color=color, scale_factor=1.25), *leak(0.9), run_time=0.9)
        hold_for(self, self.NARRATION, "power", during=leak)

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "outro"))
        cards = VGroup(watt_anchor(2060, compare="heater", title=tr("uninsulated", "ungedämmt"), color=PASTEL_RED),
                       watt_anchor(230, compare="person", title=tr("insulated", "gedämmt"), color=PASTEL_GREEN))
        wide, tall = max(card.width for card in cards), max(card.height for card in cards)
        for card, x in zip(cards, (-4.75, -0.75)):
            title = card[1][-1]
            card[0].stretch_to_fit_width(wide).stretch_to_fit_height(tall)
            title.align_to(card[0].get_left() + RIGHT * 0.1, LEFT)
            card.scale(0.94).move_to(np.array([x, 1.1, 0.0]))
        person = cards[1][1][1]
        second, spot = person.copy(), person.get_center()
        VGroup(person, second).arrange(RIGHT, buff=0.22).move_to(spot)
        cards[1][1].add(second)
        self.play(FadeOut(VGroup(facade, view_tag, h_dim, h_live, ring_lever, compact, warmth, lever, section["pockets"])), FadeOut(w_dim), FadeOut(w_live),
                  a_on.animate.set_value(0.0), insulated.animate.set_value(0.0), u_t.animate.set_value(B9_U_OLD), run_time=0.8)
        self.play(FadeIn(cards[0], shift=UP * 0.1), *leak(0.8), run_time=0.8)
        self.play(*leak(4.3), run_time=4.3)
        self.play(FadeIn(cards[1], shift=UP * 0.1), FadeIn(lever), insulated.animate.set_value(1.0), u_t.animate.set_value(B9_U_NEW), run_time=1.4)
        self.play(FadeIn(section["pockets"]), *leak(0.5), run_time=0.5)
        hold_for(self, self.NARRATION, "outro", during=leak)

        q_gauge["fill"].clear_updaters()
        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
