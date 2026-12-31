"""🎨 Shared Manim helpers for Cooling/Heating tutorials.

Palette, pedagogy visuals, the dedicated formula panel, and narration timing —
the single source every scene imports from instead of re-declaring its own.
Radiation = waves, convection = air streams, watt values get everyday anchors,
formula symbols appear by morphing physical objects (never as orphan text),
and every formula lives in the one boxed panel with its parameters highlighted
in the order the narration explains them.
"""

from __future__ import annotations

import importlib
import os
import re
import sys
from functools import lru_cache
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))

import numpy as np

import json

_ARCHITECTURE = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
_ARCHITECTURE_DIMENSIONS = _ARCHITECTURE["dimensions"]
_ICONS = json.loads((Path(__file__).parent / "🔣️icons/🔣️.json").read_text(encoding="utf-8"))["outlines"]

_theme = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")
_narration = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📝️narration.🐍️")
_lexicon = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🗣️lexicon.🐍️")
color = _theme.color
UI_SPACING = _theme.UI_SPACING
UI_PIXEL = _theme.UI_PIXEL
CHROME_BORDER = _theme.CHROME_BORDER
CHROME_FILL = _theme.CHROME_FILL
_surface = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation.🎨️surface.🐍️")


@lru_cache(maxsize=None)
def chip_glass(level: str = "window", appearance: str = "dark") -> tuple[str, float]:
    """🧊 Fill and opacity of a chip lying on content of ``level``: the glass of the next level plus the foreground veil, from the styling token projection."""
    paint = _surface.chip_paint(level, appearance=appearance)
    return paint["fill"], paint["alpha"]


surface_fill = _surface.surface_fill
CHROME_CHIP_FILL, CHROME_CHIP_OPACITY = chip_glass()
CHROME_FOREGROUND = _theme.CHROME_FOREGROUND

_staffage = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️")
staffage = _staffage.staffage
staffage_motion = _staffage.staffage_motion
staffage_height = _staffage.staffage_height
staffage_width = _staffage.staffage_width
staffage_parts = _staffage.staffage_parts
staffage_strokes = _staffage.staffage_strokes
ensure_casts = _staffage.ensure_casts
resolve = _staffage.resolve
bind_staffage = _staffage.bind_staffage
lod_scope = _staffage.lod_scope
staffage_provenance = _staffage.staffage_provenance
drawn_casts = _staffage.drawn_casts
clear_drawn_casts = _staffage.clear_drawn_casts

P_DEEP_DARK = color("dark")
P_WHITE = color("light")
P_PRIMARY = color("primary")
P_SECONDARY = color("secondary")
P_CYAN = color("secondary")
P_TEAL = color("secondary")
P_ORANGE = color("tertiary")
P_YELLOW = color("warning")
P_RED = color("primary")
P_BLUE = color("secondary")
P_GREEN = color("success")

PASTEL_WHITE = color("light")
PASTEL_RED = color("primary")
PASTEL_ORANGE = color("tertiary")
PASTEL_YELLOW = color("warning")
PASTEL_GREEN = color("success")
PASTEL_TEAL = color("secondary")
PASTEL_CYAN = color("secondary")
PASTEL_BLUE = color("secondary")
PASTEL_PURPLE = color("info")
PASTEL_PINK = color("primary")
PASTEL_GREY = color("gray")

def window_frame_outline(width: float, height: float, *, inset: float = 1) -> list[tuple[float, float]]:
    """🖼️ Match WindowFrame's canonical pixel outline: the four corners of one rectangle, chips never change it.
    @see 🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔲️WindowFrame/frame.cases.json
    """
    from math import isfinite

    width, height = (max(0.0, value) if isfinite(value) else 0.0 for value in (width, height))
    inset = min(max(0.0, inset) if isfinite(inset) else 0.0, width * 0.5, height * 0.5)
    left, top, right, bottom = inset, inset, width - inset, height - inset
    return [(left, top), (right, top), (right, bottom), (left, bottom)]


def _chip_rows(width, height, top_depth, top_chips, bottom_depth, bottom_chips):
    """📐 Clamp both chip rows and their spans to the frame before painting either fill or edges."""
    from math import isfinite

    width, height = (max(0.0, value) if isfinite(value) else 0.0 for value in (width, height))
    top = min(max(0.0, top_depth), height)
    bottom = max(top, height - max(0.0, bottom_depth))
    for dock, y0, y1, chips in (("top", 0.0, top, top_chips), ("bottom", bottom, height, bottom_chips)):
        if y1 - y0 <= 0.5:
            continue
        spans = sorted((max(0.0, a), min(b, width)) for a, b in chips if isfinite(a) and isfinite(b))
        yield dock, y0, y1, [(a, b) for a, b in spans if b - a > 0.5]


def window_frame_chip_regions(
    width: float, height: float, *, top_depth: float = 0, bottom_depth: float = 0, top_chips=(), bottom_chips=(),
) -> list[dict]:
    """🧊 Match WindowFrame's glass chip overlays: clamped, merged spans of the rows that lie inside the frame."""
    regions = []
    for dock, y0, y1, chips in _chip_rows(width, height, top_depth, top_chips, bottom_depth, bottom_chips):
        merged = []
        for start, end in chips:
            if merged and start <= merged[-1][1] + 0.5:
                merged[-1] = (merged[-1][0], max(merged[-1][1], end))
            else:
                merged.append((start, end))
        regions.extend({"x": start, "y": y0, "width": end - start, "height": y1 - y0, "dock": dock} for start, end in merged)
    return regions


def _chip_edges(width: float, height: float, top_depth: float, top_chips, bottom_depth: float, bottom_chips) -> list:
    """〰️ Paint only inner chip edges, with one stroke along any interval shared by two chips."""
    from collections import Counter, defaultdict

    edges = set()
    horizontal = defaultdict(Counter)
    for dock, y0, y1, chips in _chip_rows(width, height, top_depth, top_chips, bottom_depth, bottom_chips):
        y0, y1 = round(y0, 6), round(y1, 6)
        inner_y = y1 if dock == "top" else y0
        for left, right in chips:
            left, right = round(left, 6), round(right, 6)
            if 0.5 < inner_y < height - 0.5:
                horizontal[inner_y][left] += 1
                horizontal[inner_y][right] -= 1
            edges.update((x, y0, x, y1) for x in (left, right) if 0.5 < x < width - 0.5)
    for y, endpoints in horizontal.items():
        active = 0
        ordered = sorted(endpoints)
        for left, right in zip(ordered, ordered[1:]):
            active += endpoints[left]
            if active:
                edges.add((left, y, right, y))
    return sorted(edges)


def frame_chips(
    width: float, height: float, *, top_depth: float = 0, top_chips=(), bottom_depth: float = 0, bottom_chips=(), color: str = P_PRIMARY,
    stroke_width: float = CHROME_BORDER, level: str = "window", appearance: str = "dark", center=(0.0, 0.0, 0.0),
):
    """🧊 Build the glass chip overlay of one frame whose centre is ``center``: translucent chip rectangles (the glass of the next level plus the foreground veil) and only their inner edges. Add it above the content.
    @see 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🪟️presentation/🎨️surface/🐍️.py chip_paint
    """
    from manim import Line, Polygon, VGroup

    def corners(points):
        return [np.array([x * UI_PIXEL - width / 2, height / 2 - y * UI_PIXEL, 0.0]) + np.asarray(center, dtype=float) for x, y in points]

    pixel_width, pixel_height = width / UI_PIXEL, height / UI_PIXEL
    args = (top_depth / UI_PIXEL, [(a / UI_PIXEL, b / UI_PIXEL) for a, b in top_chips], bottom_depth / UI_PIXEL, [(a / UI_PIXEL, b / UI_PIXEL) for a, b in bottom_chips])
    regions = window_frame_chip_regions(pixel_width, pixel_height, top_depth=args[0], top_chips=args[1], bottom_depth=args[2], bottom_chips=args[3])
    glass = chip_glass(level, appearance)
    overlay = VGroup()
    for region in regions:
        left, top, right, bottom = region["x"], region["y"], region["x"] + region["width"], region["y"] + region["height"]
        overlay.add(Polygon(*corners([(left, top), (right, top), (right, bottom), (left, bottom)]),
                            stroke_width=0, fill_color=glass[0], fill_opacity=glass[1]))
    neutral = _surface.border_ink(appearance)
    for x0, y0, x1, y1 in _chip_edges(pixel_width, pixel_height, *args):
        start, end = corners([(x0, y0), (x1, y1)])
        overlay.add(Line(start, end, color=neutral if y0 == y1 else color, stroke_width=stroke_width))
    return overlay


def window_frame(
    width: float, height: float, *, top_depth: float = 0, top_chips=(), bottom_depth: float = 0, bottom_chips=(),
    color: str = P_PRIMARY, fill_opacity: float = 1.0, glass: bool = False, stroke_width: float = CHROME_BORDER,
    fill_color: str | None = None, level: str = "window", appearance: str = "dark",
):
    """🔲 Build one rectangular chrome polygon (``glass``: the surface of a free-standing chip, one level above what it lies on); its chips are translucent glass overlays inside the top and bottom edge, spans measured from the left edge in scene units.
    Content that must be seen through a chip is added after the frame and the chips are re-added above it with ``frame_chips``.
    """
    from manim import Polygon

    tint, opacity = chip_glass(level, appearance) if glass else (fill_color or surface_fill(level, appearance), fill_opacity)
    border = _surface.border_ink(appearance) if top_chips or bottom_chips else color
    frame = Polygon(
        *[np.array([x * UI_PIXEL - width / 2, height / 2 - y * UI_PIXEL, 0.0]) for x, y in window_frame_outline(width / UI_PIXEL, height / UI_PIXEL, inset=0)],
        color=border, stroke_width=stroke_width, fill_color=tint, fill_opacity=opacity,
    )
    frame.add(*frame_chips(width, height, top_depth=top_depth, top_chips=top_chips, bottom_depth=bottom_depth, bottom_chips=bottom_chips, color=color, stroke_width=stroke_width, level=level, appearance=appearance).submobjects)
    return frame


#region Layout zones
# Three fixed horizontal bands every beat respects, top to bottom: the title
# block, free content, then formula_panel and caption_bar. Beats run their
# scaffold through fit_band() so a label can never drift into a reserved zone —
# which is what stops the "text printed on the room outline" class of bug that
# hand-tuned per-beat coordinates kept reintroducing.
SAFE_TOP = 2.58
# A two-line caption_bar (center-aligned, fixed CAPTION_LINE_BUFF) reaches up to
# y ≈ -2.66, so the floor clears the taller of the two cases rather than
# whichever caption happens to be on screen.
SAFE_BOTTOM = -2.60
SAFE_BOTTOM_FORMULA = -1.66
SAFE_LEFT = -6.80
SAFE_RIGHT = 6.80


def fit_band(group, *, top: float = SAFE_TOP, bottom: float = SAFE_BOTTOM):
    """🗜️ Pull a scaffold back inside the free band — a no-op when it already fits."""
    from manim import DOWN, UP

    band = top - bottom
    if group.height > band:
        group.scale(band / group.height)
    if group.width > (SAFE_RIGHT - SAFE_LEFT):
        group.scale((SAFE_RIGHT - SAFE_LEFT) / group.width)
    overshoot = group.get_top()[1] - top
    if overshoot > 0:
        group.shift(DOWN * overshoot)
    undershoot = bottom - group.get_bottom()[1]
    if undershoot > 0:
        group.shift(UP * undershoot)
    return group
#endregion


#region Radiation waves
def radiation_ray(start, end, *, color: str = P_YELLOW, stroke_width: float = 2.4):
    """🔆 Straight radiation ray with round caps — clean, parallel lines instead of a wave."""
    from manim import CapStyleType, Line

    return Line(np.array(start, dtype=float), np.array(end, dtype=float), color=color,
                stroke_width=stroke_width, stroke_opacity=0.9).set_cap_style(CapStyleType.ROUND)
#endregion


#region Convection air stream
#endregion


#region Label language
NARROW_SPACE: str = chr(0x202F)


def language() -> str:
    """🌐 Explicit on-screen label language from the runtime (``SEMIO_TEACHING_LANGUAGE``); never inferred from the host.

    @see ../../../🏗️bim/🎬️clip/🎨️visuals/🐍️.py — the BIM scene base this mirrors
    """
    selected = os.environ.get("SEMIO_TEACHING_LANGUAGE")
    if selected not in {"en", "de"}:
        raise ValueError("Set SEMIO_TEACHING_LANGUAGE to en or de")
    return selected


def tr(en: str, de: str) -> str:
    """🗣️ Pick the authored label of the explicit language, the same language the narration is recorded in."""
    return en if language() == "en" else de


def label_number(value: float, digits: int = 0) -> str:
    """🔢 Number for ``math_text`` in the explicit label language: decimal point in en, decimal comma in de, thin-space thousands in both."""
    return de_num(value, digits) if language() == "de" else f"{value:,.{digits}f}".replace(",", r"\,")


def unit_text(value: str, unit: str) -> str:
    """🧴 A plain-text quantity with a narrow no-break space before its unit, as a thin space does in typeset math."""
    return f"{value}{NARROW_SPACE}{unit}"
#endregion


#region Watt anchors
_WATT_DEVICES: dict[str, tuple[tuple[str, str], int]] = {
    "laptop": (("Laptop", "Laptop"), 60),
    "toaster": (("Toaster", "Toaster"), 900),
    "heater": (("Heater", "Heizgerät"), 2000),
    "person": (("standing person", "stehende Person"), 120),
    "seated": (("seated person", "sitzende Person"), 120),
    "sun": (("full sun", "volle Sonne"), 1000),
}
_WATT_CASTS: dict[str, str] = {
    "laptop": "shared-watt-laptop",
    "toaster": "shared-watt-toaster",
    "heater": "shared-watt-heater",
    "person": "shared-person-neutral",
    "seated": "shared-watt-seated",
}
_WATT_ICONS: dict[str, str] = {"sun": "sun"}
_WATT_UNITS: dict[str, str] = {"sun": "W/m²"}
_WATT_RATES: dict[str, float] = {"laptop": 6.0, "toaster": 60.0, "heater": 180.0, "person": 1.0, "seated": 1.0}


def lamella_faces(strokes: dict[str, np.ndarray]) -> list[tuple[np.ndarray, np.ndarray]]:
    """🪭 Sun-facing face of each lamella of a blind cast as (outer end, inner end), ordered by slat index from top to bottom.

    A lamella is the open stroke of its profile; the face is the run between its two lips (the ends curled away from the flat), left end first.

    @see ../../../🧍️staffage/🗂️catalog/🧱️components/external-venetian-blind/🔣️.json — the lamellae are read from this asset (`staffage_strokes`)
    """
    return [tuple(sorted((stroke[1], stroke[-2]), key=lambda point: float(point[0])))
            for _, stroke in sorted(strokes.items(), key=lambda item: int(item[0].rsplit("-", 1)[1]))]


ROOM_HEIGHT_M = 2.5


def room_metre(room_height: float) -> float:
    """📏 Manim units per real metre of a room section drawn `room_height` units high between floor and ceiling (the clear storey height `ROOM_HEIGHT_M`); a staffage `unit` is this scene metre, so every cast keeps its real size."""
    return room_height / ROOM_HEIGHT_M


def fitted_staffage(cast: str, *, width: float | None = None, height: float | None = None, color: str | None = None,
                    rate: float | None = None, loop: bool = False, window: tuple[float, float, float, float] | None = None,
                    mirror: bool = False):
    """🧑‍🤝‍🧑 Draw a staffage cast (a motion's whole clip) at the largest uniform scale that fits ``width`` and ``height`` Manim units, feet on the origin; a ``rate`` plays its clip through scene time, repeating it when ``loop`` is set. A ``window`` (cast metres) crops the cast to that region and fits the window itself, so a tall cast can show just its head as an icon.

    The size comes from the level-independent descriptor of the resolved cast: no mobject is built to be measured and thrown away, and a preview and a final job fit the same unit.

    @see ./🧍️staffage/🐍️.py — the cast API this wraps
    """
    extent = (window[2] - window[0], window[3] - window[1]) if window is not None else _staffage.staffage_extent(cast)
    limits = [limit / size for limit, size in ((width, extent[0]), (height, extent[1])) if limit is not None]
    unit = min(limits)
    if rate is None:
        return staffage(cast, unit=unit, color=color, window=window, mirror=mirror)
    return staffage_motion(cast, unit=unit, rate=rate, color=color, window=window, mirror=mirror, loop=loop)


def watt_anchor(watts: float, *, compare: str = "laptop", title: str | None = None, color: str | None = None,
                row: bool = False):
    """🔌 Ground a power value in an everyday device inside fused square chrome."""
    from manim import DOWN, RIGHT, VGroup

    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    kind = compare if compare in _WATT_DEVICES else "laptop"
    names, device_w = _WATT_DEVICES[kind]
    name = tr(*names)
    unit = _WATT_UNITS.get(kind, "W")
    point = tr(".", ",")
    color = color or P_PRIMARY
    ratio = watts / device_w if device_w else 0.0
    if 0.85 <= ratio <= 1.15:
        compare_line = f"≈ 1× {name} ({unit_text(str(device_w), unit)})"
    elif ratio < 1:
        compare_line = f"≈ {ratio:.1f}× {name} ({unit_text(str(device_w), unit)})".replace(".", point)
    else:
        compare_line = f"≈ {ratio:.0f}× {name} ({unit_text(str(device_w), unit)})"
    if kind in _WATT_ICONS:
        glyph = icon_glyph(_WATT_ICONS[kind], color=P_YELLOW, width=0.8)
    else:
        glyph = fitted_staffage(_WATT_CASTS[kind], width=0.8, height=0.8, color=color, rate=_WATT_RATES.get(kind))
    value = fonts.body_text(unit_text(str(int(watts) if watts == int(watts) else watts), "W"),
                            font_size=fonts.FORMULA_FONT_SIZE, color=color)
    hint = fonts.body_text(compare_line, font_size=fonts.LABEL_FONT_SIZE, color=P_WHITE)
    body = VGroup(value, glyph, hint).arrange(RIGHT if row else DOWN, buff=3 * UI_SPACING if row else UI_SPACING)
    head = fonts.body_text(title, font_size=fonts.LABEL_FONT_SIZE, color=CHROME_FOREGROUND) if title else None
    depth = head.height + 2 * UI_SPACING if head is not None else 0
    title_width = head.width + 2 * UI_SPACING if head is not None else None
    frame = window_frame(
        max(2.8, body.width + 4 * UI_SPACING, (title_width or 0) + 3 * UI_SPACING),
        body.height + 2 * UI_SPACING + depth, top_depth=depth, top_chips=((0, title_width),) if head is not None else (), color=color,
    )
    body.move_to(frame.get_center() + DOWN * depth / 2)
    if head is not None:
        head.move_to([frame.get_left()[0] + UI_SPACING + head.width / 2, frame.get_top()[1] - depth / 2, 0])
        body.add(head)
    return VGroup(frame, body)

#endregion


#region Particle flow
# A drawn streamline says "air could move here"; only moving particles say
# "air is moving now". Anything showing an exchange of air uses these.

def effect_density(budget: str, authored: int, units: int) -> int:
    """🎚️ Per-unit count of an effect under the active profile budget; the authored count when the budget is null (final), never below one per unit."""
    profile = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🐍️").active()
    units = max(1, int(units))
    return max(1, min(int(authored), profile.cap(budget, int(authored) * units) // units))


def smooth_path(points):
    """〰️ Smooth polyline through ``points`` — the track particles travel along."""
    from manim import TipableVMobject

    path = TipableVMobject()
    path.set_points_smoothly([np.array(p, dtype=float) for p in points])
    return path


def flow_guides(paths, color, *, opacity: float = 0.25, width: float = 2.0, tips: bool = True, visible: bool = True):
    """🧭 Faint tipped streamlines so the route stays readable between particles.

    Pass ``visible=False`` to keep the geometry (and call sites) while hiding the stroke and tip —
    particles from ``flow_animation`` stay the only motion cue.
    """
    from manim import VGroup

    if not visible:
        opacity = 0.0
    lines = VGroup()
    for path in paths:
        guide = path.copy().set_stroke(color=color, width=width, opacity=opacity)
        guide.set_fill(opacity=0)
        if tips:
            guide.add_tip(tip_length=0.17, tip_width=0.14)
            guide.tip.set_fill(color=color, opacity=0.0 if not visible else opacity + 0.3)
            guide.tip.set_stroke(width=0)
        lines.add(guide)
    return lines




def animate_flows(
    scene,
    streams,
    *,
    run_time: float = 3.2,
    waves: int = 5,
    radius: float = 0.065,
    cycles: float = 2.4,
    extra=None,
    streak: bool = True,
    closed: bool = False,
):
    """💨 Several coloured streams at once — e.g. warm exhaust + cold intake exchanging.

    ``streams`` is ``(paths, color)``, ``(paths, color, color_end)``,
    ``(paths, color, color_end, closed)``, then optional ``cycles``,
    ``color_by`` (``"t"`` along the path or ``"y"`` by height) and ``cool``
    (shift the fill toward cold as the play progresses).
    """
    from manim import (
        Dot, Ellipse, ManimColor, UpdateFromAlphaFunc, VGroup,
        interpolate_color, linear,
    )

    dots = VGroup()
    waves = effect_density("particles", waves, sum(len(entry[0]) for entry in streams))
    meta = []
    for entry in streams:
        paths, color = entry[0], entry[1]
        color_end = entry[2] if len(entry) > 2 else None
        stream_closed = entry[3] if len(entry) > 3 else closed
        stream_cycles = entry[4] if len(entry) > 4 else cycles
        color_by = entry[5] if len(entry) > 5 else "t"
        cool = entry[6] if len(entry) > 6 else False
        start_c = ManimColor(color)
        end_c = ManimColor(color_end) if color_end else start_c
        cold_c = ManimColor(P_BLUE)
        for path in paths:
            y_bot = float(path.get_bottom()[1])
            y_top = float(path.get_top()[1])
            y_span = max(1e-6, y_top - y_bot)
            for w in range(waves):
                if streak:
                    particle = Ellipse(
                        width=radius * 2.8,
                        height=radius * 1.15,
                        color=color,
                        stroke_width=0,
                        fill_opacity=0.0,
                    )
                else:
                    particle = Dot(radius=radius, color=color, stroke_width=0)
                    particle.set_fill(color, opacity=0.0)
                particle.move_to(path.point_from_proportion(0.0))
                dots.add(particle)
                meta.append((
                    path, w / waves, start_c, end_c, streak, stream_closed,
                    stream_cycles, color_by, y_bot, y_span, cool, cold_c,
                ))

    def update(group, alpha):
        for particle, (
            path, offset, start_c, end_c, is_streak, is_closed,
            stream_cycles, color_by, y_bot, y_span, cool, cold_c,
        ) in zip(group, meta):
            t = (alpha * stream_cycles + offset) % 1.0
            pos = path.point_from_proportion(t)
            particle.move_to(pos)
            fade = 1.0 if is_closed else min(1.0, t / 0.08, (1.0 - t) / 0.10)
            if color_by == "y":
                u = float(np.clip((pos[1] - y_bot) / y_span, 0.0, 1.0))
                fill = interpolate_color(start_c, end_c, u)
            else:
                fill = interpolate_color(start_c, end_c, t)
            if cool:
                fill = interpolate_color(fill, cold_c, 0.55 * alpha)
            if is_streak:
                eps = 0.02
                if is_closed:
                    t0 = (t - eps) % 1.0
                    t1 = (t + eps) % 1.0
                else:
                    t0 = max(0.0, t - eps)
                    t1 = min(1.0, t + eps)
                tangent = path.point_from_proportion(t1) - path.point_from_proportion(t0)
                angle = float(np.arctan2(tangent[1], tangent[0]))
                particle.set_fill(fill, opacity=max(0.0, fade * 0.92))
                particle.set_angle(angle)
            else:
                particle.set_fill(fill, opacity=max(0.0, fade))

    scene.add(dots)
    anims = [UpdateFromAlphaFunc(dots, update)]
    if extra:
        anims.extend(extra)
    scene.play(*anims, run_time=run_time, rate_func=linear)
    scene.remove(dots, *dots)


_FLOW_PHASE: dict = {}


def flow_animation(streams, *, waves: int = 5, radius: float = 0.065, cycles: float = 2.4, streak: bool = True,
                   peak_opacity: float = 0.92, stroke_width: float = 0.0):
    """🌊 The particle stream of ``animate_flows`` as one animation — for ``hold_for(during=…)`` and mixed plays.

    ``streams`` are ``(paths, colour)`` or ``(paths, colour, colour_end)``; particles are added when the
    animation starts and removed when it ends. The phase of a stream (identified by its path objects) is carried
    over to the next animation on the same paths, so consecutive plays continue the flow instead of restarting it.
    ``peak_opacity`` caps fill; with ``stroke_width`` and ``peak_opacity=0`` the stream is stroke-only (no fill stack).
    """
    from manim import Ellipse, ManimColor, UpdateFromAlphaFunc, VGroup, interpolate_color, linear

    dots, meta = VGroup(), []
    waves = effect_density("particles", waves, sum(len(entry[0]) for entry in streams))
    for entry in streams:
        paths, color = entry[0], entry[1]
        start_c = ManimColor(color)
        end_c = ManimColor(entry[2]) if len(entry) > 2 and entry[2] else start_c
        for path in paths:
            for w in range(waves):
                particle = Ellipse(width=radius * 2.8, height=radius * 1.15, color=color,
                                   stroke_width=stroke_width, fill_opacity=0.0) if streak else None
                if particle is None:
                    from manim import Dot
                    particle = Dot(radius=radius, color=color, stroke_width=stroke_width).set_fill(color, opacity=0.0)
                particle.move_to(path.point_from_proportion(0.0))
                dots.add(particle)
                meta.append((path, w / waves, start_c, end_c))

    all_paths = [path for entry in streams for path in entry[0]]
    key = (tuple(id(path) for path in all_paths), waves)
    phase = {"start": 0.0}

    def update(group, alpha):
        base = phase["start"] + alpha * cycles
        for particle, (path, offset, start_c, end_c) in zip(group, meta):
            t = (base + offset) % 1.0
            particle.move_to(path.point_from_proportion(t))
            fade = min(1.0, t / 0.08, (1.0 - t) / 0.10)
            fill = interpolate_color(start_c, end_c, t)
            fill_peak = peak_opacity if streak else (1.0 if peak_opacity == 0.92 else peak_opacity)
            op = max(0.0, fade * fill_peak)
            if streak:
                t0, t1 = max(0.0, t - 0.02), min(1.0, t + 0.02)
                tangent = path.point_from_proportion(t1) - path.point_from_proportion(t0)
                particle.set_angle(float(np.arctan2(tangent[1], tangent[0])))
            particle.set_fill(fill, opacity=op)
            if stroke_width:
                particle.set_stroke(fill, width=stroke_width, opacity=max(0.0, fade * max(peak_opacity, 0.55)))

    class _Flow(UpdateFromAlphaFunc):
        def begin(self):
            phase["start"] = _FLOW_PHASE.get(key, (all_paths, 0.0))[1]
            super().begin()

        def finish(self):
            _FLOW_PHASE[key] = (all_paths, (phase["start"] + cycles) % 1.0)
            super().finish()

    return _Flow(dots, update, remover=True, rate_func=linear)


#endregion


#region Gauges and annotation primitives
def meter(label: str, *, length: float = 2.3, thickness: float = 0.52,
          color: str = P_PRIMARY, vertical: bool = True) -> dict:
    """📊 Track + fill gauge — ``set_meter`` drives the fill from a ``ValueTracker``.

    Turns an invisible quantity (air change rate, driving pressure, remaining
    load, heat flow) into a bar the viewer watches move, instead of a number
    that silently swaps. Returns a dict so the fill stays addressable.
    """
    from manim import Rectangle, UP, VGroup

    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
    body_text = _manim_module.body_text

    w, h = (thickness, length) if vertical else (length, thickness)
    track = Rectangle(
        width=w, height=h, color=P_WHITE, stroke_width=2,
        fill_color=P_DEEP_DARK, fill_opacity=1.0,
    )
    fill = Rectangle(
        width=w - 0.08, height=h - 0.08, stroke_width=0,
        fill_color=color, fill_opacity=0.85,
    ).move_to(track.get_center())
    cap = body_text(label, font_size=LABEL_FONT_SIZE, color=color).next_to(track, UP, buff=0.14)
    return {
        "track": track, "fill": fill, "label": cap, "vertical": vertical,
        "span": length - 0.08, "group": VGroup(track, fill, cap),
    }


def set_meter(gauge: dict, frac: float) -> None:
    """📈 Resize a ``meter`` fill to ``frac`` of its track, anchored at the base."""
    from manim import RIGHT, UP

    span = max(0.004, float(frac) * gauge["span"])
    fill, track = gauge["fill"], gauge["track"]
    if gauge["vertical"]:
        fill.stretch_to_fit_height(span)
        fill.move_to(track.get_bottom() + UP * (span / 2 + 0.04))
    else:
        fill.stretch_to_fit_width(span)
        fill.move_to(track.get_left() + RIGHT * (span / 2 + 0.04))


def bind_meter(gauge: dict, tracker) -> dict:
    """🔗 Let a ``ValueTracker`` drive a ``meter`` fill every frame."""
    set_meter(gauge, tracker.get_value())
    gauge["fill"].add_updater(lambda m: set_meter(gauge, tracker.get_value()))
    return gauge


def recolor_meter(gauge: dict, color: str, **kwargs):
    """🖌️ Animation that tints a bound ``meter`` fill without freezing its height.

    ``fill.animate.set_fill`` interpolates the whole shape towards a snapshot taken at play time, which fights the
    ``bind_meter`` updater and pins the bar until the animation ends. This only interpolates the colour.
    """
    from manim import ManimColor, UpdateFromAlphaFunc, interpolate_color

    fill, start, end = gauge["fill"], gauge["fill"].get_fill_color(), ManimColor(color)
    return UpdateFromAlphaFunc(fill, lambda m, a: m.set_fill(interpolate_color(start, end, a), opacity=0.85), **kwargs)


def window_chip(content, color: str = P_PRIMARY):
    """🪪 Frame plain or typeset label content with the shared square cap surface."""
    from manim import VGroup

    frame = window_frame(content.width + 2 * UI_SPACING, content.height + 2 * UI_SPACING, color=color, glass=True)
    frame.move_to(content.get_center())
    return VGroup(frame, content)


def chip(text: str, color: str = P_PRIMARY, *, font_size: int | None = None):
    """🔖 Set a label inside the same square chrome as a WindowChrome cap."""
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    label = fonts.body_text(text, font_size=font_size or fonts.BODY_FONT_SIZE, color=color)
    return window_chip(label, color=color)


def reference_chip(text: str, title=None, *, lower: float = 0.0):
    """📖 Standards citation in the top-right corner: one line when it fits, else flowed at ``" · "`` and scaled into the room right of ``title`` (9 units without one)."""
    from manim import DOWN, RIGHT, UR, VGroup, config

    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    room = config.frame_width / 2 - 0.30 - (title.get_right()[0] + 0.30) if title is not None else 9.0

    def line(content: str):
        return fonts.body_text(content, font_size=fonts.LABEL_FONT_SIZE - 3, color=P_PRIMARY)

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
    return ref.to_corner(UR, buff=0.30).shift(DOWN * lower)


def dim_chip(boxed, opacity: float) -> list:
    """🌑 Fade a cap label and border while keeping its legibility surface intact."""
    return [boxed[0].animate.set_stroke(opacity=opacity),
            boxed[1].animate.set_fill(opacity=opacity)]


def cross_mark(color: str = P_RED, size: float = 0.13):
    """✖️ Negation mark drawn from lines — no glyph coverage to depend on."""
    from manim import DOWN, LEFT, Line, RIGHT, UP, VGroup

    return VGroup(
        Line(LEFT * size + DOWN * size, RIGHT * size + UP * size, color=color, stroke_width=3),
        Line(LEFT * size + UP * size, RIGHT * size + DOWN * size, color=color, stroke_width=3),
    )


def dim_arrow(start, end, color: str = P_YELLOW):
    """📐 Dimension line whose end ticks stand at right angles to it — reads as a measured span that ends exactly at its two marks."""
    from manim import DoubleArrow, Line, VGroup

    start, end = np.array(start, dtype=float), np.array(end, dtype=float)
    dx, dy = (end - start)[:2]
    length = np.hypot(dx, dy)
    half = 0.13 * np.array([dy, -dx, 0.0]) / length if length else np.array([0.13, 0.0, 0.0])
    shaft = DoubleArrow(
        start, end,
        buff=0, color=color, stroke_width=3,
        max_tip_length_to_length_ratio=0.07, tip_length=0.16,
    )
    ticks = VGroup(*[
        Line(mark - half, mark + half, color=color, stroke_width=2) for mark in (start, end)
    ])
    return VGroup(shaft, ticks)
#endregion


#region Scene glyphs
# The object vocabulary of the Physical Fundamentals video — house, room,
# person, lamp, sun, rays, heat ripples, particle flow — shared so every series
# draws the same things the same way.

#region Particle flow with variable speed
def color_ramp(stops):
    """🌈 Piecewise colour ramp over ``u`` in [0, 1] — ``stops`` are ``(u, colour)``."""
    from manim import ManimColor, interpolate_color

    us = [s[0] for s in stops]
    cols = [ManimColor(s[1]) for s in stops]

    def color_at(u: float):
        u = float(np.clip(u, 0.0, 1.0))
        for i in range(len(us) - 1):
            if us[i] <= u <= us[i + 1]:
                f = (u - us[i]) / max(1e-9, us[i + 1] - us[i])
                return interpolate_color(cols[i], cols[i + 1], f)
        return cols[-1]

    return color_at


#endregion


#region Light beams and wave packets
def beam(start, end, color=P_YELLOW, opacity: float = 0.85, width: float = 2.4):
    """━ Straight light beam — sunlight arrives as parallel rays."""
    from manim import Line

    return Line(np.array(start, dtype=float), np.array(end, dtype=float), color=color, stroke_width=width,
                stroke_opacity=opacity)


def mirror(direction, surface_angle: float):
    """🪞 Reflect a ray direction off a flat surface tilted by ``surface_angle`` radians."""
    u = np.array([np.cos(surface_angle), np.sin(surface_angle), 0.0])
    n = np.array([-u[1], u[0], 0.0])
    return direction - 2.0 * float(np.dot(direction, n)) * n


def sun_rays(sun_c, glass_x: float, ys, land_y: float, *, gap: float = 0.5):
    """☀️ Parallel straight sun rays aimed through a glazing at ``glass_x`` — bright outside, dimmer past the glass.

    Every ray shares the direction from the sun to the middle hit, starts ``gap`` clear of the sun's centre and
    lands on the surface at ``land_y``.
    """
    from manim import VGroup

    sun_c = np.array(sun_c, dtype=float)
    hits = [np.array([glass_x, y, 0.0]) for y in ys]
    aim = np.mean(hits, axis=0) - sun_c
    aim /= np.linalg.norm(aim)
    starts = [h - aim * (float(np.dot(h - sun_c, aim)) - gap) for h in hits]
    lands = [h + aim * (land_y - h[1]) / aim[1] for h in hits]
    out = VGroup(*[radiation_ray(s, h) for s, h in zip(starts, hits)])
    inside = VGroup(*[radiation_ray(h, p, stroke_width=2.0).set_stroke(opacity=0.5) for h, p in zip(hits, lands)])
    return {"out": out, "in": inside, "group": VGroup(out, inside), "starts": starts, "hits": hits, "lands": lands}


def shine(rays, *, lag: float = 0.2):
    """🔦 Draw each ray from the sun to the glass, then on through it."""
    from manim import Create, LaggedStart, Succession, linear

    return LaggedStart(*[Succession(Create(o, rate_func=linear), Create(i, rate_func=linear))
                         for o, i in zip(rays["out"], rays["in"])], lag_ratio=lag)


def ripples(centers, *, r_max: float = 0.8, rings: int = 3, cycles: float = 2.0, color=P_RED, down: bool = False,
            facing: float | None = None):
    """🌡️ Diffuse long-wave emission — half-rings spread from warm surface points in every direction and fade.

    ``down`` emits from a ceiling into the room below instead of from a floor into the room above;
    ``facing`` (radians, 0 = right) points the half-rings off any wall or roof slope.
    """
    from manim import PI, Arc, UpdateFromAlphaFunc, VGroup, linear

    centers = [np.array(c, dtype=float) for c in centers]
    start = (facing - PI / 2) if facing is not None else (PI if down else 0.0)
    rings = effect_density("trails", rings, len(centers))
    arcs = VGroup(*[Arc(radius=0.05, start_angle=start, angle=PI, arc_center=c, color=color, stroke_width=2)
                    for c in centers for _ in range(rings)])

    def update(group, alpha):
        ramp = min(1.0, alpha * 8, (1.0 - alpha) * 8)
        for i, arc in enumerate(group):
            u = (alpha * cycles + (i % rings) / rings) % 1.0
            arc.become(Arc(radius=0.05 + r_max * u, start_angle=start, angle=PI, arc_center=centers[i // rings],
                           color=color, stroke_width=2, stroke_opacity=0.65 * (1.0 - u) * ramp))

    return UpdateFromAlphaFunc(arcs, update, remover=True, rate_func=linear)


def pulse_flashes(paths, color, *, repeats: int = 2, width: float = 5.0):
    """⚡ The light-pulse animation of ``beam_pulses`` without playing it — for ``hold_for(during=…)``."""
    from manim import LaggedStart, ShowPassingFlash, VMobject

    lines = []
    for corners in paths:
        line = VMobject(color=color, stroke_width=width)
        line.set_points_as_corners([np.array(c, dtype=float) for c in corners])
        lines.append(line)
    flashes = [ShowPassingFlash(line.copy(), time_width=0.35) for _ in range(repeats) for line in lines]
    return LaggedStart(*flashes, lag_ratio=0.6 / len(lines))


def beam_pulses(scene, paths, color, *, repeats: int = 2, run_time: float = 2.4, width: float = 5.0, extra=None):
    """✨ Bright pulses running along beam lines — the light itself travels, no extra glyphs."""
    scene.play(pulse_flashes(paths, color, repeats=repeats, width=width), *(extra or []), run_time=run_time)
#endregion


#region Buildings
def section_material(mobject):
    """🧱 Apply the single opaque, unstroked architectural cut material."""
    style = _ARCHITECTURE["section_material"]
    return mobject.set_fill(color(style["color"]), opacity=style["fill_opacity"]).set_stroke(
        width=style["stroke_width"], opacity=style["stroke_opacity"],
    )


def radiator_wall(anchor, unit: float, *, mirror: bool = False):
    """🪨 Cut wall section behind a panel-radiator cast: the radiator asset owns no wall, so a scene that hangs it away from a drawn wall adds this 0.15 m thick strip, as high as the cast, at its anchor."""
    from manim import Rectangle

    anchor = np.asarray(anchor, dtype=float)
    side = 1.0 if mirror else -1.0
    wall = section_material(Rectangle(width=0.15 * unit, height=0.71 * unit))
    return wall.move_to(anchor + np.array([side * 0.075 * unit, 0.355 * unit, 0.0]))


def _update_section_assembly(assembly):
    """🧩 Fill live opaque cut contours together without repainting semantic layers."""
    from manim import VMobject

    composite = next(part for part in assembly if getattr(part, "_section_composite", False))
    parts = dict.fromkeys(part for root in assembly if root is not composite for part in root.get_family()
                         if not getattr(part, "_section_composite", False) and len(getattr(part, "points", [])))
    signature = tuple((id(part), part.points.tobytes(), part.get_fill_opacity(), part.get_fill_color().to_hex())
                      for part in parts)
    if signature == getattr(composite, "_section_signature", None):
        return
    merged = VMobject()
    for part in parts:
        if part.get_fill_opacity() == 1 and part.get_fill_color().to_hex() == P_WHITE.upper():
            for points in part.get_subpaths():
                contour = VMobject().set_points(points).force_direction("CCW")
                merged.append_vectorized_mobject(contour)
    if not len(merged.points):
        composite.set_fill(opacity=0)
        composite._section_signature = signature
        return
    composite.set_points(merged.points)
    section_material(composite)
    composite._section_signature = signature


def section_assembly(*parts):
    """🏗️ Keep cut pieces live while filling their opaque contours in one pass."""
    from manim import VGroup, VMobject

    composite = section_material(VMobject())
    composite._section_composite = True
    assembly = VGroup(*parts, composite)
    assembly.add_updater(_update_section_assembly)
    assembly.update(0)
    return assembly


def _section_material(width, height, center):
    """🟫 Build a closed rectangular portion of the architectural material."""
    from manim import Rectangle

    return section_material(Rectangle(width=width, height=height)).move_to(center)


RAFFSTORE_SLAT_ANGLE = 0.48
RAFFSTORE_LAMELLA_M = 0.08
RAFFSTORE_PITCH_M = 0.07
RAFFSTORE_SAG_M = 0.012
RAFFSTORE_HEAD_M = (0.12, 0.14)
RAFFSTORE_RAIL_M = (0.06, 0.035)
RAFFSTORE_BLIND_M = 1.5


def raffstore_glyph(x: float, y_top: float, y_bot: float, *, metre: float | None = None):
    """🪟 Side-elevation Raffstore in real dimensions: 80 mm bowed lamellae on a 70 mm pitch hanging from a 120 × 140 mm head box with roller, a ladder cord and a 60 × 35 mm bottom rail.

    ``metre`` is the drawing's units per real metre; without it the blind is taken as 1.5 m tall. ``slats`` are the lamella chords (outer → inner) for ray hits; ``angle`` is the lamella tilt; ``group`` is the drawable.
    https://www.detail.de/de_en/sonnenschutz
    """
    from manim import Circle, Line, Polygon, RoundedRectangle, VGroup

    if y_top <= y_bot:
        raise ValueError("A Raffstore needs y_top above y_bot")
    m = (y_top - y_bot) / RAFFSTORE_BLIND_M if metre is None else metre
    head_w, head_h = (v * m for v in RAFFSTORE_HEAD_M)
    rail_w, rail_h = (v * m for v in RAFFSTORE_RAIL_M)
    width, pitch, sag = RAFFSTORE_LAMELLA_M * m, RAFFSTORE_PITCH_M * m, RAFFSTORE_SAG_M * m
    thick = 0.006 * m
    margin = 0.02 * m
    top, bottom = y_top - head_h - margin, y_bot + rail_h + margin
    ys = top - pitch * np.arange(max(2, int((top - bottom) / pitch) + 1))
    along = np.array([np.cos(RAFFSTORE_SLAT_ANGLE), np.sin(RAFFSTORE_SLAT_ANGLE), 0.0])
    normal = np.array([-along[1], along[0], 0.0])
    slats, bodies = [], []
    for y in ys:
        center = np.array([x, float(y), 0.0])
        outer, inner = center - along * (width / 2), center + along * (width / 2)
        slats.append((outer, inner))
        upper = [outer + (inner - outer) * u + normal * sag * 4 * u * (1 - u) for u in np.linspace(0, 1, 7)]
        bodies.append(Polygon(*upper, *[p - normal * thick for p in reversed(upper)], stroke_color=P_ORANGE,
                              stroke_width=1.0, fill_color=P_ORANGE, fill_opacity=0.92))
    head = RoundedRectangle(width=head_w, height=head_h, corner_radius=head_h * 0.18, color=P_TEAL, stroke_width=1.6,
                            fill_color=P_TEAL, fill_opacity=0.45).move_to(np.array([x, y_top - head_h / 2, 0.0]))
    roller = Circle(radius=head_h * 0.28, color=P_TEAL, stroke_width=1.2).move_to(head.get_center() + np.array([0, head_h * 0.1, 0]))
    slot = Line(head.get_corner([-1, -1, 0]) + np.array([head_w * 0.2, 0, 0]),
                head.get_corner([1, -1, 0]) - np.array([head_w * 0.2, 0, 0]), color=P_TEAL, stroke_width=2.4)
    rail = RoundedRectangle(width=rail_w, height=rail_h, corner_radius=rail_h * 0.3, color=P_ORANGE, stroke_width=1.2,
                            fill_color=P_ORANGE, fill_opacity=0.92).move_to(np.array([x, y_bot + rail_h / 2, 0.0]))
    cord = Line(np.array([x, y_top - head_h, 0.0]), np.array([x, y_bot + rail_h, 0.0]), color=P_WHITE, stroke_width=1.0,
                stroke_opacity=0.55)
    group = VGroup(cord, head, roller, slot, *bodies, rail).set_z_index(4)
    return {"ys": ys, "slats": slats, "angle": float(RAFFSTORE_SLAT_ANGLE), "group": group, "head": head, "rail": rail,
            "metre": float(m)}


RAFFSTORE_STANDOFF_M = 0.04
RAFFSTORE_RAIL_DROP_M = 0.03


def window_blind(window, metre: float):
    """🪟 Raffstore hung on the outer face of a ``window_glyph``: the 140 mm head box sits on the lintel, the blind falls in front of the opening to just below the sill, and its axis keeps ``RAFFSTORE_STANDOFF_M`` clear of the outer drip sill; the lamellae, head box and rail keep their real size at ``metre`` (the house or room metre), so the blind is never stretched to the window.

    Returns the ``raffstore_glyph`` dict. https://www.detail.de/de_en/sonnenschutz
    """
    outward = -float(window["inward"])
    drip = window["sills"][1]
    edge = float(drip.get_left()[0] if outward < 0 else drip.get_right()[0])
    x = edge + outward * (RAFFSTORE_HEAD_M[0] / 2 + RAFFSTORE_STANDOFF_M) * metre
    return raffstore_glyph(x, window["lintel"] + RAFFSTORE_HEAD_M[1] * metre, window["sill"] - RAFFSTORE_RAIL_DROP_M * metre, metre=metre)


def blind_lowering(blind, fraction: float):
    """🔽 Pose a ``window_blind`` part-way down: the head box stays on the lintel, the bottom rail has fallen ``fraction`` of its way to the sill, the cord follows it and only the lamellae above the rail exist, so the blind unrolls at its real size instead of stretching.

    ``fraction`` 0 is a raised blind (head box and rail only), 1 the fully lowered blind of ``raffstore_glyph``. https://www.detail.de/de_en/sonnenschutz
    """
    group, rail, head = blind["group"], blind["rail"], blind["head"]
    blind.setdefault("rail_rest", float(rail.get_center()[1]))
    top = float(head.get_bottom()[1]) - rail.height / 2
    rail_y = top + (blind["rail_rest"] - top) * float(np.clip(fraction, 0.0, 1.0))
    x = float(rail.get_center()[0])
    rail.move_to([x, rail_y, 0.0])
    group[0].put_start_and_end_on([x, float(head.get_bottom()[1]), 0.0], [x, rail_y + rail.height / 2, 0.0])
    for body, y in zip(list(group)[4:-1], blind["ys"]):
        shown = float(y) >= rail_y - 1e-9
        body.set_fill(opacity=0.92 if shown else 0.0)
        body.set_stroke(opacity=1.0 if shown else 0.0)
    return blind


def lower_blinds(blinds, *, run_time: float = 1.6, raise_up: bool = False, **kwargs):
    """⏬ Animation that lowers (or, with ``raise_up``, raises) every ``window_blind`` in ``blinds`` with a smooth ease; the blinds keep their real size throughout. https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html"""
    from manim import UpdateFromAlphaFunc, VGroup, linear, smooth

    for blind in blinds:
        blind_lowering(blind, 1.0 if raise_up else 0.0)

    def step(_group, alpha):
        for blind in blinds:
            blind_lowering(blind, smooth(1.0 - alpha if raise_up else alpha))

    return UpdateFromAlphaFunc(VGroup(*[blind["group"] for blind in blinds]), step, run_time=run_time, rate_func=linear, **kwargs)


def sun_corona(pos, *, color=None, scale: float = 0.42, ticks: int = 12):
    """🌟 The solar disc with a soft three-ring corona and a ring of alternating long and short ray ticks; ``halo``, ``ticks`` and ``disc`` stay addressable on the returned group.

    https://docs.manim.community/en/stable/reference/manim.mobject.geometry.arc.Circle.html
    """
    from manim import TAU, CapStyleType, Circle, Line, VGroup

    color = P_YELLOW if color is None else color
    pos = np.array(pos, dtype=float)
    disc = sun_glyph(pos, P_YELLOW).scale(scale)
    radius = disc.width / 2
    halo = VGroup(*[Circle(radius=radius * k, stroke_width=0, fill_color=color, fill_opacity=o).move_to(pos)
                    for k, o in ((1.45, 0.16), (1.95, 0.08), (2.6, 0.04))])
    ring = VGroup(*[Line(pos + radius * 1.25 * np.array([np.cos(a), np.sin(a), 0.0]),
                         pos + radius * (1.55 if i % 2 else 1.8) * np.array([np.cos(a), np.sin(a), 0.0]),
                         color=color, stroke_width=2.4, stroke_opacity=0.8).set_cap_style(CapStyleType.ROUND)
                    for i, a in enumerate(np.linspace(0, TAU, ticks, endpoint=False))])
    sun = VGroup(halo, ring, disc)
    sun.halo, sun.ticks, sun.disc = halo, ring, disc
    return sun


def sun_beams(house, elevation: float, *, per_window: int = 2, reach: float = 4.6, gap: float = 0.5, spread: float = 0.32, hot: bool = False):
    """🌅 Parallel sun rays at ``elevation`` degrees aimed through both windows of a ``house_section``: the sun centre, the rays up to the outer window face, the rays on into the room until they land on the floor of their storey and the floor patch each window lights.

    All rays share one direction, so a steep sun lands close to the window wall and a low one reaches deep into the room; ``reach`` is the sun's distance from the mean hit point, ``spread`` the share of the window height the rays cover. Returns the groups ``out``, ``in`` and ``patches`` plus ``paths`` (start, hit, landing) per ray, ``lands`` and ``hits`` per window and the direction ``dir``.
    """
    from manim import Line, VGroup

    d = np.array([np.cos(np.radians(elevation)), -np.sin(np.radians(elevation)), 0.0])
    floors = (float(house["y_f"]), float(house["level_1"].get_top()[1]))
    hits = [[np.array([window["outer"], window["center"][1] + dy * (window["lintel"] - window["sill"]), 0.0]) for dy in np.linspace(spread, -spread, per_window)]
            for window in house["windows"]]
    sun_c = np.mean([h for row in hits for h in row], axis=0) - d * reach
    out, inner, paths, patches, lands = VGroup(), VGroup(), [], VGroup(), []
    for row, floor in zip(hits, floors):
        row_lands = []
        for hit in row:
            start = hit - d * (float(np.dot(hit - sun_c, d)) - gap)
            land = hit + d * ((floor - hit[1]) / d[1])
            out.add(radiation_ray(start, hit, stroke_width=3.0 if hot else 2.4).set_stroke(opacity=[0.0, 0.9, 0.9]))
            inner.add(radiation_ray(hit, land, stroke_width=2.0).set_stroke(opacity=0.55))
            paths.append([start, hit, land])
            row_lands.append(land)
        lands.append(row_lands)
        lo, hi = min(p[0] for p in row_lands), max(p[0] for p in row_lands)
        patches.add(Line([lo, floor + 0.012, 0], [hi, floor + 0.012, 0], color=P_YELLOW, stroke_width=7, stroke_opacity=0.9),
                    Line([lo, floor + 0.012, 0], [hi, floor + 0.012, 0], color=P_ORANGE if hot else P_YELLOW, stroke_width=15, stroke_opacity=0.2))
    return {"sun_c": sun_c, "dir": d, "out": out, "in": inner, "paths": paths, "patches": patches, "lands": lands, "hits": hits, "floors": floors}


def sun_beams_pulses(beams, run_time: float, *, every: float = 1.6, lead: float = 0.3):
    """💫 Light pulses along every ray path of ``sun_beams`` for ``run_time`` seconds; each pulse starts ``lead`` of the way to the window, where the fading ray is already visible."""
    trimmed = [[start + lead * (hit - start), hit, land] for start, hit, land in beams["paths"]]
    return pulse_flashes(trimmed, P_YELLOW, repeats=max(1, int(run_time / every)), width=5.0)


def sun_beams_stopped(beams, blinds):
    """🛡️ The rays of ``sun_beams`` cut short at the blinds' axes: every ray ends where it meets the lowered ``window_blind`` of its window, so nothing reaches the room."""
    d, k, stops = beams["dir"], 0, []
    from manim import VGroup

    for blind, row in zip(blinds, beams["hits"]):
        blind_x = float(blind["head"].get_center()[0])
        for _ in row:
            start = beams["paths"][k][0]
            stops.append(radiation_ray(start, start + d * ((blind_x - start[0]) / d[0]), stroke_width=2.4).set_stroke(opacity=[0.0, 0.9, 0.9]))
            k += 1
    return VGroup(*stops)


def house_air(house, color=None):
    """🌫️ The interior air of a ``house_section`` as one transparent polygon (floor to roof underside) that a scene tints from ``fill_opacity`` 0 as the house warms or cools; it sits behind everything else.

    https://docs.manim.community/en/stable/reference/manim.mobject.geometry.polygram.Polygon.html
    """
    from manim import DOWN, LEFT, RIGHT, UP, Polygon

    k = float(house["w_width"]) / 3.6
    air = Polygon(house["bottom_left"] + RIGHT * 0.1 * k + UP * 0.02, house["bottom_right"] + LEFT * 0.1 * k + UP * 0.02,
                  house["top_right"] + LEFT * 0.1 * k + DOWN * 0.06 * k, house["roof_peak"] + DOWN * 0.14 * k,
                  house["top_left"] + RIGHT * 0.1 * k + DOWN * 0.06 * k,
                  stroke_width=0, fill_color=P_RED if color is None else color, fill_opacity=0.0)
    return air.set_z_index(-1)


def house_interior(house, color=None):
    """🌡️ The whole interior of a ``house_section`` as one transparent polygon that follows the walls' inner faces and the roof underside up to the ridge, so a tint leaves no dark wedge under the eaves; a scene tints it from ``fill_opacity`` 0 and it sits behind everything else.

    https://docs.manim.community/en/stable/reference/manim.mobject.geometry.polygram.Polygon.html
    """
    from manim import Polygon

    tops, thick = house["roof_wall_tops"], 0.14 * float(house["w_width"]) / 3.6
    ridge = np.array(house["roof_peak"], dtype=float) - np.array([0.0, thick, 0.0])
    air = Polygon([house["x_l"], house["y_f"], 0], tops["left"][1], ridge, tops["right"][0], [house["x_r"], house["y_f"], 0],
                  stroke_width=0, fill_color=P_RED if color is None else color, fill_opacity=0.0)
    return air.set_z_index(-1)


def house_ground(house, *, summer: bool, left: float = -6.8, right: float = 6.8, snow: bool | None = None):
    """🌍 Ground section under a ``house_section``: a soil band with two layer lines below the grade line; winter adds a snow cover outside the footprint and a snow cap on the roof, summer a warm dry soil tint. ``snow`` overrides the season, so ``summer=False, snow=False`` is a neutral grey soil.

    https://www.detail.de/de_en/baukonstruktion
    """
    from manim import Line, Polygon, Rectangle, UP, VGroup

    grade, metre = float(house["floor"].get_bottom()[1]), room_metre(house["storey_height"])
    depth = 0.2
    soil = Rectangle(width=right - left, height=depth, stroke_width=0, fill_color=P_ORANGE if summer else PASTEL_GREY,
                     fill_opacity=0.16 if summer else 0.12).move_to(np.array([(left + right) / 2, grade - depth / 2, 0.0]))
    line = Line([left, grade, 0], [right, grade, 0], color=P_WHITE, stroke_width=2.2, stroke_opacity=0.65)
    layers = VGroup(*[Line([left, grade - d * metre, 0], [right, grade - d * metre, 0], color=PASTEL_GREY, stroke_width=1.1, stroke_opacity=0.4) for d in (0.16, 0.3)])
    group = VGroup(soil, line, layers)
    if not summer if snow is None else snow:
        thick = 0.14 * metre
        for lo, hi in ((left, house["bottom_left"][0] - 0.02), (house["bottom_right"][0] + 0.02, right)):
            xs = np.linspace(lo, hi, max(3, int((hi - lo) / 0.2) + 1))
            crest = [np.array([x, grade + thick * (0.6 + 0.4 * np.sin(2.7 * x)), 0.0]) for x in xs]
            group.add(Polygon(*crest, np.array([hi, grade, 0.0]), np.array([lo, grade, 0.0]), stroke_width=0, fill_color=P_WHITE, fill_opacity=0.8))
        el, peak, er = house["eave_left"], house["roof_peak"], house["eave_right"]
        group.add(Polygon(el, peak, er, er + UP * 0.075, peak + UP * 0.075, el + UP * 0.075, stroke_width=0, fill_color=P_WHITE, fill_opacity=0.9))
    return group.set_z_index(-3)


def heat_haze(house, *, ground: bool = True, roof: bool = True, left: float = -6.4, right: float = -1.6):
    """🔥 Heat haze: thin wavy lines rising over hot ground (between ``left`` and ``right``) and along both roof slopes; the waves follow scene time, so they never restart between plays.

    https://docs.manim.community/en/stable/reference/manim.mobject.mobject.Mobject.html#manim.mobject.mobject.Mobject.add_updater
    """
    from manim import PI, VGroup, VMobject

    clock, lines = [0.0], []
    if ground:
        xs = np.linspace(left, right, 40)
        for i, dy in enumerate((0.22, 0.42)):
            lines.append((np.stack([xs, np.full_like(xs, float(house["floor"].get_bottom()[1]) + dy), np.zeros_like(xs)], axis=1), np.array([0.0, 1.0, 0.0]), 0.035 + 0.01 * i, 2.2))
    if roof:
        for eave, peak in ((house["eave_left"], house["roof_peak"]), (house["eave_right"], house["roof_peak"])):
            along = (peak - eave) / np.linalg.norm(peak - eave)
            normal = np.array([-along[1], along[0], 0.0])
            normal = normal if normal[1] > 0 else -normal
            for dy in (0.16, 0.3):
                lines.append((np.array([eave + (peak - eave) * u for u in np.linspace(0.04, 0.96, 30)]) + normal * dy, normal, 0.03, 2.6))
    group = VGroup(*[VMobject(color=P_ORANGE, stroke_width=1.6, stroke_opacity=0.35) for _ in lines])

    def drift(g, dt):
        clock[0] += dt
        for mob, (base, normal, amp, freq) in zip(g, lines):
            offset = amp * np.sin(2 * PI * (freq * np.linspace(0.0, 1.0, len(base)) - 0.45 * clock[0]))
            mob.set_points_smoothly([p + normal * o for p, o in zip(base, offset)])

    group.add_updater(drift)
    drift(group, 0.0)
    return group


GLAZING_DEPTHS = (0.30, 0.55)
GASKET_DEPTH = 0.09


def sash_at(vertices, depth, along):
    """📐 Point of the sash parallelogram ``vertices`` (outer bottom, inner bottom, inner top, outer top) at ``depth`` across its thickness and ``along`` its height, both as fractions; it follows the sash open and extrapolates beyond 0 and 1."""
    return (vertices[0] * (1 - depth) + vertices[1] * depth) * (1 - along) + (
        vertices[3] * (1 - depth) + vertices[2] * depth) * along


def sash_seal(vertices, spacer_span):
    """🧷 Warm-edge spacers and gaskets between the two panes at the sash's sill and head, mapped onto the sash parallelogram ``vertices`` so they follow it open; ``spacer_span`` is the (start, length) of a spacer along the sash height as fractions.

    https://www.detail.de/de_en/fenster
    """
    from manim import Polygon, VGroup

    start, length = spacer_span
    near, far = GLAZING_DEPTHS
    seal = VGroup()
    for low in (start, 1 - start - length):
        high = low + length
        patches = ((near, far, P_WHITE, 0.9, 1.2), (near - GASKET_DEPTH, near, P_ORANGE, 0.95, 0),
                   (far, far + GASKET_DEPTH, P_ORANGE, 0.95, 0))
        for d0, d1, fill, opacity, stroke in patches:
            seal.add(Polygon(sash_at(vertices, d0, low), sash_at(vertices, d1, low), sash_at(vertices, d1, high),
                             sash_at(vertices, d0, high), stroke_color=P_WHITE, stroke_width=stroke,
                             fill_color=fill, fill_opacity=opacity))
    return seal


def sash_rails(vertices, rail_fraction):
    """🪵 The sash's own head and sill rails as three-chamber profiles with a steel reinforcement, mapped onto the sash parallelogram so they open with it.

    https://www.detail.de/de_en/fenster
    """
    from manim import Polygon, VGroup

    rails = VGroup()
    for low in (0.0, 1.0 - rail_fraction):
        high = low + rail_fraction
        rails.add(Polygon(sash_at(vertices, 0, low), sash_at(vertices, 1, low), sash_at(vertices, 1, high),
                          sash_at(vertices, 0, high), stroke_color=P_WHITE, stroke_width=1.2, fill_color=P_WHITE,
                          fill_opacity=0.2))
        for third in (1 / 3, 2 / 3):
            rails.add(Polygon(sash_at(vertices, third, low), sash_at(vertices, third, high), stroke_color=P_WHITE,
                              stroke_width=1.4, stroke_opacity=0.8))
        rails.add(Polygon(sash_at(vertices, 0.4, low + rail_fraction * 0.25), sash_at(vertices, 0.6, low + rail_fraction * 0.25),
                          sash_at(vertices, 0.6, low + rail_fraction * 0.75), sash_at(vertices, 0.4, low + rail_fraction * 0.75),
                          stroke_color=P_WHITE, stroke_width=1.2, fill_color=P_WHITE, fill_opacity=0.55))
    return rails


def sash_pane(vertices, spacer_span):
    """🫧 The gas-filled cavity between the two panes, bounded by the spacers, mapped onto the sash parallelogram."""
    from manim import Polygon

    start, length = spacer_span
    near, far = GLAZING_DEPTHS
    low, high = start + length, 1 - start - length
    return Polygon(sash_at(vertices, near, low), sash_at(vertices, far, low), sash_at(vertices, far, high),
                   sash_at(vertices, near, high), stroke_width=0, fill_color=P_WHITE, fill_opacity=0.14)


def frame_rails(x_outer, sign, pane, sill, lintel, rail):
    """🏗️ Fixed-frame rails at sill and head cut as three-chamber profiles with a steel reinforcement in the middle chamber.

    https://www.detail.de/de_en/fenster
    """
    from manim import Polygon, VGroup

    point = lambda depth, y: np.array([x_outer + sign * depth, y, 0.0])
    rails = VGroup()
    for bottom in (sill, lintel - rail):
        rails.add(Polygon(point(0, bottom), point(pane, bottom), point(pane, bottom + rail), point(0, bottom + rail),
                          stroke_color=P_WHITE, stroke_width=1.2, fill_color=P_WHITE, fill_opacity=0.2))
        for third in (1 / 3, 2 / 3):
            rails.add(Polygon(point(pane * third, bottom), point(pane * third, bottom + rail), stroke_color=P_WHITE,
                              stroke_width=1.4, stroke_opacity=0.8))
        rails.add(Polygon(point(pane * 0.4, bottom + rail * 0.25), point(pane * 0.6, bottom + rail * 0.25),
                          point(pane * 0.6, bottom + rail * 0.75), point(pane * 0.4, bottom + rail * 0.75),
                          stroke_color=P_WHITE, stroke_width=1.2, fill_color=P_WHITE, fill_opacity=0.55))
    return rails


def window_glyph(x: float, sill: float, lintel: float, *, depth: float = 0.42, color=P_CYAN,
                 wall: float = 0.18, inward: float = 1.0):
    """🪟 Casement in wall section spanning the full wall thickness from outer to inner face: sill/head rails, double glazing, outer drip sill and inner sill board.

    ``x`` is the wall centreline; the frame fills the whole wall depth and the sash opens inward. The sash stays a three-part
    ``VGroup`` (frame, glazing, spacers and gaskets, chambered sash rails, gas cavity) so ``open_window`` can morph it; the chambered fixed-frame
    ``rails`` stay put. A building section shows glass as parallel
    vertical cuts — not an elevation muntin across the pane.
    https://www.detail.de/de_en/fenster
    """
    from manim import Line, Polygon, VGroup

    if lintel <= sill or depth <= 0 or wall <= 0 or inward == 0:
        raise ValueError("A window needs positive height, depth, wall and an inward direction")
    sign = 1.0 if inward > 0 else -1.0
    height = lintel - sill
    pane = wall
    reveal_height = height * 0.07
    outer_x = x - sign * wall / 2
    hinge_x = outer_x
    rail = min(0.05, height * 0.07)
    inset = rail
    vertices = [np.array([hinge_x, sill + inset, 0.0]), np.array([hinge_x + sign * pane, sill + inset, 0.0]),
                np.array([hinge_x + sign * pane, lintel - inset, 0.0]), np.array([hinge_x, lintel - inset, 0.0])]
    frame = Polygon(*vertices, color=color, stroke_width=2.2, fill_color=color, fill_opacity=0.18)
    mid = (sill + lintel) / 2
    g0 = hinge_x + sign * pane * 0.30
    g1 = hinge_x + sign * pane * 0.55
    glazing = VGroup(
        Line([g0, sill + inset + rail * 0.35, 0], [g0, lintel - inset - rail * 0.35, 0], color=color, stroke_width=1.9),
        Line([g1, sill + inset + rail * 0.35, 0], [g1, lintel - inset - rail * 0.35, 0], color=color, stroke_width=1.9),
    )
    rail_fraction = rail / (height - 2 * inset)
    spacer_span = (rail_fraction * 0.35, rail_fraction * 0.8)
    sash = VGroup(frame, glazing, sash_seal(vertices, spacer_span), sash_rails(vertices, rail_fraction),
                  sash_pane(vertices, spacer_span))
    rails = frame_rails(outer_x, sign, pane, sill, lintel, rail)
    reveal = VGroup(*[_section_material(wall, reveal_height, [x, y, 0])
                      for y in (sill - reveal_height / 2, lintel + reveal_height / 2)])
    joinery = VGroup(
        Line([outer_x, sill, 0], [outer_x + sign * pane, sill, 0], color=P_WHITE, stroke_width=2.6),
        Line([outer_x, sill + rail, 0], [outer_x + sign * pane, sill + rail, 0], color=P_WHITE, stroke_width=2.0),
        Line([outer_x, lintel, 0], [outer_x + sign * pane, lintel, 0], color=P_WHITE, stroke_width=2.6),
        Line([outer_x, lintel - rail, 0], [outer_x + sign * pane, lintel - rail, 0], color=P_WHITE, stroke_width=2.0),
        Line([outer_x, sill, 0], [outer_x, lintel, 0], color=P_WHITE, stroke_width=2.0),
        Line([outer_x + sign * pane, sill, 0], [outer_x + sign * pane, lintel, 0], color=color, stroke_width=1.6),
    )
    reference = Polygon(*vertices, stroke_width=0, fill_opacity=0)
    inner_x, board, plate = outer_x + sign * wall, min(wall * 0.5, 0.14), min(0.03, height * 0.05)
    sill_style = dict(stroke_color=P_WHITE, stroke_width=1.6, fill_color=P_WHITE, fill_opacity=0.25)
    sills = VGroup(
        Polygon([inner_x - sign * pane * 0.3, sill, 0], [inner_x + sign * board, sill, 0],
                [inner_x + sign * board, sill + plate, 0], [inner_x - sign * pane * 0.3, sill + plate, 0], **sill_style),
        Polygon([outer_x, sill, 0], [outer_x - sign * board, sill - plate * 0.4, 0],
                [outer_x - sign * board, sill - plate * 1.2, 0], [outer_x, sill - plate * 1.2, 0], **sill_style),
    )
    group = VGroup(reveal, sash, joinery, reference, rails, sills)
    return {"x": x, "sill": sill, "lintel": lintel, "center": np.array([hinge_x + sign * pane / 2, mid, 0.0]),
            "hinge": np.array([hinge_x, mid, 0.0]), "outer": outer_x, "sash": sash, "reveal": reveal,
            "joinery": joinery, "depth": depth, "wall": wall, "inward": sign, "projection": "oblique",
            "reference": reference, "projection_ratio": depth / pane, "rails": rails, "sills": sills, "spacer_span": spacer_span, "rail_fraction": rail_fraction,
            "group": group}


def emphasize_casement(window, *, color=None, joinery_color=None):
    """🪵 Stronger sash, glazing and outer-leaf joinery so overview-scale houses still read as casements."""
    color = color or window["sash"][0].get_stroke_color()
    joinery_color = color if joinery_color is None else joinery_color
    thin = float(window["wall"]) < 0.22
    sash_w, glass_w, join_w = (3.4, 2.6, 3.2) if thin else (2.8, 2.2, 2.8)
    fill = 0.30 if thin else 0.24
    window["sash"][0].set_stroke(width=max(sash_w, float(window["sash"][0].get_stroke_width())), color=color)
    window["sash"][0].set_fill(color, opacity=max(fill, float(window["sash"][0].get_fill_opacity())))
    for pane in window["sash"][1]:
        pane.set_stroke(width=max(glass_w, float(pane.get_stroke_width()) + 0.3), color=color)
    for line in window["joinery"]:
        line.set_stroke(width=max(join_w, float(line.get_stroke_width()) + 0.4), color=joinery_color)
    window["joinery"][-1].set_stroke(color=color, width=join_w)
    window["group"].set_z_index(max(4, float(getattr(window["group"], "z_index", 0) or 0)))
    return window


def detail_house_windows(house, *, color=None):
    """🪟 Re-emphasize every outer-leaf casement on a ``house_section`` (heating / cooling overview)."""
    color = P_CYAN if color is None else color
    for window in house["windows"]:
        emphasize_casement(window, color=color)
    house["window_group"].set_z_index(4)
    return house


def window_opening(window, *, fraction: float = 1.0, tilt: bool = False):
    """🔓 Project a casement or bottom-hinged sash from its transformed closed reference."""
    from manim import Line, Polygon, VGroup

    if not 0 <= fraction <= 1:
        raise ValueError("Window opening fraction must be between zero and one")
    sash = window["sash"]
    bottom, near_bottom, near_top, top = window["reference"].get_vertices()[:4]
    across = (near_bottom - bottom) * window["projection_ratio"] * (0.55 if tilt else 0.92) * fraction
    height = top - bottom
    if tilt:
        span = max(fraction, 0.4)
        lean = across * (0.55 / max(fraction, 1e-6)) * span
        drop = height * 0.12 * span
        vertices = [bottom, near_bottom, near_top + lean - drop, top + lean - drop]
    else:
        edge = near_bottom - bottom
        vertices = [bottom, bottom + edge * (1 - fraction) + across + height * 0.12 * fraction,
                    top + edge * (1 - fraction) + across - height * 0.12 * fraction, top]
    stroke = max(2.4, float(sash[0].get_stroke_width()))
    fill = sash[0].get_fill_color()
    opacity = min(0.22, max(0.12, float(sash[0].get_fill_opacity())))
    frame = Polygon(*vertices, color=sash[0].get_stroke_color(), stroke_width=stroke,
                    fill_color=fill, fill_opacity=opacity)
    glass_color = sash[1][0].get_stroke_color() if hasattr(sash[1], "__getitem__") else sash[1].get_stroke_color()
    glass_w = 1.9
    if hasattr(sash[1], "__getitem__"):
        glass_w = max(1.7, float(sash[1][0].get_stroke_width()))
    else:
        glass_w = max(1.7, float(sash[1].get_stroke_width()))
    start = window["spacer_span"][0]

    def glass_at(t: float):
        return Line(sash_at(vertices, t, start), sash_at(vertices, t, 1 - start),
                    color=glass_color, stroke_width=glass_w)
    glazing = VGroup(glass_at(0.30), glass_at(0.55))
    return VGroup(frame, glazing, sash_seal(vertices, window["spacer_span"]), sash_rails(vertices, window["rail_fraction"]),
                  sash_pane(vertices, window["spacer_span"]))


def pose_animation(mobject, target, **kwargs):
    """🎚 Same-identity pose change: ``mobject`` interpolates its points and style in place into an equally structured ``target`` (no identity swap, nothing enters or leaves the scene); ``animation.pose_target`` is the exact end pose. https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html"""
    from manim import UpdateFromAlphaFunc

    goal, start = target.copy(), mobject.copy()
    mobject.align_data(goal)
    start.align_data(goal)
    animation = UpdateFromAlphaFunc(mobject, lambda m, alpha: m.interpolate(start, goal, alpha), **kwargs)
    animation.pose_target = goal
    return animation


def open_window(window, *, run_time: float = 0.9, fraction: float = 1.0, tilt: bool = False,
                close: bool = False):
    """🚪 Animate a projected window without losing its section's current transform."""
    return pose_animation(window["sash"], window_opening(window, fraction=0 if close else fraction, tilt=tilt), run_time=run_time)


def fade_through(animation, near: float | None = None):
    """🌗 Text exchange without two readings on top of each other: the given ``Transform`` or morph-stage transition between labels keeps its path and timing, but the old text is gone by the middle and the new one appears only after it, so neither stacked digits nor a label crossing a wall or slab on its way is ever seen. ``near`` is the share of the way at each end where the text shows, for a path that crosses other labels.

    https://m3.material.io/styles/motion/transitions/transition-patterns
    """
    step = animation.interpolate_mobject

    def dim(mobject, level):
        for part in mobject.get_family():
            for name in ("fill_rgbas", "stroke_rgbas", "background_stroke_rgbas"):
                rgbas = np.array(getattr(part, name, ()), dtype=float)
                if rgbas.size:
                    rgbas[:, 3] = level * (rgbas[:, 3] if len(part.points) else 1.0)
                    setattr(part, name, rgbas)

    def interpolate_mobject(alpha):
        step(alpha)
        if hasattr(animation, "out") and hasattr(animation, "into"):
            for copy, own in ((animation.out, 1.0 - alpha), (animation.into, alpha)):
                dim(copy, float(np.clip((1.0 - (1.0 - own) / (near or 0.5)) / max(own, 1e-6), 0.0, 1.0)))
        else:
            dim(animation.mobject, float(np.clip(1.0 - min(way := float(animation.rate_func(alpha)), 1.0 - way) / (near or 0.3125), 0.0, 1.0)))

    animation.interpolate_mobject = interpolate_mobject
    return animation


def slide_animation(group, delta, **kwargs):
    """↔️ Move ``group`` by ``delta`` with a smooth ease while the staffage clips inside it keep playing — a plain ``.animate.shift`` would copy the running clips. The group may also hold unadded paths a stream follows; they travel with it. https://docs.manim.community/en/stable/reference/manim.animation.updaters.update.UpdateFromAlphaFunc.html"""
    from manim import UpdateFromAlphaFunc, linear, smooth

    done = {"alpha": 0.0}

    def step(mobject, alpha):
        eased = smooth(alpha)
        mobject.shift(np.asarray(delta, dtype=float) * (eased - done["alpha"]))
        done["alpha"] = eased

    return UpdateFromAlphaFunc(group, step, rate_func=kwargs.pop("rate_func", linear), **kwargs)


def house_section(center=None, scale: float = 1.0):
    """🏠 Two storeys of solid section material at a shared architectural scale."""
    from manim import ORIGIN, Polygon, VGroup

    center = np.array(ORIGIN if center is None else center, dtype=float)
    s = scale
    w_width, w_height = 3.6 * s, 2.4 * s
    t, deck = _ARCHITECTURE_DIMENSIONS["house_wall"] * s, 0.1 * s
    cx, cy = center[:2]
    x_l, x_r, y_f, y_c = cx - w_width / 2, cx + w_width / 2, cy - w_height / 2, cy + w_height / 2
    bottom_left, bottom_right = np.array([x_l, y_f, 0]), np.array([x_r, y_f, 0])
    top_left, top_right = np.array([x_l, y_c, 0]), np.array([x_r, y_c, 0])
    roof_peak = np.array([cx, y_c + 1.1 * s, 0])
    floor = _section_material(w_width, 0.12 * s, [cx, y_f - 0.06 * s, 0])
    ground = VGroup()
    level_1 = _section_material(w_width - 2 * t, deck, [cx, cy, 0])
    window_height = 0.55 * s
    openings = [(y_f + f * w_height - window_height / 2, y_f + f * w_height + window_height / 2)
                for f in (0.25, 0.75)]
    spans = [(y_f, openings[0][0]), (openings[0][1], openings[1][0]), (openings[1][1], y_c)]
    left = VGroup(*[_section_material(t, b - a, [x_l + t / 2, (a + b) / 2, 0]) for a, b in spans])
    roof_slope = 1.1 * s / (w_width / 2 + 0.26 * s)
    roof_wall_outer_top = y_c + roof_slope * 0.26 * s - 0.14 * s
    roof_wall_top = roof_wall_outer_top + roof_slope * t
    left[-1].become(section_material(Polygon(
        [x_l, spans[-1][0], 0], [x_l + t, spans[-1][0], 0],
        [x_l + t, roof_wall_top, 0], [x_l, roof_wall_outer_top, 0],
    )))
    wall_right = section_material(Polygon([x_r - t, y_f, 0], [x_r, y_f, 0], [x_r, roof_wall_outer_top, 0],
                         [x_r - t, roof_wall_top, 0]))
    walls = VGroup(left, wall_right, level_1)
    eave_l, eave_r = np.array([x_l - 0.26 * s, y_c, 0]), np.array([x_r + 0.26 * s, y_c, 0])
    drop = np.array([0, -0.14 * s, 0])
    roof = VGroup(section_material(Polygon(
        eave_l, roof_peak, eave_r, eave_r + drop, roof_peak + drop, eave_l + drop,
    )))
    windows = []
    for a, b in openings:
        win = window_glyph(x_l + t / 2, a, b, depth=0.85 * (b - a), wall=t, inward=1, color=P_CYAN)
        emphasize_casement(win, color=P_CYAN)
        windows.append(win)
    window_group = VGroup(*[window["group"] for window in windows])
    window_group.set_z_index(4)
    material = section_assembly(floor, walls, roof, *(window["reveal"] for window in windows))
    floor_bottom = float(floor.get_bottom()[1])
    # Exterior silhouette of the white fills: walls → roof underside → eave ends → ridge.
    outer = [
        np.array([x_l, floor_bottom, 0.0]),
        np.array([x_l, roof_wall_outer_top, 0.0]),
        eave_l + drop,
        eave_l.copy(),
        roof_peak.copy(),
        eave_r.copy(),
        eave_r + drop,
        np.array([x_r, roof_wall_outer_top, 0.0]),
        np.array([x_r, floor_bottom, 0.0]),
    ]
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    construction = VGroup(
        construction_layers(box(floor), FLOOR_LAYERS, "top"), construction_layers(box(level_1), FLOOR_LAYERS, "top"),
        roof_layers([eave_l, roof_peak, eave_r], drop, ROOF_LAYERS),
        wall_polygon_layers(x_r - t, x_r, y_f, roof_wall_top, roof_wall_outer_top, WALL_LAYERS),
        wall_polygon_layers(x_l + t, x_l, spans[-1][0], roof_wall_top, roof_wall_outer_top, WALL_LAYERS),
        *[construction_layers(box(piece), WALL_LAYERS, "right") for piece in list(left)[:-1]])
    return {"material": material, "center": center, "floor": floor, "ground": ground, "walls": walls, "roof": roof,
            "construction": construction,
            "windows": windows, "window_group": window_group, "level_1": level_1, "wall_right": wall_right,
            "bottom_left": bottom_left, "bottom_right": bottom_right, "top_left": top_left, "top_right": top_right,
            "roof_peak": roof_peak, "eave_left": eave_l, "eave_right": eave_r, "outer": outer,
            "w_width": w_width, "w_height": w_height,
            "x_l": x_l + t, "x_r": x_r - t, "y_f": y_f, "y_c": y_c, "w": w_width - 2 * t,
            "h": w_height, "wall": t, "roof_wall_top": roof_wall_top,
            "roof_wall_outer_top": roof_wall_outer_top,
            "roof_wall_tops": {"left": [np.array([x_l, roof_wall_outer_top, 0]), np.array([x_l + t, roof_wall_top, 0])],
                               "right": [np.array([x_r - t, roof_wall_top, 0]), np.array([x_r, roof_wall_outer_top, 0])]},
            "storey_height": _ARCHITECTURE_DIMENSIONS["storey_height"] * s,
            "group": VGroup(material, window_group, construction)}


def envelope_points(house, off: float = 0.03, *, floor: bool = False):
    """🧥 Corner points of the thermal-envelope outline of a ``house_section``, each ``off`` outside the drawn material — outer wall faces, roof underside, eave ends and the roof's top surface to the ridge; ``floor`` closes it under the floor slab.

    https://www.detail.de/de_en/baukonstruktion
    """
    bl, br, peak, el, er = house["bottom_left"], house["bottom_right"], house["roof_peak"], house["eave_left"], house["eave_right"]
    thick, cx = 0.14 * house["w_width"] / 3.6, float(peak[0])
    slope = (float(peak[1]) - float(el[1])) / abs(float(el[0]) - cx)
    rise = off * (1 + slope ** 2) ** 0.5
    low = float(house["floor"].get_bottom()[1]) - off if floor else float(bl[1])

    def under(x):
        return float(el[1]) - thick + slope * (abs(float(el[0]) - cx) - abs(x - cx))

    def side(sign):
        wall = float(bl[0] if sign < 0 else br[0]) + sign * off
        eave = float(el[0] if sign < 0 else er[0]) + sign * off
        return [np.array([wall, low, 0.0]), np.array([wall, under(wall), 0.0]),
                np.array([eave, float(el[1]) - thick - off, 0.0]), np.array([eave, float(el[1]) - slope * off + rise, 0.0])]

    return [*side(-1), np.array([cx, float(peak[1]) + rise, 0.0]), *side(1)[::-1]]


def room_section(center, *, w: float = 5.0, h: float = 2.5, wall: float = 0.2, slab: float = 0.26,
                 window=(0.30, 0.88), window_side: str = "left", ceiling: float | None = None):
    """🏛️ Solid room section with optional apertures in either exterior wall; ``slab`` is the floor thickness and ``ceiling`` (default the same) the roof or ceiling slab."""
    from manim import Rectangle, VGroup

    ceiling = slab if ceiling is None else ceiling
    if min(w, h, wall, slab, ceiling) <= 0 or not 0 < window[0] < window[1] < 1:
        raise ValueError("Section dimensions and the window interval must be positive")
    if window_side not in {"left", "right", "both", "none"}:
        raise ValueError("Unknown window side")
    cx, cy = float(center[0]), float(center[1])
    x_l, x_r, y_f, y_c = cx - w / 2, cx + w / 2, cy - h / 2, cy + h / 2
    floor = _section_material(w + 2 * wall, slab, [cx, y_f - slab / 2, 0])
    ceiling_slab = _section_material(w + 2 * wall, ceiling, [cx, y_c + ceiling / 2, 0])
    lo, hi = y_f + window[0] * h, y_f + window[1] * h
    gx, rx = x_l - wall / 2, x_r + wall / 2
    wall_lo = _section_material(wall, lo - y_f, [gx, (y_f + lo) / 2, 0])
    wall_hi = _section_material(wall, y_c - hi, [gx, (hi + y_c) / 2, 0])
    wall_l = VGroup(wall_lo, wall_hi) if window_side in {"left", "both"} else _section_material(wall, h, [gx, cy, 0])
    wall_r = VGroup(*[_section_material(wall, b - a, [rx, (a + b) / 2, 0]) for a, b in ((y_f, lo), (hi, y_c))]) if window_side in {"right", "both"} else _section_material(wall, h, [rx, cy, 0])
    depth = 0.85 * (hi - lo)
    windows = []
    if window_side in {"left", "both"}:
        left_win = emphasize_casement(window_glyph(gx, lo, hi, depth=depth, wall=wall, inward=1, color=P_CYAN), color=P_CYAN)
        windows.append(left_win)
        glass = left_win["group"]
    else:
        glass = Rectangle(width=0.035, height=hi - lo, color=P_CYAN, stroke_width=1.5,
                          fill_color=P_CYAN, fill_opacity=0.35).move_to([gx, (lo + hi) / 2, 0])
        glass.set_opacity(0)
    right_glass = None
    if window_side in {"right", "both"}:
        right_win = emphasize_casement(window_glyph(rx, lo, hi, depth=depth, wall=wall, inward=-1, color=P_CYAN), color=P_CYAN)
        windows.append(right_win)
        right_glass = right_win["group"]
    air = Rectangle(width=w, height=h, stroke_width=0, fill_color=P_RED, fill_opacity=0).move_to([cx, cy, 0])
    shell = section_assembly(floor, ceiling_slab, wall_l, wall_r)
    box = lambda m: (m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1])
    construction = VGroup(construction_layers(box(floor), FLOOR_LAYERS, "top"), construction_layers(box(ceiling_slab), ROOF_LAYERS, "bottom"))
    for side, inner in ((wall_l, "right"), (wall_r, "left")):
        for piece in (side if side.submobjects else [side]):
            construction.add(construction_layers(box(piece), WALL_LAYERS, inner))
    glazing = VGroup(glass, *([right_glass] if right_glass is not None else []))
    return {"floor": floor, "ceiling": ceiling_slab, "wall_lo": wall_lo, "wall_hi": wall_hi, "wall_l": wall_l,
            "wall_r": wall_r, "glass": glass, "right_glass": right_glass, "windows": windows, "air": air, "shell": shell,
            "construction": construction, "group": VGroup(air, shell, glazing, construction), "x_l": x_l, "x_r": x_r, "y_f": y_f, "y_c": y_c,
            "win_lo": lo, "win_hi": hi, "glass_x": gx, "right_glass_x": rx, "window_side": window_side,
            "center": np.array([cx, cy, 0]), "w": w, "h": h, "wall": wall, "slab": slab, "ceiling_t": ceiling}


ROOM_WALL_M, ROOM_FLOOR_M, ROOM_CEILING_M = 0.36, 0.30, 0.42
WALL_LAYERS = (("plaster", 0.04), ("masonry", 0.48), ("insulation", 0.42), ("render", 0.06))
FLOOR_LAYERS = (("finish", 0.08), ("screed", 0.20), ("insulation", 0.10), ("concrete", 0.62))
ROOF_LAYERS = (("plaster", 0.05), ("concrete", 0.48), ("insulation", 0.43), ("membrane", 0.04))
PARTITION_LAYERS = (("plaster", 0.09), ("masonry", 0.82), ("plaster", 0.09))
ROOM_CLEAR_M = (6.2, 2.5)
ROOM_OCCUPANTS = (
    ("ventilation-need-reader-reclined", 1.35, False, (0.02, 1.13), False),
    ("ventilation-need-reader-upright", 3.0, False, (0.167, 1.12), False),
    ("ventilation-need-talker", 4.1, False, (0.089, 1.51), False),
    ("shared-person-neutral", 4.9, True, (0.093, 1.54), True),
)


MIN_LAYER_LINE = 0.012


def layer_line(start, end):
    """➖ One thin layer boundary of a built-up section."""
    from manim import Line

    line = Line([*np.asarray(start, dtype=float)[:2], 0], [*np.asarray(end, dtype=float)[:2], 0], color=P_DEEP_DARK,
                stroke_width=1.1, stroke_opacity=0.7)
    line._construction = True
    return line


def construction_layers(bounds, layers, inner: str):
    """🧱 The layer boundaries of a built-up section inside the rectangle ``bounds`` = (x0, x1, y0, y1) as thin lines only, no hatching.

    ``layers`` run from the inner face outward as (kind, share of the thickness); ``inner`` names the inner face ("left", "right", "top" or "bottom"). A boundary closer than ``MIN_LAYER_LINE`` to a face is left out so thin parts stay quiet.
    https://www.detail.de/de_en/baukonstruktion
    """
    from manim import VGroup

    x0, x1, y0, y1 = bounds
    stacked_in_y = inner in ("top", "bottom")
    low, high = (y0, y1) if stacked_in_y else (x0, x1)
    total = high - low
    forward = inner in ("left", "bottom")
    drawing, share = VGroup(), 0.0
    for _, part in layers[:-1]:
        share += part
        at = low + share * total if forward else high - share * total
        if min(at - low, high - at) < MIN_LAYER_LINE:
            continue
        drawing.add(layer_line((x0, at), (x1, at)) if stacked_in_y else layer_line((at, y0), (at, y1)))
    return drawing.set_z_index(5)


def wall_polygon_layers(x_inner, x_outer, y_bottom, top_inner, top_outer, layers):
    """🧱 Layer lines of a wall whose top is cut by the roof: vertical lines from ``y_bottom`` up to the sloped top, which runs from ``top_inner`` at the inner face to ``top_outer`` at the outer face."""
    from manim import VGroup

    drawing, share = VGroup(), 0.0
    thickness = abs(x_outer - x_inner)
    for _, part in layers[:-1]:
        share += part
        if min(share * thickness, (1 - share) * thickness) < MIN_LAYER_LINE:
            continue
        x = x_inner + (x_outer - x_inner) * share
        drawing.add(layer_line((x, y_bottom), (x, top_inner + (top_outer - top_inner) * share)))
    return drawing.set_z_index(5)


def roof_layers(path, drop, layers):
    """🧱 Layer lines of a pitched roof band: ``path`` is its upper polyline, ``drop`` the vertical thickness vector pointing to the underside; layers run from the underside upward."""
    from manim import VGroup, VMobject

    drawing, share = VGroup(), 0.0
    for _, part in layers[:-1]:
        share += part
        offset = np.asarray(drop, dtype=float) * (1 - share)
        if min(np.linalg.norm(offset), np.linalg.norm(np.asarray(drop) * share)) < MIN_LAYER_LINE:
            continue
        line = VMobject(color=P_DEEP_DARK, stroke_width=1.1, stroke_opacity=0.7).set_points_as_corners([np.asarray(p, dtype=float) + offset for p in path])
        line._construction = True
        drawing.add(line)
    return drawing.set_z_index(5)


LAYER_TEXTURE_COURSE_M = {"masonry": 0.075, "block": 0.125}
LAYER_TEXTURE_FIBRE_M = 0.06


def layer_texture(kind: str, bounds, per_metre: float, color):
    """🧱 How one material of a wall build-up is drawn in section at its real size: ``masonry`` and ``block`` show their horizontal mortar joints at the course height of a brick (7.5 cm) or a sand-lime block (12.5 cm), ``insulation`` its mineral-wool fibre as a zigzag with a 6 cm pitch, plaster and render stay plain; ``bounds`` = (x0, x1, y0, y1) of the layer and ``per_metre`` the drawing's units per metre.

    https://www.detail.de/de_en/baukonstruktion
    """
    from manim import Line, VGroup, VMobject

    x0, x1, y0, y1 = bounds
    ink = dict(color=color, stroke_opacity=0.6)
    drawing = VGroup()
    if kind in LAYER_TEXTURE_COURSE_M:
        course = LAYER_TEXTURE_COURSE_M[kind] * per_metre
        y = y1 - course
        while y > y0 + 1e-6:
            drawing.add(Line([x0, y, 0], [x1, y, 0], stroke_width=1.4, **ink))
            y -= course
    elif kind == "insulation":
        pitch = LAYER_TEXTURE_FIBRE_M * per_metre
        ys = np.arange(y0, y1 + pitch / 2, pitch)
        points = [[(x0 + 0.2 * (x1 - x0)) if i % 2 else (x1 - 0.2 * (x1 - x0)), float(min(y, y1)), 0] for i, y in enumerate(ys)]
        if len(points) > 1:
            drawing.add(VMobject(stroke_width=1.4, **ink).set_points_as_corners([np.array(q) for q in points]))
    return drawing


def section_layers(pieces, layers, inner: str):
    """🧱 Layer lines for each cut piece in ``pieces`` (rectangles) of one construction, read from the piece's own bounds."""
    from manim import VGroup

    return VGroup(*[construction_layers((m.get_left()[0], m.get_right()[0], m.get_bottom()[1], m.get_top()[1]), layers, inner) for m in pieces])


def real_room_section(center, *, w, h, wall=None, slab=None, **kwargs):
    """🏠 ``room_section`` whose walls and slabs default to their real thicknesses at the room's metre (``h`` is the clear height); an explicit ``wall`` or ``slab`` keeps a deliberately heavy part."""
    metre = h / ROOM_CLEAR_M[1]
    return room_section(center, w=w, h=h, wall=ROOM_WALL_M * metre if wall is None else wall,
                        slab=ROOM_FLOOR_M * metre if slab is None else slab, **kwargs)


def outline_metre(height: float) -> float:
    """📏 Manim units per real metre of a closed room whose outline, floor and ceiling slabs included, is ``height`` high — the metre every figure inside it must use."""
    return height / (ROOM_CLEAR_M[1] + ROOM_FLOOR_M + ROOM_CEILING_M)


def outline_floor_y(center_y: float, height: float) -> float:
    """🧱 Top of the floor slab of a closed room with outline ``height`` centred on ``center_y`` — where feet stand."""
    return center_y - height / 2 + ROOM_FLOOR_M * outline_metre(height)


def room_shell(center, clear_w, clear_h, *, wall, slab, ceiling=None, window_side="none", window_y=None, window_h=1.0,
               layered: bool = True):
    """🏠 Closed room material around the clear interior ``center``, ``clear_w`` × ``clear_h``, with real wall, floor and ceiling thicknesses and declared openings."""
    from manim import VGroup

    floor_y = float(center[1]) - clear_h / 2
    mid = float(center[1]) if window_y is None else window_y
    opening = (0.30, 0.88) if window_side == "none" else ((mid - window_h / 2 - floor_y) / clear_h, (mid + window_h / 2 - floor_y) / clear_h)
    section = room_section(center, w=clear_w, h=clear_h, wall=wall, slab=slab, ceiling=ceiling, window=opening, window_side=window_side)
    body = VGroup(section["ceiling"], *[m for m in section["shell"] if m is not section["floor"] and m is not section["ceiling"]])
    shell = section_material(VGroup(body, section["floor"]))
    if layered:
        body.add(section["construction"])
    return shell


def room_occupants(floor_y: float, left_x: float, metre: float, *, rate: float = 1.0):
    """🫂 Four occupants doing something plausible in a ``ROOM_CLEAR_M`` room — two women reading seated, two men talking to each other — placed in metres from the left wall's inner face and clear of both open windows; returns the figures, their x positions and their mouths as (point, facing).

    @see ../../../../🧍️staffage/🗂️catalog/👤️humans — the seated-reader and standing-adult assets
    """
    from manim import VGroup

    figures, xs, mouths = [], [], []
    for cast, x_m, mirror, (mx, my), moving in ROOM_OCCUPANTS:
        x = left_x + x_m * metre
        anchor = np.array([x, floor_y, 0.0])
        figures.append(staffage_motion(cast, unit=metre, anchor=anchor, rate=rate, mirror=mirror) if moving
                       else staffage(cast, unit=metre, anchor=anchor, mirror=mirror))
        xs.append(x)
        mouths.append((np.array([x + (-1 if mirror else 1) * mx * metre, floor_y + my * metre, 0.0]), -1.0 if mirror else 1.0))
    return {"group": VGroup(*figures), "xs": xs, "mouths": mouths}


def breath_paths(mouths, metre: float):
    """🫁 One exhale path per mouth, leaving the way the face points."""
    return [smooth_path([m + np.array([d * k * metre, rise * metre, 0.0]) for k, rise in ((0.0, 0.0), (0.22, 0.02), (0.5, 0.07), (0.8, 0.16))])
            for m, d in mouths]


def furnish(cast: str, metre: float, floor_y: float, *, left: float | None = None, right: float | None = None,
            mirror: bool = False, rate: float | None = None):
    """🛋️ Staffage ``cast`` at the room's ``metre`` standing on ``floor_y`` with its drawn left (``left``) or right (``right``) edge on that x — pieces are placed by their real bounds, so furniture touches a wall or a neighbour exactly; ``rate`` plays its clip.

    @see ../../../../🧍️staffage/🗂️catalog — furniture, appliances and humans
    """
    probe = staffage(cast, unit=metre, anchor=np.array([0.0, floor_y, 0.0]), mirror=mirror)
    x = left - float(probe.get_left()[0]) if left is not None else right - float(probe.get_right()[0])
    anchor = np.array([x, floor_y, 0.0])
    return staffage(cast, unit=metre, anchor=anchor, mirror=mirror) if rate is None else staffage_motion(cast, unit=metre, anchor=anchor, rate=rate, mirror=mirror)


def footprint(piece):
    """📐 Keep-out box ``(x0, x1, top)`` of a placed staffage piece — what flow paths and labels must clear."""
    return float(piece.get_left()[0]), float(piece.get_right()[0]), float(piece.get_top()[1])


HOUSE_OCCUPANTS = (("heating-internal-gains-office-worker", 0.0, False), ("ventilation-need-reader-upright", 1.0, True))


HOUSE_OCCUPANTS_SUMMER = (("cooling-internal-gains-seated-worker", 0.0, False), ("ventilation-need-reader-upright", 1.0, True))


def furnish_house(house, *, inset_m: float = 0.1, gap_m: float = 1.3, occupants=HOUSE_OCCUPANTS, rate: float | None = None):
    """🏠 Occupants of a ``house_section`` at its own metre: an office worker at a desk on the ground floor and a reader on a chair upstairs (or the ``occupants`` given as (cast, level, mirror), e.g. ``HOUSE_OCCUPANTS_SUMMER`` in the warm summer environment), against the right wall and clear of the left-wall windows; returns the pieces and their keep-out boxes. ``rate`` plays each piece's clip (typing, breathing) through scene time; without it the pieces are still.

    @see ./🧍️staffage/🔣️.json — the casts
    """
    from manim import VGroup

    metre = room_metre(house["storey_height"])
    edge = house["x_r"] - inset_m * metre
    floors = (house["y_f"], float(house["level_1"].get_top()[1]))
    pieces = [furnish(cast, metre, floor, right=edge - level * gap_m * metre, mirror=mirror, rate=rate)
              for (cast, level, mirror), floor in zip(occupants, floors)]
    return {"group": VGroup(*pieces), "pieces": pieces, "boxes": [footprint(piece) for piece in pieces]}
#endregion


#region Everyday objects
def sun_glyph(pos, color=P_YELLOW):
    """🌞 A quiet solid solar disc for architectural environmental drawings."""
    from manim import VGroup

    return VGroup(icon_glyph("sun", color=color, width=1.4)).move_to(pos)


def moon_glyph(pos, color=P_WHITE):
    """🌒 One crescent contour, transparent around its concave edge."""
    from manim import VGroup

    return VGroup(icon_glyph("moon", color=color, width=0.48)).move_to(pos)


def _filled_outline(outline, color, height):
    """🫟 Draw one connected opaque filled shape from a diagram icon outline."""
    from manim import VMobject

    point = lambda xy: np.array([xy[0] * height, xy[1] * height, 0.0])
    body = VMobject(stroke_width=0, fill_color=color, fill_opacity=1)
    body.start_new_path(point(outline["start"]))
    for segment in outline["segments"]:
        if len(segment) == 1:
            body.add_line_to(point(segment[0]))
        else:
            body.add_cubic_bezier_curve_to(*[point(xy) for xy in segment])
    body.close_path()
    return body


def icon_glyph(kind: str, *, color=P_WHITE, width: float = 0.65):
    """🔣 Draw one closed diagram icon (sun, moon, flame, microbe or factory) as a single filled contour.

    @see ./🔣️icons/🔣️.json — the icon outlines
    """
    outline = _filled_outline(_ICONS[kind], color, 1)
    return outline.scale(width / outline.width).move_to([0, 0, 0])


def cloud_glyph(content, *, pad=(0.42, 0.36), color=P_WHITE):
    """📋 Architectural annotation frame sized to its typeset contents."""
    return window_frame(content.width + 2 * pad[0], content.height + 2 * pad[1],
                        color=color, glass=True).move_to(content)


def weather_cloud(center=None, *, width: float = 1.2, color=P_WHITE, fill_opacity: float = 0.92):
    """☁️ Puffy sky cloud from overlapping discs — the weather glyph, not the annotation ``cloud_glyph`` frame.

    Use this over a sun or in a sky band. ``cloud_glyph`` is the rounded label plate for callouts.
    """
    from manim import Circle, VGroup

    c = np.zeros(3) if center is None else np.asarray(center, dtype=float)
    s = width / 1.2
    bumps = (
        (0.00, -0.04, 0.34),
        (-0.30, 0.00, 0.28),
        (0.30, 0.00, 0.28),
        (-0.14, 0.14, 0.24),
        (0.14, 0.14, 0.24),
        (0.00, 0.06, 0.30),
    )
    return VGroup(*[
        Circle(radius=r * s, color=color, stroke_width=1.8, fill_color=color, fill_opacity=fill_opacity)
        .move_to(c + np.array([x * s, y * s, 0.0]))
        for x, y, r in bumps
    ])


def cloud_trail(cloud, target, *, n: int = 3, color=P_WHITE, start=None):
    """💭 Thought dots from the annotation frame toward the thinker — large near the frame, small near the head; ``start`` replaces the frame's bottom centre for a wide frame whose nearest edge is off-centre."""
    from manim import Dot, VGroup

    start = np.array(cloud.get_bottom() if start is None else start, dtype=float) + np.array([0.0, -0.04, 0.0])
    end = np.array(target, dtype=float)
    dots = []
    for i in range(max(1, n)):
        t = (i + 1) / (n + 1)
        p = start + (end - start) * t
        dots.append(Dot(p, radius=0.028 + 0.055 * (n - i) / n, color=color, fill_opacity=0.9))
    return VGroup(*dots)


def clock_glyph(center, r: float = 0.42, color=P_PRIMARY):
    """🕐 Analogue dial — a full turn of the hand is one hour."""
    from manim import TAU, UP, Circle, Line, VGroup

    c = np.array(center, dtype=float)
    face = Circle(radius=r, color=P_WHITE, stroke_width=2.5).move_to(c)
    ticks = VGroup(*[
        Line(c + (r - 0.08) * np.array([np.cos(a), np.sin(a), 0.0]), c + r * np.array([np.cos(a), np.sin(a), 0.0]),
             color=P_WHITE, stroke_width=1.6)
        for a in np.linspace(0, TAU, 12, endpoint=False)
    ])
    hand = Line(c, c + UP * r * 0.78, color=color, stroke_width=3)
    return {"face": face, "hand": hand, "center": c, "group": VGroup(face, ticks, hand)}


def tracked_clock(center, r: float, minutes, *, color=P_PRIMARY):
    """🕰️ Analogue dial whose minute hand follows ``minutes`` (a ``ValueTracker``) — one turn is one hour, with the static face and ticks split out."""
    from manim import TAU, Dot, Line, VGroup, always_redraw

    dial = clock_glyph(center, r=r, color=color)
    face = dial["face"].set_fill(P_DEEP_DARK, opacity=0.9)
    ticks = dial["group"][1]

    def hand():
        mid, rad = face.get_center(), face.width / 2
        a = TAU * minutes.get_value() / 60.0
        return Line(mid, mid + 0.8 * rad * np.array([np.sin(a), np.cos(a), 0.0]), color=color, stroke_width=3)

    pin = always_redraw(lambda: Dot(face.get_center(), radius=0.035, color=color))
    return {"face": face, "group": VGroup(face, ticks, always_redraw(hand), pin), "static": VGroup(face, ticks)}


def thermometer_glyph(bottom, *, height: float = 1.6, color=P_RED, level: float = 0.0, tracker=None, ramp=None,
                      gate=None, tick_color=None):
    """🧪 Bulb thermometer whose column follows a 0–1 ``level`` tracker; ``tracker`` shares an existing one, ``ramp`` maps the level to the column colour, ``gate`` is a 0–1 tracker that fades the column and ``tick_color`` adds a mid-height tick (``"tick"``).

    Tube and bulb widths scale with ``height`` so a short house thermometer keeps a slender stem (at the default
    ``height=1.6`` the geometry matches the historic 0.2 / 0.15 absolute sizes).
    """
    from manim import UP, Circle, Line, Rectangle, RoundedRectangle, ValueTracker, VGroup, always_redraw

    b = np.array(bottom, dtype=float)
    tube_w = 0.125 * height
    bulb_r = 0.09375 * height
    corner = 0.5 * tube_w
    stem = height - bulb_r
    tube = RoundedRectangle(width=tube_w, height=stem, corner_radius=corner, color=P_WHITE, stroke_width=2)
    tube.move_to(b + UP * (bulb_r + stem / 2))
    bulb = Circle(radius=bulb_r, color=P_WHITE, stroke_width=2, fill_color=color, fill_opacity=0.9).move_to(b)
    if ramp is not None:
        bulb.set_fill(P_DEEP_DARK, opacity=1.0)
    tracker = tracker if tracker is not None else ValueTracker(level)

    def column():
        v = float(np.clip(tracker.get_value(), 0.0, 1.0))
        h = max(0.02 * height, (stem - 0.08 * height) * v)
        tint = ramp(v) if ramp is not None else color
        col = Rectangle(width=0.5 * tube_w, height=h, stroke_width=0, fill_color=tint, fill_opacity=0.9).move_to(
            b + UP * (h / 2 + 0.35 * bulb_r))
        if ramp is None and gate is None:
            return col
        dot = Circle(radius=0.77 * bulb_r, stroke_width=0, fill_color=tint, fill_opacity=0.9).move_to(b)
        return VGroup(dot, col).set_opacity(0.95 * (float(gate.get_value()) if gate is not None else 1.0))

    glyph = {"group": VGroup(tube, bulb), "column": always_redraw(column), "level": tracker, "top": b + UP * height}
    if tick_color is not None:
        tick_y = b[1] + 0.35 * bulb_r + (stem - 0.08 * height) * 0.5
        glyph["tick"] = Line(np.array([b[0] + 0.6 * tube_w, tick_y, 0.0]), np.array([b[0] + 1.1 * tube_w, tick_y, 0.0]),
                             color=tick_color, stroke_width=2.4)
    return glyph


def energy_tank(center, *, height: float = 2.2, width: float = 0.9, color=P_YELLOW, level: float = 1.0):
    """🔋 Abstract quantity gauge drawn as a tank — the fill is the energy still in it. Not a building store: a physical hot-water or buffer store is the ``hot-water-cylinder`` staffage cast."""
    from manim import UP, Rectangle, RoundedRectangle, ValueTracker, VGroup, always_redraw

    c = np.array(center, dtype=float)
    frame = RoundedRectangle(width=width, height=height, corner_radius=0.1, color=P_WHITE, stroke_width=2.5)
    frame.move_to(c)
    cap = RoundedRectangle(width=width * 0.4, height=0.12, corner_radius=0.04, color=P_WHITE, stroke_width=2.5,
                           fill_color=P_WHITE, fill_opacity=0.6)
    cap.next_to(frame, UP, buff=0)
    tracker = ValueTracker(level)
    def fill():
        sx, sy = frame.width / width, frame.height / height
        h = max(0.002 * sy, (height - 0.12) * sy * float(np.clip(tracker.get_value(), 0.0, 1.0)))
        base = frame.get_bottom() + UP * 0.06 * sy
        return Rectangle(width=(width - 0.12) * sx, height=h, stroke_width=0, fill_color=color, fill_opacity=0.7).move_to(
            base + UP * h / 2)

    return {"frame": frame, "cap": cap, "level": tracker, "fill": always_redraw(fill),
            "group": VGroup(frame, cap), "center": c, "height": height, "width": width}


def pendant_lamp(top, height: float, *, on_cast: str, off_cast: str):
    """💡 Handcrafted thermal pendant lamp hanging ``height`` long from ``top`` in an ``off`` and an ``on`` cast.

    ``group`` holds both casts: ``off`` is shown and ``on`` is transparent. Fade ``on`` in with ``set_opacity`` to switch the lamp on.
    ``bulb`` is a point on the bulb for heat ripples.

    @see ./🧍️staffage/🐍️.py — the cast API this wraps
    """
    from manim import UP, Point, VGroup

    unit = height / staffage_height(off_cast)
    off, on = staffage(off_cast, unit=unit), staffage(on_cast, unit=unit)
    on.set_opacity(0)
    group = VGroup(off, on)
    group.shift(np.asarray(top, dtype=float) - group.get_top())
    return {"group": group, "off": off, "on": on, "bulb": Point(off.get_bottom() + UP * 0.2 * height)}


def droplets(center, n: int = 6, spread=(0.5, 0.6), seed: int = 3, color=P_BLUE):
    """💧 Scattered condensate droplets."""
    from manim import Ellipse, VGroup

    rng = np.random.default_rng(seed)
    c = np.array(center, dtype=float)
    return VGroup(*[
        Ellipse(width=0.07, height=0.1, color=color, fill_color=color, fill_opacity=0.85, stroke_width=0).move_to(
            c + np.array([rng.uniform(-spread[0], spread[0]), rng.uniform(-spread[1], spread[1]), 0.0]))
        for _ in range(n)
    ])
#endregion
#endregion


#region Layout scaffolding
# Placement primitives every beat composes instead of hand-typing coordinates.
# One frame size for a whole card row, callout labels dodged apart before they
# are drawn, notes on the one band reserved between the beat subtitle and the
# free content area, and axes that hand back a normalized-coordinate mapper.
# Hand-tuned per-beat coordinates are what produced the overlapping-label class
# of bug that the layout guard at the bottom of this file now catches.

# The standalone section heading occupies the first content row; NOTE_BAND_Y
# clears it, and any scaffold kept below CONTENT_TOP clears the note.
NOTE_BAND_Y: float = 2.30
CONTENT_TOP: float = 1.98
NOTE_MAX_WIDTH: float = 11.0


def note_line(text: str, *, color: str = P_PRIMARY, font_size: int | None = None, y: float = NOTE_BAND_Y):
    """💭 One-line aside on the reserved band under the beat subtitle."""
    from manim import UP
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
    centered_body_text = _manim_module.centered_body_text

    if font_size is None:
        font_size = LABEL_FONT_SIZE
    note = centered_body_text(text, font_size=font_size, color=color, max_width=NOTE_MAX_WIDTH)
    from manim import VGroup as _VGroup

    if isinstance(note, _VGroup):
        import warnings

        warnings.warn(f"note_line wrapped to {len(note.submobjects)} lines; shorten it: {text!r}", stacklevel=2)
    note.move_to(UP * y)
    note.set_x(0)
    return note


def window_card(heading, reading, *, color: str = P_PRIMARY, width: float | None = None, height: float | None = None):
    """🗃️ Fuse a heading cap with a body surface for plain or mathematical card content."""
    from manim import VGroup

    depth = heading.height + 2 * UI_SPACING if heading is not None else 0
    title_width = heading.width + 2 * UI_SPACING if heading is not None else None
    body_width = reading.width if reading is not None else 0
    body_height = reading.height if reading is not None else 0
    frame_width = max(width or 0, body_width + 4 * UI_SPACING, (title_width or 0) + 3 * UI_SPACING)
    frame_height = max(height or 0, depth + body_height + 2 * UI_SPACING)
    frame = window_frame(frame_width, frame_height, top_depth=depth, top_chips=((0, title_width),) if heading is not None else (), color=color)
    if heading is not None:
        heading.move_to([frame.get_left()[0] + UI_SPACING + heading.width / 2,
                         frame.get_top()[1] - depth / 2, 0])
    if reading is not None:
        reading.move_to([0, -depth / 2, 0])
    return VGroup(frame, VGroup(*[part for part in (heading, reading) if part is not None]))


def stat_card(
    caption: str,
    value: str,
    *,
    color: str = P_PRIMARY,
    value_color: str | None = None,
    caption_color: str | None = None,
    caption_size: int | None = None,
    value_size: int | None = None,
    width: float | None = None,
    height: float | None = None,
):
    """🪧 Place a named quantity in square chrome with its caption fused into the top cap."""
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    heading = fonts.body_text(caption, font_size=caption_size or fonts.LABEL_FONT_SIZE,
                              color=caption_color or CHROME_FOREGROUND) if caption else None
    reading = fonts.body_text(value, font_size=value_size or fonts.BODY_FONT_SIZE,
                              color=value_color or color) if value else None
    return window_card(heading, reading, color=color, width=width, height=height)


def card_grid(entries, *, rows: int = 1, cols: int | None = None, color: str = P_PRIMARY, **card_kwargs):
    """🗂️ Tile stat cards edge to edge with a single hairline on every occupied cell edge."""
    from manim import DL, DR, UL, UR, Line, VGroup

    prepared = [(caption, value, (tones[0] if tones else None) or color) for caption, value, *tones in entries]
    if not prepared:
        return VGroup()
    probes = [stat_card(caption, value, color=accent, **card_kwargs) for caption, value, accent in prepared]
    options = {**card_kwargs, "width": max(card.width for card in probes), "height": max(card.height for card in probes)}
    cards = VGroup(*(stat_card(caption, value, color=accent, **options) for caption, value, accent in prepared))
    cols = cols if cols is not None else -(-len(cards) // max(1, rows))
    cards.arrange_in_grid(rows=rows, cols=cols, buff=0)
    if len(cards) == 1:
        return cards

    border = _surface.border_ink("dark")
    for index, card in enumerate(cards):
        frame = card[0]
        frame.set_stroke(width=0, family=False)
        edges = [(UL, UR), (UL, DL)]
        if (index + 1) % cols == 0 or index + 1 == len(cards):
            edges.append((UR, DR))
        if index + cols >= len(cards):
            edges.append((DL, DR))
        card.add(*(Line(frame.get_corner(start), frame.get_corner(end), color=border, stroke_width=CHROME_BORDER)
                   for start, end in edges))
    return cards


def side_labels(anchors, *, x: float, font_size: int | None = None, min_gap: float = 0.40,
                pad: float = 0.12, leader: bool = True, align: str = "left",
                top: float = SAFE_TOP, bottom: float = SAFE_BOTTOM):
    """🏷️ Callout column whose labels are dodged apart before anything is drawn.

    ``anchors`` are ``(point, text, colour)``. Each label starts at its anchor's
    height, then a single top-down pass pushes the column apart until no two
    labels are closer than half their heights plus ``pad`` — the deterministic
    replacement for nudging a stack of ``next_to`` calls by hand. Returns
    ``(labels, leaders)``; leaders are thin lines back to the anchors.
    """
    from manim import LEFT, Line, RIGHT, VGroup
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
    body_text = _manim_module.body_text

    if font_size is None:
        font_size = LABEL_FONT_SIZE

    labels = [body_text(text, font_size=font_size, color=colour) for _p, text, colour in anchors]
    ys = [float(np.array(point, dtype=float)[1]) for point, _t, _c in anchors]

    order = sorted(range(len(labels)), key=lambda i: -ys[i])
    for rank in range(1, len(order)):
        above, current = order[rank - 1], order[rank]
        needed = (labels[above].height + labels[current].height) / 2 + pad
        needed = max(needed, min_gap)
        if ys[current] > ys[above] - needed:
            ys[current] = ys[above] - needed

    if order:
        lowest = order[-1]
        under = (bottom + labels[lowest].height / 2) - ys[lowest]
        if under > 0:
            ys = [y + under for y in ys]
        highest = order[0]
        over = ys[highest] - (top - labels[highest].height / 2)
        if over > 0:
            ys = [y - over for y in ys]

    leaders = VGroup()
    for label, y, (point, _t, colour) in zip(labels, ys, anchors):
        label.move_to(np.array([x, y, 0.0]))
        if align == "left":
            label.align_to(np.array([x, y, 0.0]), LEFT)
        elif align == "right":
            label.align_to(np.array([x, y, 0.0]), RIGHT)
        if leader:
            start = label.get_left() + LEFT * 0.10 if align == "left" else label.get_right() + RIGHT * 0.10
            leaders.add(Line(start, np.array(point, dtype=float), color=colour,
                             stroke_width=1.4, stroke_opacity=0.55))
    return VGroup(*labels), leaders


def stacked_bar(segments, *, base, width: float = 1.0, unit: float = 1.0, opacity: float = 0.78):
    """🥞 Value segments stacked upward from ``base`` — one rectangle per ``(label, value, colour)``.

    The shape the whole energy cascade is told with: every quantity is an area
    the viewer can compare by eye instead of a number that silently swaps.
    Returns the rectangles, each segment's mid-point (ready for ``side_labels``),
    the stack top, and the summed value.
    """
    from manim import Rectangle, UP, VGroup

    base = np.array(base, dtype=float)
    bars = VGroup()
    anchors = []
    cursor = 0.0
    total = 0.0
    for _label, value, colour in segments:
        height = max(0.02, float(value) * unit)
        rect = Rectangle(
            width=width, height=height, color=colour,
            fill_color=colour, fill_opacity=opacity, stroke_width=1.2,
        )
        rect.move_to(base + UP * (cursor + height / 2))
        bars.add(rect)
        anchors.append(rect.get_center())
        cursor += height
        total += float(value)
    return {
        "bars": bars, "anchors": anchors, "top": base + UP * cursor,
        "total": total, "height": cursor, "base": base,
        "labels": [label for label, _v, _c in segments],
    }


def labeled_axes(origin, *, x_len: float, y_len: float, x_label: str | None = None,
                 y_label: str | None = None, color: str = P_WHITE, stroke_width: float = 2.0):
    """📉 Manual axis cross plus a normalized-coordinate mapper.

    Never ``Axes(include_numbers=True)`` — that pulls in a LaTeX pipeline this
    project deliberately avoids. ``pt(fx, fy)`` maps the unit square onto the
    axes so curves and areas are written in fractions, not screen coordinates.
    """
    from manim import DOWN, LEFT, Line, PI, RIGHT, UP, VGroup
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
    body_text = _manim_module.body_text

    origin = np.array(origin, dtype=float)
    x_axis = Line(origin, origin + RIGHT * x_len, color=color, stroke_width=stroke_width)
    y_axis = Line(origin, origin + UP * y_len, color=color, stroke_width=stroke_width)
    group = VGroup(x_axis, y_axis)

    x_text = y_text = None
    if x_label:
        x_text = body_text(x_label, font_size=LABEL_FONT_SIZE, color=color)
        x_text.next_to(x_axis, DOWN, buff=0.14)
        group.add(x_text)
    if y_label:
        y_text = body_text(y_label, font_size=LABEL_FONT_SIZE, color=color)
        y_text.rotate(PI / 2)
        y_text.next_to(y_axis, LEFT, buff=0.14)
        group.add(y_text)

    def pt(fx: float, fy: float):
        return origin + RIGHT * (float(fx) * x_len) + UP * (float(fy) * y_len)

    return {"x_axis": x_axis, "y_axis": y_axis, "x_label": x_text, "y_label": y_text,
            "group": group, "origin": origin, "x_len": x_len, "y_len": y_len, "pt": pt}
#endregion


#region Formula morph helpers
def symbol_token(text: str, *, color: str = P_WHITE, font_size: int = 28):
    """🔤 Formula variable ready to receive a ``ReplacementTransform`` from a physical object."""
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    body_text = _manim_module.body_text

    return body_text(text, font_size=font_size, color=color)
#endregion


#region Formula panel
# The one dedicated formula slot every academic scene shares — bottom-center,
# boxed, Text-only fragments so a specific parameter can be ringed on cue.
# Never MathTex, never a raw equation string sliced by character index.
# Sits above the caption bar (see below) — the two never overlap by design.
FORMULA_PANEL_EDGE_BUFF = 1.7


def equation_row(parts, *, font_size: int | None = None, color: str = P_WHITE, buff: float = 0.15):
    """🧮 Build a Text-only equation from named fragments.

    ``parts`` is a list of ``(key, text, part_color)`` triples — ``key`` is
    ``None`` for glue tokens (``"="``, spacing) and a short slug (``"u"``,
    ``"area"``, ``"dt"``) for anything ``highlight_param`` needs to ring later.
    Returns ``(row, items)`` where ``items`` maps key → the fragment mobject.
    """
    from manim import VGroup
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
    body_text = _manim_module.body_text

    if font_size is None:
        font_size = FORMULA_FONT_SIZE

    from manim import Rectangle

    items: dict[str, object] = {}
    mobjs = []
    for key, text, part_color in parts:
        if not text.strip():
            mobjs.append(Rectangle(width=max(0.08, len(text) * 0.11), height=0.01,
                                   stroke_width=0, fill_opacity=0))
            continue
        mobj = body_text(text, font_size=font_size, color=part_color or color)
        mobjs.append(mobj)
        if key:
            items[key] = mobj
    row = VGroup(*mobjs).arrange(buff=buff)
    return row, items


def formula_panel(row, *, color: str = P_PRIMARY, edge_buff: float = FORMULA_PANEL_EDGE_BUFF):
    """🧾 Keep the formula in its reserved band inside the shared square chrome."""
    from manim import DOWN

    row.to_edge(DOWN, buff=edge_buff)
    row.set_x(0)
    for fragment in row.get_family():
        fragment._layout_zone = "formula"
    box = window_frame(row.width + 4 * UI_SPACING, row.height + 4 * UI_SPACING, color=color)
    box.move_to(row.get_center())
    box.set_z_index(-1)
    box._layout_zone = "formula_box"
    return row, box


def highlight_param(items: dict, key: str, *, color: str = P_PRIMARY):
    """🎯 Ring for one named formula fragment — play it while the narration names that parameter."""
    from manim import SurroundingRectangle

    ring = SurroundingRectangle(items[key], color=color, buff=UI_SPACING, stroke_width=3, corner_radius=0)
    ring._layout_zone = getattr(items[key], "_layout_zone", "")
    return ring


def _travellers(animation):
    """🧳 Mobjects a transition actually draws while it runs, through groups and lazily built members."""
    members = getattr(animation, "animations", None)
    if members is not None:
        return [mob for member in members for mob in _travellers(member)]
    real = getattr(animation, "real", None)
    return _travellers(real) if real is not None else [animation.mobject]


def in_place(transition):
    """🪄 Play a declared transition without travel: the source fades out where it stands, then the target fades in where it belongs — a ring never rests between two terms and two formula rows never blend into each other.

    @see https://docs.manim.community/en/stable/reference/manim.animation.transform.Transform.html
    """
    play = transition.interpolate

    def interpolate(alpha):
        play(0.0 if alpha < 0.5 else 1.0)
        level = abs(2.0 * float(np.clip(alpha, 0.0, 1.0)) - 1.0)
        level = level * level * (3.0 - 2.0 * level)
        for root in _travellers(transition):
            for mob in root.get_family():
                if not len(mob.points) or not hasattr(mob, "fill_rgbas"):
                    continue
                for name in ("fill_rgbas", "stroke_rgbas", "background_stroke_rgbas"):
                    rgbas = getattr(mob, name).copy()
                    rgbas[:, 3] *= level
                    setattr(mob, name, rgbas)

    transition.interpolate = interpolate
    return transition
#endregion


#region Math typesetting
# Formulas and units set from a LaTeX subset — real sub-/superscripts, stacked
# fractions, dot accents, italic variables and upright units — assembled from
# ``Text`` glyph runs aligned on a shared baseline. No TeX distribution is
# needed on any platform, and the face matches every other label.
#
# Supported: ``x_{i}``, ``x^{2}``, ``\frac{a}{b}``, ``\dot{Q}``, ``\mathrm{kWh}``,
# ``\text{mit Leerzeichen}``, ``\textcolor{#HEX}{…}``, spaces ``\, \; \quad \!``,
# ``{,}`` for a decimal comma, and the symbols in ``_MATH_SYMBOLS``.
_MATH_SCRIPT_SCALE = 0.66
_MATH_DEGREE_CELSIUS = re.compile(r"(?:\^(?:\{\\circ\}|\\circ)|°)\s*\\mathrm\{C\}")
_MATH_FRAC_SCALE = 0.86
_MATH_SYMBOLS = {name: entry["char"] for name, entry in _narration.SYMBOLS.items()}
_MATH_SPACES = {",": 0.17, ";": 0.28, "quad": 1.0, "!": -0.08}
_MATH_RELATIONS = frozenset("=≈+−·×→⇒≤≥±<>")
_MATH_SIGNS = frozenset("+−±")
_MATH_METRICS: dict[float, dict[str, float]] = {}


def _math_metrics(size: float) -> dict[str, float]:
    """📏 Cap height and math-axis height for one font size, measured once."""
    if size not in _MATH_METRICS:
        _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        body_text = _manim_module.body_text

        probe = body_text("H−", font_size=size, color=P_WHITE)
        cap = probe[0].height
        axis = probe[1].get_center()[1] - probe[0].get_bottom()[1]
        _MATH_METRICS[size] = {"cap": cap, "axis": axis, "em": cap / 0.69}
    return _MATH_METRICS[size]


def _math_parse(src: str):
    """🌳 Parse the LaTeX subset into ``(kind, …)`` nodes; a raised ``\\circ`` or a loose ° before C becomes the kerned unit °C."""
    src = _MATH_DEGREE_CELSIUS.sub(lambda _: r"\mathrm{°C}", src)
    pos = 0

    def read_group_src() -> str:
        nonlocal pos
        while pos < len(src) and src[pos] == " ":
            pos += 1
        if pos < len(src) and src[pos] == "{":
            depth, start = 0, pos
            while pos < len(src):
                if src[pos] == "{":
                    depth += 1
                elif src[pos] == "}":
                    depth -= 1
                    if depth == 0:
                        pos += 1
                        return src[start + 1:pos - 1]
                pos += 1
            raise ValueError(f"unbalanced braces in {src!r}")
        if pos < len(src) and src[pos] == "\\":
            start = pos
            pos += 1
            while pos < len(src) and src[pos].isalpha():
                pos += 1
            return src[start:pos] if pos > start + 1 else src[start:pos + 1]
        ch = src[pos]
        pos += 1
        return ch

    def sub(text: str, *, upright: bool, color, keep_spaces: bool):
        return _math_parse_items(text, upright=upright, color=color, keep_spaces=keep_spaces)

    def parse(*, upright: bool, color, keep_spaces: bool):
        nonlocal pos
        items: list = []
        while pos < len(src):
            ch = src[pos]
            if ch in "_^":
                pos += 1
                script = sub(read_group_src(), upright=upright, color=color, keep_spaces=False)
                base = items.pop() if items else ("group", [])
                if base[0] == "scripts":
                    base = list(base)
                    base[2 if ch == "_" else 3] = script
                    items.append(tuple(base))
                else:
                    items.append(("scripts", base, script if ch == "_" else None, script if ch == "^" else None))
                continue
            if ch == "{":
                items.append(("group", sub(read_group_src(), upright=upright, color=color, keep_spaces=keep_spaces)))
                continue
            if ch == "\\":
                pos += 1
                if pos < len(src) and not src[pos].isalpha():
                    sym = src[pos]
                    pos += 1
                    items.append(("space", _MATH_SPACES[sym]) if sym in _MATH_SPACES else ("char", sym, False, color))
                    continue
                start = pos
                while pos < len(src) and src[pos].isalpha():
                    pos += 1
                cmd = src[start:pos]
                if cmd == "frac":
                    num = sub(read_group_src(), upright=upright, color=color, keep_spaces=keep_spaces)
                    den = sub(read_group_src(), upright=upright, color=color, keep_spaces=keep_spaces)
                    items.append(("frac", num, den, color))
                elif cmd == "dot":
                    items.append(("dot", sub(read_group_src(), upright=upright, color=color, keep_spaces=keep_spaces), color))
                elif cmd == "sqrt":
                    items.append(("sqrt", sub(read_group_src(), upright=upright, color=color, keep_spaces=keep_spaces), color))
                elif cmd == "mathrm":
                    items.append(("group", sub(read_group_src(), upright=True, color=color, keep_spaces=False)))
                elif cmd == "text":
                    items.append(("group", sub(read_group_src(), upright=True, color=color, keep_spaces=True)))
                elif cmd == "textcolor":
                    new_color = read_group_src()
                    items.append(("group", sub(read_group_src(), upright=upright, color=new_color, keep_spaces=keep_spaces)))
                elif cmd in ("left", "right"):
                    pos += src[pos:pos + 1] == "."
                elif cmd in _MATH_SPACES:
                    items.append(("space", _MATH_SPACES[cmd]))
                elif cmd in _MATH_SYMBOLS:
                    items.append(("char", _MATH_SYMBOLS[cmd], False, color))
                else:
                    raise ValueError(f"unsupported math command \\{cmd} in {src!r}")
                continue
            pos += 1
            if ch == " ":
                if keep_spaces:
                    items.append(("space", 0.26))
                continue
            if ch == "-":
                ch = "−"
            items.append(("char", ch, not upright and ch.isascii() and ch.isalpha(), color))
        return items

    return parse


def _math_parse_items(src: str, *, upright: bool = False, color=None, keep_spaces: bool = False) -> list:
    return _math_parse(src)(upright=upright, color=color, keep_spaces=keep_spaces)


def _math_merge_runs(items: list) -> list:
    """🧷 Fuse neighbouring same-style characters into one kerned run; a script base absorbs its run."""
    def is_run_char(item) -> bool:
        return item[0] == "char" and item[1] not in _MATH_RELATIONS

    merged: list = []
    for item in items:
        if item[0] == "scripts" and item[1][0] == "char" and is_run_char(item[1]):
            text, italic, color = item[1][1], item[1][2], item[1][3]
            while merged and merged[-1][0] == "run" and merged[-1][2] == italic and merged[-1][3] == color:
                text = merged.pop()[1] + text
            item = ("scripts", ("run", text, italic, color), item[2], item[3])
        if is_run_char(item):
            if merged and merged[-1][0] == "run" and merged[-1][2] == item[2] and merged[-1][3] == item[3]:
                merged[-1] = ("run", merged[-1][1] + item[1], item[2], item[3])
            else:
                merged.append(("run", item[1], item[2], item[3]))
            continue
        merged.append(item)
    return merged


def _math_box(content, baseline_left):
    """📦 Wrap mobjects with an invisible baseline marker so parents can align on it."""
    from manim import VectorizedPoint, VGroup

    marker = VectorizedPoint(np.array(baseline_left, dtype=float))
    box = VGroup(*content, marker)
    box.base = marker
    return box


def _math_baseline(box) -> float:
    return float(box.base.get_center()[1])


def _math_render(items: list, size: float, color: str):
    """📃 Lay out a node list on one baseline at ``y = 0``."""
    from manim import Dot, ITALIC, Line, RIGHT, UP, VGroup
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    body_text = _manim_module.body_text

    m = _math_metrics(size)
    cap, em = m["cap"], m["em"]
    boxes: list = []
    gaps: list[float] = []
    pending_gap = 0.0
    signed = True

    for item in _math_merge_runs(items):
        kind = item[0]
        if kind == "space":
            pending_gap += item[1] * em
            continue
        sign = signed and kind == "char" and item[1] in _MATH_SIGNS
        signed = kind == "char" and item[1] in _MATH_RELATIONS
        if kind == "char":
            glyph_color = item[3] or color
            probe = body_text("H" + item[1], font_size=size, color=glyph_color)
            base_y = probe[0].get_bottom()[1]
            probe.remove(probe[0])
            probe.text = item[1]
            box = _math_box([probe], [probe.get_left()[0], base_y, 0.0])
            relation = item[1] in _MATH_RELATIONS and bool(boxes) and not sign
            pad = 0.24 * em if relation else 0.0
            gaps.append(pending_gap + (pad if boxes else 0.0))
            boxes.append(box)
            pending_gap = 0.15 * cap if sign else pad
            continue
        if kind == "run":
            glyph_color = item[3] or color
            extra = {"slant": ITALIC} if item[2] else {}
            probe = body_text("H" + item[1], font_size=size, color=glyph_color, **extra)
            base_y = probe[0].get_bottom()[1]
            probe.remove(probe[0])
            probe.text = item[1]
            box = _math_box([probe], [probe.get_left()[0], base_y, 0.0])
        elif kind == "group":
            box = _math_render(item[1], size, color)
        elif kind == "frac":
            frac_color = item[3] or color
            num = _math_render(item[1], size * _MATH_FRAC_SCALE, frac_color)
            den = _math_render(item[2], size * _MATH_FRAC_SCALE, frac_color)
            width = max(num.width, den.width) + 0.16 * cap
            thick = max(1.2, size / 14.0)
            bar = Line(np.array([0.0, m["axis"], 0.0]), np.array([width, m["axis"], 0.0]),
                       color=frac_color, stroke_width=thick)
            num.move_to(np.array([width / 2, 0.0, 0.0]), coor_mask=np.array([1, 0, 0]))
            num.shift(UP * (m["axis"] + 0.20 * cap - num.get_bottom()[1]))
            den.move_to(np.array([width / 2, 0.0, 0.0]), coor_mask=np.array([1, 0, 0]))
            den.shift(UP * (m["axis"] - 0.22 * cap - den.get_top()[1]))
            box = _math_box([num, bar, den], [0.0, 0.0, 0.0])
            gaps.append(pending_gap + (0.08 * em if boxes else 0.0))
            boxes.append(box)
            pending_gap = 0.08 * em
            continue
        elif kind == "dot":
            dot_color = item[2] or color
            inner = _math_render(item[1], size, color)
            accent = Dot(radius=max(0.018, 0.09 * cap), color=dot_color)
            accent.move_to(np.array([inner.get_center()[0] + 0.06 * cap, inner.get_top()[1] + 0.22 * cap, 0.0]))
            box = _math_box([inner, accent], [inner.get_left()[0], _math_baseline(inner), 0.0])
        elif kind == "sqrt":
            s_color = item[2] or color
            inner = _math_render(item[1], size, color)
            probe = body_text("H√", font_size=size, color=s_color)
            probe.remove(probe[0])
            probe.text = "√"
            rad = probe
            pad = 0.8 * cap
            top_y = inner.get_top()[1] + pad
            bot_y = min(float(inner.get_bottom()[1]), 0.0) - 0.02 * cap
            rad.stretch_to_fit_height(top_y - bot_y)
            rad.shift(np.array([-rad.get_left()[0], (top_y + bot_y) / 2 - rad.get_center()[1], 0.0]))
            inner.shift(RIGHT * (rad.get_right()[0] + 0.8 * cap - inner.get_left()[0]))
            thick = max(1.2, size / 14.0)
            bar = Line(
                np.array([rad.get_right()[0] - 0.015, top_y, 0.0]),
                np.array([inner.get_right()[0] + 0.05 * cap, top_y, 0.0]),
                color=s_color, stroke_width=thick,
            )
            box = _math_box([rad, inner, bar], [0.0, _math_baseline(inner), 0.0])
        elif kind == "scripts":
            base = _math_render([item[1]], size, color)
            bl = _math_baseline(base)
            x0 = base.get_right()[0] + 0.05 * cap
            parts = [base]
            sup_bottom = None
            if item[3] is not None:
                sup = _math_render(item[3], size * _MATH_SCRIPT_SCALE, color)
                lift = max(0.62 * cap, base.get_top()[1] - bl - 0.45 * cap)
                sup.shift(np.array([x0 - sup.get_left()[0], bl + lift - _math_baseline(sup), 0.0]))
                sup_bottom = sup.get_bottom()[1]
                parts.append(sup)
            if item[2] is not None:
                sb = _math_render(item[2], size * _MATH_SCRIPT_SCALE, color)
                drop = 0.34 * cap
                sb.shift(np.array([x0 - sb.get_left()[0], bl - drop - _math_baseline(sb), 0.0]))
                if sup_bottom is not None and sb.get_top()[1] > sup_bottom - 0.12 * cap:
                    sb.shift(UP * (sup_bottom - 0.12 * cap - sb.get_top()[1]))
                parts.append(sb)
            box = _math_box(parts, [base.get_left()[0], bl, 0.0])
        else:
            raise ValueError(f"unknown math node {kind!r}")
        gaps.append(pending_gap + (0.03 * cap if boxes and kind == "run" else 0.0))
        boxes.append(box)
        pending_gap = 0.0

    cursor = 0.0
    for box, gap in zip(boxes, gaps):
        box.shift(np.array([cursor + gap - box.get_left()[0], -_math_baseline(box), 0.0]))
        cursor = box.get_right()[0]
    return _math_box(boxes or [VGroup()], [0.0, 0.0, 0.0])


def math_text(src: str, *, font_size: float | None = None, color: str = P_WHITE):
    """∑ Typeset a LaTeX-subset formula or unit with real indices, exponents and fractions."""
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE

    return _math_render(_math_parse_items(src), float(font_size or BODY_FONT_SIZE), color)


def math_row(parts, *, font_size: int | None = None, color: str = P_WHITE, buff: float = 0.15):
    """🔠 ``equation_row`` for typeset fragments — ``(key, latex, colour)`` parts on one shared baseline."""
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE

    size = float(font_size or FORMULA_FONT_SIZE)
    items: dict[str, object] = {}
    boxes = []
    for key, src, part_color in parts:
        box = math_text(src, font_size=size, color=part_color or color)
        boxes.append(box)
        if key:
            items[key] = box
    cursor = 0.0
    for box in boxes:
        box.shift(np.array([cursor - box.get_left()[0], -_math_baseline(box), 0.0]))
        cursor = box.get_right()[0] + buff
    return _math_box(boxes, [0.0, 0.0, 0.0]), items
#endregion


#region Typeset readouts
# Labels, live numbers and formula panels on top of ``math_text``. A readout is
# redrawn every frame from the tracker or geometry it belongs to, so a value
# counts up from zero while its drawing grows instead of swapping in finished.
PANEL_MAX_WIDTH: float = 11.6


def de_num(value: float, digits: int = 0) -> str:
    """🪙 German number for ``math_text`` — decimal comma, thin-space thousands."""
    return f"{value:,.{digits}f}".replace(",", r"\,").replace(".", "{,}")


def place_math(mob, at, edge: str = "center"):
    """📌 Sit a typeset box on a baseline point; ``edge`` picks which side lands on ``at``."""
    at = np.array(at, dtype=float)
    x = {"left": mob.get_left()[0], "right": mob.get_right()[0], "center": mob.get_center()[0]}[edge]
    mob.shift(np.array([at[0] - x, at[1] - mob.base.get_center()[1], 0.0]))
    return mob


def math_label(src: str, at=None, *, size: float | None = None, color: str = P_WHITE, edge: str = "center"):
    """📛 Typeset label, optionally placed on a baseline point."""
    mob = math_text(src, font_size=size, color=color)
    return place_math(mob, at, edge) if at is not None else mob


@lru_cache(maxsize=32)
def _math_readout_template(src: str, size: float, color: tuple, context: tuple):
    """🧬 Own one bounded unplaced formula prototype for an explicit typography namespace."""
    from manim import ManimColor

    return math_text(src, font_size=size, color=ManimColor(color))


def _math_readout_text(src: str, *, size: float | None = None, color: str = P_WHITE):
    """🧫 Clone live formula geometry before placement or animation can mutate its template."""
    from manim import ManimColor

    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    rgba = tuple(float(channel) for channel in ManimColor(color).to_rgba())
    return _math_readout_template(src, float(size or fonts.BODY_FONT_SIZE), rgba, fonts.text_context()).copy()


def math_readout(fn, at, *, size: float | None = None, color: str = P_WHITE, edge: str = "left"):
    """📟 Live typeset label redrawn every frame from ``fn()``.

    https://docs.manim.community/en/stable/reference/manim.animation.updaters.mobject_update_utils.html
    """
    from manim import always_redraw

    return always_redraw(lambda: place_math(_math_readout_text(fn(), size=size, color=color),
                                            np.array(at() if callable(at) else at, dtype=float), edge))


def math_panel(parts, *, color: str = P_PRIMARY, size: float | None = None,
               edge_buff: float = FORMULA_PANEL_EDGE_BUFF, buff: float = 2 * UI_SPACING):
    """📑 Typeset formula in the fixed bottom panel, shrunk only when it would overrun the frame."""
    row, items = math_row(parts, font_size=size, buff=buff)
    if row.width > PANEL_MAX_WIDTH:
        row.scale(PANEL_MAX_WIDTH / row.width)
    row, box = formula_panel(row, color=color, edge_buff=edge_buff)
    return row, box, items
#endregion


#region Caption bar (German subtitles)
# The one dedicated subtitle slot — fixed bottom edge, boxed for legibility,
# sitting below formula_panel so the two fixed zones never collide.
# Always CAPTION_FONT_SIZE, always center-aligned lines — never auto-shrink
# (that made long clauses look tiny next to short ones and undid hand-breaks).
CAPTION_EDGE_BUFF = 4 * UI_SPACING
CAPTION_MAX_WIDTH = 11.55
CAPTION_LINE_BUFF = UI_SPACING
# Two lines is what SAFE_BOTTOM was measured against; a third reaches y ≈ -2.1 and
# starts colliding with beat content, so it is a text problem, not a layout one.
CAPTION_MAX_LINES = 2


@lru_cache(maxsize=4096)
def _caption_text_width(text: str, size: float, face: str) -> float:
    """📏 Width of one caption text run per face and size, measured once."""
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    return fonts.body_text(text, font_size=size, color=P_WHITE).width


_CAPTION_JOINT_GAP = 0.18


@lru_cache(maxsize=64)
def _caption_space_width(size: float, face: str) -> float:
    """␣ Width of one word space in the caption face."""
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    return fonts.body_text("H H", font_size=size, color=P_WHITE).width - fonts.body_text("HH", font_size=size, color=P_WHITE).width


def _caption_text_box(text: str, size: float, color_value: str):
    """🆎 A caption text run carrying its own baseline marker, like every math fragment."""
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    probe = fonts.body_text("H" + text, font_size=size, color=color_value)
    base_y = probe[0].get_bottom()[1]
    probe.remove(probe[0])
    probe.text = text
    return _math_box([probe], [probe.get_left()[0], base_y, 0.0])


def _caption_label(text: str, plain: str, size: float, color_value: str):
    """🪧 Caption body and its line count: plain prose keeps the shared text path, ``$…$`` mixes math on one baseline.

    Every formula is typeset by ``math_text`` in the caption size and colour, so it matches the scenes; words
    and formulas of a line sit on one shared baseline, and a formula never splits across lines.
    """
    from manim import DOWN, VGroup
    fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    if not _narration.has_math(text):
        label = fonts.centered_body_text(plain, font_size=size, color=color_value, line_buff=CAPTION_LINE_BUFF, max_width=CAPTION_MAX_WIDTH)
        return label, len(label.submobjects) if isinstance(label, VGroup) else 1
    size = float(size)
    face = fonts.BODY_FONT
    space = _caption_space_width(size, face)
    joint = _CAPTION_JOINT_GAP * _math_metrics(size)["cap"]
    math_boxes: dict[str, object] = {}

    def math_box(src: str):
        if src not in math_boxes:
            math_boxes[src] = _math_readout_text(src, size=size, color=color_value)
        return math_boxes[src]

    def chunk_width(chunk) -> float:
        kind, content, gap = chunk
        return (space if gap else joint) + (_caption_text_width(content, size, face) if kind == "text" else math_box(content).width)

    def line_width(line) -> float:
        chunks = _narration.line_chunks(line)
        return sum(chunk_width(chunk) for chunk in chunks) - ((space if chunks[0][2] else joint) if chunks else 0.0)

    lines = _narration.wrap(_narration.clusters(text), line_width, CAPTION_MAX_WIDTH)
    rows = []
    for line in lines:
        boxes, cursor = [], 0.0
        for kind, content, gap in _narration.line_chunks(line):
            box = _caption_text_box(content, size, color_value) if kind == "text" else math_box(content).copy()
            left = cursor + ((space if gap else joint) if boxes else 0.0)
            box.shift(np.array([left - box.get_left()[0], -_math_baseline(box), 0.0]))
            cursor = box.get_right()[0]
            boxes.append(box)
        rows.append(_math_box(boxes or [VGroup()], [0.0, 0.0, 0.0]))
    if len(rows) == 1:
        return rows[0], 1
    pitch = fonts.body_text("Hg", font_size=size, color=color_value).height + CAPTION_LINE_BUFF
    baseline = 0.0
    for position, row in enumerate(rows):
        if position:
            above, below = row.get_top()[1], baseline - rows[position - 1].get_bottom()[1]
            baseline -= max(pitch, above + below + CAPTION_LINE_BUFF)
        row.shift(np.array([-row.get_center()[0], baseline, 0.0]))
    return VGroup(*rows), len(rows)


def caption_bar(text_de: str, *, font_size: int | None = None, color: str = P_WHITE):
    """💬 German subtitle line, fixed at the very bottom, boxed for legibility against any backdrop.

    ``$…$`` segments of the clause are typeset as math on the text baseline; the same clause text is
    spoken through the lexicon in ``🔊️speech/🗣️lexicon``.

    Always ``CAPTION_FONT_SIZE`` — never shrink. Word-wraps to ``CAPTION_MAX_WIDTH``
    (and honours hand ``\\n``) so long clauses stay on-screen, center-aligned, with
    a fixed vertical gap between lines.
    """
    from manim import DOWN, VGroup, VectorizedPoint
    plain = _narration.plain_text(text_de)
    audience = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.👥️audience.🐍️")
    if not audience.subtitles_visible():
        return VGroup(VectorizedPoint([0, -4 + CAPTION_EDGE_BUFF, 0]))
    _manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
    CAPTION_FONT_SIZE = _manim_module.CAPTION_FONT_SIZE

    if font_size is None:
        font_size = CAPTION_FONT_SIZE

    label, n_lines = _caption_label(text_de, plain, font_size, color)
    if n_lines > CAPTION_MAX_LINES:
        raise ValueError(
            f"caption_bar wrapped to {n_lines} lines (max {CAPTION_MAX_LINES}); "
            f"split or shorten the German clause: {text_de!r}"
        )
    bg = window_frame(
        label.width + 4 * UI_SPACING, label.height + 2 * UI_SPACING,
        color=color, glass=True,
    )
    bg.move_to(label.get_center())
    bg._layout_zone = "caption_box"
    group = VGroup(bg, label)
    group.to_edge(DOWN, buff=CAPTION_EDGE_BUFF)
    group.set_x(0)
    group.set_z_index(10000)
    for line in label.get_family():
        line._layout_zone = "caption"
    return group


def swap_caption(scene, old, text_de: str, *, run_time: float = 0.35, **kwargs):
    """🔁 Swap the on-screen caption to the next clause's German subtitle; returns the new one.

    Fades out then in — not a simultaneous cross-fade. Two different
    sentences blended mid-transition render as doubled, overlapping text
    (reproduced while verifying ``3_heating/1_introduction/scene_1.py``); a
    sequential fade never overlaps two different strings on screen at once.

    Records ``scene._vo_caption_t0`` when the new caption is fully on screen so
    ``hold_for`` times speech from the real subtitle appearance, not from an
    inflated ``used=`` that backdates into the previous clause.
    """
    from manim import FadeIn, FadeOut

    new = caption_bar(text_de, **kwargs)
    half = run_time / 2
    scene.play(FadeOut(old), run_time=half)
    scene.play(FadeIn(new), run_time=half)
    scene._vo_caption_t0 = _scene_time(scene)
    return new


def carry_caption(scene, old, text_de: str, during, *, run_time: float = 0.35, **kwargs):
    """🌊 ``swap_caption`` for a picture in motion: ``during(seconds)`` returns the animations (air, heat) that keep running while the old subtitle leaves and the new one arrives, so a flow does not vanish and restart at every clause."""
    from manim import FadeIn, FadeOut

    new = caption_bar(text_de, **kwargs)
    half = run_time / 2
    scene.play(FadeOut(old), *during(half), run_time=half)
    scene.play(FadeIn(new), *during(half), run_time=half)
    scene._vo_caption_t0 = _scene_time(scene)
    return new
#endregion


#region Narration timing
# Every Beat embeds its own narration as an ordered list of
# (section_key, narration_en, subtitle_de) clauses — one list drives the TTS
# text, the on-screen German subtitle, AND exactly how many seconds each
# section needs. No hand-typed "hold this many seconds" guesses, no separate
# subtitle file that can drift out of sync with what's spoken.
NARRATION_WPS: float = 2.5  # spoken words per second, English VO
SUBTITLE_WPS: float = 2.2  # German subtitle VO (Gemini TTS)
SPEECH_BREATH: float = 0.35  # silence after a spoken clause
TOPIC_BREATH: float = 0.5  # extra silence before the next topic
# Educational on-screen reading is slower than TTS speech — full-series
# renders are often watched without muxed audio, so hold budgets must leave
# enough time to finish the German caption, not only to hear it.
SUBTITLE_READING_WPS: float = 1.6
SUBTITLE_MIN_SECONDS: float = 1.5  # floor for any non-empty caption

Clause = tuple[str, str, str]  # (section_key, narration_en, subtitle_de)
_VO_TIMING: dict[str, dict[str, float]] = {}


def load_vo_timing(manifest_path) -> None:
    """📥 Load measured per-clause durations from ``generate_audio.py`` (``vo_timing.json``).

    Merges into the global table so a full-series import of many scene modules
    keeps every beat's timings instead of the last file winning.
    """
    global _VO_TIMING
    from pathlib import Path
    import json

    path = Path(manifest_path)
    if not path.is_file():
        return
    data = json.loads(path.read_text(encoding="utf-8"))
    beats = data.get("beats") if isinstance(data, dict) else None
    if not isinstance(beats, dict):
        return
    for beat, timings in beats.items():
        if not isinstance(timings, dict):
            continue
        bucket = _VO_TIMING.setdefault(str(beat), {})
        for k, v in timings.items():
            bucket[str(k)] = float(v)


def narration_seconds(narration: list[Clause], key: str | None = None) -> float:
    """⏱️ Estimated spoken seconds for one clause (``key``) or the whole narration, in the runtime language (``SEMIO_TEACHING_LANGUAGE``)."""
    if language() == "de":
        words = sum(
            _spoken_word_count(text_de, "de", section) for section, _, text_de in narration
            if text_de.strip() and (key is None or section == key)
        )
        return round(words / SUBTITLE_WPS, 2)
    words = sum(_spoken_word_count(text_en, "en", section) for section, text_en, _ in narration if key is None or section == key)
    return round(words / NARRATION_WPS, 2)


def _spoken_word_count(text: str, language: str, key: str) -> int:
    """🗨️ Words the voice speaks for one clause, formulas included as spoken; failures name the clause."""
    try:
        return len(_lexicon.spoken_text(text, language).split())
    except _lexicon.SpeechError as error:
        raise ValueError(f"clause {key!r} ({language}): {error}") from None


def narration_text(narration: list[Clause], key: str | None = None) -> str:
    """📝 Join clauses' English text — legacy English VO string."""
    return " ".join(_narration.plain_text(text_en) for section, text_en, _ in narration if key is None or section == key)


def subtitle_narration_text(narration: list[Clause], key: str | None = None) -> str:
    """🎤 Join clauses' German subtitles as plain text (formulas as Unicode) — what the viewer reads."""
    return " ".join(
        _narration.plain_text(text_de) for section, _, text_de in narration
        if text_de.strip() and (key is None or section == key)
    )


def subtitle_text(narration: list[Clause], key: str) -> str:
    """📄 The selected display language for one caption clause; ``$…$`` TeX stays in the string for ``caption_bar``."""
    for section, text_en, text_de in narration:
        if section == key:
            return tr(text_en, text_de)
    raise KeyError(key)


def subtitle_read_seconds(narration: list[Clause], key: str | None = None) -> float:
    """📖 Minimum on-screen seconds to comfortably read the selected captions."""
    words = sum(
        _narration.caption_words(tr(text_en, text_de)) for section, text_en, text_de in narration
        if key is None or section == key
    )
    if words <= 0:
        return 0.0
    return round(max(words / SUBTITLE_READING_WPS, SUBTITLE_MIN_SECONDS), 2)


def hold_for(scene, narration: list[Clause], key: str, *, used: float = 0.0, min_wait: float = 0.3,
             during=None) -> float:
    """⏸️ Wait as long as this clause needs on screen, minus time already visible.

    ``during(run_time)`` may return animations that fill the remaining time instead
    of a frozen wait — heat keeps rippling, light keeps pulsing while the subtitle
    is read.

    Prefers ``scene._vo_caption_t0`` (set by ``swap_caption``) so speech lines up
    with the subtitle that is actually on screen. The ``used`` argument remains
    as a fallback for the first caption of a beat (before any swap).

    With recorded speech (``timing.json``) the clause lasts as long as its recording
    plus a short breath, longer after a clause listed in the scene's ``TOPIC_ENDS``.
    Without speech the budget is the larger of the language WPS estimate and the
    reading floor.
    """
    beat_id = vo_beat_id(scene)
    measured = _VO_TIMING.get(beat_id, {}).get(key)
    estimated = narration_seconds(narration, key)
    read_need = subtitle_read_seconds(narration, key)
    breath = SPEECH_BREATH + (TOPIC_BREATH if key in getattr(scene, "TOPIC_ENDS", ()) else 0.0)
    budget = measured + breath if measured else max(estimated, read_need)
    spent = getattr(scene, "_vo_spent", {})
    now = _scene_time(scene)
    t0 = getattr(scene, "_vo_caption_t0", None)
    if t0 is None:
        t0 = max(0.0, now - used)
        scene._vo_caption_t0 = t0
    visible = max(0.0, now - t0)
    charged = max(visible, spent.get(key, 0.0))
    remaining = max(min_wait, budget - charged)
    spent[key] = charged + remaining
    scene._vo_spent = spent
    _trace_clause(scene, key, start=t0, used=visible, remaining=remaining)
    check_layout(scene, key)
    anims = during(remaining) if during is not None else None
    if anims:
        scene.play(*anims, run_time=remaining)
    else:
        scene.wait(remaining, frozen_frame=False)
    return remaining
#endregion


#region VO trace
# The voiceover can only line up with the subtitles if we know when each
# subtitle actually appears in the rendered clip. ``used`` is by construction
# the seconds spent since this clause's caption faded in, so the clause starts
# at ``renderer.time - used``. Rendering with VO_TRACE=1 writes those marks to
# vo_trace.json next to the scene file; generate_audio.py --align then places
# each clause's speech at exactly that timestamp.
_VO_TRACE_ENABLED: bool = bool(__import__("os").environ.get("VO_TRACE"))
_VO_TRACE: dict[str, dict[str, dict[str, float]]] = {}
_VO_TRACE_PATHS: dict[str, str] = {}


def vo_beat_id(scene) -> str:
    """🎙️ Which beat's narration this scene is currently playing.

    The full-video runner replays every beat through one host ``Scene``, so the
    class name alone would merge all beats into a single timing bucket.
    """
    return getattr(scene, "vo_beat_id", None) or scene.__class__.__name__


def begin_vo_beat(scene, beat_id: str) -> None:
    """🎬 Point the host scene at ``beat_id``'s timings and clear the previous beat's spend."""
    scene.vo_beat_id = beat_id
    scene._vo_spent = {}
    scene._vo_caption_t0 = None


def _scene_time(scene) -> float:
    renderer = getattr(scene, "renderer", None)
    return float(getattr(renderer, "time", 0.0) or 0.0)


def _trace_clause(scene, key: str, *, start: float, used: float, remaining: float) -> None:
    if not _VO_TRACE_ENABLED:
        return
    import sys as _sys

    beat_id = vo_beat_id(scene)
    now = _scene_time(scene)
    marks = _VO_TRACE.setdefault(beat_id, {})
    if marks:
        prev_end = max(
            (float(m.get("start", 0.0)) + float(m.get("window", 0.0)) for m in marks.values()),
            default=0.0,
        )
        start = max(start, prev_end)
    mark = marks.get(key)
    if mark is None:
        marks[key] = {"start": round(max(0.0, start), 3), "window": round(used + remaining, 3)}
    else:
        mark["window"] = round(now + remaining - mark["start"], 3)
    module = _sys.modules.get(scene.__class__.__module__)
    scene_file = getattr(module, "__file__", None)
    if scene_file:
        _VO_TRACE_PATHS[beat_id] = scene_file


def _dump_vo_trace() -> None:
    if not _VO_TRACE:
        return
    import json
    from pathlib import Path

    for beat_id, marks in _VO_TRACE.items():
        scene_file = _VO_TRACE_PATHS.get(beat_id)
        if not scene_file:
            continue
        owner = Path(scene_file).resolve().parent
        output = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").output_root()
        from hashlib import sha256

        identity = sha256(owner.relative_to(_WORKSPACE_ROOT).as_posix().encode()).hexdigest()[:10]
        path = output / "trace" / identity / beat_id / "🔣️.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        payload = {"beats": {}}
        if path.is_file():
            try:
                existing = json.loads(path.read_text(encoding="utf-8"))
                if isinstance(existing.get("beats"), dict):
                    payload["beats"] = existing["beats"]
            except Exception:
                pass
        payload["beats"][beat_id] = marks
        path.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


__import__("atexit").register(_dump_vo_trace)
#endregion


#region Layout guard
# Text that overlaps other text, or text that has walked off the frame, is
# always a bug — never an intentional composition. ``hold_for`` runs this check
# at every clause boundary (the settled state of a beat) when the environment
# sets ``LAYOUT_CHECK=1``, so one render prints every offending pair instead of
# leaving them to be spotted by eye in a finished video.
FRAME_X_LIMIT: float = 7.05
FRAME_Y_LIMIT: float = 3.95
# Caption lines are exempt by zone, so two labels must keep a visible gap.
_OVERLAP_INSET: float = -0.02
_LAYOUT_CHECK_ENABLED: bool = bool(__import__("os").environ.get("LAYOUT_CHECK"))


def _visible_texts(scene) -> list:
    """🔍 Every on-screen ``Text`` mobject, glyph submobjects excluded."""
    from manim import Text

    found = []
    for mob in scene.mobjects:
        for sub in mob.get_family():
            if not isinstance(sub, Text):
                continue
            if sub.width <= 0.01 or sub.get_fill_opacity() < 0.05:
                continue
            found.append(sub)
    return found


def _box(mob) -> tuple[float, float, float, float]:
    return (mob.get_left()[0], mob.get_right()[0], mob.get_bottom()[1], mob.get_top()[1])


# The two fixed bottom zones, measured from FORMULA_PANEL_EDGE_BUFF and
# CAPTION_EDGE_BUFF. Beat content that reaches into either reads as touching the
# panel border even when no two glyphs technically overlap — the near-miss the
# pairwise test is too forgiving to catch.
FORMULA_BAND = (-2.80, -1.84)
CAPTION_BAND = (-4.00, -2.62)


def _zone(mob) -> str:
    return getattr(mob, "_layout_zone", "")


def _in_band(box, band) -> bool:
    _l, _r, bottom, top = box
    return top > band[0] and bottom < band[1]


_SAMPLE_STEP: float = 0.04
# A fixed-zone frame may hold its own text, but cuts through any other label.
_OWN_FRAME: dict[str, str] = {"formula_box": "formula", "caption_box": "caption"}
_FIXED_ZONES = frozenset({"formula", "formula_box", "caption", "caption_box"})
_TEXT_HIT_INSET: float = 0.0
_FILL_HIT_OPACITY: float = 0.25
_STROKE_HIT_OPACITY: float = 0.15


def _label_roots(scene):
    """🌱 Map every family member to its label root (outermost math box or ``Text``) and flag glyphs.

    Returns ``(roots, glyph_ids)``: parts of one typeset label never collide with
    each other, and the glyph outlines inside a ``Text`` are text, not graphics.
    """
    from manim import Text

    roots: dict[int, int] = {}
    glyph_ids: set[int] = set()

    def walk(mob, root, in_text):
        if root is None and (hasattr(mob, "base") or isinstance(mob, Text)):
            root = id(mob)
        if root is not None:
            roots.setdefault(id(mob), root)
        if in_text:
            glyph_ids.add(id(mob))
        for sub in mob.submobjects:
            walk(sub, root, in_text or isinstance(mob, Text))

    for mob in scene.mobjects:
        walk(mob, None, False)
    return roots, glyph_ids


def _stroke_samples(mob) -> np.ndarray:
    """📍 Points every ``_SAMPLE_STEP`` along a mobject's own bezier path."""
    pts = mob.points
    if len(pts) < 4:
        return np.zeros((0, 3))
    curves = pts[: len(pts) // 4 * 4].reshape(-1, 4, 3)
    t = np.linspace(0.0, 1.0, 9)[:, None]
    basis = np.stack([(1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t ** 2, t ** 3], axis=1)[..., 0]
    poly = np.einsum("tk,ckd->ctd", basis, curves).reshape(-1, 3)
    seg = np.linalg.norm(np.diff(poly, axis=0), axis=1)
    total = float(seg.sum())
    if total <= 1e-6:
        return poly[:1]
    cum = np.concatenate([[0.0], np.cumsum(seg)])
    s = np.linspace(0.0, total, max(2, int(total / _SAMPLE_STEP) + 1))
    return np.stack([np.interp(s, cum, poly[:, k]) for k in range(3)], axis=1)


def _visible_graphics(scene, roots, glyph_ids):
    """👁️ Drawn shapes with a visible stroke or fill — never glyphs."""
    from manim import VMobject

    found = []
    for mob in scene.mobjects:
        for sub in mob.get_family():
            if id(sub) in glyph_ids or not isinstance(sub, VMobject) or len(sub.points) < 4:
                continue
            stroke = sub.get_stroke_opacity() if sub.get_stroke_width() > 0.3 else 0.0
            fill = sub.get_fill_opacity()
            if stroke < _STROKE_HIT_OPACITY and fill < _FILL_HIT_OPACITY:
                continue
            found.append((sub, stroke, fill, roots.get(id(sub))))
    return found


def _describe(mob) -> str:
    return f"{type(mob).__name__}@({mob.get_center()[0]:.2f},{mob.get_center()[1]:.2f})"


def layout_conflicts(scene) -> list[str]:
    """🚧 Overlapping, off-frame, or reserved-zone text in the current frame.

    Besides text-on-text it flags a line or outline running *through* a label
    and a filled object (bulb, dot, block) sitting partly under a label — a
    backdrop that fully contains the label is fine.
    """
    texts = _visible_texts(scene)
    roots, glyph_ids = _label_roots(scene)
    issues: list[str] = []
    caption_lines = [m for m in texts if _zone(m) == "caption"]
    if len(caption_lines) > CAPTION_MAX_LINES:
        issues.append(f"caption has {len(caption_lines)} lines (max {CAPTION_MAX_LINES}) "
                      f"{getattr(caption_lines[0], 'text', '?')!r}")
    panel_on_screen = any(_zone(m) == "formula" for m in texts)
    for mob in texts:
        zone = _zone(mob)
        if zone:
            continue
        box = _box(mob)
        if panel_on_screen and _in_band(box, FORMULA_BAND):
            issues.append(
                f"in formula zone {getattr(mob, 'text', '?')!r} "
                f"@({mob.get_center()[0]:.2f},{mob.get_center()[1]:.2f})"
            )
        if _in_band(box, CAPTION_BAND):
            issues.append(
                f"in caption zone {getattr(mob, 'text', '?')!r} "
                f"@({mob.get_center()[0]:.2f},{mob.get_center()[1]:.2f})"
            )
    for mob in texts:
        left, right, bottom, top = _box(mob)
        if left < -FRAME_X_LIMIT or right > FRAME_X_LIMIT or bottom < -FRAME_Y_LIMIT or top > FRAME_Y_LIMIT:
            issues.append(f"off-frame {getattr(mob, 'text', '?')!r} at x[{left:.2f},{right:.2f}] y[{bottom:.2f},{top:.2f}]")
    for i, first in enumerate(texts):
        a_l, a_r, a_b, a_t = _box(first)
        for second in texts[i + 1:]:
            if roots.get(id(first)) == roots.get(id(second)) and roots.get(id(first)) is not None:
                continue
            if _zone(first) == "caption" and _zone(second) == "caption":
                continue
            b_l, b_r, b_b, b_t = _box(second)
            dx = min(a_r, b_r) - max(a_l, b_l) - 2 * _OVERLAP_INSET
            dy = min(a_t, b_t) - max(a_b, b_b) - 2 * _OVERLAP_INSET
            if dx > 0 and dy > 0:
                issues.append(
                    f"overlap {getattr(first, 'text', '?')!r} @({first.get_center()[0]:.2f},{first.get_center()[1]:.2f}) × "
                    f"{getattr(second, 'text', '?')!r} @({second.get_center()[0]:.2f},{second.get_center()[1]:.2f}) "
                    f"by {dx:.2f}×{dy:.2f} units"
                )
    graphics = _visible_graphics(scene, roots, glyph_ids)
    if not graphics:
        return issues
    g_boxes = np.array([_box(g) for g, *_ in graphics])
    frames = [(g, b) for (g, *_), b in zip(graphics, g_boxes) if _zone(g) in _OWN_FRAME]
    for frame, (f_l, f_r, f_b, f_t) in frames:
        for (g, *_), (g_l, g_r, g_b, g_t) in zip(graphics, g_boxes):
            if _zone(g) in _FIXED_ZONES:
                continue
            if g_r > f_l and g_l < f_r and g_t > f_b and g_b < f_t:
                issues.append(f"object touches {_zone(frame)} × {_describe(g)}")
    if not texts:
        return issues
    samples: dict[int, np.ndarray] = {}
    for text in texts:
        t_root = roots.get(id(text))
        l, r, b, t = _box(text)
        l, r, b, t = l + _TEXT_HIT_INSET, r - _TEXT_HIT_INSET, b + _TEXT_HIT_INSET, t - _TEXT_HIT_INSET
        if r <= l or t <= b:
            continue
        near = np.nonzero(
            (g_boxes[:, 1] >= l) & (g_boxes[:, 0] <= r) & (g_boxes[:, 3] >= b) & (g_boxes[:, 2] <= t)
        )[0]
        name = getattr(text, "text", "?")
        where = f"@({text.get_center()[0]:.2f},{text.get_center()[1]:.2f})"
        for k in near:
            g, stroke, fill, g_root = graphics[k]
            if g_root is not None and g_root == t_root:
                continue
            if _OWN_FRAME.get(_zone(g)) == _zone(text):
                continue
            g_l, g_r, g_b, g_t = g_boxes[k]
            contains = g_l <= l and g_r >= r and g_b <= b and g_t >= t
            if fill >= _FILL_HIT_OPACITY and not contains:
                issues.append(f"object under {name!r} {where} × {_describe(g)}")
                continue
            if stroke < _STROKE_HIT_OPACITY:
                continue
            if k not in samples:
                samples[k] = _stroke_samples(g)
            pts = samples[k]
            if len(pts) and ((pts[:, 0] > l) & (pts[:, 0] < r) & (pts[:, 1] > b) & (pts[:, 1] < t)).any():
                issues.append(f"line through {name!r} {where} × {_describe(g)}")
    return issues


def check_layout(scene, label: str = "") -> list[str]:
    """🚨 Print this frame's collisions once each, stamped with the scene time — only when ``LAYOUT_CHECK=1``."""
    if not _LAYOUT_CHECK_ENABLED:
        return []
    issues = layout_conflicts(scene)
    seen = scene.__dict__.setdefault("_layout_seen", set())
    for issue in issues:
        key = (vo_beat_id(scene), issue.split(" × ")[0].split(" @")[0], issue.split(" × ")[-1].split("@")[0])
        if key in seen:
            continue
        seen.add(key)
        print(f"[LAYOUT] {vo_beat_id(scene)} t={_scene_time(scene):.1f}s {label}: {issue}")
    return issues


def _install_play_probe() -> None:
    """🔬 With ``LAYOUT_CHECK=1`` every ``Scene.play`` ends with a layout check, not only clause holds."""
    from manim import Scene

    if getattr(Scene.play, "_layout_probe", False):
        return
    original = Scene.play

    def play(self, *args, **kwargs):
        result = original(self, *args, **kwargs)
        check_layout(self, "play")
        return result

    play._layout_probe = True
    Scene.play = play


if _LAYOUT_CHECK_ENABLED:
    _install_play_probe()
#endregion
