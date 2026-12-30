"""🚦️ Independent EN 1994 document oracle: a committed snapshot (JSON on stdin or a path) to the utilisation of the composite beam checks per simply supported beam (`--json`, default: `{"checks":[{"id","utilization"}]}`; `--self-check`: the strip-integrated plastic modulus against sectionproperties). Written from EN 1990 6.10 and A1.4, EN 1994-1-1 5.4.1.2, 5.4.2.2, 6.2.1, 6.2.2, 6.6.1.2, 6.6.3.1, 6.6.4.2, 7.3.1 and Annex C by horizontal strip integration of the steel plates and a stress block for the slab, not from the Rust. Continuous spans are not recomputed. SI throughout."""

import functools
import importlib.util
import json
import math
import pathlib
import sys

import numpy as np


def _sibling(folder):
    """🔌 The oracle module of a sibling folder, loaded by path (the isolated interpreter has no script directory on its path)."""
    path = pathlib.Path(__file__).resolve().parent / folder / "🐍️.py"
    spec = importlib.util.spec_from_file_location("en1994_oracle_" + str(abs(hash(folder))), path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


CONTINUOUS, COLUMNS, SLABS, FAMILIES, VEHICLE = _sibling("📉️continuous"), _sibling("🏛️columns"), _sibling("🧱️slabs"), _sibling("🧭️families"), _sibling("🚚️fatigue-vehicle")
ROWS = FAMILIES.ROWS

E_A = E_S = 210e9
HIGH_GRADE_AXIS = (0.15, 0.40)
GAMMA_G_SUP, GAMMA_G_INF = 1.35, 1.0
GAMMA = dict(v=1.25, c=1.5, s=1.15, m0=1.0)
EQUIVALENT_SPAN = {"simplySupported": 1.0, "continuous2Span": 0.85, "endSpan": 0.85, "interiorSpan": 0.7, "cantilever": 2.0}
REBAR_FSK, HOGGING_REBAR_DEPTH = 500e6, 0.04
DIVISOR = {"en": 250.0, "de": 300.0}
STRIPS = 2400
PARTIAL_FACTORS = ("ndp.en1994.gamma-v", "ndp.en1994.gamma-c", "ndp.en1994.gamma-s", "ndp.en1993.gamma-m0", "ndp.en1993.gamma-m1")


@functools.lru_cache(maxsize=1)
def registry():
    """🔖️ The annex parameter registry by row id."""
    root = next(folder for folder in pathlib.Path(__file__).resolve().parents if folder.name == "📕️norm")
    entries = json.loads((root / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").read_text(encoding="utf-8"))["entries"]
    return {entry["id"]: entry for entry in entries}


def psi(kind, category):
    """🎚️ The (ψ0, ψ1, ψ2) of EN 1990 Table A1.1 of a composite beam action."""
    if kind == "permanent":
        return 1.0, 1.0, 1.0
    if kind == "construction":
        return 1.0, 1.0, 0.0
    if kind == "imposed":
        return {"A": (0.7, 0.5, 0.3), "B": (0.7, 0.5, 0.3), "C": (0.7, 0.7, 0.6), "D": (0.7, 0.7, 0.6), "F": (0.7, 0.7, 0.6), "G": (0.7, 0.5, 0.3), "H": (0.0, 0.0, 0.0)}.get(category, (1.0, 0.9, 0.8))
    return {"snow": (0.5, 0.2, 0.0), "wind": (0.6, 0.2, 0.0), "fatigue": (0.0, 0.0, 0.0)}.get(kind, (0.7, 0.5, 0.3))


def internals(action, span, spacing):
    """📐 Largest moment and support shear of one action on a simply supported span; a point force stands at `xM` from the first support (unset: mid-span), M = F a b / L, V = F max(a, b) / L."""
    q = action["qAreaPa"] * spacing
    if abs(q) > 1e-12:
        return q * span ** 2 / 8, q * span / 2
    if abs(action["fKN"]) > 1.0:
        xi = min(max(action.get("xM", 0.0) / span, 0.0), 1.0) if action.get("xM", 0.0) > 0.0 else 0.5
        return action["fKN"] * xi * (1 - xi) * span, action["fKN"] * max(xi, 1 - xi)
    return 0.0, 0.0


def beam_internals(action, beam):
    """📐 (sagging, hogging, shear) of one action on the span of a beam, simply supported or continuous (None: a point load on a continuous span)."""
    if beam["support"] == "simplySupported":
        m, v = internals(action, beam["spanM"], beam["spacingM"])
        return m, 0.0, v
    return CONTINUOUS.internals(action, beam["spanM"], beam.get("adjacentSpanM", 0.0), beam["support"], beam["spacingM"])


MODES = {"uls": (1.5, None, 0), "char": (1.0, None, 0), "freq": (1.0, 1, 2), "quasi": (1.0, 2, 2)}


def source(action):
    """🌱️ The action a variable load belongs to: imposed loads by category, snow, wind and construction loads by kind."""
    return (action["kind"], action["category"] if action["kind"] == "imposed" else "")


def largest(fixed, variable, mode):
    """🥇️ Largest sum of `fixed` and the adding shares of the variable loads (source, psi, effect): each source leads in turn with all its loads, relieving loads are left out."""
    gain, k_lead, k_other = MODES[mode]
    share = lambda lead, origin, psis: (1.0 if k_lead is None else psis[k_lead]) if origin == lead else psis[k_other]
    return max([fixed] + [fixed + sum(gain * share(lead, origin, psis) * effect for origin, psis, effect in variable if effect > 0) for lead in {row[0] for row in variable}])


def signed_effects(beam, stage, mode, direction):
    """⚖️ EN 1990 effects (sagging M, hogging M, shear V) of one stage in one direction (1: downward load governs, -1: net uplift, returned positive). For each effect a permanent action counts with gamma_G,sup where it adds and gamma_G,inf where it relieves; a relieving point force counts zero."""
    staged = [a for a in beam["actions"] if a["stage"] in (stage, "any")]
    simple, ultimate = beam["support"] == "simplySupported", mode == "uls"
    fixed = [0.0, 0.0, 0.0]
    for a in staged:
        if a["kind"] != "permanent":
            continue
        plain = [direction * e for e in beam_internals(a, beam)]
        adding = plain
        if ultimate:
            adding = [GAMMA_G_SUP * e for e in plain] if simple else [direction * e for e in CONTINUOUS.permanent_internals(a, beam["spanM"], beam.get("adjacentSpanM", 0.0), beam["support"], beam["spacingM"], GAMMA_G_SUP, GAMMA_G_INF)]
        for k in range(3):
            fixed[k] += adding[k] if adding[k] > 0 else GAMMA_G_INF * plain[k] if a["qAreaPa"] else 0.0
    variable = [(source(a), psi(a["kind"], a["category"]), [direction * e for e in beam_internals(a, beam)]) for a in staged if a["kind"] in ("imposed", "snow", "wind", "construction")]
    return tuple(max(largest(fixed[k], [(origin, psis, effect[k]) for origin, psis, effect in variable], mode), 0.0) for k in range(3))


def effects(beam, stage, mode):
    """⚖️ (sagging M, hogging M, shear V) under downward load; the shear is the larger magnitude of both directions."""
    down, up = signed_effects(beam, stage, mode, 1), signed_effects(beam, stage, mode, -1)
    return down[0], down[1], max(down[2], up[2])


class Steel:
    """🧱 A doubly symmetric I section as three plates; the web thickness preserves the catalogue area, and an area or modulus entered below the plates narrows them unless `full`."""

    def __init__(self, s, ys, full=False):
        self.h, self.b, self.tf, self.tw, self.area_cat, self.i_y = s["heightM"], s["widthM"], s["tfM"], s["twM"], s["aM2"], s["iYM4"]
        self.hw = max(self.h - 2 * self.tf, 1e-9)
        plates = 2 * self.b * self.tf + self.hw * self.tw, self.b * self.tf * (self.h - self.tf) + self.tw * self.hw ** 2 / 4
        share = min(1.0, self.area_cat / plates[0], s.get("wPlYM3", math.inf) / plates[1]) if full is False else 1.0
        if share < 1:
            self.b, self.tw, self.area_cat = share * self.b, share * self.tw, 0.0
        self.tw_eff = max(self.tw, (self.area_cat - 2 * self.b * self.tf) / self.hw)
        self.area = 2 * self.b * self.tf + self.hw * self.tw_eff
        self.ys = ys
        edges = np.concatenate([np.linspace(ys, ys + self.tf, STRIPS // 4 + 1)[:-1], np.linspace(ys + self.tf, ys + self.h - self.tf, STRIPS // 2 + 1)[:-1], np.linspace(ys + self.h - self.tf, ys + self.h, STRIPS // 4 + 1)])
        mid = 0.5 * (edges[:-1] + edges[1:])
        width = np.where(mid < ys + self.tf, self.b, np.where(mid > ys + self.h - self.tf, self.b, self.tw_eff))
        self.depth, self.area_strip = mid, width * np.diff(edges)

    def sagging(self, fyd, beff, hc, fcc, nc):
        """📐 The plastic sagging moment for the concrete force nc. Above S355 the gain over the bare steel section is scaled so that full connection reaches beta M_pl,Rd (6.2.1.2(2), Fig. 6.3, recalled: beta falls from 1 at a plastic axis of 0.15 of the depth to 0.85 at 0.40)."""
        moment, _ = self.block(fyd, beff, hc, fcc, nc)
        if fyd <= 355.1e6:
            return moment
        full, axis = self.block(fyd, beff, hc, fcc, math.inf)
        bare, _ = self.block(fyd, beff, hc, fcc, 0.0)
        beta = float(np.interp(axis / (self.ys + self.h), HIGH_GRADE_AXIS, (1.0, 0.85)))
        return moment if beta >= 1 or full <= bare else bare + max(beta * full - bare, 0.0) * (moment - bare) / (full - bare)

    def block(self, fyd, beff, hc, fcc, nc):
        """📐 (moment, depth of the plastic axis) about the slab top for the concrete force nc (stress block, plastic neutral axis in the steel)."""
        nc = min(max(nc, 0.0), self.area * fyd, fcc * beff * hc)
        lo, hi = self.ys, self.ys + self.h
        for _ in range(80):
            y = 0.5 * (lo + hi)
            net = fyd * (np.sum(self.area_strip[self.depth > y]) - np.sum(self.area_strip[self.depth <= y]))
            lo, hi = (y, hi) if net > nc else (lo, y)
        y = 0.5 * (lo + hi)
        below, above = self.depth > y, self.depth <= y
        tension = fyd * np.sum(self.area_strip[below] * self.depth[below])
        compression = fyd * np.sum(self.area_strip[above] * self.depth[above])
        x = nc / (fcc * beff)
        return tension - compression - nc * x / 2, y


    def hogging(self, fyd, as_total, fsd, y_rebar):
        """📐 Plastic hogging moment about the slab top: the bars F_s = min(A_s f_sd, A_a f_yd) in tension at `y_rebar`, the plastic axis where the steel compression exceeds the steel tension by F_s."""
        fs = min(as_total * fsd, self.area * fyd)
        lo, hi = self.ys, self.ys + self.h
        for _ in range(80):
            y = 0.5 * (lo + hi)
            net = fyd * (np.sum(self.area_strip[self.depth > y]) - np.sum(self.area_strip[self.depth <= y]))
            lo, hi = (y, hi) if net > fs else (lo, y)
        y = 0.5 * (lo + hi)
        compression = fyd * np.sum(self.area_strip[self.depth > y] * self.depth[self.depth > y])
        tension = fyd * np.sum(self.area_strip[self.depth <= y] * self.depth[self.depth <= y])
        return compression - tension - fs * y_rebar


def plastic_moment(steel, fyd, beff, hc, fcc, nc):
    return steel.sagging(fyd, beff, hc, fcc, nc)


def required_force(steel, fyd, beff, hc, fcc, m_ed, n_full):
    """🎯 The smallest concrete force whose stress-block moment reaches m_ed, bounded by the full connection force."""
    if steel.sagging(fyd, beff, hc, fcc, 0.0) >= m_ed:
        return 0.0
    if steel.sagging(fyd, beff, hc, fcc, n_full) < m_ed:
        return n_full
    lo, hi = 0.0, n_full
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if steel.sagging(fyd, beff, hc, fcc, mid) < m_ed else (lo, mid)
    return hi


def stud_resistance(stud, beam, nr):
    """🔩 P_Rd of a headed stud with `nr` studs per rib: min(P1, P2) / γv times the sheeting reduction (None when out of scope)."""
    d, hsc, fu = stud["diameterM"], stud["heightM"], stud["fUPa"]
    alpha = 1.0 if hsc / d > 4 else 0.2 * (hsc / d + 1)
    p1 = 0.8 * fu * math.pi * d * d / 4 / GAMMA["v"]
    p2 = 0.29 * alpha * d * d * math.sqrt(beam["concreteFCkPa"] * beam["concreteECmPa"]) / GAMMA["v"]
    sheeting = beam["sheeting"]
    hp = sheeting["heightM"]
    if hp <= 1e-9:
        return min(p1, p2)
    g = sheeting["ribWidthM"] / hp * (min(hsc, hp + 0.075) / hp - 1)
    if sheeting["ribsParallelToBeam"]:
        kt = min(max(0.6 * g, 0.0), 1.0)
    elif nr > 2:
        return None
    else:
        thin, welded = sheeting["thicknessM"] <= 1e-3 + 1e-12, d <= 0.020 + 1e-9
        kmax = {(True, 1, True): 0.85, (True, 1, False): 0.75, (True, 2, True): 0.70, (True, 2, False): 0.60, (False, 1, True): 1.0, (False, 1, False): 0.75, (False, 2, True): 0.80, (False, 2, False): 0.60}[(thin, nr, welded)]
        kt = min(max(0.7 / math.sqrt(nr) * g, 0.0), kmax)
    return min(p1, p2) * kt


def support_bars(beam, steel, fyd):
    """🧵 (left, right, cantilever): the force A_s f_sd of the slab bars over the supports of the designed span, at most A_a f_yd; the studs between a support and the span middle carry it too (6.6.2.2), on a cantilever all studs do."""
    support = beam["support"]
    if support == "simplySupported":
        return 0.0, 0.0, False
    span = beam["spanM"]
    width = 2 * min(over_support(beam) / 8, beam["spacingM"] / 2)
    force = min(beam["asHoggingM2PerM"] * width * REBAR_FSK / GAMMA["s"], steel.area * fyd)
    return (force if support in ("interiorSpan", "cantilever") else 0.0), (force if support != "cantilever" else 0.0), support == "cantilever"


def span_capacity(halves, bars):
    """🔩 What the weaker half keeps for the span moment beside the bar force of its support."""
    left, right, cantilever = bars
    return min(halves) if cantilever else max(min(halves[0] - left, halves[1] - right), 0.0)


def continuous_connection(beam, rows, resistance, n_req, halves, bars):
    """🔩 The transfer row (6.6.3.1) and the force per ductile stud (6.6.2) of a span with a hogging moment. The entered studs of the neighbouring span up to its middle anchor the same bars on the other side of the support; without them, and without bars, the row stays open."""
    left, right, cantilever = bars
    bid, span = beam["id"], beam["spanM"]
    inside = [r for r in rows if FAMILIES.in_span(beam, r)]
    if not inside:
        return []
    share = lambda force, held: force / held if held > 0 else math.inf if force > 0 else 0.0
    lo, half = FAMILIES.design_origin(beam), (beam.get("adjacentSpanM") or span) / 2
    near = lambda a, b: sum(resistance(r) for r in rows if not FAMILIES.in_span(beam, r) and a - 1e-6 <= r["xM"] <= b + 1e-6)
    across = [(force, near(a, b)) for force, a, b in ((left, lo - half, lo), (right, lo + span, lo + span + half)) if force > 0]
    unread, own = left + right <= 0, share(left, sum(halves)) if cantilever else max(share(n_req + left, halves[0]), share(n_req + right, halves[1]))
    out = [(f"en1994.6.6.3.1.prd.{bid}", max([own] + [force / held for force, held in across if held > 0]), unread or any(held <= 0 for _, held in across))]
    if all(0.016 - 1e-9 <= r["diameterM"] <= 0.025 + 1e-9 and r["heightM"] >= 4 * r["diameterM"] - 1e-9 for r in inside):
        middle = FAMILIES.design_origin(beam) + span / 2
        flow = (lambda x: np.full(x.shape, left / span)) if cantilever else (lambda x: np.where(x < middle, n_req + left, n_req + right) / (span / 2))
        out.append((f"en1994.6.6.2.perstud.{bid}", FAMILIES.per_stud_utilisation(beam, rows, resistance, flow), unread))
    return out


def beam_checks(doc, beam, annex):
    """🧩 The composite beam utilisations of one beam: simply supported with the shear connection and deflection rows, continuous (end, interior, cantilever) with the resistances at the span and the support."""
    support = beam["support"]
    simple = support == "simplySupported"
    if not simple and (support not in CONTINUOUS.LAYOUTS or any(beam_internals(a, beam) is None for a in beam["actions"])):
        return []
    bid, span, spacing = beam["id"], beam["spanM"], beam["spacingM"]
    steel_in = beam["steel"]
    ys, fy = beam["slabThicknessM"], doc["steelFYPa"]
    fyd, fcc = fy / GAMMA["m0"], 0.85 * beam["concreteFCkPa"] / GAMMA["c"]
    hc = max(ys - beam["sheeting"]["heightM"], 0.04)
    beff = 2 * min(span * EQUIVALENT_SPAN[support] / 8, spacing / 2)
    steel = Steel(steel_in, ys)
    out = [(f"en1994.5.4.1.2.beff.{bid}", 0.0)]
    m_ed, h_ed, v_ed = effects(beam, "composite", "uls")
    m_c = max(m for way in (1, -1) for m in signed_effects(beam, "construction", "uls", way)[:2])
    cls = FAMILIES.section_class(steel_in, fy)
    rows = FAMILIES.beam_studs(doc, beam)
    sizes = {r["id"]: len(g) for g in FAMILIES.station_groups(rows) for r in g}
    resist = {r["id"]: stud_resistance(r, beam, sizes[r["id"]]) for r in rows}
    inside = [r for r in rows if FAMILIES.in_span(beam, r)]
    in_scope = all(resist[r["id"]] is not None for r in inside)
    p_of = lambda r: resist[r["id"]] or 0.0
    halves, bars = FAMILIES.half_resistances(beam, rows, p_of), support_bars(beam, steel, fyd)
    capacity = span_capacity(halves, bars)
    p_rd = capacity if in_scope else None
    n_full = max(min(steel.area * fyd, fcc * beff * hc), 1.0)
    if p_rd is not None and not simple:
        nc = min(capacity, n_full)
        if cls <= 2:
            out.append((f"en1994.6.2.1.3.mrd.{bid}", m_ed / plastic_moment(steel, fyd, beff, hc, fcc, nc)))
        out += continuous_connection(beam, rows, p_of, required_force(steel, fyd, beff, hc, fcc, m_ed, n_full), halves, bars)
    if not simple:
        out += hogging(beam, steel, ys, fyd, spacing, span, h_ed)
        out += tension_stiffening(beam, steel, ys, hc, spacing, span)
        cracked = crack(beam, steel, ys, hc, spacing, span)
        out += [] if cracked is None else [(f"en1994.7.4.crack.{bid}", cracked)]
    if p_rd is not None and simple:
        cap = capacity
        nc = min(cap, n_full)
        if cls <= 2:
            out.append((f"en1994.6.2.1.3.mrd.{bid}", m_ed / plastic_moment(steel, fyd, beff, hc, fcc, nc)))
        n_req = required_force(steel, fyd, beff, hc, fcc, m_ed, n_full)
        if inside:
            out.append((f"en1994.6.6.3.1.prd.{bid}", n_req / cap if cap > 0 else math.inf))
        ductile = bool(inside) and all(0.016 - 1e-9 <= r["diameterM"] <= 0.025 + 1e-9 and r["heightM"] >= 4 * r["diameterM"] - 1e-9 for r in inside)
        if ductile:
            out.append((f"en1994.6.6.2.perstud.{bid}", FAMILIES.per_stud_utilisation(beam, rows, p_of, lambda x: np.full(x.shape, n_req / (span / 2)))))
        degree = functools.partial(ROWS.value, "1-1.connection.min-degree")
        eta_min = 1.0 if not ductile or span > degree("span-limit") else max(1 - degree("reference-strength") * 1e6 / steel_in.get("flangeFy", fy) * (degree("constant") - degree("slope") * span), degree("floor"))
        eta = min(cap / max(min(Steel(steel_in, ys, True).area * fyd, fcc * beff * hc), 1.0), 1.0)
        out.append((f"en1994.6.6.1.2.etamin.{bid}", math.inf if eta <= 0 else max(eta_min / eta, 1.0) if eta < eta_min else eta_min / eta))
    out += families(beam, rows, steel, ys, fy, fyd, fcc, beff, hc, v_ed, h_ed, m_ed, span, support)
    out += patch_loading(doc, beam, annex, steel, ys, fyd, beff, hc, fcc, min(capacity, n_full), m_ed, h_ed)
    m_pla = steel_in["wPlYM3"] * fyd
    out.append((f"en1994.6.2.1.construction.{bid}", m_c / m_pla))
    m_up = max(signed_effects(beam, "composite", "uls", -1)[:2])
    if m_up > 1.0:
        out.append((f"en1994.6.2.1.reversal.{bid}", m_up / min(m_pla, buckling_moment(steel_in, steel, fy, cls, beam["ltbLengthM"]))))
    if doc["structureKind"] == "bridge":
        out.append((f"en1994.2.5.4.1.shear-lag.{bid}", shear_lag(beam, steel, ys, hc, beff, m_ed, h_ed) / fyd))
        if simple:
            out.append((f"en1994.2.lm1.{bid}", load_model_1(beam, annex, steel, ys, fyd, fcc, beff, hc, spacing, span)))
    v_pl = steel_in["aVM2"] * steel_in.get("webFy", fy) / math.sqrt(3) / GAMMA["m0"]
    casting = abs(effects(beam, "construction", "uls")[2]) if beam["construction"] == "unpropped" else 0.0
    out.append((f"en1994.6.2.2.vpl.{bid}", max(abs(v_ed), casting) / v_pl))
    if simple:
        out += deflection(beam, annex, steel, ys, beff, hc, spacing, span)
    return out


def buckling_moment(profile, steel, fy, cls, length):
    """🌀 M_b,Rd of the bare rolled I section with a free compression flange over `length`: M_cr of the uniform moment with warping, chi_LT with alpha 0.21 up to h/b = 2 and 0.34 above (EN 1993-1-1 6.3.2.2)."""
    shear = E_A / 2.6
    i_z = 2 * steel.tf * steel.b ** 3 / 12 + steel.hw * steel.tw ** 3 / 12
    i_t = (2 * steel.b * steel.tf ** 3 + steel.hw * steel.tw ** 3) / 3
    i_w = i_z * (steel.h - steel.tf) ** 2 / 4
    m_cr = math.sqrt(math.pi ** 2 * E_A * i_z / length ** 2 * (shear * i_t + math.pi ** 2 * E_A * i_w / length ** 2))
    w = profile["wPlYM3"] if cls <= 2 else steel.i_y / (steel.h / 2)
    slender = math.sqrt(w * fy / m_cr)
    curve = ROWS.table("1-1.ltb.imperfection")
    phi = 0.5 * (1 + curve["welded" if profile.get("welded") else "rolled"][0 if steel.h / steel.b <= curve["depth-limit"][0] else 1] * (slender - curve["plateau"][0]) + slender ** 2)
    return min(1 / (phi + math.sqrt(max(phi ** 2 - slender ** 2, 0.0))), 1.0) * w * fy


def shear_lag(beam, steel, ys, hc, beff, m_ed, h_ed):
    """🌉 Largest elastic flange stress with the flange outstands reduced for shear lag (EN 1993-1-5 3.2): in the span the bottom flange of the short-term composite section with beta_1, over a support both flanges of the cracked section with beta_2."""
    span, outstand = beam["spanM"], (beam["steel"]["widthM"] - beam["steel"]["twM"]) / 2

    def reduced(beta):
        lost, arm = 2 * (1 - beta) * outstand, (steel.h - steel.tf) / 2
        return steel.area - 2 * lost * steel.tf, steel.i_y - 2 * lost * steel.tf * (arm ** 2 + steel.tf ** 2 / 12)

    def combine(parts):
        area = sum(a for a, _, _ in parts)
        axis = sum(a * y for a, y, _ in parts) / area
        return axis, sum(i + a * (y - axis) ** 2 for a, y, i in parts)

    middle, bottom = ys + steel.h / 2, ys + steel.h
    kappa = outstand / (span * EQUIVALENT_SPAN[beam["support"]])
    beta = 1.0 if kappa <= 0.02 else 1 / (1 + 6.4 * kappa ** 2) if kappa <= 0.7 else 1 / (5.9 * kappa)
    area, inertia = reduced(beta)
    slab = beff * hc / (E_A / beam["concreteECmPa"])
    axis, second = combine([(area, middle, inertia), (slab, hc / 2, slab * hc ** 2 / 12)])
    cast = effects(beam, "construction", "uls") if beam["construction"] == "unpropped" else (0.0, 0.0, 0.0)
    worst = m_ed * (bottom - axis) / second + cast[0] * steel.h / 2 / inertia
    if beam["support"] != "simplySupported":
        le = over_support(beam)
        kappa = outstand / le
        beta = 1.0 if kappa <= 0.02 else 1 / (1 + 6 * (kappa - 1 / (2500 * kappa)) + 1.6 * kappa ** 2) if kappa <= 0.7 else 1 / (8.6 * kappa)
        area, inertia = reduced(beta)
        bars = beam["asHoggingM2PerM"] * 2 * min(le / 8, beam["spacingM"] / 2) * E_S / E_A
        axis, second = combine([(area, middle, inertia), (bars, HOGGING_REBAR_DEPTH, 0.0)])
        worst = max(worst, h_ed * max(bottom - axis, axis - ys) / second + cast[1] * steel.h / 2 / inertia)
    return worst


def families(beam, rows, steel, ys, fy, fyd, fcc, beff, hc, v_ed, h_ed, m_ed, span, support):
    """🧭 The stud spacing, slab longitudinal shear, bending-shear interaction and SLS stress rows of one beam, and the informative class (open for class 4) and stud count."""
    bid, simple = beam["id"], support == "simplySupported"
    out = [(f"en1994.5.5.class.{bid}", 0.0, FAMILIES.section_class(beam["steel"], fy) > 3), (f"en1994.6.6.1.1.layout.{bid}", 0.0)]
    spacing = FAMILIES.stud_spacing(beam, hc, rows)
    if spacing is not None:
        out.append((f"en1994.6.6.5.5.spacing.{bid}", spacing))
    if rows:
        out.append((f"en1994.6.6.5.detailing.{bid}", max([spacing or 0.0] + [FAMILIES.stud_geometry(beam, r) for r in rows])))
    n_full = max(min(steel.area * fyd, fcc * beff * hc), 1.0)
    n_req = required_force(steel, fyd, beff, hc, fcc, m_ed, n_full)
    left, right, cantilever = support_bars(beam, steel, fyd)
    beside = left / span if cantilever else (n_req + max(left, right)) / (span / 2)
    out.append((f"en1994.6.6.6.vlrd.{bid}", FAMILIES.slab_longitudinal_shear(max(n_req / (span * EQUIVALENT_SPAN[support] / 2), beside), hc, beam["concreteFCkPa"], GAMMA["c"], GAMMA["s"], beam["transverseAsM2PerM"]), not simple and left + right <= 0))
    v_pl = beam["steel"]["aVM2"] * beam["steel"].get("webFy", fy) / math.sqrt(3) / GAMMA["m0"]
    uniform = all(abs(a["fKN"]) <= 1.0 for a in beam["actions"])
    if simple and uniform:
        out.append((f"en1994.6.2.2.4.vm-sagging.{bid}", FAMILIES.sagging_interaction(steel, fyd, beff, hc, fcc, m_ed, abs(v_ed), v_pl)))
    if not simple:
        le = over_support(beam)
        as_total = beam["asHoggingM2PerM"] * 2 * min(le / 8, beam["spacingM"] / 2)
        m_v = FAMILIES.reduced_hogging(steel, fyd, as_total, REBAR_FSK / GAMMA["s"], HOGGING_REBAR_DEPTH, FAMILIES.rho(abs(v_ed), v_pl))
        out.append((f"en1994.6.2.2.4.vm.{bid}", abs(h_ed) / m_v))
    if support != "cantilever":
        out.append(stress(beam, steel, ys, beff, hc, fy))
    return out


def stress(beam, steel, ys, beff, hc, fy):
    """🧵 The staged SLS characteristic stress row (7.2.2): permanent actions on the long-term section, the rest short-term, the construction stage on the steel alone when unpropped."""
    n0, nl = E_A / beam["concreteECmPa"], E_A / beam["concreteECmPa"] * (1 + 1.1 * 2.5)
    m_g = sum(beam_internals(a, beam)[0] for a in beam["actions"] if a["kind"] == "permanent" and a["stage"] in ("composite", "any"))
    m_q = max(effects(beam, "composite", "char")[0] - m_g, 0.0)
    m_a = effects(beam, "construction", "char")[0] if beam["construction"] == "unpropped" else 0.0
    m_up = max(signed_effects(beam, "composite", "char", -1)[:2])
    over = 0.0
    if beam["support"] != "simplySupported":
        bars = beam["asHoggingM2PerM"] * 2 * min(over_support(beam) / 8, beam["spacingM"] / 2) * E_S / E_A
        middle = ys + steel.h / 2
        axis = (steel.area * middle + bars * HOGGING_REBAR_DEPTH) / (steel.area + bars)
        second = steel.i_y + steel.area * (middle - axis) ** 2 + bars * (HOGGING_REBAR_DEPTH - axis) ** 2
        cast = effects(beam, "construction", "char")[1] if beam["construction"] == "unpropped" else 0.0
        over = effects(beam, "composite", "char")[1] * max(ys + steel.h - axis, axis - ys) / second + cast * steel.h / 2 / steel.i_y
    return (f"en1994.7.2.2.stress.{beam['id']}", max(over / fy, m_up * steel.h / 2 / steel.i_y / fy, FAMILIES.stress_limit(steel, ys, beff, hc, n0, nl, m_a, m_g, m_q, fy, beam["concreteFCkPa"], lambda *args: transformed(*args))))


def hogging(beam, steel, ys, fyd, spacing, span, h_ed):
    """🪝 The plastic hogging resistance (steel section and the bars of the effective width at the support, equivalent hogging span 0.25 (L + L_adjacent)) against the hogging moment."""
    le = over_support(beam)
    as_total = beam["asHoggingM2PerM"] * 2 * min(le / 8, spacing / 2)
    return [(f"en1994.6.2.1.2.hogging.{beam['id']}", abs(h_ed) / steel.hogging(fyd, as_total, REBAR_FSK / GAMMA["s"], HOGGING_REBAR_DEPTH))]


FCTM_C50 = 0.30
TENSION_STIFFENING_K = 0.4


def fctm(fck_pa):
    """🧱 EN 1992-1-1 Table 3.1: f_ctm = 0.30 f_ck^(2/3) up to C50/60, 2.12 ln(1 + f_cm/10) above (MPa in, Pa out)."""
    c = fck_pa / 1e6
    return (FCTM_C50 * c ** (2 / 3) if c <= 50 else 2.12 * math.log(1 + (c + 8) / 10)) * 1e6


def tension_stiffening(beam, steel, ys, hc, spacing, span):
    """🧵 EN 1994-1-1 7.4.3: the bar stress of the hogging zone sigma_s = sigma_s,0 + Delta sigma_s against 0.8 f_sk. sigma_s,0 = (E_s/E_a) M (y_na - d_r) / I on the cracked steel section with the bars, Delta sigma_s = 0.4 f_ctm / (alpha_st rho_s), alpha_st = A I / (A_a I_a), rho_s = A_s / A_ct with A_ct = b_eff h_c."""
    m_hog = abs(effects(beam, "composite", "char")[1])
    beff_h = 2 * min(over_support(beam) / 8, spacing / 2)
    as_total = beam["asHoggingM2PerM"] * beff_h
    if m_hog <= 1.0 or beam["asHoggingM2PerM"] <= 1e-12:
        return []
    a_a, i_a = steel.area, steel.i_y
    bars = as_total * E_S / E_A
    y_steel = ys + steel.h / 2
    area = a_a + bars
    y_na = (a_a * y_steel + bars * HOGGING_REBAR_DEPTH) / area
    inertia = i_a + a_a * (y_steel - y_na) ** 2 + bars * (HOGGING_REBAR_DEPTH - y_na) ** 2
    sigma_0 = m_hog * E_S / E_A * (y_na - HOGGING_REBAR_DEPTH) / inertia
    rho_s = as_total / max(beff_h * hc, 1e-9)
    delta = TENSION_STIFFENING_K * fctm(beam["concreteFCkPa"]) / ((area * inertia / (a_a * i_a)) * max(rho_s, 1e-12))
    return [(f"en1994.7.4.3.tension-stiffening.{beam['id']}", (sigma_0 + delta) / (ROWS.number("1-1.rebar.stress-share") * REBAR_FSK))]


def transformed(steel, ys, beff, hc, n):
    """📐 Area, neutral axis depth below the slab top and second moment of the steel section plus the concrete block hc / n."""
    ac, ic, ya = beff * hc / n, beff * hc ** 3 / 12 / n, ys + steel.h / 2
    area = steel.area + ac
    y_na = (steel.area * ya + ac * hc / 2) / area
    return y_na, steel.i_y + steel.area * (ya - y_na) ** 2 + ic + ac * (hc / 2 - y_na) ** 2


def deflection(beam, annex, steel, ys, beff, hc, spacing, span):
    """🌊 Construction, permanent, variable and shrinkage deflection of a simply supported beam (7.3.1) against L/250 or L/300."""
    if any(abs(a["fKN"]) > 1.0 for a in beam["actions"]):
        return []
    ecm = beam["concreteECmPa"]
    n0, nl, ns = E_A / ecm, E_A / ecm * (1 + 1.1 * 2.5), E_A / ecm * (1 + 0.55 * 2.5)
    unit = span ** 2 / 8
    m_g = sum(internals(a, span, spacing)[0] for a in beam["actions"] if a["kind"] == "permanent" and a["stage"] in ("composite", "any"))
    m_freq = effects(beam, "composite", "freq")[0]
    g, q = m_g / unit, max(m_freq - m_g, 0.0) / unit
    shape = 5 * span ** 4 / 384 / E_A
    d_perm = shape * g / transformed(steel, ys, beff, hc, nl)[1]
    d_var = shape * q / transformed(steel, ys, beff, hc, n0)[1]
    d_c = 0.0
    if beam["construction"] == "unpropped":
        d_c = shape * (effects(beam, "construction", "char")[0] / unit) / steel.i_y
    y_s, i_s = transformed(steel, ys, beff, hc, ns)
    d_sh = 0.3e-3 * (beff * hc / ns) * max(y_s - hc / 2, 0.0) / i_s * span ** 2 / 8
    moving = {**beam, "actions": [a for a in beam["actions"] if a["kind"] != "permanent"]}
    bars = beam["asHoggingM2PerM"] * 2 * min(span / 8, spacing / 2) * E_S / E_A
    middle = ys + steel.h / 2
    y_cr = (steel.area * middle + bars * HOGGING_REBAR_DEPTH) / (steel.area + bars)
    i_cr = steel.i_y + steel.area * (middle - y_cr) ** 2 + bars * (HOGGING_REBAR_DEPTH - y_cr) ** 2
    d_up = shape * signed_effects(moving, "composite", "freq", -1)[0] / unit / min(i_cr, transformed(steel, ys, beff, hc, n0)[1])
    total, d_var = max(abs(d_c + d_perm + d_var + d_sh), abs(d_c + d_perm - d_up)), max(d_var, d_up)
    return [(f"en1994.7.3.1.deflection.{beam['id']}", total / (span / DIVISOR[annex])), (f"en1994.7.3.1.deflection-variable.{beam['id']}", abs(d_var) / (span / ROWS.number("1-1.deflection.variable-divisor")))]


def _bar_spacing():
    """🧵 The table columns per crack width [mm]: (steel stress [MPa], bar spacing [mm]) without the empty places."""
    rows = ROWS.table("1-1.crack.bar-spacing")
    widths = rows.pop("wk")
    return {width: tuple((float(stress), spacings[i]) for stress, spacings in rows.items() if spacings[i] > 0) for i, width in enumerate(widths)}


BAR_SPACING = _bar_spacing()


def crack(beam, steel, ys, hc, spacing, span):
    """🧵 EN 1994-1-1 7.4 of the hogging zone for w_k of 0.2 mm and more: the bar spacing against EN 1992-1-1 Table 7.3N at the quasi-permanent bar stress (interpolated, 160 MPa and below on the first line), the least reinforcement 0.9 k_c 0.8 f_ctm A_ct / sigma_s (over a support the stress Table 7.1 allows the bar, else f_sk) and the bar stress against 0.8 f_sk; None where the table ends or a smaller width asks for a computed one."""
    m_hog = abs(effects(beam, "composite", "quasi")[1])
    width = next((w for w in BAR_SPACING if beam["wkLimitM"] * 1e3 >= w - 1e-9), None)
    if width is None or m_hog <= 1.0 or beam["asHoggingM2PerM"] <= 1e-12:
        return None
    beff_h = 2 * min(over_support(beam) / 8, spacing / 2)
    bars = beam["asHoggingM2PerM"] * beff_h * E_S / E_A
    y_steel = ys + steel.h / 2
    area = steel.area + bars
    y_na = (steel.area * y_steel + bars * HOGGING_REBAR_DEPTH) / area
    inertia = steel.i_y + steel.area * (y_steel - y_na) ** 2 + bars * (HOGGING_REBAR_DEPTH - y_na) ** 2
    rho_s = beam["asHoggingM2PerM"] / hc
    sigma = m_hog * E_S / E_A * (y_na - HOGGING_REBAR_DEPTH) / inertia + TENSION_STIFFENING_K * fctm(beam["concreteFCkPa"]) / (area * inertia / (steel.area * steel.i_y) * rho_s)
    stress_mpa, column = sigma / 1e6, [row for row in BAR_SPACING[width] if row[1] > 0]
    if stress_mpa > column[-1][0]:
        return None
    allowed = float(np.interp(stress_mpa, *zip(*column))) / 1e3
    z_0 = max(transformed(steel, ys, beff_h, hc, E_A / beam["concreteECmPa"])[0] - hc / 2, 1e-3)
    k_c = min(1 / (1 + hc / (2 * z_0)) + 0.3, 1.0)
    least = 0.9 * k_c * 0.8 * fctm(beam["concreteFCkPa"]) * hc / (REBAR_FSK if beam["support"] == "simplySupported" else min(FAMILIES.stress_after_cracking(beam, fctm(beam["concreteFCkPa"])), REBAR_FSK))
    return max(beam["barSpacingM"] / allowed, least / beam["asHoggingM2PerM"], sigma / (ROWS.number("1-1.rebar.stress-share") * REBAR_FSK))


LANES = {annex: tuple((axle * 1e3, area * 1e3) for axle, area in zip(*(ROWS.table("2.lm1.lanes", annex)[key] for key in ("axle", "area")))) for annex in ("en", "de")}
LANE_WIDTH, TANDEM = ROWS.value("2.lm1.lanes", "width"), 1.2


def load_model_1(beam, annex, steel, ys, fyd, fcc, beff, hc, spacing, span):
    """🌉 EN 1991-2 4.3.2 on a simply supported girder: per notional lane a tandem of two axles 1.2 m apart (the largest moment under the axle a quarter of their distance from midspan) and the lane load, with 1.5 beside the permanent actions, against the full plastic moment and the shear resistance of the web."""
    m_ed, _, v_ed = effects({**beam, "actions": [a for a in beam["actions"] if a["kind"] == "permanent"]}, "composite", "uls")
    lanes = min(max(int(beam["bridgeLanes"]), int(spacing // LANE_WIDTH), 1), 3)
    for axle, area in LANES[annex][:lanes]:
        x = span / 2 - TANDEM / 4
        m_ed += 1.5 * (max(2 * axle * x * x / span, axle * span / 4) + area * LANE_WIDTH * span ** 2 / 8)
        v_ed += 1.5 * (axle * (2 - TANDEM / span) + area * LANE_WIDTH * span / 2)
    full = min(steel.area * fyd, fcc * beff * hc)
    return max(m_ed / plastic_moment(steel, fyd, beff, hc, fcc, full), v_ed / (beam["steel"]["aVM2"] * beam["steel"].get("webFy", fyd * GAMMA["m0"]) / GAMMA["m0"] / math.sqrt(3)))


def concentrated_force(slab, footprint=0.2):
    """🔨 EN 1990 6.10 on every loaded area of a slab: the point forces of one stage closer than the footprint in both directions act together, 1.35 G + 1.5 (Q_lead + sum psi_0 Q) with 1.0 G for relieving and no relieving variable forces, the largest over direction, leading force, area and stage."""
    span, best = slab["spanM"], 0.0
    place = lambda a: (min(a["xM"], span) if a.get("xM", 0.0) > 0.0 else span / 2, a.get("yM", 0.0))
    for stage in ("construction", "composite"):
        forces = [a for a in slab["actions"] if abs(a["fKN"]) > 1.0 and a["kind"] != "fatigue" and a["stage"] in (stage, "any")]
        for anchor in forces:
            near = [a for a in forces if all(abs(p - q) < footprint for p, q in zip(place(a), place(anchor)))]
            for way in (1, -1):
                fixed = sum((GAMMA_G_SUP if way * a["fKN"] > 0 else GAMMA_G_INF) * way * a["fKN"] for a in near if a["kind"] == "permanent")
                best = max(best, largest(fixed, [(source(a), psi(a["kind"], a["category"]), way * a["fKN"]) for a in near if a["kind"] != "permanent"], "uls"))
    return best


def slab_checks(slab):
    """🧱 The slab rows: the design moment and shear of a one metre strip on its layout, a point force on the strip it stands on, and punching. A force without a position counts at mid-span and leaves the rows open where that can be too favourable."""
    support = slab["support"]
    f_ed = concentrated_force(slab)
    if f_ed > 0.0:
        q = SLABS.Slab(slab)
        out = [(f"en1994.9.7.6.punching.{slab['id']}", FAMILIES.punching(slab, f_ed, GAMMA["c"], q.dp, q.ap, q.bo, max(slab["concreteThicknessM"] - slab["sheeting"]["heightM"], 0.04)), bool(unplaced(slab["actions"])) and sum(abs(a["fKN"]) > 1.0 and a["kind"] != "fatigue" for a in slab["actions"]) > 1)]
    else:
        out = []
    strip, upright = ({"spanM": slab["spanM"], "spacingM": 1.0, "support": support, "adjacentSpanM": 0.0, "actions": SLABS.per_metre(slab, way)["actions"]} for way in (False, True))
    if support != "simplySupported" and support not in CONTINUOUS.LAYOUTS or any(beam_internals(a, strip) is None for a in slab["actions"]):
        return out
    down, up = signed_effects(strip, "composite", "uls", 1), signed_effects(strip, "composite", "uls", -1)
    stood = max(signed_effects(upright, "composite", "uls", way)[2] for way in (1, -1))
    char = effects(strip, "composite", "char")
    rows = SLABS.checks(slab, max(down[0], up[1]), max(down[1], up[0]), max(down[2], up[2]), stood) + [(f"en1994.9.8.sls.{slab['id']}", SLABS.serviceability(slab, char[0], char[1]))]
    vague = bool(unplaced(slab["actions"]))
    shear = (".9.7.3.mk.", ".9.7.5.vrd.")
    return out + [(i, u, any(unread) or vague and (support != "simplySupported" or any(part in i for part in shear))) for i, u, *unread in rows]


FATIGUE_DETAIL = {"studWelded": "stud-welded", "shearConnector": "shear-connector", "reinforcement": "reinforcement", "flangeButtWeld": "flange-butt-weld"}
GAMMA_MF = {"en": 1.15, "de": 1.35}


#: 🔁 EN 1994-2 6.8.7.2(2): the sum of the flange and stud utilisations where the flange is in tension; recalled, not compared with the printed standard.
STUD_AND_FLANGE_LIMIT = 1.3


def patch_loading(doc, beam, annex, steel, ys, fyd, beff, hc, fcc, nc, m_ed, h_ed):
    """🧷 EN 1993-1-5 6 and 7.2: the concentrated forces of one direction with their partial factors on the web, a load on one flange (type a) with the restraint spacing as panel length, and their interaction with the worst bending utilisation of the composite section, (0.8 F/F_Rd + M/M_Rd)/1.4. Without a bearing length 100 mm are assumed and the row stays open."""
    forces = [(a["fKN"], GAMMA_G_SUP if a["kind"] == "permanent" else 1.5) for a in beam["actions"] if a["kind"] != "fatigue" and abs(a["fKN"]) > 1e-9]
    force = max((sum(max(way * f, 0.0) * factor for f, factor in forces) for way in (1, -1)), default=0.0)
    if force <= 0:
        return []
    row = ROWS.table("1-1.patch.resistance")
    fy, bearing, entered = doc["steelFYPa"], beam["patchBearingLengthM"], beam["patchBearingLengthM"] > 1e-9
    panel, web = max(beam["ltbLengthM"], steel.hw), steel.tw
    plate, aspect = row["buckling"]
    critical = row["critical"][0] * (plate + aspect * (steel.hw / panel) ** 2) * E_A * web ** 3 / steel.hw
    loaded = lambda stretch: min((bearing if entered else 0.1) + 2 * steel.tf * (1 + math.sqrt(steel.b / web + stretch)), panel)
    slenderness = lambda length: math.sqrt(length * web * fy / critical)
    length = loaded(0.0)
    if slenderness(length) > row["slenderness"][0]:
        length = loaded(row["stretch"][0] * (steel.hw / steel.tf) ** 2)
    gamma = registry()["ndp.en1993.gamma-m1"]["recommended" if annex == "en" else "naDe"]
    resistance = min(row["reduction"][0] / slenderness(length), 1.0) * length * web * fy / gamma
    share = m_ed / plastic_moment(steel, fyd, beff, hc, fcc, nc)
    if beam["support"] != "simplySupported":
        bars = beam["asHoggingM2PerM"] * 2 * min(over_support(beam) / 8, beam["spacingM"] / 2)
        share = max(share, abs(h_ed) / steel.hogging(fyd, bars, REBAR_FSK / GAMMA["s"], HOGGING_REBAR_DEPTH))
    factor, limit = row["interaction"]
    return [(f"en1994.6.4.patch.{beam['id']}", max(force / resistance, (factor * force / resistance + share) / limit), not entered)]


def fatigue_vehicle(doc, beam):
    """🚚 The ranges at 2e6 cycles that do the damage of the crossings of fatigue load model 3, one vehicle wholly on the girder and its lorries as heavy as the vehicle: (steel, thinnest or most loaded stud). Steel at the outer fibre, sagging on the uncracked section and hogging on the cracked one; studs from the elastic shear flow of the uncracked section on their share of the beam."""
    span, spacing, support, ys = beam["spanM"], beam["spacingM"], beam["support"], beam["slabThicknessM"]
    steel, hc = Steel(beam["steel"], ys), max(ys - beam["sheeting"]["heightM"], 0.04)
    lanes = min(max(int(beam["bridgeLanes"]), int(spacing // LANE_WIDTH), 1), 3)
    rows = VEHICLE.crossing(support, span, beam.get("adjacentSpanM") or 0.0)
    beff = 2 * min(span * EQUIVALENT_SPAN[support] / 8, spacing / 2)
    n = E_A / beam["concreteECmPa"]
    axis, inertia = transformed(steel, ys, beff, hc, n)
    outer = lambda y, i: max(ys + steel.h - y, y - ys) / i
    bars = 0.0 if support == "simplySupported" else beam["asHoggingM2PerM"] * 2 * min(over_support(beam) / 8, spacing / 2) * E_S / E_A
    middle = ys + steel.h / 2
    y_cr = (steel.area * middle + bars * HOGGING_REBAR_DEPTH) / (steel.area + bars)
    i_cr = steel.i_y + steel.area * (middle - y_cr) ** 2 + bars * (HOGGING_REBAR_DEPTH - y_cr) ** 2
    sigma = max((high * outer(axis, inertia) - low * outer(y_cr, i_cr)) * VEHICLE.steel_factor(VEHICLE.near_support(support, span, x), span, beam["nCycles"], lanes) for x, low, high, _, _ in rows)
    studs = FAMILIES.beam_studs(doc, beam)
    sizes = {r["id"]: len(g) for g in FAMILIES.station_groups(studs) for r in g}
    origin, per_n = FAMILIES.design_origin(beam), beff * hc / n * abs(axis - hc / 2) / inertia
    xs, ranges = [r[0] for r in rows], [r[4] - r[3] for r in rows]
    force = FAMILIES.stud_forces(beam, studs, lambda r: stud_resistance(r, beam, sizes[r["id"]]) or 0.0, lambda x: per_n * np.interp(x - origin, xs, ranges))
    tau = max((force[r["id"]] / (math.pi / 4 * r["diameterM"] ** 2) for r in studs if r["id"] in force), default=0.0)
    return sigma, tau * VEHICLE.stud_factor(beam["nCycles"], lanes)


def bridge_checks(doc, beam, annex):
    """🌉 EN 1994-2 6.8 of one girder: the entered stress ranges of the fatigue actions against the detail category at N cycles (slope 3 for steel, 8 for the stud, 2e6 reference cycles, gamma_Mf). A range that is not entered comes from the crossing of fatigue load model 3 and is compared at the reference cycles; its factors have no source, so the row is open. The end plate (6.6.5) needs width, height and end zone length together."""
    bid, cycles = beam["id"], max(beam["nCycles"], 1.0)
    entered = lambda key: max((a[key] for a in beam["actions"] if a["kind"] == "fatigue"), default=0.0)
    resistance = lambda row, category: ROWS.value(row, category) * 1e6 * (ROWS.value(row, "cycles") * 1e6 / cycles) ** (1 / ROWS.value(row, "slope")) / GAMMA_MF[annex]
    sigma, tau = entered("deltaSigmaKPa"), entered("deltaTauKPa")
    computed = fatigue_vehicle(doc, beam) if min(sigma, tau) < 1.0 else (0.0, 0.0)
    details, detail, stud_c = "2.fatigue.detail-categories", FATIGUE_DETAIL[doc["fatigueDetail"]], ROWS.value("2.fatigue.stud-curve", "category") * 1e6
    if FAMILIES.beam_studs(doc, beam):
        detail = min(detail, "stud-welded", key=lambda name: ROWS.value(details, name))
    out = [(f"en1994.2.6.8.2.delta-sigma.{bid}", sigma / resistance(details, detail) if sigma >= 1.0 else computed[0] / (ROWS.value(details, detail) * 1e6 / GAMMA_MF[annex]), sigma < 1.0)]
    if beam["nCycles"] < 1.0:
        out.append((f"en1994.input.cycles.{bid}", 2.0))
    if FAMILIES.beam_studs(doc, beam):
        shear = tau / resistance("2.fatigue.stud-curve", "category") if tau >= 1.0 else computed[1] / (stud_c / GAMMA_MF[annex])
        hogging_zone = beam["support"] != "simplySupported"
        out.append((f"en1994.2.6.8.3.stud.{bid}", max(shear, (out[0][1] + shear) / STUD_AND_FLANGE_LIMIT) if hogging_zone else shear, tau < 1.0 or hogging_zone and sigma < 1.0))
    across, studs = beam["studTransverseSpacingM"], FAMILIES.beam_studs(doc, beam)
    if across > 0:
        out.append((f"en1994.2.6.6.5.cross-spacing.{bid}", 4 * max((r["diameterM"] for r in studs if FAMILIES.in_span(beam, r)), default=0.0) / across))
    if partly_entered(beam[key] for key in ("endPlateWidthM", "endPlateHeightM", "endZoneLengthM")):
        out.append((f"en1994.2.6.6.5.end-plate.{bid}", 0.0, True))
    return out


def partly_entered(values):
    """🧩 Whether a group that only counts as a whole has both entered values and zeros."""
    zeros = [abs(value) <= 1e-6 for value in values]
    return any(zeros) and not all(zeros)


def forgotten_checks(doc):
    """🕳️ The open rows for entries of 0 that take a demand away or raise a resistance (EN 1990 6.1: every relevant action enters the design): actions without a value, members without a variable action, unpropped beams without one while the concrete is placed, sheeting and encased I-sections with only some of their dimensions, bars without their axis distance."""
    out, note = [], lambda key, member: out.append((f"en1994.input.{key}.{member['id']}", 0.0, True))
    varies = lambda a: a["kind"] not in ("permanent", "fatigue")
    area = lambda a: a["qAreaPa"] != 0 or abs(a["fKN"]) > 1.0
    end = lambda a: a["nKN"] != 0 or a["mKNm"] != 0
    for member in doc["beams"] + doc["slabs"]:
        for a in member["actions"]:
            loads, ranges = (a["qAreaPa"], a["fKN"]), (a["deltaSigmaKPa"], a["deltaTauKPa"])
            if not any(loads) and (a["kind"] != "fatigue" or not any(ranges)):
                out.append((f"en1994.action.single-source.{member['id']}.{a['id']}", 0.0, True))
        sheeting = member["sheeting"]
        if partly_entered((sheeting["heightM"], sheeting["ribWidthM"], sheeting["thicknessM"])):
            note("sheeting", member)
        if not any(varies(a) and a["stage"] != "construction" and area(a) for a in member["actions"]):
            note("variable", member)
        if member.get("construction") == "unpropped" and not any(varies(a) and a["stage"] in ("construction", "any") and area(a) for a in member["actions"]):
            note("variable-construction", member)
    for col in doc["columns"]:
        leaves = [col[key] for key in ("sectionHeightM", "sectionWidthM", "sectionTwM", "sectionTfM")]
        if col["kind"] != "concreteFilled":
            if partly_entered(leaves):
                note("encased-section", col)
            elif min(leaves) > 1e-6 and col["reinforcementAsM2"] > 0 and abs(col["rebarCoverM"]) <= 1e-6:
                note("rebar-cover", col)
        out.extend((f"en1994.input.action.{a['id']}.{col['id']}", 0.0, True) for a in col["actions"] if not end(a))
        acting = [a for a in col["actions"] if a["stage"] != "construction" and a["kind"] != "fatigue" and end(a)]
        if acting and not any(varies(a) for a in acting):
            note("variable", col)
    return out


def plate_limits(steel):
    """📏️ Area, plastic modulus, second moment and shear area of the three plates of an I section, summed over rectangles (width, bottom, top) from the mid-depth, and of the four fillets of the entered root radius, summed over strips of the quarter circle's complement."""
    h, b, tw, tf, r = steel["heightM"], steel["widthM"], steel["twM"], steel["tfM"], steel.get("rM", 0.0)
    web = max(h / 2 - tf, 0.0)
    plates = [(b, h / 2 - tf, h / 2), (b, -h / 2, tf - h / 2), (tw, 0.0, web), (tw, -web, 0.0)]
    total = lambda power: sum(w * abs(top ** power - bottom ** power) / power for w, bottom, top in plates)
    down = (np.arange(400) + 0.5) * r / 400
    fillet = 4 * (r - np.sqrt(np.maximum(r * r - (r - down) ** 2, 0.0))) * r / 400
    lever = max(web - float(np.sum(fillet * down) / np.sum(fillet)), 0.0) if r > 0 else 0.0
    rounded = lambda power: float(np.sum(fillet)) * lever ** (power - 1)
    return {"aM2": total(1) + rounded(1), "wPlYM3": total(2) + rounded(2), "iYM4": total(3) + rounded(3), "aVM2": h * tw + 2 * r * tf}


def catalogue_name(steel):
    """🏷️ The designation without spaces in capitals if it is one of the HEB rows, else None."""
    name = "".join(steel["designation"].split()).upper()
    return name if name in CATALOGUE else None


def overruled(steel):
    """⚖️ The entries that contradict the section, as ratio of the larger to the smaller value: beside an HEB name every leaf unlike the table, otherwise the section values more than 1 % above plates and fillets."""
    name = catalogue_name(steel)
    if name:
        row = CATALOGUE[name]
        return {leaf: max(steel.get(leaf, 0.0), value) / max(min(steel.get(leaf, 0.0), value), 1e-12) for leaf, value in row.items() if abs(steel.get(leaf, 0.0) - value) > 1e-9 * value}
    return {leaf: steel[leaf] / value for leaf, value in plate_limits(steel).items() if value > 0 and steel[leaf] > 1.01 * value}


def governing_section(steel):
    """🧮️ The section with the smaller of all contradicting values; a radius that is not entered follows from an area up to 10 % above the plates and is marked."""
    name = catalogue_name(steel)
    if name:
        row = CATALOGUE[name]
        least = {**steel, **{leaf: min(steel.get(leaf, 0.0), value) for leaf, value in row.items()}}
        if all(least[leaf] == value for leaf, value in row.items()):
            return least
        steel = {**least, "welded": True}
    else:
        steel = {**steel, "welded": True}
    limits = plate_limits(steel)
    entered = steel.get("rM", 0.0)
    implied = FAMILIES.root_radius(steel, steel["aM2"], entered) if steel["aM2"] <= 1.1 * limits["aM2"] else entered
    return {**steel, **{leaf: min(steel[leaf], limit) for leaf, limit in limits.items()}, "rM": implied, "impliedRadius": entered <= 0}


YIELD = {235: 215, 275: 255, 355: 335, 420: 390, 440: 410, 460: 430}
"""📖️ f_y [N/mm2] up to 40 mm and above 40 up to 80 mm: EN 1993-1-1 Table 3.1 for S235, S275, S355 and S450; S420 and S460 are recalled."""


def thick_yield(entered):
    """📉️ The yield strength of a plate above 40 mm: a value of the thick column stands, any other entry takes the row of the weakest grade that reaches it."""
    mega = entered / 1e6
    if any(abs(mega - thick) < 1e-3 for thick in YIELD.values()):
        return entered
    grade = next((thin for thin in sorted(YIELD) if thin >= mega - 1e-3), None)
    return min(entered, YIELD[grade] * 1e6) if grade else entered * 430 / 460


def thin_yield(used, thickest, plate):
    """📈️ The strength of the grade for a plate up to 40 mm beside a thicker one."""
    if thickest <= 0.04 + 1e-9 or plate > 0.04 + 1e-9:
        return used
    return next((thin * 1e6 for thin, thick in YIELD.items() if abs(used / 1e6 - thick) < 1e-3), used)


def thickest_wall(col):
    """📏️ The thickest steel plate of a column: flange or web of an entered I section, else the wall."""
    leaves = [col.get(key, 0.0) for key in ("sectionHeightM", "sectionWidthM", "sectionTwM", "sectionTfM")]
    return max(leaves[2:]) if col["kind"] != "concreteFilled" and min(leaves) > 1e-6 else col["wallThicknessM"]


def plate_strengths(steel, entered):
    """📉️ The section with the strength its resistances use and those behind the limits of flange and web."""
    thickest = max(steel["tfM"], steel["twM"])
    used = thick_yield(entered) if thickest > 0.04 + 1e-9 else entered
    return {**steel, "usedFy": used, "flangeFy": thin_yield(used, thickest, steel["tfM"]), "webFy": thin_yield(used, thickest, steel["twM"])}


def column_strength(col):
    """📉️ The column with the strength of its thickest plate and the one behind the limit of its slender plate."""
    thickest = thickest_wall(col)
    if thickest <= 0.04 + 1e-9:
        return col
    used = thick_yield(col["steelFYPa"])
    flange = col["sectionTfM"] if thickest != col["wallThicknessM"] and col["kind"] != "concreteFilled" else thickest
    return {**col, "steelFYPa": used, "plateFy": thin_yield(used, thickest, flange)}


def strength_row(member, thickness, entered):
    """📉️ The notice of an entered strength that does not hold for the thickness: a warning up to 80 mm, open above."""
    if thickness > 0.08 + 1e-9:
        return [(f"en1994.input.strength.{member['id']}", 0.0, True)]
    used = thick_yield(entered) if thickness > 0.04 + 1e-9 else entered
    return [(f"en1994.input.strength.{member['id']}", entered / used)] if used < entered else []


def input_checks(doc):
    """📥️ The failing input rows of a snapshot: entered permanent load below the own weight of beam or slab (steel 78.5 and concrete 25 kN/m3), a dimension that is not positive, column actions outside every combination and columns without a demand."""
    out, loaded = [], lambda a: abs(a["nKN"]) > 0 or abs(a["mKNm"]) > 0

    schema = json.loads((pathlib.Path(__file__).resolve().parents[2] / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"))

    def violated(definition, member):
        rules = ((leaf, rule, member.get(leaf)) for leaf, rule in schema["$defs"][definition]["properties"].items() if rule.get("type") == "number")
        return [(f"en1994.input.dimension.{leaf}.{member['id']}", 2.0) for leaf, rule, value in rules if value is not None and (value < rule.get("minimum", value) or value <= rule.get("exclusiveMinimum", value - 1) or value > rule.get("maximum", value))]

    def own_weight(member, stage, own, area):
        entered = sum(a["qAreaPa"] or a["fKN"] / area for a in member["actions"] if a["kind"] == "permanent" and a["stage"] in (stage, "any"))
        if entered < 0.98 * own:
            out.append((f"en1994.input.own-weight.{stage}.{member['id']}", own / entered if entered > 0 else 2.0))

    def concrete(sheeting, thickness, stretch):
        return 25e3 * (max(thickness - sheeting["heightM"], 0.04) + sheeting["heightM"] * min(stretch * min(sheeting["ribWidthM"] / 0.25, 1.0), 1.0)) + 78.5e3 * 1.2 * sheeting["thicknessM"]

    for beam in doc["beams"]:
        out += violated("CompositeBeam", beam)
        solid_steel = 2 * beam["steel"]["tfM"] >= beam["steel"]["heightM"] > 0 < beam["steel"]["tfM"]
        out += [(f"en1994.input.plates.{beam['id']}", 2.0)] if solid_steel else [(f"en1994.input.section.{leaf}.{beam['id']}", value) for leaf, value in overruled(beam["steel"]).items()]
        section = governing_section(beam["steel"])
        out += strength_row(beam, max(section["tfM"], section["twM"]), doc["steelFYPa"])
        if beam["spanM"] > 0 and beam["spacingM"] > 0:
            solid = beam["sheeting"]["heightM"] <= 1e-9
            own = concrete({**beam["sheeting"], "thicknessM": 0.0} if solid else beam["sheeting"], beam["slabThicknessM"], 1.0) + 78.5e3 * Steel(section, 0.0).area / beam["spacingM"]
            for stage in ("composite",) + (("construction",) if beam["construction"] == "unpropped" else ()):
                own_weight(beam, stage, own, beam["spanM"] * beam["spacingM"])
    for slab in doc["slabs"]:
        out += violated("CompositeSlab", slab)
        if slab["spanM"] > 0:
            own_weight(slab, "composite", concrete(slab["sheeting"], slab["concreteThicknessM"], 1.25 if slab["sheeting"]["profile"] == "reEntrant" else 1.0), slab["spanM"])
    for col in doc["columns"]:
        counts = lambda a: a["stage"] != "construction" and a["kind"] != "fatigue"
        out += violated("CompositeColumn", col)
        out += strength_row(col, thickest_wall(col), col["steelFYPa"])
        out += [(f"en1994.input.unused.{a['id']}.{col['id']}", 2.0) for a in col["actions"] if loaded(a) and not counts(a)]
        if not any(loaded(a) and counts(a) for a in col["actions"]):
            out.append((f"en1994.input.actions.{col['id']}", 2.0))
    return out


def verified(row, annex):
    """✅️ Whether the registry row `row` is verified for the annex (`en`, `de`) of the document."""
    entry = registry()[row]
    return entry.get("annexStatus", {}).get({"en": "en", "de": "naDe"}[annex], entry)["status"] == "verified"


PLASTIC = ("5.4.2.3.cracked", "6.2.1.3.linear", "6.2.1.4.mkappa", "6.2.1.2.hogging", "6.2.1.construction", "6.2.2.4.vm-sagging", "6.2.2.4.vm", "6.6.3.1.prd", "6.6.2.perstud", "6.6.1.2.etamin", "6.6.6.vlrd", "2.lm1")
FULL_SECTION = ("6.2.1.3.mrd", "6.2.1.reversal", "6.4.ltb", "7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable", "7.4.crack", "7.4.3.tension-stiffening", "2.5.4.1.shear-lag")
WEB_SHEAR = ("6.2.2.vpl", "6.2.2.4.vm-sagging", "6.2.2.4.vm", "2.lm1")
STUDS = ("6.2.1.3.mrd", "6.2.1.3.linear", "6.6.3.1.prd", "6.6.2.perstud", "6.6.1.2.etamin", "2.6.8.3.stud")


SUPPORT = ("5.4.2.3.cracked", "6.2.1.2.hogging", "6.2.1.construction", "6.2.1.reversal", "6.4.ltb", "7.3.1.deflection", "7.3.1.deflection-variable", "7.4.crack", "7.4.3.tension-stiffening", "2.5.4.1.shear-lag")


def over_support(beam):
    """📏 L_e over the support beside the designed span: a quarter of both spans, for a cantilever at most twice its length (Figure 5.1, recalled)."""
    span = beam["spanM"]
    le = (span + (beam.get("adjacentSpanM") or span)) / 4
    return min(le, 2 * span) if beam["support"] == "cantilever" else le


def unplaced(actions):
    """📍 The concentrated forces without a position; mid-span can be too favourable for shear and at supports."""
    return [a for a in actions if a["kind"] != "fatigue" and abs(a["fKN"]) > 1.0 and not a["qAreaPa"] and a.get("xM", 0.0) <= 0]


def connection_degree(doc, beam):
    """🔗 The stud resistance of the weaker half of the span over the concrete force of full connection, at most 1."""
    rows = FAMILIES.beam_studs(doc, beam)
    sizes = {r["id"]: len(g) for g in FAMILIES.station_groups(rows) for r in g}
    halves = FAMILIES.half_resistances(beam, rows, lambda r: stud_resistance(r, beam, sizes[r["id"]]) or 0.0)
    capacity = span_capacity(halves, support_bars(beam, Steel(beam["steel"], beam["slabThicknessM"]), doc["steelFYPa"] / GAMMA["m0"]))
    steel, hc = Steel(beam["steel"], beam["slabThicknessM"], True), max(beam["slabThicknessM"] - beam["sheeting"]["heightM"], 0.04)
    beff = 2 * min(beam["spanM"] * EQUIVALENT_SPAN[beam["support"]] / 8, beam["spacingM"] / 2)
    return min(capacity / max(min(steel.area * doc["steelFYPa"] / GAMMA["m0"], 0.85 * beam["concreteFCkPa"] / GAMMA["c"] * beff * hc), 1.0), 1.0)


def beyond_model(doc, beam):
    """🚧 The row families of one beam that rest on something the model does not cover, so they may fail but never pass: materials outside C20/25 to C60/75 and S235 to S460 (3.1) or studs above 500 MPa (6.6.3.1), local buckling of class 3 and 4 sections (5.5), a web beyond 72 eps / 1.2 (6.2.2.3), full connection assumed without it, slip below half connection, and a cracked length outside the 15 % rule (5.4.2.3)."""
    held, fy = set(), doc["steelFYPa"]
    if not (20e6 - 1 <= beam["concreteFCkPa"] <= 60e6 + 1 and 235e6 - 1 <= thin_yield(fy, max(beam["steel"]["tfM"], beam["steel"]["twM"]), 0.0) <= 460e6 + 1):
        held.update(PLASTIC, FULL_SECTION, WEB_SHEAR, STUDS)
    if any(r["fUPa"] > ROWS.number("1-1.materials.stud-fu-max") * 1e6 + 1 for r in FAMILIES.beam_studs(doc, beam)):
        held.update(STUDS)
    if max(beam["steel"]["tfM"], beam["steel"]["twM"]) > 0.08 + 1e-9:
        held.update(PLASTIC, FULL_SECTION, WEB_SHEAR, ("6.4.patch",))
    section = FAMILIES.section_class(beam["steel"], fy)
    hp, b0 = beam["sheeting"]["heightM"], beam["sheeting"]["ribWidthM"]
    if hp > 1e-9 and not beam["sheeting"]["ribsParallelToBeam"] and (hp > 0.085 + 1e-9 or b0 < hp - 1e-9):
        held.update(STUDS)
    if fy > 355.1e6:
        whole, slab = Steel(beam["steel"], beam["slabThicknessM"]), beam["slabThicknessM"]
        _, axis = whole.block(fy / GAMMA["m0"], 2 * min(beam["spanM"] * EQUIVALENT_SPAN[beam["support"]] / 8, beam["spacingM"] / 2), max(slab - hp, 0.04), 0.85 * beam["concreteFCkPa"] / GAMMA["c"], math.inf)
        if axis / (slab + whole.h) > HIGH_GRADE_AXIS[1]:
            held.update(("5.4.2.3.cracked", "6.2.1.3.mrd", "6.2.1.3.linear", "6.2.2.4.vm-sagging", "6.6.3.1.prd", "2.lm1"))
    if beam["support"] != "simplySupported" and section <= 2 and FAMILIES.web_over_support(beam, fy, max(support_bars(beam, Steel(beam["steel"], beam["slabThicknessM"]), fy)[:2])) > 2:
        held.update(("5.4.2.3.cracked", "6.2.1.2.hogging", "6.2.2.4.vm", "6.4.ltb", "6.4.patch"))
    if hp > 1e-9 and not beam["sheeting"]["ribsParallelToBeam"] and any(r["diameterM"] <= 0.02 + 1e-9 and 0.7 * b0 / hp * (min(r["heightM"], hp + 0.075) / hp - 1) > (0.75 if beam["sheeting"]["thicknessM"] <= 1e-3 + 1e-12 else 0.75) for r in FAMILIES.beam_studs(doc, beam)):
        held.update(STUDS)
    held.update(PLASTIC if section == 3 else PLASTIC + FULL_SECTION if section == 4 else ())
    web = ROWS.table("1-1.shear-buckling.eta")
    if (beam["steel"]["heightM"] - 2 * beam["steel"]["tfM"]) / beam["steel"]["twM"] > web["slenderness"][0] / web["eta"][0 if fy <= web["strength-limit"][0] * 1e6 else 1] * math.sqrt(235e6 / beam["steel"].get("webFy", fy)):
        held.update(WEB_SHEAR)
    degree = connection_degree(doc, beam)
    if degree < 1 - 1e-9:
        held.update(("5.4.2.3.cracked", "6.2.1.4.mkappa", "6.2.2.4.vm-sagging", "2.lm1"))
    if degree < 0.5:
        held.update(("7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable"))
    if beam["steel"].get("impliedRadius", beam["steel"].get("rM", 0.0) <= 0):
        sharp = FAMILIES.section_class({**beam["steel"], "aM2": 0.0, "rM": 0.0}, fy)
        held.update(PLASTIC + FULL_SECTION if sharp > max(section, 3) else PLASTIC if sharp == 3 > section else ())
    if unplaced(beam["actions"]):
        held.update(WEB_SHEAR if beam["support"] == "simplySupported" else WEB_SHEAR + SUPPORT)
    if max(int(beam["bridgeLanes"]), int(beam["spacingM"] // LANE_WIDTH)) > 3:
        held.add("2.lm1")
    if beam["support"] != "simplySupported":
        held.add("2.lm1")
        spans = sorted((beam["spanM"], beam.get("adjacentSpanM") or beam["spanM"]))
        if beam["support"] == "cantilever" or spans[0] < 0.6 * spans[1] or abs(beam.get("crackedLengthFraction", 0.0) - 0.15) > 1e-3:
            held.update(("5.4.2.3.cracked", "7.3.1.deflection", "7.3.1.deflection-variable"))
    return held


INFORMATIVE = (".beff.", ".class.", ".layout.")
OWN_ROWS = {
    "tension-stiffening": ("2.rebar-fatigue-range", "1-1.rebar.stress-share"), "etamin": ("1-1.connection.min-degree",), "vpl": ("1-1.shear-buckling.eta",), "reversal": ("1-1.ltb.imperfection",), "spacing": ("1-1.stud.max-spacing",),
    "deflection-variable": ("1-1.deflection.variable-divisor",), "punching": ("1-1.slab.punching",), "delta-sigma": ("2.fatigue.detail-categories",), "6.8.3.stud": ("2.fatigue.stud-curve",), "7.4.crack": ("1-1.crack.bar-spacing", "1-1.rebar.stress-share"), "2.lm1": ("2.lm1.lanes",), "9.8.sls": ("1-1.slab.min-thickness", "1-1.slab.min-top-reinforcement"), "1-2.slab.insulation": ("1-2.slab.insulation-thickness",),
}
CATALOGUE = {
    "HEB300": {"heightM": 0.3, "widthM": 0.3, "twM": 0.011, "tfM": 0.019, "aM2": 0.0149, "wPlYM3": 0.001867, "iYM4": 0.0002517, "aVM2": 0.0045, "rM": 0.027},
    "HEB320": {"heightM": 0.32, "widthM": 0.3, "twM": 0.0115, "tfM": 0.0205, "aM2": 0.0161, "wPlYM3": 0.002129, "iYM4": 0.0003082, "aVM2": 0.0049, "rM": 0.027},
    "HEB340": {"heightM": 0.34, "widthM": 0.3, "twM": 0.012, "tfM": 0.0215, "aM2": 0.0171, "wPlYM3": 0.002402, "iYM4": 0.0003666, "aVM2": 0.0052, "rM": 0.027},
    "HEB360": {"heightM": 0.36, "widthM": 0.3, "twM": 0.0125, "tfM": 0.0225, "aM2": 0.018, "wPlYM3": 0.002682, "iYM4": 0.0004319, "aVM2": 0.0055, "rM": 0.027},
    "HEB400": {"heightM": 0.4, "widthM": 0.3, "twM": 0.0135, "tfM": 0.024, "aM2": 0.0198, "wPlYM3": 0.003231, "iYM4": 0.0005768, "aVM2": 0.0061, "rM": 0.027},
    "HEB450": {"heightM": 0.45, "widthM": 0.3, "twM": 0.014, "tfM": 0.026, "aM2": 0.0218, "wPlYM3": 0.003898, "iYM4": 0.0007986, "aVM2": 0.0068, "rM": 0.027},
    "HEB500": {"heightM": 0.5, "widthM": 0.3, "twM": 0.0145, "tfM": 0.028, "aM2": 0.0239, "wPlYM3": 0.004715, "iYM4": 0.001072, "aVM2": 0.0075, "rM": 0.027},
    "HEB550": {"heightM": 0.55, "widthM": 0.3, "twM": 0.015, "tfM": 0.029, "aM2": 0.0254, "wPlYM3": 0.005453, "iYM4": 0.001366, "aVM2": 0.0081, "rM": 0.027},
    "HEB600": {"heightM": 0.6, "widthM": 0.3, "twM": 0.0155, "tfM": 0.03, "aM2": 0.027, "wPlYM3": 0.006285, "iYM4": 0.00171, "aVM2": 0.0087, "rM": 0.027},
    "HEB650": {"heightM": 0.65, "widthM": 0.3, "twM": 0.016, "tfM": 0.031, "aM2": 0.0286, "wPlYM3": 0.007199, "iYM4": 0.002112, "aVM2": 0.0094, "rM": 0.027},
    "HEB700": {"heightM": 0.7, "widthM": 0.3, "twM": 0.017, "tfM": 0.032, "aM2": 0.0306, "wPlYM3": 0.008217, "iYM4": 0.002569, "aVM2": 0.0102, "rM": 0.027},
}


def verdict(check, utilisation, annex, unread=False):
    """⚖️ Status of a row: `unread` leaves a row that holds open, because an entry of 0 is missing from it or the model does not cover it; `info` for a derived value without a limit in the standard; above the limit `warning` for a section value the dimensions overrule, and `fail` for every other; a pass or a warning whose partial factors or own constants are unverified for the annex is `unverifiedBasis`, a fail stays a fail."""
    if ".input.section." in check or ".input.strength." in check:
        return "unverifiedBasis" if unread else "warning"
    if any(family in check for family in INFORMATIVE):
        return "unverifiedBasis" if unread else "info"
    status = "pass" if utilisation <= 1.0 + 1e-9 else "fail"
    if unread and status != "fail":
        return "unverifiedBasis"
    cites = PARTIAL_FACTORS + tuple(f"ndp.en1994.{row}" for family, rows in OWN_ROWS.items() if f".{family}." in check for row in rows)
    return status if status == "fail" or all(verified(row, annex) for row in cites) else "unverifiedBasis"


def unproven(doc, failing):
    """📍 The ids of `failing` whose member carries a concentrated force without a position and that hold with it at one of 40 positions along the span: mid-span is not the most favourable place for them, so the failure is not proven."""
    members = [(kind, member) for kind in ("beams", "slabs") for member in doc[kind] if unplaced(member["actions"]) and any(i.endswith("." + member["id"]) for i in failing)]
    found = set()
    for kind, member in members:
        for share in np.linspace(0.02, 0.98, 40):
            missing = [id(a) for a in unplaced(member["actions"])]
            moved = {**member, "actions": [{**a, "xM": float(share) * member["spanM"]} if id(a) in missing else a for a in member["actions"]]}
            alone = {**doc, "beams": [], "columns": [], "slabs": [], kind: [moved]}
            found.update(row["id"] for row in evaluate(alone)["checks"] if row["id"] in failing and row["status"] != "fail")
    return found


def evaluate(doc):
    """🚦️ The check rows of every composite beam, column and slab of a snapshot."""
    annex, entered = doc["annex"].lower(), doc
    doc = {**doc, "beams": [{**beam, "steel": plate_strengths(governing_section(beam["steel"]), doc["steelFYPa"])} for beam in doc["beams"]], "columns": [column_strength(col) for col in doc["columns"]]}
    own = lambda beam: {**doc, "steelFYPa": beam["steel"]["usedFy"]}
    rows = [row for beam in doc["beams"] for row in beam_checks(own(beam), beam, annex)]
    if doc["structureKind"] == "bridge":
        rows += [row for beam in doc["beams"] for row in bridge_checks(own(beam), beam, annex)]
    held = {f"en1994.{family}.{beam['id']}" for beam in doc["beams"] if beam["spanM"] > 0 and beam["spacingM"] > 0 for family in beyond_model(own(beam), beam)}
    rows = [(i, u, any(unread) or i in held) for i, u, *unread in rows]
    rows += [row for col in doc["columns"] for row in COLUMNS.checks(doc, col)]
    rows += [row for slab in doc["slabs"] for row in slab_checks(slab)]
    hollow = {col["id"]: COLUMNS.hollow_fire(doc, col) for col in doc["columns"] if col["kind"] == "concreteFilled" and doc["fireRating"] in COLUMNS.TABLE_4_7}
    rows += [(f"en1994.1-2.4.2.table-column.{name}", value or 0.0, True) for name, value in hollow.items()]
    if doc["fireRating"] in SLABS.INSULATION:
        rows += [(f"en1994.1-2.slab.insulation.{slab['id']}", SLABS.insulation(slab, doc["fireRating"])) for slab in doc["slabs"]]
    rows += input_checks(entered) + forgotten_checks(entered)
    checks = [{"id": i, "utilization": u, "status": verdict(i, u, annex, *unread)} for i, u, *unread in rows]
    loose = unproven(entered, {row["id"] for row in checks if row["status"] == "fail"})
    return {"checks": [{**row, "status": "unverifiedBasis"} if row["id"] in loose else row for row in checks]}


def root_radius(h, b, tf, tw, area):
    """🔘 The root radius implied by a rolled section area: the two flanges, the web and (4 - pi) r^2 of the four fillets."""
    return math.sqrt(max(area - 2 * b * tf - (h - 2 * tf) * tw, 0.0) / (4 - math.pi))


def flange_outstand_ratio(b, tw, tf, r):
    """📏 c / t_f of an I flange outstand with c = (b - t_w) / 2 - r (EN 1993-1-1 Table 5.2)."""
    return ((b - tw) / 2 - r) / tf


def combination_vectors():
    """🧮️ The shared EN 1990 combination vectors through `largest` (both extremes and utilisations of every effect) and through the column combinations (interactions); accidental and seismic situations have no action kind in EN 1994. Returns the number of compared values."""
    root = next(folder for folder in pathlib.Path(__file__).resolve().parents if folder.name == "📕️norm")
    document = json.loads((root / "📇️registry" / "🧮️combination-vectors" / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
    modes = {"fundamental": "uls", "equilibrium": "uls", "characteristic": "char", "frequent": "freq", "quasiPermanent": "quasi"}
    kinds = {"dead": ("permanent", "self"), "office": ("imposed", "B"), "wind": ("wind", "wind")}
    count = {"extremes": 0, "utilisations": 0, "interactions": 0}

    def agree(kind, value, hand, *where):
        assert abs(value - hand) <= 1e-9 * max(abs(hand), 1.0), (*where, value, hand)
        count[kind] += 1

    for case in document["cases"]:
        for expected in case["situations"]:
            name = expected["situation"]
            if name not in modes:
                continue
            factors = document["factors"].get(name, {"permanentSup": 1.0, "permanentInf": 1.0})
            for effect in case["effects"]:
                shares, extremes = effect["characteristic"], {}
                for side, way in (("max", 1), ("min", -1)):
                    owners = {}
                    for load in (row for row in case["loads"] if row["class"] == "permanent"):
                        owner = load["id"] if name == "equilibrium" else load["source"]
                        owners[owner] = owners.get(owner, 0.0) + way * shares[load["id"]]
                    fixed = sum(factors["permanentSup" if g > 0 else "permanentInf"] * g for g in owners.values())
                    extremes[side] = way * largest(fixed, [(row["source"], row["psi"], way * shares[row["id"]]) for row in case["loads"] if row["class"] == "variable"], modes[name])
                    agree("extremes", extremes[side], expected["effects"][effect["id"]][side]["value"], case["id"], name, effect["id"], side)
                if effect["id"] in expected["resistances"]:
                    limit = expected["resistances"][effect["id"]]
                    agree("utilisations", max(extremes["max"] / limit["positive"], -extremes["min"] / limit["negative"]), expected["utilisations"][effect["id"]], case["id"], name, effect["id"])
            if name == "fundamental" and case["interactions"]:
                rows = [dict(zip(("kind", "category"), kinds[load["source"]]), stage="composite", nKN=case["effects"][0]["characteristic"][load["id"]], mKNm=case["effects"][1]["characteristic"][load["id"]]) for load in case["loads"]]
                for item in case["interactions"]:
                    value = max(item["weights"]["N-base"] * n + item["weights"]["M-base"] * m for n, m, _ in COLUMNS.combinations({"actions": rows}))
                    agree("interactions", value, expected["interactions"][item["id"]]["value"], case["id"], item["id"])
    return count


def name_promises():
    """🏷️ The numbers of `-pass` and `-fail` documents that keep the promise of their name: no failing check, or a failing check at a member of the kind the name starts with."""
    root = next(parent for parent in pathlib.Path(__file__).resolve().parents if (parent / "🧪️tests").is_dir()) / "🧪️tests" / "🧫️fixtures" / "📄️oracle-documents"
    kinds, counts = {"beam": "beams", "bridge": "beams", "column": "columns", "slab": "slabs"}, {"pass": 0, "fail": 0}
    for folder in sorted(root.iterdir()):
        promise = folder.name.rsplit("-", 1)[-1]
        if promise not in counts:
            continue
        doc = json.loads((folder / "🔣️.json").read_text(encoding="utf8"))
        failing = [c["id"] for c in evaluate(doc)["checks"] if c["status"] == "fail"]
        members = tuple("." + row["id"] for row in doc[kinds[folder.name.split("-")[0]]])
        assert not failing if promise == "pass" else any(i.endswith(members) for i in failing), (folder.name, failing)
        counts[promise] += 1
    assert all(counts.values()), counts
    return counts


def self_check():
    """🧪 The steel-only plastic moment of the strip integration against the plastic modulus of a sectionproperties I section."""
    assert abs(TENSION_STIFFENING_K * fctm(30e6) / (8 * 0.015) - 9654893.85) < 5.0
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import i_section

    steel = Steel({"heightM": 0.3, "widthM": 0.3, "tfM": 0.019, "twM": 0.011, "aM2": 2 * 0.3 * 0.019 + 0.262 * 0.011, "iYM4": 0.0}, 0.14)
    ours = steel.sagging(355e6, 1.0, 0.1, 1e7, 0.0) / 355e6
    geometry = i_section(d=300.0, b=300.0, t_f=19.0, t_w=11.0, r=0.0, n_r=1)
    geometry.create_mesh(mesh_sizes=[20.0])
    section = Section(geometry)
    section.calculate_geometric_properties()
    section.calculate_plastic_properties()
    theirs = section.get_s()[0] * 1e-9
    assert abs(ours - theirs) <= 5e-3 * theirs, (ours, theirs)
    rolled = i_section(d=300.0, b=300.0, t_f=19.0, t_w=11.0, r=27.0, n_r=16)
    rolled.create_mesh(mesh_sizes=[20.0])
    rolled_section = Section(rolled)
    rolled_section.calculate_geometric_properties()
    radius = root_radius(300.0, 300.0, 19.0, 11.0, rolled_section.get_area())
    assert abs(radius - 27.0) <= 2e-2 * 27.0, radius
    ratio = flange_outstand_ratio(300.0, 11.0, 19.0, 27.0)
    assert abs(ratio - 117.5 / 19.0) <= 1e-12 and ratio <= 9.0 * math.sqrt(235.0 / 355.0), ratio
    print(json.dumps({"wPl": ours, "sectionproperties": theirs, "rootRadiusMm": radius, "combinationVectors": combination_vectors(), "flangeOutstandRatio": ratio, "column": COLUMNS.self_check(), "studs": FAMILIES.stud_self_check(), "families": FAMILIES.self_check(Steel, transformed), "names": name_promises()}))


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        self_check()
    else:
        paths = [a for a in sys.argv[1:] if not a.startswith("--")]
        print(json.dumps(evaluate(json.load(open(paths[0], encoding="utf8") if paths else sys.stdin))))
