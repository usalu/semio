#!/usr/bin/env python3
"""🐍️ Independent EN 1990 compliance oracle (Python, scipy).

Nothing is imported from or transliterated out of the Rust kernel. Combinations are enumerated by brute force with itertools
(every choice of active exclusive group and of leading unit, with the equation written out term by term from EN 1990 6.4.3);
Phi, Phi^-1, Gumbel, lognormal and Weibull come from scipy.stats; FORM is an optimisation of the design point in standard
normal space (scipy.optimize) cross-checked against exact failure-probability integration (scipy.integrate); Palmgren-Miner
uses the S-N curve of EN 1993-1-9 evaluated point by point. Usage: `python -I 🐍️.py catalogue <fixture.json>` and
`python -I 🐍️.py snapshot` (snapshot JSON on stdin); both print JSON.
"""
import importlib.util
import itertools
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy import integrate, optimize, stats

N = stats.norm

_FACTORS_PATH = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py").is_file())
_SPEC = importlib.util.spec_from_file_location("action_factors", _FACTORS_PATH)
FACTORS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(FACTORS)
ANNEXES = ("En", "De")
PSI_KEYS = ['residential', 'office', 'congregation', 'retail', 'storage', 'traffic_light', 'traffic_heavy', 'roof', 'snow', 'snow_high', 'wind', 'temperature', 'road_traffic', 'road_udl', 'road_pedestrian', 'road_single_axle', 'road_horizontal', 'road_gr3_pedestrian', 'road_gr4_crowd', 'road_special', 'wind_bridge', 'wind_bridge_execution', 'temperature_bridge', 'snow_construction', 'construction_load', 'footbridge_crowd', 'footbridge_service', 'rail_traffic', 'rail_sw2', 'rail_unloaded', 'rail_hslm', 'wind_rail', 'settlement', 'variable_other', 'temperature_bridge']
PSI = {a: {name: tuple(FACTORS.ndp(f"ndp.en1990.psi.{name}.{i}", a) for i in range(3)) for name in PSI_KEYS} for a in ANNEXES}
LETTERS = dict(zip("ABCDEFGH", ["residential", "office", "congregation", "retail", "storage", "traffic_light", "traffic_heavy", "roof"]))

# (gamma_G_sup, gamma_G_inf) per limit-state family and annex group; gamma_Q per family and traffic kind.
FAMILY = {"wind_bridge": "wind", "wind_rail": "wind", "temperature_bridge": "thermal"}
FAMILIES = ("equ", "str", "geo")
GAMMA_G = {a: {(fam, group): (FACTORS.ndp(f"ndp.en1990.gG_sup.{fam}.A{group}", a), FACTORS.ndp(f"ndp.en1990.gG_inf.{fam}.A{group}", a)) for fam in FAMILIES for group in (1, 2)} for a in ANNEXES}
GAMMA_Q_BUILDING = {a: {fam: FACTORS.ndp(f"ndp.en1990.gQ.{fam}.A1", a) for fam in FAMILIES} for a in ANNEXES}
GAMMA_Q_BRIDGE = {a: {(fam, kind): FACTORS.ndp(f"ndp.en1990.gQ.{kind}.{fam}.A2", a) for fam in FAMILIES for kind in ("road", "rail", "other")} for a in ANNEXES}
XI = {a: {group: FACTORS.ndp(f"ndp.en1990.xi.str.A{group}", a) for group in (1, 2)} for a in ANNEXES}
KFI = {a: {rc: FACTORS.ndp(f"ndp.en1990.kfi.{rc}", a) for rc in (1, 2, 3)} for a in ANNEXES}
BETA = {1: (4.2, 3.3), 2: (4.7, 3.8), 3: (5.2, 4.3)}


def beta_target(b1, b50, t):
    """⚖️ Table B2 anchors at 1 and 50 years, linear in ln T between them, p_T = 1 - (1 - p_a)^(T/a) outside."""
    if 1.0 <= t <= 50.0:
        return b1 + (b50 - b1) * math.log(t) / math.log(50.0)
    a, b = (1.0, b1) if t < 1.0 else (50.0, b50)
    return float(-N.ppf(-math.expm1((t / a) * math.log1p(-N.sf(b)))))

DWL = {1: (10, 10), 2: (10, 30), 3: (15, 30), 4: (50, 50), 5: (100, 100)}
KN_NODES = [1, 2, 3, 4, 5, 6, 8, 10, 20, 30]
KN_KNOWN = [2.31, 2.01, 1.89, 1.83, 1.80, 1.77, 1.74, 1.72, 1.68, 1.67]
KN_UNKNOWN = {3: 3.37, 4: 2.63, 5: 2.33, 6: 2.18, 8: 2.00, 10: 1.92, 20: 1.76, 30: 1.73}
KN_INF = 1.64
KD_KNOWN = [4.36, 3.77, 3.56, 3.44, 3.37, 3.33, 3.27, 3.23, 3.16, 3.13]
KD_INF = 3.04


def category(name, altitude=0.0):
    name = LETTERS.get(name, name)
    if name in ("snow", "snow_high"):
        return "snow_high" if altitude > 1000 else "snow"
    return name


def psi_of(annex, name):
    return PSI[annex][name]


def kind_of(name):
    return "road" if name.startswith(("road_", "footbridge_")) else "rail" if name.startswith("rail_") else "other"


def parse_actions(text, altitude, annex):
    out = []
    for row in filter(None, (r.strip() for r in text.split(";"))):
        p = [x.strip() for x in row.split("|")] + [""] * 6
        out.append(dict(id=p[0], cls=p[1], value=float(p[2]), cat=category(p[3], altitude) if p[1] == "Q" else p[3], group="" if p[4] == "-" else p[4], scale=float(p[5]) if p[5] not in ("", "-") else 1.0, cap=float(p[6]) if p[6] not in ("", "-") else None))
    return out


EXECUTION = ("wind_bridge_execution", "snow_construction", "construction_load")


def group_named(text):
    """🏷️ The group a user entered; blanks or a dash are no group, and an action without a group can occur at the same time as every other one."""
    return "" if text.strip() in ("", "-") else text.strip()


def is_traffic(action):
    """🚦️ The load models of EN 1991-2 on roads, footbridges and railways (Tables A2.1 to A2.3), without the wind on a rail bridge."""
    return action["cat"].startswith(("road_", "footbridge_", "rail_"))


def scenes(var):
    """🎬️ Every set of variable actions that can act at the same time: one traffic load group with all its components, one action of every other group (its actions never act together), and beside a reduced bridge wind also the full wind without traffic (A2.2.2: the smaller F*_W only counts with traffic). Yields (actions, value of each action)."""
    traffic = sorted({a["group"] for a in var if a["group"] and is_traffic(a)})
    loose = [a for a in var if not a["group"]]
    choices = [[a for a in var if a["group"] == name] for name in sorted({a["group"] for a in var} - {"", *traffic})]
    capped = any(a.get("cap") is not None for a in var)
    for chosen in itertools.product(*choices):
        for pick in traffic or [""]:
            present = loose + list(chosen) + [a for a in var if pick and a["group"] == pick]
            sets = [present] + ([[a for a in present if not is_traffic(a)]] if capped and any(map(is_traffic, present)) else [])
            for active in sets:
                beside_traffic = any(map(is_traffic, active))
                yield [dict(a, value=math.copysign(min(abs(a["value"]), a["cap"]), a["value"])) if beside_traffic and a.get("cap") is not None else a for a in active], traffic


def combos(actions, eq, annex, group, family, kfi, lead_psi1=True, d=1.0, transient=False):
    """🔀️ Brute force: every set of actions that can act at the same time and every leading unit in it; returns (unfavourable, favourable, label) triples."""
    perm = [a for a in actions if a["cls"] == "G"]
    pre = [a for a in actions if a["cls"] == "P"]
    var = [a for a in actions if a["cls"] == "Q" and a["value"] * d > 0.0 and (a["cat"] in EXECUTION) == transient]
    design = [a for a in actions if a["cls"] == ("A" if eq == "6.11b" else "E")] if eq in ("6.11b", "6.12b") else [None]
    if design == []:
        return []
    g_sup, g_inf = GAMMA_G[annex][(family, group)]
    xi = XI[annex][group]
    result = []
    for dsg, (everything, traffic) in itertools.product(design, list(scenes(var))):
        families = {FAMILY.get(a["cat"]) for a in everything}
        variants = [(everything, "")]
        if group != 1 and "wind" in families and "thermal" in families:
            variants = [([a for a in everything if FAMILY.get(a["cat"]) != excluded], excluded) for excluded in ("thermal", "wind")]
        for active, excluded in variants:
            units = {}
            for a in active:
                units.setdefault(a["group"] if a["group"] in traffic else a["id"], []).append(a)
            leads = list(units) if units and eq not in ("6.12b", "6.16b") else [None]
            for lead in leads:
                unfav = fav = 0.0
                for a in perm:
                    if eq in ("6.10", "6.10a", "6.10b"):
                        if a["value"] * d < 0:
                            fav += g_inf * a["value"]
                        else:
                            unfav += kfi * g_sup * (xi if eq == "6.10b" else 1.0) * a["value"]
                    else:
                        unfav += a["value"]
                for a in pre:
                    unfav += a["value"]
                if dsg is not None:
                    unfav += dsg["value"] if dsg["cat"] == "one-way" else d * abs(dsg["value"])
                for unit, members in units.items():
                    for a in members:
                        p0, p1, p2 = psi_of(annex, a["cat"])
                        gq = kfi * (GAMMA_Q_BUILDING[annex][family] if group == 1 else GAMMA_Q_BRIDGE[annex][(family, kind_of(a["cat"]))])
                        is_lead = unit == lead
                        if eq == "6.10":
                            f = gq if is_lead else gq * p0
                        elif eq == "6.10a":
                            f = gq * p0
                        elif eq == "6.10b":
                            f = gq if is_lead else gq * p0
                        elif eq == "6.11b":
                            f = (p1 if lead_psi1 else p2) if is_lead else p2
                        elif eq in ("6.12b", "6.16b"):
                            f = p2 * (a.get("scale", 1.0) if eq == "6.12b" else 1.0)
                        elif eq == "6.14b":
                            f = 1.0 if is_lead else p0
                        elif eq == "6.15b":
                            f = p1 if is_lead else p2
                        unfav += f * a["value"]
                result.append((unfav, fav, f"{lead}"))
    return result


def total(c):
    return c[0] + c[1]


def net(c):
    return c[0] + c[1]


def worst(cs, use_net=False):
    return max(cs, key=net if use_net else total)


def kfi_of(case):
    return KFI[case["annex"]][int(case["num"]["rc"])]


def group_of(case):
    return 2 if case["text"]["structure"] == "bridge" else 1


def info(v):
    return [0.0, float(v)]


def limit(d, c):
    return [float(d), float(c)]


def magnitude(d, c):
    """➖️ EN 1990 A1.4.1 and A2.4 limit the size of a movement; its direction does not matter."""
    return limit(abs(d), c)


def capacity(*factors):
    """🧱️ A resistance with a negative factor is no resistance, even if a second negative factor turns the product positive."""
    size = abs(math.prod(factors))
    return -size if min(factors) < 0 else size


def uplift(out, key, cs, r):
    """🔃️ The same resistance has to carry the most negative combination (6.4.1: E_d is the effect, in both directions)."""
    low = min(map(total, cs), default=0.0)
    if r is not None and low < 0:
        out[f"{key}-min"] = limit(-low, r)


def minimum(provided, required):
    return [float(required), float(provided)]


def lim_or_info(v, r):
    """➖️ An effect the other way uses nothing of the resistance here; `uplift` compares it."""
    return limit(max(v, 0.0), r) if r is not None else info(v)


def phi_pdf_fractile_gumbel(mean, cov):
    sd = mean * cov
    return float(stats.gumbel_r(loc=mean - 0.5772156649015329 * sd * math.sqrt(6) / math.pi, scale=sd * math.sqrt(6) / math.pi).ppf(0.98))


def scipy_dist(kind, mean, sd):
    if kind == "normal":
        return stats.norm(mean, sd)
    if kind == "lognormal":
        z = math.sqrt(math.log(1 + (sd / mean) ** 2))
        return stats.lognorm(s=z, scale=mean * math.exp(-0.5 * z * z))
    if kind == "gumbel":
        scale = sd * math.sqrt(6) / math.pi
        return stats.gumbel_r(loc=mean - 0.5772156649015329 * scale, scale=scale)
    if kind == "weibull":
        v = sd / mean

        def spread(k):
            return math.sqrt(math.gamma(1 + 2 / k) / math.gamma(1 + 1 / k) ** 2 - 1) - v

        k = optimize.brentq(spread, 0.3, 100.0, xtol=1e-14)
        return stats.weibull_min(c=k, scale=mean / math.gamma(1 + 1 / k))
    raise ValueError(kind)


def form(r, e):
    """🎯️ Design point of g = R - E in standard normal space (Rosenblatt map by exact cdf/ppf), minimising the distance to the origin."""
    to_x = lambda dist, u: dist.ppf(N.cdf(u))
    g = lambda u: to_x(r, u[0]) - to_x(e, u[1])
    best = optimize.minimize(lambda u: u @ u, x0=np.array([-0.5, 0.5]), constraints=[{"type": "eq", "fun": g}], method="SLSQP", options={"ftol": 1e-14, "maxiter": 500})
    u = best.x
    beta = float(np.linalg.norm(u))
    alpha = u / beta
    return beta, float(-alpha[0]), float(-alpha[1]), float(to_x(r, u[0])), float(to_x(e, u[1]))


def form_multi(r, actions):
    """🎯️ Design point of g = R - sum(E_i) in standard normal space (exact Rosenblatt map), minimising the distance to the origin; returns beta, alpha_R, alpha_E_i, x_R, x_E_i."""
    to_x = lambda dist, u: dist.ppf(N.cdf(u))
    dists = [r] + list(actions)
    g = lambda u: to_x(dists[0], u[0]) - sum(to_x(d, ui) for d, ui in zip(dists[1:], u[1:]))
    x0 = np.array([-0.5] + [0.5] * len(actions))
    best = optimize.minimize(lambda u: u @ u, x0=x0, constraints=[{"type": "eq", "fun": g}], method="SLSQP", options={"ftol": 1e-14, "maxiter": 500})
    u = best.x
    beta = float(np.linalg.norm(u))
    alpha = u / beta
    return beta, [float(-a) for a in alpha], [float(to_x(d, ui)) for d, ui in zip(dists, u)]


def standard_evaluation(pairs, v_rt, g_mean):
    """🧪️ Annex D.7.2 standard evaluation with numpy: least-squares slope b, log errors, Table D1 k_n (V unknown, the printed nodes as in `kn`, whose deviation from the Student t formula is asserted by `table-d1`) and k_infinity the last node."""
    r_e = np.array([p[0] for p in pairs]); r_t = np.array([p[1] for p in pairs]); n = len(pairs)
    b = float(r_e @ r_t / (r_t @ r_t))
    delta = np.log(r_e / (b * r_t))
    q_d = float(np.std(delta, ddof=1)); q_rt = math.sqrt(math.log1p(v_rt ** 2)); q = math.hypot(q_d, q_rt)
    k_n = kn(n, False); k_inf = KN_INF
    r_k = b * g_mean * math.exp(-k_inf * q_rt ** 2 / q - k_n * q_d ** 2 / q - 0.5 * q * q) if q > 0 else b * g_mean
    return {"b": b, "v-delta": math.sqrt(math.expm1(q_d ** 2)), "v-r": math.sqrt(math.expm1(q ** 2)), "k-n": k_n, "r-k": r_k}


def exact_pf(r, e):
    return float(integrate.quad(lambda x: r.cdf(x) * e.pdf(x), e.ppf(1e-12), e.ppf(1 - 1e-12), limit=400, epsabs=0, epsrel=1e-10)[0])


def endurance(range_, dc):
    dd = (2 / 5) ** (1 / 3) * dc
    dl = (5 / 100) ** (1 / 5) * dd
    if range_ >= dd:
        return 2e6 * (dc / range_) ** 3
    if range_ > dl:
        return 5e6 * (dd / range_) ** 5
    return None


def kn(n, known):
    if known:
        pts = list(zip(KN_NODES, KN_KNOWN)) + [(float("inf"), KN_INF)]
    else:
        pts = sorted(KN_UNKNOWN.items()) + [(float("inf"), KN_INF)]
        if n < 3:
            return None
    for (n0, k0), (n1, k1) in zip(pts, pts[1:]):
        if n0 <= n <= n1:
            x = lambda m: 0.0 if m == float("inf") else 1.0 / m
            if n == n0:
                return k0
            if n == n1:
                return k1
            return float(np.interp(1.0 / n, [x(n1), x(n0)], [k1, k0]))
    return None


def kd(n, known):
    if not known:
        return None
    pts = list(zip(KN_NODES, KD_KNOWN)) + [(float("inf"), KD_INF)]
    for (n0, k0), (n1, k1) in zip(pts, pts[1:]):
        if n0 <= n <= n1:
            x = lambda m: 0.0 if m == float("inf") else 1.0 / m
            return k0 if n == n0 else k1 if n == n1 else float(np.interp(1.0 / n, [x(n1), x(n0)], [k1, k0]))
    return None


def net_deflection(w1, w2, w3, camber):
    """📉️ EN 1990 A1.4.3: the largest of the states that occur, with the variable load and without it."""
    states = [w1 + w2 + w3 - camber, w1 + w2 - camber]
    return max(states, key=abs)


def wind_beside_traffic(doc, member, action, value):
    """🌬️ A2.2.2: beside traffic the wind on a bridge stays below the wind force of the limiting speed v*, F_Wk (v*/v_b)²; no entered speed, no limit."""
    speed = next((row["basicWindSpeed"] for row in doc.get("bridgeSls", []) if row["memberId"] == member["id"]), 0.0)
    limit = FACTORS.ndp("ndp.en1990.a2.fw.speed_cap", "De" if doc["annex"] == "De" else "En")
    return abs(value) * (limit / speed) ** 2 if speed > limit and FAMILY.get(action["category"]) == "wind" else None


def reversed_equilibrium(actions, annex, group, kfi, transient=False):
    """🙃️ The equilibrium against an action that lifts a part its own weight holds down (Table A1.2(A)): (destabilising, stabilising) as magnitudes, `None` without a reversal."""
    if sum(a["value"] for a in actions if a["cls"] in "GP") < 0:
        return None
    low = min(combos(actions, "6.10", annex, group, "equ", kfi, d=-1.0, transient=transient), key=total)
    return (-low[0], low[1]) if total(low) < 0 else None


def building_deflection(num):
    """📏️ EN 1990 A1.4.3, Figure A1.1: w_tot = w1 + w2 + w3 and w_max = w_tot - w_c; a cantilever counts with twice its length."""
    span = num["span"] * (2.0 if num["cantilever"] > 0.5 else 1.0)
    total_deflection = num["w1"] + num["w2"] + num["w3"]
    return {
        "w-tot": info(total_deflection),
        "w-net-fin": magnitude(net_deflection(num["w1"], num["w2"], num["w3"], num["w_c"]), span * 1000 / num.get("ratio_net", 250.0)),
        "w-3": magnitude(num["w3"], span * 1000 / num.get("ratio_w3", 300.0)),
    }


NEEDED = {
    "E90.01": ["use"],
    "E90.02": ["cc", "rc"],
    "E90.03": ["category"],
    "E90.04": ["years"],
    "E90.05": ["rc", "dsl", "il"],
    "E90.06": ["situations"],
    "E90.07": ["variation", "origin", "spatial", "nature", "effect"],
    "E90.08": ["g_value_basis", "q_value_basis"],
    "E90.10": ["x_k", "eta"],
    "E90.11": ["a_nom", "delta_a"],
    "E90.12": ["analysis"],
    "E90.15": ["actions", "structure", "rc", "t_d"],
    "E90.16": ["actions", "structure", "rc", "set"],
    "E90.17": ["actions", "structure", "lead_psi"],
    "E90.18": ["actions", "structure"],
    "E90.19": ["actions", "structure"],
    "E90.20": ["gamma_f", "gamma_sd", "gamma_m", "gamma_rd", "f_rep", "x_k", "eta", "a_d"],
    "E90.21": ["spectrum", "delta_sigma_c", "gamma_mf", "gamma_ff"],
    "E90.22": ["category"],
    "E90.23": ["structure", "category"],
    "E90.25": ["category"],
    "E90.26": ["actions", "rc"],
    "E90.28": ["rc", "t_years"],
    "E90.29": ["r_dist", "r_mean", "r_sd", "e_dist", "e_mean", "e_sd", "beta_t"],
}
COMPARISONS = {
    "E90.24": [(["span", "cantilever", "w_c", "w1", "w2", "w3"], []), (["f1"], ["f_min"]), (["u", "h_total"], []), (["u_storey", "h_storey"], [])],
    "E90.27": [(["acc_v"], ["acc_v_limit"]), (["acc_h", "crowd"], ["acc_h_limit"]), (["twist", "v_kmh"], []), (["deflection", "span"], ["deflection_ratio"])],
    "E90.29": [(["e2_dist", "e2_mean", "e2_sd"], ["e2_k"])],
}
CHARACTERISTIC = {"single-mean": ["g_mean"], "normal-bounds": ["g_mean", "v_g"], "prescribed-bounds": ["g_prescribed_lower", "g_prescribed_upper"], "annual-gumbel": ["q_mean", "q_cov", "q_probability"], "prescribed": ["q_prescribed"]}


DISTRIBUTIONS = ["normal", "lognormal", "gumbel", "weibull"]
CHOICES = {
    "structure": ["building", "bridge"],
    "set": ["B", "C", "C-geo2"],
    "dist": ["normal", "lognormal"],
    "lead_psi": ["psi1", "psi2"],
    "track": ["ballasted", "slab"],
    "variation": ["permanent", "variable", "accidental"],
    "origin": ["direct", "indirect"],
    "spatial": ["fixed", "free"],
    "nature": ["static", "dynamic"],
    "effect": ["favourable", "unfavourable"],
    "r_dist": DISTRIBUTIONS,
    "e_dist": DISTRIBUTIONS,
    "e2_dist": DISTRIBUTIONS,
    "g_value_basis": ["none", "single-mean", "normal-bounds", "prescribed-bounds"],
    "q_value_basis": ["none", "annual-gumbel", "prescribed"],
}


def missing(case):
    """🙋️ The inputs without which the clause of the entry gives no value; the standard fixes none of them for the case. A limit of the annex is no input: without an own one the recommended value applies."""
    e, text = case["entry"], case["text"]
    entered = set(case["num"]) | set(text)
    needed = list(NEEDED.get(e, []))
    for group, limits in COMPARISONS.get(e, []):
        needed += group if entered & {*group, *limits} else []
    if e == "E90.24" and not needed:
        needed = COMPARISONS[e][0][0]
    if e == "E90.27":
        criteria = ["acc_v", "acc_h", "deck_acc", "twist", "deflection"]
        needed = (needed + (["track"] if "deck_acc" in entered else [])) if entered & set(criteria) else criteria
    if e == "E90.08":
        needed += [key for basis in ("g_value_basis", "q_value_basis") for key in CHARACTERISTIC.get(text.get(basis), [])]
    if e == "E90.09":
        needed = ["category"] if "category" in entered or not entered & {"psi0", "psi1", "psi2"} else ["psi0", "psi1", "psi2"]
    if e == "E90.10" and "gamma_m" not in entered and text.get("material", "other") == "other":
        needed += ["gamma_m"] if "material" in entered else ["gamma_m", "material"]
    if e in ("E90.13", "E90.30"):
        needed = ["pairs", "v_rt", "g_rt_mean", "eta_d", "gamma_m"] if entered & {"pairs", "v_rt", "g_rt_mean"} else ["n", "mean", "v", "v_known", "dist", "eta_d", "gamma_m"]
    variable = [row.split("|")[3].strip() for row in text.get("actions", "").split(";") if row.count("|") >= 3 and row.split("|")[1].strip() == "Q"]
    snow = {"snow", "snow_high"} & {*variable, *([text["category"]] if e in ("E90.09", "E90.22") and "category" in text else [])}
    return [key for key in needed + (["altitude"] if snow else []) if key not in entered]


def without_each_input(cases):
    """🕳️ Every case once without each of its inputs: the names it then asks for, or the values that remain."""
    out = {}
    for case in cases:
        rows = out[case["id"]] = {}
        for key in [*case["num"], *case["text"]]:
            reduced = {**case, "num": {k: v for k, v in case["num"].items() if k != key}, "text": {k: v for k, v in case["text"].items() if k != key}}
            names = missing(reduced)
            rows[key] = {"missing": names} if names else {"values": catalogue(reduced)}
    return out


def catalogue(case):
    e, num, text, annex = case["entry"], case["num"], case["text"], case["annex"]
    out = {}
    if e == "E90.01":
        out["annex-group"] = info(1 if text["use"] in ("building", "crane_runway", "silo", "tower") else 2)
    elif e == "E90.02":
        cc = int(num["cc"]); rc = int(num["rc"]); k = KFI[annex][rc]
        out["k-fi"] = info(k)
        if "gamma_f" in num:
            out["gamma-f-eff"] = info(k * num["gamma_f"])
        out["rc-vs-cc"] = limit(abs(rc - cc), 0.0)
        if "k_fi_declared" in num:
            out["k-fi-declared"] = minimum(num["k_fi_declared"], k)
    elif e == "E90.03":
        lo, hi = DWL[int(num["category"])]
        out["range-min"] = info(lo); out["range-max"] = info(hi)
        if "years" in num:
            out["years-min"] = minimum(num["years"], lo); out["years-max"] = limit(num["years"], hi)
    elif e == "E90.04":
        out["durability-period"] = info(num["years"])
    elif e == "E90.05":
        rc = int(num["rc"])
        out["dsl"] = minimum(num["dsl"], rc); out["il"] = minimum(num["il"], rc)
    elif e == "E90.06":
        for i, s in enumerate([x.strip() for x in text["situations"].split(",") if x.strip()], 1):
            out[f"situation-{s}"] = info(i)
    elif e == "E90.07":
        bits = 0
        for key, left, right, shift in [("variation", "permanent", "variable", 0), ("origin", "direct", "indirect", 2), ("spatial", "fixed", "free", 3), ("nature", "static", "dynamic", 4), ("effect", "favourable", "unfavourable", 5)]:
            v = text[key]
            idx = 2 if key == "variation" and v == "accidental" else 0 if v == left else 1
            bits += idx << shift
        out["class-bits"] = info(bits)
    elif e == "E90.08":
        g_basis = text["g_value_basis"]
        if g_basis == "single-mean":
            out["g-k"] = info(num["g_mean"])
        elif g_basis == "normal-bounds":
            mean = num["g_mean"]
            sd = abs(mean) * num["v_g"]
            for key, probability in (("g-k-sup", 0.95), ("g-k-inf", 0.05)):
                out[key] = info(mean if sd == 0 else stats.norm.ppf(probability, loc=mean, scale=sd))
        elif g_basis == "prescribed-bounds":
            out["g-k-sup"] = info(num["g_prescribed_upper"])
            out["g-k-inf"] = info(num["g_prescribed_lower"])
        q_basis = text["q_value_basis"]
        if q_basis == "prescribed":
            out["q-k"] = info(num["q_prescribed"])
        elif q_basis == "annual-gumbel":
            m, v = num["q_mean"], num["q_cov"]
            scale = m * v * math.sqrt(6) / math.pi
            location = m - np.euler_gamma * scale
            out["q-k"] = info(m if scale == 0 else stats.gumbel_r.ppf(num["q_probability"], loc=location, scale=scale))
    elif e == "E90.09":
        row = psi_of(annex, category(text["category"], num.get("altitude", 0.0))) if "category" in text else (num["psi0"], num["psi1"], num["psi2"])
        out["psi0"], out["psi1"], out["psi2"] = info(row[0]), info(row[1]), info(row[2])
    elif e == "E90.10":
        gm = num["gamma_m"] if "gamma_m" in num else {"concrete": 1.5, "steel": 1.0, "timber": 1.3}[text["material"]]
        xd = capacity(num["eta"], num["x_k"]) / gm
        out["x-d"] = info(xd)
        if "e_d" in num:
            out["e-d-vs-x-d"] = magnitude(num["e_d"], xd)
    elif e == "E90.11":
        out["a-d-plus"] = info(num["a_nom"] + abs(num["delta_a"])); out["a-d-minus"] = info(num["a_nom"] - abs(num["delta_a"]))
    elif e == "E90.12":
        out["analysis"] = info({"first-order": 1, "second-order": 2, "plastic": 3, "non-linear": 4}[text["analysis"]])
        if "alpha_cr" in num:
            out["alpha-cr"] = minimum(num["alpha_cr"], {"first-order": 10.0, "second-order": 10.0, "plastic": 15.0, "non-linear": 15.0}[text["analysis"]])
            if num["alpha_cr"] < 1 and num["alpha_cr"] != 0:
                out["alpha-cr-buckling"] = minimum(num["alpha_cr"], 1.0)
    elif e in ("E90.13", "E90.30") and "pairs" in text:
        pairs = [tuple(map(float, row.split(":"))) for row in text["pairs"].split(";") if row.strip()]
        fit = standard_evaluation(pairs, num["v_rt"], num["g_rt_mean"])
        out["b"] = info(fit["b"]); out["v-delta"] = info(fit["v-delta"]); out["v-r"] = info(fit["v-r"]); out["k-n"] = info(fit["k-n"]); out["r-k"] = info(fit["r-k"])
        out["r-d"] = info(num["eta_d"] * fit["r-k"] / num["gamma_m"]); out["sample-size"] = info(len(pairs))
    elif e in ("E90.13", "E90.30"):
        n, known = num["n"], num["v_known"] > 0.5
        k = kn(n, known); v = num["v"]; mean = num["mean"]
        if text["dist"] == "lognormal":
            sy = math.sqrt(math.log(1 + v * v)); xk = math.exp(math.log(mean) - 0.5 * sy * sy - k * sy)
        else:
            xk = mean * (1 - k * v)
        xd = num["eta_d"] * xk / num["gamma_m"]
        out["k-n"] = info(k); out["x-k"] = info(xk); out["x-d"] = info(xd)
        if known:
            kdn = kd(n, True); out["k-d-n"] = info(kdn)
            if text["dist"] == "lognormal":
                out["x-d-direct"] = info(num["eta_d"] * math.exp(math.log(mean) - 0.5 * sy * sy - kdn * sy))
            else:
                out["x-d-direct"] = info(num["eta_d"] * mean * (1 - kdn * v))
        if n < 3:
            out["few-tests"] = limit(3.0 - n, 0.0)
        if not known:
            out["sample-size"] = info(n)
    elif e == "E90.14":
        out["limit-states"] = info(4)
    elif e in ("E90.15", "E90.16", "E90.17", "E90.18", "E90.19", "E90.23", "E90.26"):
        out.update(combination_entry(case))
    elif e == "E90.20":
        gt = num["gamma_f"] * num["gamma_sd"]; ed = gt * num["f_rep"]
        xd = capacity(num["eta"], num["x_k"]) / num["gamma_m"]; rd = capacity(num["a_d"], xd) / num["gamma_rd"]
        out["gamma-F"] = info(gt); out["e-d"] = info(ed); out["x-d"] = info(xd); out["verification"] = magnitude(ed, rd)
    elif e == "E90.21":
        rows = [tuple(map(float, r.split(":"))) for r in text["spectrum"].split(";") if r.strip()]
        dc = num["delta_sigma_c"] / num["gamma_mf"]
        damage = sum(n / endurance(r * num["gamma_ff"], dc) for r, n in rows if endurance(r * num["gamma_ff"], dc))
        out["miner"] = limit(damage, 1.0)
    elif e in ("E90.22", "E90.25"):
        row = psi_of(annex, category(text["category"], num.get("altitude", 0.0)))
        out["psi0"], out["psi1"], out["psi2"] = info(row[0]), info(row[1]), info(row[2])
    elif e == "E90.24":
        if "span" in num:
            out.update(building_deflection(num))
        if "f1" in num:
            out["vibration"] = minimum(num["f1"], num.get("f_min", 3.0))
        if "u" in num:
            out["drift"] = magnitude(num["u"], num["h_total"] * 1000 / num.get("drift_ratio", 500.0))
        if "u_storey" in num:
            out["storey-drift"] = magnitude(num["u_storey"], num["h_storey"] * 1000 / num.get("storey_ratio", 300.0))
    elif e == "E90.27":
        if "acc_v" in num:
            out["acc-v"] = magnitude(num["acc_v"], num.get("acc_v_limit", 0.7))
        if "acc_h" in num:
            out["acc-h"] = magnitude(num["acc_h"], num.get("acc_h_limit", 0.4 if num["crowd"] > 0.5 else 0.2)); out["lock-in-trigger"] = info(0.1)
        if "deck_acc" in num:
            out["deck-acc"] = magnitude(num["deck_acc"], 5.0 if text["track"] == "slab" else 3.5)
        if "twist" in num:
            v = num["v_kmh"]; out["twist"] = magnitude(num["twist"], 4.5 if v <= 120 else 3.0 if v <= 200 else 1.5)
        if "deflection" in num:
            out["deflection"] = magnitude(num["deflection"], num["span"] * 1000 / num.get("deflection_ratio", 600.0))
    elif e == "E90.28":
        rc = int(num["rc"]); t = num["t_years"]; b1, b50 = BETA[rc]
        target = beta_target(b1, b50, t)
        out["beta-target"] = info(target); out["p-f"] = info(N.sf(target))
        out["beta-50-from-1"] = info(float(-N.ppf(-math.expm1(50 * math.log1p(-N.sf(b1))))))
        if "beta" in num:
            out["beta"] = minimum(num["beta"], target)
    elif e == "E90.29" and "e2_dist" in text:
        r = scipy_dist(text["r_dist"], num["r_mean"], num["r_sd"]); e1 = scipy_dist(text["e_dist"], num["e_mean"], num["e_sd"]); e2 = scipy_dist(text["e2_dist"], num["e2_mean"], num["e2_sd"])
        beta, alpha, xs = form_multi(r, [e1, e2]); bt = num["beta_t"]
        out["beta"] = info(beta); out["alpha-r"] = info(alpha[0]); out["alpha-e"] = info(alpha[1]); out["alpha-e2"] = info(alpha[2])
        out["r-d"] = info(xs[0]); out["e-d"] = info(xs[1]); out["e2-d"] = info(xs[2]); out["p-f"] = info(float(N.sf(beta))); out["beta-target"] = minimum(beta, bt)
        sds = [num["e_sd"], num["e2_sd"]]; mus = [num["e_mean"], num["e2_mean"]]
        lead = 0 if abs(alpha[1]) >= abs(alpha[2]) else 1
        ratio = sds[lead] / num["r_sd"]
        a_r, a_e = (0.8, -0.7) if 0.16 < ratio < 7.6 else (0.4, -1.0) if ratio >= 7.6 else (1.0, -0.4)
        out["r-d-fixed"] = info(num["r_mean"] - a_r * bt * num["r_sd"]); out["e-lead-fixed"] = info(mus[lead] - a_e * bt * sds[lead])
        out["e-second-fixed"] = info(mus[1 - lead] - 0.4 * a_e * bt * sds[1 - lead])
        if "r_k" in num:
            out["gamma-r"] = info(num["r_k"] / xs[0])
        if "e_k" in num:
            out["gamma-e"] = info(xs[1] / num["e_k"])
        if "e2_k" in num:
            out["gamma-e2"] = info(xs[2] / num["e2_k"])
    elif e == "E90.29":
        r = scipy_dist(text["r_dist"], num["r_mean"], num["r_sd"]); ev = scipy_dist(text["e_dist"], num["e_mean"], num["e_sd"])
        beta, ar, ae, rd, ed = form(r, ev)
        bt = num["beta_t"]
        ratio = num["e_sd"] / num["r_sd"]
        a_r, a_e = (0.8, -0.7) if 0.16 < ratio < 7.6 else (0.4, -1.0) if ratio >= 7.6 else (1.0, -0.4)
        out["beta"] = info(beta); out["alpha-r"] = info(ar); out["alpha-e"] = info(ae); out["r-d"] = info(rd); out["e-d"] = info(ed)
        out["p-f"] = info(float(N.sf(beta)))
        out["r-d-fixed"] = info(num["r_mean"] - a_r * bt * num["r_sd"]); out["e-d-fixed"] = info(num["e_mean"] - a_e * bt * num["e_sd"])
        out["beta-target"] = minimum(beta, bt)
        if "r_k" in num:
            out["gamma-r"] = info(num["r_k"] / rd)
        if "e_k" in num:
            out["gamma-e"] = info(ed / num["e_k"])
        out["_exact-beta"] = info(float(-N.ppf(exact_pf(r, ev))))
    return out


def combination_entry(case):
    e, num, text, annex = case["entry"], case["num"], case["text"], case["annex"]
    group = 2 if e == "E90.26" else group_of(case)
    kfi = kfi_of(case) if e in ("E90.15", "E90.16", "E90.26") else 1.0
    actions = parse_actions(text.get("actions", ""), num.get("altitude", 0.0), annex)
    out = {}
    if e == "E90.15":
        w = worst(combos(actions, "6.10", annex, group, "equ", kfi), True)
        out["e-dst"] = info(w[0]); out["e-stb"] = info(-w[1]); out["equ"] = limit(w[0], -w[1] + num["t_d"])
        back = reversed_equilibrium(actions, annex, group, kfi)
        if back:
            out["equ-min"] = limit(back[0], back[1] + num["t_d"])
        if num["t_d"] > 0.0:
            w2 = worst(combos(actions, "6.10", annex, group, "str", kfi), True)
            out["equ-set-b"] = limit(w2[0], -w2[1] + num["t_d"])
    elif e == "E90.16":
        fam = "geo" if text["set"] == "C" else "str"
        structural = text["set"] == "B"
        r = num.get("r_d")
        w = worst(combos(actions, "6.10", annex, group, fam, kfi)); out["e610"] = lim_or_info(total(w), r)
        uplift(out, "e610", combos(actions, "6.10", annex, group, fam, kfi, d=-1.0), r)
        if annex != "De" and group == 1 and structural:
            a = total(worst(combos(actions, "6.10a", annex, group, fam, kfi))); b = total(worst(combos(actions, "6.10b", annex, group, fam, kfi)))
            out["e610a"] = lim_or_info(a, r); out["e610b"] = lim_or_info(b, r); out["e610ab"] = lim_or_info(max(a, b), r)
            for eq in ("6.10a", "6.10b"):
                uplift(out, eq.replace("6.", "e6"), combos(actions, eq, annex, group, fam, kfi, d=-1.0), r)
        qs = [a for a in actions if a["cls"] == "Q" and a["value"] > 0]
        if annex == "De" and structural and len(qs) > 1:
            g = sum(a["value"] for a in actions if a["cls"] == "G" and a["value"] > 0); p = sum(a["value"] for a in actions if a["cls"] == "P" and a["value"] > 0); q = max(sum(a["value"] for a in active) for active, _ in scenes([dict(a, cap=None) for a in qs]))
            out["simplified"] = lim_or_info(kfi * (GAMMA_G[annex][("str", 1)][0] * g + FACTORS.ndp("ndp.en1990.simplified.gq", annex) * q) + FACTORS.ndp("ndp.en1990.gP_sup", annex) * p, r)
    elif e == "E90.17":
        cs = combos(actions, "6.11b", annex, group, "str", kfi, text["lead_psi"] == "psi1")
        out["6.11b"] = lim_or_info(total(worst(cs)), num.get("r_d")); out["branches"] = info(len(cs))
        uplift(out, "6.11b", combos(actions, "6.11b", annex, group, "str", kfi, text["lead_psi"] == "psi1", d=-1.0), num.get("r_d"))
    elif e == "E90.18":
        out["6.12b"] = lim_or_info(total(worst(combos(actions, "6.12b", annex, group, "str", kfi))), num.get("r_d"))
        uplift(out, "6.12b", combos(actions, "6.12b", annex, group, "str", kfi, d=-1.0), num.get("r_d"))
    elif e == "E90.19":
        for eq, key, lim in [("6.14b", "6.14b", "cd_char"), ("6.15b", "6.15b", "cd_freq"), ("6.16b", "6.16b", "cd_qp")]:
            out[key] = lim_or_info(total(worst(combos(actions, eq, annex, group, "str", kfi))), num.get(lim))
            uplift(out, key, combos(actions, eq, annex, group, "str", kfi, d=-1.0), num.get(lim))
    elif e == "E90.23":
        g = 2 if text["structure"] == "bridge" else 1
        cat = text["category"]
        for fam in ("equ", "str", "geo"):
            sup, inf = GAMMA_G[annex][(fam, g)]
            q = GAMMA_Q_BUILDING[annex][fam] if g == 1 else GAMMA_Q_BRIDGE[annex][(fam, kind_of(cat))]
            out[f"{fam}-g-sup"], out[f"{fam}-g-inf"], out[f"{fam}-q"] = info(sup), info(inf), info(q)
        out["xi"] = info(XI[annex][g])
    elif e == "E90.26":
        r = num.get("r_d")
        for fam, key in (("str", "str-e610"), ("geo", "geo-e610")):
            out[key] = lim_or_info(total(worst(combos(actions, "6.10", annex, 2, fam, kfi))), r)
            uplift(out, key, combos(actions, "6.10", annex, 2, fam, kfi, d=-1.0), r)
        out["equ-net"] = info(net(worst(combos(actions, "6.10", annex, 2, "equ", kfi), True)))
        out["exclusive-groups"] = info(len({a["group"] for a in actions if a["group"]}))
    return out


# ---- snapshot-level oracle -------------------------------------------------------------
def snapshot(doc):
    annex = "De" if doc["annex"] == "De" else "En"
    domain = 2 if doc["structureKind"] != "building" else 1
    rc = int(doc["reliabilityClass"][2:])
    kfi = KFI[annex][rc]
    out = {}
    eff = {(x["memberId"], x["actionId"]): x["influence"] for x in doc["effects"]}
    for m in doc["members"]:
        acts = []
        for p in doc["permanents"]:
            v = eff.get((m["id"], p["id"]), 0.0) * p["gk"]
            acts.append(dict(id=p["id"], cls="P" if p["kind"] == "prestress" else "G", value=v, cat="", group=""))
        for q in doc["variables"]:
            row = next((r for r in doc.get("trafficGroups", []) if r["variableId"] == q["id"]), None)
            v = eff.get((m["id"], q["id"]), 0.0) * q["qk"]
            acts.append(dict(id=q["id"], cls="Q", value=v, cat=category(q["category"], doc["altitudeM"]), group=row["group"].lower() if row else group_named(q.get("group", "")), cap=wind_beside_traffic(doc, m, q, v)))
        for a in doc["accidentals"]:
            acts.append(dict(id=a["id"], cls="A", value=eff.get((m["id"], a["id"]), 0.0) * a["ad"], cat="", group=""))
        gi = {"I": 0.8, "II": 1.0, "III": 1.2, "IV": 1.4}
        for s in doc["seismics"]:
            acts.append(dict(id=s["id"], cls="E", value=eff.get((m["id"], s["id"]), 0.0) * gi[s["importanceClass"]] * s["aEk"], cat="", group=""))
        mid = m["id"]
        eqs = ["6.10"] if annex == "De" or domain == 2 else ["6.10a", "6.10b"]
        for eq in eqs:
            out[f"en1990.str.{mid}.{eq}"] = max(total(worst(combos(acts, eq, annex, domain, "str", kfi))), 0.0)
            out[f"en1990.geo.{mid}.{eq}"] = max(total(worst(combos(acts, eq, annex, domain, "str", kfi))), 0.0)
            lows = combos(acts, eq, annex, domain, "str", kfi, d=-1.0)
            lo = min(lows, key=total) if lows else None
            if lo is not None and total(lo) < 0:
                out[f"en1990.str.{mid}.{eq}.min"] = -total(lo)
                out[f"en1990.geo.{mid}.{eq}.min"] = -total(lo)

        def both(key, eq, family="str", transient=False):
            """↕️ The largest effect under `key` (0 when every combination acts the other way), the reversed one (magnitude of a negative minimum) under `key.min`."""
            highs, lows = (combos(acts, eq, annex, domain, family, kfi, d=d, transient=transient) for d in (1.0, -1.0))
            if highs:
                out[key] = max(max(map(total, highs)), 0.0)
            if lows and min(map(total, lows)) < 0:
                out[f"{key}.min"] = -min(map(total, lows))

        both(f"en1990.geo.{mid}.set-c", "6.10", "geo")
        w = worst(combos(acts, "6.10", annex, domain, "equ", kfi), True)
        out[f"en1990.equ.destab.{mid}"] = max(net(w), 0.0)
        out[f"en1990.equ.stab.{mid}"] = w[0]
        for eq in ("6.11b", "6.12b"):
            both(f"en1990.{eq}.{mid}", eq)
        for eq in ("6.14b", "6.15b", "6.16b"):
            both(f"en1990.sls.{mid}.{eq}", eq)
        if any(a["cls"] == "Q" and a["cat"] in EXECUTION and a["value"] != 0 for a in acts):
            both(f"en1990.a2.transient.{mid}", "6.10", transient=True)
            both(f"en1990.a2.transient.{mid}.geo", "6.10", transient=True)
        out[f"en1990.a14.deflection.{mid}"] = net_deflection(m["deflectionW1"], m["deflectionW2"], m["deflectionW3"], m["precamber"])
        out[f"en1990.a14.deflection-w3.{mid}"] = m["deflectionW3"]
        if m["rdFat"] > 0:
            upper, lower = (d * max(d * total(c) for c in combos(acts, "6.15b", annex, domain, "str", kfi, d=d)) for d in (1.0, -1.0))
            out[f"en1990.fat.{mid}"] = upper - lower
    for m in doc["members"]:
        bins = [b for b in doc.get("fatigueSpectra", []) if b["memberId"] == m["id"]]
        if bins:
            out[f"en1990.fat.damage.{m['id']}"] = sum(b["cycles"] / endurance(b["stressRange"], b["detailCategory"]) for b in bins if endurance(b["stressRange"], b["detailCategory"]))
    for s in doc.get("testSeries", []):
        known = s["variationKnown"] > 0
        k = kn(s["sampleSize"], known)
        v = s["variationKnown"] if known else s["stdDev"] / s["mean"]
        if s["distribution"] == "normal":
            xd = s["conversionFactor"] * s["mean"] * (1 - k * v)
        else:
            sy = math.sqrt(math.log1p(v * v))
            xd = s["conversionFactor"] * math.exp(math.log(s["mean"]) - 0.5 * sy * sy - k * sy)
        out[f"en1990.annex-d.{s['id']}"] = xd
    for a in doc.get("reliabilityAnalyses", []):
        r = scipy_dist(a["resistanceDistribution"], a["resistanceMean"], a["resistanceSd"]); e = scipy_dist(a["actionDistribution"], a["actionMean"], a["actionSd"])
        beta, _, _, design_r, design_e = form(r, e)
        out[f"_form.en1990.annex-c.form.{a['id']}"] = beta
        out[f"_form.en1990.annex-c.partial-factors.{a['id']}"] = (r.ppf(0.05) / design_r) * (design_e / e.ppf(0.98))
    out["en1990.annex-b.kfi-applied"] = kfi * GAMMA_G[annex][("str", domain)][0]
    t = doc["referencePeriodYears"]
    b1, b50 = BETA[rc]
    target = beta_target(b1, b50, t)
    out["en1990.annex-c.beta"] = doc["betaComputed"]
    out["_limit.en1990.annex-c.beta"] = target
    return out


def table_d1():
    """📚️ Table D1 from first principles: the 5 % prediction fractile k_n = t_{0.95,n-1} sqrt(1 + 1/n) for V_X unknown and u_{0.95} sqrt(1 + 1/n) for V_X known (scipy.stats)."""
    nodes = [1, 2, 3, 4, 5, 6, 8, 10, 20, 30]
    known = [float(stats.norm.ppf(0.95)) * math.sqrt(1 + 1 / n) for n in nodes]
    unknown = [None if n < 3 else float(stats.t.ppf(0.95, n - 1)) * math.sqrt(1 + 1 / n) for n in nodes]
    return {"nodes": nodes, "known": known, "unknown": unknown, "infinity": float(stats.norm.ppf(0.95))}


def table_d2():
    """📚️ Table D2 closed form (V_X known): k_d,n = u(alpha_R beta) sqrt(1 + 1/n) with alpha_R beta = 0.8 * 3.8 (scipy.stats); the printed row lies above it by at most 0.07."""
    nodes = [1, 2, 3, 4, 5, 6, 8, 10, 20, 30]
    u = 0.8 * 3.8
    return {"nodes": nodes, "known": [u * math.sqrt(1 + 1 / n) for n in nodes], "printed": KD_KNOWN, "infinity": u, "printed-infinity": KD_INF}


def main(argv):
    if argv[1] == "catalogue":
        cases = json.load(open(argv[2]))
        print(json.dumps({c["id"]: catalogue(c) for c in cases}))
    elif argv[1] == "without-each-input":
        print(json.dumps(without_each_input(json.load(open(argv[2])))))
    elif argv[1] == "choices":
        print(json.dumps(CHOICES))
    elif argv[1] == "table-d1":
        print(json.dumps(table_d1()))
    elif argv[1] == "table-d2":
        print(json.dumps(table_d2()))
    elif argv[1] == "snapshot":
        docs = json.load(sys.stdin)
        print(json.dumps({name: snapshot(doc) for name, doc in docs.items()}))
    else:
        raise SystemExit("usage: catalogue <fixture> | without-each-input <fixture> | choices | snapshot | table-d1 | table-d2")


if __name__ == "__main__":
    main(sys.argv)
