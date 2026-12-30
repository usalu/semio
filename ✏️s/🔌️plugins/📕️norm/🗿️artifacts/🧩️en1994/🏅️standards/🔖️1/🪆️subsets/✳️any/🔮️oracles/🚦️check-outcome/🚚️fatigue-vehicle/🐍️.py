"""🚚️ Independent crossing of fatigue load model 3 (EN 1991-2 4.6.4: four axles of 120 kN at 0, 1.2, 7.2 and 8.4 m) over a girder: influence lines of a finite element beam with all supports of the neighbouring spans, read at 21 sections of the designed span; and the damage equivalence factors of the registry row."""

import importlib.util
import math
import pathlib

import numpy as np

_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", pathlib.Path(__file__).resolve().parents[2] / "🔖️registry-rows" / "🐍️.py")
ROWS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(ROWS)
ROW = {name: numbers if len(numbers) > 1 else numbers[0] for name, numbers in ROWS.table("2.fatigue.damage-equivalence").items()}

AXLE, OFFSETS = 120e3, (0.0, 1.2, 7.2, 8.4)
ELEMENTS, SECTIONS, POSITIONS = 60, 20, 2241
SIDE = 1e-9


def _influence(spans, tip):
    """📐 Node positions, element lengths and the displacements under a unit force at every node."""
    lengths = [l / ELEMENTS for l in spans for _ in range(ELEMENTS)]
    xs = np.concatenate([[0.0], np.cumsum(lengths)])
    n = len(xs)
    stiffness, force, moved = np.zeros((2 * n, 2 * n)), np.zeros((2 * n, n)), np.zeros((2 * n, n))
    for e, l in enumerate(lengths):
        at = np.arange(2 * e, 2 * e + 4)
        stiffness[np.ix_(at, at)] += np.array([[12, 6 * l, -12, 6 * l], [6 * l, 4 * l * l, -6 * l, 2 * l * l], [-12, -6 * l, 12, -6 * l], [6 * l, 2 * l * l, -6 * l, 4 * l * l]]) / l ** 3
    held = {2 * ELEMENTS * i for i in range(len(spans) + (0 if tip else 1))}
    free = [i for i in range(2 * n) if i not in held]
    force[2 * np.arange(n), np.arange(n)] = -1.0
    moved[free] = np.linalg.solve(stiffness[np.ix_(free, free)], force[free])
    return xs, lengths, moved


def crossing(support, span, adjacent):
    """🚚 (x, min M, max M, min V, max V) of 21 sections of the designed span, sagging positive, the unloaded beam included."""
    beside = adjacent if adjacent > 1e-9 else span
    spans, own = {"simplySupported": ([span], 0), "interiorSpan": ([beside, span, beside], 1), "cantilever": ([beside, span], 1)}.get(support, ([span, beside], 0))
    xs, lengths, moved = _influence(spans, support == "cantilever")
    first, last = own * ELEMENTS, (own + 1) * ELEMENTS
    fronts = np.concatenate([np.linspace(0, xs[-1] + OFFSETS[-1], POSITIONS)] + [xs + o for o in OFFSETS])
    out = []
    for k in range(SECTIONS + 1):
        s = first + k * ELEMENTS // SECTIONS
        right = s < last
        e = s if right else s - 1
        l, (w1, t1, w2, t2) = lengths[e], (moved[2 * e + j] for j in range(4))
        moment = (-6 * w1 - 4 * l * t1 + 6 * w2 - 2 * l * t2) / l ** 2 if right else (6 * w1 + 2 * l * t1 - 6 * w2 + 4 * l * t2) / l ** 2
        shear = (12 * w1 + 6 * l * t1 - 12 * w2 + 6 * l * t2) / l ** 3
        before, beyond = (shear[s], shear[s] + 1.0) if right else (shear[s] - 1.0, shear[s])
        x_v = np.concatenate([xs[: s + 1], [xs[s] + SIDE], xs[s + 1 :]])
        y_v = np.concatenate([shear[:s], [before, beyond], shear[s + 1 :]])
        m = AXLE * sum(np.interp(fronts - o, xs, moment, 0, 0) for o in OFFSETS)
        v = np.concatenate([AXLE * sum(np.interp(fronts + side - o, x_v, y_v, 0, 0) for o in OFFSETS) for side in (-2 * SIDE, 4 * SIDE)])
        out.append((xs[s] - xs[first], min(m.min(), 0.0), max(m.max(), 0.0), min(v.min(), 0.0), max(v.max(), 0.0)))
    return out


def traffic(crossings, lanes):
    return max(crossings, 1.0) / (ROW["crossings"] * 1e6) * lanes


def steel_factor(near_support, span, crossings, lanes):
    """🔁 lambda_1 of the span times the root of the lorries over the reference, at most lambda_max."""
    shortest, longest = ROW["span"]
    l = min(max(span, shortest), longest)
    if near_support:
        first, most = np.interp(l, (shortest, ROW["support-turn"], longest), ROW["support"]), np.interp(l, (ROW["support-turn"], longest), ROW["support-limit"])
    else:
        first, most = np.interp(l, (shortest, longest), ROW["midspan"]), np.interp(l, (shortest, ROW["midspan-limit-span"]), ROW["midspan-limit"])
    return min(first * traffic(crossings, lanes) ** (1 / ROW["steel-slope"]), most)


def stud_factor(crossings, lanes):
    return ROW["stud"] * traffic(crossings, lanes) ** (1 / ROW["stud-slope"])


def near_support(support, span, x):
    left, right = support in ("interiorSpan", "cantilever"), support not in ("simplySupported", "cantilever")
    return left and x <= ROW["zone"] * span + SIDE or right and x >= (1 - ROW["zone"]) * span - SIDE


def self_check():
    """🧪 The simple span of 20 m in closed form: 12.8 m of influence at midspan and 3.16 at the support."""
    rows = crossing("simplySupported", 20.0, 0.0)
    assert math.isclose(rows[10][2], 12.8 * AXLE, rel_tol=1e-6) and math.isclose(rows[0][4], 3.16 * AXLE, rel_tol=1e-6), rows[10]
