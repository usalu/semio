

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


_cursor_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation.🖱️interaction.🎬️scene.🐍️")
cursor_click = _cursor_module.cursor_click

_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
apply_scene_style = _manim_module.apply_scene_style
section_heading = _manim_module.section_heading
BEAT_SUBTITLE_FADE = _manim_module.BEAT_SUBTITLE_FADE
centered_body_text = _manim_module.centered_body_text
BODY_FONT_SIZE = _manim_module.BODY_FONT_SIZE
LABEL_FONT_SIZE = _manim_module.LABEL_FONT_SIZE
FORMULA_FONT_SIZE = _manim_module.FORMULA_FONT_SIZE
_manim_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
_staffage_width = _manim_module.staffage_width
room_metre = _manim_module.room_metre
P_PRIMARY = _manim_module.P_PRIMARY
section_material = _manim_module.section_material
window_frame = _manim_module.window_frame
P_DEEP_DARK = _manim_module.P_DEEP_DARK
P_WHITE = _manim_module.P_WHITE
P_CYAN = _manim_module.P_CYAN
P_TEAL = _manim_module.P_TEAL
P_ORANGE = _manim_module.P_ORANGE
P_YELLOW = _manim_module.P_YELLOW
P_RED = _manim_module.P_RED
P_BLUE = _manim_module.P_BLUE
lamella_faces = _manim_module.lamella_faces
P_GREEN = _manim_module.P_GREEN
SAFE_TOP = _manim_module.SAFE_TOP
NOTE_BAND_Y = _manim_module.NOTE_BAND_Y
radiation_ray = _manim_module.radiation_ray
smooth_path = _manim_module.smooth_path
flow_guides = _manim_module.flow_guides
animate_flows = _manim_module.animate_flows
flow_animation = _manim_module.flow_animation
meter = _manim_module.meter
set_meter = _manim_module.set_meter
side_labels = _manim_module.side_labels
math_text = _manim_module.math_text
math_row = _manim_module.math_row
formula_panel = _manim_module.formula_panel
highlight_param = _manim_module.highlight_param
dim_arrow = _manim_module.dim_arrow
caption_bar = _manim_module.caption_bar
swap_caption = _manim_module.swap_caption
fade_through = _manim_module.fade_through
in_place = _manim_module.in_place
hold_for = _manim_module.hold_for
subtitle_text = _manim_module.subtitle_text
tr = _manim_module.tr
_references = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📚️references.🐍️")
_example = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
TRANSITIONS = Path(__file__).resolve().parent / "🔀️transitions" / "🔣️.json"
label_number = _manim_module.label_number
load_vo_timing = _manim_module.load_vo_timing
begin_vo_beat = _manim_module.begin_vo_beat

# 🗣️ Measured clause durations live in vo_timing.json.
_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(_Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)

TITLE_DE = "Physikalische Grundlagen"
PANEL_MAX_WIDTH = 11.6
PANEL_EDGE = 1.78
KWH_HOUSE_SCALE = 1.1
KWH_HOUSE_X = -3.9
KWH_GROUND_Y = -1.45
KWH_PERSON_X = -0.6
KWH_BUBBLE_LEFT = 0.3
KWH_BUBBLE_Y = -0.3
KWH_BUBBLE_PAD = (0.55, 0.45)
KWH_SECTION_METRE = 1.0
KWH_SILL_M = 0.9
KWH_FLOOR_Y = -1.2
KWH_COIL_METRE = 2.8
WINTER_SUN = np.radians(20.0)
SOURCES_READ_S = 4.0


#region Shared helpers
#region Numbers and typeset labels
def _place(mob, at, edge: str = "center"):
    """📌 Sit a typeset box on a baseline point; ``edge`` picks which side lands on ``at``."""
    at = np.array(at, dtype=float)
    x = {"left": mob.get_left()[0], "right": mob.get_right()[0], "center": mob.get_center()[0]}[edge]
    mob.shift(np.array([at[0] - x, at[1] - mob.base.get_center()[1], 0.0]))
    return mob


def _m(src: str, at=None, *, size: float = BODY_FONT_SIZE, color: str = P_WHITE, edge: str = "center"):
    """∑ Typeset label, optionally placed on a baseline point."""
    mob = math_text(src, font_size=size, color=color)
    return _place(mob, at, edge) if at is not None else mob


def _word_over_value(word: str, value: str, at, *, size: float = BODY_FONT_SIZE, color: str = P_WHITE, edge: str = "right"):
    """🏷️ Two stacked right-aligned lines — a quantity name over its symbol and value — ending on ``at``."""
    top = _m(rf"\text{{{word}}}", size=size, color=color)
    low = _m(value, size=size, color=color)
    group = VGroup(top, low).arrange(DOWN, buff=0.1, aligned_edge=RIGHT if edge == "right" else LEFT)
    anchor = np.array(at, dtype=float)
    x = group.get_right()[0] if edge == "right" else group.get_left()[0]
    return group.shift(np.array([anchor[0] - x, anchor[1] - group.get_center()[1], 0.0]))


def _readout(fn, at, *, size: float = BODY_FONT_SIZE, color: str = P_WHITE, edge: str = "left"):
    """📟 Live label redrawn every frame from ``fn()`` — the number is read off the geometry."""
    return always_redraw(lambda: _m(fn(), at, size=size, color=color, edge=edge))


def _grown(label, share):
    """🫥 Tie a live value to the 0–1 tracker ``share`` that grows its bar: a number never stands beside a bar that is not there yet."""
    return label.add_updater(lambda m: m.set_opacity(float(np.clip(share.get_value() / 0.12, 0.0, 1.0))), call_updater=True)


def _panel(parts, *, color: str = P_PRIMARY, size: float = FORMULA_FONT_SIZE, edge_buff: float = PANEL_EDGE):
    """🧮 Typeset formula in the fixed bottom panel, shrunk only when it would overrun the frame."""
    row, items = math_row(parts, font_size=size, buff=0.24)
    if row.width > PANEL_MAX_WIDTH:
        row.scale(PANEL_MAX_WIDTH / row.width)
    row, box = formula_panel(row, color=color, edge_buff=edge_buff)
    return row, box, items


def _fill_panel(scene, stage, prefix, panel, sources, *, run_time: float = 1.2, fly: bool = True,
               hide_sources: bool = False):
    """🧲 Bring source values into their empty panel slots first, then reveal the rest of the formula and its box.

    ``fly`` morphs a copy along a clear path; without it the source pulses while its slot appears in the
    same colour — used whenever a straight flight would cross the drawing.
    ``hide_sources`` fades the origin glyphs as the copies leave so nothing stays stranded mid-frame.
    """
    row, box, items = panel
    targets = [items[key] for key in sources]
    rest = VGroup(*[m for m in row.submobjects if all(m is not t for t in targets)])
    ease = rate_functions.ease_in_out_sine
    if fly:
        copies = {key: src.copy() for key, src in sources.items()}
        for copy in copies.values():
            scene.add(copy)
            for part in copy.get_family():
                part._layout_zone = "formula"
        leave = [copies[key].animate(rate_func=ease).move_to(items[key].get_center()) for key in sources]
        if hide_sources:
            leave.extend(FadeOut(src, rate_func=ease) for src in sources.values())
        scene.play(*leave, run_time=run_time * 0.55)
        scene.play(*[stage.transition(f"{prefix}.{key}", source=copies[key], target=items[key]) for key in sources],
                   run_time=run_time * 0.45, rate_func=ease)
        for copy in copies.values():
            if copy in scene.mobjects:
                scene.remove(copy)
        if hide_sources:
            for src in sources.values():
                if src in scene.mobjects:
                    scene.remove(src)
    else:
        scene.play(*[Indicate(src, scale_factor=1.15) for src in sources.values()],
                   *[FadeIn(items[key], scale=1.3) for key in sources], run_time=run_time, rate_func=ease)
    scene.play(FadeIn(rest, rate_func=rate_functions.ease_out_sine), Create(box), run_time=max(0.9, run_time * 0.45))


def _glow(mob, color: str = P_WHITE):
    """🔆 Pulse a formula term or label by colour alone: it never grows into its neighbours or its frame."""
    return Indicate(mob, color=color, scale_factor=1.0)


def _dim_across(start, end, color: str = P_YELLOW):
    """↔️ Horizontal ``dim_arrow`` with upright end ticks, so the span ends exactly at its two marks instead of overshooting them."""
    span = dim_arrow(start, end, color=color)
    for tick in span[1]:
        tick.rotate(PI / 2)
    return span


def _swap_panel(scene, old, new, *, run_time: float = 0.8):
    """🔁 Replace one formula panel with the next."""
    scene.play(FadeOut(old[0]), FadeOut(old[1]), run_time=run_time / 2)
    scene.play(FadeIn(new[0]), Create(new[1]), run_time=run_time / 2)
    return new


def _reveal(scene, *mobs, run_time: float = 0.35):
    """✨ Fade readouts and labels in — nothing pops onto the screen unannounced."""
    scene.play(*[FadeIn(m.update(), shift=UP * 0.05) for m in mobs], run_time=run_time)


def _until(scene, second: float, during=None):
    """⏳ Keep the picture until this second of the running clause, so that the next reveal meets its spoken word."""
    left = second - (float(scene.renderer.time) - scene._vo_caption_t0)
    if left <= 0.05:
        return
    anims = during(left) if during else None
    if anims:
        scene.play(*anims, run_time=left)
    else:
        scene.wait(left, frozen_frame=False)
#endregion


#region Charts
def _axes(origin, x_len: float, y_len: float, x_label: str, y_label: str, *, color: str = P_WHITE, beside: bool = False):
    """📐 Axis cross with arrow tips and typeset axis names; ``beside`` sets the x name right of the arrow tip instead of under it, where a last tick label would meet it."""
    o = np.array(origin, dtype=float)
    x_ax = Arrow(o, o + RIGHT * x_len, buff=0, stroke_width=2.4, color=color,
                 tip_length=0.15, max_tip_length_to_length_ratio=0.06)
    y_ax = Arrow(o, o + UP * y_len, buff=0, stroke_width=2.4, color=color,
                 tip_length=0.15, max_tip_length_to_length_ratio=0.08)
    xl = _m(x_label, size=LABEL_FONT_SIZE, color=color)
    xl.next_to(x_ax.get_end(), RIGHT, buff=0.16) if beside else xl.next_to(x_ax.get_end(), DOWN, buff=0.14).align_to(x_ax.get_end(), RIGHT)
    yl =_m(y_label, size=LABEL_FONT_SIZE, color=color)
    yl.next_to(y_ax.get_end(), RIGHT, buff=0.14)
    return {"o": o, "x": x_ax, "y": y_ax, "xl": xl, "yl": yl, "group": VGroup(x_ax, y_ax, xl, yl)}


_DECADE_WORDS = {0: "eins", 3: "Tausend", 6: "Million", 9: "Milliarde", 12: "Billion", 15: "Billiarde"}
_SI_PREFIXES = {0: ("", ""), 3: ("k", "Kilo"), 6: ("M", "Mega"), 9: ("G", "Giga"), 12: ("T", "Tera"), 15: ("P", "Peta")}
_DECADE_EN = {0: "one", 3: "thousand", 6: "million", 9: "billion", 12: "trillion", 15: "quadrillion"}
_PREFIX_EN = {"Kilo": "kilo", "Mega": "mega", "Giga": "giga", "Tera": "tera", "Peta": "peta"}


def _decade_row(e: int, *, x_right: float, y: float, unit: str, base: str, shift: int, note_size: float = 17):
    """🔟 One decade rung: ``10^e unit = 1 000…`` with the zeros lit, their count, and the number word with the SI prefix."""
    groups = ([e % 3] if e % 3 else []) + [3] * (e // 3)
    parts = [("pow", rf"10^{{{e}}}\,\mathrm{{{unit}}}", P_WHITE), (None, "=", P_WHITE), ("one", "1", P_WHITE)]
    parts += [(f"z{i}", "0" * n, P_YELLOW) for i, n in enumerate(groups)]
    row, items = math_row(parts, font_size=LABEL_FONT_SIZE, buff=0.11)
    _place(row, np.array([x_right, y - 0.07, 0.0]), "right")
    symbol, name = _SI_PREFIXES[e + shift]
    zeros = tr("zeros", "Nullen")
    count = _m(rf"{e}\;\text{{{zeros}}}", size=note_size, color=P_YELLOW)
    full = e + shift
    prefix_count = count if not shift else _m(rf"{full}\;\text{{{zeros}}}", size=note_size, color=P_YELLOW)
    names = _m(rf"\text{{{tr(_DECADE_EN[full], _DECADE_WORDS[full])}}}\;\mathrm{{{base}}} = 1\;\textcolor{{{P_PRIMARY}}}{{\mathrm{{{symbol}}}}}\mathrm{{{base}}}"
               rf"\;\;\textcolor{{{P_PRIMARY}}}{{\text{{{tr(_PREFIX_EN.get(name, 'unit'), name or 'Einheit')}}}}}", size=note_size)
    # Zeros beat: park the yellow count just left of the number line (next to the digits it counts).
    _place(count, np.array([row.get_left()[0] - 0.16, y - 0.07, 0.0]), "right")
    # Prefix beat will slide count beside names against the tick.
    _place(names, np.array([x_right, y - 0.07, 0.0]), "right")
    return {"e": e, "line": row, "pow": items["pow"], "one": items["one"], "zeros": [items[f"z{i}"] for i in range(len(groups))],
            "count": count, "prefix_count": prefix_count, "names": names, "x_right": x_right}


def _log_ladder(lo: float, hi: float, *, x: float, y_lo: float, y_hi: float, unit: str, base: str, shift: int,
                step: int = 3, note_size: float = 17):
    """📶 Vertical decade scale — every factor ten is one equal step, so a tealight and the world share one axis.

    Each major rung carries its power of ten, the written-out number with its zeros, and the SI prefix
    (``shift`` is the power of ten between ``unit`` and the unprefixed ``base`` unit: kWh → Wh is 3).
    """
    axis = Line(np.array([x, y_lo, 0.0]), np.array([x, y_hi, 0.0]), color=P_PRIMARY, stroke_width=3)

    def y_of(value: float) -> float:
        return y_lo + (np.log10(value) - lo) / (hi - lo) * (y_hi - y_lo)

    ticks, rows = VGroup(), []
    for e in range(int(np.ceil(lo)), int(np.floor(hi)) + 1):
        y = y_of(10.0 ** e)
        major = e % step == 0
        ticks.add(Line(np.array([x - (0.16 if major else 0.08), y, 0.0]), np.array([x, y, 0.0]),
                       color=P_WHITE, stroke_width=2.0 if major else 1.2))
        if major:
            rows.append(_decade_row(e, x_right=x - 0.24, y=y, unit=unit, base=base, shift=shift, note_size=note_size))
    texts = VGroup(*[VGroup(r["line"], r["count"], r["names"]) for r in rows])
    return {"axis": axis, "ticks": ticks, "rows": rows, "group": VGroup(axis, ticks, texts),
            "y_of": y_of, "x": x, "unit": unit, "shown_powers": []}


def _reveal_zeros(scene, ladder, *, run_time: float = 1.1, at=()):
    """0️⃣ Climb the rungs, each at its spoken second ``at``: each number grows its zeros one thousand-block at a time, then states how many there are."""
    for row, second in zip(ladder["rows"], at or (0.0,) * len(ladder["rows"]), strict=True):
        _until(scene, second)
        scene.play(FadeIn(row["pow"], shift=RIGHT * 0.1), FadeIn(row["line"][1]), FadeIn(row["one"]),
                   run_time=run_time * 0.4)
        blocks = row["zeros"]
        if blocks:
            scene.play(LaggedStart(*[FadeIn(z, scale=1.4) for z in blocks], lag_ratio=0.5),
                       FadeIn(row["count"], shift=UP * 0.05), run_time=run_time)
        else:
            scene.play(FadeIn(row["count"], shift=UP * 0.05), run_time=run_time * 0.4)


def _reveal_prefixes(scene, ladder, *, run_time: float = 0.7, at=(), pulse: bool = True):
    """🏷️ Swap the long numbers for names, each at its spoken second ``at``: zeros and powers step aside and each name states how many base units it holds, with that number's zeros beside it; ``pulse`` lights that number once."""
    rows = ladder["rows"]
    gone = [m for r in rows for m in (r["line"][1], r["one"], *r["zeros"], r["pow"], *([] if r["prefix_count"] is r["count"] else [r["count"]]))]
    scene.play(*[FadeOut(m) for m in gone], run_time=0.8)
    scene.remove(*gone)
    for m in gone:
        m.set_opacity(0.0)
    for r, second in zip(rows, at or (0.0,) * len(rows), strict=True):
        _until(scene, second)
        y = float(ladder["y_of"](10.0 ** r["e"]) - 0.07)
        gap = 0.14
        _place(r["names"], np.array([r["x_right"], y, 0.0]), "right")
        target = r["prefix_count"].copy()
        _place(target, np.array([r["names"].get_left()[0] - gap, y, 0.0]), "right")
        if r["prefix_count"] is r["count"]:
            counting = [r["count"].animate.move_to(target.get_center())]
        else:
            r["prefix_count"].move_to(target.get_center())
            counting = [FadeIn(r["prefix_count"])]
        scene.play(*counting, run_time=run_time / 2)
        scene.play(FadeIn(r["names"], shift=LEFT * 0.08), run_time=run_time / 2)
        if pulse:
            scene.play(Indicate(r["prefix_count"], color=P_YELLOW, scale_factor=1.08), run_time=0.35)


def _collapse_rows(scene, ladder, *, run_time: float = 0.7):
    """🧹 Swap every rung label for its power of ten, so each example can be read off a numbered scale."""
    scrap = [m for r in ladder["rows"] for m in (r["count"], r["prefix_count"], r["names"], r["line"][1], r["one"], *r["zeros"])]
    scene.play(*[FadeOut(m) for m in scrap if m in scene.mobjects or m.get_fill_opacity() > 0], run_time=run_time / 2)
    scene.remove(*scrap)
    for m in scrap:
        m.set_opacity(0.0)
    _show_ladder_powers(scene, ladder, run_time=run_time)


def _show_ladder_powers(scene, ladder, *anims, run_time: float = 0.9):
    """📐 Mint fresh decade powers beside the axis so nothing left over from the zeros beat can ghost."""
    shown = []
    for r in ladder["rows"]:
        y = float(ladder["y_of"](10.0 ** r["e"]) - 0.07)
        p = _m(rf"10^{{{r['e']}}}\,\mathrm{{{ladder['unit']}}}", size=LABEL_FONT_SIZE, color=P_WHITE)
        _place(p, np.array([r["x_right"], y, 0.0]), "right")
        shown.append(p)
    ladder["shown_powers"] = shown
    scene.play(*[FadeIn(p, shift=RIGHT * 0.05) for p in shown], *anims, run_time=run_time)


def _ladder_marks(ladder, entries, *, x_text: float, gap: float = 0.07, bottom: float = -1.7, top: float = 2.3):
    """📍 Rung dots with labels dodged apart so neighbouring values stay readable."""
    x_axis = ladder["x"]
    dots, labels, ys = [], [], []
    for value, src, color in entries:
        y = ladder["y_of"](value)
        dots.append(Dot(np.array([x_axis, y, 0.0]), radius=0.065, color=color))
        labels.append(_m(src, size=LABEL_FONT_SIZE, color=color))
        ys.append(y)
    placed = list(ys)
    order = sorted(range(len(placed)), key=lambda i: -placed[i])
    for a, b in zip(order, order[1:]):
        need = (labels[a].height + labels[b].height) / 2 + gap
        placed[b] = min(placed[b], placed[a] - need)
    under = bottom - (placed[order[-1]] - labels[order[-1]].height / 2)
    if under > 0:
        placed = [p + under for p in placed]
    over = placed[order[0]] + labels[order[0]].height / 2 - top
    if over > 0:
        placed = [p - over for p in placed]
    leaders = []
    for i, label in enumerate(labels):
        label.move_to(np.array([x_text + label.width / 2, placed[i], 0.0]))
        leaders.append(Line(np.array([x_axis + 0.09, ys[i], 0.0]), np.array([x_text - 0.08, placed[i], 0.0]),
                            color=entries[i][2], stroke_width=1.3, stroke_opacity=0.6))
    return dots, labels, leaders
#endregion


#region Particle flow with variable speed
def _gradient(stops):
    """🎨 Piecewise colour ramp over ``u`` in [0, 1] — ``stops`` are ``(u, colour)``."""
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


def _paced_particles(streams, *, waves: int = 6, cycles: float = 2.0, radius: float = 0.055, start: float = 0.0, **kwargs):
    """🌀 Particles whose speed follows ``speed(i, u)`` along each path — continuity made visible.

    ``streams`` holds ``(paths, colour, speed, colour_fn, closed)``, optionally followed by a per-stream particle
    count; ``speed``, ``colour_fn`` and ``closed`` may be ``None``/``False``. ``start`` is the phase already run, so consecutive
    plays of one machine continue without a jump.
    """
    us = np.linspace(0.0, 1.0, 241)
    dots, meta = VGroup(), []
    for paths, color, speed, color_fn, closed, *count in streams:
        n = count[0] if count else waves
        for i, path in enumerate(paths):
            g = np.array([max(1e-3, speed(i, u)) if speed else 1.0 for u in us])
            tau = np.concatenate([[0.0], np.cumsum(0.5 * (1.0 / g[1:] + 1.0 / g[:-1]) * np.diff(us))])
            tau /= tau[-1]
            for w in range(n):
                dot = Dot(radius=radius, color=color, stroke_width=0)
                dot.set_fill(color, opacity=0.0)
                dot.move_to(path.point_from_proportion(0.0))
                dots.add(dot)
                meta.append((path, tau, (w / n + 0.37 * i / n) % 1.0, color, color_fn, closed))

    def update(group, alpha):
        for dot, (path, tau, offset, color, color_fn, closed) in zip(group, meta):
            t = (start + alpha * cycles + offset) % 1.0
            u = float(np.interp(t, tau, us))
            dot.move_to(path.point_from_proportion(u))
            fade = 1.0 if closed else min(1.0, t / 0.06, (1.0 - t) / 0.08)
            dot.set_fill(color_fn(u) if color_fn else color, opacity=max(0.0, fade))

    return UpdateFromAlphaFunc(dots, update, remover=True, rate_func=linear, **kwargs)


def _live_flow(streams, *, period: float, **kwargs):
    """♾️ The particles of ``_paced_particles`` as an object that runs through scene time, one pass per ``period`` seconds, from the moment it is added until it is faded out: a machine that works does not stop while a caption changes."""
    driver = _paced_particles(streams, cycles=1.0, **kwargs)
    dots, state = driver.mobject.set_z_index(6), {"passes": 0.0, "shown": 0.0}

    def tick(group, dt):
        state["passes"] += dt / period
        state["shown"] = min(1.0, state["shown"] + 2.0 * dt)
        driver.update_function(group, state["passes"])
        if state["shown"] < 1.0:
            for dot in group:
                dot.set_fill(opacity=dot.get_fill_opacity() * state["shown"])

    return dots.add_updater(tick)


def _paced_flow(scene, streams, *, run_time: float = 3.0, extra=None, **kwargs):
    """▶️ Play ``_paced_particles`` for ``run_time``, together with ``extra``."""
    scene.play(_paced_particles(streams, **kwargs), *(extra or []), run_time=run_time, rate_func=linear)
#endregion


#region Light beams and wave packets
def _beam(start, end, color=P_YELLOW, opacity: float = 0.85, width: float = 2.4):
    """━ Straight light beam — sunlight arrives as parallel rays (same look as Cooling Teil 4)."""
    return Line(np.array(start, dtype=float), np.array(end, dtype=float), color=color, stroke_width=width,
                stroke_opacity=opacity)


def _wave_points(corners, wavelength: float, amp: float):
    """🌊 Points of a sinusoidal ray along a polyline, tapering to the exact ends — only the magnifier draws radiation as a wave."""
    corners = [np.array(c, dtype=float) for c in corners]
    segs = [(a, b, float(np.linalg.norm(b - a))) for a, b in zip(corners[:-1], corners[1:])]
    total = sum(length for _, _, length in segs)
    pts, done = [], 0.0
    for a, b, length in segs:
        u = (b - a) / length
        n = np.array([-u[1], u[0], 0.0])
        for t in np.linspace(0.0, length, max(4, int(length / wavelength * 12)), endpoint=False):
            s_ = done + t
            fade = min(wavelength, 0.3)
            taper = min(1.0, s_ / fade, (total - s_) / fade)
            pts.append(a + u * t + n * amp * taper * np.sin(TAU * s_ / wavelength))
        done += length
    pts.append(corners[-1])
    return pts


def _wave(corners, wavelength: float, color=P_YELLOW, *, amp: float = 0.1, width: float = 3.0):
    """〰️ Wavy ray from ``corners`` — a short wavelength is a tight ripple, a long one a stretched swell of the same height."""
    mob = VMobject(color=color, stroke_width=width)
    mob.set_points_smoothly(_wave_points(corners, wavelength, amp))
    return mob


def _mirror(direction, surface_angle: float):
    """🪞 Reflect a ray direction off a flat surface tilted by ``surface_angle`` radians."""
    u = np.array([np.cos(surface_angle), np.sin(surface_angle), 0.0])
    n = np.array([-u[1], u[0], 0.0])
    return direction - 2.0 * float(np.dot(direction, n)) * n


def _sun_rays(sun_c, glass_x: float, ys, land_y: float, *, gap: float = 0.5):
    """☀️ Parallel straight sun rays aimed through a glazing at ``glass_x`` — bright outside, dimmer past the glass.

    Every ray shares the direction from the sun to the middle hit, starts ``gap`` clear of the sun's centre and
    lands on the surface at ``land_y``.
    """
    sun_c = np.array(sun_c, dtype=float)
    hits = [np.array([glass_x, y, 0.0]) for y in ys]
    aim = np.mean(hits, axis=0) - sun_c
    aim /= np.linalg.norm(aim)
    starts = [h - aim * (float(np.dot(h - sun_c, aim)) - gap) for h in hits]
    lands = [h + aim * (land_y - h[1]) / aim[1] for h in hits]
    out = VGroup(*[radiation_ray(s, h) for s, h in zip(starts, hits)])
    inside = VGroup(*[radiation_ray(h, p, stroke_width=2.0).set_stroke(opacity=0.5) for h, p in zip(hits, lands)])
    return {"out": out, "in": inside, "group": VGroup(out, inside), "starts": starts, "hits": hits, "lands": lands}


def _shine(rays, *, lag: float = 0.2):
    """🔦 Draw each ray from the sun to the glass, then on through it."""
    return LaggedStart(*[Succession(Create(o, rate_func=linear), Create(i, rate_func=linear))
                         for o, i in zip(rays["out"], rays["in"])], lag_ratio=lag)


def _ripples(centers, *, r_max: float = 0.8, rings: int = 3, cycles: float = 2.0, color=P_RED, down: bool = False):
    """🌡️ Diffuse long-wave emission — half-rings spread from warm surface points in every direction and fade.

    ``down`` emits from a ceiling into the room below instead of from a floor into the room above.
    """
    centers = [np.array(c, dtype=float) for c in centers]
    start = PI if down else 0.0
    arcs = VGroup(*[Arc(radius=0.05, start_angle=start, angle=PI, arc_center=c, color=color, stroke_width=2)
                    for c in centers for _ in range(rings)])

    def update(group, alpha):
        ramp = min(1.0, alpha * 8, (1.0 - alpha) * 8)
        for i, arc in enumerate(group):
            u = (alpha * cycles + (i % rings) / rings) % 1.0
            arc.become(Arc(radius=0.05 + r_max * u, start_angle=start, angle=PI, arc_center=centers[i // rings],
                           color=color, stroke_width=2, stroke_opacity=0.65 * (1.0 - u) * ramp))

    return UpdateFromAlphaFunc(arcs, update, remover=True, rate_func=linear)


def _beam_pulses(scene, paths, color, *, repeats: int = 2, run_time: float = 2.4, width: float = 5.0, extra=None):
    """⚡ Bright pulses running along straight beam lines — the light itself travels, no extra glyphs."""
    lines = []
    for corners in paths:
        line = VMobject(color=color, stroke_width=width)
        line.set_points_as_corners([np.array(c, dtype=float) for c in corners])
        lines.append(line)
    flashes = [ShowPassingFlash(line.copy(), time_width=0.35) for _ in range(repeats) for line in lines]
    scene.play(LaggedStart(*flashes, lag_ratio=0.6 / len(lines)), *(extra or []), run_time=run_time)


#endregion


#region Glyphs — sun shading
REFLECT_LEN = 1.85
raffstore_glyph = _manim_module.raffstore_glyph
window_blind = _manim_module.window_blind
lower_blinds = _manim_module.lower_blinds


def _blind(room, side: float, metre: float):
    """🪟 Raffstore in real dimensions hung ``side`` (-1 outside, +1 inside) of the room's window: its 120 × 140 mm head box sits above the window head, 90 mm off the wall face."""
    face = room["glass_x"] + side * room["wall"] / 2
    top = room["win_hi"] + 0.16 * metre
    return raffstore_glyph(face + side * 0.09, top, room["win_lo"] - 0.02, metre=metre)


def _blind_hit(blind, start, direction):
    """🎯 First point where a straight ray meets a lamella of ``blind`` — rays end on the lamella faces, not on a flat line."""
    start, direction = np.array(start, dtype=float), np.array(direction, dtype=float)
    best = None
    for outer, inner in blind["slats"]:
        axis = inner - outer
        matrix = np.array([[direction[0], -axis[0]], [direction[1], -axis[1]]])
        if abs(np.linalg.det(matrix)) < 1e-9:
            continue
        along, position = np.linalg.solve(matrix, (outer - start)[:2])
        if along > 0 and 0.0 <= position <= 1.0 and (best is None or along < best):
            best = along
    if best is None:
        best = (blind["slats"][0][0][0] - start[0]) / direction[0]
    return start + direction * best


def _glass_band(lo: float, hi: float, wall: float, direction, *, margin: float = 0.05):
    """🪟 Heights at the middle of a ``wall`` between which a ray along ``direction`` passes the whole opening from ``lo`` to ``hi``: it touches neither the lintel outside nor the parapet inside."""
    drop = abs(float(direction[1]) / float(direction[0])) * wall / 2 + margin
    return lo + drop, hi - drop


def _glass_hits(sun_c, lo: float, hi: float, wall: float, glass_x: float, count: int = 3):
    """🪟 Heights on the glass, from the top down, for ``count`` parallel sun rays that all pass the opening from ``lo`` to ``hi`` without crossing lintel or parapet."""
    aim = np.array([glass_x, (lo + hi) / 2, 0.0]) - np.array(sun_c, dtype=float)
    return np.linspace(*_glass_band(lo, hi, wall, aim), count)[::-1]


def _shaft(arrow, width: float, color=None):
    """💫 The line of an arrow without its head, for a pulse that runs along the arrow without doubling the head."""
    return VMobject().set_points(arrow.points.copy()).set_fill(opacity=0).set_stroke(color or arrow.get_stroke_color(), width=width)


def _winter_hits(room, clear_x: float, count: int = 3):
    """❄️ Heights on the glass and direction of ``count`` rays of the low winter sun that pass the opening of ``room`` and land on its floor before ``clear_x``."""
    direction = np.array([np.cos(WINTER_SUN), -np.sin(WINTER_SUN), 0.0])
    low, high = _glass_band(room["win_lo"], room["win_hi"], room["wall"], direction)
    reach = room["y_f"] + (clear_x - 0.15 - room["glass_x"]) * np.tan(WINTER_SUN)
    return np.linspace(low, min(high, reach), count)[::-1], direction


def _through_opening(start, end, opening) -> bool:
    """🔎 Whether the straight ray from ``start`` to ``end`` stays inside ``opening`` (x0, x1, lo, hi) on its way through the wall."""
    start, end = np.array(start, dtype=float), np.array(end, dtype=float)
    x0, x1, lo, hi = opening
    return all(lo <= start[1] + (end[1] - start[1]) * (x - start[0]) / (end[0] - start[0]) <= hi for x in (x0, x1))


def _shade_beams(blind, sun_dir, *, path_len: float = 2.8, reflect_len: float = REFLECT_LEN, opening=None):
    """☀️ One sun ray per lamella: stops on the sun-facing face, then specular-bounces up and out.

    Returns ``(incoming, bounced, paths)`` with each path ``[start, hit, back]``. For a blind behind the glass ``opening``
    (x0, x1, lo, hi) keeps only the rays that come in through the glass and ends a bounce where it meets the lintel.
    Bounce must NOT be collinear with the incident ray — otherwise the reflection is invisible.
    """
    sun_dir = np.array(sun_dir, dtype=float)
    sun_dir = sun_dir / np.linalg.norm(sun_dir)
    bounce = _mirror(sun_dir, blind["angle"])
    bounce = bounce / np.linalg.norm(bounce)
    # Specular off a rising lamella keeps a +x component; flip it outdoors so rays leave up-and-left.
    bounce = np.array([-abs(float(bounce[0])) - 0.35, abs(float(bounce[1])), 0.0])
    bounce = bounce / np.linalg.norm(bounce)
    incoming, bounced, paths = VGroup(), VGroup(), []
    for outer, inner in blind["slats"][::2]:
        outer = np.array(outer, dtype=float)
        inner = np.array(inner, dtype=float)
        hit = outer + 0.28 * (inner - outer)
        start = hit - sun_dir * path_len
        reach = reflect_len
        if opening is not None:
            if not _through_opening(start, hit, opening):
                continue
            along = np.linspace(0.0, reflect_len, 400)
            solid = [s for s in along if opening[0] <= hit[0] + bounce[0] * s <= opening[1] and hit[1] + bounce[1] * s > opening[3]]
            reach = solid[0] if solid else reflect_len
        back = hit + bounce * reach
        incoming.add(_beam(start, hit, width=2.6))
        bounced.add(_beam(hit, back, opacity=0.32, width=2.0))
        paths.append([start, hit, back])
    return incoming, bounced, paths

#endregion


#region Glyphs — buildings
_window = _manim_module.window_glyph
construction_layers = _manim_module.construction_layers
WALL_LAYERS = _manim_module.WALL_LAYERS
FLOOR_LAYERS = _manim_module.FLOOR_LAYERS
ROOF_LAYERS = _manim_module.ROOF_LAYERS
ROOM_FLOOR_M = _manim_module.ROOM_FLOOR_M
ROOM_CLEAR_H_M = _manim_module.ROOM_CLEAR_M[1]
ROOM_CEILING_M = _manim_module.ROOM_CEILING_M
_emphasize = _manim_module.emphasize_casement


window_opening = _manim_module.window_opening


_build_cross_section_house = _manim_module.house_section


_room = _manim_module.real_room_section


_staffage = _manim_module.staffage
_staffage_motion = _manim_module.staffage_motion
_staffage_height = _manim_module.staffage_height
_staffage_parts = _manim_module.staffage_parts
_fitted_staffage = _manim_module.fitted_staffage
HOB_UNIT = 6.0
HOB_PAN = 0.088
POT_INNER = 0.172
POT_HEIGHT = 0.10
POT_BOIL_RATE = 30.5
KETTLE_RATE = 60.0
VACUUM_RATE = 60.0
SHOWER_UNIT = 2.2
SHOWER_NOZZLE = np.array([0.15, 1.65, 0.0])
SHOWER_RATE = 40.0



#endregion


#region Glyphs — everyday objects
_build_sun = _manim_module.sun_glyph


_moon = _manim_module.moon_glyph


def _person(cast: str, foot, height: float, *, motion: bool = True, mirror: bool = False):
    """🧍 Staffage figure of ``height`` standing on ``foot``; ``motion`` plays its clip, otherwise its pose."""
    return (_staffage_motion if motion else _staffage)(
        cast, unit=height / _staffage_height(cast), anchor=np.array(foot, dtype=float), mirror=mirror)


_cloud = _manim_module.cloud_glyph

_cloud_trail = _manim_module.cloud_trail

_clock = _manim_module.clock_glyph

_tracked_clock = _manim_module.tracked_clock


def _vacuum(width: float = 1.8, *, rate: float | None = None, mirror: bool = False):
    """🌪️ Thermal canister vacuum cleaner in side elevation, ``width`` wide; the 25 minute run-and-park clip plays at ``VACUUM_RATE`` so the shell and the exhaust warm up while it is on screen."""
    unit = width / _staffage_width("physics-fundamentals-vacuum")
    play = VACUUM_RATE if rate is None else rate
    if play == 0.0:
        return _staffage("physics-fundamentals-vacuum", unit=unit, mirror=mirror)
    return _staffage_motion("physics-fundamentals-vacuum", unit=unit, rate=play, mirror=mirror)


def _shower_head(anchor):
    """🚿 Handcrafted shower rail and head in the animated thermal view — the head warms as the water runs; ``anchor`` is the spot the water leaves."""
    return _staffage_motion("physics-fundamentals-shower", unit=SHOWER_UNIT, rate=SHOWER_RATE,
                            anchor=np.array(anchor, dtype=float) - SHOWER_NOZZLE * SHOWER_UNIT)


_thermometer = _manim_module.thermometer_glyph


_energy_tank = _manim_module.energy_tank




def _lamp(anchor, height: float = 0.8):
    """💡 Thermal pendant lamp hanging from ``anchor``; ``cable`` is the invisible feed line the current flows along."""
    group = _staffage("shared-lamp-winter", unit=height / _staffage_height("shared-lamp-winter"))
    group.shift(np.array(anchor, dtype=float) - group.get_top())
    bulb = Point(group.get_bottom() + UP * 0.2 * height)
    return {"group": group, "bulb": bulb, "cable": Line(group.get_top(), bulb.get_center() + UP * 0.1 * height)}


def _side_radiator(corner, metre: float, *, mirror: bool = False):
    """♨️ Panel radiator in side view hung on the wall face through ``corner`` (wall face, floor) at ``metre``; ``mirror`` hangs it on a wall to its right."""
    return _staffage("shared-radiator-winter", unit=metre, anchor=np.array(corner, dtype=float), mirror=mirror)


_wall_ripples = _manim_module.ripples


WORKSTATION_CASTS = {25: "heating-internal-gains-office-worker", 78: "physics-fundamentals-office-worker"}
READER_CASTS = {25: "ventilation-need-reader-upright", 78: "physics-fundamentals-reader"}
WORKSTATION_BOXES_M = ((-0.23, 0.5, 1.41), (0.5, 1.06, 0.74))
READER_BOXES_M = ((-0.38, 0.64, 1.34),)
STANDING_PERSON_M = 1.72


def _seated(cast: str, boxes_m, floor_y: float, edge_x: float, metre: float, *, side: float = 1.0):
    """🪑 Seated staffage ``cast`` in true metres whose far edge touches ``edge_x`` (``side`` +1 faces right, -1 faces left); ``boxes`` are its (x0, x1, top) collision boxes for light rays and keep-out tests.

    @see ../../../../🧍️staffage/🗂️catalog/👤️humans — the seated-reader and office-worker assets
    """
    reach = max(hi for _, hi, _ in boxes_m)
    anchor_x = edge_x - side * reach * metre
    group = _staffage(cast, unit=metre, anchor=np.array([anchor_x, floor_y, 0.0]), mirror=side < 0)
    boxes = [tuple(sorted((anchor_x + side * lo * metre, anchor_x + side * hi * metre))) + (floor_y + top * metre,)
             for lo, hi, top in boxes_m]
    return {"group": group, "boxes": boxes, "x0": min(b[0] for b in boxes), "x1": max(b[1] for b in boxes),
            "top": max(b[2] for b in boxes)}


def _workstation(floor_y: float, edge_x: float, metre: float, *, side: float = 1.0, span: int = 25):
    """🖥️ Desk, chair, laptop and a seated office worker at ``metre`` — the 'two people, two furnishings' building block of a lived-in room; ``span`` is the thermal span (K) of the scene so every cast on screen shares one colour scale."""
    return _seated(WORKSTATION_CASTS[span], WORKSTATION_BOXES_M, floor_y, edge_x, metre, side=side)


def _reader(floor_y: float, edge_x: float, metre: float, *, side: float = 1.0, span: int = 25):
    """📖 Seated reader on a chair at ``metre`` on the thermal ``span`` of the scene."""
    return _seated(READER_CASTS[span], READER_BOXES_M, floor_y, edge_x, metre, side=side)


def _furnish_house(house, *, span: int = 25):
    """🏠 Occupants of a ``house_section``: an office worker at a desk on the ground floor and a reader on a chair upstairs, both at the house's own metre and clear of the left-wall windows."""
    metre = room_metre(house["storey_height"])
    deck_top = float(house["level_1"].get_top()[1])
    edge = house["x_r"] - 0.1 * metre
    ground = _workstation(house["y_f"], edge, metre, span=span)
    upper = _reader(deck_top, edge - 1.02 * metre, metre, side=-1.0, span=span)
    return VGroup(ground["group"], upper["group"])


def _beam_hit(start, direction, floor_y: float, wall_x: float, boxes=()):
    """🎯 First point where a descending ray (``direction`` pointing right and down) meets the floor, the right wall or the top or left face of a keep-out box (x0, x1, top)."""
    start, direction = np.array(start, dtype=float)[:2], np.array(direction, dtype=float)[:2]
    best = min((floor_y - start[1]) / direction[1], (wall_x - start[0]) / direction[0])
    for x0, x1, top in boxes:
        left = (x0 - start[0]) / direction[0]
        if left > 0 and floor_y <= start[1] + left * direction[1] <= top:
            best = min(best, left)
        over = (top - start[1]) / direction[1]
        if over > 0 and x0 <= start[0] + over * direction[0] <= x1:
            best = min(best, over)
    return np.array([*(start + best * direction), 0.0])


#endregion
#endregion


#region Beat1 – Power: how fast energy flows
class Beat1_Leistung(Scene):
    NARRATION = [
        ("rate",
         "Let us first look at how quickly energy flows. That is exactly what power describes: it is called $P$ and is measured in watts.",
         "Schauen wir uns zuerst an, wie schnell Energie fließt. Genau das beschreibt die Leistung: Sie heißt $P$ und wird in Watt gemessen."),
        ("unit",
         "One watt means that one joule flows every second. A thousand watts are one kilowatt, so the kettle here has two.",
         "Ein Watt heißt: In jeder Sekunde fließt ein Joule. Tausend Watt sind ein Kilowatt, der Wasserkocher hier hat also zwei."),
        ("area",
         "Now let us draw this: power goes up, time goes to the right. The area in between is then exactly the energy.",
         "Zeichnen wir das nun auf: nach oben die Leistung, nach rechts die Zeit. Die Fläche dazwischen ist dann genau die Energie."),
        ("vacuum",
         "Take a vacuum cleaner with 0.7 kW. After running for about 1.4 hours, its area has reached exactly one kilowatt-hour.",
         "Nehmen wir einen Staubsauger mit 0,7 kW. Läuft er rund 1,4 Stunden, dann hat die Fläche genau eine Kilowattstunde erreicht."),
        ("kettle",
         "A 2 kW kettle delivers the same energy in half an hour: the area becomes taller and narrower but keeps its size.",
         "Ein Wasserkocher mit 2 kW schafft dieselbe Energie in einer halben Stunde: Die Fläche wird höher und schmaler, bleibt aber gleich groß."),
        ("shower",
         "The shower is even faster: one kilowatt-hour in three minutes, so about 20 kW. That is why instantaneous heaters have 18 to 24 kW.",
         "Noch schneller geht es unter der Dusche: eine Kilowattstunde in drei Minuten, also rund 20 kW. Darum leisten Durchlauferhitzer 18 bis 24 kW."),
        ("formula",
         r"All three examples follow the same rule: energy is power times time, $E = P \cdot t$. The other way round, power is energy divided by time.",
         r"Alle drei Beispiele folgen derselben Regel: Energie ist Leistung mal Zeit, $E = P \cdot t$. Umgekehrt ist Leistung Energie durch Zeit."),
        ("watt",
         "Now we convert the same area into base units. For this we remember that one watt is one joule per second.",
         "Jetzt rechnen wir dieselbe Fläche in Grundeinheiten um. Dafür erinnern wir uns: Ein Watt ist ein Joule pro Sekunde."),
        ("joule",
         "One kilowatt becomes 1,000 watts and one hour becomes 3,600 seconds. So one kilowatt-hour is 3.6 million joules.",
         "Aus einem Kilowatt werden 1 000 Watt, aus einer Stunde 3 600 Sekunden. Eine Kilowattstunde sind also 3,6 Millionen Joule."),
        ("zeros",
         "With numbers this large it helps to count the zeros: a thousand has three, a million six, a billion nine, a trillion twelve.",
         "Bei so großen Zahlen hilft es, die Nullen zu zählen: Tausend hat drei, eine Million sechs, eine Milliarde neun, eine Billion zwölf."),
        ("prefix",
         "Each of these steps has a name: kilo for a thousand, mega for a million, giga for a billion, tera for a trillion.",
         "Für jede dieser Stufen gibt es einen Namen: Kilo für tausend, Mega für eine Million, Giga für eine Milliarde, Tera für eine Billion."),
        ("scale1",
         "Now we can compare powers: a tealight has about 40 W, a resting person about 100 W, a vacuum cleaner about 700 W.",
         "Damit können wir Leistungen vergleichen: Ein Teelicht hat rund 40 W, ein ruhender Mensch rund 100 W, ein Staubsauger rund 700 W."),
        ("scale2",
         "An insulated detached house needs about 8 kW on the coldest day. A car is far above that with about 100 kW.",
         "Ein gedämmtes Einfamilienhaus braucht am kältesten Tag rund 8 kW. Ein Auto liegt mit rund 100 kW schon weit darüber."),
        ("scale3",
         "Even higher up are a wind turbine with about 5 MW and a large power-station unit with about 1.4 GW.",
         "Noch weiter oben stehen ein Windrad mit rund 5 MW und ein großer Kraftwerksblock mit rund 1,4 GW."),
        ("scale4",
         "And at the very top: all power stations in the world together reach about 9 TW of installed capacity.",
         "Und ganz oben: Alle Kraftwerke der Welt kommen zusammen\nauf rund 9 TW installierte Leistung."),
        ("load",
         r"Back to the house: for defined, very cold conditions we determine the design heating load $\dot{Q}_{\mathrm{H}}$, here about 8 kW.",
         r"Zurück zum Haus: Für festgelegte, sehr kalte Bedingungen bestimmen wir die Auslegungsheizlast $\dot{Q}_{\mathrm{H}}$, hier rund 8 kW."),
        ("demand",
         r"It says nothing yet about the whole year. The annual heating demand $Q_{\mathrm{h}}$ in kWh is the area under this curve.",
         r"Über das ganze Jahr sagt sie aber noch nichts. Der Jahres-Heizwärmebedarf $Q_{\mathrm{h}}$ in kWh ist die Fläche unter dieser Kurve."),
        ("summer",
         "In summer it stays very small: from May to September sun and internal heat cover the losses, and we heat only on cool days.",
         "Im Sommer bleibt sie sehr klein: Von Mai bis September decken Sonne und innere Wärme die Verluste, geheizt wird nur an kühlen Tagen."),
    ]
    TOPIC_ENDS = ("formula", "joule", "prefix", "scale4")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Power — how fast energy flows", "Leistung — wie schnell Energie fließt"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "rate"))
        self.play(FadeIn(caption), run_time=0.3)

        grid_x, device_x, read_x0 = -4.6, 1.5, 2.75
        lamp_y, kettle_y = 2.0, -0.5
        rate_lamp = _lamp(np.array([device_x, lamp_y, 0.0]), height=0.95)
        rate_kettle = _fitted_staffage("physics-fundamentals-kettle", width=1.1, height=1.1, rate=0.0, window=(-0.12, 0.0, 0.13, 0.25))
        rate_kettle.shift(np.array([device_x - rate_kettle.get_center()[0], kettle_y - rate_kettle.get_bottom()[1], 0.0]))
        worktop = Line(np.array([device_x - 0.8, kettle_y, 0.0]), np.array([device_x + 0.8, kettle_y, 0.0]), color=P_WHITE, stroke_width=2.5)
        grid_bus = Line(np.array([grid_x, lamp_y + 0.15, 0.0]), np.array([grid_x, kettle_y - 0.05, 0.0]), color=P_YELLOW, stroke_width=5)
        bus_tag = Text(tr("Mains", "Stromnetz"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(grid_bus, LEFT, buff=0.16)
        lamp_feed = Line(np.array([grid_x, lamp_y, 0.0]), np.array([device_x, lamp_y, 0.0]), color=P_YELLOW, stroke_width=2, stroke_opacity=0.45)
        kettle_feed = Line(np.array([grid_x, kettle_y + 0.12, 0.0]), np.array([rate_kettle.get_left()[0] + 0.12, kettle_y + 0.12, 0.0]),
                           color=P_YELLOW, stroke_width=2, stroke_opacity=0.45)
        lamp_name = _m(rf"\text{{{tr('Bulb', 'Glühlampe')}}}", np.array([read_x0, lamp_y - 0.12, 0.0]), color=P_ORANGE, edge="left")
        kettle_name = _m(rf"\text{{{tr('Kettle', 'Wasserkocher')}}}", np.array([read_x0, kettle_y + 0.72, 0.0]), color=P_ORANGE, edge="left")

        def supply(rt: float):
            return _paced_particles([([lamp_feed], P_YELLOW, None, None, False, 1), ([kettle_feed], P_YELLOW, None, None, False, 33)],
                                    cycles=max(1.0, round(rt / 2.4)), radius=0.05, run_time=rt)

        power_unit = _m(r"P\;\text{in}\;\;\mathrm{W}", size=FORMULA_FONT_SIZE, color=P_CYAN).move_to(np.array([0.0, -1.55, 0.0]))
        self.play(FadeIn(grid_bus), FadeIn(bus_tag), FadeIn(rate_lamp["group"]), FadeIn(rate_kettle), FadeIn(worktop), FadeIn(lamp_feed),
                  FadeIn(kettle_feed), FadeIn(lamp_name), FadeIn(kettle_name), run_time=0.8)
        self.play(supply(3.9), run_time=3.9)
        self.play(FadeIn(power_unit), supply(1.8), run_time=1.8)
        hold_for(self, N, "rate", used=BEAT_SUBTITLE_FADE + 0.3 + 6.5, during=lambda rt: [supply(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "unit"))
        second = ValueTracker(0.0)

        def joules(watts: float, y: float):
            return _readout(lambda: rf"E = {label_number(watts * second.get_value())}\,\mathrm{{J}}\;\text{{in}}\;{label_number(second.get_value(), 1)}\,\mathrm{{s}}",
                            np.array([read_x0, y, 0.0]), color=P_YELLOW)

        lamp_e, kettle_e = joules(60.0, lamp_y - 0.59), joules(2000.0, kettle_y + 0.25)
        _reveal(self, lamp_e, kettle_e)
        self.play(second.animate(rate_func=linear).set_value(1.0), supply(2.4), run_time=2.4)
        unit_definition = _m(r"1\,\mathrm{W} = 1\,\frac{\mathrm{J}}{\mathrm{s}}\quad\quad 1\,\mathrm{kW} = 1\,000\,\mathrm{W}",
                             size=FORMULA_FONT_SIZE, color=P_CYAN).move_to(power_unit)
        self.play(in_place(stage.transition("physics.fundamentals.unit.watt-name-to-definition", source=power_unit, target=unit_definition)), run_time=0.8)
        lamp_p = _m(r"P = 60\,\mathrm{W}", np.array([read_x0, lamp_y - 1.06, 0.0]), color=P_CYAN, edge="left")
        kettle_p = _m(r"P = 2\,000\,\mathrm{W} = 2\,\mathrm{kW}", np.array([read_x0, kettle_y - 0.22, 0.0]), color=P_CYAN, edge="left")
        _until(self, 5.2, lambda rt: [supply(rt)])
        _reveal(self, lamp_p, kettle_p, run_time=0.6)
        hold_for(self, N, "unit", during=lambda rt: [supply(rt)])
        self.play(*[FadeOut(m) for m in (unit_definition, grid_bus, bus_tag, rate_lamp["group"], rate_kettle, worktop, lamp_feed, kettle_feed,
                                         lamp_name, kettle_name, lamp_e, kettle_e, lamp_p, kettle_p)], run_time=0.5)

        O = np.array([-4.9, -0.55, 0.0])
        SX, SY = 3.4, 1.18

        def pt(t, p):
            return O + RIGHT * t * SX + UP * p * SY

        caption = swap_caption(self, caption, subtitle_text(N, "area"))
        tank = _energy_tank(np.array([-1.8, 0.4, 0.0]), height=2.2)
        tank_lbl = _m(r"1\,\mathrm{kWh}", color=P_YELLOW).next_to(tank["cap"], UP, buff=0.14)
        self.play(FadeIn(tank["group"]), FadeIn(tank["fill"]), FadeIn(tank_lbl), run_time=0.8)
        ax = _axes(O, 5.1, 2.95, r"t\;\text{in}\;\;\mathrm{h}", r"P\;\text{in}\;\;\mathrm{kW}")
        t_ticks = VGroup(*[Line(pt(t, 0) + DOWN * 0.07, pt(t, 0) + UP * 0.07, color=P_WHITE, stroke_width=2)
                           for t in (0.5, 1.0)])
        p_ticks = VGroup(*[Line(pt(0, p) + LEFT * 0.07, pt(0, p) + RIGHT * 0.07, color=P_WHITE, stroke_width=2)
                           for p in (1.0, 2.0)])
        t_lbls = VGroup(_m(tr(r"0.5", r"0{,}5"), pt(0.5, 0) + DOWN * 0.38, size=LABEL_FONT_SIZE),
                        _m(r"1", pt(1.0, 0) + DOWN * 0.38, size=LABEL_FONT_SIZE))
        p_lbls = VGroup(_m(r"1", pt(0, 1) + LEFT * 0.22 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right"),
                        _m(r"2", pt(0, 2) + LEFT * 0.22 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right"))
        P = ValueTracker(1.0)
        T = ValueTracker(1.0)
        locked = {"on": False}

        def t_now():
            return 1.0 / P.get_value() if locked["on"] else T.get_value()

        def area():
            p = min(P.get_value(), 2.2)
            t = max(0.002, t_now())
            low, high = pt(0, 0), pt(t, p)
            return Rectangle(width=max(high[0] - low[0], 1e-3), height=max(high[1] - low[1], 1e-3),
                             stroke_color=P_YELLOW, stroke_width=2, fill_color=P_YELLOW, fill_opacity=0.35).move_to(
                (low + high) / 2)

        rect = always_redraw(area)
        target = area()
        fill_snap = tank["fill"].copy()
        frame_snap = VGroup(tank["frame"].copy(), tank["cap"].copy())
        self.remove(tank["group"], tank["fill"])
        self.add(frame_snap, fill_snap)
        _until(self, 1.3)
        self.play(FadeIn(ax["y"]), FadeIn(ax["yl"]), FadeIn(p_ticks), FadeIn(p_lbls), run_time=0.7)
        _until(self, 2.6)
        self.play(FadeIn(ax["x"]), FadeIn(ax["xl"]), FadeIn(t_ticks), FadeIn(t_lbls), run_time=0.7)
        self.play(FadeOut(frame_snap, scale=0.88), run_time=0.4)
        self.play(stage.transition("physics.fundamentals.power.tank-to-area", source=fill_snap, target=target),
                  tank_lbl.animate.move_to(pt(0.5, 0.5)),
                  run_time=1.8, rate_func=rate_functions.ease_in_out_cubic)
        self.remove(target)
        self.add(rect)
        self.bring_to_front(tank_lbl)
        side_p = Brace(Line(pt(1, 0), pt(1, 1)), RIGHT, color=P_CYAN)
        side_p_lbl = _m(tr(r"\text{Height} = \text{power}\; P", r"\text{Höhe} = \text{Leistung}\; P"), color=P_CYAN).next_to(side_p, RIGHT, buff=0.12)
        side_t = Brace(Line(pt(0, 1), pt(1, 1)), UP, color=P_ORANGE)
        side_t_lbl = _m(tr(r"\text{Width} = \text{time}\; t", r"\text{Breite} = \text{Zeit}\; t"), color=P_ORANGE).next_to(side_t, UP, buff=0.1)
        self.play(GrowFromCenter(side_p), FadeIn(side_p_lbl), GrowFromCenter(side_t), FadeIn(side_t_lbl), run_time=0.8)
        hold_for(self, N, "area")
        self.play(FadeOut(VGroup(side_p, side_p_lbl, side_t, side_t_lbl)), run_time=0.4)

        caption = swap_caption(self, caption, subtitle_text(N, "vacuum"))
        name = Text(tr("Vacuum cleaner", "Staubsauger"), font_size=BODY_FONT_SIZE, color=P_PRIMARY).move_to(np.array([2.35, 1.8, 0.0]))
        read_x = 1.2
        p_read = _readout(lambda: rf"P = {label_number(P.get_value(), 1)}\,\mathrm{{kW}}",
                          np.array([read_x, O[1] + 1.1, 0.0]), color=P_CYAN)
        t_read = _readout(
            lambda: rf"t = {label_number(t_now(), 2)}\,\mathrm{{h}} = {label_number(t_now() * 60)}\,\mathrm{{min}}",
            np.array([read_x, O[1] + 0.55, 0.0]), color=P_ORANGE)
        e_read = _readout(lambda: rf"E = P \cdot t = {label_number(P.get_value() * t_now(), 2)}\,\mathrm{{kWh}}",
                          np.array([read_x, O[1], 0.0]), color=P_YELLOW)
        controls = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        power_control = controls.chip("Start", font_size=LABEL_FONT_SIZE).move_to(np.array([5.95, 1.8, 0.0]))
        device_frame = controls.window_frame(6.2, 1.3, color=semio_color("gray"), fill_opacity=0)
        device_frame.move_to(np.array([3.6, 1.8, 0.0]))
        device_icon = _fitted_staffage("physics-fundamentals-vacuum", width=1.5, height=1.0, rate=0.0, loop=True).move_to(np.array([4.55, 1.8, 0.0]))
        def energy_tag():
            wide = t_now() * SX
            shown = float(np.clip((wide - 1.0) / 0.3, 0.0, 1.0)) * float(P.get_value() * t_now() > 0.995)
            return _m(r"1\,\mathrm{kWh}", pt(t_now() / 2, min(P.get_value(), 2.2) / 2) + DOWN * 0.07, color=P_YELLOW).set_opacity(shown)

        self.play(FadeOut(tank_lbl), FadeIn(device_frame), FadeIn(name), FadeIn(device_icon), FadeIn(power_control),
                  run_time=0.5)
        T.set_value(0.0)
        P.set_value(0.7)
        area_tag = always_redraw(energy_tag)
        self.add(area_tag)
        _until(self, 1.9)
        _reveal(self, p_read, t_read, e_read)

        def start_vacuum():
            power_control[1].become(Text("An", font_size=LABEL_FONT_SIZE, color=P_DEEP_DARK).move_to(power_control[1]))
            device_icon.rate = VACUUM_RATE
            self.play(T.animate.set_value(1.0 / 0.7), run_time=3.6, rate_func=linear)

        cursor_click(self, power_control, start_vacuum, parents=(device_frame,), role="toggle")
        hold_for(self, N, "vacuum")

        caption = swap_caption(self, caption, subtitle_text(N, "kettle"))
        locked["on"] = True
        kettle_icon = _fitted_staffage("physics-fundamentals-kettle", width=1.0, height=1.0, rate=0.0, window=(-0.12, 0.0, 0.13, 0.25)).move_to(np.array([4.7, 1.8, 0.0]))
        shower_icon = _fitted_staffage("physics-fundamentals-shower", width=1.0, height=1.1, rate=0.0).move_to(np.array([4.9, 1.8, 0.0]))
        kettle_name = Text(tr("Kettle", "Wasserkocher"), font_size=BODY_FONT_SIZE, color=P_ORANGE).move_to(name)
        self.play(in_place(stage.transition("physics.fundamentals.devices.vacuum-to-kettle-name", source=name, target=kettle_name)),
                  FadeOut(device_icon, rate_func=squish_rate_func(smooth, 0.0, 0.5)), FadeIn(kettle_icon, rate_func=squish_rate_func(smooth, 0.5, 1.0)), run_time=0.5)
        name = kettle_name
        _until(self, 2.9)
        cursor_click(self, power_control, lambda: (setattr(kettle_icon, "rate", KETTLE_RATE), self.play(P.animate.set_value(2.0), run_time=2.2)),
                     parents=(device_frame,), role="device")
        hold_for(self, N, "kettle")

        caption = swap_caption(self, caption, subtitle_text(N, "shower"))
        shower_name = Text(tr("Shower (instantaneous heater)", "Dusche (Durchlauferhitzer)"), font_size=BODY_FONT_SIZE,
                           color=P_CYAN).move_to(np.array([2.62, 1.8, 0.0]))
        self.play(in_place(stage.transition("physics.fundamentals.devices.kettle-to-shower-name", source=name, target=shower_name)),
                  FadeOut(kettle_icon, rate_func=squish_rate_func(smooth, 0.0, 0.5)), FadeIn(shower_icon, rate_func=squish_rate_func(smooth, 0.5, 1.0)), run_time=0.5)
        name = shower_name

        def break_mark():
            mark = VMobject(color=P_CYAN, stroke_width=2.5)
            mark.set_points_as_corners([pt(t_now() * k / 3, 2.2 + 0.08 * (k % 2)) for k in range(4)])
            return mark.set_stroke(opacity=float(np.clip((P.get_value() - 2.2) / 0.3, 0.0, 1.0)))

        zigzag = always_redraw(break_mark)
        self.add(zigzag)
        _until(self, 2.8)
        cursor_click(self, power_control,
                     lambda: (setattr(shower_icon, "rate", SHOWER_RATE), self.play(P.animate.set_value(20.0), run_time=2.2, rate_func=rate_functions.ease_in_out_sine)),
                     parents=(device_frame,), role="device")
        zigzag.clear_updaters()
        peak = _m(r"\uparrow 20\,\mathrm{kW}", pt(0.12, 1.85), size=LABEL_FONT_SIZE, color=P_CYAN,
                  edge="left")
        self.play(FadeIn(peak), run_time=0.5)
        clip = VGroup(zigzag, peak)
        hold_for(self, N, "shower")

        caption = swap_caption(self, caption, subtitle_text(N, "formula"))
        self.play(FadeOut(clip), FadeOut(name), FadeOut(device_frame), FadeOut(power_control), FadeOut(shower_icon), run_time=0.4)
        self.play(P.animate.set_value(1.0), run_time=1.0)
        h_brace = Brace(Line(pt(0, 1), pt(1, 1)), UP, color=P_ORANGE)
        h_lbl = _m("t", color=P_ORANGE).next_to(h_brace, UP, buff=0.08)
        v_brace = Brace(Line(pt(1, 0), pt(1, 1)), RIGHT, color=P_CYAN)
        v_lbl = _m("P", color=P_CYAN).next_to(v_brace, RIGHT, buff=0.1)
        row, box, items = _panel([
            ("e", "E", P_YELLOW), (None, "=", P_WHITE), ("p", "P", P_CYAN), (None, r"\cdot", P_WHITE),
            ("t", "t", P_ORANGE), (None, r"\quad\to\quad", P_WHITE),
            ("p2", "P", P_CYAN), (None, "=", P_WHITE),
            ("frac", r"\frac{\textcolor{semio_warning}{E}}{\textcolor{semio_tertiary}{t}}".replace("semio_warning", semio_color("warning")).replace("semio_tertiary", semio_color("tertiary")), P_WHITE),
            (None, r"\quad [E]=\mathrm{kWh},\; [P]=\mathrm{kW},\; [t]=\mathrm{h}", P_WHITE),
        ])
        ring_p = highlight_param(items, "p", color=P_CYAN)
        ring_t = highlight_param(items, "t", color=P_ORANGE)
        _until(self, 2.2)
        self.play(FadeIn(row), Create(box), run_time=0.9)
        self.play(GrowFromCenter(v_brace), FadeIn(v_lbl), Create(ring_p), run_time=0.8)
        self.play(GrowFromCenter(h_brace), FadeIn(h_lbl), Create(ring_t), run_time=0.8)
        hold_for(self, N, "formula")

        caption = swap_caption(self, caption, subtitle_text(N, "watt"))
        area_tag.clear_updaters()
        self.play(FadeOut(ring_p), FadeOut(ring_t), FadeOut(e_read), FadeOut(t_read), FadeOut(p_read), FadeOut(area_tag), run_time=0.4)
        new_xl = _m(r"t\;\text{in}\;\;\mathrm{s}", size=LABEL_FONT_SIZE).move_to(ax["xl"])
        new_yl = _m(r"P\;\text{in}\;\;\mathrm{W}", size=LABEL_FONT_SIZE).move_to(ax["yl"], aligned_edge=LEFT)
        new_t = VGroup(_m(r"1\,800", t_lbls[0].get_center(), size=LABEL_FONT_SIZE),
                       _m(r"3\,600", t_lbls[1].get_center(), size=LABEL_FONT_SIZE))
        new_p = VGroup(_m(r"1\,000", size=LABEL_FONT_SIZE).move_to(p_lbls[0], aligned_edge=RIGHT),
                       _m(r"2\,000", size=LABEL_FONT_SIZE).move_to(p_lbls[1], aligned_edge=RIGHT))
        new_h = _m(r"3\,600\,\mathrm{s}", color=P_ORANGE).next_to(h_brace, UP, buff=0.08)
        new_v = _m(r"1\,000\,\mathrm{W}", color=P_CYAN).next_to(v_brace, RIGHT, buff=0.1)
        w_panel = _panel([
            (None, r"1\,\mathrm{W}", P_CYAN), (None, "=", P_WHITE), (None, r"1\,\frac{\mathrm{J}}{\mathrm{s}}", P_YELLOW),
        ])
        self.play(in_place(stage.transition("physics.fundamentals.watt.x-label", source=ax["xl"], target=new_xl)),
                  in_place(stage.transition("physics.fundamentals.watt.y-label", source=ax["yl"], target=new_yl)),
                  in_place(stage.transition("physics.fundamentals.watt.time-ticks", source=t_lbls, target=new_t)),
                  in_place(stage.transition("physics.fundamentals.watt.power-ticks", source=p_lbls, target=new_p)),
                  in_place(stage.transition("physics.fundamentals.watt.time-brace", source=h_lbl, target=new_h)),
                  in_place(stage.transition("physics.fundamentals.watt.power-brace", source=v_lbl, target=new_v)),
                  run_time=2.2, rate_func=rate_functions.ease_in_out_sine)
        _until(self, 4.2)
        _swap_panel(self, (row, box), w_panel[:2])
        hold_for(self, N, "watt")

        caption = swap_caption(self, caption, subtitle_text(N, "joule"))
        j_lbl = _m(tr(r"3.6 \cdot 10^{6}\,\mathrm{J}", r"3{,}6 \cdot 10^{6}\,\mathrm{J}"), pt(0.5, 0.45), color=P_YELLOW)
        j_panel = _panel([
            (None, r"1\,\mathrm{kWh}", P_YELLOW), (None, "=", P_WHITE), (None, r"1\,000\,\mathrm{W}", P_CYAN),
            (None, r"\cdot", P_WHITE), (None, r"3\,600\,\mathrm{s}", P_ORANGE), (None, "=", P_WHITE),
            (None, tr(r"3.6 \cdot 10^{6}\,\mathrm{J}", r"3{,}6 \cdot 10^{6}\,\mathrm{J}"), P_YELLOW),
        ])
        _until(self, 0.8)
        _swap_panel(self, w_panel[:2], (VGroup(*j_panel[0][:5]), j_panel[1]))
        _until(self, 6.3)
        self.play(FadeIn(VGroup(*j_panel[0][5:])), FadeIn(j_lbl, scale=0.7), run_time=0.7)
        hold_for(self, N, "joule")

        caption = swap_caption(self, caption, subtitle_text(N, "zeros"))
        self.play(FadeOut(VGroup(ax["x"], ax["y"], new_xl, new_yl, t_ticks, p_ticks, new_t, new_p, h_brace, v_brace,
                                 new_h, new_v, j_lbl, j_panel[0], j_panel[1])), FadeOut(rect), run_time=0.6)
        ladder = _log_ladder(1.0, 13.3, x=-0.8, y_lo=-1.6, y_hi=2.25, unit="W", base="W", shift=0)
        entries = [
            (40, rf"\text{{{tr('Tealight', 'Teelicht')}}} \approx 40\,\mathrm{{W}}", P_ORANGE),
            (100, tr(r"\text{Person at rest} \approx 100\,\mathrm{W}", r"\text{Mensch in Ruhe} \approx 100\,\mathrm{W}"), P_RED),
            (700, rf"\text{{{tr('Vacuum cleaner', 'Staubsauger')}}} \approx 700\,\mathrm{{W}}", P_YELLOW),
            (8000, tr(r"\text{Detached house, coldest day} \approx 8\,\mathrm{kW}", r"\text{Einfamilienhaus, kältester Tag} \approx 8\,\mathrm{kW}"), P_RED),
            (1e5, tr(r"\text{Car} \approx 100\,\mathrm{kW}", r"\text{Auto} \approx 100\,\mathrm{kW}"), P_CYAN),
            (5e6, tr(r"\text{Wind turbine} \approx 5\,\mathrm{MW}", r"\text{Windrad} \approx 5\,\mathrm{MW}"), P_GREEN),
            (1.4e9, tr(r"\text{Power-station unit} \approx 1.4\,\mathrm{GW}", r"\text{Kraftwerksblock} \approx 1{,}4\,\mathrm{GW}"), P_ORANGE),
            (9e12, tr(r"\text{all power plants in the world} \approx 9\,\mathrm{TW}", r"\text{alle Kraftwerke der Welt} \approx 9\,\mathrm{TW}"), P_PRIMARY),
        ]
        dots, labels, leaders = _ladder_marks(ladder, entries, x_text=-0.15)
        marker = Dot(np.array([ladder["x"], ladder["y_of"](40), 0.0]), radius=0.1, color=P_YELLOW)
        self.play(Create(ladder["axis"]), FadeIn(ladder["ticks"]), run_time=1.0)
        _reveal_zeros(self, ladder, run_time=0.95, at=(2.6, 4.1, 5.5, 6.9))
        hold_for(self, N, "zeros")

        caption = swap_caption(self, caption, subtitle_text(N, "prefix"))
        _reveal_prefixes(self, ladder, at=(2.5, 3.8, 5.3, 6.7))
        hold_for(self, N, "prefix")

        caption = swap_caption(self, caption, subtitle_text(N, "scale1"))
        _collapse_rows(self, ladder)
        self.play(FadeIn(marker), run_time=0.3)
        groups = {"scale1": (0, 1, 2), "scale2": (3, 4), "scale3": (5, 6), "scale4": (7,)}
        spoken = (2.4, 4.2, 6.3, 1.1, 5.2, 2.1, 4.2, 1.0)
        for key, idxs in groups.items():
            if key != "scale1":
                caption = swap_caption(self, caption, subtitle_text(N, key))
            if key == "scale4":
                span_x = ladder["x"] - 2.35
                span = dim_arrow(np.array([span_x, ladder["y_of"](40), 0.0]),
                                 np.array([span_x, ladder["y_of"](9e12), 0.0]), color=P_YELLOW)
                span_lbl = _m(r"\times\,2 \cdot 10^{11}", color=P_YELLOW).next_to(span, UP, buff=0.1)
                i = idxs[0]
                _until(self, spoken[i])
                self.play(marker.animate.move_to(dots[i]), FadeIn(dots[i]), Create(leaders[i]), FadeIn(labels[i], shift=RIGHT * 0.1), run_time=0.9)
                _until(self, 3.4)
                self.play(GrowFromCenter(span), FadeIn(span_lbl), run_time=0.9)
            else:
                for i in idxs:
                    _until(self, spoken[i])
                    self.play(marker.animate.move_to(dots[i]), FadeIn(dots[i]), Create(leaders[i]),
                              FadeIn(labels[i], shift=RIGHT * 0.1), run_time=0.75)
            hold_for(self, N, key)

        caption = swap_caption(self, caption, subtitle_text(N, "load"))
        self.play(FadeOut(VGroup(ladder["group"], marker, *dots, *labels, *leaders, span, span_lbl, *ladder["shown_powers"])), run_time=0.6)
        YO = np.array([-5.7, -1.2, 0.0])
        DX, DY = 9.6 / 365.0, 0.31
        days = np.arange(366)
        weather = np.convolve(np.random.default_rng(3).normal(0.0, 1.0, 408), np.ones(21) / 21, "same")[21:387]
        drive = 0.26 + np.cos(TAU * (days - 15) / 365.0) + 0.25 * weather / weather.std()
        raw = 0.07 * np.log1p(np.exp(drive / 0.07))
        kw_day = raw * 15000.0 / (24.0 * raw[:365].sum())
        cum = np.concatenate([[0.0], np.cumsum(kw_day[:365] * 24.0)])

        def ypt(d, p):
            return YO + RIGHT * d * DX + UP * p * DY

        yax = _axes(YO, 10.7, 3.0, "t", r"\dot{Q}_{\mathrm{H}}\;\text{in}\;\;\mathrm{kW}")
        chart_title = _m(tr(r"\text{Heating load}\; \dot{Q}_{\mathrm{H}} \;\text{over the year (schematic)}", r"\text{Heizlast}\; \dot{Q}_{\mathrm{H}} \;\text{über das Jahr (schematisch)}"), size=LABEL_FONT_SIZE,
                         color=P_PRIMARY).move_to(UP * NOTE_BAND_Y)
        months = VGroup(*[
            _m(rf"\text{{{m}}}", ypt(15 + 30.4 * i, 0) + DOWN * 0.34, size=LABEL_FONT_SIZE)
            for i, m in enumerate(("Jan", "Feb", tr("Mar", "Mär"), "Apr", tr("May", "Mai"), "Jun", "Jul", "Aug", "Sep", tr("Oct", "Okt"), "Nov", tr("Dec", "Dez")))
        ])
        curve = VMobject(color=P_CYAN, stroke_width=3)
        curve.set_points_smoothly([ypt(d, kw_day[d]) for d in range(0, 366, 2)])
        design = DashedLine(ypt(0, 8), ypt(365, 8), color=P_RED, stroke_width=2.5, dash_length=0.12)
        title_x = chart_title.get_center()[0]
        design_lbl = _m(tr(r"\text{Design heating load}\; \dot{Q}_{\mathrm{H}} \approx 8\,\mathrm{kW}", r"\text{Auslegungsheizlast}\; \dot{Q}_{\mathrm{H}} \approx 8\,\mathrm{kW}"),
                        np.array([title_x, ypt(200, 8)[1] + 0.2, 0.0]),
                        color=P_RED, size=LABEL_FONT_SIZE, edge="center")
        p_ticks2 = VGroup(*[_m(str(p), ypt(0, p) + LEFT * 0.22 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right")
                            for p in (2, 4, 6, 8)])
        self.play(FadeIn(yax["group"]), FadeIn(months), FadeIn(p_ticks2), FadeIn(chart_title), run_time=0.8)
        self.play(Create(curve), run_time=1.6)
        _until(self, 4.5)
        self.play(Create(design), FadeIn(design_lbl), run_time=1.0)
        hold_for(self, N, "load")

        caption = swap_caption(self, caption, subtitle_text(N, "demand"))
        sweep = ValueTracker(0.0)

        def year_area():
            d_end = max(1, int(sweep.get_value()))
            pts = [ypt(0, 0)] + [ypt(d, kw_day[d]) for d in range(0, d_end + 1, 2)] + [ypt(d_end, 0)]
            return Polygon(*pts, stroke_width=0, fill_color=P_CYAN, fill_opacity=0.3)

        fill = always_redraw(year_area)
        demand_y = ypt(200, 6.2)[1]
        q_read = _readout(lambda: rf"Q_{{\mathrm{{h}}}} = {label_number(cum[int(np.clip(sweep.get_value(), 0, 365))])}\,\mathrm{{kWh}}",
                          np.array([title_x, demand_y, 0.0]), color=P_CYAN, edge="center")
        self.add(fill)
        _until(self, 2.3)
        _reveal(self, q_read)
        self.play(sweep.animate.set_value(365), run_time=3.6, rate_func=linear)
        year_lbl = _m(tr(r"\text{Heating demand}\; Q_{\mathrm{h}} \approx 15\,000\,\frac{\mathrm{kWh}}{\mathrm{a}}", r"\text{Heizwärmebedarf}\; Q_{\mathrm{h}} \approx 15\,000\,\frac{\mathrm{kWh}}{\mathrm{a}}"),
                      np.array([title_x, demand_y, 0.0]), color=P_CYAN, edge="center")
        self.play(fade_through(stage.transition("physics.fundamentals.demand.readout-to-year", source=q_read, target=year_lbl)),
                  run_time=1.8, rate_func=rate_functions.ease_in_out_sine)
        hold_for(self, N, "demand")

        caption = swap_caption(self, caption, subtitle_text(N, "summer"))
        summer_tag = centered_body_text(tr("Summer: no heating\nneeded or gains\ncover the losses", "Sommer: keine Heizung\nnotwendig bzw. Gewinne\ndecken die Verluste"), font_size=LABEL_FONT_SIZE,
                                        color=P_YELLOW).move_to(ypt(197, 3.0))
        gap = Line(ypt(121, 0) + UP * 0.08, ypt(273, 0) + UP * 0.08, color=P_YELLOW, stroke_width=5)
        _until(self, 1.7)
        self.play(Create(gap), FadeIn(summer_tag, shift=UP * 0.1), run_time=1.0)
        hold_for(self, N, "summer")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat2 – Work and energy in everyday life: the kilowatt-hour
class Beat2_EnergieImAlltag(Scene):
    NARRATION = [
        ("meter",
         "So energy is power over time. The meter in the house counts this work, and it does so in kilowatt-hours.",
         "Energie ist also Leistung über die Zeit. Diese Arbeit zählt der Zähler im Haus, und zwar in Kilowattstunden."),
        ("slip",
         "In everyday speech the hour is often dropped. People then say, for example, that they consumed 4,000 kW.",
         "Im Alltag fällt die Stunde dabei oft weg. Dann heißt es etwa: „4 000 kW verbraucht“."),
        ("hour",
         "What is missing is the h, and the h is the hour. Without it the number only describes a power, not an amount.",
         "Es fehlt das h, und das h ist die Stunde. Ohne sie beschreibt die Zahl nur eine Leistung und keine Menge."),
        ("product",
         r"Work is transferred energy, and at constant power $E = P \cdot t$ applies. One kilowatt over one hour gives one kilowatt-hour.",
         r"Arbeit ist übertragene Energie, und bei konstanter Leistung gilt $E = P \cdot t$. Ein Kilowatt über eine Stunde ergibt so eine Kilowattstunde."),
        ("vacuum",
         "How much is that in everyday life? A vacuum cleaner of about 700 W runs on one kilowatt-hour for about an hour and a half.",
         "Wie viel ist das im Alltag? Ein Staubsauger mit rund 700 W läuft mit einer Kilowattstunde rund anderthalb Stunden lang."),
        ("shower",
         "In a warm shower it lasts only about three minutes: by then 30 litres of water have been heated from 10 to 38 °C.",
         "Beim Duschen reicht sie nur rund drei Minuten: Dann sind 30 Liter Wasser von 10 auf 38 °C erwärmt."),
        ("heat",
         r"Let us check this: mass times specific heat times the temperature difference $\Delta\theta$ gives about 3,520 kJ.",
         r"Rechnen wir das nach: Masse mal spezifische Wärme mal Temperaturdifferenz $\Delta\theta$ ergibt rund 3 520 kJ."),
        ("convert1",
         "And in kilowatt-hours? One kilowatt is one kilojoule per second. One kilowatt-hour is 3,600 s of that, so 3,600 kJ.",
         "Und in Kilowattstunden? Ein Kilowatt ist ein Kilojoule pro Sekunde. Eine Kilowattstunde sind 3 600 s davon, also 3 600 kJ."),
        ("convert2",
         "If we now divide the 3,520 kJ by 3,600 kJ per kilowatt-hour, the shower comes to about one kilowatt-hour.",
         "Teilen wir nun die 3 520 kJ durch 3 600 kJ pro Kilowattstunde, bleibt für die Dusche rund eine Kilowattstunde."),
        ("zeros",
         "For larger amounts the zeros help us again: three for a thousand, six for a million, nine for a billion, twelve for a trillion.",
         "Für größere Mengen helfen uns wieder die Nullen: drei bei tausend, sechs bei einer Million, neun bei einer Milliarde, zwölf bei einer Billion."),
        ("prefix",
         "The names for them stay the same too: kilo, mega, giga and tera.",
         "Auch die Namen dafür bleiben gleich: Kilo, Mega, Giga und Tera."),
        ("kilo",
         "So the kilo in kilowatt-hour already means a thousand, and 1,000 kWh are one megawatt-hour.",
         "Das Kilo in Kilowattstunde heißt also schon tausend, und 1 000 kWh sind eine Megawattstunde."),
        ("ladder",
         "On this scale a tealight holds about 0.15 kWh. Above it is our vacuum cleaner, and a household uses about 3,000 kWh of electricity a year.",
         "Auf dieser Skala enthält ein Teelicht rund 0,15 kWh. Darüber liegt unser Staubsauger, und ein Haushalt braucht im Jahr rund 3 000 kWh Strom."),
        ("house",
         "Heating needs even more: a detached house takes about 15,000 kWh of heat per year.",
         "Noch mehr braucht die Heizung: Bei einem Einfamilienhaus sind es rund 15 000 kWh Heizwärme im Jahr."),
        ("world",
         "All of Germany uses about 2,400 billion kWh of final energy a year, the whole world about 170,000 billion kWh of primary energy.",
         "In ganz Deutschland sind es rund 2 400 Milliarden kWh Endenergie im Jahr, auf der ganzen Welt rund 170 000 Milliarden kWh Primärenergie."),
        ("design",
         "How much of this a house needs is decided in the design: glass lets radiation in, ceilings store heat, openings let air flow.",
         "Wie viel davon ein Haus braucht, entscheidet der Entwurf: Durch Glas kommt Strahlung, Decken speichern, durch Öffnungen strömt Luft."),
        ("envelope",
         "In addition, heat flows outward through walls and roof. We call this transmission.",
         "Außerdem fließt durch Wände und Dach Wärme nach außen. Das nennen wir Transmission."),
        ("chapters",
         "Radiation and storage get their own chapters here. The ventilation video shows the airflow, the heating video the transmission.",
         "Strahlung und Speicherung bekommen hier eigene Kapitel. Luftströmung zeigt das Lüftungsvideo, Transmission das Heizungsvideo."),
    ]
    TOPIC_ENDS = ("product", "convert2", "world")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Work and energy — the kilowatt-hour", "Arbeit und Energie — die Kilowattstunde"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "meter"))
        self.play(FadeIn(caption), run_time=0.3)

        house = _build_cross_section_house(center=ORIGIN)
        house["group"].add(_furnish_house(house, span=78))
        hg = house["group"].scale(KWH_HOUSE_SCALE)
        hg.shift(np.array([KWH_HOUSE_X - hg.get_center()[0], KWH_GROUND_Y - hg.get_bottom()[1], 0.0]))
        hg.clear_updaters()
        metre = KWH_HOUSE_SCALE * room_metre(house["storey_height"])
        ground = Line(np.array([-6.6, KWH_GROUND_Y, 0.0]), np.array([6.4, KWH_GROUND_Y, 0.0]), color=P_WHITE,
                      stroke_width=2.5, stroke_opacity=0.35)
        wall_x = house["wall_right"].get_center()[0]
        meter_tag = Text(tr("Meter", "Zähler"), font_size=LABEL_FONT_SIZE, color=P_PRIMARY)
        meter_depth = meter_tag.height + 2 * _theme_module.UI_SPACING
        meter_center = np.array([0.5, 0.95, 0.0])
        meter_box = window_frame(
            2.5, 0.66 + meter_depth, title_width=meter_tag.width + 2 * _theme_module.UI_SPACING,
            title_depth=meter_depth, color=P_PRIMARY,
        ).move_to(meter_center + UP * meter_depth / 2)
        meter_tag.move_to([meter_box.get_left()[0] + _theme_module.UI_SPACING + meter_tag.width / 2,
                           meter_box.get_top()[1] - meter_depth / 2, 0])
        kwh = ValueTracker(0.0)
        meter_read = _readout(lambda: rf"{label_number(kwh.get_value())}\,\mathrm{{kWh}}",
                              meter_center + DOWN * 0.09, color=P_PRIMARY, edge="center")
        wire_in = Line(meter_center + RIGHT * 1.75, meter_center + RIGHT * 1.25, color=P_YELLOW, stroke_width=2, stroke_opacity=0.5)
        wire_out = Line(meter_center + LEFT * 1.25, np.array([wall_x, meter_center[1], 0.0]), color=P_YELLOW, stroke_width=2,
                        stroke_opacity=0.5)
        grid_tag = Text(tr("Power grid", "Stromnetz"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(wire_in.get_start(), RIGHT,
                                                                                     buff=0.12)
        self.play(FadeIn(hg), FadeIn(ground), FadeIn(meter_box), FadeIn(meter_tag), Create(wire_in), Create(wire_out), FadeIn(grid_tag),
                  run_time=1.0)
        _reveal(self, meter_read)
        animate_flows(self, [(VGroup(Line(wire_in.get_start(), wire_in.get_end()),
                                     Line(wire_out.get_start(), wire_out.get_end())), P_YELLOW)],
                      run_time=3.2, waves=4, cycles=3.0, radius=0.06, streak=False,
                      extra=[kwh.animate.set_value(4000)])
        hold_for(self, N, "meter", used=BEAT_SUBTITLE_FADE + 0.3 + 4.2)

        caption = swap_caption(self, caption, subtitle_text(N, "slip"))
        person = _person("physics-fundamentals-clerk", np.array([KWH_PERSON_X, KWH_GROUND_Y, 0.0]),
                         metre * _staffage_height("physics-fundamentals-clerk"), motion=False, mirror=True)
        said, said_items = math_row([
            ("n", r"\text{4 000}", P_WHITE), ("kw", r"\mathrm{kW}", P_WHITE), ("v", tr(r"\text{consumed}", r"\text{verbraucht}"), P_WHITE),
        ], font_size=FORMULA_FONT_SIZE, buff=0.2)
        said.move_to(np.array([KWH_BUBBLE_LEFT + KWH_BUBBLE_PAD[0] + said.width / 2, KWH_BUBBLE_Y, 0.0])).set_z_index(6)
        cloud = _cloud(said, pad=KWH_BUBBLE_PAD)
        mind = np.array([person.get_right()[0], person.get_top()[1] - 0.1, 0.0])
        trail = _cloud_trail(cloud, mind, n=5, start=cloud.get_corner(DL) + RIGHT * 0.35)
        self.play(FadeIn(person, shift=UP * 0.2), FadeOut(grid_tag), run_time=0.5)
        _until(self, 2.6)
        self.play(LaggedStart(*[GrowFromCenter(p) for p in trail[::-1]], lag_ratio=0.35), run_time=0.55)
        self.play(GrowFromPoint(cloud, trail[0].get_center(), rate_func=rate_functions.ease_out_back), run_time=0.6)
        self.play(LaggedStart(*[FadeIn(said_items[k], shift=UP * 0.12) for k in ("n", "kw", "v")], lag_ratio=0.35),
                  run_time=0.8)
        self.bring_to_front(said)
        self.play(cloud.animate(rate_func=there_and_back).scale(1.04), run_time=0.6)
        hold_for(self, N, "slip")

        caption = swap_caption(self, caption, subtitle_text(N, "hour"))
        clock = _clock(np.array([6.05, 2.75, 0.0]))
        clock_lbl = Text(tr("1 hour", "1 Stunde"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(clock["face"], DOWN, buff=0.14)
        h_glyph = _m(r"\mathrm{h}", clock["face"].get_top() + UP * 0.3, size=FORMULA_FONT_SIZE, color=P_ORANGE).set_z_index(6)
        self.play(FadeIn(clock["group"]), FadeIn(clock_lbl), run_time=0.6)
        self.play(Rotate(clock["hand"], angle=-TAU, about_point=clock["center"]), FadeIn(h_glyph, scale=0.5),
                  run_time=1.2)
        kw = said_items["kw"]
        h_target = h_glyph.copy()
        _place(h_target, np.array([kw.get_right()[0] + 0.07, kw.base.get_center()[1], 0.0]), "left")
        shift = h_target.width + 0.09
        wide = _cloud(Rectangle(width=said.width + shift, height=said.height).move_to(said).shift(RIGHT * shift / 2),
                      pad=KWH_BUBBLE_PAD)
        self.play(said_items["v"].animate.shift(RIGHT * shift), kw.animate.set_color(P_CYAN), stage.transition("physics.fundamentals.said.cloud-widens", source=cloud, target=wide),
                  run_time=0.7)
        cloud = wide
        # Opaque replacement frame was covering the spoken slip — keep the words on top.
        self.bring_to_front(said)
        self.play(h_glyph.animate.move_to(np.array([h_target.get_center()[0],
                                                    cloud.get_top()[1] + h_glyph.height / 2 + 0.15, 0.0])),
                  run_time=0.7)
        self.play(h_glyph.animate(rate_func=rate_functions.ease_in_quad).move_to(h_target.get_center()), run_time=0.4)
        self.bring_to_front(said, h_glyph)
        self.play(cloud.animate(rate_func=there_and_back).scale(1.05), Flash(h_glyph, color=P_ORANGE, line_length=0.16,
                                                                             flash_radius=0.28), run_time=0.6)
        bubble = VGroup(cloud, trail)
        hold_for(self, N, "hour")

        caption = swap_caption(self, caption, subtitle_text(N, "product"))
        panel = _panel([
            (None, "1", P_WHITE), ("kw", r"\mathrm{kW}", P_CYAN), (None, r"\cdot", P_WHITE),
            (None, "1", P_WHITE), ("h", r"\mathrm{h}", P_ORANGE), (None, "=", P_WHITE),
            (None, "1", P_WHITE), ("kwh", r"\mathrm{kWh}", P_YELLOW),
        ])
        row, box, items = panel
        # Clear mind-text / clock fully, then show the formula alone — no fly copies that can ghost the rest of the beat.
        mind_scrap = VGroup(person, bubble, said, h_glyph, clock["group"], clock_lbl)
        self.play(FadeOut(mind_scrap), run_time=0.5)
        for mob in (person, bubble, said, h_glyph, kw, clock["group"], clock_lbl, *list(said_items.values())):
            mob.set_opacity(0.0)
            self.remove(mob)
        work_o, work_h, work_p = np.array([3.0, -0.75, 0.0]), 2.1, 1.6
        work_ax = _axes(work_o, 3.0, 2.6, r"t\;\text{in}\;\;\mathrm{h}", r"P\;\text{in}\;\;\mathrm{kW}", beside=True)
        work_ticks = VGroup(Line(work_o + RIGHT * work_h + DOWN * 0.07, work_o + RIGHT * work_h + UP * 0.07, color=P_WHITE, stroke_width=2),
                            Line(work_o + UP * work_p + LEFT * 0.07, work_o + UP * work_p + RIGHT * 0.07, color=P_WHITE, stroke_width=2),
                            _m("1", work_o + RIGHT * work_h + DOWN * 0.38, size=LABEL_FONT_SIZE),
                            _m("1", work_o + UP * (work_p - 0.07) + LEFT * 0.18, size=LABEL_FONT_SIZE, edge="right"))
        worked = ValueTracker(0.0)

        def work_area():
            w = max(1e-3, worked.get_value() * work_h)
            return Rectangle(width=w, height=work_p, stroke_color=P_YELLOW, stroke_width=2, fill_color=P_YELLOW,
                             fill_opacity=0.35).move_to(work_o + RIGHT * w / 2 + UP * work_p / 2)

        work_fill = always_redraw(work_area)
        work_level = Line(work_o + UP * work_p, work_o + RIGHT * work_h + UP * work_p, color=P_CYAN, stroke_width=4)
        work_level_lbl = _m(r"1\,\mathrm{kW}", work_o + RIGHT * work_h * 0.5 + UP * (work_p + 0.16), color=P_CYAN)
        work_read = always_redraw(lambda: _m(rf"{label_number(worked.get_value(), 1)}\,\mathrm{{kWh}}",
                                             work_fill.get_right() + RIGHT * 0.16 + DOWN * 0.07, color=P_YELLOW, edge="left"))
        self.play(FadeIn(work_ax["group"]), FadeIn(work_ticks), run_time=0.7)
        _until(self, 2.2)
        self.play(Create(work_level), FadeIn(work_level_lbl), run_time=0.7)
        _until(self, 3.5)
        self.play(FadeIn(row), Create(box), run_time=0.8)
        self.add(work_fill)
        _reveal(self, work_read)
        _until(self, 5.1)
        self.play(worked.animate(rate_func=linear).set_value(0.4), _glow(items["kw"]), _glow(work_level_lbl), run_time=1.0)
        self.play(worked.animate(rate_func=linear).set_value(0.8), _glow(items["h"]), Indicate(work_ticks[2], color=P_ORANGE, scale_factor=1.0), run_time=1.0)
        self.play(worked.animate(rate_func=linear).set_value(1.0), _glow(items["kwh"]), run_time=0.8)
        hold_for(self, N, "product")
        for live in (work_fill, work_read):
            live.clear_updaters()
        work_chart = VGroup(work_ax["group"], work_ticks, work_level, work_level_lbl, work_fill, work_read)

        caption = swap_caption(self, caption, subtitle_text(N, "vacuum"))
        floor_y = -0.98
        tank_x = -3.9
        tank = _energy_tank(np.array([tank_x, floor_y + 1.17, 0.0]), height=2.3)
        tank_lbl = _m(r"1\,\mathrm{kWh}", color=P_YELLOW).next_to(tank["cap"], UP, buff=0.14)
        tank_read = _readout(lambda: rf"{label_number(tank['level'].get_value(), 2)}\,\mathrm{{kWh}}",
                             np.array([tank_x - 0.65, 0.1, 0.0]), color=P_YELLOW, edge="right")
        floor = Line(np.array([-4.9, floor_y, 0.0]), np.array([6.4, floor_y, 0.0]), color=P_WHITE, stroke_width=2.5, stroke_opacity=0.6)
        vac = _vacuum(2.9)
        vac.shift(np.array([1.5 - vac.get_center()[0], floor_y + 0.02 - vac.get_bottom()[1], 0.0]))
        vac_tag = always_redraw(lambda: _m(tr(r"P \approx 0.7\,\mathrm{kW}", r"P \approx 0{,}7\,\mathrm{kW}"),
                                           np.array([vac.get_center()[0], vac.get_top()[1] + 0.3, 0.0]),
                                           color=P_CYAN))
        minutes = ValueTracker(0.0)
        clock2 = _tracked_clock(np.array([5.7, 1.75, 0.0]), 0.5, minutes)
        min_read = _readout(lambda: rf"t = {label_number(minutes.get_value())}\,\mathrm{{min}}",
                            np.array([5.7, 0.85, 0.0]), color=P_ORANGE, edge="center")
        outlet = tank["frame"].get_right() + DOWN * 0.3
        phase = ValueTracker(0.0)

        def plugged_cable():
            plug = np.array([vac.get_left()[0] + 0.36 * vac.width, vac.get_bottom()[1] + 0.26 * vac.height, 0.0])
            sag = max(floor_y + 0.04, min(outlet[1], plug[1]) - 0.25)
            wire = VMobject(color=P_YELLOW, stroke_width=2.5, stroke_opacity=0.6)
            wire.set_points_smoothly([outlet, outlet + RIGHT * 0.3,
                                      np.array([0.5 * (outlet[0] + plug[0]), sag, 0.0]), plug + LEFT * 0.3, plug])
            pulses = VGroup()
            for k in range(6):
                u = (k / 6 + phase.get_value()) % 1.0
                pulses.add(Dot(wire.point_from_proportion(u), radius=0.055, color=P_YELLOW).set_opacity(
                    min(1.0, u / 0.08, (1.0 - u) / 0.08)))
            return VGroup(wire, pulses)

        cable = always_redraw(plugged_cable)
        self.play(
            FadeOut(hg), FadeOut(ground), FadeOut(meter_box), FadeOut(meter_tag), FadeOut(wire_in),
            FadeOut(wire_out), FadeOut(meter_read), FadeOut(VGroup(row, box)), FadeOut(work_chart), run_time=0.7,
        )
        self.play(FadeIn(tank["group"]), FadeIn(tank["fill"]), FadeIn(tank_lbl), FadeIn(floor), FadeIn(vac),
                  FadeIn(clock2["group"]), FadeIn(cable), run_time=1.0)
        _until(self, 2.4)
        _reveal(self, vac_tag, tank_read, min_read)
        _until(self, 3.7)
        x0 = vac.get_center()[0]
        self.play(
            phase.animate.set_value(5.0),
            tank["level"].animate.set_value(0.0),
            minutes.animate.set_value(86),
            UpdateFromAlphaFunc(vac, lambda m, a: m.set_x(x0 + 1.1 * np.sin(a * TAU * 2))),
            run_time=3.8, rate_func=linear,
        )
        hold_for(self, N, "vacuum")

        caption = swap_caption(self, caption, subtitle_text(N, "shower"))
        head = _shower_head(np.array([3.0, 1.7, 0.0]))
        drop_paths = [Line(np.array([3.0 + 0.18 * dx, 1.7, 0.0]), np.array([3.0 + dx * 1.6, floor_y + 0.04, 0.0])) for dx in
                      np.linspace(-0.4, 0.4, 7)]
        steam_paths = [smooth_path([np.array([3.0 + dx, -0.9, 0.0]), np.array([3.2 + dx, -0.1, 0.0]),
                                    np.array([3.1 + dx, 0.8, 0.0])]) for dx in (-0.1, 0.3, 0.7)]
        heater_c = np.array([-0.2, 0.75, 0.0])
        heater_box = RoundedRectangle(width=1.0, height=1.35, corner_radius=0.08, color=P_WHITE, stroke_width=2.5, fill_color=P_DEEP_DARK,
                                      fill_opacity=1.0).move_to(heater_c)
        heater_coil = VMobject(color=P_RED, stroke_width=4).set_points_smoothly(
            [heater_c + np.array([0.27 * (-1) ** k, 0.42 - 0.12 * k, 0.0]) for k in range(8)])
        heater_tag = Text(tr("Instantaneous heater", "Durchlauferhitzer"), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(heater_box, UP, buff=0.14)
        mixer = np.array([2.66, 0.15, 0.0])
        cold_pipe = VMobject(color=P_BLUE, stroke_width=4).set_points_as_corners(
            [np.array([heater_c[0] - 0.28, floor_y, 0.0]), np.array([heater_c[0] - 0.28, heater_box.get_bottom()[1], 0.0])])
        hot_pipe = VMobject(color=P_RED, stroke_width=4).set_points_as_corners(
            [np.array([heater_c[0] + 0.28, heater_box.get_bottom()[1], 0.0]), np.array([heater_c[0] + 0.28, -0.25, 0.0]),
             np.array([1.6, -0.25, 0.0]), np.array([1.6, mixer[1], 0.0]), mixer])
        cold_lbl = _m(r"10\,\mathrm{°C}", np.array([heater_c[0] - 0.42, -0.6, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="right")
        shower_cable = Line(np.array([tank["frame"].get_right()[0], heater_c[1] + 0.2, 0.0]),
                            np.array([heater_box.get_left()[0], heater_c[1] + 0.2, 0.0]), color=P_YELLOW, stroke_width=2.5, stroke_opacity=0.6)
        heater = VGroup(cold_pipe, hot_pipe, heater_box, heater_coil, heater_tag, cold_lbl, shower_cable)
        litres = ValueTracker(0.0)
        litre_read = _readout(lambda: rf"V = {label_number(litres.get_value())}\,\mathrm{{l}}",
                              np.array([2.2, -0.7, 0.0]), color=P_CYAN, edge="right")
        thermo_foot = np.array([4.35, floor_y + 0.2, 0.0])
        thermo = _thermometer(thermo_foot, height=2.0, level=10 / 50)
        temp_read = _readout(lambda: rf"{label_number(50 * thermo['level'].get_value())}\,\mathrm{{°C}}",
                             np.array([4.62, 0.47, 0.0]), color=P_RED)
        self.play(FadeOut(vac), FadeOut(vac_tag), FadeOut(cable), FadeOut(clock2["group"]), FadeOut(min_read), FadeOut(tank_read), run_time=0.6)
        minutes.set_value(0)
        for stale in (clock2["group"], min_read, tank_read):
            stale.update()
        self.play(tank["level"].animate.set_value(1.0), FadeIn(head), FadeIn(heater), FadeIn(thermo["group"]), FadeIn(thermo["column"]), run_time=1.0)
        tank_read.update()
        self.play(FadeIn(clock2["group"]), FadeIn(min_read), FadeIn(tank_read), FadeIn(litre_read), FadeIn(temp_read), run_time=0.5)
        _paced_flow(self, [
            (drop_paths, P_ORANGE, None, None, False),
            (steam_paths, P_WHITE, None, None, False, 2),
            ([shower_cable], P_YELLOW, None, None, False),
            ([cold_pipe], P_BLUE, None, None, False, 3),
            ([hot_pipe], P_RED, None, None, False, 8),
        ], run_time=5.0, waves=4, cycles=5.0, radius=0.045, extra=[
            tank["level"].animate.set_value(0.0),
            minutes.animate.set_value(3),
            litres.animate.set_value(30),
            UpdateFromAlphaFunc(thermo["level"], lambda m, a: m.set_value((10 + 28 * smooth(min(1.0, a / 0.12))) / 50)),
        ])
        hold_for(self, N, "shower")

        caption = swap_caption(self, caption, subtitle_text(N, "heat"))
        heat_panel = _panel([
            (None, "Q", P_WHITE), (None, "=", P_WHITE), ("m", r"30\,\mathrm{kg}", P_CYAN), (None, r"\cdot", P_WHITE),
            ("c", tr(r"4.19\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}}", r"4{,}19\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}}"), P_WHITE), (None, r"\cdot", P_WHITE),
            ("dt", r"28\,\mathrm{K}", P_RED), (None, "=", P_WHITE), ("res", r"3\,520\,\mathrm{kJ}", P_ORANGE),
        ])
        h_row, h_box, h_items = heat_panel

        def mercury(celsius: float):
            stem = 2.0 * (1 - 0.09375)
            return thermo_foot + UP * (0.35 * 0.09375 * 2.0 + (stem - 0.16) * celsius / 50)

        rise = dim_arrow(mercury(10) + LEFT * 0.32, mercury(38) + LEFT * 0.32, color=P_RED)
        rise_lbl, rise_items = math_row([(None, r"\Delta\theta =", P_RED), ("dt", r"28\,\mathrm{K}", P_RED)], font_size=BODY_FONT_SIZE, buff=0.12)
        _place(rise_lbl, np.array([4.62, -0.1, 0.0]), "left")
        mass_lbl, mass_items = math_row([(None, r"30\,\mathrm{l} \to", P_CYAN), ("m", r"30\,\mathrm{kg}", P_CYAN)], font_size=BODY_FONT_SIZE, buff=0.12)
        _place(mass_lbl, np.array([2.2, -0.7, 0.0]), "right")
        self.play(FadeOut(litre_read), run_time=0.3)
        self.play(FadeIn(mass_lbl), run_time=0.3)
        self.play(GrowFromCenter(rise), FadeIn(rise_lbl), run_time=0.8)
        _fill_panel(self, stage, "physics.fundamentals.heat.fly", (VGroup(*h_row[:-2]), h_box, h_items), {"m": mass_items["m"], "dt": rise_items["dt"]},
                    run_time=2.4)
        _until(self, 6.8)
        self.play(FadeIn(h_row[-2:]), run_time=0.6)
        self.play(_glow(h_items["res"]), run_time=0.9)
        hold_for(self, N, "heat")

        caption = swap_caption(self, caption, subtitle_text(N, "convert1"))
        conv_panel = _panel([
            (None, r"1\,\mathrm{kWh}", P_YELLOW), (None, "=", P_WHITE), ("kw", r"1\,\mathrm{kW}", P_CYAN),
            (None, r"\cdot", P_WHITE), ("s", r"3\,600\,\mathrm{s}", P_ORANGE), (None, "=", P_WHITE),
            ("kj", r"1\,\frac{\mathrm{kJ}}{\mathrm{s}}", P_CYAN), (None, r"\cdot", P_WHITE),
            ("s2", r"3\,600\,\mathrm{s}", P_ORANGE), (None, "=", P_WHITE), ("res", r"3\,600\,\mathrm{kJ}", P_ORANGE),
        ])
        conv_row, conv_box, conv_items = conv_panel
        _swap_panel(self, (h_row, h_box), (conv_row[:-2], conv_box))
        _until(self, 2.3)
        self.play(_glow(conv_items["kw"]), run_time=0.9)
        _until(self, 3.7)
        self.play(_glow(conv_items["kj"]), run_time=0.9)
        _until(self, 7.6)
        self.play(_glow(conv_items["s"]), _glow(conv_items["s2"]), run_time=0.9)
        _until(self, 9.7)
        self.play(FadeIn(conv_row[-2:]), run_time=0.6)
        hold_for(self, N, "convert1")

        caption = swap_caption(self, caption, subtitle_text(N, "convert2"))
        fin_panel = _panel([
            (None, "Q", P_WHITE), (None, "=", P_WHITE),
            ("a", r"\frac{3\,520\,\mathrm{kJ}}{3\,600\,\mathrm{kJ}}", P_ORANGE), (None, r"\mathrm{kWh}", P_YELLOW),
            (None, r"\approx", P_WHITE), ("res", tr(r"0.98\,\mathrm{kWh}", r"0{,}98\,\mathrm{kWh}"), P_YELLOW), (None, r"\approx", P_WHITE),
            ("one", r"1\,\mathrm{kWh}", P_YELLOW),
        ])
        fin_row, fin_box, fin_items = fin_panel
        _swap_panel(self, (conv_row, conv_box), (fin_row[:-4], fin_box))
        _until(self, 1.5)
        self.play(_glow(fin_items["a"]), run_time=0.9)
        _until(self, 7.0)
        self.play(FadeIn(fin_row[-4:]), run_time=0.7)
        self.play(_glow(fin_items["one"]), Indicate(tank_lbl, color=P_YELLOW, scale_factor=1.0), run_time=0.9)
        hold_for(self, N, "convert2")

        caption = swap_caption(self, caption, subtitle_text(N, "zeros"))
        ladder = _log_ladder(-1.5, 14.6, x=-0.8, y_lo=-1.6, y_hi=2.25, unit="kWh", base="Wh", shift=3, note_size=20)
        entries = [
            (0.15, rf"\text{{{tr('Tealight', 'Teelicht')}}} \approx {label_number(0.15, 2)}\,\mathrm{{kWh}}", P_ORANGE),
            (1.0, rf"\text{{{tr('Vacuum cleaner, 1.4 hours', 'Staubsauger, 1,4 Stunden')}}} \approx 1\,\mathrm{{kWh}}", P_YELLOW),
            (3000, tr(r"\text{Household electricity per year} \approx 3\,000\,\mathrm{kWh}", r"\text{Haushaltsstrom pro Jahr} \approx 3\,000\,\mathrm{kWh}"), P_CYAN),
            (15000, tr(r"\text{Space heat of a detached house per year} \approx 15\,000\,\mathrm{kWh}", r"\text{Heizwärme Einfamilienhaus pro Jahr} \approx 15\,000\,\mathrm{kWh}"), P_RED),
            (2.4e12, tr(r"\text{Germany per year, final energy} \approx 2.4 \cdot 10^{12}\,\mathrm{kWh}", r"\text{Deutschland pro Jahr, Endenergie} \approx 2{,}4 \cdot 10^{12}\,\mathrm{kWh}"), P_GREEN),
            (1.7e14, tr(r"\text{World per year, primary energy} \approx 1.7 \cdot 10^{14}\,\mathrm{kWh}", r"\text{Welt pro Jahr, Primärenergie} \approx 1{,}7 \cdot 10^{14}\,\mathrm{kWh}"), P_PRIMARY),
        ]
        dots, labels, leaders = _ladder_marks(ladder, entries, x_text=-0.15)
        self.play(
            FadeOut(fin_row), FadeOut(fin_box), FadeOut(head), FadeOut(heater), FadeOut(floor), FadeOut(thermo["group"]), FadeOut(thermo["column"]),
            FadeOut(mass_lbl), FadeOut(rise), FadeOut(rise_lbl), FadeOut(temp_read), FadeOut(min_read), FadeOut(clock2["group"]),
            FadeOut(tank_read), FadeOut(tank_lbl), run_time=0.6,
        )
        tank_static = VGroup(tank["frame"].copy(), tank["cap"].copy())
        self.remove(tank["group"], tank["fill"])
        self.add(tank_static)
        self.play(Create(ladder["axis"]), FadeIn(ladder["ticks"]), stage.transition("physics.fundamentals.zeros.tank-to-dot", source=tank_static, target=dots[1]),
                  run_time=1.2)
        _reveal_zeros(self, ladder, run_time=0.6, at=(0.0, 2.6, 4.0, 5.3, 6.6))
        hold_for(self, N, "zeros")

        caption = swap_caption(self, caption, subtitle_text(N, "prefix"))
        _reveal_prefixes(self, ladder, run_time=0.5, at=(0.0, 2.2, 2.8, 3.3, 3.8), pulse=False)
        hold_for(self, N, "prefix")

        caption = swap_caption(self, caption, subtitle_text(N, "kilo"))
        kilo_row, kilo_items = math_row([
            ("a", r"1\,000\;\mathrm{kWh}", P_WHITE), (None, "=", P_WHITE), ("b", r"1\,000", P_WHITE), (None, r"\cdot", P_WHITE),
            ("k", r"1\,000\;\mathrm{Wh}", P_PRIMARY), (None, "=", P_WHITE), ("m", r"1\;\mathrm{MWh}", P_YELLOW),
        ], font_size=BODY_FONT_SIZE, buff=0.16)
        kilo_y = float(ladder["y_of"](1e3))
        kilo_row.move_to(np.array([0.35 + kilo_row.width / 2, kilo_y, 0.0]))
        self.play(Indicate(ladder["rows"][1]["names"], color=P_PRIMARY, scale_factor=1.0), run_time=0.8)
        _until(self, 2.9)
        self.play(FadeIn(kilo_items["a"], shift=RIGHT * 0.1), run_time=0.6)
        self.play(FadeIn(VGroup(*[m for m in kilo_row if m is not kilo_items["a"] and m is not kilo_items["m"]]), shift=RIGHT * 0.1), run_time=0.8)
        _until(self, 4.5)
        self.play(FadeIn(kilo_items["m"], scale=1.2), run_time=0.6)
        hold_for(self, N, "kilo")
        self.play(FadeOut(kilo_row), run_time=0.3)

        caption = swap_caption(self, caption, subtitle_text(N, "ladder"))
        _collapse_rows(self, ladder)
        for i, spoken in enumerate((1.6, 4.8, 6.4)):
            _until(self, spoken)
            self.play(FadeIn(dots[i]) if i != 1 else Indicate(dots[i], color=P_YELLOW),
                      Create(leaders[i]), FadeIn(labels[i], shift=RIGHT * 0.1), run_time=0.7)
        hold_for(self, N, "ladder")

        caption = swap_caption(self, caption, subtitle_text(N, "house"))
        _until(self, 2.2)
        self.play(FadeIn(dots[3]), Create(leaders[3]), FadeIn(labels[3], shift=RIGHT * 0.1), run_time=0.8)
        hold_for(self, N, "house")

        caption = swap_caption(self, caption, subtitle_text(N, "world"))
        # Keep the yellow span beside the decade powers / right labels — not stranded on the far left.
        span_x = ladder["x"] - 2.35
        span = dim_arrow(np.array([span_x, ladder["y_of"](0.15), 0.0]), np.array([span_x, ladder["y_of"](1.7e14), 0.0]),
                         color=P_YELLOW)
        span_lbl = _m(r"\times\,10^{15}", color=P_YELLOW).next_to(span, UP, buff=0.1)
        for i, spoken in ((4, 1.6), (5, 6.0)):
            _until(self, spoken)
            self.play(FadeIn(dots[i]), Create(leaders[i]), FadeIn(labels[i], shift=RIGHT * 0.1), run_time=0.9)
        _until(self, 8.8)
        self.play(GrowFromCenter(span), FadeIn(span_lbl), run_time=0.9)
        hold_for(self, N, "world")

        caption = swap_caption(self, caption, subtitle_text(N, "design"))
        self.play(FadeOut(VGroup(ladder["group"], *dots, *labels, *leaders, span, span_lbl, *ladder["shown_powers"])), run_time=0.6)
        house2 = _build_cross_section_house(center=np.array([-0.3, -0.45, 0.0]))
        house2["group"].clear_updaters()
        people2 = _furnish_house(house2, span=78)
        win_lo, win_hi = house2["windows"]
        sun_pos = np.array([-5.6, 1.85, 0.0])
        sun = _build_sun(sun_pos).scale(0.4)
        slab_body = section_material(Rectangle(width=house2["level_1"].width, height=0.18)).move_to(house2["level_1"]).align_to(house2["level_1"], UP)
        slab = VGroup(slab_body, construction_layers((slab_body.get_left()[0], slab_body.get_right()[0], slab_body.get_bottom()[1],
                                                      slab_body.get_top()[1]), FLOOR_LAYERS, "top"))
        rays = _sun_rays(sun_pos, win_hi["x"], _glass_hits(sun_pos, win_hi["sill"], win_hi["lintel"], win_hi["wall"], win_hi["x"]),
                         slab.get_top()[1], gap=0.55)
        hits, lands = rays["hits"], rays["lands"]
        sun_patch = Line(lands[-1], lands[0], color=P_YELLOW, stroke_width=7, stroke_opacity=0.75)
        beams = [VMobject(color=P_YELLOW, stroke_width=5).set_points_as_corners([s, h, p])
                 for s, h, p in zip(rays["starts"], hits, lands)]

        x_w, sill, lintel = win_lo["x"], win_lo["sill"], win_lo["lintel"]
        x_r = house2["wall_right"].get_center()[0]
        floor_y, ceil_y = house2["walls"][0].get_bottom()[1], slab.get_bottom()[1]
        turn_x = people2[0].get_left()[0] - 0.2
        intake = [smooth_path([np.array(p) + UP * dy for p in (
            [x_w - 1.5, sill - 0.08, 0.0], [x_w - 0.5, sill + 0.08, 0.0], [x_w + 0.35, sill + 0.02, 0.0],
            [x_w + 0.75, floor_y + 0.2, 0.0], [turn_x - 0.3, floor_y + 0.18, 0.0], [turn_x, floor_y + 0.5, 0.0],
        )]) for dy in (0.0, 0.11)]
        exhaust = [smooth_path([np.array(p) + DOWN * dy for p in (
            [turn_x, floor_y + 0.6, 0.0], [turn_x - 0.25, ceil_y - 0.2, 0.0], [x_w + 0.9, ceil_y - 0.15, 0.0],
            [x_w + 0.4, lintel - 0.06, 0.0], [x_w - 0.4, lintel - 0.06, 0.0], [x_w - 1.0, lintel + 0.28, 0.0],
        )]) for dy in (0.0, 0.11)]
        guides = VGroup(flow_guides(intake[:1], P_CYAN, opacity=0.22, visible=False),
                        flow_guides(exhaust[:1], P_ORANGE, opacity=0.22, visible=False))
        air = [(intake, P_CYAN, P_ORANGE), (exhaust, P_ORANGE)]

        left_tags = VGroup(
            Text(tr("Glass — radiation", "Glas — Strahlung"), font_size=LABEL_FONT_SIZE, color=P_YELLOW),
            Text(tr("Openings — air flow", "Öffnungen — Luftströmung"), font_size=LABEL_FONT_SIZE, color=P_CYAN),
        )
        left_tags[0].move_to(np.array([x_w - 0.35 - left_tags[0].width / 2, win_hi["center"][1] - 0.3, 0.0]))
        left_tags[1].move_to(np.array([x_w - 0.55 - left_tags[1].width / 2, floor_y - 0.38, 0.0]))
        left_leaders = VGroup(
            Line(left_tags[0].get_right() + RIGHT * 0.1, hits[-1] + LEFT * 0.08, color=P_YELLOW, stroke_width=1.4,
                 stroke_opacity=0.55),
            Line(left_tags[1].get_right() + RIGHT * 0.1, np.array([x_w - 0.08, sill - 0.04, 0.0]), color=P_CYAN,
                 stroke_width=1.4, stroke_opacity=0.55),
        )
        right_tags, right_leaders = side_labels([
            (slab.get_right(), tr("Ceiling — thermal mass", "Decke — Speichermasse"), P_ORANGE),
        ], x=x_r + 0.65, align="left")

        hc = house2["center"]
        top_l, top_r = hc + LEFT * 1.8 + UP * 1.2, hc + RIGHT * 1.8 + UP * 1.2
        peak = hc + UP * 2.3
        slopes = [(top_l + LEFT * 0.26, peak), (peak, top_r + RIGHT * 0.26)]

        def outward(a, b):
            u = (b - a) / np.linalg.norm(b - a)
            n = np.array([-u[1], u[0], 0.0])
            return n if n[1] > 0 else -n

        tr_lines = []
        for a, b in slopes:
            n = outward(a, b)
            m = (a + b) / 2
            tr_lines.append((m - n * 0.05, m + n * 0.65))
        wall_up, wall_dn = hc[1] + 0.7, hc[1] - 0.7
        for y in (wall_up, wall_dn):
            tr_lines.append((np.array([x_r - 0.05, y, 0.0]), np.array([x_r + 0.7, y, 0.0])))
        tr_paths = [smooth_path([a, (a + b) / 2, b]) for a, b in tr_lines]
        tr_guides = flow_guides(tr_paths, P_RED, opacity=0.3)
        tr_tag = Text(tr("Walls, roof — transmission", "Wände, Dach — Transmission"), font_size=LABEL_FONT_SIZE, color=P_RED)
        tr_tag.move_to(np.array([x_r + 0.9 + tr_tag.width / 2, wall_up, 0.0]))

        self.play(FadeIn(house2["group"]), FadeIn(people2), FadeIn(sun), run_time=0.9)
        _until(self, 2.2)
        self.play(LaggedStart(*[Create(r) for r in rays["out"]], lag_ratio=0.25), FadeIn(left_tags[0]),
                  Create(left_leaders[0]), run_time=0.9)
        self.play(Indicate(win_hi["sash"], color=P_YELLOW, scale_factor=1.0),
                  LaggedStart(*[Create(r) for r in rays["in"]], lag_ratio=0.25), run_time=0.7)
        self.play(FadeIn(sun_patch, scale=0.6), run_time=0.3)
        self.play(stage.transition("physics.fundamentals.house.slab-from-level", source=house2["level_1"], target=slab), FadeIn(right_tags[0]),
                  Create(right_leaders[0]), sun_patch.animate.set_stroke(color=P_ORANGE, opacity=0.9), run_time=1.0)
        self.play(FadeOut(win_lo["sash"]), FadeIn(window_opening(win_lo, fraction=0.7)), FadeIn(left_tags[1]), Create(left_leaders[1]), run_time=0.7)
        self.play(FadeIn(guides), run_time=0.3)
        animate_flows(self, air, run_time=2.0, waves=5, cycles=1.0, radius=0.06,
                      extra=[LaggedStart(*[ShowPassingFlash(b.copy(), time_width=0.35) for b in beams],
                                         lag_ratio=0.3)])
        hold_for(self, N, "design")

        caption = swap_caption(self, caption, subtitle_text(N, "envelope"))
        self.play(FadeIn(tr_guides), FadeIn(tr_tag), run_time=0.8)
        animate_flows(self, [(tr_paths, P_RED, P_BLUE)], run_time=3.6, waves=4, cycles=2.0, radius=0.06)
        hold_for(self, N, "envelope")

        caption = swap_caption(self, caption, subtitle_text(N, "chapters"))
        for second, tag in ((0.1, left_tags[0]), (0.9, right_tags[0]), (3.4, left_tags[1]), (5.6, tr_tag)):
            _until(self, second)
            self.play(Indicate(tag, color=P_WHITE, scale_factor=1.0), run_time=0.8)
        hold_for(self, N, "chapters")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat3 – Energy is conserved: every watt ends up as heat
class Beat3_Energieerhaltung(Scene):
    NARRATION = [
        ("law",
         "None of this energy is lost, it only changes form: electricity becomes light and heat, and in the end all of it is heat in the room.",
         "Keine dieser Energiemengen geht verloren, sie wechselt nur die Form: Strom wird zu Licht und Wärme, am Ende ist alles Wärme im Raum."),
        ("balance",
         "The same is true for a whole room: of the 80 J that go in, 50 J leave it again here, and 30 J stay stored in it.",
         "Genauso ist es mit einem ganzen Raum: Von 80 J, die hineingehen, verlassen ihn hier 50 J wieder, und 30 J bleiben in ihm gespeichert."),
        ("losses",
         "But not everything gets in, the glass has already reflected 20 J. And of the stored energy, 10 J are given back later.",
         "Nicht alles kommt aber hinein, 20 J hat das Glas schon reflektiert. Und von der gespeicherten Energie werden später 10 J wieder abgegeben."),
        ("lamp",
         "Let us follow this more closely with the lamp. It draws 60 W of electrical power.",
         "Verfolgen wir das an der Lampe genauer. Sie nimmt 60 W elektrische Leistung auf."),
        ("split",
         "In an incandescent bulb only about 5 % of this becomes light, the other 95 % become heat straight away.",
         "Eine Glühlampe macht davon nur etwa 5 % zu Licht, die anderen 95 % werden sofort zu Wärme."),
        ("absorb",
         "But the light hits walls, floor and furniture as well. There it is absorbed and also becomes heat.",
         "Aber auch das Licht trifft auf Wände, Boden und Möbel. Dort wird es absorbiert und ebenfalls zu Wärme."),
        ("total",
         "So in the end all 60 W are room heat. With LEDs and with every other appliance it is just the same.",
         "Am Ende sind also alle 60 W Raumwärme. Bei LEDs und bei jedem anderen Gerät ist das genauso."),
        ("person",
         "The people in the room add to this: even a resting person gives off about 100 W of heat.",
         "Dazu kommen die Menschen im Raum: Auch ein ruhender Mensch gibt rund 100 W Wärme ab."),
        ("winter",
         "In winter this internal heat helps. It covers part of the losses and lowers the heating demand.",
         "Im Winter hilft diese innere Wärme. Sie deckt einen Teil der Verluste und senkt den Heizwärmebedarf."),
        ("summer",
         "In summer, on the other hand, it adds to the sun's heat and has to be removed by cooling.",
         "Im Sommer kommt sie dagegen zur Sonnenwärme hinzu und muss weggekühlt werden."),
    ]
    TOPIC_ENDS = ("losses", "total")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Energy is conserved — every watt becomes heat", "Energie bleibt erhalten — jedes Watt wird Wärme"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "law"))
        self.play(FadeIn(caption), run_time=0.3)

        room = _room(np.array([-2.3, 0.4, 0.0]), w=5.2, h=2.5)
        station = _workstation(room["y_f"], room["x_r"] - 0.12 * room_metre(room["h"]), room_metre(room["h"]))
        room["group"].add(station["group"])
        form_x0, form_w, form_y = 1.6, 4.2, 0.75

        def form_bar(parts):
            bar, x = VGroup(), form_x0
            for frac, color in parts:
                bar.add(Rectangle(width=form_w * frac, height=0.5, stroke_width=0, fill_color=color, fill_opacity=0.7)
                        .move_to(np.array([x + form_w * frac / 2, form_y, 0.0])))
                x += form_w * frac
            return bar

        forms = [form_bar([(1.0, P_CYAN)]), form_bar([(0.05, P_YELLOW), (0.95, P_RED)]), form_bar([(1.0, P_RED)])]
        bar_base = form_y - 0.09

        def in_bar_lbl(src, frac_from, frac_to):
            cx = form_x0 + form_w * (frac_from + frac_to) / 2
            return _m(src, np.array([cx, bar_base, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE)

        form_lbls = [
            VGroup(in_bar_lbl(tr(r"\text{electrical}\;100\,\mathrm{J}\;(100\,\%)", r"\text{elektrisch}\;100\,\mathrm{J}\;(100\,\%)"), 0.0, 1.0)),
            VGroup(in_bar_lbl(tr(r"\text{heat}\;95\,\mathrm{J}\;(95\,\%)", r"\text{Wärme}\;95\,\mathrm{J}\;(95\,\%)"), 0.05, 1.0),
                   _m(tr(r"\text{light}\;5\,\mathrm{J}\;(5\,\%)", r"\text{Licht}\;5\,\mathrm{J}\;(5\,\%)"), np.array([form_x0, form_y + 0.45, 0.0]),
                      size=LABEL_FONT_SIZE, color=P_YELLOW, edge="left")),
            VGroup(in_bar_lbl(tr(r"\text{heat}\;100\,\mathrm{J}\;(100\,\%)", r"\text{Wärme}\;100\,\mathrm{J}\;(100\,\%)"), 0.0, 1.0)),
        ]
        form_brace = Brace(forms[0], DOWN, color=P_WHITE)
        form_sum = _m(tr(r"E = \text{constant}", r"E = \text{konstant}"), form_brace.get_bottom() + DOWN * 0.38, color=P_WHITE)
        law_lamp = _lamp(np.array([room["center"][0], room["y_c"], 0.0]))
        law_bulb = law_lamp["bulb"].get_center()
        law_cable = Line(law_lamp["cable"].get_start(), law_lamp["cable"].get_end())
        law_rays = VGroup(*[
            Line(law_bulb, end, color=P_YELLOW, stroke_width=2.2, stroke_opacity=0.85)
            for end in (np.array([room["x_l"] + 0.02, room["win_lo"] - 0.3, 0.0]),
                        np.array([room["center"][0] + 0.4, room["y_f"] + 0.02, 0.0]),
                        np.array([room["x_r"] - 0.02, law_bulb[1] - 0.45, 0.0]))
        ])
        law_glow = Circle(radius=0.3, stroke_width=0, fill_color=P_RED, fill_opacity=0.25).move_to(law_bulb)

        def law_heat(rt: float):
            return _ripples([law_bulb], r_max=0.8, color=P_RED, down=True, cycles=max(1.0, rt / 1.4))

        _paced_flow(self, [([law_cable], P_CYAN, None, None, False)], run_time=1.6, waves=3, cycles=1.0, radius=0.045,
                    extra=[FadeIn(room["group"]), FadeIn(law_lamp["group"]),
                           GrowFromEdge(forms[0], LEFT, rate_func=linear)])
        self.play(FadeIn(form_lbls[0]), GrowFromCenter(form_brace), FadeIn(form_sum), run_time=0.6)
        self.play(FadeOut(form_lbls[0]), run_time=0.3)
        self.play(stage.transition("physics.fundamentals.law.sum-to-heat", source=forms[0], target=forms[1]), FadeIn(law_glow, scale=0.4),
                  LaggedStart(*[Create(r) for r in law_rays], lag_ratio=0.2), FadeIn(form_lbls[1], rate_func=squish_rate_func(smooth, 0.5, 1.0)), law_heat(1.8), run_time=1.8)
        self.play(law_heat(0.5), run_time=0.5)
        self.play(FadeOut(form_lbls[1]), run_time=0.3)
        self.play(stage.transition("physics.fundamentals.law.heat-to-room", source=forms[1], target=forms[2]), law_rays.animate.set_color(P_ORANGE),
                  LaggedStart(*[Flash(r.get_end(), color=P_ORANGE, flash_radius=0.18, line_length=0.12)
                                for r in law_rays], lag_ratio=0.3),
                  room["air"].animate.set_fill(P_RED, opacity=0.1), law_heat(1.8), run_time=1.8)
        self.play(FadeIn(form_lbls[2]), FadeOut(law_rays), run_time=0.5)
        hold_for(self, N, "law", used=BEAT_SUBTITLE_FADE + 0.3 + 7.4, during=lambda rt: [law_heat(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "balance"))
        mid_y = room["center"][1]
        e_in = Arrow(np.array([-6.9, mid_y + 0.3, 0.0]), np.array([room["glass_x"] - 0.05, mid_y + 0.3, 0.0]),
                     buff=0, color=P_CYAN, stroke_width=5)
        e_out = Arrow(np.array([room["x_r"] + 0.25, mid_y - 0.3, 0.0]), np.array([1.6, mid_y - 0.3, 0.0]),
                      buff=0, color=P_RED, stroke_width=5)
        bx, bw = 2.0, 3.8

        def bar(y, x0, frac, width, color):
            return Rectangle(width=max(0.002, width * frac), height=0.42, stroke_width=0, fill_color=color,
                             fill_opacity=0.7).move_to(np.array([x0 + width * frac / 2, y, 0.0]))

        def lost_bar(y, x0, frac, width, color, ghost_opacity: float = 0.15):
            ghost = Rectangle(width=width * frac, height=0.42, stroke_width=0, fill_color=color,
                              fill_opacity=ghost_opacity)
            outline = DashedVMobject(Rectangle(width=width * frac, height=0.42, color=P_WHITE, stroke_width=2.5),
                                     num_dashes=14)
            return VGroup(ghost, outline).move_to(np.array([x0 + width * frac / 2, y, 0.0]))

        in_bar = bar(1.15, bx, 0.8, bw, P_CYAN)
        out_bar = bar(0.0, bx, 0.5, bw, P_RED)
        st_bar = bar(0.0, bx + bw * 0.5, 0.3, bw, P_ORANGE)
        refl_bar = lost_bar(1.15, bx + bw * 0.8, 0.2, bw, P_BLUE)
        st_lost = lost_bar(0.0, bx + bw * 0.7, 0.1, bw, P_ORANGE, ghost_opacity=0.0)
        in_t = _m(tr(r"\text{in}\;80\,\mathrm{J}", r"\text{hinein}\;80\,\mathrm{J}"), np.array([bx, 1.63, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN,
                  edge="left")
        out_t = _m(tr(r"\text{out}\;50\,\mathrm{J}", r"\text{hinaus}\;50\,\mathrm{J}"), np.array([bx, -0.48, 0.0]), size=LABEL_FONT_SIZE,
                   color=P_RED, edge="left")
        st_t = _m(tr(r"\text{stored}\;30\,\mathrm{J}", r"\text{gespeichert}\;30\,\mathrm{J}"), np.array([bx + bw * 0.5, -0.48, 0.0]),
                  size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        refl_t = _m(tr(r"\text{reflected}\;20\,\mathrm{J}", r"\text{reflektiert}\;20\,\mathrm{J}"), np.array([bx + bw, 1.63, 0.0]), size=LABEL_FONT_SIZE,
                    color=P_BLUE, edge="right")
        lost_t = _m(tr(r"10\,\mathrm{J}\;\text{released again later}", r"10\,\mathrm{J}\;\text{später wieder hinaus}"), np.array([bx + bw * 0.8, 0.5, 0.0]),
                    size=LABEL_FONT_SIZE, color=P_ORANGE, edge="right")
        lost_leader = Line(np.array([bx + bw * 0.75, 0.38, 0.0]), np.array([bx + bw * 0.75, 0.24, 0.0]),
                           color=P_ORANGE, stroke_width=1.6, stroke_opacity=0.8)
        refl_arrow = Arrow(np.array([room["glass_x"] - 0.05, mid_y + 0.3, 0.0]),
                           np.array([room["glass_x"] - 0.95, mid_y + 1.2, 0.0]), buff=0, color=P_BLUE,
                           stroke_width=4, stroke_opacity=0.9, max_tip_length_to_length_ratio=0.2)
        refl_tag = Text(tr("Reflection", "Reflexion"), font_size=LABEL_FONT_SIZE - 2, color=P_BLUE)
        refl_tag.move_to(refl_arrow.get_end() + UP * 0.28 + LEFT * 0.25)
        in_sym = _m(tr(r"E_{\mathrm{in}}", r"E_{\mathrm{ein}}"), np.array([-6.55, mid_y - 0.12, 0.0]), color=P_CYAN)
        out_sym = _m(tr(r"E_{\mathrm{out}}", r"E_{\mathrm{aus}}"), np.array([1.25, mid_y - 0.72, 0.0]), color=P_RED)
        st_sym = _m(tr(r"\Delta E_{\mathrm{stored}}", r"\Delta E_{\mathrm{Speicher}}"), np.array([room["center"][0], room["y_c"] - 0.42, 0.0]), color=P_ORANGE)

        def through(rt: float):
            return [ShowPassingFlash(_shaft(arrow, 10), time_width=0.5, run_time=rt) for arrow in (e_in, e_out)]
        row, box, items = _panel([
            ("in", tr(r"E_{\mathrm{in}}", r"E_{\mathrm{ein}}"), P_CYAN), (None, "=", P_WHITE), ("out", tr(r"E_{\mathrm{out}}", r"E_{\mathrm{aus}}"), P_RED),
            (None, "+", P_WHITE), ("st", tr(r"\Delta E_{\mathrm{stored}}", r"\Delta E_{\mathrm{Speicher}}"), P_ORANGE),
            (None, r"\quad [E]=\mathrm{J}", P_WHITE),
        ])
        self.play(FadeOut(VGroup(forms[2], form_lbls[2], form_brace, form_sum, law_lamp["group"], law_glow)),
                  room["air"].animate.set_fill(P_RED, opacity=0.0), run_time=0.6)
        _until(self, 2.1)
        self.play(GrowArrow(e_in), FadeIn(in_sym), GrowFromEdge(in_bar, LEFT), FadeIn(in_t), run_time=1.4)
        ceiling_heat = room["ceiling"].copy().set_fill(P_ORANGE, opacity=0)
        room["group"].add(ceiling_heat)
        self.add(ceiling_heat)
        _until(self, 4.6)
        self.play(GrowArrow(e_out), FadeIn(out_sym), GrowFromEdge(out_bar, LEFT), FadeIn(out_t), run_time=1.2)
        _until(self, 6.3)
        self.play(ceiling_heat.animate.set_fill(opacity=0.55), FadeIn(st_sym), GrowFromEdge(st_bar, LEFT), FadeIn(st_t), run_time=1.2)
        self.play(FadeIn(row), Create(box), run_time=0.8)
        hold_for(self, N, "balance", during=through)

        caption = swap_caption(self, caption, subtitle_text(N, "losses"))
        _until(self, 1.5, through)
        self.play(GrowArrow(refl_arrow), FadeIn(refl_tag), FadeIn(refl_bar), FadeIn(refl_t), run_time=1.6)
        _until(self, 5.2)
        self.play(FadeIn(st_lost), FadeIn(lost_t), Create(lost_leader), run_time=1.6)
        hold_for(self, N, "losses", during=lambda rt: [
            ShowPassingFlash(_shaft(refl_arrow, 8), time_width=0.6, run_time=rt),
            Indicate(st_lost, color=P_ORANGE, scale_factor=1.0, run_time=rt)])

        self.play(FadeOut(VGroup(e_in, e_out, in_sym, out_sym, st_sym, in_t, out_t, st_t, row, box, refl_arrow, refl_tag, refl_bar, refl_t, st_lost,
                                 lost_t, lost_leader)), FadeOut(in_bar), FadeOut(out_bar), FadeOut(st_bar), ceiling_heat.animate.set_fill(opacity=0), run_time=0.35)
        caption = swap_caption(self, caption, subtitle_text(N, "lamp"))
        lamp = _lamp(np.array([room["center"][0], room["y_c"], 0.0]))
        p_el = ValueTracker(0.0)
        p_read = _readout(lambda: rf"P_{{\mathrm{{el}}}} = {label_number(p_el.get_value())}\,\mathrm{{W}}",
                          lamp["cable"].get_center() + RIGHT * 0.3, color=P_CYAN, edge="left")
        self.play(FadeIn(lamp["group"]), run_time=0.6)
        _until(self, 1.7)
        _reveal(self, p_read)
        _paced_flow(self, [([Line(lamp["cable"].get_start(), lamp["cable"].get_end())], P_CYAN, None, None, False)],
                    run_time=1.6, waves=3, cycles=2.0, radius=0.045, extra=[p_el.animate.set_value(60)])
        hold_for(self, N, "lamp")

        caption = swap_caption(self, caption, subtitle_text(N, "split"))
        src_x, lane_x0, lane_len, top_y, total_h = 1.5, 1.85, 2.5, 1.25, 1.9
        f_l, f_h = ValueTracker(0.0), ValueTracker(0.0)
        src = Rectangle(width=0.45, height=total_h, stroke_width=0, fill_color=P_CYAN, fill_opacity=0.6)
        src.move_to(np.array([src_x, top_y - total_h / 2, 0.0]))
        light_h, heat_h = total_h * 0.05, total_h * 0.95
        light_lane = always_redraw(lambda: Rectangle(
            width=max(0.002, lane_len * f_l.get_value()), height=light_h, stroke_width=0, fill_color=P_YELLOW,
            fill_opacity=0.8).move_to(np.array([lane_x0 + lane_len * f_l.get_value() / 2, top_y - light_h / 2, 0.0])))
        heat_lane = always_redraw(lambda: Rectangle(
            width=max(0.002, lane_len * f_h.get_value()), height=heat_h, stroke_width=0, fill_color=P_RED,
            fill_opacity=0.45).move_to(np.array([lane_x0 + lane_len * f_h.get_value() / 2,
                                                 top_y - light_h - 0.08 - heat_h / 2, 0.0])))
        light_read = _readout(lambda: rf"\text{{{tr('Light', 'Licht')}}}\;{label_number(3 * f_l.get_value())}\,\mathrm{{W}}",
                              np.array([lane_x0, top_y + 0.22, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW)
        heat_mid_y = top_y - light_h - 0.08 - heat_h / 2

        def riding_heat_label():
            edge = lane_x0 + lane_len * f_h.get_value()
            label = _m(rf"\text{{{tr('Heat', 'Wärme')}}}\;{label_number(57 * f_h.get_value())}\,\mathrm{{W}}", size=LABEL_FONT_SIZE,
                       color=P_WHITE)
            label.move_to(np.array([edge - 0.15 - label.width / 2, heat_mid_y, 0.0]))
            if edge - lane_x0 < label.width + 0.35:
                label.set_opacity(0.0)
            return label

        heat_read = always_redraw(riding_heat_label)
        src_lbl = _m(r"60\,\mathrm{W}", np.array([src_x, top_y - total_h - 0.35, 0.0]), size=LABEL_FONT_SIZE,
                     color=P_CYAN)
        bulb_c = lamp["bulb"].get_center()
        light_rays = VGroup(*[
            Line(bulb_c, end, color=P_YELLOW, stroke_width=2.2, stroke_opacity=0.85)
            for end in (np.array([room["x_l"] + 0.02, room["win_lo"] - 0.3, 0.0]),
                        np.array([room["x_l"] + 1.2, room["y_f"] + 0.02, 0.0]),
                        np.array([room["center"][0] + 0.4, room["y_f"] + 0.02, 0.0]),
                        np.array([station["x0"] + 0.02, room["y_f"] + 0.8 * room_metre(room["h"]), 0.0]),
                        np.array([room["x_r"] - 0.02, bulb_c[1] - 0.45, 0.0]))
        ])
        heat_waves = Circle(radius=0.3, stroke_width=0, fill_color=P_RED, fill_opacity=0.25).move_to(bulb_c)
        self.play(FadeIn(src), FadeIn(src_lbl), run_time=0.6)
        self.add(light_lane, heat_lane)
        self.add(heat_read, _grown(light_read, f_l))
        _until(self, 1.9)
        self.play(f_l.animate.set_value(1.0), f_h.animate.set_value(1.0), FadeIn(heat_waves, scale=0.4),
                  _ripples([bulb_c], r_max=0.7, color=P_RED, down=True),
                  LaggedStart(*[Create(r) for r in light_rays], lag_ratio=0.1), run_time=2.0)
        p_row, p_box, p_items = _panel([
            ("el", r"P_{\mathrm{el}}", P_CYAN), (None, "=", P_WHITE), ("l", tr(r"P_{\mathrm{light}}", r"P_{\mathrm{Licht}}"), P_YELLOW),
            (None, "+", P_WHITE), ("w", tr(r"P_{\mathrm{heat}}", r"P_{\mathrm{Wärme}}"), P_RED), (None, "=", P_WHITE),
            ("v", r"3\,\mathrm{W} + 57\,\mathrm{W}", P_WHITE),
        ])
        self.play(FadeIn(p_row), Create(p_box), run_time=0.8)
        hold_for(self, N, "split")

        caption = swap_caption(self, caption, subtitle_text(N, "absorb"))
        flashes = [Flash(r.get_end(), color=P_ORANGE, flash_radius=0.18, line_length=0.12) for r in light_rays]
        _until(self, 1.2)
        self.play(LaggedStart(*flashes, lag_ratio=0.15), light_rays.animate.set_color(P_ORANGE), run_time=1.6)
        self.remove(light_lane)
        merged_light = Rectangle(width=lane_len, height=light_h, stroke_width=0, fill_color=P_YELLOW,
                                 fill_opacity=0.8).move_to(np.array([lane_x0 + lane_len / 2, top_y - light_h / 2, 0.0]))
        self.add(merged_light)
        light_heat = _m(rf"\text{{{tr('Light', 'Licht')}}} \to \text{{{tr('Heat', 'Wärme')}}}\;3\,\mathrm{{W}}", np.array([lane_x0, top_y + 0.22, 0.0]),
                        size=LABEL_FONT_SIZE, color=P_RED, edge="left")
        _until(self, 3.9)
        self.play(merged_light.animate.set_fill(P_RED, opacity=0.45), FadeOut(light_rays),
                  in_place(stage.transition("physics.fundamentals.absorb.light-to-heat", source=light_read, target=light_heat)), run_time=1.0)
        hold_for(self, N, "absorb")

        caption = swap_caption(self, caption, subtitle_text(N, "total"))
        sink = Rectangle(width=0.45, height=total_h, stroke_width=0, fill_color=P_RED, fill_opacity=0.65)
        sink.move_to(np.array([lane_x0 + lane_len + 0.3, top_y - total_h / 2, 0.0]))
        sink_lbl = _m(rf"60\,\mathrm{{W}}\;\text{{{tr('Heat', 'Wärme')}}}", np.array([sink.get_right()[0], top_y - total_h - 0.35, 0.0]),
                      size=LABEL_FONT_SIZE, color=P_RED, edge="right")
        tot_row, tot_box, _ = _panel([
            (None, r"P_{\mathrm{el}}", P_CYAN), (None, "=", P_WHITE), (None, tr(r"P_{\mathrm{heat}}", r"P_{\mathrm{Wärme}}"), P_RED),
            (None, "=", P_WHITE), (None, r"60\,\mathrm{W}", P_RED),
        ])
        self.play(GrowFromEdge(sink, LEFT), FadeIn(sink_lbl), run_time=0.9)
        _swap_panel(self, (p_row, p_box), (tot_row, tot_box))
        self.play(room["air"].animate.set_fill(P_RED, opacity=0.1), _ripples([bulb_c], r_max=1.1, color=P_RED, down=True),
                  run_time=1.6)
        hold_for(self, N, "total", during=lambda rt: [_ripples([bulb_c], r_max=1.1, color=P_RED, down=True, cycles=max(1.0, rt / 1.6))])

        caption = swap_caption(self, caption, subtitle_text(N, "person"))
        person_h = 1.75 * room_metre(room["h"])
        person_foot = np.array([room["center"][0] - 1.05, room["y_f"], 0.0])
        person = _person("shared-person-winter", person_foot, person_h, mirror=True)
        person_lbl = _m(r"\approx 100\,\mathrm{W}", size=LABEL_FONT_SIZE, color=P_ORANGE)
        person_lbl.next_to(person, RIGHT, buff=0.18)
        person_lbl.set_y(person_foot[1] + 0.55 * person_h)
        worker_lbl = _m(r"\approx 100\,\mathrm{W}", np.array([station["x0"] + 0.5, station["top"] + 0.18, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        chest = [person.get_center() + UP * 0.2, np.array([station["x0"] + 0.45, station["top"] - 0.45, 0.0])]

        def body_heat(rt: float):
            return _ripples([*chest, bulb_c], r_max=0.6, color=P_ORANGE, cycles=max(1.0, rt / 1.6))

        self.play(FadeIn(person), FadeIn(person_lbl), FadeIn(worker_lbl), run_time=0.6)
        hold_for(self, N, "person", during=lambda rt: [body_heat(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "winter"))
        self.play(FadeOut(VGroup(src, src_lbl, merged_light, sink, sink_lbl, tot_row, tot_box, heat_waves, light_heat)),
                  FadeOut(heat_lane), FadeOut(heat_read), run_time=0.6)
        radiator = _side_radiator(np.array([room["x_l"], room["y_f"], 0.0]), room_metre(room["h"]))
        radiator_heat = [np.array([radiator.get_right()[0] + 0.03, radiator.get_center()[1] + dy, 0.0]) for dy in (-0.12, 0.12)]

        def winter_heat(rt: float):
            return [body_heat(rt), _wall_ripples(radiator_heat, r_max=0.5, facing=0.0, cycles=max(1.0, rt / 1.6))]

        loss_arrows = VGroup(*[
            Arrow(np.array([room["x_l"] + inset, y, 0.0]), np.array([room["x_l"] - 1.3, y, 0.0]), buff=0,
                  color=P_BLUE, stroke_width=3, max_tip_length_to_length_ratio=0.18)
            for y, inset in ((room["y_f"] + 0.25, -0.03), (room["y_c"] - 0.2, 0.3))
        ] + [
            Arrow(np.array([room["x_r"] - 0.2, room["center"][1], 0.0]),
                  np.array([room["x_r"] + 1.0, room["center"][1], 0.0]), buff=0, color=P_BLUE, stroke_width=3,
                  max_tip_length_to_length_ratio=0.18)
        ])
        base_y, unit = -1.15, 0.0021
        internal, solar = 260, 500
        f_int = ValueTracker(0.0)
        wx = 2.2

        def winter_bars():
            gi = internal * f_int.get_value()
            heat = 1200 - gi
            low = Rectangle(width=0.8, height=max(0.002, gi * unit), stroke_width=0, fill_color=P_ORANGE,
                            fill_opacity=0.75).move_to(np.array([wx, base_y + gi * unit / 2, 0.0]))
            high = Rectangle(width=0.8, height=heat * unit, stroke_width=0, fill_color=P_RED, fill_opacity=0.6).move_to(
                np.array([wx, base_y + gi * unit + heat * unit / 2, 0.0]))
            return VGroup(low, high)

        w_bars = always_redraw(winter_bars)
        w_frame = Rectangle(width=0.8, height=1200 * unit, color=P_BLUE, stroke_width=2).move_to(
            np.array([wx, base_y + 1200 * unit / 2, 0.0]))
        w_title = Text("Winter", font_size=BODY_FONT_SIZE, color=P_BLUE).next_to(w_frame, UP, buff=0.15)
        heat_read2 = _readout(lambda: tr(rf"\text{{Heating}}\;{label_number(1200 - internal * f_int.get_value())}\,\mathrm{{W}}", rf"\text{{Heizung}}\;{label_number(1200 - internal * f_int.get_value())}\,\mathrm{{W}}"),
                              np.array([wx + 0.5, base_y + 1.6, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        int_read = _readout(lambda: tr(rf"\text{{internal}}\;{label_number(internal * f_int.get_value())}\,\mathrm{{W}}", rf"\text{{intern}}\;{label_number(internal * f_int.get_value())}\,\mathrm{{W}}"),
                            np.array([wx + 0.5, base_y + 0.15, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        loss_lbl = _m(tr(r"\text{Losses}\;1\,200\,\mathrm{W}", r"\text{Verluste}\;1\,200\,\mathrm{W}"), np.array([wx, base_y - 0.35, 0.0]),
                      size=LABEL_FONT_SIZE, color=P_BLUE)
        self.play(LaggedStart(*[GrowArrow(a) for a in loss_arrows], lag_ratio=0.2), FadeIn(w_frame), FadeIn(w_title),
                  FadeIn(loss_lbl), FadeIn(radiator), run_time=1.0)
        self.add(w_bars)
        _reveal(self, heat_read2)
        self.add(_grown(int_read, f_int))
        self.play(f_int.animate.set_value(1.0), *winter_heat(2.4), run_time=2.4)
        hold_for(self, N, "winter", during=winter_heat)

        caption = swap_caption(self, caption, subtitle_text(N, "summer"))
        sx = 5.25
        f_sun = ValueTracker(0.0)
        sun_c = np.array([-5.8, 2.05, 0.0])
        sun = _build_sun(sun_c).scale(0.32)

        def summer_bars():
            s = solar * f_sun.get_value()
            low = Rectangle(width=0.8, height=internal * unit, stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.75)
            low.move_to(np.array([sx, base_y + internal * unit / 2, 0.0]))
            high = Rectangle(width=0.8, height=max(0.002, s * unit), stroke_width=0, fill_color=P_YELLOW,
                             fill_opacity=0.7).move_to(np.array([sx, base_y + internal * unit + s * unit / 2, 0.0]))
            return VGroup(low, high)

        s_bars = always_redraw(summer_bars)
        s_title = Text(tr("Summer", "Sommer"), font_size=BODY_FONT_SIZE, color=P_YELLOW).move_to(
            np.array([sx, w_title.get_center()[1], 0.0]))
        cool_read = _readout(lambda: tr(rf"\text{{Cooling load}}\;{label_number(internal + solar * f_sun.get_value())}\,\mathrm{{W}}", rf"\text{{Kühllast}}\;{label_number(internal + solar * f_sun.get_value())}\,\mathrm{{W}}"),
                             np.array([sx, base_y - 0.35, 0.0]), size=LABEL_FONT_SIZE, color=P_YELLOW, edge="center")
        rays = _sun_rays(sun_c, room["glass_x"], _glass_hits(sun_c, room["win_lo"], room["win_hi"], room["wall"], room["glass_x"]), room["y_f"],
                         gap=0.42)
        self.play(FadeOut(loss_arrows), FadeOut(radiator), FadeIn(sun), FadeIn(s_title), run_time=0.7)
        self.add(s_bars)
        _reveal(self, cool_read)
        self.play(_shine(rays), f_sun.animate.set_value(1.0), room["air"].animate.set_fill(P_RED, opacity=0.12),
                  body_heat(2.0), run_time=2.0)
        sun_part = _word_over_value(tr("sun", "Sonne"), rf"{solar}\,\mathrm{{W}}", np.array([sx + 0.55, base_y + (internal + solar / 2) * unit, 0.0]),
                                    size=LABEL_FONT_SIZE, color=P_YELLOW, edge="left")
        s_frame = Rectangle(width=0.8, height=(internal + solar) * unit, color=P_BLUE, stroke_width=2).move_to(
            np.array([sx, base_y + (internal + solar) * unit / 2, 0.0]))
        self.play(FadeIn(sun_part), Create(s_frame), Indicate(cool_read, color=P_WHITE, scale_factor=1.0), run_time=0.9)
        hold_for(self, N, "summer", during=lambda rt: [body_heat(rt)])

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat4 – Heat pump: lifting energy to a higher temperature level
FLOW_WATER_C = 35.0
BALANCE_OUTDOOR_C = 10.0
BALANCE_COP = 4.0


def _cop_at(outdoor_c: float) -> float:
    """🌡️ COP at ``outdoor_c`` with ``FLOW_WATER_C`` heating water: Carnot's inverse dependence on the temperature lift, scaled to the balance of the scene (COP 4 at 10 °C outdoor air), so 2 °C gives 3.0 and −10 °C gives 2.2.

    https://en.wikipedia.org/wiki/Coefficient_of_performance
    """
    return BALANCE_COP * (FLOW_WATER_C - BALANCE_OUTDOOR_C) / (FLOW_WATER_C - outdoor_c)


def _expansion_valve(center, *, width: float = 0.5):
    """🔻 Expansion valve as the circuit symbol: two triangles tip to tip in the pipe with the actuator on top.

    https://en.wikipedia.org/wiki/Thermal_expansion_valve
    """
    c, h = np.array(center, dtype=float), 0.3 * width
    body = [Polygon(c + np.array([s * width / 2, h, 0.0]), c + np.array([s * width / 2, -h, 0.0]), c, color=P_WHITE, stroke_width=2.5,
                    fill_color=P_DEEP_DARK, fill_opacity=1.0) for s in (-1, 1)]
    stem = Line(c, c + UP * 0.4 * width, color=P_WHITE, stroke_width=2.5)
    head = Arc(radius=0.16 * width, start_angle=0.0, angle=PI, arc_center=c + UP * 0.4 * width, color=P_WHITE, stroke_width=2.5,
               fill_color=P_DEEP_DARK, fill_opacity=1.0)
    foot = Line(head.get_corner(DL), head.get_corner(DR), color=P_WHITE, stroke_width=2.5)
    return VGroup(*body, stem, head, foot)


class Beat4_Waermepumpe(Scene):
    NARRATION = [
        ("move",
         "A heat pump does not create heat either. It lifts energy from the cold outdoor air to a higher temperature level, into the warm house.",
         "Auch eine Wärmepumpe erzeugt keine Wärme. Sie hebt Energie aus der kalten Außenluft auf ein höheres Temperaturniveau, ins warme Haus."),
        ("evap",
         "This starts in the evaporator: there a very cold refrigerant takes up heat from the outdoor air and evaporates.",
         "Das beginnt im Verdampfer: Dort nimmt ein sehr kaltes Kältemittel Wärme aus der Außenluft auf und verdampft."),
        ("comp",
         "The compressor squeezes this vapour, and for that it needs electricity. Pressure and temperature rise.",
         "Diesen Dampf presst der Verdichter zusammen, und dafür braucht er Strom. Dabei steigen Druck und Temperatur."),
        ("cond",
         "Now the refrigerant is hot. In the condenser it gives its heat to the heating water and turns liquid again.",
         "Nun ist das Kältemittel heiß. Im Verflüssiger gibt es seine Wärme an das Heizwasser ab und wird wieder flüssig."),
        ("valve",
         "Finally the expansion valve lowers the pressure. The refrigerant becomes very cold again, and the cycle starts anew.",
         "Zuletzt senkt das Expansionsventil den Druck. Das Kältemittel wird wieder sehr kalt, und der Kreislauf beginnt neu."),
        ("balance",
         r"Let us draw up the balance: one kilowatt-hour of electricity, the final energy $Q_{\mathrm{E}}$, and 3 kWh of ambient heat $Q_{\mathrm{U}}$ become 4 kWh of useful heat $Q_{\mathrm{N}}$.",
         r"Ziehen wir Bilanz: Aus einer Kilowattstunde Strom, der Endenergie $Q_{\mathrm{E}}$, und 3 kWh Umweltwärme $Q_{\mathrm{U}}$ werden 4 kWh Nutzwärme $Q_{\mathrm{N}}$."),
        ("cop",
         "If we divide the useful heat by the final energy, we get the coefficient of performance, COP for short. Here it is four.",
         "Teilen wir die Nutzwärme durch die Endenergie, erhalten wir die Leistungszahl, kurz COP. Hier ist sie vier."),
        ("temp",
         "But it does not always stay that high: the colder the outdoor air, the harder the compressor has to work, and the COP drops.",
         "Sie bleibt aber nicht immer so hoch: Je kälter die Außenluft ist, desto mehr muss der Verdichter leisten, und der COP sinkt."),
        ("jaz",
         "Averaged over the whole year this becomes the seasonal performance factor, in German JAZ. For air-source units it is often around three.",
         "Über das ganze Jahr gemittelt wird daraus die Jahresarbeitszahl, kurz JAZ. Bei Luft-Wärmepumpen liegt sie oft bei rund drei."),
        ("jaz_ref",
         "It is described in the guideline VDI 4650 Blatt 1. The European label calls it SCOP, according to DIN EN 14825.",
         "Beschrieben ist sie in der Richtlinie VDI 4650 Blatt 1. Das europäische Label nennt sie SCOP, nach DIN EN 14825."),
        ("final",
         "Let us look at the energy at the house: fuel in the tank and electricity at the meter are final energy, what is delivered and paid for.",
         "Sehen wir uns die Energie am Haus an: Brennstoff im Tank und Strom am Zähler sind Endenergie, also das, was geliefert und bezahlt wird."),
        ("useful",
         "What then actually warms the rooms is the useful heat, that is, the useful energy. Final energy and useful heat are not the same.",
         "Was die Räume dann tatsächlich erwärmt, ist die Nutzwärme, also die Nutzenergie. Endenergie und Nutzwärme sind nicht dasselbe."),
        ("compare1",
         r"The comparison: from one kilowatt-hour of final energy $Q_{\mathrm{E}}$ wood makes about 0.85 kWh of useful heat $Q_{\mathrm{N}}$, oil 0.94 and gas 0.96.",
         r"Das zeigt der Vergleich: Aus einer Kilowattstunde Endenergie $Q_{\mathrm{E}}$ macht Holz rund 0,85 kWh Nutzwärme $Q_{\mathrm{N}}$, Öl 0,94 und Erdgas 0,96."),
        ("compare2",
         "An electric heater makes exactly one kilowatt-hour of it at the house. With the fuels, the rest is lost in the flue gas.",
         "Ein Elektroheizstab macht daraus am Haus genau eine Kilowattstunde. Bei den Brennstoffen geht der Rest mit dem Abgas verloren."),
        ("power",
         "But electricity is often made from fuels too. Then the flue gas arises at the power station and not in the house.",
         "Aber auch Strom entsteht oft aus Brennstoffen. Dann entsteht das Abgas im Kraftwerk und nicht im Haus."),
        ("compare3",
         "Only heat pumps deliver more, because they add ambient heat: with air about 3 kWh of useful heat, with ground heat about 4 kWh.",
         "Mehr liefern nur die Wärmepumpen, weil sie Umweltwärme dazuholen: mit Luft rund 3 kWh Nutzwärme, mit Erdwärme rund 4 kWh."),
    ]
    TOPIC_ENDS = ("valve", "jaz_ref", "useful")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Heat pump — lifting energy to a higher temperature level", "Wärmepumpe — Energie auf höheres Temperaturniveau übertragen"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "move"))
        self.play(FadeIn(caption), run_time=0.3)

        comp_c, valve_c = np.array([-1.3, 1.5, 0.0]), np.array([-1.3, -0.35, 0.0])

        def serpentine(face, sign, y_in, y_out, reach_near, reach_far):
            far, near = face + sign * reach_far, face + sign * reach_near
            ys = np.linspace(y_in, y_out, 4)
            xs = [(face, far), (far, near), (near, far), (far, face)]
            pts = []
            for y, (x0, x1) in zip(ys, xs):
                pts += [np.array([x0, y, 0.0]), np.array([x1, y, 0.0])]
            return [p for k, p in enumerate(pts) if k == 0 or np.linalg.norm(p - pts[k - 1]) > 1e-9]

        evap_pts, cond_pts = serpentine(-2.75, -1, -0.35, 1.5, 0.44, 0.7), serpentine(2.55, 1, 1.5, -0.35, 0.2, 0.46)
        loop_pts = [*evap_pts, comp_c, *cond_pts, valve_c, evap_pts[0]]
        loop = VMobject(stroke_width=3, color=P_WHITE, stroke_opacity=0.55)
        loop.set_points_as_corners(loop_pts)
        reach = np.concatenate([[0.0], np.cumsum([np.linalg.norm(b - a) for a, b in zip(loop_pts, loop_pts[1:])])])
        reach /= reach[-1]
        n_e, n_c = len(evap_pts), len(cond_pts)
        at = {"tl": reach[n_e - 1], "comp": reach[n_e], "tr": reach[n_e + 1], "br": reach[n_e + n_c],
              "valve": reach[n_e + n_c + 1]}
        loop_path = loop.copy()
        home = _room(np.array([3.64, 0.75, 0.0]), w=5.72, h=2.7, window_side="right", window=(0.34, 0.86))
        metre = room_metre(home["h"])
        sleeves = VGroup(*[Rectangle(width=home["wall"], height=0.13, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(
            np.array([home["x_l"] - home["wall"] / 2, y, 0.0])) for y in (comp_c[1], valve_c[1])]).set_z_index(5)
        wall = VGroup(home["group"], sleeves)
        out_tag = Text(tr("outside", "außen"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(np.array([-0.15, 2.2, 0.0]))
        in_tag = Text(tr("inside", "innen"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(np.array([1.25, 1.88, 0.0]))
        cold_bg = Rectangle(width=7.28, height=3.35, stroke_width=0, fill_color=P_BLUE, fill_opacity=0.06).move_to(
            np.array([-3.26, 0.75, 0.0]))

        evap = _fitted_staffage("physics-fundamentals-evaporator", width=0.9, height=2.25).move_to(np.array([-3.2, 0.575, 0.0])).set_z_index(1)
        cond = _fitted_staffage("physics-fundamentals-condenser", width=0.9, height=2.25).move_to(np.array([3.0, 0.575, 0.0])).set_z_index(1)
        comp = _fitted_staffage("physics-fundamentals-compressor", height=0.9, rate=0.0, loop=True).move_to(comp_c).set_z_index(1)
        valve = _expansion_valve(valve_c).set_z_index(6)
        lbl_evap = Text(tr("Evaporator", "Verdampfer"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(np.array([-4.6, 1.95, 0.0]))
        lbl_comp = Text(tr("Compressor", "Verdichter"), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([-1.3, 0.84, 0.0]))
        lbl_cond = Text(tr("Condenser", "Verflüssiger"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(np.array([1.72, 0.55, 0.0]))
        lbl_valve = Text(tr("Expansion valve", "Expansionsventil"), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(
            np.array([-1.3, 0.1, 0.0]))
        air_paths = [smooth_path([np.array([-6.6, y, 0.0]), np.array([-3.7, y, 0.0])]) for y in (0.05, 0.6, 1.15)]
        air_rays = flow_guides(air_paths, P_GREEN, opacity=0.3, visible=False)
        air_lbl = _m(tr(r"\text{Outdoor air}\;10\,\mathrm{°C}", r"\text{Außenluft}\;10\,\mathrm{°C}"), np.array([-5.1, -0.5, 0.0]), size=LABEL_FONT_SIZE,
                     color=P_GREEN)
        power = Arrow(np.array([-1.3, 2.58, 0.0]), comp.get_top(), buff=0.02, color=P_CYAN, stroke_width=5,
                      max_tip_length_to_length_ratio=0.3)
        power_lbl = Text(tr("Electricity", "Strom"), font_size=LABEL_FONT_SIZE, color=P_CYAN).next_to(power, LEFT, buff=0.12)
        radiator = _side_radiator(np.array([home["x_r"], home["y_f"], 0.0]), metre, mirror=True)
        rad_x, rad_low, rad_high = radiator.get_center()[0], radiator.get_bottom()[1] + 0.06, radiator.get_top()[1] - 0.12
        feed = [np.array(q, dtype=float) for q in ((3.12, 0.95, 0.0), (4.6, 0.95, 0.0), (4.6, rad_high, 0.0), (rad_x, rad_high, 0.0))]
        back = [np.array(q, dtype=float) for q in ((rad_x, rad_low, 0.0), (4.6, rad_low, 0.0), (4.6, 0.1, 0.0), (3.12, 0.1, 0.0))]
        hot_rays = VGroup(VMobject(stroke_width=3, color=P_RED).set_points_as_corners(feed),
                          VMobject(stroke_width=3, color=P_ORANGE).set_points_as_corners(back))
        water_path = VMobject().set_points_as_corners(feed + back + feed[:1])
        rad_heat = [np.array([radiator.get_left()[0] - 0.04, y, 0.0]) for y in np.linspace(rad_low + 0.12, rad_high, 3)]
        flows = {"water": False}
        rad_lbl = _m(rf"\text{{{tr('Heating water', 'Heizwasser')}}}\;35\,\mathrm{{°C}}", np.array([4.75, 1.14, 0.0]), size=LABEL_FONT_SIZE,
                     color=P_RED)
        refrigerant = _gradient([(0.0, P_BLUE), (at["tl"] + 0.015, P_CYAN), (at["comp"], P_CYAN),
                                 (at["comp"] + 0.04, P_RED), (at["tr"], P_RED), (at["br"] + 0.015, P_ORANGE),
                                 (at["valve"] - 0.04, P_TEAL), (at["valve"], P_BLUE), (1.0, P_BLUE)])

        green_to_blue = _gradient([(0.0, P_GREEN), (0.8, P_GREEN), (1.0, P_BLUE)])
        short_air = [smooth_path([np.array([-4.75, y, 0.0]), np.array([-3.7, y, 0.0])]) for y in (0.05, 0.6, 1.15)]
        machine = _live_flow([([loop_path], P_CYAN, None, refrigerant, True)], waves=22, radius=0.07, period=4.0)
        air_flow = _live_flow([(air_paths, P_GREEN, None, green_to_blue, False)], waves=4, radius=0.07, period=4.0)
        near_air = _live_flow([(short_air, P_GREEN, None, green_to_blue, False)], waves=2, radius=0.07, period=2.4)
        water_flow = _live_flow([([water_path], P_RED, None, _gradient([(0.0, P_RED), (0.3, P_RED), (0.5, P_ORANGE), (1.0, P_ORANGE)]), True)],
                                waves=8, radius=0.07, period=4.0)

        def running(run_time: float):
            return [_wall_ripples(rad_heat, r_max=0.7, facing=PI, cycles=max(1.0, run_time / 1.8))] if flows["water"] else []

        def cycle(run_time=4.0, extra=None):
            anims = [*running(run_time), *(extra or [])]
            self.play(*anims, run_time=run_time) if anims else self.wait(run_time, frozen_frame=False)

        loop.set_z_index(5)
        hot_rays.set_z_index(0)
        air_in = Arrow(np.array([-6.6, 0.6, 0.0]), np.array([-3.75, 0.6, 0.0]), buff=0, color=P_GREEN, stroke_width=9, max_tip_length_to_length_ratio=0.14)
        heat_out = Arrow(np.array([3.3, 0.6, 0.0]), np.array([5.7, 0.6, 0.0]), buff=0, color=P_RED, stroke_width=9, max_tip_length_to_length_ratio=0.17)
        cold_tag = Text(tr("cold outdoor air", "kalte Außenluft"), font_size=LABEL_FONT_SIZE, color=P_GREEN).next_to(air_in, UP, buff=0.12).align_to(air_in, LEFT)
        warm_tag = Text(tr("warm house", "warmes Haus"), font_size=LABEL_FONT_SIZE, color=P_RED).next_to(heat_out, UP, buff=0.12).align_to(heat_out, RIGHT)
        self.play(FadeIn(cold_bg), FadeIn(wall), FadeIn(out_tag), FadeIn(in_tag), Create(loop), FadeIn(evap),
                  FadeIn(cond), FadeIn(comp), FadeIn(valve), FadeIn(radiator), run_time=1.4)
        self.add(machine)
        cycle(2.0)
        self.play(GrowArrow(air_in), FadeIn(cold_tag), run_time=1.2)
        self.play(GrowArrow(heat_out), FadeIn(warm_tag), run_time=1.2)
        hold_for(self, N, "move", used=BEAT_SUBTITLE_FADE + 0.3 + 5.8, during=running)
        self.play(FadeOut(VGroup(air_in, heat_out, cold_tag, warm_tag)), run_time=0.4)

        caption = swap_caption(self, caption, subtitle_text(N, "evap"))
        self.play(FadeIn(lbl_evap), FadeIn(air_lbl), FadeIn(air_rays), Indicate(evap, color=P_CYAN, scale_factor=1.0), run_time=1.2)
        self.add(air_flow)
        cycle()
        hold_for(self, N, "evap", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "comp"))
        self.play(FadeIn(lbl_comp), GrowArrow(power), FadeIn(power_lbl), run_time=0.9)
        comp.rate = 1.0
        cycle()
        hold_for(self, N, "comp", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "cond"))
        self.play(FadeIn(lbl_cond), LaggedStart(*[Create(r) for r in hot_rays], lag_ratio=0.2), FadeIn(rad_lbl),
                  Indicate(cond, color=P_RED, scale_factor=1.0), run_time=1.2)
        flows["water"] = True
        self.add(water_flow)
        cycle()
        hold_for(self, N, "cond", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "valve"))
        self.play(FadeIn(lbl_valve), Indicate(valve, color=P_BLUE, scale_factor=1.0), run_time=0.9)
        cycle()
        hold_for(self, N, "valve", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "balance"))
        unit, base = 0.5, float(home["y_f"])
        flows["water"] = False
        self.play(FadeOut(radiator), FadeOut(rad_lbl), FadeOut(hot_rays), FadeOut(water_flow), run_time=0.5)

        def block(x, h, color, width=0.55, y0=base):
            return Rectangle(width=width, height=h, stroke_width=1.5, color=color, fill_color=color,
                             fill_opacity=0.65).move_to(np.array([x, y0 + h / 2, 0.0]))

        stack_x, tower_x = 5.44, 5.98
        w_bar = block(stack_x, unit, P_CYAN, width=0.42)
        u_bar = block(stack_x, 3 * unit, P_GREEN, width=0.42, y0=base + unit)
        w_lbl = _word_over_value(tr("Final energy", "Endenergie"), r"Q_{\mathrm{E}} = 1\,\mathrm{kWh}", np.array([stack_x - 0.35, base + 0.37, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN)
        u_lbl = _word_over_value(tr("Ambient heat", "Umweltwärme"), r"Q_{\mathrm{U}} = 3\,\mathrm{kWh}", np.array([stack_x - 0.35, base + 2.1 * unit, 0.0]), size=LABEL_FONT_SIZE, color=P_GREEN)
        _until(self, 2.0, running)
        self.play(Indicate(power, color=P_CYAN, scale_factor=1.0), GrowFromEdge(w_bar, DOWN), FadeIn(w_lbl), run_time=0.9)
        _until(self, 5.1, running)
        self.play(Indicate(air_rays, color=P_GREEN, scale_factor=1.0), GrowFromEdge(u_bar, DOWN), FadeIn(u_lbl), run_time=0.9)
        h_frame = Rectangle(width=0.52, height=4 * unit + 0.02, color=P_RED, stroke_width=3).move_to(
            np.array([stack_x, base + 2 * unit + 0.03, 0.0]))
        h_lbl = _word_over_value(tr("Useful heat", "Nutzwärme"), r"Q_{\mathrm{N}} = 4\,\mathrm{kWh}", np.array([stack_x - 0.35, base + 3.72 * unit, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        _until(self, 7.3, running)
        self.play(Create(h_frame), FadeIn(h_lbl), run_time=0.7)
        hold_for(self, N, "balance", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "cop"))
        tower = VGroup(*[block(tower_x, unit, P_CYAN, width=0.34, y0=base + k * unit) for k in range(4)])
        count = ValueTracker(0)
        count_read = _readout(lambda: rf"\times\,{int(count.get_value())}", np.array([tower_x, base + 4 * unit + 0.12, 0.0]),
                              size=LABEL_FONT_SIZE, color=P_CYAN, edge="center")
        _reveal(self, count_read)
        for k in range(4):
            self.play(stage.transition("physics.fundamentals.cop.bar-copy", source=w_bar, target=tower[k]), count.animate.set_value(k + 1), run_time=0.45)
        row, box, items = _panel([
            (None, r"\mathrm{COP}", P_PRIMARY), (None, "=", P_WHITE),
            ("f", r"\frac{\textcolor{semio_primary}{Q_{\mathrm{N}}}}{\textcolor{semio_secondary}{Q_{\mathrm{E}}}}".replace("semio_primary", semio_color("primary")).replace("semio_secondary", semio_color("secondary")), P_WHITE),
            (None, "=", P_WHITE), (None, r"\frac{4\,\mathrm{kWh}}{1\,\mathrm{kWh}}", P_WHITE), (None, "=", P_WHITE),
            ("v", "4", P_YELLOW),
        ])
        _until(self, 3.0, running)
        self.play(FadeIn(row), Create(box), FadeOut(lbl_valve), run_time=0.9)
        hold_for(self, N, "cop", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "temp"))
        self.play(FadeOut(tower), FadeOut(count_read), FadeOut(w_bar), FadeOut(u_bar),
                  FadeOut(w_lbl), FadeOut(u_lbl), FadeOut(h_lbl), FadeOut(air_lbl), FadeOut(row), FadeOut(box),
                  run_time=0.6)
        t_out = ValueTracker(BALANCE_OUTDOOR_C)

        thermo = _thermometer(np.array([-5.9, -0.15, 0.0]), height=1.6, color=P_BLUE, level=0.5)
        thermo["level"].add_updater(lambda m: m.set_value((t_out.get_value() + 15) / 30))
        t_read = _readout(lambda: rf"{label_number(round(t_out.get_value()))}\,\mathrm{{°C}}", np.array([-5.55, 0.95, 0.0]),
                          size=LABEL_FONT_SIZE, color=P_BLUE)

        def live_stack():
            w = 4.0 / _cop_at(t_out.get_value())
            low = block(stack_x, w * unit, P_CYAN, width=0.42)
            high = block(stack_x, (4.0 - w) * unit, P_GREEN, width=0.42, y0=base + w * unit)
            return VGroup(low, high)

        stack = always_redraw(live_stack)
        cop_read = _readout(lambda: rf"\mathrm{{COP}} \approx {label_number(_cop_at(t_out.get_value()), 1)}",
                            np.array([stack_x, base + 4 * unit + 0.2, 0.0]), color=P_YELLOW, edge="center")
        w_live = _readout(lambda: rf"Q_{{\mathrm{{E}}}} = {label_number(4.0 / _cop_at(t_out.get_value()), 2)}\,\mathrm{{kWh}}",
                          np.array([stack_x - 0.35, base + 0.2, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN, edge="right")
        self.play(FadeOut(air_rays), FadeOut(air_flow), FadeIn(thermo["group"]), FadeIn(thermo["column"]), run_time=0.6)
        self.add(near_air)
        self.add(stack)
        _reveal(self, cop_read, t_read, w_live)
        self.bring_to_front(h_frame)
        _until(self, 1.9, running)
        self.play(t_out.animate(rate_func=linear).set_value(-10.0), *running(3.4), run_time=3.4)
        hold_for(self, N, "temp", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "jaz"))
        self.play(t_out.animate.set_value(12.0), *running(1.8), run_time=1.8)
        self.play(t_out.animate.set_value(2.0), *running(1.4), run_time=1.4)
        jaz = _m(tr(r"\text{Seasonal performance factor}\; \mathrm{SPF} \approx 3", r"\text{Jahresarbeitszahl}\; \mathrm{JAZ} \approx 3"), np.array([6.6, -1.42, 0.0]),
                 size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right")
        self.play(FadeIn(jaz, shift=DOWN * 0.1), run_time=0.7)
        hold_for(self, N, "jaz", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "jaz_ref"))
        jaz_ref = VGroup(*[_m(rf"\text{{{line}}}", size=LABEL_FONT_SIZE, color=P_PRIMARY)
                           for line in _references.cite(("vdi-4650-1", "jaz"), ("din-en-14825", "scop")).split("\n")]).arrange(DOWN, buff=0.08, aligned_edge=RIGHT)
        jaz_ref.next_to(jaz, DOWN, buff=0.12, aligned_edge=RIGHT)
        _until(self, 1.2, running)
        self.play(FadeIn(jaz_ref, shift=DOWN * 0.1), run_time=0.7)
        hold_for(self, N, "jaz_ref", during=running)

        caption = swap_caption(self, caption, subtitle_text(N, "final"))
        thermo["level"].clear_updaters()
        self.play(*[FadeOut(m) for m in self.mobjects if m not in (subtitle, caption)], run_time=0.7)
        fe_house = _build_cross_section_house(center=np.array([2.6, 0.0, 0.0]))
        fe_people = _furnish_house(fe_house)
        fe_metre = room_metre(fe_house["storey_height"])
        fe_floor = float(fe_house["y_f"])
        fe_levels = (fe_floor, float(fe_house["level_1"].get_top()[1]))
        fe_heater = _side_radiator(np.array([fe_house["x_l"], fe_floor, 0.0]), fe_metre)
        fe_radiators = VGroup(fe_heater, _side_radiator(np.array([fe_house["x_l"], fe_levels[1], 0.0]), fe_metre))
        fe_boiler = _staffage("shared-boiler-heating-cycle", unit=fe_metre)
        fe_boiler.move_to(np.array([fe_house["x_l"] + 1.0, fe_levels[0] + 1.35 * fe_metre, 0.0]))
        fe_riser_x = fe_radiators[0].get_right()[0] + 0.12
        fe_main_y = fe_levels[0] + 0.07
        fe_pipes = VGroup(*[VMobject(color=P_RED, stroke_width=2.6).set_points_as_corners([np.array(q, dtype=float) for q in run]) for run in (
            ((fe_boiler.get_center()[0], fe_boiler.get_bottom()[1], 0.0), (fe_boiler.get_center()[0], fe_main_y, 0.0), (fe_radiators[0].get_center()[0], fe_main_y, 0.0)),
            ((fe_riser_x, fe_main_y, 0.0), (fe_riser_x, fe_levels[1] + 0.07, 0.0), (fe_radiators[1].get_center()[0], fe_levels[1] + 0.07, 0.0)))])
        fe_niche = section_material(Rectangle(width=0.1 * fe_metre, height=float(fe_house["level_1"].get_bottom()[1]) - fe_floor)).move_to(
            np.array([fe_boiler.get_right()[0] + 0.05 * fe_metre, (fe_floor + float(fe_house["level_1"].get_bottom()[1])) / 2, 0.0]))
        fe_limit_x = 0.0
        fe_limit = DashedLine(np.array([fe_limit_x, -1.4, 0.0]), np.array([fe_limit_x, 2.2, 0.0]), color=P_WHITE,
                              stroke_width=2, dash_length=0.12)
        fe_limit_tag = Text(tr("Building boundary", "Gebäudegrenze"), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(fe_limit, UP, buff=0.1)
        fe_fuel_y, fe_power_y, fe_start = 0.55, -0.75, -4.7
        fe_fuel = Arrow(np.array([fe_start, fe_fuel_y, 0.0]), np.array([fe_limit_x - 0.05, fe_fuel_y, 0.0]), buff=0, color=P_ORANGE,
                        stroke_width=5)
        fe_power = Arrow(np.array([fe_start, fe_power_y, 0.0]), np.array([fe_limit_x - 0.05, fe_power_y, 0.0]), buff=0, color=P_CYAN,
                         stroke_width=5)
        fe_tank_shell = RoundedRectangle(width=1.3, height=0.85, corner_radius=0.3, color=P_WHITE, stroke_width=2.5).move_to(np.array([fe_start - 0.75, fe_fuel_y, 0.0]))
        fe_tank_level = Intersection(fe_tank_shell, Rectangle(width=1.3, height=0.55).align_to(fe_tank_shell, DOWN).set_x(fe_tank_shell.get_x()),
                                     color=P_ORANGE, stroke_width=0, fill_opacity=0.7)
        fe_tank = VGroup(fe_tank_level, fe_tank_shell)
        fe_meter = _fitted_staffage("shared-electricity-meter-run", height=0.95).move_to(np.array([fe_start - 0.75, fe_power_y, 0.0]))
        fe_fuel_lbl = Text(tr("Fuel in the tank", "Brennstoff im Tank"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(fe_fuel, UP, buff=0.12,
                                                                                                           aligned_edge=LEFT).shift(RIGHT * 0.15)
        fe_power_lbl = Text(tr("Electricity at the meter", "Strom am Zähler"), font_size=LABEL_FONT_SIZE, color=P_CYAN).next_to(fe_power, UP, buff=0.12,
                                                                                                       aligned_edge=LEFT).shift(RIGHT * 0.15)
        fe_brace = Brace(Line(np.array([fe_start - 1.4, 1.25, 0.0]), np.array([fe_limit_x - 0.1, 1.25, 0.0])), UP, color=P_YELLOW)
        fe_lbl = _m(tr(r"\text{Final energy}\; Q_{\mathrm{E}}", r"\text{Endenergie}\; Q_{\mathrm{E}}"), color=P_YELLOW).next_to(fe_brace, UP, buff=0.12)
        fe_heat_lbl = _m(tr(r"\text{Useful heat}\; Q_{\mathrm{N}}", r"\text{Nutzwärme}\; Q_{\mathrm{N}}"), np.array([2.6, 1.3, 0.0]), size=LABEL_FONT_SIZE, color=P_RED)
        fe_sources = [np.array([r.get_right()[0] + 0.03, r.get_center()[1], 0.0]) for r in fe_radiators]

        def fe_warm(rt: float):
            return _wall_ripples(fe_sources, r_max=0.5, facing=0.0, cycles=max(1.0, rt / 1.6))

        self.play(FadeIn(fe_house["group"]), FadeIn(fe_people), FadeIn(fe_radiators), FadeIn(fe_niche), FadeIn(fe_boiler), FadeIn(fe_pipes), Create(fe_limit),
                  FadeIn(fe_limit_tag), run_time=1.0)
        _until(self, 1.9)
        self.play(FadeIn(fe_tank), GrowArrow(fe_fuel), FadeIn(fe_fuel_lbl), run_time=1.2)
        self.play(FadeIn(fe_meter), GrowArrow(fe_power), FadeIn(fe_power_lbl), run_time=1.2)
        self.play(GrowFromCenter(fe_brace), FadeIn(fe_lbl), run_time=0.8)
        self.play(*[ShowPassingFlash(_shaft(arrow, 10), time_width=0.5) for arrow in (fe_fuel, fe_power)], run_time=1.6)
        hold_for(self, N, "final")

        caption = swap_caption(self, caption, subtitle_text(N, "useful"))
        ne_row, ne_box, _ = _panel([
            (None, tr(r"\text{Final energy}\; Q_{\mathrm{E}}\; \text{(paid for)}", r"\text{Endenergie}\; Q_{\mathrm{E}}\; \text{(bezahlt)}"), P_YELLOW),
            (None, "≠", P_WHITE),
            (None, tr(r"\text{Useful heat}\; Q_{\mathrm{N}}\; \text{(warms the rooms)}", r"\text{Nutzwärme}\; Q_{\mathrm{N}}\; \text{(wärmt die Räume)}"), P_RED),
        ], size=BODY_FONT_SIZE)
        self.play(*[ShowPassingFlash(pipe.copy().set_stroke(color=P_YELLOW, width=6), time_width=0.5) for pipe in fe_pipes], run_time=1.2)
        self.play(fe_warm(2.0), FadeIn(fe_heat_lbl), run_time=2.0)
        self.play(FadeIn(ne_row), Create(ne_box), fe_warm(1.2), run_time=1.2)
        hold_for(self, N, "useful", during=lambda rt: [fe_warm(rt)])

        self.play(*[FadeOut(m) for m in self.mobjects if m not in (subtitle, caption)], run_time=0.3)
        caption = swap_caption(self, caption, subtitle_text(N, "compare1"))
        cb, cu = -1.3, 0.74
        xs = [-4.8, -2.9, -1.0, 0.9, 2.8, 4.7]
        specs = [
            (tr("Wood\nchips", "Holz-\nhackschnitzel"), 0.85, "fuel"), (tr("Fuel oil\ncondensing", "Heizöl\nBrennwert"), 0.94, "fuel"),
            (tr("Natural gas\ncondensing", "Erdgas\nBrennwert"), 0.96, "fuel"), (tr("Electric\nheating rod", "Elektro-\nheizstab"), 1.0, "el"),
            (tr("Air HP\n(SPF)", "Luft-WP\n(JAZ)"), 3.0, "hp"), (tr("Ground HP\n(SPF)", "Erd-WP\n(JAZ)"), 4.0, "hp"),
        ]
        base_line = Line(np.array([-5.3, cb, 0.0]), np.array([5.9, cb, 0.0]), color=P_WHITE, stroke_width=2)
        one_line = DashedLine(np.array([-5.3, cb + cu, 0.0]), np.array([5.9, cb + cu, 0.0]), color=P_WHITE,
                              stroke_width=1.6, stroke_opacity=0.6, dash_length=0.1)
        one_lbl = _m(r"Q_{\mathrm{E}} = 1\,\mathrm{kWh}", np.array([-6.9, cb + cu - 0.06, 0.0]), size=LABEL_FONT_SIZE, color=P_WHITE,
                     edge="left")
        names = VGroup(*[
            _m(rf"\text{{{line}}}", np.array([x, cb - 0.34 - 0.3 * i, 0.0]), size=LABEL_FONT_SIZE)
            for x, (name, _v, _k) in zip(xs, specs) for i, line in enumerate(name.split("\n"))
        ])
        axis_lbl = _m(tr(r"\text{Useful heat}\; Q_{\mathrm{N}}\; \text{from}\; Q_{\mathrm{E}} = 1\,\mathrm{kWh}\; \text{final energy}",
                         r"\text{Nutzwärme}\; Q_{\mathrm{N}}\; \text{aus}\; Q_{\mathrm{E}} = 1\,\mathrm{kWh}\; \text{Endenergie}"),
                      np.array([0.0, 2.7, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY)
        legend = VGroup(*[
            VGroup(Square(side_length=0.2, stroke_width=0, fill_color=c, fill_opacity=0.75),
                   Text(t, font_size=LABEL_FONT_SIZE, color=c)).arrange(RIGHT, buff=0.12)
            for t, c in ((tr("Fuel (final energy)", "Brennstoff (Endenergie)"), P_ORANGE), (tr("Electricity (final energy)", "Strom (Endenergie)"), P_CYAN), (tr("Ambient heat", "Umweltwärme"), P_GREEN))
        ]).arrange(RIGHT, buff=0.4).move_to(np.array([0.0, 2.15, 0.0]))
        grow = [ValueTracker(0.0) for _ in specs]

        def bar_for(i):
            def build():
                x, (_n, value, kind) = xs[i], specs[i]
                v = value * grow[i].get_value()
                if kind == "hp":
                    el = min(v, 1.0)
                    parts = [block(x, max(0.002, el * cu), P_CYAN, width=0.9, y0=cb)]
                    if v > 1.0:
                        parts.append(block(x, (v - 1.0) * cu, P_GREEN, width=0.9, y0=cb + cu))
                    return VGroup(*parts)
                return VGroup(block(x, max(0.002, v * cu), P_ORANGE if kind == "fuel" else P_CYAN, width=0.9, y0=cb))
            return always_redraw(build)

        def value_for(i):
            x, (_n, value, _k) = xs[i], specs[i]
            return _m(label_number(value, 2 if value < 2 else 0), np.array([x, cb + value * cu - 0.26, 0.0]),
                      size=LABEL_FONT_SIZE, color=P_WHITE)

        bars = [bar_for(i) for i in range(len(specs))]
        values = [value_for(i) for i in range(len(specs))]
        self.play(Create(base_line), FadeIn(names), FadeIn(axis_lbl), FadeIn(legend), run_time=0.9)
        _until(self, 2.6)
        self.play(Create(one_line), FadeIn(one_lbl), run_time=0.9)
        self.add(*bars)
        for i, second in enumerate((6.0, 8.9, 10.1)):
            _until(self, second)
            self.play(grow[i].animate.set_value(1.0), run_time=0.8)
            self.play(FadeIn(values[i]), run_time=0.3)
        hold_for(self, N, "compare1")

        caption = swap_caption(self, caption, subtitle_text(N, "compare2"))
        losses = VGroup(*[
            DashedVMobject(Rectangle(width=0.9, height=(1 - specs[i][1]) * cu, color=P_ORANGE, stroke_width=1.6).move_to(
                np.array([xs[i], cb + (1 + specs[i][1]) / 2 * cu, 0.0])), num_dashes=14)
            for i in range(3)
        ])
        loss_lbl = Text(tr("Flue gas at the house", "Abgas am Haus"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(np.array([xs[1], cb + cu + 1.35, 0.0]))
        loss_arrows = VGroup(*[Arrow(np.array([xs[i], cb + cu + 0.08, 0.0]), np.array([xs[i], cb + cu + 0.72, 0.0]), buff=0, color=P_ORANGE,
                                     stroke_width=4, stroke_opacity=0.75, max_tip_length_to_length_ratio=0.25) for i in range(3)])
        loss_brace = Brace(Line(np.array([xs[0] - 0.45, cb + cu + 0.8, 0.0]), np.array([xs[2] + 0.45, cb + cu + 0.8, 0.0])), UP, buff=0.0, color=P_ORANGE)
        _until(self, 1.3)
        self.play(grow[3].animate.set_value(1.0), run_time=1.0)
        self.play(FadeIn(values[3]), run_time=0.4)
        _until(self, 4.2)
        self.play(Create(losses), run_time=0.8)
        self.play(LaggedStart(*[GrowArrow(a) for a in loss_arrows], lag_ratio=0.2), FadeIn(loss_brace), FadeIn(loss_lbl), run_time=1.0)
        hold_for(self, N, "compare2")

        caption = swap_caption(self, caption, subtitle_text(N, "power"))
        plant_start, plant_end = np.array([xs[3], cb + cu + 0.08, 0.0]), np.array([xs[3], cb + cu + 1.05, 0.0])
        plant_arrow = Arrow(plant_start, plant_end, buff=0, color=P_ORANGE, stroke_width=4, stroke_opacity=0.75,
                            max_tip_length_to_length_ratio=0.25)
        plant_lbl = Text(tr("Exhaust at the power plant", "Abgas im Kraftwerk"), font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            plant_end + UP * 0.3)
        _until(self, 2.4)
        self.play(GrowArrow(plant_arrow), FadeIn(plant_lbl, shift=UP * 0.1), run_time=1.0)
        self.play(ShowPassingFlash(_shaft(plant_arrow, 7), time_width=0.5), run_time=1.0)
        hold_for(self, N, "power")

        caption = swap_caption(self, caption, subtitle_text(N, "compare3"))
        _until(self, 3.0)
        self.play(grow[4].animate.set_value(1.0), run_time=1.4)
        self.play(FadeIn(values[4]), run_time=0.4)
        _until(self, 6.0)
        self.play(grow[5].animate.set_value(1.0), run_time=1.4)
        self.play(FadeIn(values[5]), run_time=0.4)
        hold_for(self, N, "compare3")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat5 – Radiation: short-wave in, long-wave trapped
class Beat5_Strahlung(Scene):
    NARRATION = [
        ("sun",
         "The sun brings energy too. It radiates short-wave: visible light and near infrared. Glass lets most of this through.",
         "Auch die Sonne bringt Energie. Sie strahlt kurzwellig: sichtbares Licht und nahes Infrarot. Glas lässt das größtenteils durch."),
        ("g",
         "The share that passes is described by the g-value. For triple glazing it is about half.",
         "Welcher Anteil hindurchkommt, beschreibt der g-Wert. Bei einer Dreifachverglasung ist es rund die Hälfte."),
        ("gain",
         r"Then there are the window area $A$ and the irradiance $I_{\mathrm{s}}$. Multiplied together, all three give the solar heat flow.",
         r"Dazu kommen die Fensterfläche $A$ und die Einstrahlung $I_{\mathrm{s}}$. Alle drei miteinander malgenommen ergeben den solaren Wärmestrom."),
        ("absorb",
         "Inside, this radiation hits floor and walls, and the surfaces warm up.",
         "Drinnen trifft diese Strahlung auf Boden und Wände, und die Oberflächen erwärmen sich."),
        ("long",
         "The warm surfaces now radiate themselves, but long-wave, in the infrared.",
         "Die warmen Oberflächen strahlen nun selbst, allerdings langwellig, im Infrarot."),
        ("lens",
         "We see the difference under the magnifier: radiation is a wave. Sunlight has a short wavelength and carries a lot of energy.",
         "Den Unterschied sehen wir unter der Lupe: Strahlung ist eine Welle. Sonnenlicht hat eine kurze Wellenlänge und trägt viel Energie."),
        ("lens_long",
         "The warm room, by contrast, radiates with a much longer wavelength, and this radiation carries less energy.",
         "Der warme Raum strahlt dagegen mit einer viel größeren Wellenlänge, und diese Strahlung trägt weniger Energie."),
        ("trap",
         "Glass hardly lets long-wave radiation out again: plain glass absorbs it, a low-e coating reflects it back into the room.",
         "Langwellige Strahlung lässt Glas kaum wieder hinaus: Vollglas nimmt sie auf, eine Low-E-Beschichtung wirft sie in den Raum zurück."),
        ("warm",
         "So the energy stays trapped, and the room warms up. This is the greenhouse effect.",
         "So bleibt die Energie gefangen, und der Raum erwärmt sich. Das ist der Treibhauseffekt."),
        ("winter",
         "In winter this gain helps us, because it saves heating energy.",
         "Im Winter kommt uns dieser Gewinn entgegen, denn er spart Heizwärme."),
        ("summer",
         "In summer it overheats the room. That is why shading belongs outside: it stops the radiation before it reaches the glass.",
         "Im Sommer überhitzt er den Raum. Darum gehört der Sonnenschutz nach außen: Er hält die Strahlung auf, bevor sie das Glas erreicht."),
        ("inner",
         "If the shading is inside, the radiation is already in the room. It warms the slats, and these radiate long-wave into the room.",
         "Liegt der Sonnenschutz innen, ist die Strahlung schon im Raum. Sie erwärmt die Lamellen, und diese strahlen langwellig in den Raum."),
        ("compare",
         "In comparison, the room stays at 22 °C with the outer shading and rises to 30 °C with the inner one. So shading outside works better.",
         "Im Vergleich bleibt der Raum mit dem äußeren Sonnenschutz bei 22 °C, mit dem inneren steigt er auf 30 °C. Außen verschattet wirkt also besser."),
    ]
    TOPIC_ENDS = ("gain", "lens_long", "warm")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Radiation — shortwave in, longwave trapped", "Strahlung — kurzwellig hinein, langwellig gefangen"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "sun"))
        self.play(FadeIn(caption), run_time=0.3)

        room = _room(np.array([1.0, 0.55, 0.0]), w=4.6, h=2.4, window=(0.34, 0.92))
        gx = room["glass_x"]
        sun_dir = np.array([1.0, -0.5, 0.0]) / np.linalg.norm([1.0, -0.5])
        sun_c = np.array([gx, (room["win_lo"] + room["win_hi"]) / 2, 0.0]) - sun_dir * 3.25
        sun = _build_sun(sun_c).scale(0.42)
        bounce_dir = np.array([-sun_dir[0], sun_dir[1], 0.0])

        metre = room_metre(room["h"])
        station = _workstation(room["y_f"], room["x_r"] - 0.1 * metre, metre)
        room["group"].add(station["group"])
        entries = [np.array([gx, y, 0.0]) for y in np.linspace(*_glass_band(room["win_lo"], room["win_hi"], room["wall"], sun_dir), 8)]
        starts = [e - sun_dir * 2.3 for e in entries]
        hits = [_beam_hit(e, sun_dir, room["y_f"] + 0.02, room["x_r"] - 0.02) for e in entries]
        lit_hi = min(hits[-1][0], station["x0"] - 0.15)
        beams_out = VGroup(*[_beam(s, e) for s, e in zip(starts, entries)])
        reflected = VGroup(*[_beam(e, e + bounce_dir * REFLECT_LEN, opacity=0.28, width=2.0) for e in entries])
        shaft = Polygon(entries[0], *hits, entries[-1], stroke_width=0, fill_color=P_YELLOW, fill_opacity=0.0)
        patch = VMobject(color=P_YELLOW, stroke_width=6, stroke_opacity=0.85)
        patch.set_points_as_corners(hits)
        free = [k for k, hit in enumerate(hits) if hit[0] < station["x0"]]
        pass_paths = [[starts[k], entries[k], hits[k]] for k in free]
        split_paths = [[starts[k], entries[k], entries[k] + bounce_dir * REFLECT_LEN] for k in (0, 2, 4, 6)]
        i_sun = _example.I_S_CLEAR_W_M2
        i_lbl = _m(rf"I_{{\mathrm{{s}}}} = {label_number(i_sun)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", sun_c + LEFT * 0.4 + DOWN * 0.8, size=LABEL_FONT_SIZE,
                   color=P_YELLOW)
        g_lbl = _m(rf"g_{{\perp}} = {label_number(_example.G_PERP, 2)}", np.array([3.95, 1.05, 0.0]), color=P_YELLOW, edge="left")
        glass_rows = VGroup(_m(tr(r"\text{Triple glazing}", r"\text{Dreifachverglasung}"), np.array([3.95, 2.3, 0.0]), size=LABEL_FONT_SIZE, edge="left"),
                            _m(rf"g_{{\perp}} \approx {label_number(0.5, 1)}", np.array([3.95, 1.95, 0.0]), color=P_YELLOW, edge="left"),
                            _m(tr(r"\text{here: double glazing}", r"\text{hier: Zweifachglas}"), np.array([3.95, 1.4, 0.0]), size=LABEL_FONT_SIZE, edge="left"))
        gi_lbl = _m(rf"g_{{\perp}} \cdot I_{{\mathrm{{s}}}} = {label_number(_example.G_PERP * i_sun)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", np.array([gx + 1.5, room["y_c"] - 0.4, 0.0]),
                    size=LABEL_FONT_SIZE, color=P_YELLOW, edge="left")
        self.play(FadeIn(room["group"]), FadeIn(sun), run_time=1.0)
        self.play(LaggedStart(*[Create(b) for b in beams_out], lag_ratio=0.08), run_time=1.0)
        self.play(shaft.animate.set_fill(opacity=0.16), Create(patch), run_time=0.8)
        _beam_pulses(self, pass_paths, P_YELLOW, repeats=2, run_time=3.0)
        hold_for(self, N, "sun", used=BEAT_SUBTITLE_FADE + 0.3 + 5.8)

        caption = swap_caption(self, caption, subtitle_text(N, "g"))
        self.play(LaggedStart(*[Create(r) for r in reflected], lag_ratio=0.08),
                  Indicate(room["glass"], color=P_ORANGE, scale_factor=1.0), FadeIn(i_lbl), run_time=0.9)
        _until(self, 1.6)
        _beam_pulses(self, pass_paths + split_paths, P_YELLOW, repeats=1, run_time=2.6, extra=[FadeIn(glass_rows[:2])])
        self.play(FadeIn(glass_rows[2]), FadeIn(g_lbl), FadeIn(gi_lbl, shift=RIGHT * 0.1), run_time=0.8)
        norm_tag = _m(rf"\text{{{_references.cite('din-en-410')} · }}\; g_{{\perp}}", np.array([6.9, 0.5, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right")
        self.play(FadeIn(norm_tag), run_time=0.4)
        hold_for(self, N, "g")

        caption = swap_caption(self, caption, subtitle_text(N, "gain"))
        pane_c = np.array([5.6, 0.1, 0.0])
        pane_h = 0.96
        pane_w = pane_h * _example.WINDOW_W_M / _example.WINDOW_H_M
        pane = Rectangle(width=pane_w, height=pane_h, color=P_CYAN, stroke_width=2.5).move_to(pane_c)
        a_frac = ValueTracker(0.0)
        pane_fill = always_redraw(lambda: Rectangle(
            width=pane_w, height=max(0.002, pane_h * a_frac.get_value()), stroke_width=0, fill_color=P_CYAN,
            fill_opacity=0.35).move_to(pane.get_bottom() + UP * pane_h * a_frac.get_value() / 2))
        w_dim = _dim_across(pane.get_corner(DL) + DOWN * 0.18, pane.get_corner(DR) + DOWN * 0.18, color=P_WHITE)
        h_dim = dim_arrow(pane.get_corner(DL) + LEFT * 0.18, pane.get_corner(UL) + LEFT * 0.18, color=P_WHITE)
        w_lbl = _m(rf"{label_number(_example.WINDOW_W_M, 1)}\,\mathrm{{m}}", w_dim.get_center() + DOWN * 0.32, size=LABEL_FONT_SIZE)
        h_lbl = _m(rf"{label_number(_example.WINDOW_H_M, 1)}\,\mathrm{{m}}", size=LABEL_FONT_SIZE).next_to(h_dim, LEFT, buff=0.08)
        a_read = _readout(lambda: rf"A = {label_number(_example.WINDOW_A_M2 * a_frac.get_value(), 2)}\,\mathrm{{m^{{2}}}}",
                          pane.get_top() + UP * 0.3, size=LABEL_FONT_SIZE, color=P_CYAN, edge="center")
        self.play(FadeIn(pane), GrowFromCenter(w_dim), GrowFromCenter(h_dim), FadeIn(w_lbl), FadeIn(h_lbl),
                  FadeOut(reflected), FadeOut(gi_lbl), FadeOut(norm_tag), FadeOut(glass_rows[:2]), VGroup(g_lbl, glass_rows[2]).animate.shift(UP * 0.6), run_time=0.9)
        self.add(pane_fill)
        _reveal(self, a_read)
        self.play(a_frac.animate.set_value(1.0), run_time=1.4)
        row, box, items = _panel([
            (None, r"\dot{Q}_{\mathrm{S}}", P_ORANGE), (None, "=", P_WHITE), ("g", r"g_{\perp}", P_YELLOW),
            (None, r"\cdot", P_WHITE), ("a", "A", P_CYAN), (None, r"\cdot", P_WHITE), ("i", r"I_{\mathrm{s}}", P_YELLOW),
            (None, "=", P_WHITE), ("gv", label_number(_example.G_PERP, 2), P_YELLOW), (None, r"\cdot", P_WHITE),
            ("av", rf"{label_number(_example.WINDOW_A_M2, 2)}\,\mathrm{{m^{{2}}}}", P_CYAN), (None, r"\cdot", P_WHITE),
            ("iv", rf"{label_number(i_sun)}\,\frac{{\mathrm{{W}}}}{{\mathrm{{m^{{2}}}}}}", P_YELLOW), (None, "=", P_WHITE),
            ("r", rf"{label_number(_example.G_PERP * _example.WINDOW_A_M2 * i_sun)}\,\mathrm{{W}}", P_ORANGE),
        ])
        _fill_panel(self, stage, "physics.fundamentals.gain.fly", (row, box, items), {"gv": g_lbl, "av": a_read, "iv": i_lbl}, fly=False)
        formula_panel_mobs = VGroup(row, box)
        hold_for(self, N, "gain")

        skin = 0.09 * metre
        surface_heat = VGroup(*[Rectangle(width=x1 - x0, height=y1 - y0, stroke_width=0, fill_color=P_ORANGE, fill_opacity=0.0).move_to(
            np.array([(x0 + x1) / 2, (y0 + y1) / 2, 0.0])) for x0, x1, y0, y1 in (
            (room["x_l"], room["x_r"], room["y_f"] - skin, room["y_f"]), (room["x_l"] - skin, room["x_l"], room["y_f"], room["win_lo"] - 0.05),
            (room["x_r"], room["x_r"] + skin, room["y_f"], room["center"][1]))]).set_z_index(5)
        self.add(surface_heat)
        caption = swap_caption(self, caption, subtitle_text(N, "absorb"))
        self.play(FadeOut(VGroup(pane, w_dim, h_dim, w_lbl, h_lbl)), FadeOut(pane_fill), FadeOut(a_read),
                  run_time=0.5)
        _beam_pulses(self, pass_paths, P_YELLOW, repeats=1, run_time=2.0, extra=[
            LaggedStart(*[Flash(hits[k], color=P_ORANGE, flash_radius=0.12, line_length=0.08) for k in free], lag_ratio=0.2),
            patch.animate.set_stroke(color=P_ORANGE),
            surface_heat[0].animate.set_fill(opacity=0.9),
        ])
        self.play(surface_heat[1:].animate.set_fill(opacity=0.45), run_time=0.8)
        hold_for(self, N, "absorb")

        caption = swap_caption(self, caption, subtitle_text(N, "long"))
        emitters = [np.array([hits[0][0] + (lit_hi - hits[0][0]) * f, room["y_f"] + 0.05, 0.0]) for f in (0.2, 0.5, 0.8)]

        def glow(rt: float):
            return _ripples(emitters, r_max=0.85, cycles=max(1.0, rt / 1.4))

        ir_up, ir_back, up_paths, trap_paths = VGroup(), VGroup(), [], []
        for k, src in enumerate(emitters[:2]):
            g_in = np.array([gx + 0.1, room["win_lo"] + 0.3 + 0.9 * k, 0.0])
            bounce = _mirror((g_in - src) / np.linalg.norm(g_in - src), PI / 2)
            back_end = g_in + bounce * min(1.6, (room["y_c"] - 0.12 - g_in[1]) / max(0.05, bounce[1]))
            ir_up.add(_beam(src, g_in, color=P_RED, opacity=0.6))
            ir_back.add(_beam(g_in, back_end, color=P_RED, opacity=0.6))
            up_paths.append([src, g_in])
            trap_paths.append([src, g_in, back_end])
        lw_lbl = Text(tr("longwave", "langwellig"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(
            np.array([gx + 2.95, room["y_c"] - 0.32, 0.0]))
        sw_lbl = Text(tr("shortwave", "kurzwellig"), font_size=LABEL_FONT_SIZE, color=P_YELLOW).move_to(np.array([gx - 0.95, room["win_hi"] + 0.95, 0.0]))
        self.play(shaft.animate.set_fill(opacity=0.07), LaggedStart(*[Create(b) for b in ir_up], lag_ratio=0.15),
                  FadeIn(lw_lbl), FadeIn(sw_lbl), run_time=1.0)
        _beam_pulses(self, up_paths, P_RED, repeats=2, run_time=2.6, extra=[_ripples(emitters, r_max=0.85)])
        hold_for(self, N, "long", during=lambda rt: [glow(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "lens"))
        lens_c, lens_r = np.array([5.4, 0.7, 0.0]), 1.55
        lens_edge = semio_color("light-gray")
        lens_disc = Circle(radius=lens_r, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(lens_c)
        lens_rim = Circle(radius=lens_r, color=lens_edge, stroke_width=6).move_to(lens_c)
        grip = np.array([np.cos(-0.75), np.sin(-0.75), 0.0])
        lens_handle = Line(lens_c + grip * lens_r, lens_c + grip * (lens_r + 0.45), color=lens_edge, stroke_width=10)
        win_mid = (room["win_lo"] + room["win_hi"]) / 2
        marker = DashedVMobject(Circle(radius=0.3, color=lens_edge, stroke_width=3).move_to(np.array([gx + 0.1, win_mid, 0.0])),
                                num_dashes=16)
        under_y, rim_dir = room["y_f"] - room["slab"] - 0.3, np.array([np.cos(3.75), np.sin(3.75), 0.0])
        from_mark = np.array([gx + 0.1, win_mid, 0.0]) + 0.34 * np.array([-np.cos(0.9), -np.sin(0.9), 0.0])
        link = DashedVMobject(VMobject(color=lens_edge, stroke_width=2, stroke_opacity=0.6).set_points_as_corners(
            [from_mark, np.array([gx - 0.62, from_mark[1] - 0.45, 0.0]), np.array([gx - 0.62, under_y, 0.0]),
             np.array([3.9, under_y, 0.0]), lens_c + rim_dir * lens_r]), num_dashes=70)

        def lens_row(dy):
            return lens_c + UP * 0.86 * dy

        def lens_wave(dy, wavelength, color):
            return _wave([lens_row(dy) + LEFT * 1.1, lens_row(dy) + RIGHT * 1.1], wavelength, color)

        def lens_lambda(dy, wavelength, color):
            arrow = _dim_across(lens_row(dy) + LEFT * wavelength / 2, lens_row(dy) + RIGHT * wavelength / 2, color=color)
            tag = _m(r"\lambda", lens_row(dy) + RIGHT * (wavelength / 2 + 0.25), size=LABEL_FONT_SIZE, color=color)
            return VGroup(arrow, tag)

        def lens_text(dy, de, en, color):
            return Text(tr(en, de), font_size=LABEL_FONT_SIZE, color=color).move_to(lens_row(dy))

        short_wl, long_wl = 0.23, 1.15
        sw_name = lens_text(1.3, "kurzwellig", "shortwave", P_YELLOW)
        sw_wave = lens_wave(0.96, short_wl, P_YELLOW)
        sw_span = lens_lambda(0.62, short_wl, P_YELLOW)
        sw_energy = lens_text(0.28, "viel Energie", "much energy", P_YELLOW)
        lw_name = lens_text(-0.2, "langwellig", "longwave", P_RED)
        lw_wave = lens_wave(-0.87, long_wl, P_RED)
        lw_span = lens_lambda(-1.23, long_wl, P_RED)
        lw_energy = lens_text(-0.55, "wenig Energie", "little energy", P_RED)
        self.play(FadeOut(VGroup(g_lbl, glass_rows[2])), FadeOut(formula_panel_mobs), run_time=0.5)
        self.play(FadeIn(marker), Create(link), FadeIn(lens_disc), FadeIn(lens_rim), FadeIn(lens_handle), run_time=1.0)
        _until(self, 2.3)
        self.play(FadeIn(sw_name), Create(sw_wave), run_time=0.8)
        _until(self, 4.4)
        self.play(GrowFromCenter(sw_span), FadeIn(sw_energy), run_time=0.8)
        self.play(ShowPassingFlash(sw_wave.copy().set_stroke(width=6), time_width=0.4), run_time=1.0)
        hold_for(self, N, "lens")

        caption = swap_caption(self, caption, subtitle_text(N, "lens_long"))
        self.play(FadeIn(lw_name), Create(lw_wave), run_time=1.0)
        _until(self, 2.1)
        self.play(GrowFromCenter(lw_span), FadeIn(lw_energy), run_time=0.8)
        self.play(ShowPassingFlash(lw_wave.copy().set_stroke(width=6), time_width=0.4), run_time=1.0)
        hold_for(self, N, "lens_long")

        lens_all = VGroup(lens_disc, lens_rim, lens_handle, marker, link, sw_name, sw_wave, sw_span, sw_energy, lw_name,
                          lw_wave, lw_span, lw_energy)
        caption = swap_caption(self, caption, subtitle_text(N, "trap"))
        self.play(FadeOut(lens_all), run_time=0.4)
        lowe = Line(np.array([gx + 0.1, room["win_lo"], 0.0]), np.array([gx + 0.1, win_mid, 0.0]),
                    color=P_ORANGE, stroke_width=4)
        lowe_lbl = Text("Low-E", font_size=LABEL_FONT_SIZE, color=P_ORANGE).move_to(
            np.array([gx - 0.85, room["win_lo"] - 0.3, 0.0]))
        plain_lbl = Text(tr("Plain glass", "Vollglas"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(
            np.array([gx + 0.62, room["y_c"] + room["ceiling_t"] + 0.22, 0.0]))
        plain_leader = Line(plain_lbl.get_bottom() + DOWN * 0.04, np.array([gx, room["win_hi"] - 0.08, 0.0]),
                            color=P_CYAN, stroke_width=1.4, stroke_opacity=0.55)
        lowe_leader = Line(lowe_lbl.get_right() + RIGHT * 0.06, np.array([gx + 0.08, room["win_lo"] + 0.12, 0.0]),
                           color=P_ORANGE, stroke_width=1.4, stroke_opacity=0.55)
        _until(self, 2.5, lambda rt: [glow(rt)])
        self.play(FadeIn(plain_lbl), Create(plain_leader), glow(0.7), run_time=0.7)
        _until(self, 3.9, lambda rt: [glow(rt)])
        self.play(Create(lowe), FadeIn(lowe_lbl), Create(lowe_leader), Create(ir_back[0]), run_time=0.8)
        _beam_pulses(self, trap_paths[:1] + up_paths[1:], P_RED, repeats=1, run_time=2.3,
                     extra=[_ripples(emitters, r_max=0.85), Flash(up_paths[1][1], color=P_ORANGE, flash_radius=0.2, line_length=0.12)])
        hold_for(self, N, "trap", during=lambda rt: [glow(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "warm"))
        t_room = ValueTracker(20.0)
        t_read = _readout(lambda: rf"\theta_{{\mathrm{{i}}}} = {label_number(t_room.get_value())}\,\mathrm{{°C}}",
                          np.array([room["x_r"] - 0.15, room["y_c"] - 0.4, 0.0]), size=LABEL_FONT_SIZE,
                          color=P_RED, edge="right")
        self.play(FadeOut(ir_up), FadeOut(ir_back[0]), FadeOut(lw_lbl), FadeOut(sw_lbl), shaft.animate.set_fill(opacity=0.16),
                  FadeOut(VGroup(lowe, lowe_lbl, lowe_leader, plain_lbl, plain_leader)), run_time=0.8)
        _reveal(self, t_read)
        plumes = [smooth_path([np.array([x, room["y_f"] + 0.06, 0.0]), np.array([x + 0.15, room["center"][1], 0.0]),
                               np.array([x - 0.1, room["y_c"] - 0.1, 0.0])])
                  for x in np.linspace(hits[0][0] + 0.4, lit_hi - 0.2, 3)]
        animate_flows(self, [(plumes, P_ORANGE, P_RED)], run_time=2.4, waves=4, cycles=1.5, radius=0.06,
                      extra=[t_room.animate.set_value(35.0), room["air"].animate.set_fill(P_RED, opacity=0.14)])
        hold_for(self, N, "warm", during=lambda rt: [glow(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "winter"))
        radiator = _staffage("shared-radiator-winter", unit=room_metre(room["h"]),
                             anchor=np.array([room["x_l"], room["y_f"], 0.0]))
        rad_top = radiator.get_top()
        rad_plume = [smooth_path([rad_top + UP * 0.05 + RIGHT * dx, rad_top + UP * 0.6 + RIGHT * (dx + 0.15),
                                  rad_top + UP * 1.2 + RIGHT * (dx + 0.05)]) for dx in (-0.15, 0.15)]
        heat_need = ValueTracker(1000.0)
        need_read = _readout(lambda: tr(rf"\text{{Heating}}\;{label_number(heat_need.get_value())}\,\mathrm{{W}}", rf"\text{{Heizung}}\;{label_number(heat_need.get_value())}\,\mathrm{{W}}"),
                             np.array([4.9, -0.2, 0.0]), size=LABEL_FONT_SIZE, color=P_RED, edge="center")
        solar_w = _example.G_PERP * _example.WINDOW_A_M2 * i_sun
        sun_need = _m(rf"\text{{{tr('Sun', 'Sonne')}}}\;{label_number(solar_w)}\,\mathrm{{W}}", np.array([4.9, 0.3, 0.0]), size=LABEL_FONT_SIZE, color=P_ORANGE)
        rad_warm = [np.array([radiator.get_right()[0] + 0.03, y, 0.0]) for y in (radiator.get_center()[1] - 0.12, radiator.get_center()[1] + 0.12)]
        self.play(t_room.animate.set_value(20.0), room["air"].animate.set_fill(P_RED, opacity=0.05), FadeIn(radiator), FadeIn(need_read), run_time=0.9)
        self.play(FadeIn(sun_need, shift=RIGHT * 0.1), run_time=0.6)
        animate_flows(self, [(rad_plume, P_RED, P_ORANGE)], run_time=2.0, waves=3, cycles=1.5, radius=0.055,
                      extra=[heat_need.animate.set_value(1000.0 - solar_w)])
        hold_for(self, N, "winter", during=lambda rt: [_wall_ripples(rad_warm, r_max=0.5, facing=0.0, cycles=max(1.0, rt / 1.6))])

        caption = swap_caption(self, caption, subtitle_text(N, "summer"))
        out_blind = window_blind(room["windows"][0], metre)
        blind_group = out_blind["group"]
        blind_lbl = Text(tr("Venetian blind", "Raffstore"), font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(
            np.array([gx - 0.95, room["win_lo"] - 0.45, 0.0]))
        incoming, bounced, shade_paths = _shade_beams(out_blind, sun_dir, path_len=2.0)
        stopped = VGroup(incoming, bounced)
        norm2 = _m(tr(rf"\text{{{_references.cite('din-4108-2')}: sun protection, reduction factor}}\; F_{{\mathrm{{C}}}}", rf"\text{{{_references.cite('din-4108-2')}: Sonnenschutz, Abminderungsfaktor}}\; F_{{\mathrm{{C}}}}"), np.array([6.6, 2.75, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right")
        self.play(FadeOut(radiator), FadeOut(need_read), FadeOut(sun_need), t_room.animate.set_value(35.0),
                  room["air"].animate.set_fill(P_RED, opacity=0.14), run_time=1.6)
        _until(self, 1.9)
        self.play(FadeOut(beams_out), FadeOut(shaft), FadeOut(patch),
                  surface_heat.animate.set_fill(opacity=0), run_time=0.5)
        self.play(lower_blinds([out_blind]), FadeIn(blind_lbl), FadeIn(norm2),
                  t_room.animate.set_value(22.0), room["air"].animate.set_fill(P_RED, opacity=0.04), run_time=1.6)
        self.play(LaggedStart(*[Create(b) for b in incoming], lag_ratio=0.05), run_time=1.0)
        self.play(LaggedStart(*[Create(b) for b in bounced], lag_ratio=0.05), run_time=1.0)
        hold_for(self, N, "summer")

        caption = swap_caption(self, caption, subtitle_text(N, "inner"))
        gauge_y, gauge_span = -0.35, 40.0
        gauge_x = {"out": 4.75, "in": 6.05}
        out_gauge = _thermometer(np.array([gauge_x["out"], gauge_y, 0.0]), height=1.6, color=P_TEAL, level=22 / gauge_span)
        in_gauge = _thermometer(np.array([gauge_x["in"], gauge_y, 0.0]), height=1.6, color=P_RED, level=30 / gauge_span)
        gauges = VGroup(*[_m(src, np.array([gauge_x[side], y, 0.0]), size=LABEL_FONT_SIZE, color=tint) for side, src, y, tint in (
            ("out", rf"\text{{{tr('Blind', 'Raffstore')}}}", gauge_y - 0.5, P_TEAL), ("in", rf"\text{{{tr('Blind', 'Raffstore')}}}", gauge_y - 0.5, P_RED),
            ("out", r"22\,\mathrm{°C}", gauge_y + 1.75, P_TEAL), ("in", r"30\,\mathrm{°C}", gauge_y + 1.75, P_RED),
            ("out", rf"\text{{{tr('outside', 'außen')}}}", gauge_y - 0.8, P_TEAL), ("in", rf"\text{{{tr('inside', 'innen')}}}", gauge_y - 0.8, P_RED))])
        gauge_head = _m(rf"\text{{{tr('Room temperature', 'Raumtemperatur')}}}\; \theta_{{\mathrm{{i}}}}", np.array([(gauge_x["out"] + gauge_x["in"]) / 2, gauge_y + 2.25, 0.0]), size=LABEL_FONT_SIZE)
        in_blind = _blind(room, 1, room_metre(room["h"]))
        in_group = in_blind["group"]
        in_lbl = Text(tr("Interior blind", "Raffstore innen"), font_size=LABEL_FONT_SIZE, color=P_TEAL).move_to(
            np.array([gx + 1.25, room["win_lo"] - 0.4, 0.0]))
        in_beams, in_bounce, in_paths = _shade_beams(in_blind, sun_dir, path_len=2.6, opening=(gx - room["wall"] / 2, gx + room["wall"] / 2, room["win_lo"] + 0.04, room["win_hi"] - 0.04))
        slat_pts = [0.5 * (a + b) for a, b in in_blind["slats"][::3]]
        self.play(FadeOut(VGroup(blind_group, blind_lbl, norm2)), FadeOut(stopped), run_time=0.6)
        self.play(FadeIn(in_group, shift=DOWN * 0.2), FadeIn(in_lbl), run_time=0.9)
        self.play(LaggedStart(*[Create(b) for b in in_beams], lag_ratio=0.05), run_time=1.0)
        self.play(LaggedStart(*[Create(b) for b in in_bounce], lag_ratio=0.05), run_time=0.9)
        warm_slats = interpolate_color(ManimColor(P_ORANGE), ManimColor(P_RED), 0.65)
        self.play(in_group.animate.set_fill(warm_slats, opacity=0.95).set_stroke(P_RED),
                  LaggedStart(*[Flash(np.array(pth[1]), color=P_ORANGE, flash_radius=0.12, line_length=0.08)
                                for pth in in_paths], lag_ratio=0.08),
                  _ripples(slat_pts, r_max=0.6), t_room.animate.set_value(30.0),
                  room["air"].animate.set_fill(P_RED, opacity=0.1), run_time=1.6)
        hold_for(self, N, "inner", during=lambda rt: [_ripples(slat_pts, r_max=0.6, cycles=max(1.0, rt / 1.4))])

        caption = swap_caption(self, caption, subtitle_text(N, "compare"))
        _until(self, 1.4)
        self.play(FadeIn(out_gauge["group"]), FadeIn(out_gauge["column"]), FadeIn(gauges[0]), FadeIn(gauges[2]), FadeIn(gauges[4]), FadeIn(gauge_head), run_time=0.8)
        _until(self, 5.2)
        self.play(FadeIn(in_gauge["group"]), FadeIn(in_gauge["column"]), FadeIn(gauges[1]), FadeIn(gauges[3]), FadeIn(gauges[5]), run_time=0.8)
        better = Text(tr("better", "besser"), font_size=BODY_FONT_SIZE, color=P_TEAL).move_to(np.array([gauge_x["out"], gauge_y - 1.25, 0.0]))
        _until(self, 7.8)
        self.play(_glow(VGroup(gauges[0], gauges[2], gauges[4])), FadeIn(better, shift=UP * 0.1), run_time=1.0)
        hold_for(self, N, "compare")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat6 – Thermal mass: storing heat and releasing it later
class Beat6_ThermischeMasse(Scene):
    NARRATION = [
        ("store",
         r"Building elements can store such heat. How much depends on their mass, on the material and on the temperature difference $\Delta\theta$.",
         r"Bauteile können solche Wärme speichern. Wie viel, hängt von ihrer Masse, vom Material und von der Temperaturdifferenz $\Delta\theta$ ab."),
        ("mass",
         "Let us calculate with one square metre of concrete ceiling. With 10 cm active depth this is 0.1 m³ of concrete, which weighs 240 kg.",
         "Rechnen wir mit einem Quadratmeter Betondecke. Bei 10 cm wirksamer Schicht sind das 0,1 m³ Beton, und die wiegen 240 kg."),
        ("heat",
         r"If we warm this mass by $\Delta\theta = 2\,\mathrm{K}$, it stores 480 kJ. That is about 0.13 kWh.",
         r"Erwärmen wir diese Masse um $\Delta\theta = 2\,\mathrm{K}$, dann speichert sie 480 kJ. Das sind rund 0,13 kWh."),
        ("room",
         "A whole ceiling of 20 m² takes up about 2.7 kWh in this way. With that we could vacuum for almost four hours.",
         "Eine ganze Decke mit 20 m² nimmt so rund 2,7 kWh auf. Damit könnten wir fast vier Stunden lang staubsaugen."),
        ("day",
         "We see what this brings over the course of a day: a massive ceiling absorbs heat that would otherwise warm the room air.",
         "Was das bringt, sehen wir im Tagesverlauf: Eine massive Decke nimmt tagsüber Wärme auf, die sonst die Raumluft aufheizen würde."),
        ("lag",
         "Only hours later does it release the heat again. That is why the room follows phase-shifted and with a smaller swing.",
         "Erst Stunden später gibt sie die Wärme wieder ab. Darum folgt der Raum phasenverschoben und mit kleinerer Schwankung."),
        ("ceiling",
         "Of all elements the ceiling has the greatest effect, because it is free of cladding. Warm air rises to it, and cold air sinks.",
         "Unter allen Bauteilen wirkt die Decke am stärksten, denn sie ist frei von Verkleidung. Warme Luft steigt zu ihr auf, und kalte Luft fällt."),
        ("view",
         "It also exchanges radiation with every surface in the room.",
         "Außerdem tauscht sie mit jeder Fläche im Raum Strahlung aus."),
        ("summer",
         "In summer it takes the peaks of the day this way. At night we open the windows and discharge it again by ventilation.",
         "Im Sommer fängt sie damit die Spitzen des Tages ab. Nachts öffnen wir die Fenster und entladen sie durch Lüften wieder."),
        ("winter",
         "In winter it takes up the solar gains during the day. It stores the heat into the evening and then gives it to the room.",
         "Im Winter nimmt sie am Tag die Sonnengewinne auf. Sie speichert die Wärme bis in den Abend und gibt sie dann an den Raum ab."),
    ]
    TOPIC_ENDS = ("room", "lag", "view")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Thermal mass — store and release with a delay", "Thermische Masse — speichern und zeitversetzt abgeben"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "store"))
        self.play(FadeIn(caption), run_time=0.3)

        fl = np.array([-5.0, -0.75, 0.0])
        W, D, depth = 3.8, 0.42, np.array([1.1, 0.7, 0.0])
        front = Polygon(fl, fl + RIGHT * W, fl + RIGHT * W + UP * D, fl + UP * D, color=P_WHITE, stroke_width=2.5,
                        fill_color=P_WHITE, fill_opacity=0.18)
        top = Polygon(fl + UP * D, fl + RIGHT * W + UP * D, fl + RIGHT * W + UP * D + depth, fl + UP * D + depth,
                      color=P_WHITE, stroke_width=2.5, fill_color=P_WHITE, fill_opacity=0.28)
        side = Polygon(fl + RIGHT * W, fl + RIGHT * W + depth, fl + RIGHT * W + UP * D + depth, fl + RIGHT * W + UP * D,
                       color=P_WHITE, stroke_width=2.5, fill_color=P_WHITE, fill_opacity=0.1)
        slab = VGroup(front, top, side)
        concrete = Text(tr("Concrete", "Beton"), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(fl + RIGHT * W / 2 + UP * D / 2)
        d_w = _dim_across(fl + DOWN * 0.24, fl + RIGHT * W + DOWN * 0.24, color=P_WHITE)
        d_w_lbl = _m(r"100\,\mathrm{cm}", d_w.get_center() + DOWN * 0.36, size=LABEL_FONT_SIZE)
        d_d = dim_arrow(fl + RIGHT * W + RIGHT * 0.25, fl + RIGHT * W + RIGHT * 0.25 + depth, color=P_WHITE)
        d_d_lbl = _m(r"100\,\mathrm{cm}", size=LABEL_FONT_SIZE).next_to(d_d, RIGHT, buff=0.06)
        d_t = dim_arrow(fl + LEFT * 0.22, fl + LEFT * 0.22 + UP * D, color=P_ORANGE)
        d_t_lbl = _m(r"10\,\mathrm{cm}", size=LABEL_FONT_SIZE, color=P_ORANGE).next_to(d_t, LEFT, buff=0.08)
        col_x, rows = 0.7, [1.75, 1.15, 0.55, -0.05, -0.65]
        heat_rows = [1.45, 0.8, 0.15]
        dT = ValueTracker(0.0)
        v_line = _m(tr(r"V = 100\,\mathrm{cm} \cdot 100\,\mathrm{cm} \cdot 10\,\mathrm{cm} = 0.1\,\mathrm{m^{3}}", r"V = 100\,\mathrm{cm} \cdot 100\,\mathrm{cm} \cdot 10\,\mathrm{cm} = 0{,}1\,\mathrm{m^{3}}"),
                    np.array([col_x, rows[0], 0.0]), edge="left")
        m_line = _m(tr(r"m = \rho \cdot V = 2\,400\,\frac{\mathrm{kg}}{\mathrm{m^{3}}} \cdot 0.1\,\mathrm{m^{3}} = 240\,\mathrm{kg}", r"m = \rho \cdot V = 2\,400\,\frac{\mathrm{kg}}{\mathrm{m^{3}}} \cdot 0{,}1\,\mathrm{m^{3}} = 240\,\mathrm{kg}"),
                    np.array([col_x, rows[1] - 0.05, 0.0]), color=P_CYAN, edge="left")
        dt_read = _readout(lambda: rf"\Delta\theta = {label_number(dT.get_value(), 1)}\,\mathrm{{K}}\quad"
                                   rf"(20 \to {label_number(20 + dT.get_value(), 1)}\,\mathrm{{°C}})",
                           np.array([col_x, heat_rows[0], 0.0]), color=P_ORANGE)
        q_read = _readout(
            lambda: (rf"Q = 240\,\mathrm{{kg}} \cdot 1\,000\,\frac{{\mathrm{{J}}}}{{\mathrm{{kg\,K}}}} \cdot {label_number(dT.get_value(), 1)}\,"
                     rf"\mathrm{{K}}"),
            np.array([col_x, heat_rows[1], 0.0]), color=P_ORANGE)
        kwh_read = _readout(lambda: rf"=\;{label_number(240 * dT.get_value())}\,\mathrm{{kJ}} \approx "
                                    rf"{label_number(240 * dT.get_value() / 3600, 2)}\,\mathrm{{kWh}}",
                            np.array([col_x, heat_rows[2], 0.0]), color=P_YELLOW)
        heat_in = VGroup(*[Arrow(fl + depth * 0.5 + UP * (D + 1.0) + RIGHT * x, fl + depth * 0.5 + UP * (D + 0.08) + RIGHT * x,
                                 buff=0, color=P_ORANGE, stroke_width=3, max_tip_length_to_length_ratio=0.25)
                           for x in np.linspace(0.5, W - 0.5, 4)])
        factors = VGroup(*[VGroup(_m(symbol, np.array([col_x + 0.5, y, 0.0]), size=FORMULA_FONT_SIZE, color=tint),
                                  _m(rf"\text{{{word}}}", np.array([col_x + 1.2, y, 0.0]), color=tint, edge="left"))
                           for symbol, word, y, tint in (("m", tr("mass", "Masse"), rows[0], P_CYAN), ("c", tr("material", "Material"), rows[0] - 0.8, P_WHITE),
                                                         (r"\Delta\theta", tr("temperature difference", "Temperaturdifferenz"), rows[0] - 1.6, P_ORANGE))])

        def soaking(rt: float):
            return LaggedStart(*[ShowPassingFlash(_shaft(a, 6), time_width=0.4) for a in list(heat_in) * max(1, round(rt / 0.8))],
                               lag_ratio=0.12, run_time=rt)

        self.play(FadeIn(slab), FadeIn(concrete), run_time=1.0)
        self.play(LaggedStart(*[GrowArrow(a) for a in heat_in], lag_ratio=0.15), run_time=0.8)
        self.play(soaking(1.6), slab.animate.set_fill(P_ORANGE, opacity=0.35), run_time=1.6)
        for factor in factors:
            self.play(FadeIn(factor, shift=RIGHT * 0.1), run_time=0.7)
        hold_for(self, N, "store", used=BEAT_SUBTITLE_FADE + 0.3 + 5.5, during=lambda rt: [soaking(rt)])

        caption = swap_caption(self, caption, subtitle_text(N, "mass"))
        self.play(FadeOut(factors), FadeOut(heat_in), slab.animate.set_fill(P_WHITE, opacity=0.2), run_time=0.5)
        self.play(GrowFromCenter(d_w), FadeIn(d_w_lbl), GrowFromCenter(d_d), FadeIn(d_d_lbl), GrowFromCenter(d_t),
                  FadeIn(d_t_lbl), run_time=1.0)
        _until(self, 5.2)
        self.play(FadeIn(v_line, shift=RIGHT * 0.1), run_time=0.8)
        _until(self, 7.8)
        self.play(FadeIn(m_line, shift=RIGHT * 0.1), slab.animate.set_fill(P_CYAN, opacity=0.25), run_time=0.8)
        _until(self, 8.9)
        self.play(FadeOut(v_line), run_time=0.4)
        hold_for(self, N, "mass")

        caption = swap_caption(self, caption, subtitle_text(N, "heat"))
        row, box, items = _panel([
            (None, "Q", P_ORANGE), (None, "=", P_WHITE), ("m", "m", P_CYAN), (None, r"\cdot", P_WHITE),
            ("c", "c", P_WHITE), (None, r"\cdot", P_WHITE), ("dt", r"\Delta\theta", P_ORANGE),
            (None, r"\quad [Q]=\mathrm{J},\; [m]=\mathrm{kg},\; [c]=\frac{\mathrm{J}}{\mathrm{kg\,K}},\; [\Delta\theta]=\mathrm{K}", P_WHITE),
        ])
        self.play(FadeOut(VGroup(d_w, d_w_lbl, d_d, d_d_lbl, d_t, d_t_lbl)), FadeOut(m_line), run_time=0.6)
        self.play(FadeIn(row), Create(box), LaggedStart(*[GrowArrow(a) for a in heat_in], lag_ratio=0.15), run_time=0.8)
        _until(self, 2.3)
        _reveal(self, dt_read)
        self.play(dT.animate.set_value(2.0), slab.animate.set_fill(P_ORANGE, opacity=0.45),
                  LaggedStart(*[ShowPassingFlash(_shaft(a, 6), time_width=0.4) for a in list(heat_in) * 3],
                              lag_ratio=0.12), run_time=2.4)
        _until(self, 6.1)
        _reveal(self, q_read)
        _until(self, 8.3)
        _reveal(self, kwh_read)
        hold_for(self, N, "heat")

        caption = swap_caption(self, caption, subtitle_text(N, "room"))
        self.play(FadeOut(VGroup(heat_in, concrete)), FadeOut(dt_read), FadeOut(q_read), run_time=0.5)
        tile = 0.5
        grid_origin = np.array([-5.4, -0.25, 0.0])
        tiles = VGroup(*[
            Square(side_length=tile * 0.94, color=P_ORANGE, stroke_width=1.6, fill_color=P_ORANGE, fill_opacity=0.45)
            .move_to(grid_origin + RIGHT * tile * (c + 0.5) + UP * tile * (r + 0.5))
            for r in range(4) for c in range(5)
        ])
        g_w = _dim_across(grid_origin + UP * 4 * tile + UP * 0.22,
                        grid_origin + RIGHT * 5 * tile + UP * 4 * tile + UP * 0.22, color=P_WHITE)
        g_w_lbl = _m(r"5\,\mathrm{m}", g_w.get_center() + UP * 0.32, size=LABEL_FONT_SIZE)
        g_h = dim_arrow(grid_origin + LEFT * 0.2, grid_origin + UP * 4 * tile + LEFT * 0.2, color=P_WHITE)
        g_h_lbl = _m(r"4\,\mathrm{m}", size=LABEL_FONT_SIZE).next_to(g_h, LEFT, buff=0.08)
        n_tiles = ValueTracker(1)
        total_read = _readout(
            lambda: rf"{int(n_tiles.get_value())}\,\mathrm{{m^{{2}}}} \cdot {label_number(0.133, 3)}\,\mathrm{{kWh}} = "
                    rf"{label_number(0.1333 * int(n_tiles.get_value()), 1)}\,\mathrm{{kWh}}",
            np.array([col_x, rows[1], 0.0]), color=P_YELLOW)
        self.play(stage.transition("physics.fundamentals.tiles.slab-to-first", source=slab, target=tiles[0]), FadeOut(kwh_read), run_time=1.0)
        _reveal(self, total_read)
        self.play(stage.transition("physics.fundamentals.tiles.first-to-grid", source=[tiles[0]], target=list(tiles[1:])),
                  n_tiles.animate.set_value(20), GrowFromCenter(g_w), FadeIn(g_w_lbl, shift=UP * 0.08),
                  GrowFromCenter(g_h), FadeIn(g_h_lbl, shift=LEFT * 0.05),
                  run_time=2.8, rate_func=rate_functions.ease_in_out_sine)
        vac = _vacuum(rate=0.0)
        vac.move_to(np.array([col_x + vac.width / 2, rows[3], 0.0]))
        vclock = _clock(np.array([col_x + vac.width + 0.75, rows[3], 0.0]), r=0.36)
        hours = ValueTracker(0.0)
        vac_lbl = _readout(lambda: tr(rf"\approx {label_number(hours.get_value(), 1)}\,\mathrm{{h}}\;\text{{vacuuming}}", rf"\approx {label_number(hours.get_value(), 1)}\,\mathrm{{h}}\;\text{{Staubsaugen}}"),
                           np.array([col_x + vac.width + 1.35, rows[3] - 0.08, 0.0]), color=P_PRIMARY)
        self.play(FadeIn(vac), FadeIn(vclock["group"]), run_time=0.6)
        _reveal(self, vac_lbl)
        self.play(hours.animate.set_value(3.8), Rotate(vclock["hand"], angle=-TAU * 3.8, about_point=vclock["center"]),
                  run_time=1.8, rate_func=linear)
        hold_for(self, N, "room")
        self.play(FadeOut(VGroup(tiles, vac, vclock["group"], row, box, g_w, g_w_lbl, g_h, g_h_lbl)),
                  FadeOut(total_read), FadeOut(vac_lbl), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(N, "day"))
        CO = np.array([-6.3, -1.25, 0.0])
        CX, CY = 6.4 / 24.0, 0.145

        H0 = 9.0

        def cpt(h, temp):
            return CO + RIGHT * (h - H0) * CX + UP * (temp - 14) * CY

        def t_out(h):
            return 24 + 8 * np.sin(TAU * (h - 9) / 24)

        def t_light(h):
            return 25 + 5 * np.sin(TAU * (h - 10.5) / 24)

        def t_heavy(h):
            return 25 + 2 * np.sin(TAU * (h - 15) / 24)

        cax = _axes(CO, 7.15, 3.05, r"t\;\text{in}\;\;\mathrm{h}", r"\theta\;\text{in}\;\;\mathrm{°C}", beside=True)
        h_ticks = VGroup(*[_m(str(h % 24), cpt(h, 14) + DOWN * 0.32, size=LABEL_FONT_SIZE) for h in (9, 15, 21, 27, 33)])
        t_ticks = VGroup(*[_m(str(t), cpt(H0, t) + LEFT * 0.14 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right") for t in (16, 24, 32)])
        h_ticks.add(*t_ticks, *[Line(cpt(H0, t) + LEFT * 0.07, cpt(H0, t) + RIGHT * 0.07, color=P_WHITE, stroke_width=2) for t in (16, 24, 32)])
        clock_h = ValueTracker(H0)

        def curve(fn, color):
            def build():
                hs = np.linspace(H0, max(H0 + 0.05, clock_h.get_value()), 80)
                c = VMobject(color=color, stroke_width=3)
                c.set_points_smoothly([cpt(h, fn(h)) for h in hs])
                return c
            return always_redraw(build)

        c_out, c_light, c_heavy = curve(t_out, P_YELLOW), curve(t_light, P_ORANGE), curve(t_heavy, P_CYAN)
        legend = VGroup(*[
            VGroup(Line(LEFT * 0.2, RIGHT * 0.2, color=c, stroke_width=3), Text(t, font_size=LABEL_FONT_SIZE, color=c))
            .arrange(RIGHT, buff=0.12)
            for t, c in ((tr("outside", "außen"), P_YELLOW), (tr("Room, lightweight", "Raum, leicht"), P_ORANGE), (tr("Room, massive ceiling", "Raum, massive Decke"), P_CYAN))
        ]).arrange(RIGHT, buff=0.35)
        legend.move_to(np.array([CO[0] + legend.width / 2, 2.3, 0.0]))
        cursor = always_redraw(lambda: DashedLine(cpt(clock_h.get_value(), 14), cpt(clock_h.get_value(), 34.5),
                                                  color=P_WHITE, stroke_width=1.5, stroke_opacity=0.5))
        small = _room(np.array([4.3, CO[1] + 1.5, 0.0]), w=3.4, h=1.9, slab=0.36, window=(0.3, 0.85))
        small_metre = room_metre(small["h"])
        small["group"].add(_workstation(small["y_f"], small["x_r"] - 0.08 * small_metre, small_metre, span=78)["group"])

        def ceiling_heat():
            f = float(np.clip((t_heavy(clock_h.get_value()) - 23) / 4, 0, 1))
            return small["ceiling"].copy().set_fill(interpolate_color(ManimColor(P_WHITE), ManimColor(P_ORANGE), f),
                                                    opacity=0.2 + 0.55 * f)

        def ceiling_flux():
            h = clock_h.get_value()
            rate = np.cos(TAU * (h - 15) / 24)
            y_c = small["y_c"]
            arrows = VGroup()
            for x in np.linspace(small["x_l"] + 0.6, small["x_r"] - 0.6, 3):
                tail, tip = (np.array([x, y_c - 0.65, 0.0]), np.array([x, y_c - 0.08, 0.0]))
                if rate < 0:
                    tail, tip = tip, tail
                arrows.add(Arrow(tail, tip, buff=0, color=P_ORANGE, stroke_width=3,
                                 max_tip_length_to_length_ratio=0.3).set_opacity(0.15 + 0.75 * abs(rate)))
            return arrows

        ceil_live = always_redraw(ceiling_heat)
        flux_live = always_redraw(ceiling_flux)
        sky_c = np.array([small["center"][0], small["y_c"] + small["slab"] + 0.45, 0.0])
        sky_sun = _build_sun(sky_c).scale(0.22)
        sky_moon = _moon(sky_c)

        def sky():
            h = clock_h.get_value() % 24
            return (sky_sun if 6 <= h <= 19 else sky_moon).copy()

        sky_live = always_redraw(sky)
        hour_read = _readout(lambda: tr(rf"\text{{{int(clock_h.get_value()) % 24:02d}:00 h}}", rf"\text{{{int(clock_h.get_value()) % 24:02d}:00 Uhr}}"),
                             sky_c + RIGHT * 0.45 + DOWN * 0.08, size=LABEL_FONT_SIZE, color=P_WHITE, edge="left")
        self.play(FadeIn(cax["group"]), FadeIn(h_ticks), FadeIn(legend), FadeIn(small["group"]), run_time=0.9)
        self.add(c_out, c_light, c_heavy, cursor, ceil_live, flux_live, sky_live)
        _reveal(self, hour_read)
        self.play(clock_h.animate.set_value(21.0), run_time=6.0, rate_func=linear)
        hold_for(self, N, "day")

        caption = swap_caption(self, caption, subtitle_text(N, "lag"))
        p_out, p_heavy = cpt(15, 32), cpt(21, 27)
        v1 = DashedLine(p_out, cpt(15, 14), color=P_YELLOW, stroke_width=1.6, dash_length=0.08)
        v2 = DashedLine(p_heavy, cpt(21, 14), color=P_CYAN, stroke_width=1.6, dash_length=0.08)
        shift_arrow = _dim_across(cpt(15, 33.3), cpt(21, 33.3), color=P_PRIMARY)
        phi = ValueTracker(0.0)
        phi_read = _readout(lambda: tr(rf"\text{{phase shift}}\; \Delta t \approx {label_number(phi.get_value())}\,\mathrm{{h}}", rf"\text{{Phasenverschiebung}}\; \Delta t \approx {label_number(phi.get_value())}\,\mathrm{{h}}"), cpt(14.3, 35.1),
                            size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="left")
        amp_out = dim_arrow(cpt(14.5, 16), cpt(14.5, 32), color=P_YELLOW)
        amp_heavy = dim_arrow(cpt(20.5, 23), cpt(20.5, 27), color=P_CYAN)
        amp_lbl = VGroup(_m(r"16\,\mathrm{K}", cpt(14.2, 19.0), size=LABEL_FONT_SIZE, color=P_YELLOW, edge="right"),
                         _m(r"4\,\mathrm{K}", cpt(20.2, 20.5), size=LABEL_FONT_SIZE, color=P_CYAN, edge="right"))
        self.play(clock_h.animate.set_value(33.0), run_time=4.0, rate_func=linear)
        self.play(FadeOut(cursor), Create(v1), Create(v2), run_time=0.7)
        _reveal(self, phi_read)
        self.play(GrowFromCenter(shift_arrow), phi.animate.set_value(6.0), run_time=1.4)
        self.play(GrowFromCenter(amp_out), GrowFromCenter(amp_heavy), FadeIn(amp_lbl), run_time=1.0)
        hold_for(self, N, "lag")

        caption = swap_caption(self, caption, subtitle_text(N, "ceiling"))
        self.play(FadeOut(VGroup(cax["group"], h_ticks, legend, small["group"], v1, v2, shift_arrow, amp_out, amp_heavy,
                                 amp_lbl)),
                  *[FadeOut(m) for m in (c_out, c_light, c_heavy, ceil_live, flux_live, sky_live, hour_read, phi_read)],
                  run_time=0.6)
        big = _room(np.array([-1.3, 0.05, 0.0]), w=5.6, h=2.4, slab=0.34, wall=0.28, window=(0.3, 0.85))
        big_metre = room_metre(big["h"])
        big_station = _workstation(big["y_f"], big["x_r"] - 0.1 * big_metre, big_metre, span=78)
        big["group"].add(big_station["group"])
        rise_paths = [smooth_path([start, start + np.array([0.18, 0.6, 0.0]), start + np.array([0.05, 1.3, 0.0]),
                                   np.array([start[0] + 0.3, big["y_c"] - 0.08, 0.0]),
                                   np.array([start[0] + 1.1, big["y_c"] - 0.12, 0.0])])
                      for start in (np.array([big["center"][0] - 1.2, big["y_f"] + 0.1, 0.0]),
                                    np.array([big["center"][0] + 0.6, big["y_f"] + 0.1, 0.0]))]
        rise_guides = flow_guides(rise_paths, P_RED, opacity=0.2, visible=False)
        fall_paths = [smooth_path([np.array([big["glass_x"] + 0.28 + dx, big["y_c"] - 0.15, 0.0]),
                                   np.array([big["glass_x"] + 0.34 + dx, big["center"][1], 0.0]),
                                   np.array([big["glass_x"] + 0.4 + dx, big["y_f"] + 0.25, 0.0]),
                                   np.array([big["glass_x"] + 1.3 + dx, big["y_f"] + 0.14, 0.0])]) for dx in (0.0, 0.14)]
        fall_guides = flow_guides(fall_paths[:1], P_BLUE, opacity=0.2, visible=False)
        cold_tag = Text(tr("cold air sinks", "kalte Luft fällt"), font_size=LABEL_FONT_SIZE, color=P_BLUE)
        cold_tag.move_to(np.array([big["glass_x"] - 0.3 - cold_tag.width / 2, big["center"][1] - 0.1, 0.0]))
        cold_leader = Line(cold_tag.get_right() + RIGHT * 0.08, np.array([big["glass_x"] + 0.28, big["center"][1] - 0.1, 0.0]),
                           color=P_BLUE, stroke_width=1.4, stroke_opacity=0.55)
        ceil_fill = ValueTracker(0.2)
        ceiling_heat = big["ceiling"].copy().set_fill(P_ORANGE, opacity=0)
        floor_heat = big["floor"].copy().set_fill(P_ORANGE, opacity=0)
        big["group"].add(ceiling_heat, floor_heat)
        ceiling_heat.add_updater(lambda m: m.set_fill(P_ORANGE, opacity=ceil_fill.get_value()))
        tags, tag_leaders = side_labels([
            (big["ceiling"].get_right() + LEFT * 0.1, tr("free of cladding", "frei von Verkleidung"), P_ORANGE),
            (rise_paths[1].point_from_proportion(0.45), tr("warm air rises", "warme Luft steigt auf"), P_RED),
            (big["wall_r"].get_center(), tr("Radiation exchange with all surfaces", "Strahlung mit allen Flächen"), P_YELLOW),
        ], x=1.95, align="left", min_gap=0.55)
        norm = _m(tr(rf"\text{{{_references.cite('din-en-iso-13786')} · heat storage}}", rf"\text{{{_references.cite('din-en-iso-13786')} · Wärmespeicherung}}"),
                  np.array([6.6, -2.1, 0.0]), size=LABEL_FONT_SIZE, color=P_PRIMARY, edge="right")
        self.play(FadeIn(big["group"]), run_time=1.0)
        self.play(FadeIn(tags[0]), Create(tag_leaders[0]), Indicate(big["ceiling"], color=P_ORANGE, scale_factor=1.0),
                  run_time=1.0)
        _until(self, 3.4)
        self.play(FadeIn(tags[1]), Create(tag_leaders[1]), FadeIn(rise_guides), FadeIn(cold_tag), Create(cold_leader),
                  FadeIn(fall_guides), run_time=0.7)
        animate_flows(self, [(rise_paths, P_RED, P_ORANGE), (fall_paths, P_BLUE, P_CYAN)], run_time=2.4, waves=5,
                      cycles=2.0, radius=0.06, extra=[ceil_fill.animate.set_value(0.45)])
        hold_for(self, N, "ceiling", during=lambda rt: [flow_animation([(rise_paths, P_RED, P_ORANGE), (fall_paths, P_BLUE, P_CYAN)], waves=5, radius=0.06,
                                                                      cycles=max(1.0, rt / 1.2))])

        caption = swap_caption(self, caption, subtitle_text(N, "view"))
        ceil_y = big["y_c"] - 0.02
        targets = (np.array([big["glass_x"] + 0.1, big["center"][1] - 0.2, 0.0]),
                   np.array([big["x_l"] + 1.2, big["y_f"] + 0.02, 0.0]),
                   np.array([big["center"][0], big["y_f"] + 0.02, 0.0]),
                   np.array([big_station["x0"] + 0.2, big_station["top"] + 0.05, 0.0]),
                   np.array([big["x_r"] - 0.02, big["y_c"] - 0.4, 0.0]))
        exchange = VGroup(*[
            DoubleArrow(np.array([0.6 * t[0] + 0.4 * big["center"][0], ceil_y, 0.0]), t, buff=0.04, color=P_YELLOW,
                        stroke_width=1.8, tip_length=0.12, max_tip_length_to_length_ratio=0.08).set_opacity(0.55)
            for t in targets
        ])
        emit = [np.array([x, ceil_y, 0.0]) for x in np.linspace(big["x_l"] + 1.0, big_station["x0"] - 0.2, 3)]
        self.play(FadeIn(tags[2]), Create(tag_leaders[2]), tags[1].animate.set_opacity(0.0), tag_leaders[1].animate.set_stroke(opacity=0.0), FadeOut(rise_guides), FadeOut(fall_guides), FadeOut(cold_tag),
                  FadeOut(cold_leader),
                  LaggedStart(*[GrowFromCenter(r) for r in exchange], lag_ratio=0.12),
                  ceil_fill.animate.set_value(0.6), FadeIn(norm), run_time=1.8)
        self.play(_ripples(emit, r_max=0.9, color=P_ORANGE, down=True), run_time=1.4)
        hold_for(self, N, "view", during=lambda rt: [_ripples(emit, r_max=0.9, color=P_ORANGE, down=True, cycles=max(1.0, rt / 1.2))])
        self.play(FadeOut(VGroup(tags, tag_leaders, exchange)), FadeOut(norm), run_time=0.35)

        caption = swap_caption(self, caption, subtitle_text(N, "summer"))
        sky_pos = np.array([-5.6, 1.9, 0.0])
        sun = _build_sun(sky_pos).scale(0.35)
        moon = _moon(sky_pos)
        t_ceil = ValueTracker(24.0)
        t_tag = _readout(lambda: tr(rf"\theta_{{\mathrm{{ceiling}}}} = {label_number(t_ceil.get_value())}\,\mathrm{{°C}}", rf"\theta_{{\mathrm{{Decke}}}} = {label_number(t_ceil.get_value())}\,\mathrm{{°C}}"),
                         np.array([big["x_r"] + 0.45, big["y_c"] + big["slab"] / 2 - 0.08, 0.0]),
                         size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left")
        day_flux = VGroup(*[Arrow(np.array([x, big["center"][1] - 0.35, 0.0]), np.array([x, big["y_c"] - 0.06, 0.0]),
                                  buff=0, color=P_ORANGE, stroke_width=3, max_tip_length_to_length_ratio=0.2)
                            for x in np.linspace(big["x_l"] + 1.0, big_station["x0"] - 0.2, 4)])
        self.play(FadeIn(sun), LaggedStart(*[GrowArrow(a) for a in day_flux], lag_ratio=0.12), run_time=0.8)
        _reveal(self, t_tag)
        self.play(LaggedStart(*[ShowPassingFlash(_shaft(a, 6), time_width=0.4) for a in list(day_flux) * 3],
                              lag_ratio=0.1),
                  ceil_fill.animate.set_value(0.85), t_ceil.animate.set_value(27.0), run_time=1.8)
        gx, lo, hi = big["glass_x"], big["win_lo"], big["win_hi"]
        night_window = _emphasize(big["windows"][0], color=P_CYAN)
        open_sash = window_opening(night_window, fraction=0.7).set_z_index(5)
        purge = [smooth_path([np.array([gx - 1.4, lo + 0.05 + dy, 0.0]), np.array([gx + 0.3, lo + 0.12 + dy, 0.0]),
                              np.array([gx + 1.6, big["y_f"] + 0.3 + dy, 0.0]),
                              np.array([big_station["x0"] - 0.35 - dy, big["center"][1] - 0.1, 0.0]),
                              np.array([big["center"][0] + 0.3, big["y_c"] - 0.15 - dy, 0.0]),
                              np.array([gx + 0.25, hi - 0.1 - dy, 0.0]), np.array([gx - 1.2, hi + 0.25 - dy, 0.0])])
                 for dy in (0.0, 0.12)]
        self.play(stage.transition("physics.fundamentals.night.sun-to-moon", source=sun, target=moon), FadeOut(night_window["sash"]), FadeIn(open_sash), FadeOut(day_flux), run_time=0.9)
        purge_guide = flow_guides(purge[:1], P_CYAN, opacity=0.18, visible=False)
        self.play(FadeIn(purge_guide), run_time=0.3)
        animate_flows(self, [(purge, P_BLUE, P_ORANGE)], run_time=1.5, waves=6, cycles=2.0, radius=0.06,
                      extra=[ceil_fill.animate.set_value(0.2), t_ceil.animate.set_value(22.0)])
        hold_for(self, N, "summer", during=lambda rt: [flow_animation([(purge, P_BLUE, P_CYAN)], waves=6, radius=0.06, cycles=max(1.0, rt / 1.5))])

        caption = swap_caption(self, caption, subtitle_text(N, "winter"))
        winter_hits, winter_dir = _winter_hits(big, big_station["x0"])
        low_sun = np.mean([[big["glass_x"], y, 0.0] for y in winter_hits], axis=0) - winter_dir * 2.3
        sun2 = _build_sun(low_sun).scale(0.35)
        winter_rays = _sun_rays(low_sun, big["glass_x"], winter_hits, big["y_f"] + 0.03, gap=0.45)
        lands = winter_rays["lands"]
        patch = Line(lands[0], lands[-1], color=P_RED, stroke_width=6, stroke_opacity=0.4)
        floor_lbl = Text(tr("The floor warms up too", "Boden erwärmt sich auch"), font_size=LABEL_FONT_SIZE, color=P_RED).move_to(
            np.array([(lands[0][0] + lands[-1][0]) / 2, big["y_f"] - big["slab"] - 0.3, 0.0]))
        self.play(stage.transition("physics.fundamentals.night.moon-to-sun", source=moon, target=sun2), FadeOut(open_sash), FadeIn(night_window["sash"]), FadeOut(purge_guide),
                  run_time=0.8)
        self.play(_shine(winter_rays), run_time=1.2)
        self.play(FadeIn(patch, scale=0.6), run_time=0.3)
        self.play(_ripples([interpolate(lands[0], lands[-1], f) + UP * 0.03 for f in (0.25, 0.75)], r_max=1.2),
                  ceil_fill.animate.set_value(0.75), t_ceil.animate.set_value(24.0),
                  floor_heat.animate.set_fill(opacity=0.5), FadeIn(floor_lbl), run_time=2.0)
        evening = _moon(sky_pos)
        self.play(stage.transition("physics.fundamentals.night.sun-to-evening", source=sun2, target=evening), FadeOut(winter_rays["group"]), FadeOut(patch), FadeOut(floor_lbl), run_time=0.7)
        self.play(_ripples(emit, r_max=1.1, color=P_ORANGE, down=True), ceil_fill.animate.set_value(0.3), floor_heat.animate.set_fill(opacity=0.1),
                  t_ceil.animate.set_value(22.0), run_time=2.4)
        ceiling_heat.clear_updaters()
        hold_for(self, N, "winter")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat7 – Sensible and latent heat
BOIL_KJ, EVAPORATE_KJ = 419.0, 2257.0
U_SINGLE_GLASS, R_SURFACE_INSIDE = 5.8, 0.13


def _water_left(heat_kj: float) -> float:
    """🫗 Kilograms of the first kilogram of water still in the pot after ``heat_kj``: all of it up to boiling, none once the latent heat is spent."""
    return 1.0 - float(np.clip((heat_kj - BOIL_KJ) / EVAPORATE_KJ, 0.0, 1.0))


def _surface_inside(u_value: float, inside_c: float, outside_c: float) -> float:
    """🧊 Inside surface temperature of a component from its U-value: θ_si = θ_i − U · R_si · (θ_i − θ_e).

    https://en.wikipedia.org/wiki/Thermal_transmittance
    """
    return inside_c - u_value * R_SURFACE_INSIDE * (inside_c - outside_c)


def _single_glazing(x: float, sill: float, lintel: float, wall: float):
    """🪟 The shared casement across the full ``wall`` with one pane: no second glass, no spacers, no gas cavity; ``glass`` is the x of the pane."""
    window = _emphasize(_window(x, sill, lintel, depth=0.42, wall=wall, inward=1.0), color=P_CYAN)
    _frame, glazing, spacers, _rails, cavity = window["sash"]
    VGroup(glazing[1], spacers, cavity).set_opacity(0.0)
    glazing[0].set_stroke(width=5)
    window["joinery"][-1].set_stroke(opacity=0.0)
    window["glass"] = float(glazing[0].get_center()[0])
    return window


def _x_sat(t_c: float) -> float:
    """💧 Saturation humidity ratio in g/kg (Magnus formula, 1013 hPa)."""
    p_s = 611.2 * np.exp(17.62 * t_c / (243.12 + t_c))
    return 622.0 * p_s / (101325.0 - p_s)


def _p_sat(t_c: float) -> float:
    return 611.2 * np.exp(17.62 * t_c / (243.12 + t_c))


class Beat7_SensibelLatent(Scene):
    NARRATION = [
        ("sensible",
         "So far, heat has always changed the temperature. We call this sensible heat, and we can measure it with a thermometer.",
         "Bis hierher hat Wärme immer die Temperatur geändert. Das nennen wir sensible Wärme, und wir können sie mit dem Thermometer messen."),
        ("water",
         r"Heating one kilogram of water from 0 to 100 °C, that is by $\Delta\theta = 100\,\mathrm{K}$, takes about 419 kJ, for example.",
         r"Ein Kilogramm Wasser von 0 auf 100 °C zu erwärmen, also um $\Delta\theta = 100\,\mathrm{K}$, kostet zum Beispiel rund 419 kJ."),
        ("latent",
         "At 100 °C the temperature then stands still, although energy keeps going in. It now goes into evaporation.",
         "Bei 100 °C bleibt die Temperatur dann stehen, obwohl weiter Energie hineingeht. Sie steckt jetzt im Verdampfen."),
        ("ratio",
         "With about 2,257 kJ per kilogram, this latent heat is more than five times as large as the heating.",
         "Diese latente Wärme ist mit rund 2 257 kJ pro Kilogramm mehr als fünfmal so groß wie das Erwärmen."),
        ("air",
         "Air carries water vapour too. How much it can hold at most depends strongly on the temperature: the warmer, the more.",
         "Auch Luft trägt Wasserdampf. Wie viel sie höchstens aufnehmen kann, hängt stark von der Temperatur ab: je wärmer, desto mehr."),
        ("curve",
         "At 0 °C it is about 4 g per kilogram of air, at 20 °C already about 15 g and at 30 °C about 27 g.",
         "Bei 0 °C sind es rund 4 g pro Kilogramm Luft, bei 20 °C schon rund 15 g und bei 30 °C rund 27 g."),
        ("room",
         "Take room air at 20 °C and 50 % relative humidity. It contains about 7 g of water per kilogram.",
         "Nehmen wir Raumluft mit 20 °C und 50 % relativer Feuchte. Sie enthält rund 7 g Wasser pro Kilogramm."),
        ("dew",
         "If it cools down, its relative humidity rises. At about 9 °C it is 100 %, and that is exactly the dew point.",
         "Kühlt sie ab, steigt ihre relative Feuchte. Bei rund 9 °C sind es 100 %, und genau das ist der Taupunkt."),
        ("condense",
         "If it gets even colder, water condenses out of the air, for example on a cold window pane.",
         "Wird es noch kälter, kondensiert Wasser aus der Luft, zum Beispiel an einer kalten Fensterscheibe."),
        ("drops",
         "On the cold surface the vapour becomes liquid droplets, that is condensation. They run down and collect as condensate.",
         "An der kalten Oberfläche wird der Dampf zu flüssigen Tropfen, das ist die Kondensation. Sie laufen ab und sammeln sich als Kondensat."),
        ("person",
         "People give off both as well: at rest, about 70 W sensibly and 30 W latently, which is about 45 g of water per hour.",
         "Beides kommt auch vom Menschen: In Ruhe gibt er rund 70 W sensibel und 30 W latent ab, das sind etwa 45 g Wasser pro Stunde."),
        ("rel_winter",
         "In winter condensation threatens on cold surfaces: vapour turns to droplets because the inside surface is colder than the dew point.",
         "Im Winter droht darum an kalten Flächen Tauwasser. Der Dampf wird dort zu Tropfen, weil die Oberfläche innen kälter ist als der Taupunkt."),
        ("rel_summer",
         "In summer, cooling must also dehumidify: when warm air flows through the cold coil, the coil takes water out of it, which drains away.",
         "Im Sommer muss die Kühlung auch entfeuchten: Strömt warme Luft durch das kalte Register, nimmt es ihr Wasser ab, das unten abläuft."),
    ]
    TOPIC_ENDS = ("ratio", "dew", "drops")

    def construct(self):
        stage = _morph.stage(self, TRANSITIONS)
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Sensible and latent heat", "Sensible und latente Wärme"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "sensible"))
        self.play(FadeIn(caption), run_time=0.3)

        QO = np.array([-5.5, -0.95, 0.0])
        QX, QY = 7.0 / 2800.0, 2.9 / 125.0

        def qpt(q, t):
            return QO + RIGHT * q * QX + UP * t * QY

        def temp_of(q):
            return min(100.0, 100.0 * q / BOIL_KJ)

        qax = _axes(QO, 7.0, 3.15, r"Q\;\text{in}\;\;\mathrm{kJ}", r"\theta\;\text{in}\;\;\mathrm{°C}", beside=True)
        t_ticks = VGroup(*[_m(str(t), qpt(0, t) + LEFT * 0.2 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right")
                           for t in (50, 100)])
        Q = ValueTracker(0.0)

        def path_upto():
            q_end = max(1.0, Q.get_value())
            qs = [q for q in (0.0, 419.0) if q < q_end] + [q_end]
            c = VMobject(color=P_RED, stroke_width=3.5)
            c.set_points_as_corners([qpt(q, temp_of(q)) for q in qs])
            return c

        heat_path = always_redraw(path_upto)
        head = always_redraw(lambda: Dot(qpt(Q.get_value(), temp_of(Q.get_value())), radius=0.08, color=P_YELLOW))
        hob = _staffage_motion("physics-fundamentals-hob", unit=HOB_UNIT, anchor=np.array([4.7, QO[1], 0.0]))
        pan_y = QO[1] + HOB_PAN * HOB_UNIT
        pot_w, pot_h = POT_INNER * HOB_UNIT, POT_HEIGHT * HOB_UNIT
        pot_c = np.array([4.7, pan_y + pot_h / 2, 0.0])
        bl = pot_c + np.array([-pot_w / 2, -pot_h / 2, 0.0])
        pot = _staffage_motion("physics-fundamentals-pot", unit=HOB_UNIT, anchor=np.array([4.7, pan_y, 0.0]), rate=0.0)
        col_x = min(bl[0] - 0.35, hob.get_left()[0] - 0.3)
        q_read =_readout(lambda: rf"Q = {label_number(Q.get_value())}\,\mathrm{{kJ}}", np.array([col_x, pot_c[1] + 0.85, 0.0]),
                          color=P_ORANGE, edge="right")
        t_read = _readout(lambda: rf"\theta = {label_number(temp_of(Q.get_value()))}\,\mathrm{{°C}}",
                          np.array([col_x, pot_c[1] + 0.3, 0.0]), color=P_RED, edge="right")
        mass_read = _readout(lambda: rf"m = {label_number(_water_left(Q.get_value()), 2)}\,\mathrm{{kg}}", np.array([col_x, pot_c[1] - 0.25, 0.0]), color=P_BLUE, edge="right")
        pot_floor, full_level = bl[1] + 0.05, 0.62 * pot_h

        def pot_water():
            level = full_level * _water_left(Q.get_value())
            tint = interpolate_color(ManimColor(P_BLUE), ManimColor(P_RED), temp_of(Q.get_value()) / 100.0)
            air = Rectangle(width=pot_w - 0.02, height=pot_h - 0.06, stroke_width=0, fill_color=P_DEEP_DARK, fill_opacity=1.0).move_to(pot_c + UP * 0.03)
            water = Rectangle(width=pot_w - 0.02, height=max(0.002, level), stroke_width=0, fill_color=tint, fill_opacity=0.85).move_to(
                np.array([pot_c[0], pot_floor + level / 2, 0.0]))
            surface = Line(water.get_corner(UL), water.get_corner(UR), color=P_WHITE, stroke_width=2)
            boiling = 14.0 * (Q.get_value() - BOIL_KJ) / EVAPORATE_KJ
            bubbles = VGroup(*[Dot(np.array([bl[0] + 0.2 + 0.21 * k, pot_floor + level * ((boiling + 0.37 * k) % 1.0), 0.0]), radius=0.04, color=P_WHITE)
                               for k in range(4)]) if boiling > 0.0 and level > 0.1 else VGroup()
            return VGroup(air, water, surface, bubbles).set_z_index(3)

        water_live = always_redraw(pot_water)
        steam_paths = [smooth_path([np.array([pot_c[0] + dx, bl[1] + pot_h + 0.05, 0.0]),
                                    np.array([pot_c[0] + dx + 0.12, bl[1] + pot_h + 0.45, 0.0]),
                                    np.array([pot_c[0] + dx - 0.1, bl[1] + pot_h + 0.85, 0.0]),
                                    np.array([pot_c[0] + dx + 0.08, bl[1] + pot_h + 1.2, 0.0])])
                       for dx in (-0.45, -0.15, 0.15, 0.45)]
        probe = _thermometer(np.array([6.25, QO[1] + 0.2, 0.0]), height=2.2, level=0.0)
        probe["column"].add_updater(lambda _m: probe["level"].set_value(temp_of(Q.get_value()) / 110.0), index=0)
        self.play(FadeIn(qax["group"]), FadeIn(t_ticks), FadeIn(pot), FadeIn(hob), FadeIn(water_live), FadeIn(mass_read), FadeIn(probe["group"]), FadeIn(probe["column"]), run_time=1.0)
        self.add(heat_path, head)
        _reveal(self, q_read, t_read)
        pot.rate = POT_BOIL_RATE
        self.play(Q.animate.set_value(210.0), run_time=2.0, rate_func=linear)
        hold_for(self, N, "sensible", used=BEAT_SUBTITLE_FADE + 0.3 + 3.0)

        caption = swap_caption(self, caption, subtitle_text(N, "water"))
        row, box, _ = _panel([
            (None, "Q", P_ORANGE), (None, "=", P_WHITE), (None, "m", P_BLUE), (None, r"\cdot", P_WHITE),
            (None, "c", P_WHITE), (None, r"\cdot", P_WHITE), (None, r"\Delta\theta", P_RED), (None, "=", P_WHITE),
            (None, tr(r"1\,\mathrm{kg} \cdot 4.19\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}} \cdot 100\,\mathrm{K}", r"1\,\mathrm{kg} \cdot 4{,}19\,\frac{\mathrm{kJ}}{\mathrm{kg\,K}} \cdot 100\,\mathrm{K}"), P_WHITE),
            (None, r"\approx", P_WHITE), (None, r"419\,\mathrm{kJ}", P_ORANGE),
        ])
        self.play(Q.animate.set_value(320.0), run_time=4.3, rate_func=linear)
        self.play(Q.animate.set_value(338.0), FadeIn(row[:-2]), Create(box), run_time=0.7, rate_func=linear)
        self.play(Q.animate.set_value(406.0), run_time=2.7, rate_func=linear)
        self.play(Q.animate.set_value(419.0), FadeIn(row[-2:]), run_time=0.5, rate_func=linear)
        hold_for(self, N, "water")

        caption = swap_caption(self, caption, subtitle_text(N, "latent"))
        self.play(FadeOut(VGroup(row, box)), run_time=0.4)
        hold_for(self, N, "latent", during=lambda rt: [
            _paced_particles([(steam_paths, semio_color("light-gray"), None, None, False)], waves=3, cycles=max(2.0, rt), radius=0.05),
            Q.animate(rate_func=linear).set_value(BOIL_KJ + EVAPORATE_KJ)])
        hob.rate = 0.0

        caption = swap_caption(self, caption, subtitle_text(N, "ratio"))
        sens = _dim_across(qpt(0, 108), qpt(419, 108), color=P_ORANGE)
        lat = _dim_across(qpt(419, 108), qpt(2676, 108), color=P_BLUE)
        sens_lbl = _m(r"419\,\mathrm{kJ}", qpt(210, 113), size=LABEL_FONT_SIZE, color=P_ORANGE)
        lat_lbl = _m(r"2\,257\,\mathrm{kJ}", qpt(1550, 113), size=LABEL_FONT_SIZE, color=P_BLUE)
        ratio = ValueTracker(0.0)
        ratio_read = _readout(lambda: rf"\frac{{2\,257\,\mathrm{{kJ}}}}{{419\,\mathrm{{kJ}}}} \approx {label_number(ratio.get_value(), 1)}",
                              qpt(1550, 70), color=P_YELLOW, edge="center")
        lat_panel = _panel([
            (None, r"Q_{\mathrm{lat}}", P_BLUE), (None, "=", P_WHITE), (None, "m", P_BLUE), (None, r"\cdot", P_WHITE),
            (None, "r", P_WHITE), (None, "=", P_WHITE),
            (None, r"1\,\mathrm{kg} \cdot 2\,257\,\frac{\mathrm{kJ}}{\mathrm{kg}}", P_WHITE),
            (None, "=", P_WHITE), (None, r"2\,257\,\mathrm{kJ}", P_BLUE),
        ])
        self.play(GrowFromCenter(sens), FadeIn(sens_lbl), run_time=0.7)
        _until(self, 2.1)
        self.play(GrowFromCenter(lat), FadeIn(lat_lbl), run_time=0.7)
        self.play(FadeIn(lat_panel[0]), Create(lat_panel[1]), run_time=0.8)
        _until(self, 4.5)
        _reveal(self, ratio_read)
        self.play(ratio.animate.set_value(2257 / 419), run_time=1.0)
        hold_for(self, N, "ratio")

        caption = swap_caption(self, caption, subtitle_text(N, "air"))
        self.play(FadeOut(probe["column"]), FadeOut(VGroup(qax["group"], t_ticks, pot, hob, probe["group"], sens, lat, sens_lbl, lat_lbl,
                                 lat_panel[0], lat_panel[1])),
                  *[FadeOut(m) for m in (heat_path, head, q_read, t_read, ratio_read, mass_read, water_live)], run_time=0.6)
        AO = np.array([-5.4, -1.2, 0.0])
        AX, AY = 5.8 / 45.0, 0.1

        def apt(t, x):
            return AO + RIGHT * (t + 10) * AX + UP * x * AY

        aax = _axes(AO, 6.2, 3.25, r"\theta\;\text{in}\;\;\mathrm{°C}", r"x\;\text{in}\;\;\mathrm{g/kg}", beside=True)
        t_lbls = VGroup(*[_m(str(t).replace("-", "−"), apt(t, 0) + DOWN * 0.32, size=LABEL_FONT_SIZE)
                          for t in (-10, 0, 10, 20, 30)])
        x_lbls = VGroup(*[_m(str(x), apt(-10, x) + LEFT * 0.2 + DOWN * 0.07, size=LABEL_FONT_SIZE, edge="right")
                          for x in (10, 20, 30)])
        sat = VMobject(color=P_CYAN, stroke_width=3.5)
        sat.set_points_smoothly([apt(t, _x_sat(t)) for t in np.linspace(-10, 31.5, 60)])
        sat_lbl = Text(tr("Saturation (100 %)", "Sättigung (100 %)"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(apt(17, 24))
        box_c = np.array([3.6, AO[1] + 3.25 / 2, 0.0])
        air_box = Square(side_length=1.9, color=P_WHITE, stroke_width=2.5).move_to(box_c)
        air_tag = Text(tr("1 kg air", "1 kg Luft"), font_size=LABEL_FONT_SIZE, color=P_WHITE).next_to(air_box, UP, buff=0.12)
        rng = np.random.default_rng(11)
        vapour = VGroup(*[Dot(box_c + np.array([rng.uniform(-0.82, 0.82), rng.uniform(-0.82, 0.82), 0.0]), radius=0.055,
                              color=P_BLUE) for _ in range(27)])
        self.play(FadeIn(aax["group"]), FadeIn(t_lbls), FadeIn(x_lbls), FadeIn(air_box), FadeIn(air_tag), run_time=0.9)
        self.play(Create(sat), FadeIn(sat_lbl), run_time=1.8)
        warm = ValueTracker(-10.0)
        rider = always_redraw(lambda: Dot(apt(warm.get_value(), _x_sat(warm.get_value())), radius=0.09, color=P_YELLOW))

        def fill_box(group):
            for i, dot in enumerate(group):
                dot.set_opacity(float(np.clip(_x_sat(warm.get_value()) - i, 0.0, 1.0)))

        vapour.add_updater(fill_box)
        self.add(vapour)
        self.play(FadeIn(rider), run_time=0.4)
        self.play(warm.animate.set_value(30.0), run_time=3.4)
        hold_for(self, N, "air")
        vapour.clear_updaters()
        rider.clear_updaters()

        caption = swap_caption(self, caption, subtitle_text(N, "curve"))
        marks = VGroup()
        for t, txt in ((0, r"\approx 4\,\mathrm{g}"), (20, r"\approx 15\,\mathrm{g}"), (30, r"\approx 27\,\mathrm{g}")):
            p = apt(t, _x_sat(t))
            marks.add(VGroup(Dot(p, radius=0.07, color=P_CYAN),
                             _m(txt, p + LEFT * 0.15 + UP * 0.12, size=LABEL_FONT_SIZE, color=P_CYAN, edge="right")))
        self.play(FadeOut(rider), FadeOut(vapour[4:]), run_time=0.8)
        _until(self, 2.0)
        self.play(FadeIn(marks[0]), run_time=0.6)
        for k, (before, now, spoken) in enumerate(((4, 15, 6.0), (15, 27, 8.9)), start=1):
            _until(self, spoken)
            self.play(FadeIn(marks[k]), *[FadeIn(dot.set_opacity(1.0)) for dot in vapour[before:now]], run_time=0.8)
        hold_for(self, N, "curve")

        caption = swap_caption(self, caption, subtitle_text(N, "room"))
        x_room = _x_sat(20) * 0.5 * (101325 - _p_sat(20)) / (101325 - 0.5 * _p_sat(20))
        T = ValueTracker(20.0)
        p_v = 0.5 * _p_sat(20)

        def x_now():
            t = T.get_value()
            return min(x_room, _x_sat(t))

        state = always_redraw(lambda: Dot(apt(T.get_value(), x_now()), radius=0.1, color=P_YELLOW))
        phi_gauge = meter("φ", length=air_box.height, thickness=0.36, color=P_BLUE)
        phi_gauge["group"].shift(box_c + RIGHT * (air_box.width / 2 + 0.55) - phi_gauge["track"].get_center())
        phi_gauge["label"].set_y(air_tag.get_center()[1])
        phi_gauge["fill"].add_updater(lambda m: set_meter(phi_gauge, min(1.0, p_v / _p_sat(T.get_value()))))
        phi_read = _readout(lambda: rf"\varphi = {label_number(min(100.0, 100 * p_v / _p_sat(T.get_value())))}\,\%",
                            box_c + DOWN * 1.35, color=P_BLUE, edge="center")
        st_read = _readout(lambda: rf"{label_number(T.get_value(), 1)}\,\mathrm{{°C}},\; x = {label_number(x_now(), 1)}\,\frac{{\mathrm{{g}}}}{{\mathrm{{kg}}}}",
                           air_tag.get_top() + UP * 0.3, size=LABEL_FONT_SIZE, color=P_YELLOW, edge="center")
        v20 = DashedLine(apt(20, 0), apt(20, _x_sat(20)), color=P_WHITE, stroke_width=1.8, stroke_opacity=0.7,
                         dash_length=0.1)
        tag100 = _m(r"100\,\%", apt(20, _x_sat(20)) + RIGHT * 0.2 + DOWN * 0.28, size=LABEL_FONT_SIZE, color=P_CYAN,
                    edge="left")
        tag50 = _m(r"50\,\%", apt(20, x_room) + RIGHT * 0.25 + DOWN * 0.07, size=LABEL_FONT_SIZE, color=P_YELLOW,
                   edge="left")
        phi_gauge["fill"].update()
        self.play(FadeOut(marks), FadeOut(vapour[15:]), run_time=0.6)
        _until(self, 1.7)
        self.play(Create(v20), FadeIn(tag100), run_time=0.8)
        self.play(FadeIn(phi_gauge["group"]), FadeIn(tag50), FadeIn(state), FadeIn(phi_read), run_time=0.7)
        _until(self, 5.7)
        self.play(FadeOut(vapour[7:15]), FadeIn(st_read), run_time=0.7)
        hold_for(self, N, "room")

        caption = swap_caption(self, caption, subtitle_text(N, "dew"))
        cool_line = DashedLine(apt(20, x_room), apt(9.3, x_room), color=P_YELLOW, stroke_width=1.8, stroke_opacity=0.7,
                               dash_length=0.1)
        self.play(T.animate.set_value(9.3), Create(cool_line, rate_func=linear), run_time=3.7, rate_func=linear)
        dew_lbl = _m(tr(r"\text{Dew point}\;9\,\mathrm{°C}", r"\text{Taupunkt}\;9\,\mathrm{°C}"), size=LABEL_FONT_SIZE, color=P_YELLOW).next_to(apt(9.3, x_room), UP + LEFT, buff=0.3)
        _until(self, 6.2)
        dew_mark = VGroup(Circle(radius=0.15, color=P_YELLOW, stroke_width=2).move_to(apt(9.3, x_room)))
        dew_mark.add(Line(dew_lbl.get_corner(DR) + LEFT * 0.12 + DOWN * 0.05, dew_mark[0].point_at_angle(0.75 * PI), color=P_YELLOW, stroke_width=1.6))
        self.play(FadeIn(dew_lbl), FadeIn(dew_mark), Flash(apt(9.3, x_room), color=P_YELLOW, flash_radius=0.14, line_length=0.08),
                  run_time=0.8)
        hold_for(self, N, "dew")

        caption = swap_caption(self, caption, subtitle_text(N, "condense"))
        surf_x = box_c[0] - air_box.width / 2 - 0.1
        surf = Rectangle(width=0.14, height=air_box.height, color=P_CYAN, stroke_width=2.5, fill_color=P_CYAN,
                         fill_opacity=0.25).move_to(np.array([surf_x, box_c[1], 0.0]))
        surf_lbl = Text(tr("cold surface", "kalte Oberfläche"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(
            np.array([surf_x - 0.25 - 0.5 * Text(tr("cold surface", "kalte Oberfläche"), font_size=LABEL_FONT_SIZE).width, box_c[1], 0.0]))
        trough = Rectangle(width=1.1, height=0.35, color=P_CYAN, stroke_width=2.5).move_to(
            np.array([surf_x + 0.5, box_c[1] - 1.9, 0.0]))
        trough_lvl = ValueTracker(0.0)
        trough_fill = always_redraw(lambda: Rectangle(
            width=1.04, height=max(0.002, 0.29 * trough_lvl.get_value()), stroke_width=0,
            fill_color=P_CYAN, fill_opacity=0.55).move_to(
                trough.get_bottom() + UP * (0.03 + 0.29 * trough_lvl.get_value() / 2)))
        x_cond = round(x_room, 1) - round(_x_sat(0.0), 1)
        cond_read = _readout(lambda: tr(rf"\text{{condensate}}\;{label_number(x_cond * trough_lvl.get_value(), 1)}\,\mathrm{{g}}", rf"\text{{Kondensat}}\;{label_number(x_cond * trough_lvl.get_value(), 1)}\,\mathrm{{g}}"),
                             trough.get_right() + RIGHT * 0.2 + DOWN * 0.07, color=P_CYAN, edge="left")
        movers = [vapour[1], vapour[3], vapour[5]]
        rest = [vapour[0], vapour[2], vapour[4], vapour[6]]
        spots = [np.array([surf_x + 0.17, box_c[1] + dy, 0.0]) for dy in (0.55, 0.05, -0.4)]
        self.play(FadeOut(phi_read), FadeIn(surf), FadeIn(surf_lbl), run_time=0.6)
        self.play(T.animate.set_value(0.0), *[m.animate.move_to(sp).set_color(P_CYAN) for m, sp in zip(movers, spots)],
                  run_time=2.4, rate_func=linear)
        hold_for(self, N, "condense")

        caption = swap_caption(self, caption, subtitle_text(N, "drops"))
        def droplet(at):
            return VGroup(Circle(radius=0.075, stroke_width=1.2, color=P_WHITE, stroke_opacity=0.6, fill_color=P_CYAN,
                                 fill_opacity=0.85),
                          Dot(radius=0.02, color=P_WHITE).shift(UP * 0.03 + LEFT * 0.03)).move_to(at)

        drops = VGroup(*[droplet(sp) for sp in spots])
        drop_tag = Text(tr("Droplets", "Tropfen"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(
            np.array([surf_x - 0.75, box_c[1] + air_box.height / 2 + 0.3, 0.0]))
        _until(self, 1.4)
        self.play(stage.transition("physics.fundamentals.condensation.movers-to-drops", source=movers, target=drops), FadeIn(drop_tag), run_time=0.8)
        self.remove(*movers)
        self.play(LaggedStart(*[d.animate.scale(1.9) for d in drops], lag_ratio=0.3), run_time=1.4)
        self.play(FadeIn(trough), FadeIn(cond_read), run_time=0.5)
        self.add(trough_fill)
        _until(self, 4.5)
        bottom_y = box_c[1] - air_box.height / 2 + 0.12
        self.play(LaggedStart(*[d.animate(rate_func=rate_functions.ease_in_quad).move_to(
            np.array([surf_x + 0.17, bottom_y, 0.0])) for d in drops], lag_ratio=0.25), run_time=1.6)
        self.play(LaggedStart(*[d.animate(rate_func=rate_functions.ease_in_quad).move_to(
            np.array([surf_x + 0.3 + 0.18 * k, trough.get_top()[1] + 0.02, 0.0])) for k, d in enumerate(drops)],
                              lag_ratio=0.25), trough_lvl.animate.set_value(1.0), run_time=1.7)
        self.play(*[FadeOut(d) for d in drops], run_time=0.3)
        hold_for(self, N, "drops")

        caption = swap_caption(self, caption, subtitle_text(N, "person"))
        phi_gauge["fill"].clear_updaters()
        self.play(FadeOut(VGroup(aax["group"], t_lbls, x_lbls, sat, sat_lbl, air_box, air_tag, *rest, dew_lbl, dew_mark,
                                 surf, surf_lbl, drop_tag, trough, cond_read, v20, tag100, tag50, cool_line,
                                 phi_gauge["group"])), FadeOut(trough_fill), FadeOut(state), FadeOut(st_read),
                  run_time=0.6)
        f_sens, f_lat, f_water = ValueTracker(0.0), ValueTracker(0.0), ValueTracker(0.0)
        bb, bu = -1.0, 0.03
        person = _person("shared-person-winter", np.array([-4.2, bb, 0.0]), 1.72)
        head = person.get_top() + DOWN * person.height * 0.07
        plume = [smooth_path([head + UP * 0.3, head + UP * 0.62 + RIGHT * 0.1, head + UP * 0.95 + LEFT * 0.05,
                              head + UP * 1.25 + RIGHT * 0.08])]
        mouth = person.get_top() + np.array([person.height * 0.075, -person.height * 0.105, 0.0])
        exhale = [smooth_path([mouth, mouth + np.array([0.45, 0.08 + dy, 0.0]), mouth + np.array([0.95, 0.3 + dy, 0.0]),
                               mouth + np.array([1.4, 0.6 + dy, 0.0])]) for dy in (-0.12, 0.08)]
        sens_tag = Text(tr("sensible: radiation, convection", "sensibel: Strahlung, Konvektion"), font_size=LABEL_FONT_SIZE, color=P_RED)
        sens_tag.next_to(plume[0].get_end() + UP * 0.35, LEFT, buff=0.2).align_to(np.array([-6.2, 0.0, 0.0]), LEFT)
        lat_tag = Text(tr("latent: water vapour", "latent: Wasserdampf"), font_size=LABEL_FONT_SIZE, color=P_BLUE)
        lat_tag.move_to(exhale[1].get_end() + UP * 0.32)

        def person_bars():
            s, l_ = 70 * f_sens.get_value(), 30 * f_lat.get_value()
            return VGroup(
                Rectangle(width=0.9, height=max(0.002, s * bu), stroke_width=0, fill_color=P_RED,
                          fill_opacity=0.7).move_to(np.array([0.2, bb + s * bu / 2, 0.0])),
                Rectangle(width=0.9, height=max(0.002, l_ * bu), stroke_width=0, fill_color=P_BLUE,
                          fill_opacity=0.7).move_to(np.array([1.6, bb + l_ * bu / 2, 0.0])),
            )

        bars = always_redraw(person_bars)
        s_read = _readout(lambda: tr(rf"{label_number(70 * f_sens.get_value())}\,\mathrm{{W}}\;\text{{sensible}}", rf"{label_number(70 * f_sens.get_value())}\,\mathrm{{W}}\;\text{{sensibel}}"),
                          np.array([0.2, bb + 2.1 + 0.25, 0.0]), size=LABEL_FONT_SIZE, color=P_RED, edge="center")
        l_read = _readout(lambda: rf"{label_number(30 * f_lat.get_value())}\,\mathrm{{W}}\;\text{{latent}}",
                          np.array([1.6, bb + 0.9 + 0.25, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="center")
        g_read = _readout(lambda: tr(rf"\approx {label_number(45 * f_water.get_value())}\,\frac{{\mathrm{{g}}}}{{\mathrm{{h}}}}\;\text{{water}}", rf"\approx {label_number(45 * f_water.get_value())}\,\frac{{\mathrm{{g}}}}{{\mathrm{{h}}}}\;\text{{Wasser}}"),
                          np.array([3.2, bb + 0.45, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE, edge="left")
        base = VGroup(Line(np.array([-0.6, bb, 0.0]), np.array([2.4, bb, 0.0]), color=P_WHITE, stroke_width=2),
                      Line(np.array([-5.0, bb, 0.0]), np.array([-3.4, bb, 0.0]), color=P_WHITE, stroke_width=2, stroke_opacity=0.6))
        self.play(FadeIn(person), Create(base), FadeIn(sens_tag), FadeIn(lat_tag), run_time=0.9)
        self.add(bars)
        for read, share in ((None, None), (s_read, f_sens), (l_read, f_lat), (g_read, f_water)):
            if read is not None:
                self.add(read)
            _paced_flow(self, [(plume, P_RED, None, _gradient([(0.0, P_RED), (1.0, P_ORANGE)]), False, 4),
                               (exhale, P_BLUE, None, None, False, 3)], run_time=1.6, waves=4, cycles=1.0, radius=0.05,
                        extra=[_ripples([person.get_center() + UP * 0.3], r_max=0.7, color=P_RED)]
                              + ([] if share is None else [share.animate.set_value(1.0)]))
        hold_for(self, N, "person", during=lambda rt: [
            _paced_particles([(plume, P_RED, None, _gradient([(0.0, P_RED), (1.0, P_ORANGE)]), False, 4), (exhale, P_BLUE, None, None, False, 3)],
                             cycles=max(1.0, rt / 1.5), radius=0.05),
            _ripples([person.get_center() + UP * 0.3], r_max=0.7, color=P_RED, cycles=max(1.0, rt / 1.4))])

        caption = swap_caption(self, caption, subtitle_text(N, "rel_winter"))
        self.play(FadeOut(VGroup(person, sens_tag, lat_tag, base)),
                  *[FadeOut(m) for m in (bars, s_read, l_read, g_read)], run_time=0.4)
        head_y, foot_y = 2.3, -1.9
        wx, floor_y, metre = -3.8, KWH_FLOOR_Y, KWH_SECTION_METRE
        wt, w_lo = 0.3 * metre, floor_y + KWH_SILL_M * metre
        w_hi, face_x = w_lo + 1.25 * metre, wx + wt / 2
        pane = _single_glazing(wx, w_lo, w_hi, wt)
        window, pane_x = VGroup(pane["group"]), pane["glass"]
        slab_f, slab_c, clear_h = ROOM_FLOOR_M * metre, ROOM_CEILING_M * metre, ROOM_CLEAR_H_M * metre
        w_bot, w_top = floor_y - slab_f, floor_y + clear_h + slab_c
        slab_x0, slab_x1 = wx, -0.9
        floor_slab = section_material(Rectangle(width=slab_x1 - slab_x0, height=slab_f)).move_to(np.array([(slab_x0 + slab_x1) / 2, floor_y - slab_f / 2, 0.0]))
        ceiling_slab = section_material(Rectangle(width=slab_x1 - slab_x0, height=slab_c)).move_to(np.array([(slab_x0 + slab_x1) / 2, floor_y + clear_h + slab_c / 2, 0.0]))
        wall_parts = VGroup(
            section_material(Rectangle(width=wt, height=w_lo - w_bot)).move_to(np.array([wx, (w_bot + w_lo) / 2, 0.0])),
            section_material(Rectangle(width=wt, height=w_top - w_hi)).move_to(np.array([wx, (w_hi + w_top) / 2, 0.0])),
            floor_slab, ceiling_slab,
        )
        wall_detail = VGroup(*[construction_layers((wx - wt / 2, wx + wt / 2, lo, hi), WALL_LAYERS, "right")
                               for lo, hi in ((w_bot, w_lo), (w_hi, w_top))],
                             construction_layers((wx + wt / 2, slab_x1, floor_y - slab_f, floor_y), FLOOR_LAYERS, "top"),
                             construction_layers((wx + wt / 2, slab_x1, floor_y + clear_h, w_top), ROOF_LAYERS, "bottom"))
        radiator = _staffage("shared-radiator-winter", unit=metre, anchor=np.array([face_x, floor_y, 0.0]))
        occupant = _person("shared-person-winter", np.array([-1.5, floor_y, 0.0]), STANDING_PERSON_M * metre, motion=False)
        w_head = Text(tr("Winter: condensation on cold surfaces", "Winter: Tauwasser an kalten Flächen"), font_size=LABEL_FONT_SIZE, color=P_CYAN).move_to(
            np.array([-3.1, head_y, 0.0]))
        part_tags = VGroup(*[Text(tr(en, de), font_size=LABEL_FONT_SIZE, color=P_WHITE).move_to(np.array([wx - 0.55, y, 0.0]), aligned_edge=RIGHT)
                             for en, de, y in (("Single glazing", "Einfachglas", w_hi - 0.22), ("Timber sash", "Holzflügel", w_lo + 0.09))])
        part_leaders = VGroup(*[Line(tag.get_right() + RIGHT * 0.08, np.array([pane_x - 0.02, tag.get_center()[1], 0.0]), color=P_WHITE,
                                     stroke_width=1.4, stroke_opacity=0.6) for tag in part_tags])
        t_e = _m(r"\theta_{\mathrm{e}} = \text{−5}\,\mathrm{°C}", np.array([wx - 0.3, (w_lo + w_hi) / 2, 0.0]),
                 size=LABEL_FONT_SIZE, color=P_BLUE, edge="right")
        t_i = _m(r"\theta_{\mathrm{i}} = 20\,\mathrm{°C},\; \varphi = 50\,\%", np.array([wx + 0.6, floor_y + clear_h - 0.3, 0.0]),
                 size=LABEL_FONT_SIZE, color=P_RED, edge="left")
        si_glass = label_number(_surface_inside(U_SINGLE_GLASS, 20.0, -5.0))
        w_foot = _m(tr(rf"\theta_{{\mathrm{{si}}}} \approx {si_glass}\,\mathrm{{°C}} < \theta_{{\mathrm{{dew}}}} \approx 9\,\mathrm{{°C}}", rf"\theta_{{\mathrm{{si}}}} \approx {si_glass}\,\mathrm{{°C}} < \theta_{{\mathrm{{Tau}}}} \approx 9\,\mathrm{{°C}}"),
                    np.array([-3.6, foot_y, 0.0]), size=LABEL_FONT_SIZE, color=P_CYAN)
        rng_w = np.random.default_rng(21)
        stick_ys = np.sort(rng_w.uniform(w_lo + 0.2, w_hi - 0.1, 7))
        vapour_in = [smooth_path([np.array([rng_w.uniform(-2.6, -2.0), rng_w.uniform(-0.8, 0.8), 0.0]),
                                  np.array([rng_w.uniform(-3.6, -3.0), y + rng_w.uniform(-0.2, 0.2), 0.0]),
                                  np.array([pane_x + 0.05, y, 0.0])]) for y in stick_ys]
        drops = VGroup(*[Ellipse(width=0.07, height=0.1, stroke_width=0, fill_color=P_CYAN, fill_opacity=0.9)
                         .move_to(np.array([pane_x + 0.05, y, 0.0])).set_z_index(6) for y in stick_ys])

        dx0, dx1, d_lo, d_hi, cx = 0.9, 6.3, -0.8, 1.0, 3.6
        duct = VGroup(Rectangle(width=dx1 - dx0, height=d_hi - d_lo, stroke_width=0, fill_color=P_WHITE, fill_opacity=0.07).move_to(np.array([(dx0 + dx1) / 2, (d_lo + d_hi) / 2, 0.0])),
                      Line(np.array([dx0, d_hi, 0.0]), np.array([dx1, d_hi, 0.0]), color=P_WHITE, stroke_width=3),
                      Line(np.array([dx0, d_lo, 0.0]), np.array([dx1, d_lo, 0.0]), color=P_WHITE, stroke_width=3))
        coil = _staffage("physics-fundamentals-cooling-coil", unit=KWH_COIL_METRE, anchor=np.array([cx, 0.0, 0.0]))
        coil.shift(np.array([cx - coil.get_center()[0], d_lo + 0.25 - coil.get_bottom()[1], 0.0]))
        c_lo = coil.get_bottom()[1]
        tray = VMobject(color=P_WHITE, stroke_width=2.5).set_points_as_corners(
            [np.array([cx - 0.45, d_lo + 0.25, 0.0]), np.array([cx - 0.45, d_lo + 0.05, 0.0]),
             np.array([cx + 0.45, d_lo + 0.05, 0.0]), np.array([cx + 0.45, d_lo + 0.25, 0.0])])
        drain = Line(np.array([cx + 0.3, d_lo + 0.05, 0.0]), np.array([cx + 0.3, d_lo - 0.4, 0.0]), color=P_WHITE,
                     stroke_width=2.5)
        coil_tag = Text(tr("Cooling coil", "Kühlregister"), font_size=LABEL_FONT_SIZE, color=P_BLUE)
        coil_tag.move_to(np.array([cx - 0.6 - coil_tag.width / 2, d_lo - 0.32, 0.0]))
        cond_tag = Text(tr("Condensate", "Kondensat"), font_size=LABEL_FONT_SIZE, color=P_CYAN)
        cond_tag.move_to(np.array([cx + 0.5 + cond_tag.width / 2, d_lo - 0.55, 0.0]))
        s_head = Text(tr("Summer: cooling dehumidifies", "Sommer: Kühlung entfeuchtet"), font_size=LABEL_FONT_SIZE, color=P_BLUE).move_to(
            np.array([(dx0 + dx1) / 2, head_y, 0.0]))
        a_in = VGroup(
            _m(r"26\,\mathrm{°C},\; \varphi = 56\,\%", np.array([dx0 + 0.1, d_hi + 0.7, 0.0]),
               size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left"),
            _m(tr(r"x = 11.7\,\frac{\mathrm{g}}{\mathrm{kg}}", r"x = 11{,}7\,\frac{\mathrm{g}}{\mathrm{kg}}"), np.array([dx0 + 0.1, d_hi + 0.3, 0.0]),
               size=LABEL_FONT_SIZE, color=P_ORANGE, edge="left"))
        a_out = VGroup(
            _m(r"14\,\mathrm{°C},\; \varphi = 95\,\%", np.array([dx1 - 0.1, d_hi + 0.7, 0.0]),
               size=LABEL_FONT_SIZE, color=P_BLUE, edge="right"),
            _m(tr(r"x = 9.5\,\frac{\mathrm{g}}{\mathrm{kg}}", r"x = 9{,}5\,\frac{\mathrm{g}}{\mathrm{kg}}"), np.array([dx1 - 0.1, d_hi + 0.3, 0.0]),
               size=LABEL_FONT_SIZE, color=P_BLUE, edge="right"))
        s_foot = _m(tr(r"\theta_{\mathrm{coil}} \approx 8\,\mathrm{°C} < \theta_{\mathrm{dew}} \approx 16\,\mathrm{°C}", r"\theta_{\mathrm{Reg}} \approx 8\,\mathrm{°C} < \theta_{\mathrm{Tau}} \approx 16\,\mathrm{°C}"),
                    np.array([(dx0 + dx1) / 2, foot_y, 0.0]), size=LABEL_FONT_SIZE, color=P_BLUE)
        air = [Line(np.array([dx0 - 0.3, y, 0.0]), np.array([dx1 + 0.3, y, 0.0])) for y in (0.0, 0.35, 0.7)]
        moist = [Line(np.array([dx0 - 0.3, y, 0.0]), np.array([coil.get_left()[0] - 0.04, y, 0.0])) for y in (-0.12, 0.18, 0.52, 0.82)]
        drips = [Line(np.array([cx + dx, c_lo - 0.02, 0.0]), np.array([cx + dx, d_lo + 0.1, 0.0])) for dx in (-0.2, 0.05, 0.25)]
        drain_drop = [Line(np.array([cx + 0.3, d_lo - 0.4, 0.0]), np.array([cx + 0.3, d_lo - 0.75, 0.0]))]
        cool = _gradient([(0.0, P_ORANGE), (0.47, P_ORANGE), (0.53, P_BLUE), (1.0, P_BLUE)])

        self.play(FadeIn(w_head), FadeIn(wall_parts), FadeIn(window), FadeIn(wall_detail), FadeIn(radiator), FadeIn(occupant), FadeIn(part_tags), Create(part_leaders), run_time=1.1)
        self.play(FadeIn(t_e), FadeIn(t_i), run_time=0.5)
        _paced_flow(self, [(vapour_in, P_BLUE, None, None, False)], run_time=2.9, waves=1, cycles=1.0, radius=0.05,
                    extra=[LaggedStart(*[FadeIn(d, scale=0.3) for d in drops], lag_ratio=0.4)])
        self.play(LaggedStart(*[d.animate(rate_func=rate_functions.ease_in_quad).move_to(
            np.array([pane_x + 0.05, w_lo + 0.14 + 0.06 * k, 0.0])) for k, d in enumerate(drops)], lag_ratio=0.3),
                  run_time=1.5)
        self.play(FadeIn(w_foot), run_time=0.5)
        hold_for(self, N, "rel_winter", during=lambda rt: [_paced_particles([(vapour_in, P_BLUE, None, None, False)], waves=1, cycles=max(1.0, rt / 4.5), radius=0.05)])

        caption = swap_caption(self, caption, subtitle_text(N, "rel_summer"))
        self.play(FadeIn(s_head), run_time=0.4)
        self.play(Create(duct), run_time=0.6)
        self.play(FadeIn(coil), FadeIn(coil_tag), run_time=0.5)
        self.play(Create(tray), Create(drain), run_time=0.4)
        self.play(FadeIn(a_in), run_time=0.5)
        _paced_flow(self, [(air, P_ORANGE, None, cool, False), (moist, P_BLUE, None, None, False)],
                    run_time=2.7, waves=4, cycles=1.0, radius=0.045)
        self.play(FadeIn(a_out), FadeIn(cond_tag), FadeIn(s_foot), run_time=0.8)
        hold_for(self, N, "rel_summer", during=lambda rt: [_paced_particles(
            [(air, P_ORANGE, None, cool, False), (moist, P_BLUE, None, None, False), (drips, P_CYAN, None, None, False), (drain_drop, P_CYAN, None, None, False)],
            waves=4, cycles=max(1.0, rt / 3.0), radius=0.045)])

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(0.5)
#endregion


#region Beat8 – Summary: seven building blocks of the video
def _summary_recalls(at):
    """🔁 Large picture of every chapter around ``at`` with the motion that keeps it alive: ``key -> (group, moving(run_time))``."""
    def pulses(rt: float):
        return max(1.0, rt / 1.5)

    def waves(points, *, r_max: float = 0.7, color=P_ORANGE, down: bool = False):
        return lambda rt: [_ripples(points, r_max=r_max, color=color, down=down, cycles=pulses(rt))]

    def small_room():
        room = _room(at, w=3.9, h=2.05, window=(0.34, 0.9))
        metre = room_metre(room["h"])
        station = _workstation(room["y_f"], room["x_r"] - 0.1 * metre, metre, span=78)
        room["group"].add(station["group"])
        return room, station

    kettle = _fitted_staffage("physics-fundamentals-kettle", width=2.2, height=2.2, window=(-0.12, 0.0, 0.13, 0.25)).move_to(at)
    meter_face = _fitted_staffage("shared-electricity-meter-run", width=2.4, height=2.4, rate=1.0, loop=True).move_to(at)
    lamp_room, lamp_station = small_room()
    lamp = _lamp(np.array([lamp_room["center"][0], lamp_room["y_c"], 0.0]), height=0.6)
    bulb = lamp["bulb"].get_center()
    light = VGroup(*[Line(bulb, np.array([x, lamp_room["y_f"] + 0.02, 0.0]), color=P_YELLOW, stroke_width=2.2, stroke_opacity=0.6)
                     for x in np.linspace(lamp_room["x_l"] + 0.6, lamp_station["x0"] - 0.1, 3)])
    pump = _fitted_staffage("physics-fundamentals-compressor", width=1.5, height=1.5, rate=1.0, loop=True).move_to(at)
    lifts = [Arrow(at + LEFT * 2.0 + DOWN * 0.5, at + LEFT * 0.85 + DOWN * 0.5, buff=0, color=P_GREEN, stroke_width=8, max_tip_length_to_length_ratio=0.25),
             Arrow(at + UP * 1.75, at + UP * 0.85, buff=0, color=P_CYAN, stroke_width=5, max_tip_length_to_length_ratio=0.3),
             Arrow(at + RIGHT * 0.85 + UP * 0.5, at + RIGHT * 2.0 + UP * 0.5, buff=0, color=P_RED, stroke_width=11, max_tip_length_to_length_ratio=0.25)]
    sun_room, sun_station = small_room()
    heights, direction = _winter_hits(sun_room, sun_station["x0"])
    middle = np.array([sun_room["glass_x"], float(np.mean(heights)), 0.0])
    rays = _sun_rays(middle - direction * 0.75, sun_room["glass_x"], heights, sun_room["y_f"] + 0.03, gap=0.0)
    warm_floor = Line(rays["lands"][-1], rays["lands"][0], color=P_ORANGE, stroke_width=6)
    lit = [interpolate(rays["lands"][-1], rays["lands"][0], share) for share in (0.25, 0.75)]
    mass_room, mass_station = small_room()
    warm_ceiling = mass_room["ceiling"].copy().set_fill(P_ORANGE, opacity=0.7)
    under = [np.array([x, mass_room["y_c"] - 0.02, 0.0]) for x in np.linspace(mass_room["x_l"] + 0.7, mass_station["x0"], 3)]
    pot = _fitted_staffage("physics-fundamentals-pot", width=2.4, height=1.6).move_to(at + DOWN * 0.6)
    rim = pot.get_top() + UP * 0.05
    steam = [smooth_path([rim + RIGHT * dx, rim + np.array([dx + 0.14, 0.55, 0.0]), rim + np.array([dx - 0.05, 1.1, 0.0])]) for dx in (-0.45, 0.0, 0.45)]
    house = _build_cross_section_house(center=at + DOWN * 0.25, scale=0.95)
    house["group"].clear_updaters()
    metre = room_metre(house["storey_height"])
    storeys = (float(house["y_f"]), float(house["level_1"].get_top()[1]))
    radiators = VGroup(*[_side_radiator(np.array([house["x_l"], y, 0.0]), metre) for y in storeys])
    warm = [np.array([r.get_right()[0] + 0.03, r.get_center()[1], 0.0]) for r in radiators]
    return {
        "power": (kettle, waves([kettle.get_top() + DOWN * 0.1], r_max=0.9)),
        "energy": (meter_face, lambda rt: [Wait(rt)]),
        "keep": (VGroup(lamp_room["group"], lamp["group"], light), waves([bulb], color=P_RED, down=True)),
        "pump": (VGroup(pump, *lifts), lambda rt: [ShowPassingFlash(_shaft(arrow, 6, P_WHITE), time_width=0.5) for arrow in lifts]),
        "sun": (VGroup(sun_room["group"], rays["group"], warm_floor), waves(lit, color=P_RED)),
        "mass": (VGroup(mass_room["group"], warm_ceiling), waves(under, r_max=0.6, down=True)),
        "latent": (pot, lambda rt: [_paced_particles([(steam, P_WHITE, None, None, False, 4)], cycles=pulses(rt), radius=0.05)]),
        "next": (VGroup(house["group"], _furnish_house(house, span=78), radiators), lambda rt: [_wall_ripples(warm, r_max=0.5, facing=0.0, cycles=pulses(rt))]),
    }


class Beat8_Zusammenfassung(Scene):
    NARRATION = [
        ("power",
         "Now we have all the fundamentals together. Power says how fast energy flows, that is, how much energy per time.",
         "Damit haben wir alle Grundlagen zusammen. Leistung sagt, wie schnell die Energie fließt, also wie viel Energie pro Zeit."),
        ("energy",
         "Work is the transferred energy: one kilowatt over one hour gives one kilowatt-hour.",
         "Arbeit ist die übertragene Energie: Ein Kilowatt über eine Stunde ergibt eine Kilowattstunde."),
        ("keep",
         "This energy is never lost. It comes out again as heat or is stored.",
         "Diese Energie geht nie verloren. Sie kommt als Wärme wieder heraus oder wird gespeichert."),
        ("pump",
         "A heat pump transfers energy to a higher temperature level. The COP states the useful heat per kilowatt-hour of final energy.",
         "Eine Wärmepumpe überträgt Energie auf ein höheres Temperaturniveau. Der COP nennt dafür die Nutzwärme je Kilowattstunde Endenergie."),
        ("sun",
         "Radiation comes through the glass short-wave and stays trapped long-wave. How large the gain is depends on the g-value.",
         "Strahlung kommt kurzwellig durchs Glas und bleibt langwellig gefangen. Wie groß der Gewinn ist, bestimmt der g-Wert."),
        ("mass",
         "Thermal mass stores this heat and releases it again later.",
         "Thermische Masse speichert diese Wärme und gibt sie zeitversetzt wieder ab."),
        ("latent",
         "And heat sits not only in the temperature but also in the water vapour: evaporating takes over five times as much as warming.",
         "Und Wärme steckt nicht nur in der Temperatur, sondern auch im Wasserdampf: Verdampfen braucht über fünfmal so viel wie Erwärmen."),
        ("next",
         "With these building blocks we now calculate heating and cooling.",
         "Mit diesen Bausteinen rechnen wir nun Heizung und Kühltechnik."),
        ("refs",
         "For further reading, two textbooks and the standards explain these topics. Edition and designation are shown here.",
         "Zum Nachlesen erklären zwei Lehrbücher und die Normen diese Themen. Auflage und Kennung stehen hier."),
    ]
    TOPIC_ENDS = ("latent",)

    def construct(self):
        apply_scene_style(self)
        N = self.NARRATION
        subtitle = section_heading(tr("Summary — what we learned", "Zusammenfassung — was wir gelernt haben"))
        self.play(FadeIn(subtitle), run_time=BEAT_SUBTITLE_FADE)
        caption = caption_bar(subtitle_text(N, "power"))
        self.play(FadeIn(caption), run_time=0.3)

        specs = [
            ("power", tr("Power", "Leistung"), P_CYAN, r"P = E \,/\, t \quad [P] = \mathrm{W}"),
            ("energy", tr("Work / energy", "Arbeit / Energie"), P_YELLOW, r"1\,\mathrm{kW} \cdot 1\,\mathrm{h} = 1\,\mathrm{kWh} = 3\,600\,\mathrm{kJ}"),
            ("keep", tr("Energy conservation", "Energieerhaltung"), P_RED, tr(r"E_{\mathrm{in}} = E_{\mathrm{out}} + \Delta E_{\mathrm{stored}} \quad [E] = \mathrm{J}", r"E_{\mathrm{ein}} = E_{\mathrm{aus}} + \Delta E_{\mathrm{Speicher}} \quad [E] = \mathrm{J}")),
            ("pump", tr("Heat pump", "Wärmepumpe"), P_ORANGE, r"\mathrm{COP} = Q_{\mathrm{N}} \,/\, Q_{\mathrm{E}} \quad [\mathrm{COP}] = 1"),
            ("sun", tr("Radiation", "Strahlung"), P_YELLOW, r"\dot{Q}_{\mathrm{S}} = g_{\perp} \cdot A \cdot I_{\mathrm{s}} \quad [\dot{Q}_{\mathrm{S}}] = \mathrm{W}"),
            ("mass", tr("Thermal mass", "Thermische Masse"), P_ORANGE, r"Q = m \cdot c \cdot \Delta\theta \quad [Q] = \mathrm{J}"),
            ("latent", tr("Sensible and latent", "Sensibel und latent"), P_BLUE, r"Q_{\mathrm{lat}} = m \cdot r \quad [Q_{\mathrm{lat}}] = \mathrm{kJ}"),
        ]
        top, pitch, x_bullet, x_topic, x_formula = 1.75, 0.64, -6.3, -5.8, -3.1
        mini_slab = VGroup(*[Polygon(*[np.array([x, y, 0.0]) for x, y in corners], color=P_ORANGE, stroke_width=1.6, fill_color=P_ORANGE, fill_opacity=shade)
                             for corners, shade in ((((0, 0), (0.46, 0), (0.46, 0.12), (0, 0.12)), 0.45),
                                                    (((0, 0.12), (0.46, 0.12), (0.62, 0.26), (0.16, 0.26)), 0.65),
                                                    (((0.46, 0), (0.62, 0.14), (0.62, 0.26), (0.46, 0.12)), 0.25))])
        icons = {
            "power": _fitted_staffage("physics-fundamentals-kettle", width=0.6, height=0.46, window=(-0.12, 0.0, 0.13, 0.25)),
            "energy": _fitted_staffage("shared-electricity-meter-run", width=0.6, height=0.46),
            "keep": _fitted_staffage("shared-lamp-winter", width=0.6, height=0.5),
            "pump": _fitted_staffage("physics-fundamentals-compressor", width=0.6, height=0.48),
            "sun": _build_sun(ORIGIN).scale(0.3),
            "mass": mini_slab,
            "latent": _fitted_staffage("physics-fundamentals-pot", width=0.6, height=0.4),
        }
        rows = {}
        for k, (key, topic, color, formula) in enumerate(specs):
            y = top - k * pitch
            bullet = icons[key].move_to(np.array([x_bullet, y, 0.0]))
            label = Text(topic, font_size=LABEL_FONT_SIZE, color=color)
            label.move_to(np.array([x_topic + label.width / 2, y, 0.0]))
            math = _m(formula, np.array([x_formula, y - 0.08, 0.0]), size=BODY_FONT_SIZE, color=P_WHITE, edge="left")
            rows[key] = VGroup(bullet, label, math)

        recalls = _summary_recalls(np.array([4.55, -0.1, 0.0]))
        shown = None
        for k, (key, *_rest) in enumerate(specs):
            if k:
                caption = swap_caption(self, caption, subtitle_text(N, key))
            recall, moving = recalls[key]
            if shown is not None:
                self.play(FadeOut(shown), run_time=0.3)
            self.play(FadeIn(recall), run_time=0.7)
            if not k:
                self.play(*moving(0.8), run_time=0.8)
            self.play(FadeIn(rows[key], shift=RIGHT * 0.2), *moving(0.8), run_time=0.8)
            self.play(Indicate(rows[key][2], color=specs[k][2], scale_factor=1.0), *moving(0.7), run_time=0.7)
            hold_for(self, N, key, used=0.0 if k else BEAT_SUBTITLE_FADE + 0.3 + 3.0, during=moving)
            shown = recall

        caption = swap_caption(self, caption, subtitle_text(N, "next"))
        house, moving = recalls["next"]
        frame = SurroundingRectangle(VGroup(*rows.values()), color=P_PRIMARY, buff=0.3, stroke_width=2.5,
                                     corner_radius=0)
        self.play(FadeOut(shown), run_time=0.3)
        self.play(Create(frame), FadeIn(house), run_time=1.0)
        hold_for(self, N, "next", during=moving)

        caption = swap_caption(self, caption, subtitle_text(N, "refs"))
        def _loc(book, key):
            return _references.entry(book)["locators"][key][_manim_module.language()]

        willems, bohne = (_references.card(book, _manim_module.language()) for book in ("willems-2024", "bohne-2026"))
        books = [
            (willems["who"], willems["title"], willems["subtitle"], willems["imprint"], willems["link"],
             tr(f"{_loc('willems-2024', 'waermeschutz')}: radiation, thermal mass · {_loc('willems-2024', 'feuchteschutz')}: moisture", f"{_loc('willems-2024', 'waermeschutz')}: Strahlung, Thermische Masse · {_loc('willems-2024', 'feuchteschutz')}: Feuchte"), P_YELLOW),
            (bohne["who"], bohne["title"], bohne["subtitle"], bohne["imprint"], bohne["link"],
             _loc("bohne-2026", "versorgung"), P_CYAN),
            (tr("Standards", "Normen und Richtlinien"), _references.cite("vdi-4650-1", "din-en-14825", "din-en-410"),
             _references.cite("din-4108-2", "din-en-iso-13786"), tr("Seasonal performance · g-value · Sun protection · Heat storage", "Jahresarbeitszahl · g-Wert · Sonnenschutz · Wärmespeicherung"),
             "", "", P_GREEN),
        ]
        cards = []
        for who, book, addition, edition, link, topics, color in books:
            lines = [Text(who, font_size=LABEL_FONT_SIZE + 2, color=color), Text(book, font_size=LABEL_FONT_SIZE + 4, color=P_WHITE)]
            lines += [Text(line, font_size=LABEL_FONT_SIZE, color=P_WHITE) for line in (addition, edition, topics) if line]
            if link:
                lines.append(Text(link, font_size=LABEL_FONT_SIZE, color=P_PRIMARY))
            cards.append(VGroup(*lines).arrange(DOWN, buff=0.08))
        VGroup(*cards).arrange(DOWN, buff=0.22).move_to(np.array([0.0, 0.3, 0.0]))
        self.play(FadeOut(VGroup(*rows.values(), frame, house)), run_time=0.5)
        self.play(LaggedStart(*[FadeIn(card, shift=UP * 0.15) for card in cards], lag_ratio=0.5), run_time=1.4)
        hold_for(self, N, "refs")

        self.play(FadeOut(caption), run_time=0.3)
        self.wait(SOURCES_READ_S)
        self.play(FadeOut(VGroup(*cards, subtitle)), run_time=1.0)
#endregion


#region Curriculum order
# 📚 The one beat order every compose, audio and build script imports.
BEATS = [
    Beat1_Leistung,
    Beat2_EnergieImAlltag,
    Beat3_Energieerhaltung,
    Beat4_Waermepumpe,
    Beat5_Strahlung,
    Beat6_ThermischeMasse,
    Beat7_SensibelLatent,
    Beat8_Zusammenfassung,
]
#endregion
