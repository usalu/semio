"""☀️ Heating — Solarer Wärmegewinn.

One south window carries the whole chain Q̇_S = I_s · A · g_⊥ · F_F · F_W · F_S · F_C
(DIN V 4108-6, 6.4): every factor is read from the drawing (dimension arrows, frame
face, counted ray packets, sunlit glass height) and counts up from zero while it grows.
Formulas and units are typeset with the ``math_*`` helpers from
``manim_visuals``; German ``caption_bar`` / ``hold_for`` keep VO sync. Houses,
rooms, sun, moon, straight rays, light pulses and heat ripples are the Physical
Fundamentals glyphs, so light and heat keep moving while each subtitle is read.
"""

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
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
section_assembly = _manim_module.section_assembly
PASTEL_WHITE = _manim_module.PASTEL_WHITE
PASTEL_CYAN = _manim_module.PASTEL_CYAN
PASTEL_TEAL = _manim_module.PASTEL_TEAL
PASTEL_ORANGE = _manim_module.PASTEL_ORANGE
PASTEL_YELLOW = _manim_module.PASTEL_YELLOW
PASTEL_RED = _manim_module.PASTEL_RED
PASTEL_BLUE = _manim_module.PASTEL_BLUE
PASTEL_GREEN = _manim_module.PASTEL_GREEN
PASTEL_PURPLE = _manim_module.PASTEL_PURPLE
in_place = _manim_module.in_place
lower_blinds = _manim_module.lower_blinds
blind_lowering = _manim_module.blind_lowering
window_blind = _manim_module.window_blind
highlight_param = _manim_module.highlight_param
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
load_vo_timing = _manim_module.load_vo_timing
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)
radiation_ray = _manim_module.radiation_ray
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
staffage = _manim_module.staffage
staffage_height = _manim_module.staffage_height
staffage_parts = _manim_module.staffage_parts
lamella_faces = _manim_module.lamella_faces
raffstore_glyph = _manim_module.raffstore_glyph
furnish = _manim_module.furnish
furnish_house = _manim_module.furnish_house
footprint = _manim_module.footprint
room_metre = _manim_module.room_metre
dim_arrow = _manim_module.dim_arrow
math_text = _manim_module.math_text
unit_text = _manim_module.unit_text
NARROW_SPACE = _manim_module.NARROW_SPACE
math_row = _manim_module.math_row
math_readout = _manim_module.math_readout
math_panel = _manim_module.math_panel
fit_band = _manim_module.fit_band
SAFE_BOTTOM = _manim_module.SAFE_BOTTOM
math_label = _manim_module.math_label
label_number = _manim_module.label_number
house_section = _manim_module.house_section
window_glyph = _manim_module.window_glyph
emphasize_casement = _manim_module.emphasize_casement
room_section = _manim_module.room_section
sun_glyph = _manim_module.sun_glyph
moon_glyph = _manim_module.moon_glyph
sun_rays = _manim_module.sun_rays
shine = _manim_module.shine
ripples = _manim_module.ripples
pulse_flashes = _manim_module.pulse_flashes
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
flow_animation = _manim_module.flow_animation

# 🗣️ Timing follows German captions (reading floor in hold_for).

# 🏔️ Persistent topic title — Write once on Beat1, self.add() on later beats.
TITLE_DE = "Solarer Wärmegewinn"

COLOR_G = PASTEL_YELLOW
COLOR_A = PASTEL_CYAN
COLOR_WIN = PASTEL_CYAN
COLOR_FRAME = semio_color("gray-600")
COLOR_FF = PASTEL_ORANGE
COLOR_GVAL = PASTEL_GREEN
COLOR_REFL = semio_color("light-gray")
COLOR_GLASS_HEAT = PASTEL_RED
COLOR_FSH = PASTEL_PURPLE
COLOR_HEAT = PASTEL_ORANGE
COLOR_SLAB = semio_color("gray-400")
COLOR_MASS = PASTEL_CYAN
COLOR_C = PASTEL_GREEN
COLOR_FC = PASTEL_TEAL
COLOR_FW = PASTEL_RED

SYM_QS = r"\dot{Q}_{\mathrm{S}}"
SYM_QS_E = r"Q_{\mathrm{S}}"
SYM_IS = r"I_{\mathrm{s}}"
SYM_G = r"g_{\perp}"
SYM_FF = r"F_{\mathrm{F}}"
SYM_FW = r"F_{\mathrm{W}}"
SYM_FS = r"F_{\mathrm{S}}"
SYM_FC = r"F_{\mathrm{C}}"
PANEL_SIZE = 27
OPENING_PANEL_BUFF = 1.73
UNIT_TAIL = rf"\quad[{SYM_QS}] = \mathrm{{W}}"

#region Example window
# The one south window of the shared example house:
# 1,2 m × 1,6 m, clear winter day I_s = 400 W/m², glass share F_F = 0,70 from the
# frame face width, g_⊥ = 0,60 from the energy split at the glass, F_S from the sunlit
# glass height under an overhang sized for 0,80 at the winter sun, F_C = 0,15 with the
# blind lowered and F_W = 0,90 for non-perpendicular incidence (DIN V 4108-6).
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
WIN_W, WIN_H = _example.WINDOW_W_M, _example.WINDOW_H_M
WIN_A = _example.WINDOW_A_M2
G_WINTER = _example.I_S_WINTER_W_M2
FF_GLASS = _example.F_F
FW_INCIDENCE = _example.F_W
FRAME_FACE = ((WIN_W + WIN_H) - np.sqrt((WIN_W + WIN_H) ** 2 - 4 * WIN_W * WIN_H * (1 - FF_GLASS))) / 4
SHARE_R, SHARE_T, SHARE_IN, SHARE_OUT = _example.G_SHARE_REFLECTED, _example.G_SHARE_DIRECT, _example.G_SHARE_SECONDARY_IN, _example.G_SHARE_SECONDARY_OUT
SHARE_ABS = SHARE_IN + SHARE_OUT
G_VALUE = _example.G_PERP
ROOM_DEPTH, ROOM_H, SILL_H = 5.0, 2.6, 0.6
ELEV_SUMMER, ELEV_WINTER = 60.0, 20.0
ROOF_OVERHANG = 1.07
FS_WINTER = _example.F_S_WINTER
FC_WINTER = _example.F_C_NONE
AWNING_DEPTH = (1 - FS_WINTER) * WIN_H / np.tan(np.radians(ELEV_WINTER))
FS_SUMMER = max(0.0, 1 - AWNING_DEPTH * np.tan(np.radians(ELEV_SUMMER)) / WIN_H)
PHI_GA = G_WINTER * WIN_A
PHI_SOLAR = PHI_GA * G_VALUE * FF_GLASS * FW_INCIDENCE * FS_WINTER * FC_WINTER
SLAB_L, SLAB_B, SLAB_D = 5.0, 4.0, 0.10
RHO_BETON, C_BETON, DT_SLAB = 2400.0, 1000.0, 2.0
#endregion


#region Shared
def _din_ref(text: str):
    """📖 Standards citation for the beat, pinned to the empty top-right corner.

    Same size, colour, opacity and corner as ``_din_ref`` in the other Heating
    clips. The solar-gain chain — Q̇_S = I_s · A · g_⊥ · F_F · F_W · F_S · F_C —
    is the DIN V 4108-6 method (6.4 Solare Wärmegewinne, Anhang B.4 for F_C); the g-value beat
    cites DIN EN 410 next to it. Added in absolute frame coordinates.
    """
    ref = Text(text, font_size=LABEL_FONT_SIZE - 3, color=P_PRIMARY)
    ref.set_opacity(0.72)
    ref.to_corner(UR, buff=0.30)
    return ref
#endregion


#region Physical Fundamentals glyphs
# Sun, rays, light pulses and heat ripples come from the Physical Fundamentals
# vocabulary in ``manim_visuals``; these wrappers only fix the module's size,
# pastel colours and pulse pacing.
SUN_SCALE = 0.42


SUN_TICKS = 12


def _sun(pos):
    """🌞 Physical Fundamentals sun at the size every solar beat uses, with a soft corona and a ring of ray ticks — ``halo``, ``ticks`` and ``disc`` stay addressable."""
    pos = np.array(pos, dtype=float)
    disc = sun_glyph(pos, PASTEL_YELLOW).scale(SUN_SCALE)
    radius = disc.width / 2
    halo = VGroup(*[Circle(radius=radius * k, stroke_width=0, fill_color=PASTEL_YELLOW, fill_opacity=o).move_to(pos)
                    for k, o in ((1.45, 0.16), (1.95, 0.08), (2.6, 0.04))])
    ticks = VGroup(*[Line(pos + radius * 1.25 * np.array([np.cos(a), np.sin(a), 0.0]),
                          pos + radius * (1.55 if i % 2 else 1.8) * np.array([np.cos(a), np.sin(a), 0.0]),
                          color=PASTEL_YELLOW, stroke_width=2.4, stroke_opacity=0.8).set_cap_style(CapStyleType.ROUND)
                     for i, a in enumerate(np.linspace(0, TAU, SUN_TICKS, endpoint=False))])
    sun = VGroup(halo, ticks, disc)
    sun.halo, sun.ticks, sun.disc = halo, ticks, disc
    return sun


def _ground(x0: float, x1: float, y: float, *, depth: float = 0.3):
    """🟫 Ground line with a soil band and one soil layer line — the plane every outdoor sun and loss path stands on."""
    band = Rectangle(width=x1 - x0, height=depth, stroke_width=0, fill_color=COLOR_SLAB, fill_opacity=0.16).move_to([(x0 + x1) / 2, y - depth / 2, 0])
    top = Line([x0, y, 0], [x1, y, 0], color=P_PRIMARY, stroke_width=2.2)
    layer = Line([x0, y - depth * 0.55, 0], [x1, y - depth * 0.55, 0], color=COLOR_SLAB, stroke_width=1.1, stroke_opacity=0.45)
    return VGroup(band, top, layer)


def _tag(text: str, color, at, side: float, *, size: float = LABEL_FONT_SIZE):
    """🏷️ One-line label beside ``at`` — to its right for ``side`` > 0, to its left otherwise."""
    return Text(text, font_size=size, color=color).next_to(np.array([at[0], at[1], 0.0]), RIGHT if side > 0 else LEFT, buff=0.1)


def _soft_ray(start, end, *, width: float = 2.2, opacity: float = 0.85, fade: bool = True):
    """🌅 Straight sun ray that fades in from transparent at its sun-side end."""
    ray = radiation_ray(start, end, color=COLOR_G, stroke_width=width)
    if not fade:
        return ray.set_stroke(opacity=opacity)
    heading = np.asarray(end, dtype=float) - np.asarray(start, dtype=float)
    return ray.set_stroke(opacity=[0.0, opacity, opacity]).set_sheen_direction(heading / np.linalg.norm(heading))


def _parallel_starts(sun_c, hits, gap: float = 0.5):
    """📐 Shared sun direction onto ``hits`` and each ray's start ``gap`` clear of the sun's centre."""
    sun_c = np.array(sun_c, dtype=float)
    hits = [np.array(h, dtype=float) for h in hits]
    aim = np.mean(hits, axis=0) - sun_c
    aim /= np.linalg.norm(aim)
    return aim, [h - aim * (float(np.dot(h - sun_c, aim)) - gap) for h in hits]


def _pulses(paths, rt: float, *, color=COLOR_G, width: float = 5.0, every: float = 1.6, lead: float = 0.3):
    """⚡ Light pulses along ray polylines, as many rounds as fit into ``rt`` seconds.

    Each pulse starts ``lead`` of the way along the first leg, where a ray that fades in from its sun side is
    already visible, so no pulse is born in empty sky.
    """
    trimmed = [[np.asarray(p[0]) + lead * (np.asarray(p[1]) - np.asarray(p[0])), *p[1:]] for p in paths]
    return pulse_flashes(trimmed, color, repeats=max(1, int(rt / every)), width=width)
#endregion


#region Readouts into the panel
def _freeze(*mobs):
    """🧊 Stop live readouts from redrawing once their value has settled."""
    for mob in mobs:
        mob.clear_updaters()


def _wipe(scene, *mobs):
    """🧹 Zero fill/stroke opacity on every drawable leaf, then drop from the scene.

    ``FadeOut`` on nested ``math_text`` / ``Text`` leaves Cairo glyphs painted — parent
    VGroup opacity does not cascade to Text leaves. Explicit leaf wipe is required.
    https://docs.manim.community/en/stable/reference/manim.mobject.mobject.Mobject.html#manim.mobject.mobject.Mobject.family_members_with_points
    """
    alive = [m for m in mobs if m is not None]
    if not alive:
        return
    for mob in alive:
        mob.clear_updaters()
        for leaf in mob.family_members_with_points():
            leaf.set_fill(opacity=0)
            leaf.set_stroke(opacity=0)
            leaf.set_opacity(0)
        mob.set_opacity(0)
    scene.remove(*alive)


def _fly_into(scene, stage, prefix, panel, sources, *, run_time: float = 1.2):
    """🧲 Hand on-stage readouts over to their formula slots: each source lights up where it stands, then its symbol appears in the row — nothing travels across the drawing — and the rest of the panel follows.

    https://docs.manim.community/en/stable/reference/manim.animation.indication.Indicate.html
    """
    row, box, items = panel
    copies = {}
    for key, src in sources.items():
        copy = src.copy()
        copy.clear_updaters()
        for part in copy.get_family():
            part._layout_zone = "formula"
        copies[key] = copy
    scene.play(*[Indicate(copy, color=PASTEL_WHITE, scale_factor=1.0) for copy in copies.values()], run_time=run_time * 0.6)
    scene.play(*[in_place(stage.transition(f"{prefix}.{key}", source=copies[key], target=items[key])) for key in copies], run_time=run_time * 0.6)
    rest = VGroup(*[m for m in row.submobjects if all(m is not items[key] for key in sources)])
    scene.play(FadeIn(rest), Create(box), run_time=0.6)
#endregion


#region Sun geometry
# The sun is so far away that its rays reach the facade parallel. A room
# section is a dict of screen coordinates (facade plane ``x_w``, back wall
# ``x_b``, floor ``y_f``, sill ``y_s``, window top ``y_t``, ceiling ``y_c``);
# shades are axis-aligned boxes outside the facade whose lower outer edge
# decides where the grazing ray crosses the glass.
def _room_geo(x_w: float, y_f: float, s: float) -> dict:
    """📏 Screen geometry of the example room — facade plane ``x_w``, floor ``y_f``, ``s`` units per metre."""
    return {
        "x_w": x_w, "x_b": x_w - ROOM_DEPTH * s, "y_f": y_f, "y_s": y_f + SILL_H * s,
        "y_t": y_f + (SILL_H + WIN_H) * s, "y_c": y_f + ROOM_H * s, "s": s, "wall": 0.36 * s, "slab": 0.30 * s,
    }


def _block(x0, x1, y0, y1):
    """🧱 Axis-aligned building element in the shared opaque section material."""
    return section_material(Polygon([x0, y0, 0], [x1, y0, 0], [x1, y1, 0], [x0, y1, 0]))


def _section_room(geo: dict, *, roof_tip=None) -> dict:
    """🏠 Room section: floor and ceiling slab (optionally running out as a roof overhang), back wall, glazed facade."""
    w, sl = geo["wall"], geo["slab"]
    tip = geo["x_w"] if roof_tip is None else roof_tip
    parts = (
        (geo["x_b"] - w, geo["x_w"], geo["y_f"] - sl, geo["y_f"], _manim_module.FLOOR_LAYERS, "top"),
        (geo["x_b"] - w, tip, geo["y_c"], geo["y_c"] + sl, _manim_module.ROOF_LAYERS, "bottom"),
        (geo["x_b"] - w, geo["x_b"], geo["y_f"], geo["y_c"], _manim_module.WALL_LAYERS, "right"),
        (geo["x_w"] - w, geo["x_w"], geo["y_f"], geo["y_s"], _manim_module.WALL_LAYERS, "left"),
        (geo["x_w"] - w, geo["x_w"], geo["y_t"], geo["y_c"], _manim_module.WALL_LAYERS, "left"),
    )
    shell = section_assembly(*[_block(*part[:4]) for part in parts])
    layers = VGroup(*[_manim_module.construction_layers(part[:4], part[4], part[5]) for part in parts]).set_z_index(2)
    win = emphasize_casement(window_glyph(
        geo["x_w"] - w / 2, geo["y_s"], geo["y_t"], depth=0.85 * (geo["y_t"] - geo["y_s"]),
        color=COLOR_WIN, wall=w, inward=-1))
    glass = win["group"]
    ground = Line([geo["x_w"], geo["y_f"], 0], [6.6, geo["y_f"], 0], color=P_PRIMARY, stroke_width=2.2)
    return {
        "shell": shell, "layers": layers, "glass": glass, "window": win, "ground": ground, "group": VGroup(ground, shell, layers, glass),
        "roof_box": (geo["x_b"] - w, tip, geo["y_c"], geo["y_c"] + sl),
    }


def _sun_dir(elev: float):
    """🧭 Unit vector from the facade toward the sun at ``elev`` degrees (sun on the right)."""
    a = np.radians(elev)
    return np.array([np.cos(a), np.sin(a), 0.0])


def _lit_top(elev: float, geo: dict, edges) -> float:
    """🔝 Highest sunlit glass point — window top or where the ray grazing a shade's lower outer edge meets the facade."""
    t = np.tan(np.radians(elev))
    return min([geo["y_t"]] + [y0 - (x1 - geo["x_w"]) * t for x1, y0 in edges])


def _sill_clear(elev: float, geo: dict) -> float:
    """🪟 Lowest height at the outer face from which a ray clears the inner edge of the sill; everything below lands on the sill board."""
    return geo["y_s"] + geo["wall"] * np.tan(np.radians(elev))


def _room_hit(p, elev: float, geo: dict):
    """🎯 Where a ray entering the facade at ``p`` lands — on the sill, on the floor or, if it runs past the depth, on the back wall."""
    t = np.tan(np.radians(elev))
    if p[1] < _sill_clear(elev, geo) - 1e-9:
        return np.array([geo["x_w"] - (p[1] - geo["y_s"]) / t, geo["y_s"], 0.0])
    run = (p[1] - geo["y_f"]) / t
    depth = geo["x_w"] - geo["x_b"]
    if run <= depth:
        return np.array([geo["x_w"] - run, geo["y_f"], 0.0])
    return np.array([geo["x_b"], p[1] - depth * t, 0.0])


def _sun_patch(elev: float, geo: dict, edges=()) -> list:
    """🟨 Sunlit section polygon between the ray over the lit glass top and the ray over the sill, clipped by floor and back wall.

    The patch can only fall away from the window, so the upper back corner of
    the room is never reached by direct sun.
    """
    top = _lit_top(elev, geo, edges)
    if top <= _sill_clear(elev, geo) + 1e-3:
        return []
    a = np.array([geo["x_w"], top, 0.0])
    b = np.array([geo["x_w"], _sill_clear(elev, geo), 0.0])
    ha, hb = _room_hit(a, elev, geo), _room_hit(b, elev, geo)
    on_wall = ha[0] <= geo["x_b"] + 1e-6
    on_floor = hb[1] <= geo["y_f"] + 1e-6 and hb[0] > geo["x_b"] + 1e-6
    corner = [np.array([geo["x_b"], geo["y_f"], 0.0])] if on_wall and on_floor else []
    return [a, ha, *corner, hb, b]


def _patch_mob(points, color=PASTEL_ORANGE):
    """🟧 Faint sunlit shaft plus the sunlit floor and back-wall stretch drawn bold."""
    if len(points) < 3:
        return VGroup()
    fill = Polygon(*points, stroke_width=0, fill_color=COLOR_G, fill_opacity=0.12)
    lit = VMobject(stroke_color=color, stroke_width=6, stroke_opacity=0.9)
    lit.set_points_as_corners(points[1:-1])
    return VGroup(fill, lit)


def _box_exit(p, u, box):
    """📦 Distance along ``u`` at which the ray from ``p`` leaves an axis-aligned box, or ``None`` if it misses."""
    lo, hi = 0.0, np.inf
    for pc, uc, a, b in ((p[0], u[0], box[0], box[1]), (p[1], u[1], box[2], box[3])):
        if abs(uc) < 1e-9:
            if not a <= pc <= b:
                return None
            continue
        t0, t1 = sorted(((a - pc) / uc, (b - pc) / uc))
        lo, hi = max(lo, t0), min(hi, t1)
    return hi if hi >= lo else None


RAY_REACH = 3.0


def _ray_paths(elev: float, geo: dict, boxes, heights, sun_at) -> list:
    """🧵 Polyline of every parallel ray at one elevation — sun side, then the facade or shade it stops at, then the room.

    ``heights`` are the facade-plane heights the rays aim at; every ray starts at
    most ``RAY_REACH`` out from the facade, so the parallel bundle never reads
    wider than the sun.
    """
    u = _sun_dir(elev)
    paths = []
    for h in heights:
        p = np.array([geo["x_w"], h, 0.0])
        hits = [t for t in (_box_exit(p, u, b) for b in boxes) if t is not None]
        start = p + u * min(RAY_REACH, max(float(np.dot(np.asarray(sun_at) - p, u)) - 0.6, 0.3))
        if hits:
            paths.append([start, p + u * max(hits)])
        elif geo["y_s"] <= h <= geo["y_t"]:
            paths.append([start, p, _room_hit(p, elev, geo)])
        else:
            paths.append([start, p])
    return paths


def _sun_rays(elev: float, geo: dict, boxes, heights, sun_at):
    """🔆 Parallel straight rays at one elevation — bright and fading in outside, dimmer past the glass."""
    return VGroup(*[
        VGroup(_soft_ray(path[0], path[1], width=1.8, opacity=0.75),
               *([_soft_ray(path[1], path[2], width=1.8, opacity=0.5, fade=False)] if len(path) > 2 else []))
        for path in _ray_paths(elev, geo, boxes, heights, sun_at)
    ])


def _patch_spots(points, geo: dict) -> list:
    """♨️ Ripple sources on a sun patch — ``(point, facing)`` on the lit floor and the lit back wall."""
    if len(points) < 3:
        return []
    lit = points[1:-1]
    floor = [q for q in lit if q[1] <= geo["y_f"] + 1e-6]
    wall = [q for q in lit if q[0] <= geo["x_b"] + 1e-6]
    spots = [(interpolate(floor[0], floor[-1], f) + UP * 0.03, None) for f in (0.3, 0.75)] if len(floor) > 1 else []
    if len(wall) > 1:
        spots.append(((wall[0] + wall[-1]) / 2 + RIGHT * 0.03, 0.0))
    return spots
#endregion


#region Beat1 — Verlust zu Gewinn
def _loss_watts() -> dict:
    """🧊 Transmission loss in W of roof, wall with door, windows and floor — U · A · Δθ of each row of the running example's envelope table."""
    rows = {name: area * u * delta for name, area, u, delta in _example.ENVELOPE}
    return {"roof": rows["Dach"], "wall": rows["Außenwand"] + rows["Haustür"], "window": rows["Fenster"], "floor": rows["Boden"]}


LOSS_W = _loss_watts()


def _watts_text(watts: float) -> str:
    """🔌 Power rounded to 10 W with narrow-space thousands and a unit, for plain ``Text`` labels."""
    return unit_text(f"{int(round(watts, -1)):,}".replace(",", NARROW_SPACE), "W")


def _loss_radius(watts: float) -> float:
    """⚪ Particle radius of a loss stream — grows with the square root of its power, so the area of the dots follows U · A · Δθ."""
    return 0.045 + 0.06 * float(np.sqrt(watts / max(LOSS_W.values())))


def _reflect(direction, normal):
    """🪞 Direction ``direction`` mirrored off a surface with unit ``normal``."""
    return direction - 2 * float(np.dot(direction, normal)) * normal


class Beat1_VerlustZuGewinn(Scene):
    """🔄 Envelope heat loss next to free solar gain."""

    NARRATION = [
        ("loss",
         r"Back to the whole house: heat leaves through windows, wall, roof and floor. That is the transmission loss $Q_{\mathrm{T}}$.",
         r"Zurück zum ganzen Haus: Durch Fenster, Wand, Dach und Boden geht Wärme hinaus. Das ist der Transmissionsverlust $Q_{\mathrm{T}}$."),
        ("flip",
         "At the same time, however, the sun shines in through the windows and supplies free heat.",
         "Gleichzeitig scheint aber die Sonne durch die Fenster herein und liefert freie Wärme."),
        ("gain",
         r"It also reaches roof and walls, and this makes the solar heat gain $Q_{\mathrm{S}}$. With the internal gains $Q_{\mathrm{i}}$ it forms the gains $Q_{\mathrm{g}}$.",
         r"Auch Dach und Wände trifft sie, und so entsteht der solare Wärmegewinn $Q_{\mathrm{S}}$. Mit den internen Gewinnen $Q_{\mathrm{i}}$ bildet er die Gewinne $Q_{\mathrm{g}}$."),
    ]
    TOPIC_ENDS = ("flip",)

    def construct(self):
        apply_scene_style(self)

        subtitle = section_heading(tr("From heat loss to solar gain", "Von Wärmeverlust zu solarem Gewinn"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(self.NARRATION, "loss"))

        s = 1.25
        house = house_section(np.array([0.2, -0.12, 0.0]), scale=s)
        x_l, x_r = house["bottom_left"][0], house["bottom_right"][0]
        y_f, y_mid = house["bottom_left"][1], house["level_1"].get_center()[1]
        y_lo, y_hi = house["windows"][0]["center"][1], house["windows"][1]["center"][1]
        eave_l = house["eave_left"]
        peak = house["roof_peak"]
        ground = _ground(-6.8, 6.8, float(house["floor"].get_bottom()[1]))

        def roof_y(x):
            return eave_l[1] + (peak[1] - eave_l[1]) * (1 - abs(x - peak[0]) / (peak[0] - eave_l[0]))

        def leak(x_in, y_in, x_out, side):
            return smooth_path([[x_in, y_in, 0], [x_out, y_in + 0.04, 0], [x_out + side * 0.55, y_in + 0.22, 0],
                                [x_out + side * 1.0, y_in + 0.5, 0]])

        def roof_leak(x):
            side = np.sign(x - peak[0])
            y = roof_y(x)
            return smooth_path([[x - side * 0.25, y - 0.45, 0], [x, y, 0], [x + side * 0.3, y + 0.42, 0],
                                [x + side * 0.65, y + 0.72, 0]])

        floor_x = peak[0] + 0.9
        parts = {
            "window": [leak(x_l + 0.85, y, x_l, -1) for y in (y_lo - 0.18, y_hi + 0.12)],
            "wall": [leak(x_r - 0.38, y, x_r, 1) for y in (y_lo + 0.02, y_hi + 0.12)],
            "roof": [roof_leak(peak[0] + dx) for dx in (-1.05, 1.05)],
            "floor": [smooth_path([[floor_x, y_f + 0.3, 0], [floor_x, y_f - 0.15, 0], [floor_x, y_f - 0.62, 0]])],
        }
        loss_paths = [p for group in parts.values() for p in group]
        loss_guides = flow_guides(loss_paths, PASTEL_CYAN, opacity=0.3, visible=False)
        names = {"window": tr("Windows", "Fenster"), "wall": tr("Wall with door", "Wand mit Tür"), "roof": tr("Roof", "Dach"), "floor": tr("Floor", "Boden")}
        tag_at = {"window": ((x_l - 1.25, (y_lo + y_hi) / 2 + 0.2), -1), "wall": ((x_r + 1.15, (y_lo + y_hi) / 2 + 0.2), 1),
                  "roof": ((peak[0] + 1.98, roof_y(peak[0] + 1.05) + 0.75), 1), "floor": ((floor_x + 0.3, float(ground.get_bottom()[1]) - 0.26), 1)}
        tags = VGroup(*[_tag(f"{names[k]} {_watts_text(LOSS_W[k])}", PASTEL_CYAN, *tag_at[k]) for k in parts])
        loss_label = VGroup(
            Text(tr("Heat loss", "Wärmeverlust"), font_size=BODY_FONT_SIZE, color=PASTEL_CYAN),
            math_text(rf"Q_{{\mathrm{{T}}}} \approx {label_number(_example.PHI_T_W)}\,\mathrm{{W}}", font_size=BODY_FONT_SIZE, color=PASTEL_CYAN),
        ).arrange(DOWN, buff=0.14).move_to([5.0, 1.15, 0])
        temps = VGroup(
            math_label(rf"\theta_{{\mathrm{{e}}}} = {label_number(_example.THETA_E_WINTER_C)}\,\mathrm{{°C}}", np.array([-5.0, -1.2, 0.0]), size=BODY_FONT_SIZE, color=PASTEL_CYAN),
            math_label(rf"\theta_{{\mathrm{{i}}}} = {label_number(_example.THETA_I_WINTER_C)}\,\mathrm{{°C}}", np.array([peak[0] - 0.35, y_mid + 0.28, 0.0]), size=LABEL_FONT_SIZE, color=PASTEL_ORANGE),
        )

        def leaking(rt):
            return [flow_animation([(group, PASTEL_ORANGE, PASTEL_CYAN)], waves=5, radius=_loss_radius(LOSS_W[key]),
                                   cycles=max(1.0, rt / 1.3)) for key, group in parts.items()]

        occupants = furnish_house(house)
        self.play(FadeIn(caption), Create(house["group"]), FadeIn(ground), FadeIn(occupants["group"]), run_time=1.4)
        self.play(FadeIn(temps, shift=UP * 0.1), LaggedStart(*[FadeIn(t, shift=RIGHT * 0.1 * np.sign(tag_at[k][1])) for t, k in zip(tags, parts)], lag_ratio=0.25),
                  FadeIn(loss_label), *leaking(1.4), run_time=1.4)
        hold_for(self, self.NARRATION, "loss", used=1.4 + 1.4, during=leaking)

        sun_c = np.array([-5.45, 1.55, 0.0])
        sun = _sun(sun_c)

        def glowing(rt):
            return [UpdateFromAlphaFunc(sun, lambda m, a: m.ticks.set_stroke(opacity=0.55 + 0.3 * np.cos(TAU * a)), rate_func=linear)]

        slope = (peak - eave_l) / np.linalg.norm(peak - eave_l)
        n_roof = np.array([-slope[1], slope[0], 0.0])
        n_wall = np.array([-1.0, 0.0, 0.0])
        roof_hits = [np.array([x, roof_y(x), 0.0]) for x in (peak[0] - 1.8, peak[0] - 1.0)]
        wall_hit = np.array([x_l, y_mid, 0.0])
        glass_hits = [np.array([x_l, w["center"][1] + dy, 0.0]) for w in house["windows"] for dy in (0.12, -0.12)]
        opaque = [(h, n_roof) for h in roof_hits] + [(wall_hit, n_wall)]
        d, starts = _parallel_starts(sun_c, [*roof_hits, wall_hit, *glass_hits], gap=0.75)
        floors = (y_f, y_mid)
        lands = [h + d * (fy - h[1]) / d[1] for h, fy in zip(glass_hits, np.repeat(floors, 2))]
        outer = VGroup(*[_soft_ray(a, h) for a, h in zip(starts, [*roof_hits, wall_hit, *glass_hits])])
        inner = VGroup(*[_soft_ray(h, p, width=2.0, opacity=0.5, fade=False) for h, p in zip(glass_hits, lands)])
        bounced = VGroup(*[radiation_ray(h, h + _reflect(d, n) * 0.85, color=COLOR_REFL, stroke_width=1.8).set_stroke(opacity=0.55) for h, n in opaque])
        patches = VGroup(*[Line(lands[k], lands[k + 1], color=COLOR_G, stroke_width=6, stroke_opacity=0.8) for k in (0, 2)])
        opaque_paths = [[a, h] for a, h in zip(starts[:3], [*roof_hits, wall_hit])]
        glass_paths = [[a, h, p] for a, h, p in zip(starts[3:], glass_hits, lands)]
        warm = [(lands[k] + lands[k + 1]) / 2 + UP * 0.03 for k in (0, 2)]
        skin = [(h + n * 0.04, float(np.arctan2(n[1], n[0]))) for h, n in opaque]
        far_losses = {"wall": parts["wall"], "roof": parts["roof"][1:], "floor": parts["floor"]}

        def still_leaking(rt):
            return [flow_animation([(group, PASTEL_ORANGE, PASTEL_CYAN)], waves=5, radius=_loss_radius(LOSS_W[key]),
                                   cycles=max(1.0, rt / 1.3)) for key, group in far_losses.items()]

        def through_windows(rt):
            return [_pulses(glass_paths, rt), ripples(warm, r_max=0.5, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4)), *glowing(rt)]

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "flip"))
        self.play(FadeOut(tags), FadeOut(temps), FadeIn(sun, scale=0.7), *still_leaking(0.8), run_time=0.8)
        self.play(LaggedStart(*[Succession(Create(a, rate_func=linear), Create(b, rate_func=linear)) for a, b in zip(outer[3:], inner)], lag_ratio=0.12),
                  *still_leaking(1.4), run_time=1.4)
        self.play(FadeIn(patches), *still_leaking(0.4), run_time=0.4)
        hold_for(self, self.NARRATION, "flip", during=lambda rt: [*through_windows(rt), *still_leaking(rt)])

        caption = swap_caption(self, caption, subtitle_text(self.NARRATION, "gain"))
        bar_x, bar_base, unit = 4.75, -1.45, 2.5 / (_example.Q_SOL_KWH_PER_A + _example.Q_INT_KWH_PER_A)
        q_s, q_i = ValueTracker(0.0), ValueTracker(0.0)

        def segment(low, tracker, color):
            def build():
                height = max(0.004, tracker.get_value() * unit)
                return Rectangle(width=0.95, height=height, stroke_width=1.2, stroke_color=color, fill_color=color, fill_opacity=0.8).move_to([bar_x, low() + height / 2, 0])
            return always_redraw(build)

        bar_s = segment(lambda: bar_base, q_s, COLOR_G)
        bar_i = segment(lambda: bar_base + q_s.get_value() * unit, q_i, PASTEL_ORANGE)
        mid_s = bar_base + _example.Q_SOL_KWH_PER_A * unit / 2
        mid_i = bar_base + (_example.Q_SOL_KWH_PER_A + _example.Q_INT_KWH_PER_A / 2) * unit
        bar_tags = VGroup(math_label(SYM_QS_E, [bar_x - 0.95, mid_s - 0.08, 0], size=BODY_FONT_SIZE, color=COLOR_G),
                          math_label(r"Q_{\mathrm{i}}", [bar_x - 0.95, mid_i - 0.08, 0], size=BODY_FONT_SIZE, color=PASTEL_ORANGE))
        bar_values = [math_readout(lambda q=q: label_number(q.get_value()), [bar_x, y - 0.07, 0], size=LABEL_FONT_SIZE, color=semio_color("dark"), edge="center")
                      for q, y in ((q_s, mid_s), (q_i, mid_i))]
        top = bar_base + 2.5
        total = math_readout(lambda: rf"{label_number(q_s.get_value() + q_i.get_value())}\,\frac{{\mathrm{{kWh}}}}{{\mathrm{{a}}}}", [bar_x, top + 0.35, 0],
                             size=BODY_FONT_SIZE, color=PASTEL_WHITE, edge="center")
        brace = Brace(Line([bar_x + 0.475, bar_base, 0], [bar_x + 0.475, top, 0]), RIGHT, color=PASTEL_WHITE, buff=0.12)
        balance = math_label(r"Q_{\mathrm{g}}", brace.get_right() + RIGHT * 0.42 + DOWN * 0.08, size=BODY_FONT_SIZE + 4, color=PASTEL_WHITE)
        bar_floor = Line([bar_x - 0.7, bar_base, 0], [bar_x + 0.7, bar_base, 0], color=PASTEL_WHITE, stroke_width=2)
        worker, reader = occupants["pieces"]
        bodies = [np.array([m.get_center()[0], m.get_bottom()[1] + 0.62 * m.height, 0.0]) for m in (worker, reader)]

        def sunshine(rt):
            return [_pulses([*opaque_paths, *glass_paths], rt), ripples(warm, r_max=0.5, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4)),
                    *[ripples([p], r_max=0.3, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4), facing=f) for p, f in skin], *glowing(rt)]

        def all_gains(rt):
            return [*sunshine(rt), ripples(bodies, r_max=0.5, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4))]

        self.play(FadeOut(loss_label), run_time=0.4)
        for k, (paths, faces) in enumerate(((opaque_paths[:2], skin[:2]), (opaque_paths[2:], skin[2:]))):
            rays_now, sent = (outer[:2], bounced[:2]) if k == 0 else (outer[2:3], bounced[2:])
            self.play(*[Create(r, rate_func=linear) for r in rays_now], run_time=0.6)
            self.play(*[Create(r, rate_func=linear) for r in sent], *[ripples([p], r_max=0.34, color=PASTEL_ORANGE, cycles=1.0, facing=f) for p, f in faces],
                      run_time=0.8)
        self.add(bar_s, bar_values[0], total)
        self.play(Create(bar_floor), FadeIn(bar_tags[0]), q_s.animate.set_value(_example.Q_SOL_KWH_PER_A), *sunshine(1.6), run_time=1.6)
        self.add(bar_i, bar_values[1])
        self.play(FadeIn(bar_tags[1]), q_i.animate.set_value(_example.Q_INT_KWH_PER_A), *all_gains(1.4), run_time=1.4)
        self.play(GrowFromCenter(brace), FadeIn(balance), *all_gains(0.8), run_time=0.8)
        hold_for(self, self.NARRATION, "gain", during=all_gains)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 — Bestrahlung und Fläche
def _bands(x0, x1, y0, y1, t: float, **style):
    """🔲 Four filled bands of thickness ``t`` lining the rectangle ``x0..x1 × y0..y1`` — a wall or frame around a hole."""
    return VGroup(*[
        Rectangle(width=w, height=h, **style).move_to([cx, cy, 0])
        for w, h, cx, cy in (
            (x1 - x0, t, (x0 + x1) / 2, y1 - t / 2), (x1 - x0, t, (x0 + x1) / 2, y0 + t / 2),
            (t, y1 - y0 - 2 * t, x0 + t / 2, (y0 + y1) / 2), (t, y1 - y0 - 2 * t, x1 - t / 2, (y0 + y1) / 2),
        )
    ])


def _frame_detail(x0, x1, y0, y1, t: float):
    """🔩 Casement elevation detail on the frame bands of ``x0..x1 × y0..y1``: the glazing bead line on the rebate, a lever handle on the right stile and two short glare streaks in the upper left corner of the glass."""
    bead = Rectangle(width=x1 - x0 - 2 * t * 1.25, height=y1 - y0 - 2 * t * 1.25, stroke_width=1.2, stroke_color=PASTEL_WHITE,
                     stroke_opacity=0.6).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0])
    handle = RoundedRectangle(width=t * 0.38, height=t * 2.4, corner_radius=t * 0.15, stroke_width=1.2, stroke_color=PASTEL_WHITE,
                              fill_color=PASTEL_WHITE, fill_opacity=0.8).move_to([x1 - t / 2, (y0 + y1) / 2, 0])
    corner = np.array([x0 + t * 1.6, y1 - t * 1.6, 0.0])
    glare = VGroup(*[Line(corner + np.array([0.0, -k, 0.0]), corner + np.array([k, 0.0, 0.0]), color=PASTEL_WHITE, stroke_width=w, stroke_opacity=0.4)
                     for k, w in ((0.42, 3.0), (0.26, 1.6))])
    return VGroup(bead, handle, glare)


class Beat2_BestrahlungUndFlaeche(Scene):
    """🔢 Irradiance I_s, area A and frame reduction factor F_F — read off the drawn window as symbols, then one formula."""

    NARRATION = [
        ("aperture",
         "How much sun gets into the room we work out for one window. We start from the full opening in the wall.",
         "Wie viel Sonne in den Raum gelangt, rechnen wir an einem Fenster aus. Wir beginnen mit der gesamten Öffnung in der Wand."),
        ("g",
         r"In winter solar power hits every square metre of the south facade, here it is 400 W. This is the irradiance $I_{\mathrm{s}}$ in watts per square metre.",
         r"Auf jeden Quadratmeter der Südfassade treffen hier im Winter 400 W von der Sonne. Das ist die Strahlungsintensität $I_{\mathrm{s}}$ in Watt pro Quadratmeter."),
        ("a",
         "We also need the area $A$ that this radiation can hit. Width times height of the opening gives it in square metres.",
         "Dazu brauchen wir die Fläche $A$, auf die diese Strahlung trifft. Breite mal Höhe der Öffnung ergibt sie in Quadratmetern."),
        ("ff",
         r"The frame, however, blocks a part of it, only 70 % is glass. That is why the reduction factor for the frame $F_{\mathrm{F}}$ belongs in the equation too.",
         r"Einen Teil davon versperrt der Rahmen, nur 70 % sind Glas. Darum gehört auch der Abminderungsfaktor für den Rahmen $F_{\mathrm{F}}$ in die Gleichung."),
    ]
    TOPIC_ENDS = ("a",)

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Irradiance and window area", "Strahlungsintensität und Fensterfläche"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "aperture"))
        self.play(FadeIn(caption), run_time=0.3)

        s = 1.45
        wall_left, wall_right, wall_bottom, wall_top = -6.45, -1.95, -1.2, 2.78
        ow, oh = WIN_W * s, WIN_H * s
        oc = np.array([(wall_left + wall_right) / 2, wall_bottom + 0.72 * s + oh / 2, 0.0])
        ox0, ox1, oy0, oy1 = oc[0] - ow / 2, oc[0] + ow / 2, oc[1] - oh / 2, oc[1] + oh / 2
        wall = VGroup(*[
            section_material(Rectangle(width=x1 - x0, height=y1 - y0)).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0])
            for x0, x1, y0, y1 in ((wall_left, wall_right, oy1, wall_top), (wall_left, wall_right, wall_bottom, oy0), (wall_left, ox0, oy0, oy1), (ox1, wall_right, oy0, oy1))
        ]).set_fill(opacity=0.4).set_stroke(width=0)
        opening = Rectangle(width=ow, height=oh, color=COLOR_A, stroke_width=3).move_to(oc)
        w_dim = dim_arrow([ox0, oy1 + 0.18, 0], [ox1, oy1 + 0.18, 0], color=COLOR_A)
        h_dim = dim_arrow([ox0 - 0.22, oy0, 0], [ox0 - 0.22, oy1, 0], color=COLOR_A)
        w_lbl = math_label(rf"{label_number(WIN_W, 1)}\,\mathrm{{m}}", np.array([oc[0], oy1 + 0.36, 0.0]), size=LABEL_FONT_SIZE, color=COLOR_A)
        h_lbl = math_label(rf"{label_number(WIN_H, 1)}\,\mathrm{{m}}", np.array([ox0 - 0.36, oc[1] - 0.07, 0.0]), size=LABEL_FONT_SIZE, color=COLOR_A, edge="right")
        facade_lbl = Text(tr("south facade", "Südfassade"), font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([oc[0], wall_bottom + 0.32, 0.0])
        self.play(FadeIn(wall), FadeIn(facade_lbl), run_time=0.7)
        self.play(Create(opening), run_time=0.8)
        self.play(opening.animate(rate_func=there_and_back).set_fill(COLOR_A, opacity=0.35), run_time=1.2)
        hold_for(self, N, "aperture", used=2.7 + 0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "g"))
        sun_c = np.array([5.55, 2.05, 0.0])
        sun = _sun(sun_c)
        frame_t = FRAME_FACE * s
        gx0, gx1, gy0, gy1 = ox0 + frame_t, ox1 - frame_t, oy0 + frame_t, oy1 - frame_t
        frame_hits = [np.array(p) for p in ((ox1 - frame_t / 2, oc[1] + 0.05, 0), (oc[0] + 0.5, oy1 - frame_t / 2, 0), (oc[0] + 0.15, oy0 + frame_t / 2, 0))]
        glass_hits = [np.array([gx0 + (gx1 - gx0) * u, gy0 + (gy1 - gy0) * v, 0.0]) for u, v in ((0.62, 0.9), (0.8, 0.73), (0.62, 0.21), (0.84, 0.07))]
        aim, starts = _parallel_starts(sun_c, frame_hits + glass_hits, gap=0.8)
        rays = VGroup(*[_soft_ray(a, h, width=2.0) for a, h in zip(starts, frame_hits + glass_hits)])
        frame_rays, glass_rays = rays[:len(frame_hits)], rays[len(frame_hits):]
        all_paths = [[a, h] for a, h in zip(starts, frame_hits + glass_hits)]
        glass_paths = all_paths[len(frame_hits):]
        g_lbl = math_label(SYM_IS, sun_c + DOWN * 1.12, size=FORMULA_FONT_SIZE, color=COLOR_G)
        tile = Square(side_length=s, color=COLOR_G, stroke_width=2.6, fill_color=COLOR_G, fill_opacity=0.28).move_to(oc)
        tile_lbl = VGroup(math_label(rf"{label_number(G_WINTER)}\,\mathrm{{W}}", oc + UP * 0.08, size=BODY_FONT_SIZE + 2, color=PASTEL_WHITE),
                          math_label(tr(r"\text{on}\;1\,\mathrm{m^{2}}", r"\text{auf}\;1\,\mathrm{m^{2}}"), oc + DOWN * 0.3, size=LABEL_FONT_SIZE, color=PASTEL_WHITE))
        g_on = ValueTracker(0.0)
        read_x, rows_y = -0.35, (-0.12, -0.62, -1.15)
        g_read = math_readout(lambda: rf"{SYM_IS} = {label_number(g_on.get_value())}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}",
                              np.array([read_x, rows_y[0], 0.0]), size=BODY_FONT_SIZE, color=COLOR_G)

        def sunshine(rt):
            return [_pulses(all_paths, rt, every=1.8, lead=0.12)]

        self.play(FadeIn(sun, scale=0.7), run_time=0.7)
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in rays], lag_ratio=0.08), run_time=1.3)
        self.play(FadeIn(tile, scale=0.9), *sunshine(1.0), run_time=1.0)
        self.play(FadeIn(tile_lbl), *sunshine(1.2), run_time=1.2)
        self.play(*sunshine(1.4), run_time=1.4)
        self.add(g_read)
        self.play(FadeIn(g_lbl), g_on.animate.set_value(G_WINTER), *sunshine(1.6), run_time=1.6)
        hold_for(self, N, "g", during=sunshine)
        self.play(FadeOut(tile), FadeOut(tile_lbl), run_time=0.4)

        caption = swap_caption(self, caption, subtitle_text(N, "a"))
        area = Rectangle(width=ow, height=oh, stroke_width=0, fill_color=COLOR_A, fill_opacity=0.35).move_to(oc)
        a_lbl = math_label("A", oc + LEFT * 0.42 + DOWN * 0.13, size=FORMULA_FONT_SIZE + 4, color=COLOR_A)
        w_on, h_on = ValueTracker(0.0), ValueTracker(0.0)
        a_read = math_readout(
            lambda: rf"A = {label_number(w_on.get_value() * WIN_W, 1)}\,\mathrm{{m}}" + ("" if h_on.get_value() < 0.01 else
                    rf" \cdot {label_number(h_on.get_value() * WIN_H, 1)}\,\mathrm{{m}} = {label_number(w_on.get_value() * WIN_W * h_on.get_value() * WIN_H, 2)}\,\mathrm{{m^{{2}}}}"),
            np.array([read_x, rows_y[1], 0.0]), size=BODY_FONT_SIZE, color=COLOR_A)
        self.play(_fill_segment(area, DOWN), FadeIn(a_lbl), run_time=1.0)
        self.play(*sunshine(2.6), run_time=2.6)
        self.add(a_read)
        self.play(Create(w_dim), FadeIn(w_lbl), w_on.animate.set_value(1.0), run_time=0.9)
        self.play(Create(h_dim), FadeIn(h_lbl), h_on.animate.set_value(1.0), run_time=0.9)
        hold_for(self, N, "a", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "ff"))
        frame = _bands(ox0, ox1, oy0, oy1, frame_t, color=PASTEL_WHITE, stroke_width=1.5, fill_color=PASTEL_WHITE,
                       fill_opacity=0.45)
        glass = Rectangle(width=(WIN_W - 2 * FRAME_FACE) * s, height=(WIN_H - 2 * FRAME_FACE) * s,
                          color=COLOR_WIN, fill_color=COLOR_WIN, fill_opacity=0.15, stroke_width=2).move_to(oc)
        details = _frame_detail(ox0, ox1, oy0, oy1, frame_t)
        ff_lbl = math_label(SYM_FF, oc + LEFT * 0.3 + DOWN * 0.13, size=FORMULA_FONT_SIZE + 4, color=COLOR_FF)
        share = ValueTracker(1.0)
        ff_read = math_readout(
            lambda: rf"F_{{\mathrm{{F}}}} = \frac{{A_{{\mathrm{{Glas}}}}}}{{A}} = \frac{{{label_number(share.get_value() * WIN_A, 2)}\,\mathrm{{m^{{2}}}}}}{{{label_number(WIN_A, 2)}\,\mathrm{{m^{{2}}}}}} = {label_number(share.get_value(), 2)}",
            np.array([read_x, rows_y[2], 0.0]), size=BODY_FONT_SIZE, color=COLOR_FF)
        self.play(FadeOut(area), FadeIn(frame), frame_rays.animate.set_stroke(color=GREY_C, opacity=0.3), run_time=1.5)
        self.add(ff_read)
        a_side = math_label("A", np.array([ox0 - 0.62, oy0 + 0.12, 0.0]), size=FORMULA_FONT_SIZE, color=COLOR_A)
        self.play(stage.transition("heating.solar-gains.ff.glass-from-opening", source=opening, target=glass), FadeIn(a_side),
                  in_place(stage.transition("heating.solar-gains.ff.area-label-to-frame-factor", source=a_lbl, target=ff_lbl)),
                  share.animate.set_value(FF_GLASS), FadeIn(details), run_time=2.3)
        self.add(frame_rays, frame, glass, details, glass_rays)
        self.bring_to_front(ff_lbl)

        def through_glass(rt):
            return [_pulses(glass_paths, rt, every=1.8, lead=0.12), glass.animate.set_fill(COLOR_WIN, opacity=0.3)]

        panel = math_panel([
            ("phi", SYM_QS, PASTEL_WHITE), (None, "=", PASTEL_WHITE),
            ("g", SYM_IS, COLOR_G), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", COLOR_A), (None, r"\cdot", PASTEL_WHITE),
            ("ff", SYM_FF, COLOR_FF), (None, UNIT_TAIL, PASTEL_WHITE),
        ], edge_buff=OPENING_PANEL_BUFF)
        _fly_into(self, stage, "heating.solar-gains.ff.fly", panel, {"g": g_lbl, "a": a_side, "ff": ff_lbl})
        ring = highlight_param(panel[2], "ff", color=COLOR_FF)
        self.play(Create(ring), run_time=0.4)
        hold_for(self, N, "ff", during=through_glass)
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 — g-Wert
GLASS_INDEX = 1.5
PANE_M = 0.22
SHARE_COLORS = (COLOR_REFL, COLOR_GLASS_HEAT, PASTEL_ORANGE, COLOR_G)


def _refract(direction, index: float = GLASS_INDEX):
    """🔍 Snell refraction of a unit ``direction`` entering glass through a vertical face: the ray bends towards the face normal."""
    sin_t = float(direction[1]) / index
    return np.array([np.sqrt(1 - sin_t ** 2) * np.sign(direction[0]), sin_t, 0.0])


def _glass_path(start, direction, x_faces, index: float = GLASS_INDEX):
    """🛤️ Corner list of one ray through two panes whose vertical faces sit at ``x_faces`` (after the first, outer face): bent towards the normal inside each pane, straight across the gas gap."""
    bent = _refract(direction, index)
    point, path = np.array(start, dtype=float), [np.array(start, dtype=float)]
    for k, x in enumerate(x_faces):
        step = bent if k % 2 == 0 else direction
        point = point + step * ((x - point[0]) / step[0])
        path.append(point.copy())
    return path


def _share_width(share: float) -> float:
    """📏 Ray stroke width of a power share — wide for the full beam, thin for a fifth of it."""
    return 1.2 + 7.0 * share


def _fill_segment(segment, edge, **kwargs):
    """📏 Grow a bar segment from ``edge`` at its full width, so a share fills like a level and never scales from a point.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html
    """
    full, anchor = segment.copy(), segment.get_edge_center(edge)
    return UpdateFromAlphaFunc(segment, lambda m, a: m.become(full.copy().stretch_to_fit_height(max(1e-3, a) * full.height)).move_to(anchor, aligned_edge=edge), **kwargs)


class Beat3_GWert(Scene):
    """🌈 Energy split at the glazing: reflected, absorbed, transmitted — g_⊥ sits at the glazing and is what reaches the room."""

    NARRATION = [
        ("section",
         "The glass does not let everything through either. A section through the glazing shows why: outside is on the left, inside on the right.",
         "Auch das Glas lässt nicht alles hindurch. Im Schnitt durch die Verglasung sehen wir, warum: Links ist außen, rechts ist innen."),
        ("split",
         "Of the solar radiation about 20 % is reflected. About 30 % is taken up by the glass, and 50 % goes straight through.",
         "Von der Sonnenstrahlung werden rund 20 % reflektiert. Rund 30 % nimmt das Glas auf, und 50 % gehen direkt hindurch."),
        ("gval",
         r"The warm glass, however, passes a part of its heat inwards, another 10 %. With the 50 % from before it reaches $g_{\perp} \approx 0.6$.",
         r"Das warme Glas gibt aber einen Teil seiner Wärme nach innen ab, noch einmal 10 %. Mit den 50 % von eben erreicht es $g_{\perp} \approx 0{,}6$."),
        ("phi",
         r"This value is called the total solar energy transmittance $g_{\perp}$. It has no unit and enters our equation as one more factor.",
         r"Dieser Wert heißt Gesamtenergiedurchlassgrad $g_{\perp}$. Er hat keine Einheit und kommt als weiterer Faktor in unsere Gleichung."),
    ]
    TOPIC_ENDS = ("split", "gval")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Total solar energy transmittance g⊥", "Gesamtenergiedurchlassgrad g⊥"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar"), ("din-en-410", "g")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "section"))
        self.play(FadeIn(caption), run_time=0.3)

        cx, sill, lintel, wall_t = -1.0, -1.05, 2.45, 2.0
        win = emphasize_casement(window_glyph(cx, sill, lintel, depth=0.85 * (lintel - sill), color=COLOR_WIN, wall=wall_t, inward=1), color=COLOR_WIN)
        outer_x = win["outer"]
        pane_x = [outer_x + wall_t * 0.30, outer_x + wall_t * 0.55]
        faces = [pane_x[0] - PANE_M / 2, pane_x[0] + PANE_M / 2, pane_x[1] - PANE_M / 2, pane_x[1] + PANE_M / 2]
        panes = VGroup(*[Rectangle(width=PANE_M, height=lintel - sill - 0.3, stroke_color=COLOR_WIN, stroke_width=2.4, fill_color=COLOR_WIN,
                                   fill_opacity=0.18).move_to([x, (sill + lintel) / 2, 0]) for x in pane_x]).set_z_index(3)
        win["group"].set_z_index(2)
        side_out = Text(tr("outside", "außen"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to([-3.1, 2.5, 0])
        side_in = Text(tr("inside", "innen"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to([1.2, 2.5, 0])
        pane_tag = VGroup(Text(tr("double glazing", "Zweifach-Verglasung"), font_size=LABEL_FONT_SIZE, color=COLOR_WIN),
                          Text(tr("2 panes, gas fill", "2 Scheiben, Gasfüllung"), font_size=LABEL_FONT_SIZE - 2, color=GREY_B)
                          ).arrange(DOWN, buff=0.06).move_to([2.2, 1.7, 0])
        self.play(Create(win["group"]), FadeIn(panes), FadeIn(side_out), FadeIn(side_in), FadeIn(pane_tag), run_time=1.4)
        hold_for(self, N, "section", used=1.4 + 0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "split"))
        sun_pos = np.array([-5.6, 2.0, 0.0])
        sun = _sun(sun_pos)
        hit_y = 1.0
        hit_out = np.array([faces[0], hit_y, 0.0])
        d_in = (hit_out - sun_pos) / np.linalg.norm(hit_out - sun_pos)
        d_ref = np.array([-d_in[0], d_in[1], 0.0])
        start = sun_pos + d_in * 0.85
        path = _glass_path(hit_out, d_in, faces[1:])
        exit_end = path[-1] + d_in * 1.15
        refl_end = hit_out + d_ref * 2.4
        incoming = radiation_ray(start, hit_out, color=COLOR_G, stroke_width=_share_width(1.0))
        reflected = radiation_ray(hit_out, refl_end, color=COLOR_REFL, stroke_width=_share_width(SHARE_R)).set_stroke(opacity=0.8)
        inside = VMobject(color=COLOR_G, stroke_width=_share_width(SHARE_T)).set_points_as_corners(path).set_stroke(opacity=0.9)
        transmitted = radiation_ray(path[-1], exit_end, color=COLOR_G, stroke_width=_share_width(SHARE_T))
        ray_path = [[start, hit_out, *path[1:], exit_end]]
        refl_path = [[start, hit_out, refl_end]]

        in_lbl = Text(tr("sun 100 %", "Sonne 100 %"), font_size=LABEL_FONT_SIZE, color=COLOR_G).move_to([-3.2, 1.98, 0.0])
        refl_lbl = Text(tr("reflected 20 %", "reflektiert 20 %"), font_size=LABEL_FONT_SIZE, color=COLOR_REFL).next_to(refl_end, LEFT, buff=0.12)
        trans_lbl = Text(tr("transmitted 50 %", "durchgelassen 50 %"), font_size=LABEL_FONT_SIZE, color=COLOR_G).next_to(exit_end, RIGHT, buff=0.12)
        abs_lbl = Text(tr("in the glass 30 %", "im Glas 30 %"), font_size=LABEL_FONT_SIZE, color=COLOR_GLASS_HEAT).move_to([cx + 0.05, lintel + 0.55, 0])

        bar_x, bar_base, unit = 4.55, -1.3, 3.8
        spans = [(0.0, SHARE_T), (SHARE_T, SHARE_T + SHARE_IN), (SHARE_T + SHARE_IN, SHARE_T + SHARE_IN + SHARE_OUT), (SHARE_T + SHARE_IN + SHARE_OUT, 1.0)]
        cols = (COLOR_G, PASTEL_ORANGE, COLOR_GLASS_HEAT, COLOR_REFL)
        segs = [Rectangle(width=0.7, height=(b - a) * unit, stroke_width=1.2, stroke_color=c, fill_color=c, fill_opacity=0.8).move_to([bar_x, bar_base + (a + b) / 2 * unit, 0])
                for (a, b), c in zip(spans, cols)]
        seg_txt = [Text(t, font_size=LABEL_FONT_SIZE, color=c).next_to(s, RIGHT, buff=0.12) for t, s, c in zip(
            ("50 %", "10 %", "20 %", "20 %"), segs, cols)]
        bar_head = Text("100 %", font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([bar_x, bar_base + unit + 0.25, 0])

        def sunshine(rt, reached=ray_path):
            n = max(1, int(rt / 1.6))
            return [pulse_flashes(reached, COLOR_G, repeats=n, width=4.0), pulse_flashes(refl_path, COLOR_REFL, repeats=n, width=2.6)]

        self.play(FadeIn(sun, scale=0.7), run_time=0.5)
        self.play(Create(incoming, rate_func=linear), FadeIn(in_lbl), FadeIn(bar_head), run_time=1.0)
        absorbed = VGroup(segs[1], segs[2])
        half_tag = Text("30 %", font_size=LABEL_FONT_SIZE, color=COLOR_GLASS_HEAT).next_to(absorbed, RIGHT, buff=0.12)
        segs[1].set_fill(COLOR_GLASS_HEAT).set_stroke(COLOR_GLASS_HEAT)
        self.play(Create(reflected, rate_func=linear), FadeIn(refl_lbl), _fill_segment(segs[3], UP), FadeIn(seg_txt[3]), run_time=1.2)
        taken = Rectangle(width=0.7, height=absorbed.height, stroke_width=1.2, stroke_color=COLOR_GLASS_HEAT, fill_color=COLOR_GLASS_HEAT, fill_opacity=0.8).move_to(absorbed)
        self.play(*sunshine(1.4, [[start, hit_out]]), run_time=1.4)
        self.play(Create(inside, rate_func=linear), panes.animate.set_fill(COLOR_GLASS_HEAT, opacity=0.6), FadeIn(abs_lbl),
                  _fill_segment(taken, UP), FadeIn(half_tag), run_time=1.4)
        self.remove(taken)
        self.add(segs[1], segs[2])
        self.play(*sunshine(0.9, [[start, hit_out, *path[1:]]]), run_time=0.9)
        self.play(Create(transmitted, rate_func=linear), FadeIn(trans_lbl), _fill_segment(segs[0], UP), FadeIn(seg_txt[0]), run_time=1.2)
        hold_for(self, N, "split", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "gval"))
        heat_y = -0.3
        out_x, in_x = outer_x - 0.95, outer_x + wall_t + 0.35
        heat_in = [smooth_path([[faces[3] + 0.05, heat_y + dy, 0], [(faces[3] + in_x) / 2, heat_y + dy + 0.05, 0], [in_x, heat_y + dy, 0]]) for dy in (0.0,)]
        heat_out = [smooth_path([[faces[0] - 0.05, heat_y + dy, 0], [(faces[0] + out_x) / 2, heat_y + dy + 0.05, 0], [out_x, heat_y + dy, 0]]) for dy in (0.18, -0.18)]
        glow_in, glow_out = np.array([faces[3], heat_y, 0.0]), np.array([faces[0], heat_y, 0.0])

        def glass_heat(rt):
            cycles = max(1.0, rt / 1.4)
            return [*sunshine(rt), flow_animation([(heat_in, COLOR_GLASS_HEAT, PASTEL_ORANGE)], waves=5, radius=0.06, cycles=cycles * 0.8),
                    flow_animation([(heat_out, COLOR_GLASS_HEAT, COLOR_GLASS_HEAT)], waves=5, radius=0.06, cycles=cycles * 0.8),
                    ripples([glow_in], r_max=0.5, color=PASTEL_ORANGE, cycles=cycles, facing=0.0), ripples([glow_out], r_max=0.5, color=COLOR_GLASS_HEAT, cycles=cycles, facing=PI)]

        in_heat = Text(tr("heat inward 10 %", "Wärme nach innen 10 %"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).next_to([in_x, heat_y, 0], RIGHT, buff=0.12)
        out_heat = VGroup(Text(tr("heat outward", "Wärme nach außen"), font_size=LABEL_FONT_SIZE, color=COLOR_GLASS_HEAT), Text("20 %", font_size=LABEL_FONT_SIZE, color=COLOR_GLASS_HEAT)
                          ).arrange(DOWN, buff=0.08, aligned_edge=RIGHT).next_to([out_x, heat_y, 0], LEFT, buff=0.12)
        g_lbl = math_label(rf"{SYM_G} = {label_number(SHARE_T, 2)} + {label_number(SHARE_IN, 2)} = {label_number(G_VALUE, 2)}", np.array([0.42, -1.15, 0.0]),
                           size=BODY_FONT_SIZE, color=COLOR_GVAL, edge="left")
        g_brace = Brace(VGroup(segs[0], segs[1]), LEFT, color=COLOR_GVAL, buff=0.1)
        self.play(FadeOut(half_tag), *sunshine(0.3), run_time=0.3)
        self.play(FadeIn(seg_txt[1]), FadeIn(seg_txt[2]), FadeIn(in_heat), FadeIn(out_heat), segs[1].animate.set_fill(PASTEL_ORANGE).set_stroke(PASTEL_ORANGE),
                  panes.animate.set_fill(COLOR_GLASS_HEAT, opacity=0.4), *glass_heat(1.8), run_time=1.8)
        self.play(*glass_heat(3.8), run_time=3.8)
        self.play(GrowFromCenter(g_brace), FadeIn(g_lbl, shift=RIGHT * 0.1), segs[2].animate.set_fill(opacity=0.35), segs[3].animate.set_fill(opacity=0.35), *glass_heat(1.4), run_time=1.4)
        hold_for(self, N, "gval", during=glass_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "phi"))
        g_sym = math_label(SYM_G, size=BODY_FONT_SIZE, color=COLOR_GVAL)
        g_sym.shift(g_lbl.family_members_with_points()[0].get_center() - g_sym.family_members_with_points()[0].get_center())
        panel = math_panel([
            ("phi", SYM_QS, PASTEL_WHITE), (None, "=", PASTEL_WHITE),
            ("g_irr", SYM_IS, COLOR_G), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", COLOR_A), (None, r"\cdot", PASTEL_WHITE),
            ("g", SYM_G, COLOR_GVAL), (None, r"\cdot", PASTEL_WHITE),
            ("ff", SYM_FF, COLOR_FF), (None, UNIT_TAIL, PASTEL_WHITE),
        ], edge_buff=1.75, size=PANEL_SIZE)
        _fly_into(self, stage, "heating.solar-gains.g.fly", panel, {"g": g_sym})
        ring = highlight_param(panel[2], "g", color=COLOR_GVAL)
        self.play(Create(ring), run_time=0.4)
        hold_for(self, N, "phi", during=glass_heat)
        self.play(FadeOut(ring), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 — Saisonale Sonnenwinkel
class Beat4_SaisonaleWinkel(Scene):
    """🗓️ Parallel sun rays at 60° and 20°: the overhang blocks summer, winter light lands on floor and lower back wall."""

    NARRATION = [
        ("path",
         "How the rays meet this window changes over the year. In summer the sun path is high, in winter it stays low.",
         "Wie die Strahlen auf dieses Fenster treffen, ändert sich im Lauf des Jahres. Im Sommer steht die Sonnenbahn hoch, im Winter bleibt sie flach."),
        ("summer",
         "The sun is so far away that its rays arrive parallel. At 60 degrees in summer the roof overhang holds nearly all of them back.",
         "Die Sonne ist so weit weg, dass ihre Strahlen parallel einfallen. Bei 60 Grad im Sommer hält der Dachüberstand fast alle davon ab."),
        ("winter",
         "In winter, at 20 degrees, the rays fall flat onto the floor and at most the lower back wall. The upper back corner gets no direct sun.",
         "Im Winter, bei 20 Grad, fallen die Strahlen flach auf den Boden und höchstens unten auf die Rückwand. Oben hinten kommt keine Sonne an."),
        ("slant",
         r"They always meet the glass at a slant, so a little less gets through than straight on. This is the factor $F_{\mathrm{W}}$, here it is 0.9.",
         r"Auf das Glas treffen sie dabei immer schräg, deshalb kommt etwas weniger hindurch als bei geradem Einfall. Das ist der Faktor $F_{\mathrm{W}}$, hier 0,9."),
    ]
    TOPIC_ENDS = ("summer", "winter")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Seasonal sun angles", "Saisonale Sonnenwinkel"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)

        caption = caption_bar(subtitle_text(N, "path"))
        self.play(FadeIn(caption), run_time=0.3)

        geo = _room_geo(0.9, -1.95, 1.3)
        tip = geo["x_w"] + ROOF_OVERHANG * geo["s"]
        room = _section_room(geo, roof_tip=tip)
        boxes = [room["roof_box"]]
        edges = [(tip, geo["y_c"])]
        heights = np.linspace(geo["y_f"] + 0.15, geo["y_c"] + geo["slab"] - 0.03, 12)
        hub = np.array([geo["x_w"], geo["y_f"], 0.0])
        radius = 4.4
        elev = ValueTracker(ELEV_SUMMER)

        def sun_at():
            return hub + radius * _sun_dir(elev.get_value())

        metre = geo["s"]
        lamp = staffage("shared-lamp-off-winter", unit=metre, anchor=np.array([geo["x_b"] + 3.5 * metre, geo["y_c"], 0.0]))
        lamp.shift(UP * (geo["y_c"] - lamp.get_top()[1]))
        radiator = furnish("shared-radiator-winter", metre, geo["y_f"], right=geo["x_w"] - geo["wall"] - 0.02)
        ground = _ground(geo["x_w"], 6.8, geo["y_f"])
        interior = VGroup(lamp, radiator)

        arc = DashedVMobject(Arc(
            radius=radius, start_angle=np.radians(ELEV_WINTER), angle=np.radians(ELEV_SUMMER - ELEV_WINTER),
            arc_center=hub, color=PASTEL_YELLOW, stroke_width=2,
        ), num_dashes=24)
        ends = VGroup(*[Dot(hub + radius * _sun_dir(e), radius=0.05, color=PASTEL_YELLOW) for e in (ELEV_SUMMER, ELEV_WINTER)])
        arc_label = Text(tr("Sun path", "Sonnenbahn"), font_size=LABEL_FONT_SIZE - 1, color=PASTEL_YELLOW).move_to([6.0, 1.12, 0.0])
        season_summer = Text(tr("Summer 60°", "Sommer 60°"), font_size=LABEL_FONT_SIZE, color=PASTEL_YELLOW).move_to([3.1, 2.78, 0.0])
        season_winter = Text(tr("Winter 20°", "Winter 20°"), font_size=LABEL_FONT_SIZE, color=PASTEL_ORANGE).move_to([5.75, -1.42, 0.0])
        sun = _sun(sun_at())
        sun.add_updater(lambda m: m.move_to(sun_at()))
        elev_read = math_readout(lambda: tr(rf"\text{{Sun elevation}}\;{label_number(elev.get_value())}°", rf"\text{{Sonnenhöhe}}\;{label_number(elev.get_value())}°"),
                                 [4.35, 2.2, 0], size=BODY_FONT_SIZE, color=COLOR_G)
        angle_arc = always_redraw(lambda: Arc(radius=1.5, start_angle=0, angle=np.radians(elev.get_value()), arc_center=hub,
                                              color=PASTEL_YELLOW, stroke_width=3))
        beam_line = always_redraw(lambda: DashedLine(hub, sun_at(), color=PASTEL_YELLOW, stroke_width=1.4, stroke_opacity=0.5, dash_length=0.12))

        def lit_height():
            return _lit_top(elev.get_value(), geo, edges)

        lit_glass = always_redraw(lambda: Line([geo["x_w"] + 0.04, geo["y_s"], 0], [geo["x_w"] + 0.04, max(geo["y_s"], lit_height()), 0],
                                                color=PASTEL_YELLOW, stroke_width=7, stroke_opacity=0.95).set_z_index(6))
        lit_read = math_readout(
            lambda: tr(rf"\text{{glass lit}}\;{label_number(100 * (min(lit_height(), geo['y_t']) - geo['y_s']) / (geo['y_t'] - geo['y_s']))}\,\%",
                       rf"\text{{Glas besonnt}}\;{label_number(100 * (min(lit_height(), geo['y_t']) - geo['y_s']) / (geo['y_t'] - geo['y_s']))}\,\%"),
            [4.35, 1.75, 0], size=LABEL_FONT_SIZE, color=COLOR_G)
        over_dim = dim_arrow([geo["x_w"], geo["y_c"] + geo["slab"] + 0.25, 0], [tip, geo["y_c"] + geo["slab"] + 0.25, 0], color=PASTEL_WHITE)
        over_lbl = math_label(rf"{label_number(ROOF_OVERHANG, 2)}\,\mathrm{{m}}", [(geo["x_w"] + tip) / 2, geo["y_c"] + geo["slab"] + 0.55, 0], size=LABEL_FONT_SIZE, color=PASTEL_WHITE)
        tag_summer = Text(tr("Summer: overhang blocks steep rays", "Sommer: Überhang hält steile Strahlen ab"), font_size=BODY_FONT_SIZE, color=COLOR_G)
        tag_summer.move_to([-6.05 + tag_summer.width / 2, 2.38, 0])
        tag_winter = Text(tr("Winter: low rays reach the lower back wall", "Winter: flache Strahlen bis zur unteren Rückwand"), font_size=BODY_FONT_SIZE, color=PASTEL_ORANGE)
        tag_winter.move_to([-6.05 + tag_winter.width / 2, 2.38, 0])
        dark_note = Text(tr("upper back: no direct sun", "oben hinten: keine direkte Sonne"), font_size=LABEL_FONT_SIZE, color=GREY_B)
        dark_note.move_to([geo["x_b"] + 0.18 + dark_note.width / 2, geo["y_c"] - 0.3, 0])

        self.play(FadeIn(room["group"]), FadeIn(ground), FadeIn(interior), run_time=1.0)
        self.play(Create(arc), FadeIn(arc_label), FadeIn(ends), FadeIn(over_dim), FadeIn(over_lbl), run_time=1.0)
        self.add(sun, angle_arc, beam_line)
        self.play(FadeIn(sun, scale=0.6), FadeIn(elev_read), FadeIn(season_summer), run_time=0.9)
        self.play(Indicate(season_summer, color=PASTEL_YELLOW), run_time=1.4)
        self.wait(0.8)
        self.play(elev.animate.set_value(ELEV_WINTER), FadeIn(season_winter), run_time=1.8, rate_func=smooth)
        hold_for(self, N, "path", used=0.3 + 1.0 + 1.0 + 0.9 + 1.4 + 0.8 + 1.8)

        caption = swap_caption(self, caption, subtitle_text(N, "summer"))
        self.play(elev.animate.set_value(ELEV_SUMMER), run_time=1.3, rate_func=smooth)
        self.play(FadeOut(over_dim), FadeOut(over_lbl), FadeOut(season_winter), FadeOut(season_summer), run_time=0.4)
        rays_now = _sun_rays(ELEV_SUMMER, geo, boxes, heights, sun_at())
        summer_paths = _ray_paths(ELEV_SUMMER, geo, boxes, heights, sun_at())
        patch_now = _patch_mob(_sun_patch(ELEV_SUMMER, geo, edges))
        self.add(lit_glass)
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in rays_now], lag_ratio=0.1), FadeIn(patch_now), FadeIn(tag_summer), FadeIn(lit_read),
                  run_time=1.6)
        hold_for(self, N, "summer", during=lambda rt: [_pulses(summer_paths, rt, every=1.8)])

        caption = swap_caption(self, caption, subtitle_text(N, "winter"))
        rays = always_redraw(lambda: _sun_rays(elev.get_value(), geo, boxes, heights, sun_at()))
        patch = always_redraw(lambda: _patch_mob(_sun_patch(elev.get_value(), geo, edges)))
        self.play(FadeOut(rays_now), FadeOut(patch_now), run_time=0.6)
        self.add(patch, rays)
        self.play(
            elev.animate.set_value(ELEV_WINTER),
            in_place(stage.transition("heating.solar-gains.season.tag-summer-to-winter", source=tag_summer, target=tag_winter)),
            run_time=3.0, rate_func=smooth,
        )
        _freeze(rays, patch, sun, elev_read, angle_arc, beam_line, lit_glass, lit_read)
        winter_paths = _ray_paths(ELEV_WINTER, geo, boxes, heights, sun_at())
        spots = _patch_spots(_sun_patch(ELEV_WINTER, geo, edges), geo)

        def winter_sun(rt):
            cycles = max(1.0, rt / 1.4)
            return [_pulses(winter_paths, rt, every=1.8),
                    *[ripples([c], r_max=0.6, color=PASTEL_ORANGE, cycles=cycles, facing=f) for c, f in spots]]

        self.play(*winter_sun(2.4), run_time=2.4)
        self.play(FadeIn(dark_note), *winter_sun(0.6), run_time=0.6)
        hold_for(self, N, "winter", during=winter_sun)

        caption = swap_caption(self, caption, subtitle_text(N, "slant"))
        meet = np.array([geo["x_w"] + 0.04, geo["y_s"] + 0.42 * (geo["y_t"] - geo["y_s"]), 0.0])
        straight = DashedLine(meet, meet + RIGHT * 1.9, color=COLOR_FW, stroke_width=2.4, dash_length=0.1).set_z_index(7)
        slanted = Line(meet, meet + 1.9 * _sun_dir(ELEV_WINTER), color=COLOR_G, stroke_width=4).set_z_index(7)
        slant = Arc(radius=1.25, start_angle=0, angle=np.radians(ELEV_WINTER), arc_center=meet, color=COLOR_FW, stroke_width=5).set_z_index(7)
        fw_read = VGroup(math_label(rf"{SYM_FW} = {label_number(FW_INCIDENCE, 1)}", size=BODY_FONT_SIZE + 2, color=COLOR_FW),
                         Text(tr("slanting incidence", "schräger Einfall"), font_size=LABEL_FONT_SIZE, color=COLOR_FW)).arrange(DOWN, buff=0.16, aligned_edge=LEFT).move_to([4.4, 1.5, 0.0], aligned_edge=LEFT)
        self.play(FadeOut(lit_read), FadeOut(arc_label), Create(straight), Create(slanted), *winter_sun(1.0), run_time=1.0)
        self.play(Create(slant), *winter_sun(0.8), run_time=0.8)
        self.play(*winter_sun(4.2), run_time=4.2)
        self.play(FadeIn(fw_read, shift=UP * 0.1), Indicate(slant, color=COLOR_FW, scale_factor=1.15), *winter_sun(1.0), run_time=1.0)
        hold_for(self, N, "slant", during=winter_sun)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 — Verschattung
COLOR_BLIND = PASTEL_TEAL
FC_BLIND = _example.F_C_BLIND
BLIND_BACK = 1.6


def _first_slat_hit(slats, through, direction):
    """🔍 Where the ray along ``direction`` through ``through`` first reaches a lamella, with the lamella's index, or None."""
    best = None
    for index, (outer, inner) in enumerate(slats):
        axis = inner - outer
        matrix = np.array([[direction[0], -axis[0]], [direction[1], -axis[1]]])
        if abs(np.linalg.det(matrix)) < 1e-9:
            continue
        along, position = np.linalg.solve(matrix, (outer - through)[:2])
        if 0.0 <= position <= 1.0 and (best is None or along < best[0]):
            best = (float(along), index, outer + axis * position)
    return None if best is None else (best[2], best[1])


def _down(elev: float):
    """⬊ Unit direction of a sun ray travelling into the room (sun outside on the left) at ``elev`` degrees."""
    a = np.radians(elev)
    return np.array([np.cos(a), -np.sin(a), 0.0])


class Beat5_Verschattung(Scene):
    """⛱️ Vertical section: unshaded beam, a Raffstore that reflects it (F_C), the residue, then the canopy (F_S) — both on a 0…1 scale."""

    NARRATION = [
        ("intro",
         "We can also use such sun protection on purpose. For this we cut vertically through window and facade.",
         "Einen solchen Sonnenschutz können wir auch gezielt einsetzen. Dafür schneiden wir senkrecht durch Fenster und Fassade."),
        ("unshaded",
         r"Without protection the full radiation hits the glass and enters the room. The sun-protection factor is then $F_{\mathrm{C}} = 1$.",
         r"Ohne Schutz trifft die volle Strahlung auf das Glas und kommt in den Raum. Der Sonnenschutzfaktor beträgt dann $F_{\mathrm{C}} = 1$."),
        ("raffstore",
         "Now an external Raffstore, a venetian blind, drops in front of the window. Its slats catch the radiation and send it back outside.",
         "Nun senkt sich außen ein Raffstore vor das Fenster. Seine Lamellen fangen die Strahlung ab und werfen sie nach draußen zurück."),
        ("reduced",
         r"Only a small residue still gets through. The sun-protection factor $F_{\mathrm{C}}$ falls to about 0.15.",
         r"Nur ein kleiner Rest kommt noch hindurch. Der Sonnenschutzfaktor $F_{\mathrm{C}}$ sinkt dadurch auf etwa 0,15."),
        ("winter",
         r"In winter the blind stays up. The roof overhang shades the low sun only a little, the shading factor $F_{\mathrm{S}}$ is about 0.8.",
         r"Im Winter bleibt der Raffstore oben. Der Dachüberstand verschattet die flache Sonne nur wenig, der Verschattungsfaktor $F_{\mathrm{S}}$ beträgt rund 0,8."),
        ("fsh",
         r"With $F_{\mathrm{S}}$ and $F_{\mathrm{C}}$ we now know every factor of the solar equation.",
         r"Mit $F_{\mathrm{S}}$ und $F_{\mathrm{C}}$ kennen wir nun alle Faktoren der solaren Gleichung."),
    ]
    TOPIC_ENDS = ("unshaded", "reduced", "winter")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Sun protection and shading", "Sonnenschutz und Verschattung"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar")))
        self.play(FadeIn(subtitle), FadeIn(din), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "intro"))
        self.play(FadeIn(caption), run_time=0.3)

        facade_t, t = 0.36, 0.30
        glass_out, glass_in = -3.65, -3.65 + facade_t
        wall_cx = (glass_out + glass_in) / 2
        slab_left, room_end_x = glass_out, 0.6
        floor_y, ceiling_y = -1.40, 2.10
        wall_bottom, wall_top = -0.85, 1.55
        sill = section_material(Rectangle(width=facade_t, height=wall_bottom - floor_y)).move_to(
            [wall_cx, (floor_y + wall_bottom) / 2, 0])
        lintel = section_material(Rectangle(width=facade_t, height=ceiling_y - wall_top)).move_to(
            [wall_cx, (wall_top + ceiling_y) / 2, 0])
        masonry = VGroup(lintel, sill).set_z_index(3)
        shade_win = emphasize_casement(window_glyph(
            wall_cx, wall_bottom, wall_top, depth=0.85 * (wall_top - wall_bottom),
            color=COLOR_WIN, wall=facade_t, inward=1))
        glazing = shade_win["group"]
        glazing.set_z_index(3)
        room = VGroup(
            section_material(Rectangle(width=room_end_x + t - slab_left, height=t)).move_to(
                [(slab_left + room_end_x + t) / 2, ceiling_y + t / 2, 0]),
            section_material(Rectangle(width=room_end_x + t - slab_left, height=t)).move_to(
                [(slab_left + room_end_x + t) / 2, floor_y - t / 2, 0]),
            section_material(Rectangle(width=t, height=ceiling_y - floor_y)).move_to(
                [room_end_x + t / 2, (ceiling_y + floor_y) / 2, 0]),
        )
        lbl_out = Text(tr("outside", "außen"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to([-6.2, -1.1, 0])
        lbl_in = Text(tr("inside", "innen"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to([-2.2, 1.6, 0])
        material = section_assembly(masonry, room)
        layers = VGroup(_manim_module.section_layers([lintel, sill], _manim_module.WALL_LAYERS, "right"),
                        _manim_module.section_layers([room[0]], _manim_module.ROOF_LAYERS, "bottom"),
                        _manim_module.section_layers([room[1]], _manim_module.FLOOR_LAYERS, "top"),
                        _manim_module.section_layers([room[2]], _manim_module.WALL_LAYERS, "left")).set_z_index(5)
        metre = room_metre(ceiling_y - floor_y)
        shelf = furnish("ventilation-furnishing-bookshelf", metre, floor_y, right=room_end_x - 0.03)
        lamp = staffage("shared-lamp-off-winter", unit=metre, anchor=np.array([-1.0, ceiling_y, 0.0]))
        lamp.shift(UP * (ceiling_y - lamp.get_top()[1]))
        ground = _ground(-6.8, glass_out, floor_y)
        furniture = VGroup(shelf, lamp)
        self.play(FadeIn(material), FadeIn(layers), FadeIn(glazing), FadeIn(furniture), FadeIn(ground), run_time=1.6)
        self.play(FadeIn(lbl_out), FadeIn(lbl_in), run_time=0.6)
        hold_for(self, N, "intro", used=2.2 + 0.3)

        d = _down(ELEV_SUMMER)
        d_w = _down(ELEV_WINTER)
        sun_c = np.array([-5.2, 2.55, 0.0])
        sun = _sun(sun_c)
        glass_ys = [wall_top - 0.2 - i * 0.42 for i in range(5)]

        def ray(end, direction=d, back=BLIND_BACK, **kw):
            return _soft_ray(end - direction * back, end, **kw).set_z_index(1)

        shelf_x = float(shelf.get_left()[0])

        def through(start, direction=d):
            sill_y = start[1] + (glass_in - start[0]) * direction[1] / direction[0]
            if start[0] < glass_in and sill_y < wall_bottom:
                return start + direction * ((wall_bottom - start[1]) / direction[1])
            t_hit = min(t for t in ((floor_y - start[1]) / direction[1], (shelf_x - start[0]) / direction[0]) if t > 0.05)
            return start + direction * t_hit

        def warm_spots(ends):
            return [(e + UP * 0.03, None) if e[1] <= floor_y + 1e-6 else (e + LEFT * 0.03, PI) for e in ends]

        def inside(ys, direction=d, **kw):
            return VGroup(*[_soft_ray([glass_out, y, 0], through(np.array([glass_out, y, 0.0]), direction), fade=False, **kw).set_z_index(1) for y in ys])

        direct = VGroup(*[ray(np.array([glass_out, y, 0.0]), width=2.4, opacity=0.8) for y in glass_ys])
        interior = inside(glass_ys, width=2.4, opacity=0.6)
        direct_paths = [[r.get_start(), r.get_end(), s.get_end()] for r, s in zip(direct, interior)]
        direct_spots = warm_spots([s.get_end() for s in interior[:4:2]])

        gauge_x, gauge_w, gauge_h = 1.95, 4.3, 0.42
        shares = {"fc": ValueTracker(1.0), "fs": ValueTracker(1.0)}

        def gauge(key, symbol, y, name, color):
            track = Rectangle(width=gauge_w, height=gauge_h, color=PASTEL_WHITE, stroke_width=2).move_to([gauge_x + gauge_w / 2, y, 0])
            fill = always_redraw(lambda: Rectangle(width=max(0.004, shares[key].get_value() * gauge_w), height=gauge_h, stroke_width=0, fill_color=color, fill_opacity=0.8)
                                 .move_to([gauge_x + shares[key].get_value() * gauge_w / 2, y, 0]))
            head = Text(name, font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([gauge_x, y + 0.52, 0], aligned_edge=LEFT)
            ends = VGroup(*[Text(s, font_size=14, color=COLOR_FRAME).move_to([x, y - 0.38, 0], aligned_edge=side) for s, x, side in (
                (tr("0: no sun passes", "0: keine Sonne"), gauge_x, LEFT), (tr("1: full sun", "1: volle Sonne"), gauge_x + gauge_w, RIGHT))])
            value = math_readout(lambda: rf"{symbol} = {label_number(shares[key].get_value(), 2)}", [gauge_x + gauge_w, y + 0.44, 0], size=BODY_FONT_SIZE + 2, color=color, edge="right")
            return {"still": VGroup(track, head, ends), "fill": fill, "value": value}

        fc_gauge = gauge("fc", SYM_FC, 1.15, tr("sun protection", "Sonnenschutz"), COLOR_FC)
        fs_gauge = gauge("fs", SYM_FS, -0.55, tr("shading", "Verschattung"), COLOR_FSH)

        def sunlit(paths, spots):
            def during(rt):
                cycles = max(1.0, rt / 1.4)
                return [_pulses(paths, rt, every=1.8),
                        *[ripples([c], r_max=0.5, color=PASTEL_ORANGE, cycles=cycles, facing=f) for c, f in spots]]
            return during

        caption = swap_caption(self, caption, subtitle_text(N, "unshaded"))
        self.play(FadeIn(sun, scale=0.7), run_time=0.6)
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in direct], lag_ratio=0.08), run_time=1.4)
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in interior], lag_ratio=0.1), run_time=1.2)
        shares["fc"].set_value(0.0)
        self.play(FadeIn(fc_gauge["still"]), *sunlit(direct_paths, direct_spots)(0.7), run_time=0.7)
        self.add(fc_gauge["fill"], fc_gauge["value"])
        self.play(shares["fc"].animate.set_value(1.0), *sunlit(direct_paths, direct_spots)(1.2), run_time=1.2)
        hold_for(self, N, "unshaded", during=sunlit(direct_paths, direct_spots))

        caption = swap_caption(self, caption, subtitle_text(N, "raffstore"))
        raff = raffstore_glyph(glass_out - 0.22, wall_top + 0.04, wall_bottom - 0.02, metre=metre)
        blind, slats = raff["group"], raff["slats"]
        strikes = []
        for y in glass_ys:
            glass_point = np.array([glass_out, y, 0.0])
            strike = _first_slat_hit(slats, glass_point, d)
            if strike is not None:
                strikes.append((glass_point, *strike))
        lbl_blind = Text(tr("Venetian blind", "Raffstore"), font_size=LABEL_FONT_SIZE, color=COLOR_BLIND)
        lbl_blind.next_to(blind, DOWN, buff=0.18).align_to(blind, RIGHT)

        def face_normal(index):
            outer, inner = slats[index]
            axis = (inner - outer) / np.linalg.norm(inner - outer)
            normal = np.array([-axis[1], axis[0], 0.0])
            return normal if float(np.dot(normal, -d)) > 0 else -normal

        def toward(glass_point, point):
            return BLIND_BACK + float(np.dot(point - glass_point, d) / np.dot(d, d))

        def bounce(index, tilt):
            normal = face_normal(index)
            a = np.radians(tilt)
            return np.array([np.cos(a) * normal[0] - np.sin(a) * normal[1], np.sin(a) * normal[0] + np.cos(a) * normal[1], 0.0])

        blocked = VGroup(*[ray(point, back=toward(glass_point, point), width=2.4, opacity=0.8)
                           for glass_point, point, _ in strikes])
        reflected = VGroup(*[radiation_ray(point, point + bounce(index, 34) * 0.95, color=COLOR_REFL, stroke_width=2.2).set_stroke(opacity=0.8).set_z_index(5)
                             for _, point, index in strikes])
        bounce_paths = [[x.get_start(), x.get_end(), y.get_end()] for x, y in zip(blocked, reflected)]
        fc_live = VGroup(fc_gauge["fill"], fc_gauge["value"])
        blind_lowering(raff, 0.0)
        self.play(FadeOut(fc_live), FadeIn(blind, shift=DOWN * 0.1), run_time=0.6)
        self.play(lower_blinds([raff], run_time=2.0), FadeOut(interior, run_time=1.6))
        self.play(FadeIn(lbl_blind, shift=UP * 0.15), stage.transition("heating.solar-gains.blind.rays-blocked", source=direct, target=blocked),
                  LaggedStart(*[Create(a, rate_func=linear) for a in reflected], lag_ratio=0.08), run_time=1.6)
        self.remove(direct, *direct)
        hold_for(self, N, "raffstore", during=sunlit(bounce_paths, []))

        caption = swap_caption(self, caption, subtitle_text(N, "reduced"))
        residual = VGroup(*[radiation_ray(slats[index][1], through(slats[index][1]), color=COLOR_G,
                                          stroke_width=1.4).set_stroke(opacity=0.32).set_z_index(1)
                            for _, _, index in strikes])
        rest_paths = [[r.get_start(), r.get_end()] for r in residual]

        def shaded(rt):
            return [*sunlit(bounce_paths, [])(rt), _pulses(rest_paths, rt, width=2.5, every=1.8, lead=0.0)]

        self.play(LaggedStart(*[Create(r) for r in residual], lag_ratio=0.1), run_time=1.0)
        self.play(*shaded(2.2), run_time=2.2)
        self.add(fc_live)
        self.play(shares["fc"].animate.set_value(FC_BLIND), *shaded(1.8), run_time=1.8)
        hold_for(self, N, "reduced", during=shaded)

        caption = swap_caption(self, caption, subtitle_text(N, "winter"))
        depth = AWNING_DEPTH * metre
        overhang = section_material(Rectangle(width=depth, height=0.12 * metre)).move_to(
            [glass_out - depth / 2, wall_top + 0.02 + 0.06 * metre, 0]).set_z_index(4)
        corner = np.array([glass_out - depth, wall_top + 0.02, 0.0])
        lit_top = corner[1] - depth * np.tan(np.radians(ELEV_WINTER))
        lbl_over = Text(tr("Roof overhang", "Dachüberstand"), font_size=LABEL_FONT_SIZE, color=COLOR_FRAME)
        lbl_over.move_to([glass_out - 0.45, 2.72, 0.0])
        over_lead = Line([glass_out - 0.5 * depth, 2.55, 0.0], [glass_out - 0.5 * depth, float(overhang.get_top()[1]) + 0.05, 0.0], color=COLOR_FRAME, stroke_width=1.4)
        box = (overhang.get_left()[0], overhang.get_right()[0], overhang.get_bottom()[1], overhang.get_top()[1])
        win_ys = [wall_top - 0.1 - i * 0.35 for i in range(7)]
        free = [y for y in win_ys if y <= lit_top]
        capped = [y for y in win_ys if y > lit_top]
        stops = [np.array([glass_out, y, 0.0]) - d_w * _box_exit(np.array([glass_out, y, 0.0]), -d_w, box) for y in capped]
        sun_w = np.array([-6.2, 0.9, 0.0])
        winter_direct = VGroup(*[ray(np.array([glass_out, y, 0.0]), d_w, width=2.4, opacity=0.8) for y in free])
        winter_cut = VGroup(*[_soft_ray(p - d_w * (BLIND_BACK - 0.5), p, width=2.4, opacity=0.5).set_z_index(1) for p in stops])
        winter_in = inside(free, d_w, width=2.4, opacity=0.6)
        shadow_edge = DashedLine(corner, corner + d_w * 6.0, color=PASTEL_WHITE, stroke_width=1.6, stroke_opacity=0.7, dash_length=0.12).set_z_index(1)
        winter_paths = [[r.get_start(), r.get_end(), s.get_end()] for r, s in zip(winter_direct, winter_in)]
        winter_paths += [[r.get_start(), r.get_end()] for r in winter_cut]
        winter_spots = warm_spots([s.get_end() for s in winter_in[1::2]])
        summer_rays = [m for m in self.mobjects if getattr(m, "z_index", 0) == 1 and m not in (winter_direct, winter_cut, winter_in, shadow_edge)]
        self.play(FadeOut(lbl_blind), FadeOut(reflected), FadeOut(residual), FadeOut(blocked), *[FadeOut(m) for m in summer_rays], run_time=0.6)
        self.play(lower_blinds([raff], run_time=1.4, raise_up=True), sun.animate(run_time=1.4).move_to(sun_w), shares["fc"].animate(run_time=1.4).set_value(1.0))
        self.play(FadeIn(overhang), FadeIn(lbl_over), FadeIn(over_lead), Create(shadow_edge),
                  LaggedStart(*[Create(r, rate_func=linear) for r in [*winter_cut, *winter_direct]], lag_ratio=0.08), run_time=1.4)
        shares["fs"].set_value(0.0)
        self.play(LaggedStart(*[Create(r, rate_func=linear) for r in winter_in], lag_ratio=0.1), FadeIn(fs_gauge["still"]), run_time=1.0)
        self.add(fs_gauge["fill"], fs_gauge["value"])
        self.play(shares["fs"].animate.set_value(FS_WINTER), run_time=1.3)
        winter_sun = sunlit(winter_paths, winter_spots)
        hold_for(self, N, "winter", during=winter_sun)

        caption = swap_caption(self, caption, subtitle_text(N, "fsh"))
        _freeze(*[g[part] for g in (fc_gauge, fs_gauge) for part in ("fill", "value")])

        def lone(symbol, readout, color):
            mob = math_label(symbol, size=BODY_FONT_SIZE + 2, color=color)
            return mob.move_to(readout.get_left() + RIGHT * mob.width / 2)

        sym, sym_c = lone(SYM_FS, fs_gauge["value"], COLOR_FSH), lone(SYM_FC, fc_gauge["value"], COLOR_FC)
        panel = math_panel([
            ("phi", SYM_QS, PASTEL_WHITE), (None, "=", PASTEL_WHITE),
            ("g_irr", SYM_IS, COLOR_G), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", COLOR_A), (None, r"\cdot", PASTEL_WHITE),
            ("g", SYM_G, COLOR_GVAL), (None, r"\cdot", PASTEL_WHITE),
            ("ff", SYM_FF, COLOR_FF), (None, r"\cdot", PASTEL_WHITE),
            ("fw", SYM_FW, COLOR_FW), (None, r"\cdot", PASTEL_WHITE),
            ("fsh", SYM_FS, COLOR_FSH), (None, r"\cdot", PASTEL_WHITE),
            ("fc", SYM_FC, COLOR_FC), (None, UNIT_TAIL, PASTEL_WHITE),
        ], edge_buff=1.35, size=PANEL_SIZE + 2)
        _fly_into(self, stage, "heating.solar-gains.fsh.fly", panel, {"fsh": sym})
        self.play(Indicate(sym_c, color=COLOR_FC, scale_factor=1.25), run_time=0.7)
        self.remove(sym_c)
        rings = VGroup(highlight_param(panel[2], "fsh", color=COLOR_FSH), highlight_param(panel[2], "fc", color=COLOR_FC))
        self.play(*[Create(ring) for ring in rings], run_time=0.5)
        hold_for(self, N, "fsh", during=winter_sun)
        self.play(FadeOut(rings), run_time=0.25)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat8 — Hauptgleichung
#region The window of the example in section
B8_S = 1.05
B8_X_OUT, B8_X_BACK, B8_Y_F = -4.95, -1.95, -1.72


def _factor_section() -> dict:
    """🪟 The example window in section with everything the solar equation multiplies: winter sun at 20°, roof overhang, blind in its head box, frame, panes and the room floor the sun reaches.

    ``mark`` maps every factor of the equation to the drawn part that stands for it and ``spot`` to the free place its symbol pops up at.
    @see ../../../🏗️authoring/🎨️visuals/🐍️.py — ``window_glyph`` and ``raffstore_glyph``
    """
    s = B8_S
    wall, slab = 0.36 * s, 0.30 * s
    x_o, x_i, x_b, y_f = B8_X_OUT, B8_X_OUT + wall, B8_X_BACK, B8_Y_F
    y_s, y_t, y_c = y_f + SILL_H * s, y_f + (SILL_H + WIN_H) * s, y_f + ROOM_H * s
    pieces = (
        (x_o, x_b + wall, y_f - slab, y_f, _manim_module.FLOOR_LAYERS, "top"), (x_o, x_b + wall, y_c, y_c + slab, _manim_module.ROOF_LAYERS, "bottom"),
        (x_o, x_i, y_f, y_s, _manim_module.WALL_LAYERS, "right"), (x_o, x_i, y_t, y_c, _manim_module.WALL_LAYERS, "right"), (x_b, x_b + wall, y_f, y_c, _manim_module.WALL_LAYERS, "left"),
    )
    shell = section_assembly(*[_block(*piece[:4]) for piece in pieces])
    layers = VGroup(*[_manim_module.construction_layers(piece[:4], piece[4], piece[5]) for piece in pieces]).set_z_index(2)
    window = emphasize_casement(window_glyph((x_o + x_i) / 2, y_s, y_t, depth=0.85 * (y_t - y_s), color=COLOR_WIN, wall=wall, inward=1))
    window["group"].set_z_index(3)
    depth = AWNING_DEPTH * s
    canopy = section_material(Rectangle(width=depth, height=0.12 * s)).move_to([x_o - depth / 2, y_t + 0.02 + 0.06 * s, 0]).set_z_index(4)
    blind = raffstore_glyph(x_o - 0.2, y_t - 0.01, y_s - 0.03 * s, metre=s)
    blind_lowering(blind, 0.0)
    ground = _ground(-6.95, x_o, y_f)
    air = Rectangle(width=x_b - x_i, height=y_c - y_f, stroke_width=0, fill_color=PASTEL_ORANGE, fill_opacity=0.0).move_to([(x_i + x_b) / 2, (y_f + y_c) / 2, 0]).set_z_index(-1)
    d = _down(ELEV_WINTER)
    lit = y_t - depth * np.tan(np.radians(ELEV_WINTER))
    hits = [np.array([x_o, y, 0.0]) for y in np.linspace(lit - 0.1, y_s + wall * np.tan(np.radians(ELEV_WINTER)) + 0.08, 4)]
    lands = [h + d * min((y_f - h[1]) / d[1], (x_b - h[0]) / d[0]) for h in hits]
    sun_c = np.mean(hits, axis=0) - d * 1.72
    axis_x = float(blind["head"].get_center()[0])
    stops = [h + d * ((axis_x - h[0]) / d[0]) for h in hits]
    starts = [h - d * (float(np.dot(h - sun_c, d)) - 0.5) for h in hits]
    outer = VGroup(*[_soft_ray(a, b) for a, b in zip(starts, stops)]).set_z_index(1)
    inner = VGroup(*[_soft_ray(a, b, width=2.0, opacity=0.6, fade=False) for a, b in zip(stops, lands)]).set_z_index(1)
    on_floor = sorted(float(p[0]) for p in lands if p[1] <= y_f + 1e-6)
    patch = Line([on_floor[0], y_f + 0.02, 0], [x_b, y_f + 0.02, 0], color=COLOR_G, stroke_width=6, stroke_opacity=0.9).set_z_index(3)
    low = hits[-1]
    normal = DashedLine(low, low + LEFT * 1.0, color=COLOR_FW, stroke_width=1.8, dash_length=0.08)
    angle = Arc(radius=0.72, start_angle=PI - np.radians(ELEV_WINTER), angle=np.radians(ELEV_WINTER), arc_center=low, color=COLOR_FW, stroke_width=4)
    glow = lambda x0, x1, y0, y1, color: Rectangle(width=x1 - x0, height=y1 - y0, stroke_width=2.6, stroke_color=color, fill_color=color, fill_opacity=0.55).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0])
    rail = 0.11 * (y_t - y_s)
    marks = {
        "g": VGroup(*[r.copy().set_stroke(COLOR_G, width=5, opacity=1.0) for r in outer]),
        "a": Rectangle(width=wall + 0.1, height=y_t - y_s, stroke_width=4, color=COLOR_A, fill_opacity=0.0).move_to([(x_o + x_i) / 2, (y_s + y_t) / 2, 0]),
        "gval": glow(x_o + 0.3 * wall, x_o + 0.6 * wall, y_s + rail, y_t - rail, COLOR_GVAL),
        "ff": VGroup(glow(x_o, x_i, y_s, y_s + rail, COLOR_FF), glow(x_o, x_i, y_t - rail, y_t, COLOR_FF)),
        "fw": VGroup(normal, angle),
        "fs": glow(x_o - depth, x_o, float(canopy.get_bottom()[1]), float(canopy.get_top()[1]), COLOR_FSH),
        "fsh": glow(axis_x - 0.09, axis_x + 0.09, float(blind["head"].get_bottom()[1]) - 0.02, float(blind["head"].get_top()[1]) + 0.02, COLOR_FC),
    }
    for mark in marks.values():
        mark.set_z_index(6)
    room_spot, under = np.array([x_i + 0.55, y_t + 0.02, 0.0]), np.array([x_o - 0.95, y_s - 0.32, 0.0])
    spots = {"g": np.array([sun_c[0] + 0.1, sun_c[1] - 0.95, 0.0]), "a": room_spot, "gval": room_spot, "ff": room_spot, "fw": under,
             "fs": np.array([x_o - 0.55, float(canopy.get_top()[1]) + 0.32, 0.0]), "fsh": under}
    return {"group": VGroup(ground, shell, layers, window["group"], canopy, blind["group"]), "air": air, "blind": blind, "outer": outer, "inner": inner, "patch": patch,
            "sun_c": sun_c, "paths": [[a, b, c] for a, b, c in zip(starts, stops, lands)], "mark": marks, "spot": spots,
            "slab": (x_o, x_b + wall, y_f - slab, y_f), "warm": [np.array([x, y_f + 0.04, 0.0]) for x in (on_floor[0] + 0.25, 0.5 * (on_floor[0] + x_b) + 0.2)],
            "room": (x_i, x_b, y_f, y_c), "storing": (x_i, x_b, y_f - SLAB_D * s, y_f)}
#endregion


#region Room temperature of a sunny winter day
# 🌡️ One 52 m³ room behind three of the example windows: C_wirk = 15 Wh/(m³K) in light and 50 Wh/(m³K) in heavy construction (DIN V 4108-6),
# a heat loss of 40 W/K and a heating that holds 20 °C without sun — the sun lifts the room above that.
DAY_VOLUME_M3, DAY_LOSS_W_K, DAY_WINDOWS = 52.0, 40.0, 3
DAY_CAPACITY = {"light": 15.0 * DAY_VOLUME_M3, "heavy": 50.0 * DAY_VOLUME_M3}
DAY_SUN = (8.0, 16.5)
DAY_START = 6.0
TOO_WARM_C = 25.0


def _day_temperature(capacity: float, samples: int = 289):
    """🌡️ Hours and room temperature of a repeating sunny winter day for the heat capacity ``capacity`` in Wh/K — exact step response of C · dθ/dt = Q̇_S − H · (θ − 20 °C), run until the day repeats."""
    hours = np.linspace(0.0, 24.0, samples)
    gain = DAY_WINDOWS * PHI_SOLAR * np.clip(np.sin(np.pi * (hours - DAY_SUN[0]) / (DAY_SUN[1] - DAY_SUN[0])), 0.0, None) * ((hours > DAY_SUN[0]) & (hours < DAY_SUN[1]))
    keep = float(np.exp(-DAY_LOSS_W_K / capacity * (hours[1] - hours[0])))
    rise, track = 0.0, np.zeros(samples)
    for _ in range(40):
        track[0] = rise
        for k in range(1, samples):
            track[k] = track[k - 1] * keep + 0.5 * (gain[k - 1] + gain[k]) / DAY_LOSS_W_K * (1.0 - keep)
        rise = track[-1]
    return hours, _example.THETA_I_WINTER_C + track
#endregion


class Beat8_Hauptgleichung(Scene):
    """🧮 Master equation Q̇_S = I_s · A · g_⊥ · F_F · F_W · F_S · F_C (DIN V 4108-6), counted through with this module's window."""

    NARRATION = [
        ("assemble",
         r"All factors together give $\dot{Q}_{\mathrm{S}}$ in watts: irradiance, area, glazing, frame, slanting incidence, shading and sun protection.",
         r"Alle Faktoren zusammen ergeben $\dot{Q}_{\mathrm{S}}$ in Watt: Strahlungsintensität, Fläche, Glas, Rahmen, schräger Einfall, Verschattung und Sonnenschutz."),
        ("chain",
         r"On the opening of our window $768\,\mathrm{W}$ arrive. With every further factor it becomes less, and in the end about $232\,\mathrm{W}$ reach the room.",
         r"Auf die Öffnung unseres Fensters treffen $768\,\mathrm{W}$. Mit jedem weiteren Faktor wird es weniger, und am Ende kommen rund $232\,\mathrm{W}$ im Raum an."),
        ("ring",
         r"How much sun counts is decided by the surroundings with $F_{\mathrm{S}}$ and the sun protection with $F_{\mathrm{C}}$. With the blind down hardly anything remains.",
         r"Wie viel Sonne zählt, entscheiden die Umgebung mit $F_{\mathrm{S}}$ und der Sonnenschutz mit $F_{\mathrm{C}}$. Ist der Raffstore unten, bleibt kaum etwas übrig."),
        ("store",
         r"Mass in the room only delays this power. Too much sun still overheats it, so at the end the utilisation factor $\eta$ follows.",
         r"Masse im Raum verzögert diese Leistung nur. Zu viel Sonne überhitzt ihn trotzdem, darum folgt am Ende noch der Ausnutzungsgrad $\eta$."),
        ("mass",
         r"In one day only the top 10 cm of the concrete floor store heat: their mass $m$ times heat capacity $c$ times temperature rise $\Delta\theta$, in joules.",
         r"An einem Tag speichern im Betonboden nur die oberen 10 cm: Masse $m$ mal Wärmekapazität $c$ mal Temperaturanstieg $\Delta\theta$, gemessen in Joule."),
        ("release",
         "With much mass the room temperature therefore swings less during the day. And after sunset the floor gives the stored heat back.",
         "Viel Masse glättet deshalb den Tagesgang der Temperatur. Nach Sonnenuntergang gibt der Boden die gespeicherte Wärme zurück."),
    ]
    TOPIC_ENDS = ("assemble", "chain", "store")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION

        subtitle = section_heading(tr("Main equation of solar gains", "Hauptgleichung der solaren Gewinne"))
        din = _din_ref(_references.cite(("din-v-4108-6", "solar")))
        token_src = [("g", SYM_IS, COLOR_G, tr("irradiance on the south facade", "Strahlungsintensität, Südfassade"), r"\frac{\mathrm{W}}{\mathrm{m^{2}}}"),
                     ("a", "A", COLOR_A, tr("area of the opening", "Fläche der Öffnung"), r"\mathrm{m^{2}}"),
                     ("gval", SYM_G, COLOR_GVAL, tr("what the glazing lets in", "Durchlass der Verglasung"), r"\text{–}"),
                     ("ff", SYM_FF, COLOR_FF, tr("reduction by the frame", "Abminderung durch den Rahmen"), r"\text{–}"),
                     ("fw", SYM_FW, COLOR_FW, tr("slanting incidence", "schräger Einfall"), r"\text{–}"),
                     ("fs", SYM_FS, COLOR_FSH, tr("shading by the overhang", "Verschattung durch den Überstand"), r"\text{–}"),
                     ("fsh", SYM_FC, COLOR_FC, tr("sun protection", "Sonnenschutz"), r"\text{–}")]
        colors = {key: color for key, _s, color, _w, _u in token_src}
        scene = _factor_section()
        marks, spots, blind = scene["mark"], scene["spot"], scene["blind"]
        sun = _sun(scene["sun_c"]).scale(0.62)

        def sunshine(rt):
            return [_pulses(scene["paths"], rt, every=1.8), ripples(scene["warm"], r_max=0.4, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4))]

        self.add(scene["air"])
        self.play(FadeIn(subtitle), FadeIn(din), FadeIn(scene["group"]), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "assemble"))
        self.play(FadeIn(caption), run_time=0.3)
        self.play(FadeIn(sun, scale=0.7), run_time=0.9)
        self.play(*[Create(r, rate_func=linear) for r in scene["outer"]], run_time=0.6)
        self.play(*[Create(r, rate_func=linear) for r in scene["inner"]], FadeIn(scene["patch"]), run_time=0.6)

        list_x, list_y, pitch = -0.55, 1.42, 0.51
        unit_head = Text(tr("unit", "Einheit"), font_size=LABEL_FONT_SIZE - 3, color=GREY_B).move_to([5.75, list_y + 0.42, 0])
        tokens, words, labs = VGroup(), VGroup(), VGroup()
        for k, (key, src, color, word, unit) in enumerate(token_src):
            y = list_y - k * pitch
            tokens.add(math_label(src, [list_x, y - 0.1, 0], size=BODY_FONT_SIZE + 6, color=color))
            words.add(Text(word, font_size=LABEL_FONT_SIZE, color=PASTEL_WHITE).move_to([list_x + 0.6, y, 0], aligned_edge=LEFT))
            labs.add(math_text(unit, font_size=LABEL_FONT_SIZE - 2, color=color).move_to([5.75, y, 0]))
        self.play(FadeIn(unit_head), run_time=0.2)
        for (key, src, color, _word, _unit), token, word, lab in zip(token_src, tokens, words, labs):
            symbol = math_label(src, spots[key], size=FORMULA_FONT_SIZE, color=color).move_to(spots[key])
            self.play(FadeIn(marks[key]), FadeIn(symbol, scale=0.7), run_time=0.3)
            self.play(FadeOut(symbol), FadeIn(token), FadeIn(word), FadeIn(lab), FadeOut(marks[key]), run_time=0.45)

        row, items = math_row([
            ("phi", SYM_QS, PASTEL_WHITE), ("eq", "=", PASTEL_WHITE),
            ("g", SYM_IS, COLOR_G), (None, r"\cdot", PASTEL_WHITE),
            ("a", "A", COLOR_A), (None, r"\cdot", PASTEL_WHITE),
            ("gval", SYM_G, COLOR_GVAL), (None, r"\cdot", PASTEL_WHITE),
            ("ff", SYM_FF, COLOR_FF), (None, r"\cdot", PASTEL_WHITE),
            ("fw", SYM_FW, COLOR_FW), (None, r"\cdot", PASTEL_WHITE),
            ("fs", SYM_FS, COLOR_FSH), (None, r"\cdot", PASTEL_WHITE),
            ("fsh", SYM_FC, COLOR_FC), (None, UNIT_TAIL, PASTEL_WHITE),
        ], font_size=BODY_FONT_SIZE + 6, buff=0.13)
        row.move_to([0.0, 2.52, 0.0])
        box = SurroundingRectangle(row, color=P_PRIMARY, buff=_theme_module.UI_SPACING * 2, corner_radius=0, stroke_width=2)
        self.play(LaggedStart(*[AnimationGroup(Indicate(token, color=colors[key], scale_factor=1.2), FadeIn(items[key])) for token, (key, *_r) in zip(tokens, token_src)], lag_ratio=0.2), run_time=1.1)
        self.play(FadeIn(VGroup(*[m for m in row if all(m is not items[key] for key, *_r in token_src)])), Create(box), run_time=0.6)
        self.add(row, box)
        hold_for(self, N, "assemble", used=0.3 + 0.9 + 1.2 + 0.2 + 7 * 0.75 + 1.7, during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "chain"))
        intro = VGroup(tokens, words, labs, unit_head)
        self.play(FadeOut(intro), run_time=0.4)
        _wipe(self, tokens, words, labs, unit_head)
        fac = {"g": ValueTracker(0.0), "a": ValueTracker(0.0), "gval": ValueTracker(1.0), "ff": ValueTracker(1.0),
               "fw": ValueTracker(1.0), "fs": ValueTracker(1.0), "fsh": ValueTracker(1.0)}
        keys = ("gval", "ff", "fw", "fs", "fsh")
        dim = ValueTracker(1.0)
        reached = [0]

        def opening():
            return fac["g"].get_value() * fac["a"].get_value()

        def level(k):
            return opening() * float(np.prod([fac[key].get_value() for key in keys[:k]]))

        def chain_src():
            v = {key: t.get_value() for key, t in fac.items()}
            return (rf"{SYM_QS} = \textcolor{{{COLOR_G}}}{{{label_number(v['g'])}}}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}} \cdot \textcolor{{{COLOR_A}}}{{{label_number(v['a'], 2)}}}\,\mathrm{{m^{{2}}}} \cdot "
                    + r" \cdot ".join(rf"\textcolor{{{colors[key]}}}{{{label_number(v[key], 2)}}}" for key in keys) + rf" \approx {label_number(level(5))}\,\mathrm{{W}}")

        chain = math_readout(chain_src, [2.75, 1.5, 0.0], size=LABEL_FONT_SIZE + 0.5, color=PASTEL_WHITE, edge="center")
        base_y, unit, col_xs, col_w = -1.62, 2.35 / PHI_GA, [-0.55 + 1.29 * i for i in range(6)], 0.84
        faded = lambda k: dim.get_value() if k < 4 else 1.0

        def stairs():
            group = VGroup()
            for k in range(reached[0] + 1):
                h, x = max(level(k) * unit, 1e-3), col_xs[k]
                group.add(Rectangle(width=col_w, height=h, stroke_width=1.2, stroke_color=COLOR_G if k == 0 else COLOR_HEAT, fill_color=COLOR_G if k == 0 else COLOR_HEAT,
                                    fill_opacity=0.85 * faded(k), stroke_opacity=faded(k)).move_to([x, base_y + h / 2, 0]))
                lost = (level(k - 1) - level(k)) * unit if k else 0.0
                if lost > 1e-3:
                    group.add(Rectangle(width=col_w, height=lost, stroke_width=1.2, stroke_color=colors[keys[k - 1]], fill_color=colors[keys[k - 1]],
                                        fill_opacity=0.28 * faded(k), stroke_opacity=faded(k)).move_to([x, base_y + h + lost / 2, 0]))
                if k:
                    y = base_y + level(k - 1) * unit
                    group.add(DashedLine([col_xs[k - 1] + col_w / 2, y, 0], [x - col_w / 2, y, 0], color=PASTEL_WHITE, stroke_width=1.4, stroke_opacity=0.6 * faded(k), dash_length=0.08))
            return group

        track = always_redraw(stairs)
        axis = Line([col_xs[0] - 0.6, base_y, 0], [col_xs[-1] + 0.6, base_y, 0], color=PASTEL_WHITE, stroke_width=2)
        col_names = (tr("opening", "Öffnung"), tr("glazing", "Glas"), tr("frame", "Rahmen"), tr("incidence", "Einfall"), tr("overhang", "Überstand"), tr("blind", "Raffstore"))
        heads = VGroup(*[VGroup(math_label(src, [x, base_y - 0.34, 0], size=LABEL_FONT_SIZE + 1, color=col), Text(name, font_size=14, color=PASTEL_WHITE).move_to([x, base_y - 0.62, 0]))
                         for x, src, col, name in zip(col_xs, (rf"{SYM_IS} \cdot A", SYM_G, SYM_FF, SYM_FW, SYM_FS, SYM_FC),
                                                      (PASTEL_WHITE, COLOR_GVAL, COLOR_FF, COLOR_FW, COLOR_FSH, COLOR_FC), col_names)])
        bar = VGroup(*[math_readout(lambda k=k: rf"{label_number(level(k))}\,\mathrm{{W}}",
                                    lambda k=k: np.array([col_xs[k], base_y + level(max(k - 1, 0) if k else 0) * unit + 0.14, 0.0]),
                                    size=LABEL_FONT_SIZE, color=PASTEL_WHITE, edge="center") for k in range(6)])
        self.play(Create(axis), FadeIn(heads[0]), run_time=0.4)
        self.add(track, bar[0], chain)
        for key, value in (("g", G_WINTER), ("a", WIN_A)):
            ring = highlight_param(items, key, color=colors[key])
            self.play(Create(ring), FadeIn(marks[key]), fac[key].animate.set_value(value), run_time=0.9)
            self.play(FadeOut(ring), FadeOut(marks[key]), run_time=0.2)
        for k, (key, value) in enumerate((("gval", G_VALUE), ("ff", FF_GLASS), ("fw", FW_INCIDENCE), ("fs", FS_WINTER), ("fsh", FC_WINTER)), start=1):
            ring = highlight_param(items, key, color=colors[key])
            reached[0] = k
            self.add(bar[k])
            self.play(Create(ring), FadeIn(marks[key]), FadeIn(heads[k]), fac[key].animate.set_value(value), run_time=1.0)
            self.play(FadeOut(ring), FadeOut(marks[key]), run_time=0.2)
        hold_for(self, N, "chain", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "ring"))
        ring_s, ring_c = (highlight_param(items, key, color=colors[key]) for key in ("fs", "fsh"))
        self.play(dim.animate.set_value(0.3), Create(ring_s), FadeIn(marks["fs"]), run_time=0.8)
        self.wait(2.4)
        self.play(FadeOut(marks["fs"]), Create(ring_c), run_time=0.5)
        self.wait(1.4)
        self.play(lower_blinds([blind], run_time=1.8), fac["fsh"].animate(run_time=1.8).set_value(FC_BLIND), scene["inner"].animate(run_time=1.8).set_stroke(opacity=0.12),
                  scene["patch"].animate(run_time=1.8).set_stroke(opacity=0.18))
        hold_for(self, N, "ring")
        self.play(FadeOut(ring_s), FadeOut(ring_c), dim.animate.set_value(1.0), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "store"))
        _freeze(chain, track, *bar)
        self.play(FadeOut(VGroup(track, bar, axis, heads, chain)), lower_blinds([blind], run_time=1.4, raise_up=True), scene["inner"].animate(run_time=1.4).set_stroke(opacity=0.6),
                  scene["patch"].animate(run_time=1.4).set_stroke(opacity=0.9))
        _wipe(self, track, bar, chain, axis, heads)

        origin, x_len, y_len, t_lo, t_hi = np.array([-0.35, -1.85, 0.0]), 6.7, 2.95, 21.0, 26.6

        def cp(hour, temp):
            return origin + RIGHT * ((hour - DAY_START) / 24.0 * x_len) + UP * ((temp - t_lo) / (t_hi - t_lo) * y_len)

        first = int(round(DAY_START * 12))
        from_morning = lambda track: np.concatenate([track[first:-1], track[:first + 1]])
        light, heavy = (from_morning(_day_temperature(DAY_CAPACITY[name])[1]) for name in ("light", "heavy"))
        hours = np.linspace(DAY_START, DAY_START + 24.0, len(light))
        curve = lambda temps, color: VMobject(color=color, stroke_width=3.4).set_points_as_corners([cp(h, v) for h, v in zip(hours, temps)])
        day_band = Rectangle(width=cp(DAY_SUN[1], t_lo)[0] - cp(DAY_SUN[0], t_lo)[0], height=y_len, stroke_width=0, fill_color=COLOR_G, fill_opacity=0.09).move_to(
            [0.5 * (cp(DAY_SUN[0], t_lo)[0] + cp(DAY_SUN[1], t_lo)[0]), origin[1] + y_len / 2, 0]).set_z_index(-2)
        axes = VGroup(Arrow(origin, origin + RIGHT * (x_len + 0.25), buff=0, stroke_width=2.4, color=PASTEL_WHITE, tip_length=0.15, max_tip_length_to_length_ratio=0.05),
                      Arrow(origin, origin + UP * (y_len + 0.2), buff=0, stroke_width=2.4, color=PASTEL_WHITE, tip_length=0.15, max_tip_length_to_length_ratio=0.08))
        marks_x = VGroup(*[VGroup(Line(cp(h, t_lo) + DOWN * 0.06, cp(h, t_lo) + UP * 0.06, color=PASTEL_WHITE, stroke_width=2),
                                  math_label(rf"{h}\,\mathrm{{h}}", cp(h, t_lo) + DOWN * 0.3, size=15)) for h in (12, 18, 24)])
        marks_y = VGroup(*[VGroup(Line(cp(DAY_START, v) + LEFT * 0.06, cp(DAY_START, v) + RIGHT * 0.06, color=PASTEL_WHITE, stroke_width=2),
                                  math_label(rf"{v}\,\mathrm{{°C}}", cp(DAY_START, v) + LEFT * 0.14 + DOWN * 0.06, size=15, edge="right")) for v in (22, 24)])
        y_name = Text(tr("room temperature", "Raumtemperatur"), font_size=15, color=PASTEL_WHITE).move_to([origin[0] + 0.2, origin[1] + y_len + 0.12, 0], aligned_edge=LEFT)
        limit = DashedLine(cp(DAY_START, TOO_WARM_C), cp(DAY_START + 24.0, TOO_WARM_C), color=PASTEL_RED, stroke_width=1.8, dash_length=0.1)
        limit_tag = Text(tr("too warm", "zu warm"), font_size=15, color=PASTEL_RED).move_to(cp(8.4, TOO_WARM_C) + UP * 0.2)
        hot = [(h, v) for h, v in zip(hours, light) if v >= TOO_WARM_C]
        surplus = Polygon(*[cp(h, v) for h, v in hot], cp(hot[-1][0], TOO_WARM_C), cp(hot[0][0], TOO_WARM_C), stroke_width=0, fill_color=PASTEL_RED, fill_opacity=0.6)
        light_curve, heavy_curve = curve(light, PASTEL_ORANGE), curve(heavy, COLOR_MASS)
        light_tag = Text(tr("little mass", "wenig Masse"), font_size=LABEL_FONT_SIZE - 2, color=PASTEL_ORANGE).move_to(cp(21.6, 25.62))
        heavy_tag = Text(tr("much mass", "viel Masse"), font_size=LABEL_FONT_SIZE - 2, color=COLOR_MASS).move_to(cp(8.6, 24.15))
        self.play(FadeIn(axes), FadeIn(marks_x), FadeIn(marks_y), FadeIn(y_name), FadeIn(day_band), Create(limit), FadeIn(limit_tag), *sunshine(1.0), run_time=1.0)
        self.play(Create(light_curve, rate_func=linear), FadeIn(light_tag), scene["air"].animate.set_fill(PASTEL_RED, opacity=0.24), *sunshine(2.6), run_time=2.6)
        self.play(FadeIn(surplus), *sunshine(0.7), run_time=0.7)
        eta_tag = math_label(r"\eta", surplus.get_center() + DOWN * 0.1, size=BODY_FONT_SIZE + 4, color=PASTEL_WHITE, edge="center").set_z_index(4)
        self.play(FadeIn(eta_tag, scale=1.4), Indicate(surplus, color=PASTEL_RED, scale_factor=1.05), *sunshine(0.8), run_time=0.8)
        hold_for(self, N, "store", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "mass"))
        chart = VGroup(axes, marks_x, marks_y, y_name, day_band, limit, limit_tag, surplus, eta_tag, light_curve, light_tag)
        row2, items2 = math_row([
            ("q", r"Q_{\mathrm{Speicher}}", COLOR_HEAT), (None, "=", PASTEL_WHITE),
            ("m", "m", COLOR_MASS), (None, r"\cdot", PASTEL_WHITE),
            ("c", "c", COLOR_C), (None, r"\cdot", PASTEL_WHITE),
            ("dt", r"\Delta\theta", COLOR_G), (None, r"\quad[Q_{\mathrm{Speicher}}] = \mathrm{J}", PASTEL_WHITE),
        ], font_size=BODY_FONT_SIZE + 6)
        row2.move_to(row.get_center())
        box2 = SurroundingRectangle(row2, color=COLOR_HEAT, buff=_theme_module.UI_SPACING * 2, corner_radius=0, stroke_width=2)
        self.play(FadeOut(chart), FadeOut(row), FadeOut(box), scene["air"].animate.set_fill(PASTEL_ORANGE, opacity=0.1), run_time=0.5)
        x0, x1, y0, y1 = scene["storing"]
        store_glow = Rectangle(width=x1 - x0, height=y1 - y0, stroke_width=3, stroke_color=COLOR_MASS, fill_color=PASTEL_ORANGE, fill_opacity=0.0).move_to([(x0 + x1) / 2, (y0 + y1) / 2, 0]).set_z_index(6)
        store_note = Text(tr("concrete, top 10 cm", "Beton, obere 10 cm"), font_size=LABEL_FONT_SIZE - 1, color=COLOR_MASS).move_to([(x0 + x1) / 2, scene["slab"][2] - 0.24, 0])
        slab_kg = SLAB_L * SLAB_B * SLAB_D * RHO_BETON
        slab_mj = slab_kg * C_BETON * DT_SLAB / 1e6
        rows = (("m", r"m", COLOR_MASS, rf"= {label_number(SLAB_L, 0)}\,\mathrm{{m}} \cdot {label_number(SLAB_B, 0)}\,\mathrm{{m}} \cdot {label_number(SLAB_D, 1)}\,\mathrm{{m}} \cdot {label_number(RHO_BETON)}\,\frac{{\mathrm{{kg}}}}{{\mathrm{{m^{{3}}}}}} = {label_number(slab_kg)}\,\mathrm{{kg}}",
                 tr("only the top 10 cm, which take part during one day", "nur die oberen 10 cm, die an einem Tag mitwirken")),
                ("c", r"c", COLOR_C, rf"= {label_number(C_BETON)}\,\frac{{\mathrm{{J}}}}{{\mathrm{{kg\,K}}}}", tr("specific heat capacity", "spezifische Wärmekapazität")),
                ("dt", r"\Delta\theta", COLOR_G, rf"= {label_number(DT_SLAB)}\,\mathrm{{K}}", tr("temperature rise of this layer", "Temperaturanstieg dieser Schicht")))
        legend = VGroup(*[VGroup(math_label(rf"{sym} {value}", [-0.7, 1.2 - 1.0 * k, 0], size=BODY_FONT_SIZE, color=color, edge="left"),
                                 Text(word, font_size=LABEL_FONT_SIZE - 3, color=PASTEL_WHITE).move_to([-0.7, 0.77 - 1.0 * k, 0], aligned_edge=LEFT))
                          for k, (_key, sym, color, value, word) in enumerate(rows)])
        mass_block = VGroup(row2, box2, legend)
        self.play(Create(store_glow), FadeIn(store_note), *sunshine(1.8), run_time=1.8)
        self.play(FadeIn(row2), Create(box2), *sunshine(0.9), run_time=0.9)
        for (key, _sym, color, _value, _word), entry in zip(rows, legend):
            ring = highlight_param(items2, key, color=color)
            warming = [store_glow.animate.set_fill(PASTEL_ORANGE, opacity=0.6)] if key == "dt" else []
            self.play(Create(ring), FadeIn(entry, shift=RIGHT * 0.12), *warming, *sunshine(1.2), run_time=1.2)
            self.play(FadeOut(ring), run_time=0.2)
        stored = ValueTracker(0.0)
        stored_read = math_readout(lambda: rf"Q_{{\mathrm{{Speicher}}}} \approx {label_number(stored.get_value(), 1)}\,\mathrm{{MJ}} \approx {label_number(stored.get_value() / 3.6, 1)}\,\mathrm{{kWh}}",
                                   [-0.7, -1.85, 0.0], size=BODY_FONT_SIZE + 3, color=COLOR_HEAT)
        self.add(stored_read)
        self.play(stored.animate.set_value(slab_mj), *sunshine(1.2), run_time=1.2)
        hold_for(self, N, "mass", during=sunshine)

        caption = swap_caption(self, caption, subtitle_text(N, "release"))
        _freeze(stored_read)
        self.play(FadeOut(legend), FadeOut(stored_read), run_time=0.4)
        self.play(FadeIn(chart), run_time=0.5)
        self.play(Create(heavy_curve, rate_func=linear), FadeIn(heavy_tag), run_time=1.8)
        moon = moon_glyph(np.array([scene["sun_c"][0] + 0.1, 1.55, 0.0]), PASTEL_WHITE).scale(1.1)
        evening = [k for k, h in enumerate(hours) if h >= DAY_SUN[1] and heavy[k] >= light[k]]
        given = Polygon(*[cp(hours[k], heavy[k]) for k in evening], *[cp(hours[k], light[k]) for k in reversed(evening)], stroke_width=0, fill_color=COLOR_MASS, fill_opacity=0.5)
        given_tag = Text(tr("warmth from the mass", "Wärme aus der Masse"), font_size=15, color=COLOR_MASS).move_to(cp(25.4, 22.35))
        self.play(FadeOut(sun), FadeOut(scene["outer"]), FadeOut(scene["inner"]), FadeOut(scene["patch"]), FadeIn(moon), run_time=0.8)
        out_of_slab = [np.array([x, scene["slab"][3] + 0.04, 0.0]) for x in np.linspace(scene["room"][0] + 0.45, scene["room"][1] - 0.45, 3)]

        def giving_back(rt):
            return [ripples(out_of_slab, r_max=0.55, color=PASTEL_ORANGE, cycles=max(1.0, rt / 1.4))]

        self.play(FadeIn(given), FadeIn(given_tag), store_glow.animate.set_fill(PASTEL_ORANGE, opacity=0.25), *giving_back(1.6), run_time=1.6)
        hold_for(self, N, "release", during=giving_back)

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion
