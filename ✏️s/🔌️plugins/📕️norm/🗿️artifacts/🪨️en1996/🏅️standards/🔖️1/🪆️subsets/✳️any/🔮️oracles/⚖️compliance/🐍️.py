#!/usr/bin/env python3
"""🪨️ Independent EN 1996 oracle: scipy/shapely/numpy models and independently keyed tables.

Reads one JSON document on stdin and prints one JSON document:
  {"mode": "catalogue", "cases": [{"id", "entry", "annex", "num", "text", "vec"}]}
  {"mode": "snapshot", "snapshot": {...}, "report": {...}}
With `--vectors` it runs its own combination on the shared EN 1990 combination vectors of the norm registry instead.
No other file is read except the sibling tables file and the shared action factors, and no file is written.
"""
from __future__ import annotations

import argparse
import importlib.util
import pathlib
import itertools
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy import integrate, interpolate, optimize
from shapely.geometry import LineString, Polygon

T = json.loads((Path(__file__).parent / "📚️tables.json").read_text())
_FACTORS_PATH = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py").is_file())
_SPEC = importlib.util.spec_from_file_location("action_factors", _FACTORS_PATH)
FACTORS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(FACTORS)
E_S = 200e9
EPS_MU = 0.0035
BLOCK = 0.8
CREEP_FINAL = {"clay": 1.5, "aerated": 1.5, "calcium_silicate": 2.0, "concrete": 2.0}
MAT = {"clay": "clay", "calcium_silicate": "calcium_silicate", "aerated": "aerated", "concrete": "concrete"}


def _limit_rule():
    for parent in pathlib.Path(__file__).resolve().parents:
        path = parent / "🔮️oracles" / "🏃️harness" / "📏️tolerance" / "🐍️.py"
        if path.is_file():
            spec = importlib.util.spec_from_file_location("norm_limit_rule", path)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module
    raise FileNotFoundError("oracle tolerance module")


LIMIT = _limit_rule()


def delta(h_m, w_m):
    f = interpolate.RegularGridInterpolator(
        (T["shapeFactor"]["heightsMm"], T["shapeFactor"]["leastDimensionsMm"]), np.array(T["shapeFactor"]["delta"]), bounds_error=False, fill_value=None
    )
    h = min(max(h_m * 1000, 50), 250)
    w = min(max(w_m * 1000, 50), 250)
    return float(f([[h, w]])[0])


def fk_row(annex, mortar, material, group):
    row = T["fk"][annex][mortar]
    return row[material][group - 1], row["alpha"], row["beta"]


def long_term(annex, short=False):
    """⏳️ ζ of DIN EN 1996-1-1/NA 6.1.2.1 (NA.8): 1 only in the accidental and seismic combinations."""
    return 0.85 if annex == "de" and not short else 1.0


BUCKLING_K = {"de": 700, "en": 1000}

# DIN EN 1996-1-1/NA:2019-12, tables NA.4 to NA.11: rows (from f_st, below f_st, from f_m, K, alpha, beta, largest f_st) per kind of unit
NA_STRENGTH = {
    "perforated A, B, E": [(5, 10, 2.5, 0.68, 0.605, 0.189, 75), (5, 10, 10, 0.70, 0.605, 0.189, 75), (10, 1e9, 2.5, 0.69, 0.585, 0.162, 25), (10, 1e9, 5, 0.79, 0.585, 0.162, 25), (10, 1e9, 10, 0.79, 0.585, 0.162, 75)],
    "perforated W": [(5, 10, 2.5, 0.54, 0.605, 0.189, 15), (5, 10, 10, 0.56, 0.605, 0.189, 15), (10, 1e9, 2.5, 0.55, 0.585, 0.162, 15), (10, 1e9, 5, 0.63, 0.585, 0.162, 15)],
    "solid": [(0, 1e9, 2.5, 0.95, 0.585, 0.162, 45), (0, 1e9, 10, 0.95, 0.585, 0.162, 60)],
    "V": [(0, 1e9, 2.5, 0.67, 0.74, 0.13, 1e9)],
    "Vbl S": [(2.5, 10, 2.5, 0.68, 0.605, 0.189, 1e9), (2.5, 10, 10, 0.70, 0.605, 0.189, 1e9), (10, 1e9, 2.5, 0.79, 0.585, 0.162, 1e9)],
    "Hbl": [(0, 1e9, 2.5, 0.74, 0.63, 0.10, 1e9)],
}


def na_row(kind, fst, fm):
    """🇩🇪️ f_k of one kind of unit: the row of the table whose lowest f_st and f_m the masonry reaches last; below the first f_st the first row holds."""
    rows = NA_STRENGTH[kind]
    first = min(row[0] for row in rows)
    fitting = [row for row in rows if max(fst, first) >= row[0] and max(fst, first) < row[1] and fm >= row[2] - 1e-9]
    _, _, _, k, alpha, beta, most = max(fitting, key=lambda row: row[2])
    return k * min(fst, most) ** alpha * fm**beta


def f_k_german(material, group, mortar, fst, fm):
    """🇩🇪️ The lowest f_k the annex tables give for the material, the group and the mortar; None without a table."""
    if mortar == "gp":
        classes = [c for c in (2.5, 5, 10, 20) if c <= fm + 1e-9]
        if material == "aerated" or not classes:
            return None
        fm = classes[-1]
        if material == "concrete":
            fm = min(fm, 10)
            fst = min(fst, 3 * fm)
            return min(na_row("V", fst, fm), na_row("Vbl S", fst, fm)) if group == 1 else na_row("Hbl", fst, fm)
        return na_row("solid" if group == 1 else "perforated W" if material == "clay" and group > 2 else "perforated A, B, E", fst, fm)
    if mortar == "lw":
        if material == "concrete":
            return 0.79 * min(fst, 10, 3 * fm) ** 0.66
        return None if material == "aerated" else (0.81 if fst >= 7.5 else 0.74) * min(fst, 15) ** 0.495
    if material == "calcium_silicate":
        return 0.8 * min(fst, 35) ** 0.8 if group == 1 else 1.15 * min(fst, 25) ** 0.585
    if material == "clay":
        return {0: 0.75, 1: 0.73, 2: 0.71, 3: 0.70, 4: 0.68, 5: 0.66}[sum(fst >= edge for edge in (10, 12.5, 15, 20, 25))] * min(fst, 25) ** 0.7
    if material == "aerated":
        return 0.9 * min(fst, 10) ** (0.76 if fst < 5 else 0.66 if fst < 7.5 else 0.70 if fst < 10 else 0.75)
    return None


def f_k_mpa(annex, material, group, mortar, fb_n, fm):
    """🧱️ K f_b^alpha f_m^beta within its limits, in the German annex no more than its tables give."""
    formula = f_k_formula(annex, material, group, mortar, fb_n, fm)
    german = f_k_german(material, group, mortar, fb_n, fm) if annex == "de" else None
    return formula if german is None else min(formula, german)


def f_k_formula(annex, material, group, mortar, fb_n, fm):
    k, a, b = fk_row(annex, mortar, material, group)
    fb_n = min(fb_n, {"gp": 75.0, "tl": 50.0, "lw": 75.0}[mortar])
    fm_eff = min(fm, 10.0 if mortar == "lw" else 20.0, 2 * fb_n)
    return min(k * fb_n**a * fm_eff**b, 0.8 * fb_n)


def mortar_class_mpa(fm):
    return max([c for c in (1.0, 2.5, 5.0, 10.0, 15.0, 20.0) if c <= fm + 1e-9] or [1.0])


def fvk0_mpa(annex, material, mortar, fm):
    t = T["fvk0Mpa"]
    m = mortar_class_mpa(fm)
    if annex == "de":
        d = t["de"]
        if mortar == "tl":
            return d["tl"]
        if mortar == "lw":
            return d["lw"]
        return d["gp"][0] if m >= 15 else d["gp"][1] if m >= 10 else d["gp"][2] if m >= 5 else d["gp"][3]
    row = t["en"]["clay"] if material == "clay" else t["en"]["other"]
    if mortar == "lw":
        return row["lw"]
    if mortar == "tl":
        return row["tl"] if material == "clay" else row["tl"][material]
    return row["gp"][0] if m >= 10 else row["gp"][1] if m >= 2.5 else row["gp"][2]


def fvlt_mpa(annex, group, fb, sigma):
    if annex == "en":
        return 0.065 * fb
    share = T["fvltShare"]["solid"] if group == 1 else T["fvltShare"]["perforated"] if group == 2 else T["fvltShare"]["hollow"]
    fbt = share * fb
    return 0.45 * fbt * math.sqrt(1 + max(sigma, 0) / fbt)


def fxk_mpa(direction, fm, material):
    pair = T["fxkMpa"][material]["fxk%d" % direction]
    return pair[1] if fm >= 5 else pair[0]


def gamma_m(annex, cls, accidental=False):
    if annex == "de" and accidental:
        return T["gammaM"]["deAccidental"]
    return T["gammaM"][annex][int(cls) - 1]


def rho_n(sides, rho2, h, L):
    if sides < 2:
        return 2.0
    if sides == 2:
        return rho2
    if sides == 3:
        return max(1.5 * L / h if h > 3.5 * L else rho2 / (1 + (rho2 * h / (3 * L)) ** 2), 0.3)
    return 0.5 * L / h if h > 1.15 * L else rho2 / (1 + (rho2 * h / L) ** 2)


def phi_m(slender, emk, t, ke):
    emk = max(emk, 0.05 * t)
    a1 = 1 - 2 * emk / t
    if a1 <= 0:
        return 0.0
    lam = slender / math.sqrt(ke)
    u = (lam - 0.063) / (0.73 - 1.17 * emk / t)
    return a1 * math.exp(-u * u / 2)


def phi_i(e, t, hef):
    e = max(abs(e) + hef / 450, 0.05 * t)
    return min(max(1 - 2 * e / t, 0.0), 1.0)


def beta_c(group, a1, hc, ab, aef):
    if group != 1 or ab > 0.45 * aef:
        return 1.0
    return max(1.0, min((1 + 0.3 * a1 / hc) * (1.5 - 1.1 * ab / aef), 1.25 + a1 / (2 * hc), 1.5))


def floor_end(annex, span, bearing, t, fk):
    """📉 Reduction factor of the simplified method for a wall that ends a floor: EN 1996-3 4.2.2.3; DIN EN 1996-3/NA NA.1 and NA.2, all times the bearing ratio."""
    if annex == "en":
        return max(min(1.3 - span / 8, 0.85), 0.0)
    return min(max(1.6 - span / (6 if fk >= 1.8e6 else 5), 0.0), 0.9) * min(bearing / t, 1.0)


def buckled(annex, lam, bearing, t):
    """📉 Buckling factor of the simplified method, in the German annex (NA.4) with the bearing ratio."""
    return max(0.85 * (min(bearing / t, 1.0) if annex == "de" else 1.0) - 0.0011 * lam**2, 0.0)


def stress_spread(annex, across, height, length):
    """🪵️ Factor c of DIN EN 1996-1-1/NA NA.12 and NA.15."""
    if annex == "en":
        return 1.0
    return 1.5 if across else float(np.interp(height / length, [1.0, 2.0], [1.0, 1.5]))


def floor_restraint(annex, t, bearing, e_top):
    """🧱️ ρ2: 5.5.1.2(11) of the base text; DIN EN 1996-1-1/NA NA.16 and NA.17."""
    if annex == "en":
        return 0.75 if 3 * bearing >= 2 * t and abs(e_top) <= t / 4 else 1.0
    return float(np.interp(abs(e_top) / t, [1 / 6, 1 / 3], [0.75, 1.0])) if bearing >= (0.1 if t < 0.125 else 2 * t / 3) else 1.0


def yield_line_pressure(code, L, H, m1, m2):
    """🧮️ Johansen work balance on explicit planar facets.

    External work: facet area times the deflection at the facet centroid. Internal work: every shared edge carries m_n * rotation * length with
    m_n = m1 cos^2(phi) + m2 sin^2(phi); every edge of a facet on a fixed support carries the hogging work of the same form. Edge code is top, bottom, left, right with F, S, X.
    """
    edges = dict(zip(("top", "bottom", "left", "right"), code.upper()))

    def pattern(Lx, Hy, ma, mb, ed, transpose):
        # ridge parallel to the x axis; (ma, mb) are the capacities of lines parallel to x and y
        def build(y, al, ar):
            free = lambda k: ed[k] == "F"
            facets = []
            yb = Hy if free("top") else (0.0 if free("bottom") else y)
            if not free("bottom"):
                x0 = al if not free("left") else 0.0
                x1 = Lx - ar if not free("right") else Lx
                facets.append(([(0, 0), (Lx, 0), (x1, yb), (x0, yb)], (0.0, 1.0 / yb), 0.0))
            if not free("top"):
                x0 = al if not free("left") else 0.0
                x1 = Lx - ar if not free("right") else Lx
                facets.append(([(0, Hy), (Lx, Hy), (x1, yb), (x0, yb)], (0.0, -1.0 / (Hy - yb)), Hy / (Hy - yb)))
            if not free("left"):
                pts = [(0, 0), (0, Hy), (al, yb)] if not (free("top") or free("bottom")) else [(0, 0), (0, Hy), (al, Hy if free("top") else 0.0)]
                facets.append((pts, (1.0 / al, 0.0), 0.0))
            if not free("right"):
                pts = [(Lx, 0), (Lx, Hy), (Lx - ar, yb)] if not (free("top") or free("bottom")) else [(Lx, 0), (Lx, Hy), (Lx - ar, Hy if free("top") else 0.0)]
                facets.append((pts, (-1.0 / ar, 0.0), Lx / ar))
            return facets

        def energy(params):
            k = 0
            y = Hy / 2
            if ed["top"] != "F" and ed["bottom"] != "F":
                y = params[k]
                k += 1
            al = ar = 0.0
            if ed["left"] != "F":
                al = params[k]
                k += 1
            if ed["right"] != "F":
                ar = params[k]
            if al + ar > Lx or any(v <= 0 for v in params):
                return 1e30
            facets = build(y, al, ar)
            polys = [Polygon(f[0]) for f in facets]
            if any(p.area <= 1e-12 for p in polys):
                return 1e30
            ext = sum(p.area * (f[1][0] * p.centroid.x + f[1][1] * p.centroid.y + f[2]) for p, f in zip(polys, facets))
            grads = [np.array(f[1]) for f in facets]
            internal = 0.0
            for i in range(len(polys)):
                for j in range(i + 1, len(polys)):
                    sh = polys[i].boundary.intersection(polys[j].boundary)
                    if isinstance(sh, LineString) and sh.length > 1e-12:
                        (xa, ya), (xb, yb2) = sh.coords[0], sh.coords[-1]
                        ph = math.atan2(yb2 - ya, xb - xa) if False else math.atan2(yb2 - ya, xb - xa)
                        internal += (ma * math.cos(ph) ** 2 + mb * math.sin(ph) ** 2) * float(np.linalg.norm(grads[i] - grads[j])) * sh.length
            lines = {"bottom": ((0, 0), (Lx, 0)), "top": ((0, Hy), (Lx, Hy)), "left": ((0, 0), (0, Hy)), "right": ((Lx, 0), (Lx, Hy))}
            for name, seg in lines.items():
                if ed[name] != "X":
                    continue
                line = LineString(seg)
                for p, g in zip(polys, grads):
                    sh = p.boundary.intersection(line)
                    if isinstance(sh, LineString) and sh.length > 1e-12:
                        ph = math.atan2(seg[1][1] - seg[0][1], seg[1][0] - seg[0][0])
                        internal += (ma * math.cos(ph) ** 2 + mb * math.sin(ph) ** 2) * float(np.linalg.norm(g)) * sh.length
            return internal / ext

        if ed["top"] == "F" and ed["bottom"] == "F":
            return math.inf
        lo, hi = [], []
        if ed["top"] != "F" and ed["bottom"] != "F":
            lo.append(1e-3 * Hy)
            hi.append((1 - 1e-3) * Hy)
        for side in ("left", "right"):
            if ed[side] != "F":
                lo.append(1e-3 * Lx)
                hi.append(Lx)
        if not lo:
            return energy([])
        bounds = list(zip(lo, hi))
        r = optimize.differential_evolution(energy, bounds, seed=1, tol=1e-10, maxiter=400, polish=True, popsize=30)
        return float(r.fun)

    horizontal = pattern(L, H, m1, m2, edges, False)
    swapped = {"top": edges["right"], "bottom": edges["left"], "left": edges["bottom"], "right": edges["top"]}
    vertical = pattern(H, L, m2, m1, swapped, True)
    return min(horizontal, vertical)


def mn_capacity(b, depth, fd, fyd, bars, n_ed):
    """🧱️ Integrate stress through the compressed depth and solve axial equilibrium with Brent's method."""
    def at(c):
        compressed = min(BLOCK * c, depth)
        cm = integrate.quad(lambda y: b * fd, 0, compressed)[0]
        mm = integrate.quad(lambda y: b * fd * (depth / 2 - y), 0, compressed, epsabs=b * fd * depth**2 * 1e-12)[0]
        n, m = cm, mm
        for y, a in bars:
            s = min(max(E_S * EPS_MU * (c - y) / c, -fyd), fyd)
            n += s * a
            m += s * a * (depth / 2 - y)
        return n, m

    lo, hi = 1e-4 * depth, 60 * depth
    if n_ed < at(lo)[0] or n_ed > at(hi)[0]:
        return 0.0
    c = optimize.brentq(lambda c: at(c)[0] - n_ed, lo, hi, xtol=1e-12)
    return at(c)[1]


def fire_mm(rei, material):
    classes = T["fireMm"]["classes"]
    idx = next((i for i, c in enumerate(classes) if rei <= c), len(classes) - 1)
    return T["fireMm"][material][idx] / 1000


def tributary(x, lo, hi):
    """🧭️ Tributary fractions of the wall lines `x` of a flexible diaphragm between its edges `lo` and `hi`: the cell boundaries are the midpoints between neighbouring lines, numpy.diff of the sorted boundaries, ordered back to the input order."""
    order = np.argsort(x)
    xs = np.asarray(x, dtype=float)[order]
    bounds = np.concatenate(([lo], 0.5 * (xs[1:] + xs[:-1]), [hi]))
    out = np.empty(len(xs))
    out[order] = np.diff(bounds) / (hi - lo)
    return out


def bracing(n, v, s):
    """🧭️ Distribution of the storey shear over parallel walls: a rigid diaphragm by stiffness and torsion (unknowns u and theta about the centre of stiffness from numpy.linalg.solve), a flexible one (EN 1998-1 4.3.1(4)) by tributary width without torsion, the fractions derived here from the wall lines and the diaphragm edges `edge_lo_m`, `edge_hi_m` when given and otherwise taken from the vector `trib`."""
    length, thick, x, vrd = (np.array(v[k]) for k in ("l_m", "t_m", "x_m", "vrd_n"))
    h, e_mod, v_ed = n["h_m"], n["e_pa"], n["v_ed_n"]
    ratio = T["bracing"]["shearModulusRatio"]
    k = 1.0 / (h**3 / (3 * e_mod * thick * length**3 / 12) + h / (ratio * e_mod * length * thick))
    xc = float(k @ x / k.sum())
    d = x - xc
    if s["diaphragm"] == "flexible":
        trib = tributary(x, n["edge_lo_m"], n["edge_hi_m"]) if "edge_lo_m" in n else np.array(v["trib"])
        shares = v_ed * trib
        worst = int(np.argmax(shares / np.maximum(vrd, 1e-9)))
        return {"centre": xc, "governing-wall": float(max(vrd[worst], 1e-9))}
    ecc = n["e0_m"] + 0.05 * n["b_m"]
    stiffness = np.array([[k.sum(), 0.0], [0.0, float(k @ d**2) if np.abs(d).max() > 1e-6 else 0.0]])
    u, theta = np.linalg.solve(stiffness, np.array([v_ed, v_ed * ecc])) if stiffness[1, 1] > 0 else (v_ed / k.sum(), 0.0)
    shares = k * u + k * abs(theta) * np.abs(d)
    worst = int(np.argmax(shares / np.maximum(vrd, 1e-9)))
    return {"centre": xc, "governing-wall": float(max(vrd[worst], 1e-9))}


def arch(t, span, fd, samples):
    """🏹️ Three-hinge arch of a wall of thickness t and span: the block depth d from d (t - d) = t^2 / 8 by root finding, the thrust line as a parabola from d/2 at the supports to t - d/2 at mid-span and the lateral capacity from the statics of the hinge thrust N = f_d d."""
    d = float(optimize.brentq(lambda x: x * (t - x) - t * t / 8, 0.0, t / 2))
    rise = t - d
    points = [[span * i / samples, d / 2 + 4 * rise * (i / samples) * (1 - i / samples)] for i in range(samples + 1)]
    return {"block": d, "points": points, "q": 8 * fd * d * rise / span ** 2, "q_catalogue": fd * (t / span) ** 2}


def relocation(at, movable, limits):
    """📍️ Brute force over the millimetre grid: the move of one end of the interval with the largest overshoot that keeps both intervals of the moved support within their limits, the smallest move first."""
    ratios = [(at[k + 1] - at[k]) / limits[k] for k in range(len(limits))]
    k = max(range(len(limits)), key=lambda i: ratios[i])
    if LIMIT.within_limit(ratios[k]):
        return None
    best = None
    for j in (k, k + 1):
        if j in (0, len(at) - 1) or not movable[j]:
            continue
        for step in range(math.floor(at[j - 1] * 1000) + 1, math.ceil(at[j + 1] * 1000)):
            x = step / 1000
            if not at[j - 1] < x < at[j + 1]:
                continue
            moved = list(at)
            moved[j] = x
            if all(moved[i + 1] - moved[i] <= limits[i] + 1e-9 for i in (j - 1, j)):
                distance = abs(x - at[j])
                if best is None or distance < best[2] - 1e-12:
                    best = (j, x, distance)
    return None if best is None else {"index": best[0], "at": best[1]}


def geometry(case):
    kind = case["kind"]
    if kind == "arch":
        return arch(case["t_m"], case["span_m"], case["fd_pa"], case["samples"])
    if kind == "relocation":
        return relocation(case["at"], case["movable"], case["limits"])
    if kind == "remedy-m40":
        n = case["num"]
        b, d, fd, fyd, moment = (n[k] for k in ("b_m", "d_m", "fd_pa", "fyd_pa", "m_ed_nm"))
        maximum = min(0.04 * b * d, b * d * fd / fyd)
        def residual(area):
            arm = min(0.95 * d, d - area * fyd / (2 * b * fd))
            return min(area * fyd * arm, 0.4 * fd * b * d**2) - moment
        if residual(maximum) < 0:
            return {"area": None}
        area = optimize.brentq(residual, 0, maximum, xtol=1e-15)
        return {"area": math.ceil(max(area, 0.0005 * b * d) * 1e6 - 1e-9) / 1e6}
    if kind == "remedy-m43":
        n = case["num"]
        at = [0.0] + case["pos_m"] + [n["l_m"]]
        side = max(n["col_a_side_m"], math.ceil(0.02 / n["col_a_other_m"] * 1000 - 1e-9) / 1000)
        return {"side": side, "move": relocation(at, [False] + [True] * len(case["pos_m"]) + [False], [4.0] * (len(at) - 1))}
    if kind == "remedy-m51":
        n = case["num"]
        s_max = n["anchor_rk_n"] / n["gamma_m"] / (n["w_ed_pa"] * n["h_trib_m"])
        at = [0.0] + case["pos_m"] + [n["l_m"]]
        limits = [s_max / 2] + [s_max] * (len(at) - 3) + [s_max / 2]
        return {"s_max": s_max, "move": relocation(at, [False] + [True] * len(case["pos_m"]) + [False], limits)}
    if kind == "remedy-m44":
        n = case["num"]
        required_area = (n["n_ed_n"] + n["p0_n"]) / n["fd_pa"]
        return {"thickness": math.ceil(n["t_m"] * required_area / n["a_m2"] * 1000 - 1e-9) / 1000}
    if kind == "remedy-m50":
        n = case["num"]
        share = n["t1_m"] ** 3 / (n["t1_m"] ** 3 + n["t2_m"] ** 3)
        return {"resistance": math.ceil(n["w_ed_pa"] * share / n["n_per_m2"] - 1e-9)}
    if kind == "yield":
        return {"pressure": yield_line_pressure(case["edges"], case["l_m"], case["h_m"], case["m1"], case["m2"])}
    if kind == "annex-e-classes":
        order = "FSX".index
        pairs = ["".join(sorted(p, key=order)) for p in itertools.combinations_with_replacement("FSX", 2)]
        classes = sorted(a + b for a in pairs for b in pairs)
        canonical = {code: "".join(sorted(code[:2], key=order)) + "".join(sorted(code[2:], key=order)) for code in case["codes"]}
        return {"classes": classes, "canonical": canonical}
    if kind == "annex-e-grid":
        mus = sorted({c[0] for c in case["cells"]})
        hls = sorted({c[1] for c in case["cells"]})
        lookup = {(c[0], c[1]): c[2] for c in case["cells"]}
        if len(lookup) != len(mus) * len(hls):
            return {"value": None}
        grid = np.array([[lookup[(m, h)] for h in hls] for m in mus])
        f = interpolate.RegularGridInterpolator((mus, hls), grid, method="linear", bounds_error=False, fill_value=None)
        m, h = case["mu"], case["hl"]
        inside = mus[0] <= m <= mus[-1] and hls[0] <= h <= hls[-1]
        return {"value": float(f([[m, h]])[0]) if inside else None}
    if kind == "annex-e-standin":
        w = yield_line_pressure(case["edges"], 1.0, case["hl"], 1.0, 1.0 / case["mu"])
        return {"alpha": 1.0 / w}
    if kind == "chase-limit":
        limits = chase_limits(case["orientation"], case["t_m"], case.get("length_m", float("inf")), case.get("top_m", float("inf")), case.get("storey_m", 1.0))
        return {"limit": None} if limits is None else {"limit": limits[0], "width": limits[1]}
    raise ValueError(kind)


def chase_limits(kind, t, length, top, storey):
    """🕳️ Table 8.1 (vertical chases and recesses) and Table 8.2 (horizontal chases) of EN 1996-1-1 8.6.2 from the independently keyed `chase` section of the table file: (depth, width or None) in metres, None below the tabulated wall thickness."""
    c = T["chase"]
    if t * 1000 + 1e-6 < c["tLowerMm"]:
        return None
    band = next((i for i, upper in enumerate(c["bandUpperMm"]) if t * 1000 <= upper + 1e-6), len(c["bandUpperMm"]))
    if kind == "horizontal":
        column = c["horizontalDepthShortMm"] if length * 1000 <= c["shortLengthMm"] + 1e-6 else c["horizontalDepthUnlimitedMm"]
        return column[band] / 1000, None
    depth, width = c["verticalDepthMm"][band] / 1000, c["verticalWidthMm"][band] / 1000
    low = c["lowThird"]
    if kind == "vertical" and t * 1000 + 1e-6 >= low["tMinMm"] and top <= low["heightRatio"] * storey + 1e-9:
        depth, width = max(depth, low["depthMm"] / 1000), max(width, low["widthMm"] / 1000)
    return depth, width


def chase_gap(kind_a, kind_b, wider, longer):
    """📐️ Required horizontal distance of two chases or recesses (Tables 8.1 and 8.2 notes)."""
    c = T["chase"]
    if kind_a == kind_b == "horizontal":
        return c["horizontalSpacingFactor"] * longer
    if "recess" in (kind_a, kind_b):
        return c["recessSpacingFactor"] * wider
    return c["verticalSpacingMm"] / 1000


def chase_opening_gap(kind, width):
    """🚪️ Required horizontal distance of a chase or recess to an opening."""
    c = T["chase"]
    return c["horizontalOpeningMm"] / 1000 if kind == "horizontal" else c["recessSpacingFactor"] * width if kind == "recess" else c["verticalSpacingMm"] / 1000


def catalogue(case):
    """📇️ Outputs of one catalogue entry; every input it uses is read from the case, so a missing one stops with its name instead of a silent default."""
    n, s, v, annex = case.get("num", {}), case.get("text", {}), case.get("vec", {}), case["annex"]
    e = case["entry"]
    mat, mortar, group, gm = s.get("material"), s.get("mortar"), n.get("group"), n.get("gamma_m")
    group = group and int(group)
    out = {}
    if e == "M-01":
        d = delta(n["unit_h_m"], n["unit_w_m"])
        out = {"delta": d, "fb": d * n["fb_decl_pa"]}
    elif e == "M-02":
        fk = f_k_mpa(annex, mat, group, mortar, n["fb_pa"] / 1e6, n["fm_pa"] / 1e6) * 1e6 * (0.8 if mortar == "gp" and "unit_w_m" in n and n["unit_w_m"] < n["t_m"] - 1e-9 else 1.0)
        out = {"fk": fk, "fd": long_term(annex) * fk / gm}
    elif e == "M-03":
        fb, sg = n["fb_pa"] / 1e6, n["sigma_pa"] / 1e6
        f0 = fvk0_mpa(annex, mat, mortar, n["fm_pa"] / 1e6) * (0.5 if s["head_joint"] == "unfilled" else 1.0)
        out = {"fvk": min(f0 + 0.4 * sg, fvlt_mpa(annex, group, fb, sg)) * 1e6}
    elif e == "M-04":
        fm = n["fm_pa"] / 1e6
        x1, x2 = fxk_mpa(1, fm, mat) * 1e6, fxk_mpa(2, fm, mat) * 1e6
        out = {"fxk1": x1, "fxk2": x2, "mu": x1 / x2}
    elif e == "M-06":
        young = n["fk_pa"] * (1000 if annex == "en" else 950)
        out = {"e": young, "e-lt": young / (1 + CREEP_FINAL[mat])}
    elif e == "M-10":
        rho2 = floor_restraint(annex, n["t_m"], n["bearing_m"], n["m_top_nm"] / n["n_top_n"] if "n_top_n" in n else 0.0)
        r = rho_n(int(n["sides"]), rho2, n["h_m"], n["l_m"] if n["sides"] >= 3 else 1e9)
        out = {"rho-n": r, "hef": r * n["h_m"]}
    elif e == "M-11":
        te = (n["t1_m"] ** 3 + n["t2_m"] ** 3) ** (1 / 3) if "t1_m" in n else n["t_m"]
        out = {"slenderness": n["hef_m"] / te}
    elif e == "M-12":
        t, hef = n["t_m"], n["hef_m"]
        fd = n["fd_pa"]
        for key, nk, mk in (("n-top", "n_top_n", "m_top_nm"), ("n-bottom", "n_bot_n", "m_bot_nm")):
            ei = abs(n[mk] / n[nk] + n["ehe_m"]) + hef / 450
            phi = min(max(1 - 2 * max(ei, 0.05 * t) / t, 0), 1)
            out[key] = phi * t * fd
    elif e == "M-13":
        t, hef = n["t_m"], n["hef_m"]
        nm = n["n_mid_n"]
        et = n["m_top_nm"] / n["n_top_n"]
        eb = n["m_bot_nm"] / n["n_bot_n"]
        em = abs(0.5 * (abs(et) + abs(eb)) + n["m_mid_nm"] / nm + n["m_hm_nm"] / nm + hef / 450)
        ek = 0.002 * n["phi_inf"] * hef / t * math.sqrt(t * em)
        emk = max(em + ek, 0.05 * t)
        out = {"emk": emk, "phi-m": phi_m(hef / t, emk, t, BUCKLING_K[annex]), "n-mid": phi_m(hef / t, emk, t, BUCKLING_K[annex]) * t * n["fd_pa"]}
    elif e == "M-16":
        t, hef, nm = n["t_m"], n["hef_m"], n["n_mid_n"]
        ke = BUCKLING_K[annex]

        def mid_capacity(m_hm):
            ends = 0.5 * (abs(n["m_top_nm"] / n["n_top_n"]) + abs(n["m_bot_nm"] / n["n_bot_n"]))
            em = abs(ends + (n["m_mid_nm"] + m_hm) / nm + hef / 450)
            emk = max(em + 0.002 * n["phi_inf"] * hef / t * math.sqrt(t * em), 0.05 * t)
            return phi_m(hef / t, emk, t, ke)

        phi_with, phi_without = mid_capacity(n["w_ed_pa"] * n["h_m"] ** 2 / 8.0), mid_capacity(0.0)
        out = {"phi-reduction": phi_with / max(phi_without, 1e-9), "n-mid-wind": max(phi_with * t * n["fd_pa"], 1e-9)}
    elif e == "M-33":
        out = {"we": n["qp_pa"] * n["cpe"]}
        if all(k in n for k in ("k0", "gamma_soil_n_m3", "he_m")):
            e0 = n["k0"] * n["gamma_soil_n_m3"] * n["he_m"]
            out.update({"e0": e0, "earth-resultant": integrate.quad(lambda z: n["k0"] * n["gamma_soil_n_m3"] * z, 0.0, n["he_m"])[0]})
    elif e == "M-05":
        fbd = n["fbok_pa"] / gm
        out = {"lb": n["diameter_m"] * n["fyd_pa"] / (4.0 * fbd)}
        if "lb_avail_m" in n:
            out["lb-avail"] = n["lb_avail_m"]
    elif e == "M-07":
        out = {"gamma-m": gamma_m(annex, n["class"], {"persistent": False, "transient": False, "accidental": True, "seismic": False}[s["situation"]]), "gamma-s": 1.15, "gamma-m-fire": 1.0}
    elif e == "M-52":
        out = {"spacing": {"clay": 12.0, "calcium_silicate": 8.0, "concrete": 6.0, "aerated": 6.0}[mat]}
    elif e == "M-60":
        out = {}
        expo = s["exposure"]
        mortar_need = {"mx1": 1.0, "mx2": 2.5, "mx3": 5.0, "mx4": 10.0, "mx5": float("inf")}[expo]
        if expo == "mx5" or (expo == "mx4" and mat == "aerated"):
            out["admissible"] = 1.0
        else:
            out["mortar"] = n["fm_pa"]
        if "frost_class" in n:
            out["frost"] = max(n["frost_class"], 1e-9)
        if "cover_m" in n:
            out["cover"] = n["cover_m"]
    elif e == "M-14":
        b = beta_c(group, n["a1_m"], n["hc_m"], n["ab_m2"], n["lefm_m"] * n["t_m"])
        out = {"beta": b, "n-rdc": b * n["ab_m2"] * n["fd_pa"]}
    elif e == "M-20":
        l, t = n["l_m"], n["t_m"]
        ecc = n["m_ed_nm"] / max(n["n_ed_n"], 1e-9)
        lc = min(max(3 * (l / 2 - ecc), 0), l)
        sg = n["n_ed_n"] / (lc * t) / 1e6 if lc > 0 else 0.0
        fvk = min(fvk0_mpa(annex, mat, mortar, n["fm_pa"] / 1e6) + 0.4 * sg, fvlt_mpa(annex, group, n["fb_pa"] / 1e6, sg)) * 1e6
        out = {"lc": lc, "v-rd": max(fvk / gm * t * lc / stress_spread(annex, False, n.get("h_m"), l), 1e-9)}
        if "flange_t_m" in n:
            tf, rule = n["flange_t_m"], min(0.5 * n["web_spacing_m"], 6 * n["flange_t_m"], 0.2 * n["height_total_m"])
            ov = [min(rule, max(x, 0.0)) for x in v["flange_len_m"]]
            a_web, a_f = l * t, sum(ov) * tf
            yc = (a_web * l / 2 + a_f * (l - tf / 2)) / (a_web + a_f)
            out.update({"flange-overhang": sum(ov) / len(ov), "flanged-area": a_web + a_f, "flanged-i": t * l**3 / 12 + a_web * (yc - l / 2) ** 2 + sum(o * tf**3 / 12 + o * tf * (l - tf / 2 - yc) ** 2 for o in ov)})
    elif e == "M-30":
        w, h, t = n["w_ed_pa"], n["h_m"], n["t_m"]
        c = {"cantilever": 2, "pinned": 8, "simple": 8, "fixed": 12}[s["support"]]
        me = w * h * h / c if c != 2 else w * h * h / 2
        out = {"m-rd": (n["fxk1_pa"] / gm + n["sigma_d_pa"]) * t * t / 6}
    elif e == "M-31":
        t = n["t_m"]
        z = t * t / 6
        m1 = (n["fxk1_pa"] / gm + n["sigma_d_pa"]) * z
        m2 = n["fxk2_pa"] / gm * z
        w_rd = yield_line_pressure(s["edges"], n["l_m"], n["h_m"], m1, m2)
        out = {"w-rd": w_rd, "alpha1": m1 / (w_rd * n["l_m"] ** 2)}
        mu = (n["fxk1_pa"] / gm + n["sigma_d_pa"]) / (n["fxk2_pa"] / gm)
        w_unit = yield_line_pressure(s["edges"], 1.0, n["h_m"] / n["l_m"], 1.0, 1.0 / mu)
        out["annex-e"] = n["alpha1"] if "alpha1" in n else 1.0 / w_unit
        if "alpha1" in n:
            out["annex-e-m-ed"] = m1
    elif e == "M-70":
        out = {}
        if "chase_depth_m" in n:
            out["chase-area"] = n["chase_width_m"] * n["chase_length_m"]
            limits = chase_limits(s["orientation"], n["t_m"], n["chase_length_m"], float("inf"), 1.0)
            out["chase"] = max(limits[0] if limits else 0.0, 1e-9)
            if limits and limits[1] is not None:
                out["chase-width"] = limits[1]
    elif e == "M-32":
        # equivalent compressive block depth x* solves 8 f_d x (t - x) / l^2 = f_d t^2 / l^2 (three-hinge arch statics)
        t = n["t_m"]
        x = optimize.brentq(lambda x: 8 * x * (t - x) - t * t, 0, t / 2)
        out = {"q-lat": 8 * n["fd_pa"] * x * (t - x) / n["la_m"] ** 2}
    elif e == "M-34":
        out = {"n-min": n["rho_e_n_m3"] * n["h_m"] * n["he_m"] ** 2 / (20 * n["t_m"]), "n-max": 0.45 * n["t_m"] * n["fd_pa"]}
    elif e == "M-40":
        b, d, a_s, fyd, fd = n["b_m"], n["d_m"], n["as_m2"], n["fyd_pa"], n["fd_pa"]
        x = optimize.brentq(lambda x: fd * b * x - a_s * fyd, 0, d)
        z = min(d - x / 2, 0.95 * d)
        out = {"z": z, "m-rd": min(a_s * fyd * z, 0.4 * fd * b * d * d)}
    elif e == "M-41":
        b, d, fd = n["b_m"], n["d_m"], n["fd_pa"]
        enh = min(max(2 * d / n["av_m"], 1), 2)
        v1 = n["fvk_pa"] / gm * b * d * enh
        v2 = 0.9 * n["asw_m2"] * n["fyd_pa"] * d / n["s_m"] if n["asw_m2"] > 0 else 0.0
        out = {"v-rd1": v1, "v-rd2": v2, "v-rd": min(v1 + v2, 0.25 * fd * b * d)}
    elif e == "M-42":
        bars = list(zip(v["bar_y_m"], v["bar_a_m2"]))
        out = {"m-rd-n": mn_capacity(n["b_m"], n["l_m"], n["fd_pa"], n["fyd_pa"], bars, n["n_ed_n"])}
    elif e == "M-44":
        a, p0, ap = n["a_m2"], n["p0_n"], n["ap_m2"]
        loss = n["phi_inf"] * (p0 / a) * n["ep_pa"] / n["e_pa"] + n["eps_cs"] * n["ep_pa"] + n["rho_relax"] * p0 / ap
        out = {"p-eff": p0 - loss * ap}
    elif e == "M-50":
        share = n["t1_m"] ** 3 / (n["t1_m"] ** 3 + n["t2_m"] ** 3) if "t1_m" in n else 0
        out = {"tie-force": n["w_ed_pa"] * share / n["n_per_m2"]} if "w_ed_pa" in n else {}
    elif e == "M-81":
        lam = n["hef_m"] / n["t_m"]
        p1 = buckled(annex, lam, n["bearing_m"], n["t_m"])
        p2 = floor_end(annex, n["span_m"], n["bearing_m"], n["t_m"], n["fk_pa"])
        out = {"phi-s": min(p1, p2), "n-rd": min(p1, p2) * n["t_m"] * long_term(annex) * n["fk_pa"] / gm}
    elif e == "M-15":
        out = {"pier-compression": n["phi"] * n["pier_l_m"] * n["t_m"] * n["fd_pa"]}
        if "opening_w_m" in n:
            out["lintel-load"] = n["density"] * 9.81 * n["t_m"] * n["opening_w_m"] ** 2 / 4
            out["lintel-moment"] = out["lintel-load"] * n["opening_w_m"] / 6
    elif e == "M-21":
        out = bracing(n, v, s)
    elif e == "M-43":
        out = {"col-area": n["col_a_m2"], "col-reinforcement": n["col_as_m2"]}
        if "v_ed_n" in n:
            out["shear"] = n["fvk_pa"] / gm * n["l_m"] * n["t_m"]
    elif e == "M-45":
        f_bd = T["bond"]["fbokMPa"] * 1e6 / gm
        out = {"lb": n["diameter_m"] * n["fyd_pa"] / (4 * f_bd), "anchorage": n["provided_m"]}
    elif e == "M-51":
        out = {"anchor": n["anchor_rk_n"] / gm}
        if "ring_tie_n" in n:
            out["ring-tie"] = n["ring_tie_n"]
    elif e == "M-61":
        limit = {"cantilever": 7.0, "simple": 20.0, "continuous": 26.0}[s["support"]]
        out = {"l-over-d": limit * 310e6 / n["sigma_s_pa"]}
        if "deflection_m" in n:
            out["lintel-deflection"] = n["span_m"] / max(n["limit_ratio"], 500.0)
    elif e == "M-80":
        out = {"height-limit": 12 * n["t_m"] if n["t_m"] >= 0.24 else 2.75, "thickness-limit": n["t_m"]}
    elif e == "M-82":
        out = {"lc-min": n["lc_m"], "v-rd": (n["fvk0_pa"] + 0.4 * n["sigma_d_pa"]) / gm * n["t_m"] * n["lc_m"]}
    elif e == "M-83":
        fxd = n["fxk1_pa"] / gm + n["sigma_d_pa"]
        out = {"wind-panel": fxd * n["t_m"] ** 2 / 6}
        if n["basement"] > 0:
            out["basement-n-max"] = 0.45 * n["t_m"] * n["fd_pa"]
    elif e == "M-91":
        t_red = max(n["t_m"] - 2 * n["a_theta_m"], 0.0)
        out = {"t-red": t_red, "n-rd-fi": n["phi"] * n["k_theta"] * n["fd_pa"] * t_red * n["l_m"]}
    elif e == "M-90":
        out = {"t-min": fire_mm(int(n["rei"]), mat)}
    elif e == "M-95":
        lo, hi = {"unreinforced": (1.5, 2.5), "confined": (2.0, 3.0), "reinforced": (2.5, 3.0)}[s["system"]]
        out = {"q-min": lo, "q-max": hi}
    return {k: float(x) for k, x in out.items()}


def norm(s):
    return str(s).lower().replace("_", "").replace("-", "")


def vertical(lc, kind):
    """🏋️ Characteristic vertical action of one kind (Permanent, Imposed, Snow) at the wall head: total pressing force, its floor part and the lifting force."""
    floor = {"Permanent": lc["gKSlabN"], "Imposed": lc["qKImposedPa"] * lc["tributaryAreaM2"], "Snow": lc["qKSnowPa"] * lc["tributaryAreaM2"]}[kind]
    parts = [floor] + [c["forceN"] for c in lc["concentrated"] if c["action"] == kind]
    return sum(p for p in parts if p > 0), max(floor, 0.0), -sum(p for p in parts if p < 0)


def combined(sit, exceptional, psi):
    """🎛️ Factors of a variable action with (ψ0, ψ1, ψ2) as leading and as accompanying action: EN 1990 6.10 (persistent), 6.11 (accidental, ψ1 and ψ2), 6.12 (seismic, ψ2 for all)."""
    if sit == "seismic":
        return psi[2], psi[2]
    return (psi[1], psi[2]) if exceptional else (1.0, psi[0])


def combine(actions, factors):
    """🧮️ EN 1990 combinations of one wall: every pressing variable action leading, every lifting one leading, and the wind leading with the least vertical force. Each row holds the vertical force at head, middle and foot, the floor share, the base shear, the wind pressure whether the permanent load relieves, the force of the wall if its middle were loaded everywhere like its densest place, the shear at the head and the earth force."""
    g, q = actions["Permanent"], {kind: actions[kind] for kind in ("Imposed", "Snow")}
    weight, wind, wind_shear, earth = (actions.get(key, 0.0) for key in ("weight", "wind", "wind_shear", "earth"))
    sup, inf, gq = factors["sup"], factors["inf"], factors["variable"]
    rows = []

    def row(leader, pressing):
        share = {kind: factors[kind][0 if kind == leader else 1] for kind in ("Imposed", "Snow", "Wind")}
        gg = sup if pressing else inf
        side = 0 if pressing else 2
        variable = gq * sum(share[kind] * q[kind][side] for kind in q)
        shift = variable - inf * g[2] if pressing else -variable - sup * g[2]
        floor = gg * g[1] + (gq * sum(share[kind] * q[kind][1] for kind in q) if pressing else 0.0)
        dense = max([0.0, *(gg * (m["Permanent"] - g[0]) + (gq * sum(share[kind] * (m[kind] - q[kind][0]) for kind in q) if pressing else 0.0) for m in actions.get("dense", []))])
        rows.append({"peak": gg * (g[0] + 0.5 * weight) + shift + dense, "earth": gq * earth, "v_head": gq * (share["Wind"] * wind_shear + earth / 3), "n": tuple(gg * (g[0] + part * weight) + shift for part in (0.0, 0.5, 1.0)), "floor": floor, "v": gq * (share["Wind"] * wind_shear + earth), "w": gq * share["Wind"] * wind, "relieving": not pressing})

    row("Imposed", True)
    if q["Snow"][0] > 0:
        row("Snow", True)
    if wind > 0:
        row("Wind", True)
    for kind in q:
        if q[kind][2] > 0:
            row(kind, False)
    row("Wind", False)
    return rows


def standing_strips(wall):
    """🚪️ Strips of wall that stand between the openings as [start, end], from the marks of all opening edges."""
    length = max(wall["lengthM"], 0.0)
    clipped = [(min(max(o["positionM"], 0.0), length), min(max(o["positionM"] + o["widthM"], 0.0), length)) for o in wall["openings"]]
    marks = sorted({0.0, length, *(mark for span in clipped for mark in span)})
    standing = []
    for left, right in zip(marks, marks[1:]):
        middle = (left + right) / 2
        if right - left <= 1e-6 or any(start < middle < end for start, end in clipped):
            continue
        if standing and abs(standing[-1][1] - left) <= 1e-6:
            standing[-1][1] = right
        else:
            standing.append([left, right])
    return standing


def net_length(wall):
    return max(wall["lengthM"] - sum(o["widthM"] for o in wall["openings"]), 1e-3)


def territories(wall):
    """🌬️ Every standing strip with the length of wall whose load it carries: up to the middle of the gaps beside it and up to the wall ends."""
    standing, length = standing_strips(wall), wall["lengthM"]
    borders = [0.0, *((a[1] + b[0]) / 2 for a, b in zip(standing, standing[1:])), length]
    return [(right - left, borders[i + 1] - borders[i]) for i, (left, right) in enumerate(standing)]


def pressed_area(annex, wall, most=None):
    """🧱️ The whole force over this area has the stress of the worst strip, whose f_d falls by 0.7 + 3 A below 0.1 m² (6.1.2.1), at most 0.8 for perforated units in the German annex."""
    most = most or (0.8 if annex == "de" and str(wall["unitGroup"])[-1] != "1" else 1.0)
    t, net = wall["thicknessM"], net_length(wall)
    shares = [load / wall["lengthM"] / (strip * t * (min(most, 0.7 + 3 * strip * t) if strip * t < 0.1 else 1.0)) for strip, load in territories(wall)]
    return min(1 / max(shares), net * t) if shares else net * t


def even_length(wall):
    """🧱️ The whole force over this length has the density of the most loaded strip."""
    return min(wall["lengthM"] / opening_concentration(wall), net_length(wall))


def head_eccentricity(wall):
    t = wall["thicknessM"]
    slab = abs(t - min(max(wall["slabBearingDepthM"], 0.0), t)) / 2
    return max(abs(wall["eccentricityTopM"] + slab), slab)


def held_height(annex, wall, rho2=None):
    """📐️ Effective height of 5.5.1.2: ρ2 from the bearing and the head eccentricity, vertical edges only below 30 t or 15 t, the worst strip where an opening frees an edge."""
    t, h, length, sides = wall["thicknessM"], wall["heightM"], wall["lengthM"], int(wall["supportSides"])
    if rho2 is None:
        rho2 = floor_restraint(annex, t, wall["slabBearingDepthM"], head_eccentricity(wall))
    frees = any(o["heightM"] > h / 4 or o["widthM"] > length / 4 or o["widthM"] * o["heightM"] > length * h / 10 for o in wall["openings"])
    if sides < 3:
        panels = [(sides, length)]
    elif not frees:
        panels = [(sides, length)]
    else:
        panels = [(3 if sides >= 4 and (left <= 1e-6 or right >= length - 1e-6) else 2, right - left) for left, right in standing_strips(wall)] + [(sides, length)]
    limits = {3: 15 * t, 4: 30 * t}
    return h * max(rho_n(2 if held >= 3 and span >= limits[min(held, 4)] else held, rho2, h, span) for held, span in panels)


def simple_height(annex, wall):
    """📐️ Effective height of the simplified method: ρ2 = 1 in EN 1996-3 for the wall that ends a floor; by thickness and bearing in DIN EN 1996-3/NA NA.8 and NA.9."""
    t, a = wall["thicknessM"], wall["slabBearingDepthM"]
    if annex == "en" or a < (0.175 if t >= 0.24 else t):
        return held_height(annex, wall, 1.0)
    return held_height(annex, wall, 0.75 if t <= 0.175 else 0.9 if t <= 0.25 else 1.0)


def joint_factor(wall):
    return 0.8 if norm(wall["mortarType"]) == "generalpurpose" and wall["unitWidthM"] < wall["thicknessM"] - 1e-9 else 1.0


def thrust_moment(force, width, t, fd):
    """🧱️ Moment of a force that presses on a block of the section without tension: half the thickness the block leaves free."""
    return max(force * (t - force / (width * fd)) / 2, 0.0) if force > 0 else 0.0


def dense_middle(wall, lc):
    """🏋️ Per kind of action the force of the whole wall if its line load at mid-height were the one below the concentrated loads, sampled at every edge of a 60° spread."""
    h, length, net, even = wall["heightM"], wall["lengthM"], net_length(wall), even_length(wall)
    spreads = []
    for c in lc["concentrated"]:
        if c["forceN"] > 0:
            at, reach = min(max(c["positionM"], 0.0), length), c["bearingLengthM"] / 2 + h / 2 * math.tan(math.pi / 6)
            left, right = max(at - reach, 0.0), min(at + reach, length)
            spreads.append((left, right, c["forceN"] / max(min(right - left, net), 1e-3), c["action"]))
    floors = {kind: vertical(lc, kind)[1] for kind in ("Permanent", "Imposed", "Snow")}
    return [{kind: floors[kind] + sum(max(density * even, density * max(min(right - left, net), 1e-3)) for left, right, density, action in spreads if action == kind and left <= x <= right) for kind in floors} for x in {edge for spread in spreads for edge in spread[:2]}]


def opening_concentration(wall):
    """🌬️ Largest lateral load per metre of standing wall over the load per metre of a wall without openings: every point of an opening loads the wall strip whose edge is nearest, so each strip owns the territory up to the middle of the gaps beside it and up to the wall ends."""
    length = max(wall["lengthM"], 0.0)
    standing = territories(wall)
    return max(load / strip for strip, load in standing) if standing else max(length / net_length(wall), 1.0)


def wall_combinations(annex, reliability_class, sit, exceptional, wall, lc):
    """⚖️ The combinations of one load case with the strength factors and, for a load that lifts the wall, those of the equilibrium set in which the head lifts off. The wind stays whole in the exceptional situations, because the model has no accidental or seismic lateral action."""
    t, h, length = wall["thicknessM"], wall["heightM"], wall["lengthM"]
    wind = abs(lc["qPWindPa"] * lc["cPe"])
    actions = {kind: vertical(lc, kind) for kind in ("Permanent", "Imposed", "Snow")}
    lifted = any(actions[kind][2] > 0 for kind in ("Permanent", "Imposed", "Snow"))
    actions |= {"weight": wall["densityKgM3"] * 9.81 * max(t * length * h - sum(o["widthM"] * o["heightM"] * t for o in wall["openings"]), 0), "wind": wind, "wind_shear": 0.5 * wind * h * length, "earth": abs(lc["hKEarthN"]), "dense": dense_middle(wall, lc)}
    rows = []
    for name in ("str", "equ") if lifted else ("str",):
        fac = FACTORS.ActionFactors(annex, reliability_class=reliability_class, situation="accidental" if exceptional else "persistent", factor_set=name)
        factors = {"sup": fac.gamma_g_sup(), "inf": fac.gamma_g_inf(), "variable": fac.gamma_q(), "Imposed": combined(sit, exceptional, fac.psi(str(lc["imposedCategory"])[0].upper())), "Snow": combined(sit, exceptional, fac.psi("snow")), "Wind": (1.0, 1.0) if exceptional else combined(sit, False, fac.psi("wind"))}
        rows += [row for row in combine(actions, factors) if name == "str" or row["n"][0] < 0]
    return rows


def vectors(document):
    """🧮️ Runs [`combine`] on the shared EN 1990 combination vectors and compares the extremes, interactions and utilisations a wall has: vertical effects as the force at the wall head, the uniform lateral load of a column as the wind. Loads of one source are netted in `fundamental`. Left out are the serviceability situations and the accidental and seismic actions, which the wall model does not hold, and the least wind effect, which is always zero. Returns the number of compared values and the differences."""
    compared, wrong = 0, []

    def compare(name, own, value):
        nonlocal compared
        compared += 1
        if abs(own - value) > 1e-6:
            wrong.append((name, own, value))

    for case in document["cases"]:
        lateral = {load["id"] for load in case["loads"] if case["system"]["kind"] == "column" and load["shape"]["kind"] == "uniform"}
        foreign = {load["id"] for load in case["loads"] if load["class"] in ("accidental", "seismic")}
        upright = [load for load in case["loads"] if load["id"] not in lateral | foreign]
        sources = list(dict.fromkeys(load["source"] for load in upright if load["class"] == "variable"))
        kinds = {source: kind for source, kind in zip(sources, ("Imposed", "Snow"), strict=False)}
        psi = {kinds[load["source"]]: load["psi"] for load in upright if load["class"] == "variable"} | {"Wind": load["psi"] for load in case["loads"] if load["id"] in lateral}
        for expected in case["situations"]:
            sit = expected["situation"]
            if sit not in ("fundamental", "equilibrium", "accidental", "seismic"):
                continue
            exceptional = sit in ("accidental", "seismic")
            partial = {"permanentSup": 1.0, "permanentInf": 1.0, "variable": 1.0} if exceptional else document["factors"][sit]
            factors = {"sup": partial["permanentSup"], "inf": partial["permanentInf"], "variable": partial["variable"]} | {kind: combined(sit, exceptional, psi.get(kind, (0.0, 0.0, 0.0))) for kind in ("Imposed", "Snow", "Wind")}
            own = {}

            def rows_of(shares, wind):
                actions = {}
                for kind in ("Permanent", "Imposed", "Snow"):
                    parts = [(load["source"], shares.get(load["id"], 0.0)) for load in upright if kinds.get(load["source"], "Permanent") == kind]
                    if kind == "Permanent" and sit != "equilibrium":
                        parts = [(source, sum(value for name, value in parts if name == source)) for source in dict.fromkeys(name for name, _ in parts)]
                    actions[kind] = (sum(value for _, value in parts if value > 0), 0.0, -sum(value for _, value in parts if value < 0))
                return combine(actions | {"wind": wind}, factors)

            held = {}
            for effect in case["effects"]:
                shares = effect["characteristic"]
                if any(shares.get(name) for name in foreign) and exceptional:
                    continue
                held[effect["id"]] = shares
                name, wanted = f"{case['id']}.{sit}.{effect['id']}", expected["effects"][effect["id"]]
                wind = sum(shares.get(load, 0.0) for load in lateral)
                if wind:
                    own[effect["id"]] = (max(row["w"] for row in rows_of(shares, wind)), 0.0)
                    compare(f"{name}.max", own[effect["id"]][0], wanted["max"]["value"])
                    continue
                forces = [row["n"][0] for row in rows_of(shares, 0.0)]
                own[effect["id"]] = (max(forces), min(forces))
                compare(f"{name}.max", max(forces), wanted["max"]["value"])
                compare(f"{name}.min", min(forces), wanted["min"]["value"])
            for interaction in case["interactions"]:
                if interaction["id"] in expected["interactions"] and all(name in held for name in interaction["weights"]):
                    axial, bending = (next(name for name in interaction["weights"] if any(held[name].get(load) for load in lateral) == is_wind) for is_wind in (False, True))
                    rows = rows_of(held[axial], sum(held[bending].get(load, 0.0) for load in lateral))
                    value = max(interaction["weights"][axial] * row["n"][0] + interaction["weights"][bending] * row["w"] for row in rows)
                    compare(f"{case['id']}.{sit}.{interaction['id']}", value, expected["interactions"][interaction["id"]]["value"])
            for name, value in expected["utilisations"].items():
                if name in own:
                    resistance = expected["resistances"][name]
                    compare(f"{case['id']}.{sit}.{name}.utilisation", max(own[name][0] / resistance["positive"], -own[name][1] / resistance["negative"]), value)
    return compared, wrong


def tension(annex, wall, earth):
    """🧱️ Whether tension across the bed joints may carry bending: never under earth pressure (6.3.4), in the German annex only in walls that carry no load (NDP 3.6.4(3))."""
    return earth == 0 and (annex == "en" or norm(wall["wallType"]) == "nonloadbearing")


def snapshot(doc, centric=0.0):
    """📐️ With a centric force `centric` on every section besides the loads: compression, mid-height and simplified utilisation of every wall by brute-force enumeration of the EN 1990 combinations, each load case in its own design situation (6.4.3.2 to 6.4.3.4)."""
    annex = norm(doc.get("annex", "de"))
    cls = int(str(doc.get("masonryClass", "class1"))[-1])
    res = {}
    for w in doc["walls"]:
        t, h, L = w["thicknessM"], w["heightM"], w["lengthM"]
        material = {"clay": "clay", "calciumsilicate": "calcium_silicate", "aerated": "aerated", "concrete": "concrete"}[norm(w["unitMaterial"])]
        group = int(str(w["unitGroup"])[-1])
        mortar = {"generalpurpose": "gp", "thinlayer": "tl", "lightweight": "lw"}[norm(w["mortarType"])]
        fm = (w["mortarStrengthPa"] or 0) / 1e6
        d = delta(w["unitHeightM"], min(w["unitWidthM"], w["unitLengthM"]))
        fk = f_k_mpa(annex, material, group, mortar, w["fBPa"] / 1e6 * d, fm) * 1e6 * joint_factor(w)
        default = norm(doc.get("designSituation"))
        fd_document = long_term(annex, default == "accidental") * fk / gamma_m(annex, cls, default == "accidental")
        hef = held_height(annex, w)
        lam = hef / t
        area = pressed_area(annex, w)
        keff = BUCKLING_K[annex]
        best = {"top": 0, "mid": 0, "bottom": 0}
        simp = 0.0
        section, rests = None, {}
        span_max = max([lc["slabSpanM"] for lc in w["loadCases"]] or [0.0])
        phi2_simple = floor_end(annex, span_max, w["slabBearingDepthM"], t, fk)
        lam_simple = simple_height(annex, w) / t
        area_simple = pressed_area(annex, w, 0.8 if annex == "de" else None)
        for lc in w["loadCases"]:
            sit = norm(lc["designSituation"])
            exceptional = sit in ("accidental", "seismic") or default == "accidental"
            fd = long_term(annex, exceptional) * fk / gamma_m(annex, cls, (default if sit in ("persistent", "transient") else sit) == "accidental")
            combos = wall_combinations(annex, int(str(doc["reliabilityClass"])[-1]), sit, exceptional, w, lc)
            rests[lc["id"]] = combos
            for combo in combos:
                (nt, nm, nb), wv, nfloor = combo["n"], combo["w"], combo["floor"]
                simp = max(simp, nb)
                if combo["relieving"] and nt >= 0 and tension(annex, w, combo["earth"]):
                    continue
                nt, nm, nb = nt + centric, nm + centric, nb + centric
                share = min(max(nfloor / max(abs(max(nt, nm)), 1e-6), 0), 1)
                etheta = min(min(lc["slabSpanM"], 6) / 25 * share, 0.05 * t) if annex == "de" else 0.0
                weak = 5 if fk < 1.8e6 else 6
                phi2 = 1.0 if (annex == "en" or lc["slabSpanM"] <= 0.7 * weak) else max(min(0.9, 1.6 - min(lc["slabSpanM"], 6) / weak), 0.0)
                e_slab = abs(t / 2 - min(max(w["slabBearingDepthM"], 0), t) / 2) + etheta
                e_top = max(abs(w["eccentricityTopM"] + e_slab), e_slab)
                e_bot = abs(w["eccentricityBottomM"])
                if centric > 0:
                    e_top *= min(max(1 - centric / nt, 0.0), 1.0) if nt > 0 else 1.0
                    e_bot *= min(max(1 - centric / nb, 0.0), 1.0) if nb > 0 else 1.0
                ehm = (wv * h * h / 8 * L + combo["earth"] * h * 2 / (9 * math.sqrt(3))) * even_length(w) * opening_concentration(w) / L / max(nm, 1.0)
                em = 0.5 * (e_top + e_bot) + hef / 450 + ehm
                ek = 0.002 * max(w["phiInfinity"], CREEP_FINAL[material]) * hef / t * math.sqrt(t * abs(em))
                emk = max(abs(em + ek), 0.05 * t)
                combo["e_rest"] = emk - ehm
                caps = {
                    "top": (nt, phi_i(e_top, t, hef) * phi2),
                    "mid": (combo["peak"] + centric if nm >= 0 else nm, phi_m(lam, emk, t, keff)),
                    "bottom": (nb, phi_i(e_bot, t, hef) * phi2),
                }
                worst = max(((n, phi) if n >= 0 else (-n, 0.0) for n, phi in caps.values()), key=lambda c: c[0] / max(c[1], 1e-9))
                section = max([worst, *([section] if section else [])], key=lambda c: c[0] / max(c[1], 1e-9))
                best["top"] = max(best["top"], worst[0] / max(worst[1] * fd * area, 1e-9))
                best["mid"] = max(best["mid"], abs(caps["mid"][0]) / max((caps["mid"][1] if nm >= 0 else 0.0) * fd * area, 1e-9))
        res[w["id"]] = {
            "section": section or (centric, 1.0),
            "rests": {key: [combo.get("e_rest") for combo in combos] for key, combos in rests.items()},
            "compression": best["top"],
            "mid": best["mid"],
            "slenderness": lam / 27,
            "simplified": simp / max(min(buckled(annex, lam_simple, w["slabBearingDepthM"], t), phi2_simple) * fd_document * area_simple, 1e-9),
        }
    return res


def main():
    parser = argparse.ArgumentParser(description="EN 1996 compliance oracle: one JSON document on stdin.", allow_abbrev=False)
    parser.add_argument("--vectors", action="store_true", help="compare the wall combinations with the shared combination vectors instead of reading stdin")
    if parser.parse_args().vectors:
        path = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "📇️registry").is_dir()) / "📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json"
        compared, wrong = vectors(json.loads(path.read_text(encoding="utf8")))
        print(json.dumps({"ok": not wrong and compared > 0, "compared": compared, "wrong": wrong}))
        return 0 if compared and not wrong else 1
    doc = json.loads(sys.stdin.read())
    if doc["mode"] == "catalogue":
        print(json.dumps({"ok": True, "results": {c["id"]: catalogue(c) for c in doc["cases"]}}))
        return 0
    if doc["mode"] == "geometry":
        print(json.dumps({"ok": True, "results": {c["id"]: geometry(c) for c in doc["cases"]}}))
        return 0
    expected = snapshot(doc["snapshot"])
    print(json.dumps({"ok": True, "expected": expected}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
