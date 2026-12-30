"""🚦️ Independent EN 1993 document oracle: a committed snapshot (JSON on stdin or a path) to the utilisation of member resistance, flexural and lateral-torsional buckling, deflection and joint resistance per member and joint (`--json`, default: `{"checks":[{"id","utilization"}]}`; `--self-check`: the deflection formula against PyNite and the member clauses of `../🧱️member-clauses/🐍️.py` against `blueprints`, `sectionproperties`, `scipy` and `sympy`). Written from EN 1990 6.10, EN 1993-1-1 5.5, 6.2, 6.3, 7.2, EN 1993-1-5 4.4 and EN 1993-1-8 3.4, 3.6, 3.9, 4.5.3.3 with the clause tables (Tables 5.2, 6.1, 6.2, 6.4, 3.4, ENV 1993-1-1 Annex F C1), not from the Rust. Class 4 sections use the effective section of EN 1993-1-5 4.4 (flange outstand k = 0.43, web internal element with ψ = -1 from the gross section; the second iteration on the effective stresses is not taken), and the member interaction 6.3.3 follows Tables B.1 to B.3 (method 2). A family id (`en1993.6.3.2.mb`) reports the worst row over every ultimate combination, as the shared step layer reads it. The member N is positive in compression; SI throughout."""

import importlib.util
import itertools
import json
import math
import pathlib
import sys

def _sibling(folder):
    """🔌 The oracle module of a sibling folder, loaded by path (the isolated interpreter has no script directory on its path)."""
    path = pathlib.Path(__file__).resolve().parent / folder / "🐍️.py"
    spec = importlib.util.spec_from_file_location("en1993_oracle_" + str(abs(hash(folder))), path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


FAMILIES = _sibling("🧭️families")
SECOND_WAVE = _sibling("🧭️families-w5")
FORGOTTEN = _sibling("🕳️forgotten")
STAND_INS = _sibling("🧩️stand-ins")
PARAMS = {"en": dict(gm0=1.0, gm1=1.0, gm2=1.25, gm3=1.25), "de": dict(gm0=1.0, gm1=1.1, gm2=1.25, gm3=1.25)}
PSI = {**dict.fromkeys(("office", "residential", "traffic_heavy", "A", "B", "G"), (0.7, 0.5, 0.3)), **dict.fromkeys(("congregation", "shopping", "retail", "traffic_light", "C", "D", "F"), (0.7, 0.7, 0.6)), **dict.fromkeys(("storage", "E"), (1.0, 0.9, 0.8)), **dict.fromkeys(("roof", "H"), (0.0, 0.0, 0.0)), "snow": (0.5, 0.2, 0.0), "snow_high": (0.7, 0.5, 0.2), "wind": (0.6, 0.2, 0.0), "temperature": (0.6, 0.5, 0.0)}
EFFECT_KEYS = ("n", "vy", "vz", "my", "mz", "t")
C1_TABLE = [(-1.0, 2.55), (-0.75, 2.57), (-0.5, 2.33), (-0.25, 2.05), (0.0, 1.77), (0.25, 1.52), (0.5, 1.31), (0.75, 1.14), (1.0, 1.0)]
BOLT_AREA_MM2 = {12: 84.3, 14: 115.0, 16: 157.0, 18: 192.0, 20: 245.0, 22: 303.0, 24: 353.0, 27: 459.0, 30: 561.0, 33: 694.0, 36: 817.0}
BOLT_FUB_MPA = {"4.6": 400.0, "4.8": 400.0, "5.6": 500.0, "5.8": 500.0, "6.8": 600.0, "8.8": 800.0, "10.9": 1000.0}
K_FI = {"RC1": 0.9, "RC2": 1.0, "RC3": 1.1}
ALPHA = {"a0": 0.13, "a": 0.21, "b": 0.34, "c": 0.49, "d": 0.76}


def combination_factors(actions, sup, inf, gamma_q, psi_reduced=False):
    """⚖️ EN 1990 6.4.3.2, 6.4.3.3 and 6.5.3 by plain enumeration: every subset of the variable actions, every choice of the superior or inferior factor per permanent source, every source of the subset leading once and one accidental action at a time. `actions` are `(source, class, (psi_0, psi_1, psi_2))`, `sup` the superior permanent factor of Eq. 6.10 (ξ γ_G,sup gives 6.10b); `psi_reduced` takes ψ0 on the leading action too (6.10a); returns `(situation, [factor per action])`."""
    permanent = sorted({s for s, c, _ in actions if c == "permanent"})
    variable = [i for i, a in enumerate(actions) if a[1] == "variable"]
    accidental = [i for i, a in enumerate(actions) if a[1] == "accidental"]
    out = []
    for mask in itertools.product((False, True), repeat=len(variable)):
        acting = {i for i, on in zip(variable, mask) if on}
        for lead in sorted({actions[i][0] for i in acting}) or [None]:
            share = lambda i, leading, k: 0.0 if i not in acting else leading(actions[i][2]) if actions[i][0] == lead else actions[i][2][k]
            for choice in itertools.product((False, True), repeat=len(permanent)):
                superior = dict(zip(permanent, choice))
                out.append(("uls", [(sup if superior[s] else inf) if c == "permanent" else gamma_q * share(i, lambda psi: psi[0] if psi_reduced else 1.0, 0) for i, (s, c, _) in enumerate(actions)]))
            out.append(("sls", [1.0 if c == "permanent" else share(i, lambda _: 1.0, 0) for i, (_, c, _) in enumerate(actions)]))
            for hit in accidental:
                out.append(("accidental", [1.0 if c == "permanent" or i == hit else share(i, lambda psi: psi[1], 2) for i, (_, c, _) in enumerate(actions)]))
    return out


def combos(doc, member_id, lead_scalar=None, forces=None):
    """⚖️ The ultimate rows (fundamental and accidental) and the characteristic rows of the member actions or of scalar forces keyed by load case; the rows of one load case add up, the imposed loads of one category are one source."""
    cases = {c["id"]: c for c in doc["loadCases"]}
    rows = forces if forces is not None else [(cases[r["loadCaseId"]], r["action"]) for r in doc["memberActions"] if r["memberId"] == member_id and r["loadCaseId"] in cases]
    sums = {}
    for case, action in rows:
        total = sums.setdefault(case["id"], (case, dict.fromkeys(EFFECT_KEYS, 0.0)))[1]
        for k in EFFECT_KEYS:
            total[k] += action[k]
    if not sums:
        return [], []
    kind = lambda c: {"permanent": "permanent", "prestress": "permanent", "accidental": "accidental"}.get(c["kind"].lower(), "variable")
    actions = [("imposed:" + c["category"] if c["kind"].lower() == "imposed" else c["id"], kind(c), PSI.get(c["category"], (1.0, 1.0, 1.0))) for c, _ in sums.values()]
    k_fi = K_FI[doc["reliabilityClass"]]
    combined = [(situation, {k: sum(f * a[k] for f, (_, a) in zip(factors, sums.values())) for k in EFFECT_KEYS}) for situation, factors in combination_factors(actions, k_fi * 1.35, 1.0, k_fi * 1.5)]
    return [r for s, r in combined if s != "sls"], [r for s, r in combined if s == "sls"]


def joint_pairs(doc, joint):
    """🤝 The signed (shear, tension) pairs of a joint, one per ultimate combination."""
    cases = {c["id"]: c for c in doc["loadCases"]}
    rows = [(cases[a["loadCaseId"]], {**dict.fromkeys(EFFECT_KEYS, 0.0), "vz": a["shear"], "n": a["tension"]}) for a in joint["actions"] if a["loadCaseId"] in cases]
    return [(r["vz"], r["n"]) for r in combos(doc, None, forces=rows)[0]]


def deflection_coefficient(member, cells=400):
    """📐 k in w = k M L^2 / (E I) for the peak moment M: the curvature course of the diagram integrated twice (trapezoidal rule) from the clamped end of a cantilever or between the supports of a simple span; never below the 5/48 of the uniformly loaded span."""
    psi, clamped, shape = member["endMomentRatioPsi"], member["warpingSupport"] == "Cantilever", member["momentDiagram"]
    if shape == "Uniform":
        course = lambda s: 1.0
    elif shape == "Parabolic":
        course = (lambda s: (1.0 - s) ** 2) if clamped else (lambda s: 4.0 * s * (1.0 - s))
    else:
        course = (lambda s: 1.0 - s) if clamped else (lambda s: (1.0 - s + psi * s) / max(abs(psi), 1.0))
    step, slope, bend, line = 1.0 / cells, 0.0, 0.0, [0.0]
    for i in range(cells):
        turned = slope + 0.5 * step * (course(i * step) + course((i + 1) * step))
        bend += 0.5 * step * (slope + turned)
        slope = turned
        line.append(bend)
    peak = abs(line[-1]) if clamped else max(abs(w - line[-1] * i * step) for i, w in enumerate(line))
    return max(peak, 5.0 / 48.0)


def epsilon(fy):
    return math.sqrt(235.0 / (fy / 1e6))


def section_class(s, fy):
    """🏷️ Table 5.2 class by section kind: rolled I flange outstand in compression and web in compression and bending (ψ = -1); circular hollow section d/t limits 50, 70, 90 ε² (sheet 3); angle h/t ≤ 15 ε and (b+h)/2t ≤ 11.5 ε is class 3, otherwise 4 (sheet 3, compression rule also used for bending)."""
    eps = epsilon(fy)
    if s["kind"] == "Chs":
        return next((i + 1 for i, lim in enumerate((50, 70, 90)) if s["h"] / max(s["tw"], s["tf"]) <= lim * eps * eps), 4)
    if s["kind"] == "Angle":
        leg, short, t = max(s["h"], s["b"]), min(s["h"], s["b"]), max(s["tw"], s["tf"])
        return 3 if leg / t <= 15 * eps and (leg + short) / (2 * t) <= 11.5 * eps else 4
    c_f = (s["b"] - s["tw"] - 2 * s["r"]) / 2 / s["tf"]
    c_w = (s["h"] - 2 * s["tf"] - 2 * s["r"]) / s["tw"]
    cls = lambda ratio, limits: next((i + 1 for i, lim in enumerate(limits) if ratio <= lim * eps), 4)
    return max(cls(c_f, (9, 10, 14)), cls(c_w, (33, 38, 42)), cls(c_w, (72, 83, 124)))


def rho_outstand(lam):
    return 1.0 if lam <= 0.748 else min((lam - 0.188) / lam ** 2, 1.0)


def rho_internal(lam):
    return 1.0 if lam <= 0.673 else min((lam - 0.22) / lam ** 2, 1.0)


def effective_area(s, fy):
    """📐 EN 1993-1-5 4.4 effective area in uniform compression: I section flanges and web, angle leg outstands (k = 0.43), circular hollow section by the EN 1993-1-6 meridional shell reduction χ_x (Q = 25)."""
    eps = epsilon(fy)
    t = max(s["tw"], s["tf"])
    if s["kind"] == "Angle":
        leg, short = max(s["h"], s["b"]), min(s["h"], s["b"])
        rho = lambda w: rho_outstand((w - t) / t / (28.4 * eps * math.sqrt(0.43)))
        return s["area"] - (leg - t) * t * (1 - rho(leg)) - (short - t) * t * (1 - rho(short))
    if s["kind"] == "Chs":
        r = (s["h"] - t) / 2
        lam = math.sqrt(fy / (0.605 * 210e9 * t / r))
        alpha = 0.62 / (1 + 1.91 * (math.sqrt(r / t) / 25.0) ** 1.44)
        lp = math.sqrt(alpha / 0.4)
        chi_x = 1.0 if lam <= 0.2 else 1 - 0.6 * (lam - 0.2) / (lp - 0.2) if lam < lp else alpha / lam ** 2
        return s["area"] * chi_x
    c_f = max((s["b"] - s["tw"] - 2 * s["r"]) / 2, 1e-6)
    c_w = max(s["h"] - 2 * s["tf"] - 2 * s["r"], 1e-6)
    rf = rho_outstand(c_f / s["tf"] / (28.4 * eps * math.sqrt(0.43)))
    rw = rho_internal(c_w / s["tw"] / (28.4 * eps * math.sqrt(4.0)))
    return s["area"] - 4 * c_f * s["tf"] * (1 - rf) - c_w * s["tw"] * (1 - rw)


def route_open(s):
    """🏭 A hollow section without a chosen fabrication route has no Table 6.2 curve: its buckling rows are not evaluated."""
    return s["kind"] in ("Hss", "Chs") and s["fabrication"] == "Unset"


def buckling_curve(s, y_axis, fy):
    """📉 Table 6.2 for rolled and welded I sections and hollow sections; EN 1993-1-1 Table 6.2 sheet 1."""
    h, b, tf, high = s["h"] * 1e3, s["b"] * 1e3, s["tf"] * 1e3, fy >= 460e6
    kind = s["kind"]
    if kind in ("Hss", "Chs"):
        return ("a0" if high else "a") if s["fabrication"] == "HotFinished" else "c"
    if kind == "Angle":
        return "b"
    if kind == "WeldedI":
        return ("b" if y_axis else "c") if tf <= 40 else ("c" if y_axis else "d")
    if h / b > 1.2:
        if tf <= 40:
            return "a0" if high else ("a" if y_axis else "b")
        return "a" if high else ("b" if y_axis else "c")
    if tf <= 100:
        return "a" if high else ("b" if y_axis else "c")
    return "c" if high else "d"


def chi(lam, curve):
    """📉 χ of Eq. 6.49."""
    if lam <= 0.2:
        return 1.0
    phi = 0.5 * (1 + ALPHA[curve] * (lam - 0.2) + lam * lam)
    return min(1.0 / (phi + math.sqrt(max(phi * phi - lam * lam, 0.0))), 1.0)


def c1_of(psi):
    p = min(max(psi, -1.0), 1.0)
    for (x0, y0), (x1, y1) in zip(C1_TABLE[:-1], C1_TABLE[1:]):
        if x0 <= p <= x1:
            return y0 + (p - x0) / (x1 - x0) * (y1 - y0)
    return 1.0


def cantilever_moment(s, m, length, member, cells=60):
    """🌀 M_cr of a member fixed at one end and free at the other by Hermite elements for deflection and twist: uniform moment, uniform load or a load at the tip, at the entered height."""
    import numpy as np
    import scipy.linalg

    e, g, h = m["eModulus"], m["gModulus"], length / cells
    zg = {"topflange": s["h"] / 2, "bottomflange": -s["h"] / 2}.get(member["loadApplication"].lower(), 0.0)
    diagram, psi = member["momentDiagram"].lower(), member["endMomentRatioPsi"]
    peak = max(abs(psi), 1.0)
    course = {"uniform": lambda x: 1.0, "parabolic": lambda x: (1 - x / length) ** 2}.get(diagram, lambda x: (1 + (psi - 1) * x / length) / peak)
    q = 2 / length ** 2 if diagram == "parabolic" else 0.0
    tip = (1 - psi) / length / peak if diagram not in ("uniform", "parabolic") else 0.0
    size = 4 * (cells + 1)
    k, kg = np.zeros((size, size)), np.zeros((size, size))
    for el in range(cells):
        for point, weight in zip(*np.polynomial.legendre.leggauss(4)):
            t, w = (point + 1) / 2, weight / 2 * h
            shape = np.array([1 - 3 * t ** 2 + 2 * t ** 3, h * (t - 2 * t ** 2 + t ** 3), 3 * t ** 2 - 2 * t ** 3, h * (t ** 3 - t ** 2)])
            slope = np.array([(6 * t ** 2 - 6 * t) / h, 1 - 4 * t + 3 * t ** 2, (6 * t - 6 * t ** 2) / h, 3 * t ** 2 - 2 * t])
            bend = np.array([(12 * t - 6) / h ** 2, (6 * t - 4) / h, (6 - 12 * t) / h ** 2, (6 * t - 2) / h])
            v, phi, moment = [4 * el, 4 * el + 1, 4 * el + 4, 4 * el + 5], [4 * el + 2, 4 * el + 3, 4 * el + 6, 4 * el + 7], -course((el + t) * h)
            k[np.ix_(v, v)] += w * e * s["iz"] * np.outer(bend, bend)
            k[np.ix_(phi, phi)] += w * (e * s["iw"] * np.outer(bend, bend) + g * s["it"] * np.outer(slope, slope))
            kg[np.ix_(v, phi)] += w * moment * np.outer(bend, shape)
            kg[np.ix_(phi, v)] += w * moment * np.outer(shape, bend)
            kg[np.ix_(phi, phi)] -= w * q * zg * np.outer(shape, shape)
    kg[4 * cells + 2, 4 * cells + 2] -= tip * zg
    free = range(4, size)
    values = scipy.linalg.eig(k[np.ix_(free, free)], -kg[np.ix_(free, free)], right=False)
    values = values[np.isfinite(values)].real
    return min(values[values > 1e-6])


def critical_moment(s, m, length, member):
    """🔄 M_cr of a doubly symmetric section by the closed form with the C1, C2 of the moment diagram and the load height; angles have no such closed form and are not assessed for lateral-torsional buckling (infinite)."""
    if s["kind"] == "Angle":
        return math.inf
    if member.get("warpingSupport") == "Cantilever" and 0.999 * member["length"] <= length:
        return cantilever_moment(s, m, length, member)
    diagram = member["momentDiagram"].lower()
    c1, c2 = (1.0, 0.0) if diagram == "uniform" else (1.127, 0.454) if diagram == "parabolic" else (c1_of(member["endMomentRatioPsi"]), 0.0)
    zg = {"topflange": s["h"] / 2, "bottomflange": -s["h"] / 2}.get(member["loadApplication"].lower(), 0.0)
    e, g = m["eModulus"], m["gModulus"]
    a = math.pi ** 2 * e * s["iz"] / length ** 2
    return c1 * a * (math.sqrt(s["iw"] / s["iz"] + length ** 2 * g * s["it"] / (math.pi ** 2 * e * s["iz"]) + (c2 * zg) ** 2) - c2 * zg)


def effective_bending_modulus(s, fy):
    """📐 W_eff,y of a doubly symmetric I in bending about y (EN 1993-1-5 4.4, Table 4.1 and 4.2): compression flange outstand with k = 0.43, web as internal element with ψ = -1 (k = 23.9) so b_eff = ρ h_w / 2 split 0.4/0.6, welded corners (r = 0); the stress ratio is taken from the gross section."""
    eps = epsilon(fy)
    h, b, tw, tf = s["h"], s["b"], s["tw"], s["tf"]
    hw = h - 2 * tf
    c = (b - tw) / 2
    rho_f = rho_outstand(c / tf / (28.4 * eps * math.sqrt(0.43)))
    rho_w = rho_internal_psi(hw / tw / (28.4 * eps * math.sqrt(23.9)), -1.0)
    half = hw / 2
    b_eff = rho_w * half
    z_flange = h / 2 - tf / 2
    parts = [
        ((tw + 2 * rho_f * c) * tf, z_flange, (tw + 2 * rho_f * c) * tf ** 3 / 12),
        (b * tf, -z_flange, b * tf ** 3 / 12),
        (0.4 * b_eff * tw, half - 0.4 * b_eff / 2, tw * (0.4 * b_eff) ** 3 / 12),
        (0.6 * b_eff * tw, 0.6 * b_eff / 2, tw * (0.6 * b_eff) ** 3 / 12),
        (half * tw, -half / 2, tw * half ** 3 / 12),
    ]
    area = sum(a for a, _, _ in parts)
    e_n = sum(a * z for a, z, _ in parts) / area
    inertia = sum(i + a * (z - e_n) ** 2 for a, z, i in parts)
    return inertia / max(h / 2 - e_n, h / 2 + e_n)


def rho_internal_psi(lam, psi):
    return 1.0 if lam <= 0.5 + math.sqrt(0.085 - 0.055 * psi) else min((lam - 0.055 * (3 + psi)) / lam ** 2, 1.0)


def cm_factor(member):
    """🔗 C_m of Table B.3 for the declared moment diagram: constant, uniform load without end moments (α_h = 0) or the straight line between the end moments."""
    diagram = member["momentDiagram"].lower()
    return 1.0 if diagram == "uniform" else 0.95 if diagram == "parabolic" else max(0.6 + 0.4 * member["endMomentRatioPsi"], 0.4)


def interaction_annex_b(n, my, mz, n_rk, my_rk, mz_rk, chi_y, chi_z, chi_lt, lam_y, lam_z, cmy, cmz, cm_lt, cls, torsion, gm1, d_my=0.0, d_mz=0.0):
    """🔗 EN 1993-1-1 Annex B, Tables B.1 and B.2, equations 6.61 and 6.62: the two utilisations (I sections, not hollow)."""
    ny, nz = n / (chi_y * n_rk / gm1), n / (chi_z * n_rk / gm1)
    low = cls <= 2
    kyy = min(cmy * (1 + (lam_y - 0.2) * ny), cmy * (1 + 0.8 * ny)) if low else min(cmy * (1 + 0.6 * lam_y * ny), cmy * (1 + 0.6 * ny))
    kzz = min(cmz * (1 + (2 * lam_z - 0.6) * nz), cmz * (1 + 1.4 * nz)) if low else min(cmz * (1 + 0.6 * lam_z * nz), cmz * (1 + 0.6 * nz))
    kyz = 0.6 * kzz if low else kzz
    if not torsion:
        kzy = 0.6 * kyy if low else 0.8 * kyy
    else:
        d = max(cm_lt - 0.25, 1e-6)
        if low:
            kzy = max(1 - 0.1 * lam_z / d * nz, 1 - 0.1 / d * nz) if lam_z >= 0.4 else min(0.6 + lam_z, 1 - 0.1 * lam_z / d * nz)
        else:
            kzy = max(1 - 0.05 * lam_z / d * nz, 1 - 0.05 / d * nz)
    m_y, m_z = (my + d_my) / (chi_lt * my_rk / gm1), (mz + d_mz) / (mz_rk / gm1)
    return max(ny + kyy * m_y + kyz * m_z, nz + kzy * m_y + kzz * m_z)


def mn_eta(n, my, mz, n_rd, m_y_rd, m_z_rd, area, b, tf, cls, kind="RolledI"):
    """⚖ EN 1993-1-1 6.2.9.1 (class 1, 2: Eq. 6.38 to 6.41 with α = 2, β = max(5n, 1); circular hollow section M_N = M_pl (1 - n^1.7) with α = β = 2) and 6.2.9.2 (class 3, 4 and angles: linear sum of the stress utilisations)."""
    if cls >= 3 or kind == "Angle":
        return abs(n) / n_rd + abs(my) / m_y_rd + abs(mz) / max(m_z_rd, 1e-9)
    if kind == "Chs":
        nn = abs(n) / n_rd
        if nn >= 1.0:
            return nn + abs(my) / m_y_rd + abs(mz) / max(m_z_rd, 1e-9)
        return (abs(my) / (m_y_rd * (1 - nn ** 1.7))) ** 2 + (abs(mz) / (m_z_rd * (1 - nn ** 1.7))) ** 2
    nn = abs(n) / n_rd
    a = min((area - 2 * b * tf) / area, 0.5)
    m_ny = min(m_y_rd * (1 - nn) / (1 - 0.5 * a), m_y_rd)
    m_nz = m_z_rd if nn <= a else m_z_rd * (1 - ((nn - a) / (1 - a)) ** 2)
    return (abs(my) / m_ny) ** 2 + (abs(mz) / m_nz) ** max(5 * nn, 1.0)


MEMBER_GAMMAS = {
    **{f"en1993.{row}": ["ndp.en1993.gamma-m0"] for row in ("6.2.4.n", "6.2.5.my", "6.2.9.mn", "6.2.6.vy", "6.2.6.vz", "6.2.7.t", "6.2.7.w")},
    **{f"en1993.{row}": ["ndp.en1993.gamma-m1"] for row in ("6.3.1.nb", "6.3.2.mb", "6.3.3.intb")},
    "en1993.6.2.3.nt": ["ndp.en1993.gamma-m0", "ndp.en1993.gamma-m2"],
    "en1993.7.sls": [],
}
EFFECTIVE_SECTION_ROWS = {f"en1993.{row}" for row in ("6.2.4.n", "6.2.5.my", "6.2.9.mn", "6.2.7.w", "6.3.1.nb", "6.3.2.mb", "6.3.3.intb")}


def torsion_factor(s, t, fy, gm0):
    """🌀 V_pl,T,Rd / V_pl,Rd of 6.2.7(9) with the St Venant shear stress of the torque: Bredt for closed walls, T t_max / I_t for open ones."""
    if t == 0:
        return 1.0
    tau, rd = FAMILIES.torsion_stress(s, abs(t)), fy / math.sqrt(3) / gm0
    return max(1 - tau / rd, 0.0) if s["kind"] in ("Hss", "Chs") else math.sqrt(max(1 - tau / (1.25 * rd), 0.0))


def member_checks(doc, member, p):
    """🏗️ The ultimate and serviceability utilisations of one member with the registry rows each rests on and whether it rests on the not fully established effective section of class 4."""
    section = next((s for s in doc["sections"] if s["id"] == member["sectionId"]), None)
    material = next((m for m in doc["materials"] if m["id"] == member["materialId"]), None)
    if section is None or material is None or route_open(section):
        return []
    fy, fu, e = material["fy"], material["fu"], material["eModulus"]
    kind = member["memberType"].lower().replace("_", "").replace("-", "")
    cls = section_class(section, fy) if section["kind"] != "Hss" else 0
    if cls == 0:
        return []
    a_res = effective_area(section, fy) if cls == 4 else section["area"]
    uls, sls = combos(doc, member["id"])
    rows = {}
    note = lambda key, value: rows.__setitem__(key, max(rows.get(key, 0.0), value))
    iy, iz = math.sqrt(section["iy"] / section["area"]), math.sqrt(section["iz"] / section["area"])
    lam1 = math.pi * math.sqrt(e / fy)
    eff = math.sqrt(a_res / section["area"])
    lam_ax = {ax: member[f"bucklingLength{ax.upper()}"] / i / lam1 * eff for ax, i in (("y", iy), ("z", iz))}
    chis = [chi(lam_ax[ax], buckling_curve(section, ax == "y", fy)) for ax in ("y", "z")]
    n_b_rd = min(chis) * a_res * fy / p["gm1"]
    w_y = section["wPlY"] if cls <= 2 else section["wElY"] if cls == 3 else min(effective_bending_modulus(section, fy), section["wElY"]) if section["kind"] in ("RolledI", "WeldedI") else section["wElY"] * min(a_res / section["area"], 1.0)
    w_z = section["wPlZ"] if cls <= 2 else section["wElZ"] if cls == 3 else section["wElZ"] * min(a_res / section["area"], 1.0)
    length_ltb = max(member["ltbLength"], member["ltbRestraintSpacing"])
    m_cr = critical_moment(section, material, length_ltb, member)
    lam_lt = 10.0 if m_cr <= 0 else math.sqrt(w_y * fy / m_cr)
    curve_lt = ("c" if section["h"] / max(section["b"], 1e-9) <= 2 else "d") if "weld" in section["kind"].lower() else ("a" if section["h"] / max(section["b"], 1e-9) <= 2 else "b")
    m_b_rd = chi(lam_lt, curve_lt) * w_y * fy / p["gm1"]
    v_z_rd, v_y_rd = (a * fy / math.sqrt(3) / p["gm0"] for a in (section["shearAreaZ"], section["shearAreaY"]))
    mid = member["id"]
    plain_shear = v_z_rd, v_y_rd
    for a in uls:
        v_z_rd, v_y_rd = (v * torsion_factor(section, a["t"], fy, p["gm0"]) for v in plain_shear)
        if a["n"] > 0 or a["n"] == 0 and kind != "tie":
            note("en1993.6.2.4.n", a["n"] / (a_res * fy / p["gm0"]))
        elif a["n"] < 0:
            note("en1993.6.2.3.nt", -a["n"] / min(section["area"] * fy / p["gm0"], 0.9 * section["areaNet"] * fu / p["gm2"]))
        m_y_rd = w_y * fy / p["gm0"]
        if v_z_rd > 0:
            v = abs(a["vz"])
            rho = 0.0 if v <= 0.5 * v_z_rd else (2 * v / v_z_rd - 1) ** 2
            aw = (section["h"] - 2 * section["tf"]) * section["tw"]
            m_y_rd = min((w_y - rho * aw * aw / (4 * section["tw"])) * fy / p["gm0"], m_y_rd) if section["kind"] in ("RolledI", "WeldedI") else m_y_rd * max(1 - rho, 0.01)
        if kind not in ("brace", "tie") or a["my"] != 0:
            note("en1993.6.2.5.my", abs(a["my"]) / m_y_rd)
        lost = [min((2 * abs(v) / v_rd - 1) ** 2, 0.99) if v_rd > 0 and abs(v) > 0.5 * v_rd else 0.0 for v, v_rd in ((a["vz"], v_z_rd), (a["vy"], v_y_rd))]
        kept = max(1 - (lost[0] * section["shearAreaZ"] + lost[1] * section["shearAreaY"]) / section["area"], 0.01)
        note("en1993.6.2.9.mn", mn_eta(a["n"], a["my"], a["mz"], kept * a_res * fy / p["gm0"], m_y_rd, (1 - lost[1]) * w_z * fy / p["gm0"], section["area"], section["b"], section["tf"], cls, section["kind"]))
        for axis, ved, vrd in (("z", abs(a["vz"]), v_z_rd), ("y", abs(a["vy"]), v_y_rd)):
            if ved > 0 or axis == "z":
                note(f"en1993.6.2.6.v{axis}", ved / vrd if vrd > 0 else 1e6 if ved > 0 else 0.0)
        if a["n"] > 0:
            note("en1993.6.3.1.nb", a["n"] / n_b_rd)
        if abs(a["my"]) > 0 and section["kind"] != "Angle":
            note("en1993.6.3.2.mb", abs(a["my"]) / m_b_rd)
        acting_now = [a["n"] > 0, a["my"] != 0, a["mz"] != 0]
        if sum(acting_now) > 1 or kind in ("beamcolumn", "column", "") and any(acting_now):
            torsion = True
            cm = cm_factor(member)
            cm_y, cm_z = (max(cm, 0.9) if member["length"] > 0 and member[f"bucklingLength{ax}"] > 1.001 * member["length"] else cm for ax in "YZ")
            note("en1993.6.3.3.intb", interaction_annex_b(max(a["n"], 0.0), abs(a["my"]), abs(a["mz"]), a_res * fy, w_y * fy, w_z * fy, chis[0], chis[1], chi(lam_lt, curve_lt) if torsion else 1.0, lam_ax["y"], lam_ax["z"], cm_y, cm_z, cm, cls, torsion, p["gm1"]))
        for key, value in FAMILIES.torsion_notes(member, section, material, a, p):
            note(key, value)
    if sls and member["length"] > 0:
        delta = deflection_coefficient(member) * max(max(abs(r["my"]) / section["iy"], abs(r["mz"]) / section["iz"]) for r in sls) * member["length"] ** 2 / e
        rows["en1993.7.sls"] = delta / (member["length"] / max(member["deflectionLimitRatio"], 1.0))
    acting = [a["loadCaseId"] for a in doc["memberActions"] if a["memberId"] == mid]
    return [(key, value, MEMBER_GAMMAS[key] + FAMILIES.action_cites(doc, acting, key != "en1993.7.sls"), cls == 4 and key in EFFECTIVE_SECTION_ROWS) for key, value in rows.items()]


STAINLESS = {"ColdFormedOpen": (0.49, 0.40, 0.34, 0.40, 0.125, 0.231), "Hollow": (0.49, 0.40, 0.34, 0.40, 0.125, 0.231), "WeldedOpen": (0.76, 0.20, 0.76, 0.20, 0.079, 0.242)}


def stainless_rows(doc):
    """✨ EN 1993-1-4 5.5.4: axial force with bending of a stainless member, with the partial factor 1.1 of EN 1993-1-4 5.1 in both annexes, the effective area of Table 5.3 and the buckling curves of Table 5.4."""
    out = []
    for member in doc["members"]:
        section = next((s for s in doc["sections"] if s["id"] == member["sectionId"]), None)
        material = next((m for m in doc["materials"] if m["id"] == member["materialId"]), None)
        curve = STAINLESS.get(member["stainlessForming"])
        if section is None or material is None or material["kind"] != "Stainless" or curve is None:
            continue
        alpha, lam0, alpha_lt, lam0_lt, b_in, b_out = curve
        fy, e, gm1 = material["fy"], material["eModulus"], 1.1
        eps = math.sqrt(235e6 / fy * e / 210e9)
        outstand, inner = (section["b"] - section["tw"]) / 2 - section["r"], section["h"] - 2 * section["tf"] - 2 * section["r"]
        lost = lambda c, t, k, a, b: c * t * (1 - min(1.0, (lambda x: a / x - b / x ** 2 if x > (a + math.sqrt(a * a - 4 * b)) / 2 else 1.0)(c / t / (28.4 * eps * math.sqrt(k)))))
        area = section["area"] - 4 * lost(outstand, section["tf"], 0.43, 1.0, b_out) - lost(inner, section["tw"], 4.0, 0.772, b_in)
        reduce = lambda lam, a, l0: 1.0 if lam <= l0 else min(1.0, 1 / ((phi := 0.5 * (1 + a * (lam - l0) + lam ** 2)) + math.sqrt(phi ** 2 - lam ** 2)))
        lam_y, lam_z = (member[f"bucklingLength{ax}"] / math.sqrt(section[f"i{ax.lower()}"] / section["area"]) / math.pi * math.sqrt(fy / e) for ax in ("Y", "Z"))
        chi_y, chi_z = reduce(lam_y, alpha, lam0), reduce(lam_z, alpha, lam0)
        m_cr = critical_moment(section, material, max(member["ltbLength"], member["ltbRestraintSpacing"]), member)
        chi_lt = reduce(math.sqrt(section["wElY"] * fy / m_cr), alpha_lt, lam0_lt)
        cm_lt = max(0.6 + 0.4 * member["endMomentRatioPsi"], 0.4)

        def used(a):
            n, my, mz = (abs(a[k]) * gm1 / fy for k in ("n", "my", "mz"))
            n_y, n_z = n / (chi_y * area), n / (chi_z * area)
            bend = lambda lam, x: min(max(1 + 2 * (lam - 0.5) * x, 1.2), 1.2 + 2 * x)
            k_y = max(1 - 0.1 * lam_z * n_z / (cm_lt - 0.25), 1 - 0.1 * n_z / (cm_lt - 0.25)) if chi_lt < 1 else bend(lam_y, n_y)
            return max(n_y, n_z) + k_y * my / (chi_lt * section["wElY"]) + bend(lam_z, n_z) * mz / section["wElZ"]

        rows = combos(doc, member["id"])[0]
        if rows:
            out.append((f"en1993.1-4.5.5.{member['id']}", max(map(used, rows)), []))
    return out


def joint_checks(doc, joint, p):
    """🔩 Bolted shear, bearing, slip and welded simplified resistance of one joint under its ultimate scalar forces."""
    pairs = joint_pairs(doc, joint)
    shear = max((abs(v) for v, _ in pairs), default=0.0)
    tension = max((n for _, n in pairs), default=0.0)
    jid, out = joint["id"], []
    if joint["kind"] == "Bolted":
        n = joint["boltRows"] * joint["boltsPerRow"]
        d = joint["boltDiameter"]
        a_s = stress_area_mm2(d * 1e3) * 1e-6
        f_ub = BOLT_FUB_MPA.get(joint["boltClass"], 800.0) * 1e6
        d_mm = d * 1e3
        d0 = (d_mm + 1 if d_mm <= 14 else d_mm + 2 if d_mm <= 24 else d_mm + 3) / 1e3
        alpha_v = 0.6 if joint["boltClass"] in ("4.6", "5.6", "8.8") else 0.5
        p1 = joint["pitch"]
        p2 = joint["gauge"] if joint["gauge"] > 0 else joint["pitch"]
        long_joint = min(max(1 - ((joint["boltRows"] - 1) * p1 - 15 * d) / (200 * d), 0.75), 1.0) if (joint["boltRows"] - 1) * p1 > 15 * d else 1.0
        f_v = long_joint * n * max(joint["shearPlanes"], 1) * alpha_v * a_s * f_ub / p["gm2"]
        alpha_b = min(joint["endDistance"] / (3 * d0), p1 / (3 * d0) - 0.25, f_ub / joint["plateFu"], 1.0)
        k1 = min(2.8 * joint["edgeDistance"] / d0 - 1.7, 1.4 * p2 / d0 - 1.7, 2.5)
        f_b = n * max(k1, 0.0) * max(alpha_b, 0.0) * joint["plateFu"] * d * joint["plateThickness"] / p["gm2"]
        if joint["shearPlanes"] <= 1 and joint["boltRows"] == 1:
            f_b = min(f_b, n * 1.5 * joint["plateFu"] * d * joint["plateThickness"] / p["gm2"])
        out += [(f"en1993.1-8.3.6.shear.{jid}", shear / f_v), (f"en1993.1-8.3.6.bearing.{jid}", shear / f_b)]
        if tension > 0:
            f_t = n * 0.9 * a_s * f_ub / p["gm2"]
            out.append((f"en1993.1-8.3.6.tension.{jid}", tension / f_t))
            if shear > 0:
                out.append((f"en1993.1-8.3.6.interaction.{jid}", max(max(abs(v) / f_v + max(n, 0.0) / (1.4 * f_t), n / f_t) for v, n in pairs)))
        if joint["category"].upper() in ("B", "C"):
            f_pc = min(joint["preloadForce"] or math.inf, 0.7 * f_ub * a_s)
            per_force = (joint["slipFactorKs"] or 0.1) * (joint["frictionSurfaces"] or 1) * (joint["frictionMu"] or 0.1) / p["gm3"]
            slips = [(abs(v), per_force * max(f_pc * max(n, 1) - 0.8 * max(t, 0.0), 0.0)) for v, t in pairs]
            out.append((f"en1993.1-8.3.9.slip.{jid}", max((v / f_s if f_s > 0 else math.inf for v, f_s in slips if v > 0), default=0.0)))
    elif joint["kind"] == "Welded":
        beta = 0.8 if joint["weldGrade"].startswith("S235") else 0.85 if joint["weldGrade"].startswith("S275") else 0.9 if joint["weldGrade"].startswith("S355") else 1.0
        out.append((f"en1993.1-8.4.5.simplified.{jid}", max(math.hypot(par, perp) for v, n in pairs or [(0.0, 0.0)] for par, perp in ((joint["weldForceLongitudinal"] or v, joint["weldForceTransverse"] or n), (v, n))) / (joint["weldThroat"] * joint["weldLength"] * joint["weldFu"] / (beta * math.sqrt(3) * p["gm2"]))))
    return out


GAMMA_C, GAMMA_INST, CONE_K1 = 1.5, 1.0, 8.9
BOLT_FYB_MPA = {"4.6": 240.0, "4.8": 320.0, "5.6": 300.0, "5.8": 400.0, "6.8": 480.0, "8.8": 640.0, "10.9": 900.0}


def stress_area_mm2(d_mm):
    """🔩 Table of tensile stress areas A_s (mm2) of EN ISO 898-1; other diameters from the thread core estimate."""
    return BOLT_AREA_MM2.get(round(d_mm, 6), math.pi / 4 * (d_mm - 0.9382 * d_mm * 0.15) ** 2)


def bolt_group_peak(points, fx, fy, mz):
    """🔩 Elastic bolt group: the vector sum of the direct share and the torsion share of the most loaded bolt (EN 1993-1-8 3.12 simplified)."""
    n = len(points)
    polar = sum(x * x + y * y for x, y in points)
    k = mz / polar if polar > 0 else 0.0
    return max(math.hypot(fx / n - k * y, fy / n + k * x) for x, y in points)


def joint_ultimate(doc, joint, key):
    """🔩 Largest shear (absolute) and tension (positive) of a joint over its ultimate combinations."""
    return max([abs(v) if key == "shear" else n for v, n in joint_pairs(doc, joint)] + [0.0])


def tear_out(n1, n2, p1, p2, e1, e2, d0, t, fu, fy, concentric, gm0, gm2):
    """🧊 Least block tearing resistance (EN 1993-1-8 3.10.2) over the blocks a pattern of n1 rows and n2 columns can lose: between the outer columns, beside both outer columns (force at the centre), or across all columns to one edge (force beside the group)."""
    face = max(e1 + (n1 - 1) * p1 - (n1 - 0.5) * d0, 0.0) * t
    side = e2 - 0.5 * d0
    if n2 <= 1:
        candidates = [(side, 1)]
    elif concentric:
        candidates = [((n2 - 1) * (p2 - d0), 2), (2 * side, 2)]
    else:
        candidates = [((n2 - 1) * (p2 - d0), 2), ((n2 - 1) * (p2 - d0) + side, 1)]
    share = 1.0 if concentric else 0.5
    return min(share * fu * max(width, 0.0) * t / gm2 + faces * face * fy / (math.sqrt(3) * gm0) for width, faces in candidates)


def plate_rows(doc, p, out):
    """🧩 Rows `en1993.1-8.3.6.plate`, `3.10.plateblock`, `1-1.6.2.3.platenet` and `1-8.4.5.plateweld` per fin, web and flange cover plate: elastic bolt group, block tearing, cover plate tension and the directional fillet weld."""
    joints = {j["id"]: j for j in doc["joints"]}
    gm0, gm2 = p["gm0"], p["gm2"]
    for pl in doc.get("jointPlates", []):
        keys = ("plateThickness", "plateFu", "plateFy", "boltDiameter", "holeDiameter", "endDistance", "edgeDistance")
        if not (all(pl[k] > 0 for k in keys) and pl["boltRows"] > 0 and pl["boltsPerRow"] > 0) or pl["jointId"] not in joints:
            continue
        j = joints[pl["jointId"]]
        pairs = [(abs(v), abs(n)) for v, n in joint_pairs(doc, j)]
        if pl["role"] != "flangeCover":
            loads = [(n, v, v * pl["eccentricity"] * 1e3) for v, n in pairs]
        else:
            member = next((m for m in doc["members"] if m["id"] == j["memberId"]), None)
            section = next((s for s in doc["sections"] if member and s["id"] == member["sectionId"]), None)
            lever = section["h"] - section["tf"] if section else 0.0
            if not (section and lever > 0 and section["area"] > 0):
                continue
            loads = [(0.0, abs(j["momentDemand"]) / lever + n * section["b"] * section["tf"] / section["area"], 0.0) for n in [0.0] + [n for _, n in pairs]]
        if not any(fx or fy for fx, fy, _ in loads):
            continue
        d, d0, e1, e2 = pl["boltDiameter"] * 1e3, pl["holeDiameter"] * 1e3, pl["endDistance"] * 1e3, pl["edgeDistance"] * 1e3
        fu, fy_mpa = pl["plateFu"] / 1e6, pl["plateFy"] / 1e6
        fub = {"4.6": 400.0, "4.8": 400.0, "5.6": 500.0, "5.8": 500.0, "6.8": 600.0, "8.8": 800.0, "10.9": 1000.0}.get(pl["boltClass"], 800.0)
        p1, p2 = pl["pitch"] * 1e3, pl["gauge"] * 1e3
        n1, n2 = pl["boltRows"], pl["boltsPerRow"]
        points = [((c - (n2 - 1) / 2) * p2, (r - (n1 - 1) / 2) * p1) for r in range(n1) for c in range(n2)]
        f_ed = max(bolt_group_peak(points, *load) for load in loads)
        v_ed = max(fy for _, fy, _ in loads)
        alpha_end = min(e1 / (3 * d0), fub / fu, 1.0)
        alpha_inner = min(p1 / (3 * d0) - 0.25, fub / fu, 1.0)
        alpha = min(alpha_end, alpha_inner) if n1 > 1 else alpha_end
        k1 = min(2.8 * e2 / d0 - 1.7, 1.4 * p2 / d0 - 1.7, 2.5) if n2 > 1 else min(2.8 * e2 / d0 - 1.7, 2.5)
        alpha_v = 0.6 if pl["boltClass"] in ("4.6", "5.6", "8.8") else 0.5
        planes = max(pl["shearPlanes"], 1)
        t_eff = pl["plateThickness"] * 1e3 * max(pl["plateCount"], 1)
        fv_rd = planes * alpha_v * fub * stress_area_mm2(d) / gm2
        fb_rd = k1 * alpha * fu * d * t_eff / gm2
        across_alpha = min([e2 / (3 * d0), fub / fu, 1.0] + ([p2 / (3 * d0) - 0.25] if n2 > 1 else []))
        across_k1 = min([2.8 * e1 / d0 - 1.7, 2.5] + ([1.4 * p1 / d0 - 1.7] if n1 > 1 else []))
        fb_across = max(across_k1, 0.0) * max(across_alpha, 0.0) * fu * d * t_eff / gm2
        ip = sum(x * x + y * y for x, y in points)

        def bolt_use(load):
            fx, fy, mz = load
            turn = mz / ip if ip > 0 else 0.0
            forces = [(fx / len(points) - turn * y, fy / len(points) + turn * x) for x, y in points]
            return max(max(math.hypot(u, v) / fv_rd, math.hypot(u / fb_across if abs(u) > 1e-9 else 0.0, v / fb_rd)) for u, v in forces)

        out.append((f"en1993.1-8.3.6.plate.{pl['id']}", max(bolt_use(load) for load in loads), True))
        centred = pl["eccentricity"] <= 0

        def torn(load, thickness, strength, yielding, end):
            along = tear_out(n1, n2, p1, p2, end, e2, d0, thickness, strength, yielding, centred, gm0, gm2)
            across = tear_out(n2, n1, p2, p1, e2, end, d0, thickness, strength, yielding, centred, gm0, gm2)
            return (load[1] / along if load[1] else 0.0) + (load[0] / across if load[0] else 0.0)

        out.append((f"en1993.1-8.3.10.plateblock.{pl['id']}", max(torn(load, t_eff, fu, fy_mpa, e1) for load in loads), True))
        flange = pl["role"] == "flangeCover"
        holder = next((m for m in doc["members"] if m["id"] == j["memberId"]), None)
        shape = next((s for s in doc["sections"] if holder and s["id"] == holder["sectionId"]), None)
        steel = next((m for m in doc["materials"] if holder and m["id"] == holder["materialId"]), None)
        thickness = (shape["tf"] if flange else shape["tw"]) * 1e3 if shape else 0.0
        if steel and thickness > 0 and steel["fu"] > 0 and steel["fy"] > 0:
            own_fu, own_fy = steel["fu"] / 1e6, steel["fy"] / 1e6
            cap = min(fub / own_fu, 1.0)
            inner = p1 / (3 * d0) - 0.25
            own_alpha = min([cap] + ([e1 / (3 * d0)] if flange else []) + ([inner] if n1 > 1 else []))
            own_across = min([cap, e2 / (3 * d0)] + ([p2 / (3 * d0) - 0.25] if n2 > 1 else []))
            own_k = min([2.5] + ([2.8 * e1 / d0 - 1.7] if flange else []) + ([1.4 * p1 / d0 - 1.7] if n1 > 1 else []))
            along, across = k1 * own_alpha * own_fu * d * thickness / gm2, max(own_k, 0.0) * max(own_across, 0.0) * own_fu * d * thickness / gm2

            def held(load):
                fx, fy, mz = load
                turn = mz / ip if ip > 0 else 0.0
                forces = [(fx / len(points) - turn * y, fy / len(points) + turn * x) for x, y in points]
                pressed = max(math.hypot(u / across if abs(u) > 1e-9 else 0.0, v / along if abs(v) > 1e-9 else 0.0) for u, v in forces)
                return max(pressed, torn(load if flange else (fx, 0.0, mz), thickness, own_fu, own_fy, e1 if flange else 1e4))

            out.append((f"en1993.1-8.3.6.part.{pl['id']}", max(held(load) for load in loads), True))
        if flange and steel and shape["wPlY"] > 0 and shape["area"] > 0:
            gross_f = shape["b"] * shape["tf"]
            net_f = max((shape["b"] - n2 * pl["holeDiameter"]) * shape["tf"], 0.0)
            pull = abs(j["momentDemand"]) * gross_f / shape["wPlY"] + max([0.0] + [n for _, n in pairs]) * gross_f / shape["area"]
            out.append((f"en1993.1-1.6.2.5.flangenet.{pl['id']}", pull / min(gross_f * steel["fy"] / gm0, 0.9 * net_f * steel["fu"] / gm2), True))
        if not flange:
            height = pl["plateHeight"] * 1e3 if pl["plateHeight"] > 0 else (n1 - 1) * p1 + 2 * e1
            whole = height * t_eff * fy_mpa / (1.27 * math.sqrt(3) * gm0)
            holed = max(height - n1 * d0, 0.0) * t_eff * fu / (math.sqrt(3) * gm2)

            def bent(load):
                fx, fy, mz = load
                rest = 1.0 - ((2 * abs(fy) / whole - 1) ** 2 if abs(fy) > 0.5 * whole else 0.0)
                rest = max(rest, 0.01)
                bending = abs(mz) / (height ** 2 * t_eff / 6 * fy_mpa / gm0) + abs(fx) / (height * t_eff * fy_mpa / gm0)
                return max(abs(fy) / min(whole, holed), bending / rest if bending else 0.0)

            out.append((f"en1993.1-1.6.2.8.platesection.{pl['id']}", max(bent(load) for load in loads), True))
        if pl["role"] == "flangeCover" and pl["plateWidth"] > 0:
            gross = pl["plateWidth"] * 1e3 * t_eff
            net = (pl["plateWidth"] * 1e3 - n2 * d0) * t_eff
            out.append((f"en1993.1-1.6.2.3.platenet.{pl['id']}", v_ed / min(gross * fy_mpa / gm0, 0.9 * net * fu / gm2), True))
        if pl["role"] == "finPlate" and pl["weldThroat"] > 0 and pl["weldFu"] > 0 and pl["weldBetaW"] > 0 and pl["plateHeight"] > 0:
            a, length = pl["weldThroat"] * 1e3, pl["plateHeight"] * 1e3
            weld_fu = pl["weldFu"] / 1e6

            def weld_use(load):
                fx, fy, mz = load
                sigma = (abs(mz) / (a * length * length / 3.0) + abs(fx) / (2.0 * a * length)) / math.sqrt(2)
                tau = fy / (2.0 * a * length)
                return max(math.sqrt(sigma ** 2 + 3.0 * (sigma ** 2 + tau ** 2)) / (weld_fu / (pl["weldBetaW"] * gm2)), sigma / (0.9 * weld_fu / gm2))

            out.append((f"en1993.1-8.4.5.plateweld.{pl['id']}", max(weld_use(load) for load in loads), True))


def base_forces(j):
    """🧱 Anchor tension T and compression C (N) from the base plate statics: T = (M + N z_r) / (z_l + z_r), C = T - N."""
    n, m, zl, zr = j["baseNormalForce"], abs(j["baseMoment"]), j["baseLeverLeft"], j["baseLeverRight"]
    if zl + zr <= 0:
        return max(n, 0.0), max(-n, 0.0)
    t = (m + n * zr) / (zl + zr)
    return (0.0, max(-n, 0.0)) if t <= 0 else (t, max(t - n, 0.0))


def flange_compression(j):
    """🧱 Compression (N) of the left and the right flange T-stub: moment equilibrium about the opposite flange line when the whole section is in compression, else C on the compression side."""
    n, m, zl, zr = j["baseNormalForce"], abs(j["baseMoment"]), j["baseLeverLeft"], j["baseLeverRight"]
    if zl + zr <= 0:
        return 0.0, max(-n, 0.0)
    if (m + n * zr) / (zl + zr) > 0:
        return 0.0, base_forces(j)[1]
    return max((-n * zr - m) / (zl + zr), 0.0), max((m - n * zl) / (zl + zr), 0.0)


def flange_width(doc, j):
    """🧱 Flange width b_fc (mm) of the section of the member of the joint, None while missing."""
    member = next((m for m in doc["members"] if m["id"] == j["memberId"]), None)
    section = next((s for s in doc["sections"] if member and s["id"] == member["sectionId"]), None)
    return section["b"] * 1e3 if section and section["b"] > 0 else None


def required_c(tfc, bfc, bp, area):
    """🧱 Smallest c with (t_fc + 2c) min(b_fc + 2c, B_p) >= area by bisection."""
    if tfc * min(bfc, bp) >= area:
        return 0.0
    lo, hi = 0.0, 1e5
    for _ in range(200):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if (tfc + 2.0 * mid) * min(bfc + 2.0 * mid, bp) < area else (lo, mid)
    return hi


def bearing(b, j, bfc, gm0):
    """🧱 Iterated c-strip of the base plate on grout and concrete: f_jd = beta_j F_Rdu / (b_eff l_eff) with F_Rdu = min(A_c0 f_cd sqrt(A_c1/A_c0), 3 f_cd A_c0), beta_j = 2/3, c = t_p sqrt(f_y / (3 f_jd gamma_M0))."""
    lp, bp, tp, fyp, tfc = j["basePlateLength"] * 1e3, j["plateWidth"] * 1e3, j["plateThickness"] * 1e3, j["plateFy"] / 1e6, j["columnFlangeThickness"] * 1e3
    a, w, h = b["blockLength"] * 1e3, b["blockWidth"] * 1e3, b["blockDepth"] * 1e3
    fcd = b["concreteFck"] / 1e6 / GAMMA_C
    c, f_jd, b1, l1 = tp, 0.0, lp, bp
    for _ in range(8):
        b1, l1 = min(tfc + 2.0 * c, lp), min(bfc + 2.0 * c, bp)
        b2, d2 = min(a, b1 + h, 3.0 * b1), min(w, l1 + h, 3.0 * l1)
        a_c0, a_c1 = b1 * l1, b2 * d2
        f_jd = (2.0 / 3.0) * min(a_c0 * fcd * math.sqrt(a_c1 / a_c0), 3.0 * fcd * a_c0) / (b1 * l1)
        c = tp * math.sqrt(fyp / (3.0 * f_jd * gm0))
    return f_jd, b1, f_jd * b1 * l1, c, (lp, bp, tp, fyp, tfc)


def foundation_rows(doc, p, out):
    """🧱 Rows `grout`, `bearing`, `anchort`, `anchorv`, `cbend`, `tbend`, `mjrd` and `cone` per foundation block (EN 1993-1-8 6.2.2, 6.2.5, 6.2.6.11, 6.2.8.3; EN 1992-4 7.2.1.4)."""
    joints = {j["id"]: j for j in doc["joints"]}
    gm0, gm2 = p["gm0"], p["gm2"]
    for b in doc.get("foundationBlocks", []):
        j = joints.get(b["jointId"])
        bfc = flange_width(doc, j) if j else None
        if j is None or bfc is None or not (b["concreteFck"] > 0 and b["groutFck"] > 0 and j["plateWidth"] > 0 and j["basePlateLength"] > 0 and j["plateThickness"] > 0 and j["plateFy"] > 0 and b["blockLength"] > 0 and b["blockWidth"] > 0):
            continue
        limit = 0.2 * min(j["basePlateLength"], j["plateWidth"])
        u_grout = max(b["groutThickness"] / limit, 0.2 * b["concreteFck"] / b["groutFck"])
        out.append((f"en1993.1-8.6.2.grout.{b['id']}", u_grout, True))
        t = base_forces(j)[0]
        c_ed = max(flange_compression(j))
        f_jd, b_eff, fc_rd, c_final, (lp, bp, tp, fyp, tfc) = bearing(b, j, bfc, gm0)
        grout_ok = u_grout <= 1.0
        if grout_ok and c_ed > 0:
            out.append((f"en1993.1-8.6.2.bearing.{b['id']}", c_ed / fc_rd, True))
        fub = {"4.6": 400.0, "4.8": 400.0, "5.6": 500.0, "5.8": 500.0, "6.8": 600.0, "8.8": 800.0, "10.9": 1000.0}.get(b["anchorClass"], 800.0)
        a_s = b["anchorStressArea"] * 1e6
        count = b["anchorCount"]
        ft_one = 0.9 * fub * a_s / gm2
        if t > 0 and count > 0 and a_s > 0:
            out.append((f"en1993.1-8.6.2.anchort.{b['id']}", t / count / ft_one, True))
        v = joint_ultimate(doc, j, "shear")
        if v > 0 and count > 0 and a_s > 0:
            alpha = 0.44 - 0.0003 * BOLT_FYB_MPA.get(b["anchorClass"], 640.0)
            out.append((f"en1993.1-8.6.2.anchorv.{b['id']}", v / (count * alpha * fub * a_s / gm2) + max(t, 0.0) / (1.4 * count * ft_one), True))
        if grout_ok and c_ed > 0:
            c_req = required_c(tfc, bfc, bp, c_ed / f_jd)
            b_req = tfc + 2.0 * c_req
            t_req = tp * c_req / c_final
            ed, rd = (t_req, tp) if b_req <= lp else (b_req, lp)
            out.append((f"en1993.1-8.6.2.cbend.{b['id']}", ed / rd, True))
        m, e, lb = j["boltToWeb"] * 1e3, j["edgeDistance"] * 1e3, j["anchorLength"] * 1e3
        stub = None
        if min(m, e, tp, a_s, lb) > 0 and count > 0 and j["plateFy"] > 0:
            l_cp, l_nc = 2.0 * math.pi * m, 4.0 * m + 1.25 * e
            l1, l2 = min(l_cp, l_nc), l_nc
            sum_ft = count * ft_one
            prying_arm = min(e, 1.25 * m)
            mp1, mp2 = 0.25 * l1 * tp ** 2 * fyp / gm0, 0.25 * l2 * tp ** 2 * fyp / gm0
            prying = lb <= 8.8 * m ** 3 * a_s / (l1 * tp ** 3)
            ft1, ft2 = (4.0 * mp1 / m, (2.0 * mp2 + prying_arm * sum_ft) / (m + prying_arm)) if prying else (2.0 * mp1 / m, math.inf)
            stub = (min(ft1, ft2, sum_ft), sum_ft)
        if stub and t > 0:
            out.append((f"en1993.1-8.6.2.tbend.{b['id']}", t / stub[0], True))
        if grout_ok and stub and j["baseMoment"] != 0:
            ft = min(stub[0], stub[1])
            n_ed, zl, zr = j["baseNormalForce"], j["baseLeverLeft"] * 1e3, j["baseLeverRight"] * 1e3
            lo, hi = max(-fc_rd, n_ed - ft), min(ft, n_ed + fc_rd)
            m_rd = (hi * (zl + zr) - n_ed * zr) / 1e3 if lo <= hi else 0.0
            out.append((f"en1993.1-8.6.2.mjrd.{b['id']}", abs(j["baseMoment"]) / m_rd if m_rd > 0 else 1e6, True))
        if t > 0 and count > 0 and b["anchorEmbedment"] > 0:
            hef, c1 = b["anchorEmbedment"] * 1e3, b["anchorEdgeDistance"] * 1e3
            ccr = 1.5 * hef
            n0 = CONE_K1 * math.sqrt(b["concreteFck"] / 1e6) * hef ** 1.5
            ratio = (min(c1, ccr) + ccr) / (2.0 * ccr) if c1 > 0 else 1.0
            psi_s = min(0.7 + 0.3 * min(c1, ccr) / ccr, 1.0) if c1 > 0 else 1.0
            n_rk_c = n0 * ratio * psi_s * min(0.5 + hef / 200.0, 1.0)
            out.append((f"en1993.1-8.6.2.cone.{b['id']}", t / count / (n_rk_c / (GAMMA_C * GAMMA_INST)), True))


TEMPS_21 = [10, 0, -10, -20, -30, -40, -50]
LEVELS_21 = [(0.25, "r25"), (0.5, "r50"), (0.75, "r75")]


def table_21():
    import pathlib
    root = next(q for q in pathlib.Path(__file__).resolve().parents if q.name == "📕️norm")
    entries = json.loads((root / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").read_text(encoding="utf-8"))["entries"]
    prefix = "ndp.en1993.1-10.t21."
    return {e["id"][len(prefix):]: e["recommended"] for e in entries if e["id"].startswith(prefix)}


def column_21(cells, pair, key, t_ed):
    """🌡️ One stress column of Table 2.1 at T_Ed by two-point interpolation of the bracketing reference temperatures; None while any cell of the column is not transcribed."""
    values = [cells.get(f"{pair}.{key}.t{t}") for t in TEMPS_21]
    if any(v is None for v in values):
        return None
    if t_ed >= TEMPS_21[0]:
        return values[0]
    for (t0, v0), (t1, v1) in zip(zip(TEMPS_21, values), zip(TEMPS_21[1:], values[1:])):
        if t1 <= t_ed <= t0:
            return v0 + (v1 - v0) * (t0 - t_ed) / (t0 - t1)
    return values[-1]


def limit_21(cells, pair, ratio, t_ed):
    """🌡️ t_max for the stress level: interpolation between the adjacent stress columns when both are transcribed, otherwise the nearest transcribed column at or above the ratio; None outside the table."""
    if ratio > 0.75 + 1e-9 or t_ed < -50.0:
        return None
    cols = [column_21(cells, pair, key, t_ed) for _, key in LEVELS_21]
    at_or_above = [i for i, (level, _) in enumerate(LEVELS_21) if level >= ratio - 1e-9]
    first = at_or_above[0]
    usable = [i for i in at_or_above if cols[i] is not None]
    if not usable:
        return None
    if usable[0] != first or abs(LEVELS_21[first][0] - ratio) < 1e-9 or first == 0 or cols[first - 1] is None:
        return cols[usable[0]]
    lo, hi = LEVELS_21[first - 1][0], LEVELS_21[first][0]
    return cols[first - 1] + (cols[first] - cols[first - 1]) * (ratio - lo) / (hi - lo)


def stress_ratio_21(doc, member, section, material):
    """🌡️ The larger of the entered sigma_Ed / f_y and the elastic corner tension of the member actions under G + psi_1 Q_1 + sum psi_2 Q, by enumeration of every subset and every leading source of the variable actions."""
    if min(section["area"], section["wElY"], section["wElZ"], material["fy"]) <= 0:
        return member["toughnessStressRatio"]
    cases = {c["id"]: c for c in doc["loadCases"]}
    permanent, variable = [], {}
    for row in doc["memberActions"]:
        if row["memberId"] != member["id"] or row["loadCaseId"] not in cases:
            continue
        case, a = cases[row["loadCaseId"]], row["action"]
        corners = [-a["n"] / section["area"] + i * a["my"] / section["wElY"] + j * a["mz"] / section["wElZ"] for i in (1, -1) for j in (1, -1)]
        if case["kind"].lower() == "permanent":
            permanent.append(corners)
        elif case["kind"].lower() != "accidental":
            source = "imposed:" + case["category"] if case["kind"].lower() == "imposed" else case["id"]
            known = variable.setdefault(case["id"], (source, PSI.get(case["category"], (1.0, 1.0, 1.0)), [0.0] * 4))
            known[2][:] = [x + y for x, y in zip(known[2], corners)]
    worst = member["toughnessStressRatio"] * material["fy"]
    for acting in itertools.product((False, True), repeat=len(variable)):
        rows = [v for on, v in zip(acting, variable.values()) if on]
        for lead in {s for s, _, _ in rows} or {None}:
            worst = max(worst, *(sum(p[k] for p in permanent) + sum(psi[1 if s == lead else 2] * c[k] for s, psi, c in rows) for k in range(4)))
    return worst / material["fy"]


def toughness_rows(doc):
    """🌡️ EN 1993-1-10 2.1 per member: t / t_max at T_Ed = T_md + the shifts (cold forming dT = -3 * 100 t / (2 r)) from the registry table, by independent lookup; members whose column or stress level is not covered carry no row."""
    cells = table_21()
    sections = {x["id"]: x for x in doc["sections"]}
    materials = {x["id"]: x for x in doc["materials"]}
    out = []
    for m in doc["members"]:
        sec, mat = sections.get(m["sectionId"]), materials.get(m["materialId"])
        if not sec or not mat:
            continue
        t = max(sec["tf"], sec["tw"]) * 1e3
        cold = -3.0 * 100.0 * t / (2.0 * m["coldFormingRadius"] * 1e3) if m["coldFormingRadius"] > 0 else 0.0
        t_ed = m["designTemperature"] + m["radiationShift"] + m["stressShift"] + m["marginShift"] + m["strainRateShift"] + cold
        pair = f"{mat['grade'].lower()}-{mat['subgrade'].lower()}"
        if not mat["subgrade"] or not any(k.startswith(pair + ".") for k in cells):
            continue
        t_max = limit_21(cells, pair, stress_ratio_21(doc, m, sec, mat), t_ed)
        if t_max is not None:
            out.append((f"en1993.1-10.t.{m['id']}", t / t_max, True))
    return out


def plate_toughness_rows(doc):
    """🧊 EN 1993-1-10 2.1 per plated panel: t / t_max of its own grade at the entered T_Ed (shifts included) in the highest stress column 0.75 f_y(t); open with the missing field names when grade or sub-grade is not given, when Table 2.1 has no value, or when it holds at an assumed 0 °C but not at -50 °C."""
    cells, out = table_21(), []
    for p in doc["platedPanels"]:
        row, t = f"en1993.1-10.plate.{p['id']}", p["thickness"] * 1e3
        missing = [k for k in ("steelGrade", "steelSubgrade") if not p[k].strip()]
        limit = lambda t_ed: limit_21(cells, f"{p['steelGrade'].lower()}-{p['steelSubgrade'].lower()}", 0.75, t_ed)
        listed = not missing and any(k.startswith(f"{p['steelGrade'].lower()}-{p['steelSubgrade'].lower()}.") for k in cells)
        t_max = limit(p["designTemperature"]) if listed else None
        if t_max is None:
            out.append((row, 0.0, "unverifiedBasis", missing))
            continue
        coldest = limit(-50.0)
        assumed = p["designTemperature"] == 0 and t <= t_max and (coldest is None or t > coldest)
        out.append((row, t / t_max, "fail" if t > t_max else "unverifiedBasis", ["designTemperature"] if assumed else []))
    return out


def trough_rows(doc):
    """🌉 Decks whose troughs between the cross beams are not verified (EN 1993-2): the entered cross beam spacing enters no check, which stays visible as an open row."""
    return [(f"en1993.2.9.4.trough.span.{b['id']}", 0.0, "unverifiedBasis", ["crossbeamSpacing"]) for b in doc["bridgeFatigue"] if b["deckThickness"] > 0 or b["crossbeamSpacing"] > 0]


def assumed_warm(doc):
    """❄️ Toughness rows that hold with T_md = 0 °C or a radiation loss of 0 K but not at T_Ed = -50 °C, the lowest column of Table 2.1: a temperature that was never entered is stored as 0, so they stay open. The lowest service temperature of the national annex is not available, and -50 °C covers every value of the table."""
    cells, sections, materials = table_21(), {x["id"]: x for x in doc["sections"]}, {x["id"]: x for x in doc["materials"]}
    held = {i for i, u, _ in toughness_rows(doc) if u <= 1.0}
    out = set()
    for m in doc["members"]:
        if any(m[field] == 0 for field in ("designTemperature", "radiationShift")) and f"en1993.1-10.t.{m['id']}" in held:
            sec, mat = sections[m["sectionId"]], materials[m["materialId"]]
            coldest = limit_21(cells, f"{mat['grade'].lower()}-{mat['subgrade'].lower()}", stress_ratio_21(doc, m, sec, mat), -50.0)
            if coldest is None or max(sec["tf"], sec["tw"]) * 1e3 > coldest:
                out.add(f"en1993.1-10.t.{m['id']}")
    return out


def tower_rows(doc, p):
    """🗼 EN 1993-3-1 tower leg rows: flexural buckling N_Ed/N_b,Rd (y-y; both principal axes for angles) with the wind amplification max(c_f c_d, 1), tension N_Ed A f_y/gamma_M0 with the same amplification, and the worst EN 1993-1-1 6.2.9 interaction over the combinations of the leg force with M_y, M_z of the member rows of the same load cases, only when they carry bending."""
    rows = []
    cases = {c["id"]: c for c in doc["loadCases"]}
    zero = {k: 0.0 for k in ("n", "vy", "vz", "my", "mz", "t")}
    for tower in doc.get("towerLegs", []):
        member = next((m for m in doc["members"] if m["id"] == tower["memberId"]), None)
        section = next((s for s in doc["sections"] if member and s["id"] == member["sectionId"]), None)
        material = next((m for m in doc["materials"] if member and m["id"] == member["materialId"]), None)
        if section is None or material is None or route_open(section):
            continue
        fy, e = material["fy"], material["eModulus"]
        forces = [(cases[a["loadCaseId"]], dict(zero, n=a["force"])) for a in tower["actions"] if a["loadCaseId"] in cases]
        uls, _ = combos(doc, None, forces=forces)
        lam1 = math.pi * math.sqrt(e / fy)
        axes = (("y", member["bucklingLengthY"], section["iy"]), ("z", member["bucklingLengthZ"], section["iz"]))
        twist = math.sqrt(section["area"] * fy / FAMILIES.twisting_critical_force(section, member["bucklingLengthY"], member["bucklingLengthZ"], e))
        chi_min = min(chi(length / math.sqrt(i_moment / section["area"]) / lam1, buckling_curve(section, axis == "y", fy)) for axis, length, i_moment in axes)
        chi_min = min(chi_min, chi(twist, buckling_curve(section, False, fy)))
        amp = max(tower["forceCoefficient"] * tower["dynamicFactor"], 1.0)
        n_b = chi_min * section["area"] * fy / p["gm1"] / amp
        n_t = min(section["area"] * fy / p["gm0"], 0.9 * section["areaNet"] * material["fu"] / p["gm2"]) / amp
        acting = FAMILIES.action_cites(doc, [a["loadCaseId"] for a in tower["actions"]])
        rows.append((f"en1993.3-1.tower.{tower['id']}", max((r["n"] / n_b if r["n"] >= 0 else -r["n"] / n_t for r in uls), default=0.0), ["ndp.en1993.gamma-m1"] + acting))
        bending = [(cases[r["loadCaseId"]], {**r["action"], "n": 0.0}) for r in doc["memberActions"] if r["memberId"] == member["id"] and r["loadCaseId"] in cases]
        joined, _ = combos(doc, None, forces=forces + bending)
        if not any(r["my"] or r["mz"] for r in joined):
            continue
        cls = section_class(section, fy)
        a_res = effective_area(section, fy) if cls == 4 else section["area"]
        w_y = section["wPlY"] if cls <= 2 else section["wElY"] if cls == 3 else section["wElY"] * min(a_res / section["area"], 1.0)
        w_z = section["wPlZ"] if cls <= 2 else section["wElZ"] if cls == 3 else section["wElZ"] * min(a_res / section["area"], 1.0)
        eta = max(mn_eta(abs(r["n"]), abs(r["my"]), abs(r["mz"]), a_res * fy / p["gm0"], w_y * fy / p["gm0"], w_z * fy / p["gm0"], section["area"], section["b"], section["tf"], cls, section["kind"]) for r in joined)
        rows.append((f"en1993.3-1.tower.nm.{tower['id']}", eta, ["ndp.en1993.gamma-m0"] + acting))
    return rows


def open_rows(doc):
    """🚫 Rows without a resistance, so with an unverified basis: a hollow member or tower leg whose fabrication route is open (no Table 6.2 curve) and the lateral-torsional buckling of an angle beam (EN 1993-1-1 6.3.2 and Table 6.4 cover I and H sections only)."""
    cases = {c["id"]: c for c in doc["loadCases"]}
    rows = []
    for member in doc["members"]:
        section = next((s for s in doc["sections"] if s["id"] == member["sectionId"]), None)
        if section is None:
            continue
        if route_open(section):
            rows.append(f"en1993.6.3.1.route.{member['id']}")
            rows += [f"en1993.3-1.tower.{t['id']}" for t in doc["towerLegs"] if t["memberId"] == member["id"]]
        elif section["kind"] == "Angle" and member["memberType"].lower() not in ("column", "brace", "tie"):
            actions = [r for r in doc["memberActions"] if r["memberId"] == member["id"] and r["loadCaseId"] in cases]
            lead = [r["loadCaseId"] for r in actions if cases[r["loadCaseId"]]["kind"].lower() not in ("permanent", "prestress")]
            ids = [f"uls-6.10{x}-{c}" for c in lead for x in "ab"] if lead else ["uls-g"]
            rows += [f"en1993.6.3.2.mb.{i}" for i in ids if any(abs(r["action"]["my"]) > 0 for r in actions)]
    return [{"id": i, "utilization": 0.0, "status": "unverifiedBasis"} for i in rows]


def evaluate(doc):
    """🚦️ The check rows of every member and joint of a snapshot; a row that holds only with a stand-in is open."""
    out, twin = verdicts(doc), STAND_INS.cautious(doc)
    needed = {check for check, _, favourable in STAND_INS.rows(doc) if favourable}
    if twin:
        unsafe = [not row["utilization"] <= 1.0 + 1e-9 for row in verdicts(twin)["checks"]]
        assert len(unsafe) == len(out["checks"]), "the cautious document has other rows"
    else:
        unsafe = [False] * len(out["checks"])
    for row, fails in zip(out["checks"], unsafe):
        holds = row.get("status", "pass" if row["utilization"] <= 1.0 else "fail") in ("pass", "warning", "unverifiedBasis") and row["utilization"] <= 1.0 + 1e-9
        row["cautiousFails"] = holds and fails
        if holds and (fails or row["id"] in needed):
            row["status"] = "unverifiedBasis"
    return out


def largest_values(s):
    """📐️ The largest section values (m) the dimensions of an I section or a tube allow, by direct integration of the plates, the fillets and the corners taken sharp for tubes; I_t of I sections by El Darwish and Johnston."""
    h, b, tw, tf, r, kind = (s[k] for k in ("h", "b", "tw", "tf", "r", "kind"))
    if min(h, b, tw, tf) <= 0 or kind == "Angle" or 2 * max(tf, tw) >= min(h, b if kind != "Chs" else h):
        return {}
    if kind in ("RolledI", "WeldedI"):
        web, spandrel = h - 2 * tf, (1 - math.pi / 4) * r * r
        away = (10 - 3 * math.pi) / (12 - 3 * math.pi) * r
        own = (1 / 3 - math.pi / 16 - 1 / (9 * (4 - math.pi))) * r ** 4
        z, y = web / 2 - away, tw / 2 + away
        area = 2 * b * tf + web * tw + 4 * spandrel
        i_y = 2 * (b * tf ** 3 / 12 + b * tf * ((h - tf) / 2) ** 2) + tw * web ** 3 / 12 + 4 * (own + spandrel * z * z)
        i_z = 2 * tf * b ** 3 / 12 + web * tw ** 3 / 12 + 4 * (own + spandrel * y * y)
        share = -0.042 + 0.2204 * tw / tf + 0.1355 * r / tf - 0.0865 * r * tw / tf ** 2 - 0.0725 * (tw / tf) ** 2
        core = ((tf + r) ** 2 + (r + tw / 4) * tw) / (2 * r + tf)
        i_t = 2 / 3 * b * tf ** 3 * (1 - 0.63 * tf / b) + web * tw ** 3 / 3 + 2 * share * core ** 4
        a_vz = 1.2 * web * tw if kind == "WeldedI" else math.inf
        return {"area": area, "iy": i_y, "iz": i_z, "wElY": 2 * i_y / h, "wElZ": 2 * i_z / b, "wPlY": b * tf * (h - tf) + tw * web ** 2 / 4 + 4 * spandrel * z, "wPlZ": tf * b * b / 2 + web * tw * tw / 4 + 4 * spandrel * y, "it": i_t, "iw": i_z * (h - tf) ** 2 / 4, "shearAreaZ": a_vz, "shearAreaY": 2 * b * tf}
    t = max(tf, tw)
    if kind == "Hss":
        hi, bi = h - 2 * t, b - 2 * t
        area, i_y, i_z = h * b - hi * bi, (b * h ** 3 - bi * hi ** 3) / 12, (h * b ** 3 - hi * bi ** 3) / 12
        return {"area": area, "iy": i_y, "iz": i_z, "wElY": 2 * i_y / h, "wElZ": 2 * i_z / b, "wPlY": (b * h * h - bi * hi * hi) / 4, "wPlZ": (h * b * b - hi * bi * bi) / 4, "it": 4 * ((h - t) * (b - t)) ** 2 * t / (2 * (h + b - 2 * t)), "shearAreaZ": area * h / (h + b), "shearAreaY": area * b / (h + b)}
    d = h - 2 * t
    area, i, w = math.pi * (h * h - d * d) / 4, math.pi * (h ** 4 - d ** 4) / 64, (h ** 3 - d ** 3) / 6
    return {"area": area, "iy": i, "iz": i, "wElY": 2 * i / h, "wElZ": 2 * i / h, "wPlY": w, "wPlZ": w, "it": 2 * i, "shearAreaZ": 2 * area / math.pi, "shearAreaY": 2 * area / math.pi}


def chord_values(r):
    """🪜️ Area and second moment about the weak axis of a chord with sharp corners from its plates."""
    d, b, tf, tw = r["chordDepth"], r["chordWidth"], r["chordFlangeThickness"], r["chordWebThickness"]
    shape = r["chordShape"]
    if shape in ("Channel", "I") and tf > 0 and tw > 0 and 2 * tf < d and tw < b:
        web = d - 2 * tf
        area = 2 * b * tf + web * tw
        if shape == "I":
            return area, 2 * tf * b ** 3 / 12 + web * tw ** 3 / 12
        centre = (2 * b * tf * b / 2 + web * tw * tw / 2) / area
        return area, 2 * (tf * b ** 3 / 12 + b * tf * (b / 2 - centre) ** 2) + web * tw ** 3 / 12 + web * tw * (tw / 2 - centre) ** 2
    if shape == "Rhs" and tf > 0 and 2 * tf < min(d, b):
        return d * b - (d - 2 * tf) * (b - 2 * tf), (d * b ** 3 - (d - 2 * tf) * (b - 2 * tf) ** 3) / 12
    if shape == "Chs" and tf > 0 and 2 * tf < d:
        return math.pi * (d * d - (d - 2 * tf) ** 2) / 4, math.pi * (d ** 4 - (d - 2 * tf) ** 4) / 64
    return None


def governing(doc):
    """⚖️ The snapshot with the smaller value wherever two entries describe the same steel and the entered one is more than 5 % larger."""
    doc, slack = json.loads(json.dumps(doc)), 1.05
    for s in doc["sections"]:
        values = largest_values(s)
        for key, most in values.items():
            if s[key] > slack * most > 0:
                s[key] = most
        if values:
            s["areaNet"] = min(s["areaNet"], s["area"]) if s["area"] == values["area"] else s["areaNet"]
    shape = {m["id"]: next((s for s in doc["sections"] if s["id"] == m["sectionId"]), None) for m in doc["members"]}
    for r in doc.get("builtUpMembers", []):
        for key, most in zip(("chordArea", "chordInertia"), chord_values(r) or ()):
            r[key] = most if r[key] > slack * most else r[key]
    pairs = [(c, k, own) for c in doc.get("craneRunways", []) for k, own in (("webThickness", "tw"), ("flangeThickness", "tf"))]
    pairs += [(j, "columnFlangeThickness", "tf") for j in doc["joints"] if j["kind"] == "BasePlate"]
    for row, key, own in pairs:
        section = shape.get(row["memberId"])
        if section and row[key] > slack * section[own] > 0:
            row[key] = section[own]
    return doc


def verdicts(doc):
    """⚖️ The check rows of a snapshot; of two entries for the same steel the smaller one counts."""
    doc = governing(doc)
    p = PARAMS[doc["annex"].lower()]
    rows = [r for m in doc["members"] for r in member_checks(doc, m, p)]
    entries = FAMILIES.registry()
    member_status = lambda i, u, cites, estimated: "unverifiedBasis" if estimated and u <= 1.0 + 1e-9 else FAMILIES.verdict(u, FAMILIES.cited(i, cites), entries, doc["annex"])
    checks = [{"id": i, "utilization": u, "status": member_status(i, u, cites, estimated)} for i, u, cites, estimated in rows]
    for i, u in (r for j in doc["joints"] for r in joint_checks(doc, j, p)):
        cite = "ndp.en1993.gamma-m3" if ".3.9.slip." in i else "ndp.en1993.gamma-m2"
        checks.append({"id": i, "utilization": u, "status": FAMILIES.verdict(u, FAMILIES.cited(i, [cite]), entries, doc["annex"])})
    checks += [{"id": i, "utilization": u, "status": FAMILIES.verdict(u, FAMILIES.cited(i, cites), entries, doc["annex"])} for i, u, cites in tower_rows(doc, p) + stainless_rows(doc)]
    plates = []
    plate_rows(doc, p, plates)
    foundation_rows(doc, p, plates)
    plates += toughness_rows(doc)
    status = lambda u, cites: "fail" if u > 1.0 + 1e-9 else "unverifiedBasis" if cites else "pass"
    checks = checks + [{"id": i, "utilization": u, "status": status(u, cites)} for i, u, cites in plates] + open_rows(doc) + FAMILIES.evaluate(doc, combos, p, section_class) + SECOND_WAVE.evaluate(doc, sys.modules[__name__], FAMILIES, p)
    blocked = FORGOTTEN.blocked(doc) | assumed_warm(doc)
    torsion = {m["id"] for m in doc["members"] if f"en1993.input.members.{m['id']}.torque" in dict(FORGOTTEN.rows(doc))}
    for check in checks:
        if check.get("status", "pass" if check["utilization"] <= 1.0 else "fail") in ("pass", "warning") and (check["id"] in blocked or torsion and check["id"].startswith("en1993.6.2.7.w.")):
            check["status"] = "unverifiedBasis"
    checks += [{"id": i, "utilization": 0.0, "status": s} for i, s in FORGOTTEN.unloaded(doc)]
    checks += [{"id": i, "utilization": u, "status": s} for i, u, s, _ in plate_toughness_rows(doc) + trough_rows(doc)]
    return {"checks": checks + [{"id": i, "utilization": 0.0, "status": "unverifiedBasis"} for i, _ in FORGOTTEN.rows(doc)]}


def self_check_effective_section():
    """🧪 W_eff,y of the slender welded I of the class 4 documents against the second moment of the same effective plate strips integrated by `sectionproperties` (shapely union of the strips)."""
    from shapely.geometry import box
    from sectionproperties.pre.geometry import Geometry
    from sectionproperties.analysis import Section

    section = dict(h=0.60, b=0.20, tw=0.006, tf=0.008)
    fy = 355e6
    eps = epsilon(fy)
    h, b, tw, tf = section["h"], section["b"], section["tw"], section["tf"]
    hw, c = h - 2 * tf, (b - tw) / 2
    rho_f = rho_outstand(c / tf / (28.4 * eps * math.sqrt(0.43)))
    rho_w = rho_internal_psi(hw / tw / (28.4 * eps * math.sqrt(23.9)), -1.0)
    b_eff = rho_w * hw / 2
    x0, x1 = b / 2 - tw / 2, b / 2 + tw / 2
    strips = [
        box(x0 - rho_f * c, h - tf, x1 + rho_f * c, h),
        box(0, 0, b, tf),
        box(x0, h - tf - 0.4 * b_eff, x1, h - tf),
        box(x0, h / 2, x1, h / 2 + 0.6 * b_eff),
        box(x0, tf, x1, h / 2),
    ]
    geometry = Geometry(strips[0].union(strips[1]).union(strips[2]).union(strips[3]).union(strips[4]))
    geometry.create_mesh(mesh_sizes=[1e-6])
    analysis = Section(geometry)
    analysis.calculate_geometric_properties()
    ixx = analysis.get_ic()[0]
    ytop = h - analysis.get_c()[1]
    theirs = ixx / max(ytop, analysis.get_c()[1])
    ours = effective_bending_modulus(dict(h=h, b=b, tw=tw, tf=tf), fy)
    assert abs(ours - theirs) <= 1e-3 * ours, (ours, theirs)
    return {"wEff": ours, "sectionproperties": theirs}


def self_check_annex_b():
    """🧪 Worked example E06 of the target specification (HEB 240 S355, L = 4 m pinned, N = 800 kN, M_y = 100 kNm at one end): k_yy = 0.6446, k_zy = 0.9163 and the EN utilisations 0.4138 and 0.5857 of equations 6.61 and 6.62."""
    n_rk, my_rk = 3763.0e3, 373.8e3
    chi_y, chi_z, chi_lt = 0.8807, 0.6243, 1.0
    value = interaction_annex_b(800e3, 100e3, 0.0, n_rk, my_rk, 1e12, chi_y, chi_z, chi_lt, 0.5079, 0.8605, 0.6, 0.6, 0.6, 1, True, 1.0)
    ny, nz = 800e3 / (chi_y * n_rk), 800e3 / (chi_z * n_rk)
    kyy = 0.6 * (1 + (0.5079 - 0.2) * ny)
    kzy = 1 - 0.1 * 0.8605 / 0.35 * nz
    assert abs(kyy - 0.6446) < 1e-3 and abs(kzy - 0.9163) < 1e-3, (kyy, kzy)
    u61, u62 = ny + kyy * 100e3 / my_rk, nz + kzy * 100e3 / my_rk
    assert abs(u61 - 0.4138) < 1e-3 and abs(u62 - 0.5857) < 1e-3 and abs(value - max(u61, u62)) < 1e-9, (u61, u62, value)
    return {"u61": u61, "u62": u62}


def self_check_fixture_sections():
    """🧪 Area and second moments of every rolled I section of the committed oracle documents against `sectionproperties` (`i_section` with the root radius); the code shear areas of 6.2.6(3) are an approximation of the elastic shear area and are not compared."""
    import pathlib
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import i_section

    seen = {}
    documents = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "📄️oracle-documents"
    for path in sorted(documents.glob("*/🔣️.json")):
        for s in json.loads(path.read_text(encoding="utf-8"))["sections"]:
            if s["kind"] == "RolledI" and s["id"] not in seen:
                geometry = i_section(d=s["h"] * 1e3, b=s["b"] * 1e3, t_f=s["tf"] * 1e3, t_w=s["tw"] * 1e3, r=s["r"] * 1e3, n_r=16)
                geometry.create_mesh(mesh_sizes=[20.0])
                section = Section(geometry)
                section.calculate_geometric_properties()
                ixx, iyy, _ = section.get_ic()
                theirs = {"area": section.get_area() / 1e6, "iy": ixx / 1e12, "iz": iyy / 1e12}
                for key, value in theirs.items():
                    assert abs(s[key] - value) <= 5e-3 * value, (s["id"], key, s[key], value)
                seen[s["id"]] = theirs
            if s["kind"] in ("Angle", "Chs") and f"{path.parent.name}/{s['id']}" not in seen:
                from sectionproperties.pre.library import angle_section, circular_hollow_section
                wall = max(s["tw"], s["tf"]) * 1e3
                geometry = angle_section(d=max(s["h"], s["b"]) * 1e3, b=min(s["h"], s["b"]) * 1e3, t=wall, r_r=0, r_t=0, n_r=1) if s["kind"] == "Angle" else circular_hollow_section(d=s["h"] * 1e3, t=wall, n=128)
                geometry.create_mesh(mesh_sizes=[wall / 3])
                section = Section(geometry)
                section.calculate_geometric_properties()
                if s["kind"] == "Angle":
                    i11, i22 = section.get_ip()
                    theirs = {"area": section.get_area() / 1e6, "iy": i11 / 1e12, "iz": i22 / 1e12}
                else:
                    ixx, iyy, _ = section.get_ic()
                    theirs = {"area": section.get_area() / 1e6, "iy": ixx / 1e12, "iz": iyy / 1e12}
                for key, value in theirs.items():
                    assert abs(s[key] - value) <= 5e-3 * value, (s["id"], key, s[key], value)
                seen[f"{path.parent.name}/{s['id']}"] = theirs
    return seen


def self_check_combination():
    """🧮️ The combination enumeration of this oracle against the hand-computed EN 1990 vectors of the norm registry (`📇️registry/🧮️combination-vectors`): both extremes of every effect, every interaction and every utilisation in the fundamental (6.10, 6.10a, 6.10b), accidental (6.11b) and characteristic (6.14b) situations, and none of the values the vectors list as the result of a wrong rule. The checks use Eq. 6.10 only, so its extremes also have to cover those of the pair 6.10a/b. EN 1993 has no equilibrium, seismic, frequent or quasi-permanent check. Returns the number of compared values and traps."""
    root = next(q for q in pathlib.Path(__file__).resolve().parents if q.name == "📕️norm") / "📇️registry" / "🧮️combination-vectors" / "🧫️fixtures"
    names = {"fundamental": "uls", "fundamentalA": "uls", "fundamentalB": "uls", "accidental": "accidental", "characteristic": "sls"}
    compared = {"values": 0, "traps": 0, "covered": 0}
    same = lambda a, b: abs(a - b) <= 1e-9 * max(abs(b), 1.0)
    for path in (root / "🔣️.json", root / "➗️reduced-permanent" / "🔣️.json"):
        vectors = json.loads(path.read_text(encoding="utf8"))
        fundamental = vectors["factors"]["fundamental"]
        for case in vectors["cases"]:
            if any(load["class"] not in ("permanent", "variable", "accidental") for load in case["loads"]):
                continue
            actions = [(load["source"], load["class"], load["psi"]) for load in case["loads"]]
            weights = {i["id"]: i["weights"] for i in case["interactions"]}

            def found(situation):
                xi = vectors["factors"]["xi"] if situation == "fundamentalB" else 1.0
                rows = combination_factors(actions, xi * fundamental["permanentSup"], fundamental["permanentInf"], fundamental["variable"], situation == "fundamentalA")
                values = [{e["id"]: sum(f * e["characteristic"].get(load["id"], 0.0) for f, load in zip(factors, case["loads"])) for e in case["effects"]} for name, factors in rows if name == names[situation]]
                out = {(e["id"], side): pick(v[e["id"]] for v in values) for e in case["effects"] for side, pick in (("max", max), ("min", min))}
                return out | {(i, "max"): max(sum(w * v[k] for k, w in terms.items()) for v in values) for i, terms in weights.items()}

            for situation in (s for s in case["situations"] if s["situation"] in names):
                ours = found(situation["situation"])
                expected = {(i, side): e[side]["value"] for i, e in situation["effects"].items() for side in ("max", "min")} | {(i, "max"): e["value"] for i, e in situation["interactions"].items()}
                for i, r in situation["resistances"].items():
                    ours[i, "utilisation"] = max(ours[i, "max"] / r["positive"], -ours[i, "min"] / r["negative"])
                    expected[i, "utilisation"] = situation["utilisations"][i]
                assert set(expected) <= set(ours), (case["id"], set(expected) - set(ours))
                assert all(same(ours[k], v) for k, v in expected.items()), (case["id"], situation["situation"], ours, expected)
                compared["values"] += len(expected)
                for trap in (t for t in case["traps"] if t["situation"] == situation["situation"]):
                    assert not same(ours[trap["target"], trap["side"]], trap["value"]), (case["id"], trap)
                    compared["traps"] += 1
                if situation["situation"] in ("fundamentalA", "fundamentalB"):
                    single = found("fundamental")
                    assert all(single[k] >= v - 1e-9 if k[1] == "max" else single[k] <= v + 1e-9 for k, v in expected.items() if k[1] != "utilisation"), (case["id"], situation["situation"])
                    compared["covered"] += len(situation["effects"])
    assert compared["values"] >= 60 and compared["traps"] >= 10, compared
    return compared


def self_check_deflection_shapes():
    """📐 The integrated deflection coefficients against the closed forms: 1/8 (uniform moment), 5/48 (parabola), a cantilever 1/2 (end moment), 1/4 (uniform load) and 1/3 (end load)."""
    cases = {("Uniform", "Fork"): 1 / 8, ("Parabolic", "Fork"): 5 / 48, ("Uniform", "Cantilever"): 1 / 2, ("Parabolic", "Cantilever"): 1 / 4, ("Linear", "Cantilever"): 1 / 3}
    ours = {key: deflection_coefficient({"momentDiagram": key[0], "warpingSupport": key[1], "endMomentRatioPsi": 0.0}) for key in cases}
    assert all(abs(ours[k] - v) <= 1e-4 * v for k, v in cases.items()), ours
    return {"/".join(k): v for k, v in ours.items()}


def self_check_names():
    """🏷️ A document that ends in `-pass` or `-compliant` has no failed row, one that ends in `-fail` at least one."""
    root = pathlib.Path(__file__).resolve().parents[2]
    counts = {"pass": 0, "fail": 0}
    for path in sorted([*(root / "🧪️tests" / "🧫️fixtures" / "📄️oracle-documents").glob("*/🔣️.json"), *(root / "🖼️assets").glob("*/snapshot.json")]):
        name = path.parent.name
        kind = "fail" if name.endswith("-fail") or "-fail-" in name else "pass" if name.endswith(("-pass", "-compliant")) else None
        if kind:
            failed = [c["id"] for c in evaluate(json.loads(path.read_text(encoding="utf-8")))["checks"] if c.get("status") == "fail"]
            assert bool(failed) == (kind == "fail"), (name, failed)
            counts[kind] += 1
    assert counts == {"pass": 3, "fail": 18}, counts
    return counts


def self_check_zero_notes():
    """🔕 Replays the shared vectors of a 0 beside other actions, of members without any action and of an assumed minimum temperature of 0 °C on the full showcase."""
    import copy
    import pathlib
    root = pathlib.Path(__file__).resolve().parents[2]
    vectors = json.loads((root / "🧬️schema" / "💡️inferences" / "⚖️checks" / "🧪️tests" / "🔕️zero-notes" / "🔣️.json").read_text(encoding="utf-8"))
    base = json.loads((root / "🧪️tests" / "🧫️fixtures" / "🎪️showcase" / "🔣️.json").read_text(encoding="utf-8"))

    def edited(case):
        doc = copy.deepcopy(base)
        for edit in case["edits"]:
            rows = doc[edit["collection"]]
            if edit.get("remove"):
                rows[:] = [r for r in rows if r[edit["key"]] != edit["row"]]
                continue
            row = next(r for r in rows if r["id"] == edit["row"])
            for field, value in edit["set"].items():
                row[field] = {**row[field], **value} if isinstance(value, dict) else value
        return doc

    for case in vectors["notes"]:
        assert FORGOTTEN.notes(edited(case), case["member"], case["check"].rstrip(".")) == (case["en"], case["de"]), case["name"]
    for case in vectors["unloaded"]:
        assert dict(FORGOTTEN.unloaded(edited(case)))[case["check"]] == case["status"], case["name"]
    for case in vectors["temperature"]:
        doc = edited(case)
        utilisation = {i: u for i, u, _ in toughness_rows(doc)}[case["check"]]
        assert abs(utilisation - case["utilisation"]) < 1e-9 and (case["check"] in assumed_warm(doc)) == case["open"], case["name"]
    for case in vectors["fields"]:
        rows = {i: (u, status, named) for i, u, status, named in plate_toughness_rows(edited(case)) + trough_rows(edited(case))}
        utilisation, status, named = rows.get(case["check"], (None, None, []))
        assert status == case["status"] and named == case["named"], case["name"]
        assert case["utilisation"] is None or abs(utilisation - case["utilisation"]) < 1e-9, case["name"]
    return {key: len(rows) for key, rows in vectors.items() if key != "document"}


def self_check_stand_ins():
    """🧩️ Replays the shared stand-in vectors on the full showcase: every emptied field is found for its checks with the same verdict on its direction, and every zero ratio or height opens a check that fails with the unfavourable value."""
    import copy
    import pathlib
    root = pathlib.Path(__file__).resolve().parents[2]
    vectors = json.loads((root / "🧬️schema" / "💡️inferences" / "⚖️checks" / "🧪️tests" / "🧩️stand-ins" / "🔣️.json").read_text(encoding="utf-8"))
    base = json.loads((root / "🧪️tests" / "🧫️fixtures" / "🎪️showcase" / "🔣️.json").read_text(encoding="utf-8"))

    def edited(case):
        doc = copy.deepcopy(base)
        for edit in case["edits"]:
            row = next(r for r in doc[edit["collection"]] if r["id"] == edit["row"])
            for field, value in edit["set"].items():
                row[field] = {**row[field], **value} if isinstance(value, dict) else value
        return doc

    for case in vectors["fields"]:
        found = {(check, path): favourable for check, path, favourable in STAND_INS.rows(edited(case))}
        assert all(found.get((check, case["path"])) == case["favourable"] for check in case["checks"]), case["name"]
    for row in vectors["boltAreas"]:
        assert math.isclose(stress_area_mm2(row["diameter"]), row["area"], rel_tol=1e-9) and STAND_INS.standard_size(row["diameter"] / 1e3) == row["standard"], row
    for case in vectors["cautious"]:
        doc = edited(case)
        rows, warm = [r for r in evaluate(doc)["checks"] if r["id"].startswith(case["family"])], assumed_warm(doc)
        assert any(r["utilization"] <= 1.0 and r["status"] == "unverifiedBasis" and (r["cautiousFails"] or r["id"] in warm) for r in rows), case["name"]
    assert not any(r["cautiousFails"] for r in evaluate(base)["checks"])
    return {key: len(vectors[key]) for key in ("fields", "boltAreas", "cautious")}


def self_check():
    """🧪 5 M L²/(48 E I) of the deflection against a PyNite simply supported beam under the uniform load q = 8 M / L²."""
    from Pynite import FEModel3D

    length, e, i_y, m_ed = 6.0, 210e9, 1.0e-4, 80e3
    model = FEModel3D()
    model.add_material("S", e, 81e9, 0.3, 7850)
    for name, x in (("A", 0.0), ("B", length)):
        model.add_node(name, x, 0, 0)
    model.add_section("Sec", 0.01, i_y, i_y, 1e-6)
    model.add_member("M", "A", "B", "S", "Sec")
    model.def_support("A", True, True, True, True, False, False)
    model.def_support("B", False, True, True, False, False, False)
    model.add_member_dist_load("M", "Fy", -8 * m_ed / length ** 2, -8 * m_ed / length ** 2)
    model.analyze()
    theirs = abs(model.members["M"].deflection("dy", 0.5 * length))
    ours = 5 * m_ed * length ** 2 / (48 * e * i_y)
    assert abs(ours - theirs) <= 5e-3 * ours, (ours, theirs)
    annex_b = self_check_annex_b()
    print(json.dumps({"deflection": ours, "pyNite": theirs, "annexB": annex_b, "zeroNotes": self_check_zero_notes(), "standIns": self_check_stand_ins(), "combinationVectors": self_check_combination(), "deflectionShapes": self_check_deflection_shapes(), "effectiveSection": self_check_effective_section(), "fixtureSections": self_check_fixture_sections(), "names": self_check_names(), "families": FAMILIES.self_check(), "secondWave": SECOND_WAVE.self_check(), "memberClauses": _sibling("../🧱️member-clauses").self_check(sys.modules[__name__])}))


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        self_check()
    else:
        paths = [a for a in sys.argv[1:] if not a.startswith("--")]
        print(json.dumps(evaluate(json.load(open(paths[0], encoding="utf8") if paths else sys.stdin))))
