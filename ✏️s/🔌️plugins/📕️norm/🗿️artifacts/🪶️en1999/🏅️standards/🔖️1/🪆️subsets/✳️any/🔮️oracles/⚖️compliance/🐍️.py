#!/usr/bin/env python3
"""🪶️ Independent EN 1999 evaluate oracle.

Second implementation written from the clause formulas (EN 1990 6.10a/b, EN 1999-1-1 6.1-6.3, 6.7.4, 8.5, 8.6, 7.2,
EN 1999-1-2, 1-3, 1-4, 1-5), not from the Rust. Numerically it differs on purpose: section properties are integrated
over thin slices, chi is the root of the Ayrton-Perry equation found by bisection, the critical temperature and the
S-N endurance are found by search. Beside the standard library it uses numpy, and `--web-edits` takes I_t and I_w of I sections from sectionproperties.
"""
from __future__ import annotations
import importlib.util
import itertools
import functools
import json, math, pathlib, sys

import numpy

E, G = 70_000e6, 27_000e6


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


def _registry():
    from pathlib import Path
    root = next(p for p in Path(__file__).resolve().parents if (p / "⚖️compliance" / "📜️annex-and-tables").is_dir())
    path = root / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json"
    return {e["id"]: e for e in json.load(open(path, encoding="utf-8"))["entries"]}


NDP = _registry()


def ndp(key, annex="en"):
    e = NDP["ndp.en1999." + key]
    return e["naDe"] if annex == "de" else e["recommended"]


GM1, GM2, GMW, GMFI, GG, GQ, XI = (ndp(k) for k in ("gamma-m1", "gamma-m2", "gamma-mw", "gamma-m-fi", "gamma-g", "gamma-q", "xi"))
GFF = ndp("gamma-ff")
GG_INF = NDP["ndp.en1990.gG_inf.str.A1"]["recommended"]
DEFL, SIGMA_RATIO = ndp("deflection-ratio"), ndp("stress-ratio")
K_FI = {"RC1": NDP["ndp.en1990.kfi.1"]["recommended"], "RC2": NDP["ndp.en1990.kfi.2"]["recommended"], "RC3": NDP["ndp.en1990.kfi.3"]["recommended"]}
RELIABILITY = {}
SB = 5.67e-8

FORMS = {"sheet": ["sheet"], "extrudedProfile": ["", "profile", "extruded"], "extrudedTube": ["", "extruded"], "extrudedBar": ["bar", "", "extruded"], "drawnTube": ["drawn"], "forging": ["forged"]}
BANDS = {}
for _id in NDP:
    if _id.startswith("ndp.en1999.alloy.") and _id.endswith(".t-max"):
        _band = _id.removeprefix("ndp.en1999.").removesuffix(".t-max")
        _word = _band.split(".")[2].partition("up-to-")[0].rstrip("-")
        BANDS.setdefault(_band.split(".")[1], []).append((_word, ndp(_band + ".t-max"), ndp(_band + ".f-o"), ndp(_band + ".f-u"), ndp(_band + ".buckling-class") == 1, ndp(_band + ".rho-o-haz"), ndp(_band + ".rho-u-haz")))
ALIASES = {"aw6060t6": "aw6060-t6", "en-aw-6060-t6": "aw6060-t6", "aw6060t66": "aw6060-t66", "aw6061t6": "aw6061-t6", "aw6063t6": "aw6063-t6",
           "aw6082t6": "aw6082-t6", "aw5083o": "aw5083-o", "aw5083h111": "aw5083-h111"}


def alloy_key(mat):
    key = mat["designation"].lower().replace("_", "-")
    return ALIASES.get(key, key)


def bands_of(mat):
    """📏️ The thickness bands of the product form: a bar uses its own bands of Table 3.2b where the alloy has them, else those of every extrusion."""
    rows, words = BANDS.get(alloy_key(mat), []), FORMS[mat["productForm"]]
    if words[0] == "bar" and any(r[0] == "bar" for r in rows):
        words = ["bar"]
    return sorted((r[1:] for r in rows if r[0] in words), key=lambda r: r[0])


def raw_alloy(mat, t):
    for r in bands_of(mat):
        if t <= r[0] + 1e-12:
            return dict(fo=r[1], fu=r[2], a=r[3], rho_o=r[4], rho_u=r[5])
    return None


def haz_loss(mat, t, tig):
    """🔥️ Footnote of Table 3.2: heat-treated alloys lose 0.8 for TIG and 0.8 again beyond the covered thickness, strain-hardened ones 0.9 beyond it only, temper O nothing."""
    key = alloy_key(mat)
    beyond = t > ndp("haz-strength.t-max-" + ("tig" if tig else "mig")) + 1e-12
    if key.startswith("aw5"):
        return ndp("haz-strength.strain-hardened") if beyond and not key.endswith("-o") else 1.0
    f = ndp("haz-strength.heat-treated")
    return (f if tig else 1.0) * (f if beyond else 1.0)


def alloy(mat, t, tig=False, raw=None):
    al = raw or raw_alloy(mat, t)
    loss = haz_loss(mat, t, tig)
    return al and {**al, "rho_o": al["rho_o"] * loss, "rho_u": al["rho_u"] * loss}


def alloy_for_section(mat, s):
    ts = [t for t in [e["thickness"] for e in s.get("elements", [])] + [s["flangeThickness"], s["webThickness"]] if t > 0]
    found = [raw_alloy(mat, t) for t in ts]
    if not found or not all(found):
        return None
    tig = any(e["welded"] and e.get("weldProcess", "mig").lower() == "tig" for e in s.get("elements", []))
    return alloy(mat, max(ts), tig, min(found, key=lambda f: f["fo"]))


def default_alloy(mat):
    return raw_alloy(mat, bands_of(mat)[-1][0]) if bands_of(mat) else None


PSI = {"residential": (.7, .5, .3), "A": (.7, .5, .3), "office": (.7, .5, .3), "B": (.7, .5, .3), "selfWeight": (.7, .5, .3),
       "congregation": (.7, .7, .6), "C": (.7, .7, .6), "retail": (.7, .7, .6), "D": (.7, .7, .6),
       "storage": (1.0, .9, .8), "E": (1.0, .9, .8), "snow": (.5, .2, 0.0), "snow_high": (.7, .5, .2),
       "wind": (.6, .2, 0.0), "temperature": (.6, .5, 0.0), "fire": (0.0, 0.0, 0.0)}


def psi(cat):
    return PSI.get(cat, (.4, .3, .2))


def gamma_mf(annex):
    return ndp("gamma-mf", annex)


# ---------------------------------------------------------------- EN 1990
def char_effects(member, a):
    """📐️ Characteristic forces of one action: the line loads [N/m] over the whole span plus the entered forces."""
    L = max(member["length"], 1e-6)
    w = a["gKLine"] + a["qKLine"]
    km, kv = {"cantilever": (0.5, 1.0), "continuous": (1 / 12, 0.5)}.get(member.get("support", "simplySupported"), (1 / 8, 0.5))
    return [a["nK"], a["vYK"], w * L * kv + a["vZK"], w * L * L * km + a["mYK"], a["mZK"], a["torsionK"], a["localLoadK"]]


def vadd(*vs):
    return [sum(c) for c in zip(*vs)]


def vmul(v, f):
    return [x * f for x in v]


def acting_sets(member):
    """🧭️ EN 1990 6.4.3 by enumeration of on/off states of every action; yields (increasing permanent, relieving permanent, acting variable) for every state."""
    rows = [(a, char_effects(member, a)) for a in member["actions"] if a["kind"] != "fire"]
    for state in itertools.product((True, False), repeat=len(rows)):
        marked = [(a, e, on) for (a, e), on in zip(rows, state)]
        yield ([e for a, e, on in marked if a["kind"] == "permanent" and on],
               [e for a, e, on in marked if a["kind"] == "permanent" and not on],
               [(psi(a["category"]), e) for a, e, on in marked if a["kind"] != "permanent" and on])


def total(vectors):
    return vadd([0.0] * 7, *vectors)


def uls_combos(member):
    k_fi = RELIABILITY["k_fi"]
    gamma_g, gamma_q = GG * k_fi, GQ * k_fi
    out = []
    for up, down, var in acting_sets(member):
        g, relief = total(up), vmul(total(down), GG_INF)
        if not var:
            out.append(("uls-g", vadd(vmul(g, gamma_g), relief)))
        for i, (p, lead) in enumerate(var):
            comp = total(vmul(e, gamma_q * q[0]) for j, (q, e) in enumerate(var) if j != i)
            out.append(("uls-610a", vadd(vmul(g, gamma_g), relief, vmul(lead, gamma_q * p[0]), comp)))
            out.append(("uls-610b", vadd(vmul(g, XI * gamma_g), relief, vmul(lead, gamma_q), comp)))
    return out


def sls_combos(member, kind):  # kind: characteristic | frequent | quasiPermanent
    lead_of = {"characteristic": lambda p: 1.0, "frequent": lambda p: p[1], "quasiPermanent": lambda p: p[2]}[kind]
    other_of = 0 if kind == "characteristic" else 2
    out = []
    for up, down, var in acting_sets(member):
        if down:
            continue
        if not var:
            out.append(total(up))
        for i, (p, lead) in enumerate(var):
            out.append(vadd(total(up), vmul(lead, lead_of(p)), total(vmul(e, q[other_of]) for j, (q, e) in enumerate(var) if j != i)))
    return out


def characteristic_line_load(actions):
    """🪟️ Largest |w| of EN 1990 6.14b by enumeration: every subset of the variable line loads (a relieving one may be absent) with each of its loads leading and the others at psi0."""
    line = lambda a: a["gKLine"] + a["qKLine"]
    g = sum(line(a) for a in actions if a["kind"] == "permanent")
    var = [(line(a), psi(a["category"])[0]) for a in actions if a["kind"] not in ("permanent", "fire")]
    worst = abs(g)
    for k in range(1, len(var) + 1):
        for chosen in itertools.combinations(var, k):
            worst = max(worst, *(abs(g + q + sum(p * o for j, (o, p) in enumerate(chosen) if j != i)) for i, (q, _) in enumerate(chosen)))
    return worst


def fire_combos(member):
    """🔥️ EN 1990 (6.11b): G + A_d + sum(psi2 * Q), the actions of kind `fire` at their design value."""
    accidental = total(char_effects(member, a) for a in member["actions"] if a["kind"] == "fire")
    out = []
    for up, down, var in acting_sets(member):
        if not down:
            out.append(vadd(total(up), accidental, total(vmul(e, p[2]) for p, e in var)))
            out += [vadd(total(up), accidental, total(vmul(e, p[1] if i == lead else p[2]) for i, (p, e) in enumerate(var))) for lead, (p, _) in enumerate(var) if p == PSI["wind"]]
    return out


def proxy(id_, length, actions):
    L = max(length, 1e-6)
    return {"id": id_, "length": L, "support": "simplySupported", "actions": actions}


def stress_proxy(id_, length, actions):
    """🫙️ A shell: its forces are membrane stresses, line loads have no meaning on them."""
    return proxy(id_, length, [{**a, "gKLine": 0.0, "qKLine": 0.0} for a in actions])


# ---------------------------------------------------------------- slices
def haz_step(t):
    return "up-to-6" if t <= 0.006 else "up-to-12" if t <= 0.012 else "up-to-25" if t <= 0.025 else "above-25"


def haz_width(t):
    return ndp("haz-mig-width." + haz_step(t))


def haz_width_for(el):
    return haz_width(el["thickness"]) * (1.5 if el.get("weldProcess", "mig").lower() == "tig" else 1.0) * (1.33 if el.get("weldTJunction") else 1.0)


def behaves_outstand(el):
    ts, d = el.get("edgeStiffenerThickness", 0.0), el.get("edgeStiffenerDepth", 0.0)
    return el["outstand"] and not (ts > 0 and ts >= el["thickness"] and d >= ndp("edge-stiffener-min-depth-ratio") * ts)


def plate_rows(table, a, outstand, welded, columns):
    """🔖️ Registry numbers of the buckling class, support and weld state of a plate in `class-limit` (Table 6.2) or `local-buckling` (Table 6.3)."""
    return tuple(ndp(f"{table}.{'a' if a else 'b'}.{'outstand' if outstand else 'internal'}.{'welded' if welded else 'unwelded'}.{column}") for column in columns)


def limits(a, outstand, welded):
    return plate_rows("class-limit", a, outstand, welded, ("beta-1", "beta-2", "beta-3"))


def consts(a, outstand, welded):
    return plate_rows("local-buckling", a, outstand, welded, ("c1", "c2"))


def rho_c(b_eps, a, outstand, welded):
    if b_eps <= limits(a, outstand, welded)[2]:
        return 1.0
    c1, c2 = consts(a, outstand, welded)
    return min(1.0, max(0.0, c1 / b_eps - c2 / b_eps ** 2))


def epsilon(fo):
    return math.sqrt(ndp("epsilon-reference") / fo)


def web_rho_v(slenderness, fo, hw, a):
    """🕸️ Shear buckling factor of a web panel of depth `hw` and stiffener spacing `a` (0 = none) for the slenderness h_w/t_w."""
    flat, panel, limit = ndp("shear-buckling-k-tau"), ndp("shear-buckling.k-tau-panel"), ndp("shear-buckling.slenderness-limit")
    k_tau = flat if a <= 0 else flat + panel * (hw / a) ** 2 if a >= hw else panel + flat * (hw / a) ** 2
    lam = ndp("shear-buckling.slenderness-factor") * slenderness * math.sqrt(fo / E) * math.sqrt(flat / k_tau)
    return 1.0 if lam <= limit else limit / lam


def eta_of(psi_):
    return ndp("stress-gradient.base") + ndp("stress-gradient.slope") * psi_ if psi_ > -1 else ndp("stress-gradient.reversed") / (1 - psi_)


def cls(b_eps, lim):
    return 1 if b_eps <= lim[0] else 2 if b_eps <= lim[1] else 3 if b_eps <= lim[2] else 4


def is_tube(s):
    return s["kind"] in ("tube", "chs")


def tube_dims(s):
    d = max(s["outerDiameter"], s.get("width", 0.0))
    t = max(s["webThickness"], s.get("flangeThickness", 0.0))
    return d, t


def elem_beta_eps(el, fo, eta):
    return (eta if (not el["outstand"] and "web" in el["id"].lower()) else 1.0) * el["width"] / el["thickness"] / epsilon(fo) if el["thickness"] > 0 else math.inf


def fitted(s, el):
    """📏️ (width, thickness) of the space the section leaves for a plate."""
    h, b, tf, tw, k = s["height"], s["width"], s["flangeThickness"], s["webThickness"], s["kind"]
    web = (h - 2 * tf, tw)
    if k in ("box", "rhs"):
        size = web if "web" in el["id"].lower() else (b - 2 * tw, tf)
    elif k == "angle":
        t = max(tf, tw)
        legs = [e["id"] for e in s["elements"] if e["outstand"]]
        size = ((max(h, b) if len(legs) < 2 else h if legs[0] == el["id"] else b) - t, t)
    elif k in ("free", "chs", "tube"):
        return None
    else:
        size = web if not el["outstand"] else (b - tw, tf) if k == "channel" else ((b - tw) / 2, tf)
    return size if min(size) > 0 else None


def resisting(s):
    """🪶️ The section with every wall as thin as the thinnest plate entered for it."""
    out = dict(s)
    for el in s.get("elements", []):
        size = fitted(s, el)
        if not size or not 0 < el["thickness"] < size[1]:
            continue
        web = "web" in el["id"].lower() if s["kind"] in ("box", "rhs") else not el["outstand"]
        for field in ("webThickness", "flangeThickness") if s["kind"] == "angle" else ("webThickness" if web else "flangeThickness",):
            out[field] = min(out[field], el["thickness"])
    return out


def judged(s, el):
    size = fitted(s, el)
    return {**el, "width": max(el["width"], size[0]), "thickness": min(el["thickness"], size[1])} if size else el


def section_class(s, fo, a, eta):
    if is_tube(s):
        d, t = tube_dims(s)
        return cls(3 * math.sqrt(d / t) / epsilon(fo), limits(a, False, False))
    return max([cls(elem_beta_eps(judged(s, e), fo, eta), limits(a, behaves_outstand(e), e["welded"])) for e in s.get("elements", [])] or [1])


def heat(el, clear, ctx):
    """🔥️ The HAZ of a plate's own weld as an interval along the plate (0 at the root), or None."""
    if el is None or ctx["haz"] is None or not el["welded"]:
        return None
    if el.get("weldDirection", "longitudinal").lower() == "transverse":
        return (0.0, clear)
    bh, wp = haz_width_for(el), el.get("weldPosition", 0.0)
    return (wp - bh, wp + bh)


def parts_of(s, el, ctx, clear, hot):
    """✂️ The plate cut at the ends of every HAZ: each piece in the HAZ of its own weld or of one behind a junction (`hot`, intervals) keeps at most rho_haz."""
    w = max(min(el["width"], clear), 0.0)
    rho = rho_c(elem_beta_eps(judged(s, el), ctx["fo"], ctx["eta"]), ctx["a"], behaves_outstand(el), el["welded"]) if ctx["local"] else 1.0
    if ctx["haz"] is None:
        return [(0.0, w, rho)]
    own = heat(el, w, ctx)
    spans = [i for i in ([own] if own else []) + hot if min(i[1], w) > max(i[0], 0.0)]
    marks = sorted({0.0, w} | {min(max(x, 0.0), w) for i in spans for x in i})
    out = [(p, q, min(rho, ctx["haz"]) if any(i[0] <= (p + q) / 2 <= i[1] for i in spans) else rho) for p, q in zip(marks, marks[1:]) if q - p > 1e-12]
    return out or [(0.0, w, rho)]


def find(els, outstand, i):
    lst = [e for e in els if e["outstand"] == outstand]
    return (lst[i] if i < len(lst) else lst[0]) if lst else None


def find_named(els, web, i):
    lst = [e for e in els if ("web" in e["id"].lower()) == web]
    return (lst[i] if i < len(lst) else lst[0]) if lst else None


def make_strips(s, ctx):
    """🧩️ The plates of a section as members of a graph: every plate runs between two junctions; the heat of a weld that reaches a junction covers it and goes on into every other plate there."""
    h, b, tf, tw = s["height"], s["width"], s["flangeThickness"], s["webThickness"]
    hw = max(h - 2 * tf, 0.0)
    els, kind = s.get("elements", []), s["kind"]
    plates, joints_ = [], {}

    def plate(el, role, clear, t, place, start, end):
        plates.append((el, role, max(clear, 0.0), t, place, start, end))

    if kind in ("box", "rhs"):
        clear = b - 2 * tw
        for i, sg in enumerate((1, -1)):
            zc = sg * (h - tf) / 2
            plate(find_named(els, False, i), "F", clear, tf, lambda x, zc=zc: (x - clear / 2, zc), (i, 0), (i, 1))
            for side, y in enumerate((-1, 1)):
                joints_[(i, side)] = (y * (b - tw) / 2, zc, tw, tf)
        for side, y in enumerate((-1, 1)):
            plate(find_named(els, True, side), "W", hw, tw, lambda x, yc=y * (b - tw) / 2: (yc, hw / 2 - x), (0, side), (1, side))
    elif kind == "angle":
        t = max(tf, tw)
        joints_["heel"] = (t / 2, t / 2, t, t)
        plate(find(els, True, 0), "W", h - t, t, lambda x: (t / 2, t + x), "heel", None)
        plate(find(els, True, 1), "F", b - t, t, lambda x: (t + x, t / 2), "heel", None)
    else:
        wo = b - tw if kind == "channel" else (b - tw) / 2
        for i, sg in enumerate((1, -1)):
            zc = sg * (h - tf) / 2
            joints_[i] = (0.0, zc, tw, tf)
            for d in (1,) if kind == "channel" else (1, -1):
                plate(find(els, True, i), "F", wo, tf, lambda x, d=d, zc=zc: (d * (tw / 2 + x), zc), i, None)
        plate(find(els, False, 0), "W", hw, tw, lambda x: (0.0, hw / 2 - x), 0, 1)
    past = {}
    for el, _, clear, _, _, start, end in plates:
        own = heat(el, clear, ctx)
        if own is None:
            continue
        crosses = el.get("weldDirection", "longitudinal").lower() == "transverse"
        for node, reach in ((start, -own[0]), (end, own[1] - clear)):
            if node is not None and (crosses or reach > 0):
                past[node] = max(past.get(node, 0.0), reach)
    out = [dict(y=y, z=z, dy=dy, dz=dz, thin="z", f=ctx["haz"] if node in past else 1.0, role="S") for node, (y, z, dy, dz) in joints_.items()]
    for el, role, clear, t, place, start, end in plates:
        ends = clear if el is None else max(min(el["width"], clear), 0.0)
        hot = ([(0.0, past[start])] if start in past else []) + ([(ends - past[end], ends)] if end in past else [])
        for p, q, factor in [(0.0, clear, 1.0)] if el is None else parts_of(s, el, ctx, clear, hot):
            y, z = place((p + q) / 2)
            dy, dz = (t, q - p) if role == "W" else (q - p, t)
            out.append(dict(y=y, z=z, dy=dy, dz=dz, thin="y" if role == "W" else "z", f=factor, role=role))
    return out


def integrate(strips, n=120):
    """📐️ Section properties by midpoint integration over n*n cells per strip; the outer fibre stays that of the real plate, whose thickness is only reduced in the calculation."""
    cells = []
    ymin = zmin = math.inf
    ymax = zmax = -math.inf
    for s in strips:
        dy = s["dy"] * (s["f"] if s["thin"] == "y" else 1.0)
        dz = s["dz"] * (s["f"] if s["thin"] == "z" else 1.0)
        if dy <= 0 or dz <= 0:
            continue
        cells.append((s["y"], s["z"], dy, dz, s["role"]))
        ymin, ymax = min(ymin, s["y"] - s["dy"] / 2), max(ymax, s["y"] + s["dy"] / 2)
        zmin, zmax = min(zmin, s["z"] - s["dz"] / 2), max(zmax, s["z"] + s["dz"] / 2)
    A = Sy = Sz = Av = Af = 0.0
    for y, z, dy, dz, role in cells:
        a = dy * dz
        A += a
        Sy += a * y
        Sz += a * z
        if role == "W":
            Av += a
        else:
            Af += a
    if A <= 0:
        return dict(a=0, iy=0, iz=0, wy=0, wz=0, yg=0, zg=0, av=0, af=0)
    yg, zg = Sy / A, Sz / A
    iy = iz = 0.0
    for y, z, dy, dz, role in cells:
        da = dy * dz / (n * n)
        for i in range(n):
            zz = z - dz / 2 + (i + 0.5) * dz / n
            for j in range(n):
                yy = y - dy / 2 + (j + 0.5) * dy / n
                iy += da * (zz - zg) ** 2
                iz += da * (yy - yg) ** 2
    wy = iy / max(zmax - zg, zg - zmin, 1e-12)
    wz = iz / max(ymax - yg, yg - ymin, 1e-12)
    return dict(a=A, iy=iy, iz=iz, wy=wy, wz=wz, yg=yg, zg=zg, av=Av, af=Af)


_cache = {}


def props(s, ctx):
    key = (json.dumps(s, sort_keys=True), ctx["fo"], ctx["a"], round(ctx["eta"], 12), ctx["local"], ctx["haz"])
    if key in _cache:
        return _cache[key]
    if is_tube(s):
        d, t = tube_dims(s)
        di = max(d - 2 * t, 0.0)
        f = rho_c(3 * math.sqrt(d / t) / epsilon(ctx["fo"]), ctx["a"], False, False) if ctx["local"] else 1.0
        A = math.pi / 4 * (d * d - di * di)
        I = math.pi / 64 * (d ** 4 - di ** 4)
        r = dict(a=A * f, iy=I * f, iz=I * f, wy=2 * I / d * f, wz=2 * I / d * f, yg=0.0, zg=0.0, av=2 * A * f / math.pi, af=2 * A * f / math.pi)
    else:
        r = integrate(make_strips(s, ctx), n=40)
    _cache[key] = r
    return r


SOLID = False


@functools.lru_cache(maxsize=None)
def solid_i_torsion(h, b, tf, tw):
    """🧱️ (I_t [m⁴], I_w [m⁶]) of the sharp-cornered I section by the third-party library `sectionproperties` on a mesh of 1 mm²; the thin-wall sums overestimate both by about 1 %."""
    from sectionproperties.analysis import Section
    from sectionproperties.pre import Geometry
    from shapely.geometry import Polygon

    y1, y2, z1, z2 = b / 2, tw / 2, h / 2, h / 2 - tf
    outline = [(-y1, -z1), (y1, -z1), (y1, -z2), (y2, -z2), (y2, z2), (y1, z2), (y1, z1), (-y1, z1), (-y1, z2), (-y2, z2), (-y2, -z2), (-y1, -z2)]
    shape = Geometry(Polygon([(y * 1e3, z * 1e3) for y, z in outline]))
    shape.create_mesh(mesh_sizes=[1.0])
    section = Section(shape)
    section.calculate_geometric_properties()
    section.calculate_warping_properties()
    return section.get_j() * 1e-12, section.get_gamma() * 1e-18


def geometry(s):
    h, b, tf, tw = s["height"], s["width"], s["flangeThickness"], s["webThickness"]
    hw = max(h - 2 * tf, 0.0)
    k = s["kind"]
    if k in ("tube", "chs"):
        d, t = tube_dims(s)
        di = max(d - 2 * t, 0.0)
        A = math.pi / 4 * (d * d - di * di)
        I = math.pi / 64 * (d ** 4 - di ** 4)
        return dict(a=A, iy=I, iz=I, it=2 * math.pi * ((d - t) / 2) ** 3 * t, iw=0.0)
    if k in ("box", "rhs"):
        A = 2 * b * tf + 2 * hw * tw
        iy = (b * h ** 3 - max(b - 2 * tw, 0) * hw ** 3) / 12
        iz = (h * b ** 3 - hw * max(b - 2 * tw, 0) ** 3) / 12
        am = max(b - tw, 0) * max(h - tf, 0)
        st = 2 * max(b - tw, 0) / max(tf, 1e-12) + 2 * max(h - tf, 0) / max(tw, 1e-12)
        return dict(a=A, iy=iy, iz=iz, it=4 * am * am / max(st, 1e-12), iw=0.0)
    if k == "angle":
        t = max(tf, tw)
        return dict(a=(b + h - t) * t, iy=t * h ** 3 / 12 + b * t ** 3 / 12, iz=t * b ** 3 / 12 + h * t ** 3 / 12, it=(b + h - t) * t ** 3 / 3, iw=0.0)
    if k == "channel":
        A = 2 * b * tf + hw * tw
        iy = (b * h ** 3 - max(b - tw, 0) * hw ** 3) / 12
        yg = 2 * b * tf * (b / 2 - tw / 2) / max(A, 1e-12)
        iz = 2 * tf * b ** 3 / 12 + hw * tw ** 3 / 12 + 2 * b * tf * (b / 2 - tw / 2 - yg) ** 2 + hw * tw * yg * yg
        bc, hc = max(b - tw / 2, 0), max(h - tf, 0)
        iw = hc * hc * bc ** 3 * tf / 12 * (3 * bc * tf + 2 * hc * tw) / max(6 * bc * tf + hc * tw, 1e-12)
        return dict(a=A, iy=iy, iz=iz, it=(2 * b * tf ** 3 + hw * tw ** 3) / 3, iw=iw)
    A = 2 * b * tf + hw * tw
    iy = (b * h ** 3 - max(b - tw, 0) * hw ** 3) / 12
    iz = 2 * (tf * b ** 3 / 12) + hw * tw ** 3 / 12
    it, iw = solid_i_torsion(h, b, tf, tw) if SOLID else ((2 * b * tf ** 3 + hw * tw ** 3) / 3, tf * b ** 3 * (h - tf) ** 2 / 24)
    return dict(a=A, iy=iy, iz=iz, it=it, iw=iw)


def plastic(s):
    h, b, tf, tw = s["height"], s["width"], s["flangeThickness"], s["webThickness"]
    hw = max(h - 2 * tf, 0.0)
    k = s["kind"]
    g = props(s, ctx_gross(250e6, True))
    if k in ("tube", "chs"):
        d, t = tube_dims(s)
        w = (d ** 3 - max(d - 2 * t, 0) ** 3) / 6
        return w, w
    if k in ("box", "rhs"):
        return b * tf * (h - tf) + tw * hw * hw / 2, hw * tw * (b - tw) + tf * b * b / 2
    if k == "angle":
        return g["wy"], g["wz"]
    if k == "channel":
        return b * tf * (h - tf) + tw * hw * hw / 4, g["wz"]
    return b * tf * (h - tf) + tw * hw * hw / 4, tf * b * b / 2 + hw * tw * tw / 4


def ctx_gross(fo, a):
    return dict(fo=fo, a=a, eta=1.0, local=False, haz=None)


# ---------------------------------------------------------------- stability
def chi_ap(lam, alpha, lam0):
    """🔁️ Root of the Ayrton-Perry equation (1-chi)(1-chi*lam^2) = alpha*(lam-lam0)*chi in (0,1]."""
    if lam <= lam0:
        return 1.0
    k = alpha * (lam - lam0)
    lo, hi = 0.0, 1.0
    f = lambda x: (1 - x) * (1 - x * lam * lam) - k * x
    if f(1.0) >= 0:
        return 1.0
    for _ in range(80):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def buckling_shape(s):
    """🧭️ Second moments and shear-centre offsets (y0, z0) that compression buckling reads: of a channel its own axes with the shear centre outside the web, of an angle the principal axes (minor one last) with the shear centre where the leg centrelines meet, else the axes y and z without an offset."""
    geo = geometry(s)
    h, b, tf, tw = s["height"], s["width"], s["flangeThickness"], s["webThickness"]
    if s["kind"] == "channel":
        bc, hc = max(b - tw / 2, 0), max(h - tf, 0)
        yg = b * tf * (b - tw) / max(geo["a"], 1e-18)
        return geo["iy"], geo["iz"], yg + 3 * bc * bc * tf / max(6 * bc * tf + hc * tw, 1e-18), 0.0
    if s["kind"] != "angle":
        return geo["iy"], geo["iz"], 0.0, 0.0
    t = max(tf, tw)
    parts = [(t * h, t / 2, h / 2, t, h), ((b - t) * t, (b + t) / 2, t / 2, b - t, t)]
    area = sum(a for a, *_ in parts)
    yc, zc = sum(a * y for a, y, *_ in parts) / area, sum(a * z for a, _, z, *_ in parts) / area
    yy = sum(a * (w * w / 12 + (y - yc) ** 2) for a, y, z, w, d in parts)
    zz = sum(a * (d * d / 12 + (z - zc) ** 2) for a, y, z, w, d in parts)
    yz = sum(a * (y - yc) * (z - zc) for a, y, z, w, d in parts)
    values, vectors = numpy.linalg.eigh([[yy, yz], [yz, zz]])
    offset = vectors.T @ numpy.array([t / 2 - yc, t / 2 - zc])
    return float(values[1]), float(values[0]), float(offset[0]), float(offset[1])


def compression(s, member, area):
    """🌀️ `((I_y, L_y), (I_z, L_z), N_cr)` of a compressed member: an angle takes both lengths as the longer one; N_cr is the torsional load, for a channel or an angle the smallest root of the cubic that couples it with bending."""
    k = {"continuous": 0.7, "cantilever": 2.0}.get(member.get("support", "simplySupported"), 1.0)
    ly, lz, lt = (member[f"bucklingLength{x}"] if member[f"bucklingLength{x}"] > 0 else k * member["length"] for x in "YZT")
    iy, iz, y0, z0 = buckling_shape(s)
    if s["kind"] == "angle":
        ly = lz = max(ly, lz)
    geo = geometry(s)
    polar = (iy + iz) / max(area, 1e-18) + y0 * y0 + z0 * z0
    if lt <= 0 or polar <= 0:
        return (iy, ly), (iz, lz), math.inf
    twist = (G * geo["it"] + math.pi ** 2 * E * geo["iw"] / lt ** 2) / polar
    if s["kind"] not in ("channel", "angle"):
        return (iy, ly), (iz, lz), twist
    along, across = math.pi ** 2 * E * iz / lz ** 2, math.pi ** 2 * E * iy / ly ** 2
    poly = numpy.polynomial.Polynomial
    n = poly([0, 1])
    cubic = polar * (n - along) * (n - across) * (n - twist) - n ** 2 * z0 ** 2 * (n - across) - n ** 2 * y0 ** 2 * (n - along)
    return (iy, ly), (iz, lz), min(root.real for root in cubic.roots() if abs(root.imag) < 1e-6 * twist and root.real > 0)


def lam_bar(L, I, A, fo):
    if I <= 0 or A <= 0 or L <= 0:
        return 0.0
    ncr = math.pi ** 2 * E * I / L ** 2
    return math.sqrt(A * fo / ncr)


def kappa(k0, lam, a):
    """🔗️ Table 6.5 by buckling class, not above the registered straight line from k0 at 0.2 to 1 at its end slenderness; 1 without a longitudinal weld (k0 None)."""
    if k0 is None:
        return 1.0
    k0 = min(1.0, max(0.0, k0))
    line = k0 + (1 - k0) * min(1.0, max(0.0, (lam - 0.2) / (ndp("kappa-end-lambda") - 0.2)))
    if a:
        lost = 1 - k0
        table = 1 - lost / 10 ** lam - (ndp("kappa-table.a.constant") + ndp("kappa-table.a.share") * (1 - lost)) * math.exp(ndp("kappa-table.a.exponent") * (1 - lam) * math.log(lam)) if lam > 0 else k0
    else:
        table = 1 + ndp("kappa-table.b.first") * (ndp("kappa-table.b.base") * lam) ** (ndp("kappa-table.b.shift") - lam) - ndp("kappa-table.b.second") * lam ** (ndp("kappa-table.b.exponent") * (1 - lam)) if lam > ndp("kappa-table.b.limit") else 1.0
    return max(0.0, min(line, table))


def chi_twist(lam, a):
    return min(chi_ap(lam, buckling_curve(a)[0], ndp("torsional-curve.lambda-0")), chi_ap(lam, ndp("torsional-curve.general.alpha"), ndp("torsional-curve.general.lambda-0")))


def ratio(x, r):
    if abs(x) < 1e-12:
        return 0.0
    if r <= 0:
        return 1e6
    return min(abs(x) / r, 1e6)


def curve(name):
    """📉️ (alpha, lambda_0) of a buckling curve of the registry."""
    return ndp(f"{name}.alpha"), ndp(f"{name}.lambda-0")


def buckling_curve(a):
    return curve("buckling-curve.a" if a else "buckling-curve.b")


def ltb_curve(c):
    return curve("ltb-curve.class-1-2" if c <= 2 else "ltb-curve.class-3-4")


def shape_factor(c, wpl, wel, b_eps, lim):
    a12 = min(max(wpl / wel, 1.0), 1.25) if wel > 0 else 1.0
    if c <= 2:
        return a12
    if c == 3:
        span = max(lim[2] - lim[1], 1e-12)
        return min(max(1 + (lim[2] - b_eps) / span * (a12 - 1), 1.0), a12)
    return 1.0


def taken(v, resistance):
    """✂️ Share of the yield strength a shear force between half and all of its resistance uses up."""
    share = abs(v) / resistance if resistance > 0 else 0.0
    return (2 * share - 1) ** 2 if 0.5 < share < 1.0 else 0.0


def web_spacings(length, positions):
    """🦴️ Web panel widths between the transverse stiffeners inside the girder and its ends; `[0.0]` (unstiffened) without a stiffener."""
    inner = sorted({round(p, 9) for p in positions if 0.0 < p < length})
    if not inner:
        return [0.0]
    edges = [0.0] + inner + [length]
    return [b - a for a, b in zip(edges, edges[1:])]


def member_checks(member, s, mat, annex, out, positions=()):
    al = alloy_for_section(mat, s)
    if al is None:
        out.append({"id": f"en1999.3.2.alloy.{member['id']}", "utilization": 1.0})
        return
    fo, fu, a = al["fo"], al["fu"], al["a"]
    geo = geometry(s)
    lib = {}

    def put(cid, u):
        key = f"{cid}.{member['id']}"
        lib[key] = max(lib.get(key, -1e18), u)

    for name, eff in uls_combos(member):
        n, vy, vz, my, mz, tt, fl = eff
        gross = props(s, ctx_gross(fo, a))
        c = -n / max(gross["a"], 1e-18) + (abs(mz) / max(gross["wz"], 1e-18) if s["kind"] in ("box", "rhs", "channel", "angle") else 0.0)
        s1, s2 = c + abs(my) / max(gross["wy"], 1e-18), c - abs(my) / max(gross["wy"], 1e-18)
        smax, smin = max(s1, s2), min(s1, s2)
        eta = eta_of(smin / smax) if smax > 0 else 1.0
        klass = section_class(s, fo, a, eta)
        base = dict(fo=fo, a=a, eta=eta, local=True, haz=None)
        loc_p = props(s, base)
        eff_o = props(s, {**base, "haz": al["rho_o"]})
        haz_o = props(s, {**base, "local": False, "haz": al["rho_o"]})
        haz_u = props(s, {**base, "local": False, "haz": al["rho_u"]})
        has_haz = any(e["welded"] for e in s.get("elements", []))
        # per element classification utilization
        for el in (judged(s, e) for e in s.get("elements", [])):
            b_eps = elem_beta_eps(el, fo, eta)
            lim = limits(a, behaves_outstand(el), el["welded"])
            lib[f"en1999.6.1.4.class.{member['id']}.{el['id']}"] = max(lib.get(f"en1999.6.1.4.class.{member['id']}.{el['id']}", -1e18), b_eps / lim[2])
        nt_yield = haz_o["a"] * fo / GM1
        nt_ult = (haz_u["a"] if has_haz else ndp("net-section.factor") * gross["a"]) * fu / GM2
        crossed = member["transverseWeld"]
        weld_f = min(al["rho_u"] * fu / GM2, fo / GM1) if crossed else math.inf
        nt_rd = min(nt_yield, nt_ult, loc_p["a"] * weld_f)
        nc_rd = min(eff_o["a"] * fo / GM1, loc_p["a"] * weld_f)
        nabs, nrd = (n, nt_rd) if n >= 0 else (-n, nc_rd)
        put("en1999.6.2.3.n", nabs / nrd if nrd else 0.0)
        wpl_y, wpl_z = plastic(s)
        if is_tube(s):
            d, t = tube_dims(s)
            gb, glim = 3 * math.sqrt(d / t) / epsilon(fo), limits(a, False, False)
        else:
            cand = [(elem_beta_eps(judged(s, e), fo, eta), limits(a, behaves_outstand(e), e["welded"])) for e in s.get("elements", [])]
            gb, glim = max(cand, key=lambda x: x[0] / x[1][2]) if cand else (0.0, (math.inf,) * 3)
        al_y = 1.0 if has_haz else shape_factor(klass, wpl_y, gross["wy"], gb, glim)
        al_z = 1.0 if has_haz else shape_factor(klass, wpl_z, gross["wz"], gb, glim)
        wy = eff_o["wy"] if has_haz else (loc_p["wy"] if klass == 4 else gross["wy"])
        wz = eff_o["wz"] if has_haz else (loc_p["wz"] if klass == 4 else gross["wz"])
        m_free = al_y * wy * fo / GM1
        mry, mrz = min(m_free, loc_p["wy"] * weld_f), min(al_z * wz * fo / GM1, loc_p["wz"] * weld_f)
        v_keep = al["rho_o"] if crossed else math.inf
        vpl_z = min(haz_o["av"], gross["av"] * v_keep) * fo / (math.sqrt(3) * GM1)
        vpl_y = min(haz_o["af"], gross["af"] * v_keep) * fo / (math.sqrt(3) * GM1)
        mrz *= 1 - taken(vy, vpl_y)
        put("en1999.6.2.5.m", abs(my) / mry if mry else 0.0)
        put("en1999.6.2.5.mz", ratio(mz, mrz))
        hw = max(s["height"] - 2 * s["flangeThickness"], 0.0)
        tw = s["webThickness"]
        if is_tube(s) or tw <= 0 or hw <= 0:
            rv = 1.0
        else:
            rvs = []
            for a_sp in web_spacings(member["length"], positions):
                rvs.append(web_rho_v(hw / tw, fo, hw, a_sp))
            rv = min(rvs)
        vb = rv * vpl_z
        put("en1999.6.2.6.v", abs(vz) / vpl_z if vpl_z else 0.0)
        put("en1999.6.2.6.vy", abs(vy) / vpl_y if vpl_y else 0.0)
        put("en1999.6.7.4.vb", abs(vz) / vb if vb else 0.0)
        wt = torsion_modulus(s)
        tau_t = abs(tt) / wt if wt > 0 else 0.0
        trd = wt * fo / (math.sqrt(3) * GM1)
        put("en1999.6.2.7.t", abs(tt) / trd if abs(tt) >= 1e-12 and trd > 1e-18 else (0.0 if abs(tt) < 1e-12 else 1e6))
        vrt = min(vpl_z, vb) * max(1 - tau_t * math.sqrt(3) * GM1 / fo, 0.0)
        put("en1999.6.2.7.vt", ratio(vz, vrt) if vrt > abs(vz) * 1e-6 else (0.0 if abs(vz) < 1e-12 else 1e6))
        if not is_tube(s):
            webs = 2.0 if s["kind"] in ("box", "rhs") else 1.0
            frd = webs * min(patch_rd(hw, tw, s["width"], s["flangeThickness"], member["bearingLength"], a_sp, fo) for a_sp in web_spacings(member["length"], positions))
            put("en1999.6.7.5.patch", abs(fl) / frd if abs(fl) >= 1e-12 and frd > abs(fl) * 1e-6 else (0.0 if abs(fl) < 1e-12 else 1e6))
        vr = min(vpl_z, vb)
        rho_v = (2 * abs(vz) / vr - 1) ** 2 if vr > 0 and abs(vz) > 0.5 * vr else 0.0
        mv = max(mry - rho_v * haz_o["av"] ** 2 / (4 * max(tw, 1e-9)) * fo / GM1, 0.0)
        put("en1999.6.2.8.mv", abs(my) / mv if mv else (0.0 if abs(my) < 1e-12 else 1e6))
        nm_rd = (nt_rd if n >= 0 else nc_rd) * max(0.0, 1 - taken(vz, vr) * haz_o["av"] / gross["a"])
        if taken(vz, vr) > 0:
            mry = min(mry, mv)
        if klass >= 3 or has_haz:
            e_nz = abs(loc_p["zg"] - gross["zg"]) if klass == 4 else 0.0
            e_ny = abs(loc_p["yg"] - gross["yg"]) if klass == 4 else 0.0
            unm = ratio(nabs, nm_rd) + ratio(abs(my) + nabs * e_nz, mry) + ratio(abs(mz) + nabs * e_ny, mrz)
        else:
            psi_ = ndp("psi-section-tube") if s["kind"] in ("tube", "chs") else 1.0 if s["kind"] in ("box", "rhs", "angle", "channel") else min(max(al_y * al_y, 1.0), ndp("psi-section-i"))
            unm = ratio(nabs, nm_rd) ** psi_ + ratio(my, mry) + ratio(mz, mrz)
        put("en1999.6.2.9.nm", unm)
        llt = member["ltbLength"] if member["ltbLength"] > 0 else member["length"]
        aloc = loc_p["a"]
        k0 = eff_o["a"] / aloc if has_haz and aloc > 0 else None
        alpha, l0 = buckling_curve(a)
        nc = max(-n, 0.0)

        def omega(kc, L):
            if not member["transverseWeld"]:
                return 1.0
            local = min(al["rho_o"] / max(kc, 1e-9), 1.0)
            return 1.0 - (1.0 - local) * abs(math.sin(math.pi * member["transverseWeldOffset"] / L)) if L > 0 else 1.0

        def nb(I, L):
            lam = lam_bar(L, I, aloc, fo)
            kc = kappa(k0, lam, a) * chi_ap(lam, alpha, l0)
            return lam, omega(kc, L) * kc * aloc * fo / GM1

        flex_y, flex_z, ncrt = compression(s, member, gross["a"])
        lam_z, nbz = nb(*flex_z)
        lam_y, nby = nb(*flex_y)
        put("en1999.6.3.1.fb", ratio(nc, nby))
        put("en1999.6.3.1.fb.z", ratio(nc, nbz))
        if has_haz or member["transverseWeld"]:
            put("en1999.6.3.1.haz", ratio(nc, min(nby, nbz)))
        lam_t = math.sqrt(aloc * fo / ncrt) if math.isfinite(ncrt) and ncrt > 0 else 0.0
        kct = kappa(k0, lam_t, a) * chi_twist(lam_t, a)
        nbt = omega(kct, member["bucklingLengthT"] if member["bucklingLengthT"] > 0 else {"continuous": 0.7, "cantilever": 2.0}.get(member.get("support", "simplySupported"), 1.0) * member["length"]) * kct * aloc * fo / GM1
        put("en1999.6.3.1.tb", ratio(nc, nbt))
        if s["kind"] in ("channel", "angle"):
            nby, nbz = min(nby, nbt), min(nbz, nbt)
        if member["restrainedLtb"] or llt <= 0 or geo["iz"] <= 0:
            mcr = math.inf
        else:
            mcr = member["c1"] * math.pi ** 2 * E * geo["iz"] / llt ** 2 * math.sqrt(max(geo["iw"] / geo["iz"] + llt ** 2 * G * geo["it"] / (math.pi ** 2 * E * geo["iz"]), 0.0))
        lam_lt = math.sqrt(m_free * GM1 / mcr) if math.isfinite(mcr) and mcr > 0 else 0.0
        a_lt, l0_lt = ltb_curve(klass)
        chi_lt = chi_ap(lam_lt, a_lt, l0_lt)
        om_lt = omega(chi_lt, llt)
        mb = om_lt * chi_lt * m_free
        put("en1999.6.3.2.ltb", ratio(my, mb))
        eta_c, gam_c, xi_c = 0.8, 1.0, 0.8
        eq59 = ratio(nc, nby) ** eta_c + ratio(my, om_lt * m_free) ** gam_c + ratio(mz, mrz) ** xi_c
        eq60 = ratio(nc, nbz) ** eta_c + ratio(my, mb) ** gam_c + ratio(mz, mrz) ** xi_c
        put("en1999.6.3.3.int", max(eq59, eq60))
    # serviceability
    base = dict(fo=fo, a=a, eta=1.0, local=True, haz=None)
    p = props(s, base)
    kw = {"simplySupported": 5 / 48, "continuous": 1 / 32, "cantilever": 0.25}[member.get("support", "simplySupported")]
    ratio_lim = DEFL * (0.5 if member.get("support") == "cantilever" else 1.0)
    for e in sls_combos(member, "quasiPermanent"):
        w = kw * abs(e[3]) * member["length"] ** 2 / (E * p["iy"]) if p["iy"] > 0 else 0.0
        put("en1999.7.2.defl-qp", w / (member["length"] / ratio_lim))
    for e in sls_combos(member, "characteristic"):
        w = kw * abs(e[3]) * member["length"] ** 2 / (E * p["iy"]) if p["iy"] > 0 else 0.0
        put("en1999.7.2.defl", w / (member["length"] / ratio_lim))
        sig = abs(e[0]) / p["a"] + abs(e[3]) / p["wy"] + abs(e[4]) / p["wz"]
        put("en1999.7.2.stress", sig / (SIGMA_RATIO * fo))
    for e in sls_combos(member, "frequent"):
        sig = abs(e[0]) / p["a"] + abs(e[3]) / p["wy"] + abs(e[4]) / p["wz"]
        put("en1999.7.2.sls-freq", sig / (SIGMA_RATIO * fo))
    for k_, v in lib.items():
        out.append({"id": k_, "utilization": v})



# ---------------------------------------------------------------- weld runs and free outlines
def apply_runs(member, s, runs):
    """🧵️ The member and section a member's weld runs imply: run flags override the element flags (transverse last), the nearest transverse run is the localized weld."""
    m, sec = dict(member), json.loads(json.dumps(s))
    for r in sorted(runs, key=lambda r: r["direction"] == "transverse"):
        for el in sec.get("elements", []):
            if el["id"] == r["elementId"]:
                el.update(welded=True, weldPosition=max(r["offset"], 0.0), weldProcess=r["process"], weldTJunction=r["tJunction"], weldDirection=r["direction"])
    xs = [max(min(r["start"], member["length"] - r["start"]), 0.0) for r in runs if r["direction"] == "transverse"]
    if xs:
        m["transverseWeld"], m["transverseWeldOffset"] = True, min(xs)
    return m, sec


def ring_groups(vertices, sid):
    rings = {}
    for v in vertices:
        if v["sectionId"] == sid:
            r = rings.setdefault(v["ring"], {"pts": [], "els": []})
            r["pts"].append((v["y"], v["z"]))
            r["els"].append(v["elementId"])
    return rings


def slice_props(rings, n=4000):
    """🔷️ Polygon-with-holes properties by even-odd scan-line integration (independent of the shoelace sums of the Rust)."""
    outer = rings["outer"]["pts"]
    z0, z1 = min(p[1] for p in outer), max(p[1] for p in outer)
    dz = (z1 - z0) / n
    a = sy = sz = iyy = izz = 0.0
    for i in range(n):
        z = z0 + (i + 0.5) * dz
        xs = []
        for r in rings.values():
            pts = r["pts"]
            for k in range(len(pts)):
                (ya, za), (yb, zb) = pts[k], pts[(k + 1) % len(pts)]
                if (za > z) != (zb > z):
                    xs.append(ya + (z - za) * (yb - ya) / (zb - za))
        xs.sort()
        for j in range(0, len(xs) - 1, 2):
            lo, hi = xs[j], xs[j + 1]
            a += (hi - lo) * dz
            sy += (hi * hi - lo * lo) / 2 * dz
            sz += (hi - lo) * z * dz
            iyy += (hi - lo) * z * z * dz
            izz += (hi ** 3 - lo ** 3) / 3 * dz
    yg, zg = sy / a, sz / a
    return dict(a=a, yg=yg, zg=zg, iy=iyy - a * zg * zg, iz=izz - a * yg * yg, o_iy=iyy, o_iz=izz)


def free_effective(s, rings, p, fo, a, eta, haz=1.0):
    """🔷️ Strip model: every edge naming a plate element is classified with its length as b; a class-4 edge loses (1-rho)*b*t and a welded one at least (1-haz)*b*t at its midpoint."""
    klass, gov, lim_gov = 1, 0.0, math.inf
    lost = sy = sz = iy_l = iz_l = 0.0
    els = {e["id"]: e for e in s.get("elements", [])}
    for r in rings.values():
        pts, names = r["pts"], r["els"]
        for i, name in enumerate(names):
            if not name or name not in els:
                continue
            e = {**els[name], "width": math.dist(pts[i], pts[(i + 1) % len(pts)])}
            ln = e["width"]
            b_eps = elem_beta_eps(e, fo, eta)
            lim = limits(a, behaves_outstand(e), e["welded"])
            c = cls(b_eps, lim)
            if c > klass or (c == klass and b_eps / lim[2] > gov / lim_gov):
                gov, lim_gov = b_eps, lim[2]
            klass = max(klass, c)
            keeps = rho_c(b_eps, a, behaves_outstand(e), e["welded"])
            da = (1.0 - (min(keeps, haz) if e["welded"] else keeps)) * ln * e["thickness"]
            if da <= 0 or ln <= 0:
                continue
            (ya, za), (yb, zb) = pts[i], pts[(i + 1) % len(pts)]
            ym, zm, cs, sn = (ya + yb) / 2, (za + zb) / 2, (yb - ya) / ln, (zb - za) / ln
            lost += da
            sy += da * ym
            sz += da * zm
            iy_l += da * (zm * zm + (ln * ln * sn * sn + e["thickness"] ** 2 * cs * cs) / 12)
            iz_l += da * (ym * ym + (ln * ln * cs * cs + e["thickness"] ** 2 * sn * sn) / 12)
    ae = p["a"] - lost
    yg, zg = (p["a"] * p["yg"] - sy) / ae, (p["a"] * p["zg"] - sz) / ae
    iy, iz = p["o_iy"] - iy_l - ae * zg * zg, p["o_iz"] - iz_l - ae * yg * yg
    outer = rings["outer"]["pts"]
    zm_, ym_ = max(abs(q[1] - zg) for q in outer), max(abs(q[0] - yg) for q in outer)
    return dict(klass=klass, a=ae, iy=iy, iz=iz, wy=iy / zm_, wz=iz / ym_)


def free_member_checks(member, s, mat, annex, vertices, out):
    al = alloy_for_section(mat, s)
    if al is None:
        out.append({"id": f"en1999.3.2.alloy.{member['id']}", "utilization": 1.0})
        return
    rings = ring_groups(vertices, s["id"])
    if "outer" not in rings:
        return
    p = slice_props(rings)
    zm_, ym_ = max(abs(q[1] - p["zg"]) for q in rings["outer"]["pts"]), max(abs(q[0] - p["yg"]) for q in rings["outer"]["pts"])
    wy, wz = p["iy"] / zm_, p["iz"] / ym_
    fo, fu, a = al["fo"], al["fu"], al["a"]
    lib = {}

    def put(cid, u):
        key = f"{cid}.{member['id']}"
        lib[key] = max(lib.get(key, -1e18), u)

    for name, eff in uls_combos(member):
        n, vy, vz, my, mz, tt, fl = eff
        c = -n / max(p["a"], 1e-18)
        s1, s2 = c + abs(my) / max(wy, 1e-18), c - abs(my) / max(wy, 1e-18)
        smax, smin = max(s1, s2), min(s1, s2)
        eta = eta_of(smin / smax) if smax > 0 else 1.0
        named = {name for r in rings.values() for name in r["els"]}
        hot = any(el["welded"] and el["id"] in named for el in s.get("elements", []))
        weld_f = min(al["rho_u"] * fu / GM2, fo / GM1) if member["transverseWeld"] else fo / GM1
        fe = free_effective(s, rings, p, fo, a, eta, al["rho_o"])
        nt_rd = min(p["a"] * fo / GM1, ndp("net-section.factor") * p["a"] * fu / GM2, p["a"] * weld_f)
        if hot:
            nt_rd = min(nt_rd, fe["a"] * fo / GM1, free_effective(s, rings, p, fo, a, eta, al["rho_u"])["a"] * fu / GM2)
        nc_rd = min(fe["a"] * fo / GM1, p["a"] * weld_f)
        nabs, nrd = (n, nt_rd) if n >= 0 else (-n, nc_rd)
        put("en1999.6.2.3.n", nabs / nrd if nrd else 0.0)
        w_y, w_z = (fe["wy"], fe["wz"]) if fe["klass"] == 4 or hot else (wy, wz)
        w_y, w_z = min(w_y, wy * weld_f * GM1 / fo), min(w_z, wz * weld_f * GM1 / fo)
        put("en1999.6.2.5.m", abs(my) / (w_y * fo / GM1) if w_y else 0.0)
        put("en1999.6.2.5.mz", abs(mz) / (w_z * fo / GM1) if w_z else 0.0)
        k = {"continuous": 0.7, "cantilever": 2.0}.get(member.get("support", "simplySupported"), 1.0)
        pick = lambda l: l if l > 0 else k * member["length"]
        alpha, l0 = buckling_curve(a)
        nc = max(-n, 0.0)

        def omega(kc, L):
            if not member["transverseWeld"]:
                return 1.0
            local = min(al["rho_o"] / max(kc, 1e-9), 1.0)
            return 1.0 - (1.0 - local) * abs(math.sin(math.pi * member["transverseWeldOffset"] / L)) if L > 0 else 1.0

        for cid, i, L in (("en1999.6.3.1.fb", fe["iy"], pick(member["bucklingLengthY"])), ("en1999.6.3.1.fb.z", fe["iz"], pick(member["bucklingLengthZ"]))):
            lam = lam_bar(L, i, fe["a"], fo)
            kc = chi_ap(lam, alpha, l0)
            put(cid, ratio(nc, omega(kc, L) * kc * fe["a"] * fo / GM1))
    for k_, v in lib.items():
        out.append({"id": k_, "utilization": v})


# ---------------------------------------------------------------- joints
FU = {grade: ndp(f"fastener.{grade.replace('.', '-')}.f-u") for grade in ("4.6", "5.6", "8.8", "10.9", "a2-70", "a4-70", "rivet-6082")}
AS = [(d, ndp(f"stress-area.m{d}")) for d in (8, 10, 12, 14, 16, 20, 24, 27, 30)]


def stress_area(d):
    mm = d * 1e3
    best = min(AS, key=lambda r: abs(r[0] - mm))
    return best[1] * 1e-6 if abs(best[0] - mm) < 0.5 else ndp("stress-area.shank-ratio") * math.pi / 4 * d * d


def d0_of(d):
    return d + ndp("hole-clearance.up-to-m24" if d <= 0.024 else "hole-clearance.above-m24")


def elastic_group(rows, per_row, p1, p2, V, e):
    """Stiffness method of a rigid plate on equal elastic fasteners (independent of the closed form): solve the 3x3 equilibrium of the plate displacement (ux, uy, theta) for the force (V, 0) acting at the lever arm e from the centroid, return the resultants of all fasteners."""
    pts = [((i - (rows - 1) / 2) * p1, (j - (per_row - 1) / 2) * p2) for i in range(rows) for j in range(per_row)]
    k = [[0.0] * 3 for _ in range(3)]
    for x, y in pts:
        t = (1.0, 0.0, -y), (0.0, 1.0, x)
        for r in range(3):
            for q in range(3):
                k[r][q] += t[0][r] * t[0][q] + t[1][r] * t[1][q]
    rhs = [V, 0.0, -V * e]
    for col in range(3):
        piv = max(range(col, 3), key=lambda r: abs(k[r][col]))
        if abs(k[piv][col]) < 1e-18:
            k[col][col] += 1.0
            continue
        k[col], k[piv] = k[piv], k[col]
        rhs[col], rhs[piv] = rhs[piv], rhs[col]
        for r in range(3):
            if r != col:
                f = k[r][col] / k[col][col]
                k[r] = [a - f * b for a, b in zip(k[r], k[col])]
                rhs[r] -= f * rhs[col]
    u = [rhs[i] / k[i][i] for i in range(3)]
    return [math.hypot(u[0] - u[2] * y, u[1] + u[2] * x) for x, y in pts]


def ic_group(rows, per_row, p1, p2, V, e, mu, exponent):
    """Instantaneous-centre method (Crawford and Kulak curve R/R_ult = (1 - exp(-mu r/r_max))^k) by scipy: the three unknowns (centre x, centre y, scale) of the plate equilibrium are solved without assuming the symmetry axis; returns the resultant of every fastener, rows outermost."""
    from scipy.optimize import least_squares

    pts = [((i - (rows - 1) / 2) * p1, (j - (per_row - 1) / 2) * p2) for i in range(rows) for j in range(per_row)]
    if len(pts) < 2 or e == 0.0:
        return elastic_group(rows, per_row, p1, p2, V, e)

    def units(xc, yc):
        radii = [math.hypot(x - xc, y - yc) for x, y in pts]
        r_max = max(radii)
        out = []
        for (x, y), r in zip(pts, radii):
            w = (1.0 - math.exp(-mu * r / r_max)) ** exponent if r > 1e-15 else 0.0
            out.append((0.0, 0.0) if r <= 1e-15 else (-(y - yc) / r * w, (x - xc) / r * w))
        return out

    def residual(v):
        xc, yc, lam = v
        f = units(xc, yc)
        return [lam * sum(a for a, _ in f) - V, lam * sum(b for _, b in f), lam * sum(x * b - y * a for (x, y), (a, b) in zip(pts, f)) + V * e]

    reach = max(math.hypot(x, y) for x, y in pts)
    for scale in (0.05, 0.3, 1.0, 3.0, 10.0, 30.0):
        sol = least_squares(residual, [0.0, -math.copysign(scale * reach, e), -V / len(pts)], xtol=1e-14, ftol=1e-14, gtol=1e-14)
        if sol.cost < 1e-18 * V * V:
            return [abs(sol.x[2]) * math.hypot(a, b) for a, b in units(sol.x[0], sol.x[1])]
    return elastic_group(rows, per_row, p1, p2, V, e)


def filler_fw(f, mat):
    """🔥️ Table 8.8 by filler and parent alloy; None for a pair the table leaves out, the lowest value of the parent for an unknown filler."""
    digits = alloy_key(mat)[2:6]
    parent = {"6063": "6060"}.get(digits, digits)
    column = {g: NDP.get(f"ndp.en1999.filler.{g}.{parent}.f-w", {}).get("recommended") for g in ("4043", "5356")}
    grade = {"4043": "4043", "alsi5": "4043", "5356": "5356", "almg5": "5356", "5183": "5356"}.get(f.lower())
    return column[grade] if grade else min(v for v in column.values() if v)


def net_width_paths(width, d0, lines, gauge, stagger):
    """🕳️ Net width by brute force: every subset of the hole lines is one path (holes of every second line offset by `stagger` along the load), Σ d0 is deducted and s²/(4p) added for each diagonal; the minimum over all paths."""
    import itertools
    best = width
    for k in range(1, lines + 1):
        for subset in itertools.combinations(range(lines), k):
            w = width - k * d0
            for j, m in zip(subset, subset[1:]):
                s = abs((stagger if m % 2 else 0.0) - (stagger if j % 2 else 0.0))
                w += s * s / (4 * (m - j) * gauge)
            best = min(best, w)
    return best


def connection_checks(c, mat, member, annex, out):
    if member is None:
        return
    al = default_alloy(mat)
    if al is None:
        out.append({"id": f"en1999.3.2.alloy.{c['id']}", "utilization": 1.0})
        return
    al = alloy(mat, c["bolts"]["plateThickness"]) or al
    kind = c["kind"].lower()
    if kind not in ("bolted", "welded", "combined", "pinned"):
        return
    src = member if not c["actions"] else proxy(c["id"], 1.0, c["actions"])
    lib = {}

    def put(cid, u):
        key = f"{cid}.{c['id']}"
        lib[key] = max(lib.get(key, -1e18), u)

    b, w = c["bolts"], c["welds"]
    for name, e in uls_combos(src):
        n, vy, vz, my, mz = e[:5]
        V, M, MY, MZ = math.hypot(vy, vz), math.hypot(my, mz), abs(my), abs(mz)
        if kind == "pinned" and FU.get(b["material"].lower(), 0) > 0:
            fup = FU[b["material"].lower()]
            d = b["diameter"]
            npin = max(b["rows"] * b["boltsPerRow"], 1)
            fed = math.hypot(V, abs(n)) / npin
            fvrd = ndp("pin.shear-factor") * fup * math.pi / 4 * d * d / GM2
            fbrd = ndp("pin.bearing-factor") * b["plateThickness"] * d * al["fo"] / GM1
            med = fed * b["plateThickness"] * (1 + 2 * ndp("pin.outer-plate-share")) / 8
            mrd = ndp("pin.bending-factor") * math.pi * d ** 3 / 32 * ndp("pin.yield-ratio") * fup / GM2
            uv, um = 0.5 * fed / max(fvrd, 1e-9), med / max(mrd, 1e-9)
            put("en1999.8.5.pin.shear", uv)
            put("en1999.8.5.pin.bearing", fed / max(fbrd, 1e-9))
            put("en1999.8.5.pin.bend", um)
            put("en1999.8.5.pin.int", um * um + uv * uv)
        if kind in ("bolted", "combined") and FU.get(b["material"].lower(), 0) > 0:
            grade = b["material"].lower()
            nb = max(b["rows"] * b["boltsPerRow"], 1)
            lj = max(b["rows"] - 1, 0) * b["pitch"]
            start = ndp("long-joint.start") * b["diameter"]
            blf = 1.0 if lj <= start else min(1.0, max(ndp("long-joint.minimum"), 1 - (lj - start) / (ndp("long-joint.divisor") * b["diameter"])))
            d = b["diameter"]
            d0 = d0_of(d)
            fub = FU[grade]
            fv = bolt_shear(grade, d, GM2) * blf
            fb = bolt_bearing(b["edgeDistance"], b["pitch"], min(b["edgeDistance"], max(b["gauge"], ndp("table-8-2.p2-over-d0") * d0) / 2) if b["boltsPerRow"] > 1 else b["edgeDistance"], d, b["plateThickness"], al["fu"], fub, GM2)
            ft = bolt_tension(grade, d, GM2)
            along, across = [(max(count, 1), step) for count, step in ((b["rows"], b["pitch"]), (b["boltsPerRow"], b["gauge"]))]
            fm = 0.0
            for moment, own, other in ((MY, along, across), (MZ, across, along)):
                cnt, arm = own if own[0] > 1 else other
                places = [(q - (cnt - 1) / 2) * arm for q in range(cnt)]
                z2 = sum(z * z for z in places) * nb / cnt
                fm += moment * max(places) / z2 if z2 > 0 else moment / max(arm, 1e-6)
            fved = max((ic_group(b["rows"], b["boltsPerRow"], b["pitch"], b["gauge"], V, c.get("loadEccentricity", 0.0), ndp("fastener-ic.curve-mu"), ndp("fastener-ic.curve-exponent")) if c.get("forceMethod", "elastic") == "instantaneousCentre" else elastic_group(b["rows"], b["boltsPerRow"], b["pitch"], b["gauge"], V, c.get("loadEccentricity", 0.0))))
            fted = max(n, 0.0) / nb + fm
            frd = min(fv, fb)
            put("en1999.8.5.bolt", fved / max(frd, 1e-9))
            if not grade.startswith("rivet-"):
                put("en1999.8.5.tension", fted / max(ft, 1e-9))
                put("en1999.8.5.vt", fved / max(frd, 1e-9) + fted / (ndp("bolt.shear-tension-factor") * max(ft, 1e-9)))
                bp = ndp("bolt.punching-factor") * math.pi * ndp("bolt.mean-diameter-ratio") * d * b["plateThickness"] * al["fu"] / GM2
                put("en1999.8.5.punch", fted / max(bp, 1e-9))
            put("en1999.8.5.pitch", ndp("table-8-2.p1-over-d0") * d0 / max(b["pitch"], 1e-9))
            put("en1999.8.5.edge", ndp("table-8-2.e-min-over-d0") * d0 / max(b["edgeDistance"], 1e-9))
            put("en1999.8.5.gauge", ndp("table-8-2.p2-over-d0") * d0 / max(b["gauge"], 1e-9) if b["boltsPerRow"] > 1 else 0.0)
            put("en1999.8.5.emax", b["edgeDistance"] / (ndp("table-8-2.e-max-per-t") * b["plateThickness"] + ndp("table-8-2.e-max-offset")))
            if b["rows"] > 1:
                put("en1999.8.5.pmax", b["pitch"] / max(min(ndp("table-8-2.p1-max-per-t") * b["plateThickness"], ndp("table-8-2.p1-max")), 1e-9))
            nrow = max(b["rows"], 1)
            ant = max((b["edgeDistance"] - 0.5 * d0) * b["plateThickness"], 0.0)
            anv = max((b["edgeDistance"] + (nrow - 1) * b["pitch"] - (nrow - 0.5) * d0) * b["plateThickness"], 0.0)
            blk = al["fu"] * ant / GM2 + al["fo"] * anv / (math.sqrt(3) * GM1)
            put("en1999.8.5.block", V / max(blk, 1e-9))
            lines = b["boltsPerRow"]
            plate_w = max(lines - 1, 0) * b["gauge"] + 2 * b["edgeDistance"]
            net_w = net_width_paths(plate_w, d0, lines, b["gauge"], c.get("holeStagger", 0.0))
            n_rd = min(plate_w * b["plateThickness"] * al["fo"] / GM1, ndp("net-section.factor") * net_w * b["plateThickness"] * al["fu"] / GM2)
            put("en1999.8.5.net", V / max(n_rd, 1e-9))
        if kind in ("welded", "combined"):
            pt = max(b["plateThickness"], w["throat"] / 0.7)
            band = alloy(mat, pt) or al
            fw = filler_fw(w["fillerAlloy"], mat)
            if fw is None:
                put("en1999.8.6.filler", 1.0)
            metal = (fw or 0.0) / math.sqrt(3) * w["throat"] / GMW / max(w["betaW"], 1.0)
            haz = band["rho_u"] * band["fu"] * (w["throat"] / 0.7) / (math.sqrt(3) * GM2)
            L = max(w["length"], 1e-9)
            fed = math.hypot(abs(n) / L + 6 * M / (L * L), V / L)
            if fw:
                put("en1999.8.6.weld", fed / max(min(metal, haz), 1e-9))
            put("en1999.8.6.length", max(ndp("weld.min-length-per-throat") * w["throat"], ndp("weld.min-length")) / L)
            ag = b["plateThickness"] * L
            strips = 2 * max(haz_width(pt), w["hazExtent"]) * b["plateThickness"]
            ahaz = {"longitudinal": min(strips, ag), "transverse": ag}[w["direction"]]
            nhaz = min((ag - ahaz * (1 - band["rho_o"])) * band["fo"] / GM1, (ag - ahaz * (1 - band["rho_u"])) * band["fu"] / GM2)
            put("en1999.8.6.haz", math.sqrt((abs(n) + 6 * M / L) ** 2 + 3 * V * V) / max(nhaz, 1e-9))
    for k_, v in lib.items():
        out.append({"id": k_, "utilization": v})


# ---------------------------------------------------------------- fire
FIRE = [(th, NDP[f"ndp.en1999.fire.k-0.2proof.{th}"]["recommended"], NDP[f"ndp.en1999.fire.k-e.{th}"]["recommended"]) for th in (20, 50, 100, 150, 200, 250, 300, 350, 400, 550)]


def fire_k(theta, col):
    if theta <= FIRE[0][0]:
        return FIRE[0][col]
    for a_, b_ in zip(FIRE, FIRE[1:]):
        if theta <= b_[0]:
            t = (theta - a_[0]) / (b_[0] - a_[0])
            return a_[col] + t * (b_[col] - a_[col])
    return FIRE[-1][col]


def gas(t):
    return 20 + 345 * math.log10(8 * t / 60 + 1)


def member_temperature(amv, duration, th0):
    th, t = th0, 0.0
    while t < duration - 1e-9:
        step = min(5.0, duration - t)
        tn = t + step
        g_ = gas(tn)
        hnet = 25 * (g_ - th) + 0.3 * SB * ((g_ + 273) ** 4 - (th + 273) ** 4)
        th += amv / ((0.41 * th + 903) * 2700) * hnet * step
        t = tn
    return th


def protected_temperature(amv, duration, th0, ins):
    """🧱 Protected member by explicit stepping (5 s) of the insulation formula with the registry divisors k1, k2; no thickness is the bare member."""
    if ins["thickness"] <= 0:
        return member_temperature(amv, duration, th0)
    k1, k2 = ndp("fire-protected-denominator"), ndp("fire-protected-exponent")
    th, t = max(th0, 20.0), 0.0
    while t < duration - 1e-9:
        step = min(5.0, duration - t)
        g0, g1 = gas(t), gas(t + step)
        ca = 0.41 * th + 903
        phi = ins["specificHeat"] * ins["density"] / (ca * 2700) * ins["thickness"] * amv
        rise = ins["conductivity"] / ins["thickness"] * amv / (ca * 2700) * (g1 - th) / (1 + phi / k1) * step - (math.exp(phi / k2) - 1) * (g1 - g0)
        th += max(rise, 0.0) if g1 > g0 else rise
        t += step
    return th


def perimeter(s):
    k, h, b, tw = s["kind"], s["height"], s["width"], s["webThickness"]
    if k in ("tube", "chs"):
        return math.pi * max(s["outerDiameter"], b)
    if k in ("box", "rhs", "angle"):
        return 2 * (h + b)
    return 2 * h + 4 * b - 2 * tw


def fire_field(s, fo, a, th0, duration, theta_uniform):
    """🧊️ Strength retained with the strip temperatures (section factor 2/t per strip) against the uniform member temperature: ratios for N, M_y and M_z."""
    if is_tube(s):
        return 1.0, 1.0, 1.0
    st = make_strips(s, ctx_gross(fo, a))
    if not st:
        return 1.0, 1.0, 1.0
    thetas = [member_temperature(2.0 / max(min(q["dy"], q["dz"]), 1e-6), duration, th0) for q in st]
    areas = [q["dy"] * q["dz"] for q in st]
    tot = sum(areas)
    yg = sum(w * q["y"] for w, q in zip(areas, st)) / tot
    zg = sum(w * q["z"] for w, q in zip(areas, st)) / tot
    ku = fire_k(theta_uniform, 1)

    def ratio_of(weight):
        den = sum(w * weight(q) for w, q in zip(areas, st))
        num = sum(fire_k(th, 1) * w * weight(q) for th, w, q in zip(thetas, areas, st))
        return 1.0 if ku < 1e-6 or den <= 0 else num / den / ku
    return ratio_of(lambda q: 1.0), ratio_of(lambda q: abs(q["z"] - zg)), ratio_of(lambda q: abs(q["y"] - yg))


def fire_checks(f, member, s, mat, out, ins=None):
    """🔥️ The worst result per check over the accidental combinations."""
    worst = {}
    for e in fire_combos(member):
        rows = []
        fire_combo_checks(f, member, s, mat, rows, ins, e)
        for row in rows:
            if row["id"] not in worst or row["utilization"] > worst[row["id"]]["utilization"]:
                worst[row["id"]] = row
    out.extend(worst.values())


def fire_combo_checks(f, member, s, mat, out, ins, e):
    al = alloy_for_section(mat, s)
    if al is None:
        out.append({"id": f"en1999.1-2.fire.{f['id']}", "utilization": 1.0})
        return
    fo, a = al["fo"], al["a"]
    geo = geometry(s)
    amv = perimeter(s) / geo["a"] if geo["a"] > 0 else 0.0
    protected = ins is not None and ins["thickness"] > 0
    theta_calc = protected_temperature(amv, max(f["durationS"], 0.0), max(f["thetaA"], 20.0), ins) if protected else member_temperature(amv, max(f["durationS"], 0.0), max(f["thetaA"], 20.0))
    theta = theta_calc
    r_n, r_my, r_mz = (1.0, 1.0, 1.0) if protected else fire_field(s, fo, a, max(f["thetaA"], 20.0), max(f["durationS"], 0.0), theta_calc)
    n, vy, vz, my, mz = e[:5]
    nc = max(-n, 0.0)
    base = dict(fo=fo, a=a, eta=1.0, local=True, haz=None)
    loc_p = props(s, base)
    eff = props(s, {**base, "haz": al["rho_o"]})
    klass = section_class(s, fo, a, 1.0)

    def res(th, rn=1.0, rmy=1.0, rmz=1.0):
        k, ke = fire_k(th, 1), max(fire_k(th, 2), 1e-6)
        sc = max(1.0, math.sqrt(k / ke))
        alpha, l0 = buckling_curve(a)
        flex_y, flex_z, ncrt = compression(s, member, geo["a"])
        twisted = math.sqrt(loc_p["a"] * fo / ncrt) * sc if math.isfinite(ncrt) else 0.0
        crossed = al["rho_o"] if member["transverseWeld"] else 1.0
        start = eff["a"] / loc_p["a"] if any(x["welded"] for x in s.get("elements", [])) else None
        slender = [(twisted, chi_twist(twisted, a))] + [(q, chi_ap(q, alpha, l0)) for q in (lam_bar(length, inertia, loc_p["a"], fo) * sc for inertia, length in (flex_y, flex_z))]
        chi = min(min(kappa(start, q, a) * x, crossed) for q, x in slender)
        my_r = min(eff["wy"], loc_p["wy"] * crossed) * k * fo / GMFI * rmy
        llt = member["ltbLength"] if member["ltbLength"] > 0 else member["length"]
        if member["restrainedLtb"] or llt <= 0 or geo["iz"] <= 0:
            lam = 0.0
        else:
            mcr = member["c1"] * math.pi ** 2 * E * geo["iz"] / llt ** 2 * math.sqrt(max(geo["iw"] / geo["iz"] + llt ** 2 * G * geo["it"] / (math.pi ** 2 * E * geo["iz"]), 0.0))
            lam = math.sqrt(eff["wy"] * fo / mcr) * sc
        a_lt, l0_lt = ltb_curve(klass)
        cut = props(s, {**base, "local": False, "haz": al["rho_o"]})
        tau = k * fo / math.sqrt(3) / GMFI * crossed * min(rn, 1.0)
        n_r = k * min(eff["a"], loc_p["a"] * crossed) * fo / GMFI * rn
        return dict(nt=n_r, nc=n_r, my=my_r, mz=min(eff["wz"], loc_p["wz"] * crossed) * k * fo / GMFI * rmz, vz=cut["av"] * tau, vy=cut["af"] * tau,
                    nb=chi * k * loc_p["a"] * fo / GMFI * rn / ndp("fire.creep-factor"), mb=chi_ap(lam, a_lt, l0_lt) * my_r)

    def usum(r):
        return min(max(ratio(max(n, 0.0), r["nt"]) + ratio(nc, r["nc"]) + ratio(my, r["my"]) + ratio(mz, r["mz"]), ratio(vz, r["vz"]), ratio(vy, r["vy"])), 1e6)

    r = res(theta, r_n, r_my, r_mz)
    mu0 = usum(res(20.0))
    lo, hi = 20.0, 550.0
    if mu0 >= 1:
        th_cr = 20.0
    elif mu0 <= 0:
        th_cr = 550.0
    else:
        for _ in range(80):
            mid = (lo + hi) / 2
            if fire_k(mid, 1) > mu0:
                lo = mid
            else:
                hi = mid
        th_cr = (lo + hi) / 2
    out.append({"id": f"en1999.1-2.fire.{f['id']}", "utilization": usum(r)})
    out.append({"id": f"en1999.1-2.fire.buckling.{f['id']}", "utilization": min(ratio(nc, r["nb"]) + ratio(my, r["mb"]) + ratio(mz, r["mz"]), 1e6) if nc > 0 else 0.0})
    out.append({"id": f"en1999.1-2.fire.ltb.{f['id']}", "utilization": ratio(my, r["mb"])})
    out.append({"id": f"en1999.1-2.fire.theta-cr.{f['id']}", "utilization": theta / max(th_cr, 1.0)})
    start, duration = max(f["thetaA"], 20.0), max(f["durationS"], 0.0)
    at = (lambda sec: protected_temperature(amv, sec, start, ins)) if protected else (lambda sec: member_temperature(amv, sec, start))
    if not protected and not is_tube(s) and make_strips(s, ctx_gross(fo, a)):
        out.append({"id": f"en1999.1-2.fire.field.{f['id']}", "utilization": 0.0, "status": "info"})
    heavy = protected and ins["specificHeat"] * ins["density"] * ins["thickness"] * amv / ((0.41 * 20 + 903) * 2700) > 4.0
    out.append({"id": f"en1999.1-2.fire.thermal-elongation.{f['id']}", "utilization": 0.0, "status": "info" if 0.0 < theta < 500.0 and not heavy else "notApplicable"})
    out.append({"id": f"en1999.1-2.fire.transient-creep.{f['id']}", "utilization": 0.0, "status": "notApplicable" if heavy or duration > 1800.0 and at(duration - 1800.0) > 170.0 else "info"})


# ---------------------------------------------------------------- fatigue
NC, ND, NL = (ndp(f"fatigue.{key}") for key in ("n-c", "n-d", "n-l"))


def detail_dc(cat):
    tok = cat.strip()
    if tok.endswith("-weld"):
        tok = tok[:-5]
    try:
        v = float(tok)
    except ValueError:
        return None
    return ndp(f"fatigue.category.{v:g}") if f"ndp.en1999.fatigue.category.{v:g}" in NDP else None


def endurance(ds, dc, m1, m2):
    """📈️ N(delta-sigma) of the S-N curve found by segment search."""
    if ds <= 0:
        return math.inf
    dd = dc * (NC / ND) ** (1 / m1)
    dl = dd * (ND / NL) ** (1 / m2)
    if ds >= dd:
        return NC * (dc / ds) ** m1
    if ds < dl:
        return math.inf
    return ND * (dd / ds) ** m2


def strength_at(dc, m1, m2, n):
    dd = dc * (NC / ND) ** (1 / m1)
    if n <= ND:
        return dc * (NC / n) ** (1 / m1)
    if n >= NL:
        return dd * (ND / NL) ** (1 / m2)
    return dd * (ND / n) ** (1 / m2)


def open_slope(blocks, dc, m1, entered, gmf):
    """🕳️ The status of a damage sum whose second slope is not entered: open as soon as a design range lies below the knee, a fail when the blocks above the knee alone exceed 1, and nothing special otherwise."""
    if entered > 0:
        return {}
    knee = dc * (NC / ND) ** (1 / m1)
    ranges = [(abs(ds) * GFF * gmf, n) for ds, n in blocks]
    if not any(0 < ds < knee for ds, _ in ranges):
        return {}
    proven = sum(n / (NC * (dc / ds) ** m1) for ds, n in ranges if ds >= knee)
    return {"status": "fail" if proven > 1 else "unverifiedBasis"}


def fatigue_checks(fd, member, annex, out):
    dc = detail_dc(fd["detailCategory"])
    if dc is None or fd["m1"] <= 0 or (member is None and fd["memberId"]):
        return
    m1 = fd["m1"]
    m2 = fd["m2"] if fd["m2"] > 0 else m1 + 2
    gmf = gamma_mf(annex)
    n_allow = endurance(abs(fd["deltaSigmaEd"]) * GFF * gmf, dc, m1, m2)
    d = 0.0 if math.isinf(n_allow) else fd["nCycles"] / n_allow
    rd = strength_at(dc, m1, m2, fd["nCycles"]) / gmf
    out.append({"id": f"en1999.1-3.fat.{fd['id']}", "utilization": d, **open_slope([(fd["deltaSigmaEd"], fd["nCycles"])], dc, m1, fd["m2"], gmf)})
    beyond = {} if fd["m2"] > 0 or fd["nCycles"] <= ND else {"status": "fail" if abs(fd["deltaSigmaEd"]) * GFF * gmf > sn_corner_d(dc, m1) else "unverifiedBasis"}
    out.append({"id": f"en1999.1-3.fat.range.{fd['id']}", "utilization": abs(fd["deltaSigmaEd"]) * GFF / max(rd, 1e-9), **beyond})


def fatigue_spectra(details, members, annex, out):
    """📊️ Palmgren-Miner sum of the rows of one member and one detail category (the first row names the spectrum and gives the S-N curve)."""
    groups = {}
    for i, fd in enumerate(details):
        if fd["memberId"]:
            groups.setdefault((fd["memberId"], fd["detailCategory"]), []).append(fd)
    gmf = gamma_mf(annex)
    for rows in groups.values():
        first = rows[0]
        dc = detail_dc(first["detailCategory"])
        if len(rows) < 2 or dc is None or first["m1"] <= 0 or first["memberId"] not in members:
            continue
        m1 = first["m1"]
        m2 = first["m2"] if first["m2"] > 0 else m1 + 2
        total = 0.0
        for fd in rows:
            n_allow = endurance(abs(fd["deltaSigmaEd"]) * GFF * gmf, dc, m1, m2)
            total += 0.0 if math.isinf(n_allow) else fd["nCycles"] / n_allow
        out.append({"id": f"en1999.1-3.fat.miner.{first['id']}", "utilization": total, **open_slope([(fd["deltaSigmaEd"], fd["nCycles"]) for fd in rows], dc, m1, first["m2"], gmf)})


def category_checks(categories, details, members, annex, out):
    """🎯️ Palmgren-Miner sum of one fatigue category: the rows of its member and detail category are its blocks, the slopes of the site override the block slopes."""
    gmf = gamma_mf(annex)
    for c in categories:
        rows = [d for d in details if d["memberId"] == c["memberId"] and d["detailCategory"] == c["detailCategory"]]
        dc = detail_dc(c["detailCategory"])
        if c["memberId"] not in members or dc is None or not rows:
            continue
        m1 = c["m1"] if c["m1"] > 0 else rows[0]["m1"]
        if m1 <= 0:
            continue
        entered = c["m2"] if c["m2"] > 0 else rows[0]["m2"] if c["m1"] <= 0 else 0.0
        m2 = entered if entered > 0 else m1 + 2
        total = 0.0
        for fd in rows:
            n_allow = endurance(abs(fd["deltaSigmaEd"]) * GFF * gmf, dc, m1, m2)
            total += 0.0 if math.isinf(n_allow) else fd["nCycles"] / n_allow
        out.append({"id": f"en1999.1-3.fat.category.{c['id']}", "utilization": total, **open_slope([(fd["deltaSigmaEd"], fd["nCycles"]) for fd in rows], dc, m1, entered, gmf)})


TRANSVERSE = tuple(ndp(f"transverse-load.{key}") for key in ("kf-base", "kf-slope", "fcr-factor", "chi-const", "m2-factor", "m2-slenderness"))


def patch_checks(loads, members, sections, materials, out, stiffeners=()):
    """⬇️ Transverse web load of §6.7.5 with the recalled structure constants (unverified); end loads and sheets stay unevaluated."""
    k0, k1, c_cr, chi0, m2f, m2_from = TRANSVERSE
    for ld in loads:
        m = members.get(ld["subjectId"])
        s = sections.get(m["sectionId"]) if m else None
        mat = materials.get(m["materialId"]) if m else None
        if not (m and s and mat):
            continue
        if s["kind"] in ("chs", "free"):
            out.append({"id": f"en1999.6.7.5.web.{ld['id']}", "utilization": 0.0, "status": "unverifiedBasis"})
            continue
        if ld["position"] == "end":
            continue
        tw, tf, bf = s["webThickness"], s["flangeThickness"], s["width"]
        heights = [s["height"] - 2 * tf] + [ld["webHeight"]] * (ld["webHeight"] > 0)
        al = alloy_for_section(mat, s)
        if al is None or min(tw, tf, heights[0]) <= 0:
            continue
        fo = al["fo"]
        ss = ld["bearingLength"] if ld["bearingLength"] > 0 else m["bearingLength"]
        m1 = fo * bf / (fo * tw)
        frd = math.inf
        for a, hw in ((a, h) for a in web_spacings(m["length"], [v["position"] for v in stiffeners if v["girderId"] == m["id"]]) for h in heights):
            kf = k0 + k1 * (hw / a) ** 2 if a > 0 else k0
            fcr = c_cr * kf * E * tw ** 3 / hw

            def reach(m2):
                l = ss + 2 * tf * (1 + math.sqrt(m1 + m2))
                return min(l, a) if a > 0 else l

            lam = lambda l: math.sqrt(l * tw * fo / fcr)
            ly = reach(0.0)
            if lam(ly) > m2_from:
                ly = reach(m2f * (hw / tf) ** 2)
            chi = min(chi0 / lam(ly), 1.0)
            frd = min(frd, fo * chi * ly * tw / GM1)
        out.append({"id": f"en1999.6.7.5.web.{ld['id']}", "utilization": abs(ld["load"]) / frd})


WEB_STIFFENER = {"strip": 15.0, "short": 1.5, "long": 0.75, "aspect": math.sqrt(2.0), "length": 0.75}


def stiffener_section(tw, width, thickness, two, strip, n=4000):
    """🦴️ Area, centroid offset and second moment about the centroidal axis along the web of the web strip plus the flat bar(s), integrated over thin slices across the thickness direction (not the closed form of the Rust)."""
    pieces = [(-tw / 2, tw / 2, strip), (tw / 2, tw / 2 + width, thickness)] + ([(-tw / 2 - width, -tw / 2, thickness)] if two else [])
    slices = []
    for lo, hi, breadth in pieces:
        dy = (hi - lo) / n
        slices += [(lo + (k + 0.5) * dy, breadth * dy) for k in range(n)]
    area = sum(a for _, a in slices)
    yc = sum(y * a for y, a in slices) / area
    return area, yc, sum(a * (y - yc) ** 2 for y, a in slices) + sum(breadth * (hi - lo) ** 3 / 12 / n ** 2 for lo, hi, breadth in pieces)


def stiffener_checks(stiffeners, members, sections, materials, out):
    """🦴️ Transverse web stiffeners (EN 1999-1-1 6.7.6 structure with the recalled EN 1993-1-5 9.1 and 9.3.3 constants, unverified): stiffness I_st,min / I_st and strength N_Ed / N_b,Rd of the stiffener with its web strip as a strut."""
    k = WEB_STIFFENER
    for st in stiffeners:
        m = members.get(st["girderId"])
        s = sections.get(m["sectionId"]) if m else None
        mat = materials.get(m["materialId"]) if m else None
        if not (m and s and mat) or s["kind"] in ("chs", "tube", "free") or st["sides"] not in ("one", "two"):
            continue
        tw, tf = s["webThickness"], s["flangeThickness"]
        hw = s["height"] - 2 * tf
        al = alloy_for_section(mat, s)
        x = st["position"]
        if al is None or min(tw, tf, hw) <= 0 or not 0 < x < m["length"]:
            continue
        fo = al["fo"]
        eps = epsilon(fo)
        others = [o["position"] for o in stiffeners if o["girderId"] == st["girderId"]]
        before = max([v for v in others if v < x] + [0.0])
        after = min([v for v in others if v > x] + [m["length"]])
        a_min, a_max = min(x - before, after - x), max(x - before, after - x)
        area, yc, inertia = stiffener_section(tw, st["width"], st["thickness"], st["sides"] == "two", 2 * k["strip"] * eps * tw + st["thickness"])
        i_min = k["short"] * hw ** 3 * tw ** 3 / a_min ** 2 if a_min / hw < k["aspect"] else k["long"] * hw * tw ** 3
        out.append({"id": f"en1999.6.7.6.web-stiffness.{st['id']}", "utilization": i_min / inertia})
        combos = uls_combos(m)
        rho_v = web_rho_v(hw / tw, fo, hw, a_max)
        n_ed = max(max(0.0, abs(e[2]) - rho_v * hw * tw * fo / (math.sqrt(3.0) * GM1)) + abs(e[6]) for _, e in combos)
        alpha, lam0 = buckling_curve(al["a"])
        chi = chi_ap(lam_bar(k["length"] * hw, inertia, area, fo), alpha, lam0)
        out.append({"id": f"en1999.6.7.6.web-strength.{st['id']}", "utilization": n_ed / (chi * area * fo / GM1)})


# ---------------------------------------------------------------- 1-4, 1-5
def rib_sections(rib, t, k, n=2000):
    """🪗 Rib per pitch by slicing the mid-lines of the plates into n strips each: area, centroid above the bottom mid-line, second moment with the exact own inertia of every strip and the outer-fibre moduli."""
    p, top, bot, h = rib
    proj = (p - top - bot) / 2
    s_w = math.hypot(h, proj)
    cos_w, sin_w = proj / s_w, h / s_w
    strips = []
    for length, ti, cos_a, sin_a, z0, z1 in ((top, k[0] * t, 1.0, 0.0, h, h), (bot, k[2] * t, 1.0, 0.0, 0.0, 0.0), (s_w, k[1] * t, cos_w, sin_w, 0.0, h), (s_w, k[1] * t, cos_w, sin_w, 0.0, h)):
        ds = length / n
        for i in range(n):
            z = z0 + (z1 - z0) * (i + 0.5) / n
            strips.append((ti * ds, z, (ds * ti ** 3 * cos_a ** 2 + ti * ds ** 3 * sin_a ** 2) / 12))
    area = sum(a for a, _, _ in strips)
    zc = sum(a * z for a, z, _ in strips) / area
    inertia = sum(a * (z - zc) ** 2 + own for a, z, own in strips)
    return area, zc, inertia, inertia / (h - zc + t / 2), inertia / (zc + t / 2)


def rib_effective(rib, t, fo, a, welded):
    """🪗 Effective rib under a sagging moment: fixed point of the thickness factors of the compressed flange (b/t) and the web (η·s_w/t, η from the stress ratio of its mid-line ends)."""
    p, top, bot, h = rib
    s_w = math.hypot(h, (p - top - bot) / 2)
    eps = epsilon(fo)
    k = [1.0, 1.0, 1.0]
    for _ in range(60):
        _, zc, _, _, _ = rib_sections(rib, t, k, 400)
        psi_ = -zc / (h - zc) if h - zc > 1e-12 else -1.0
        nk = [rho_c(top / t / eps, a, False, welded), rho_c(eta_of(psi_) * s_w / t / eps, a, False, welded), 1.0]
        done = max(abs(x - y) for x, y in zip(nk, k)) < 1e-12
        k = nk
        if done:
            break
    return k, rib_sections(rib, t, k)


def rib_resistances(rib, t, fo, a, welded):
    """🪗 Per pitch: M_Rd sagging and hogging, effective inertia, N_Rd and V_Rd of the rib (unverified web shear rule of the registry rows)."""
    p, top, bot, h = rib
    s_w = math.hypot(h, (p - top - bot) / 2)
    eps = epsilon(fo)
    out = {}
    for sense, r in ("sag", rib), ("hog", (p, bot, top, h)):
        _, (area, zc, inertia, wt, wb) = rib_effective(r, t, fo, a, welded)
        out[sense] = (min(wt, wb) * fo / GM1, inertia)
    rho = lambda b_: rho_c(b_ / t / eps, a, False, welded)
    out["n"] = t * (rho(top) * top + rho(bot) * bot + 2 * rho(s_w) * s_w) * fo / GM1
    lam = ndp("sheet-web-shear-factor") * s_w / t * math.sqrt(fo / E)
    rho_v = 1.0 if lam <= ndp("sheet-web-shear-limit") else ndp("sheet-web-shear-limit") / lam
    out["v"] = 2 * h * t * rho_v * fo / (math.sqrt(3) * GM1)
    return out


def sheet_checks(sh, mat, out, profile=None):
    al = alloy(mat, sh["thickness"])
    if al is None:
        out.append({"id": f"en1999.3.2.alloy.{sh['id']}", "utilization": 1.0})
        return
    fo, a = al["fo"], al["a"]
    b, t = sh["width"], sh["thickness"]
    p = proxy(sh["id"], sh["span"], sh["actions"])
    lib = {}
    rib = None
    if profile and profile["top"] > 0 and profile["bottom"] > 0 and profile["height"] > 0 and profile["pitch"] >= profile["top"] + profile["bottom"]:
        rib = (profile["pitch"], profile["top"], profile["bottom"], profile["height"])
        rr = rib_resistances(rib, t, fo, a, sh["welded"])
        scale = b / rib[0]

    def put(cid, u):
        key = f"en1999.1-4.{cid}.{sh['id']}"
        lib[key] = max(lib.get(key, -1e18), u)

    for name, e in uls_combos(p):
        n, m, v = abs(e[0]), math.hypot(e[3], e[4]), math.hypot(e[1], e[2])
        rh = al["rho_o"] if sh["welded"] else 1.0
        if rib is None:
            be = b / t / epsilon(fo)
            lim = limits(a, False, sh["welded"])
            rho = rho_c(be, a, False, sh["welded"])
            nrd = rho * b * t * rh * fo / GM1
            mrd = rh * b * t * t / 6 * fo / GM1
            vrd = b * t * fo / (math.sqrt(3) * GM1)
        else:
            widest = max(rib[1], rib[2], math.hypot(rib[3], (rib[0] - rib[1] - rib[2]) / 2))
            be = widest / t / epsilon(fo)
            lim = limits(a, False, sh["welded"])
            nrd = rr["n"] * scale * rh
            mrd = min(rr["sag"][0], rr["hog"][0]) * scale * rh
            vrd = rr["v"] * scale
        put("axial", n / nrd)
        put("bend", m / mrd)
        put("shear", v / vrd)
        put("nm", n / nrd + m / mrd)
        put("local", be / lim[2])
    wk = characteristic_line_load(sh["actions"])
    inertia = b * t ** 3 / 12 if rib is None else min(rr["sag"][1], rr["hog"][1]) * scale
    put("defl", 5 * wk * sh["span"] ** 4 / (384 * E * inertia) / (sh["span"] / DEFL))
    uncovered = any(a["kind"] != "fire" and (a["mYK"] or a["mZK"]) for a in sh["actions"])
    for k_, v in lib.items():
        row = {"id": k_, "utilization": v}
        if uncovered and k_.startswith("en1999.1-4.defl."):
            row["partlyCovered"] = True
        out.append(row)


def shell_checks(sl, mat, out):
    al = alloy(mat, sl["thickness"])
    if al is None:
        out.append({"id": f"en1999.3.2.alloy.{sl['id']}", "utilization": 1.0})
        return
    fo = al["fo"] * (al["rho_o"] if sl["welded"] else 1.0)
    r, t, L = sl["radius"], sl["thickness"], sl["length"]
    p = stress_proxy(sl["id"], L, sl["actions"])
    lib = {}

    def put(cid, u):
        key = f"en1999.1-5.{cid}.{sl['id']}"
        lib[key] = max(lib.get(key, -1e18), u)

    w = L / math.sqrt(r * t)
    sx_cr = sigma_x_cr(r, t, L)
    st_cr = 0.92 * E * (t / r) / w
    tau_cr = 0.75 * E * (t / r) / math.sqrt(w)
    dw = math.sqrt(r / t) * t / {"A": 40.0, "C": 16.0}.get(sl["fabricationClass"], 25.0)
    ax = ndp("shell-alpha-x.numerator") / (1 + ndp("shell-alpha-x.factor") * (dw / t) ** ndp("shell-alpha-x.exponent"))

    def chi(lam, alpha, lam0, beta=0.6, eta=1.0):
        if lam <= lam0:
            return 1.0
        lp = math.sqrt(alpha / (1 - beta))
        if lam >= lp:
            return alpha / lam ** 2
        return 1 - beta * ((lam - lam0) / (lp - lam0)) ** eta

    cxv = chi(math.sqrt(fo / sx_cr), ax, 0.2)
    ctv = chi(math.sqrt(fo / st_cr), 0.65, 0.4)
    cuv = chi(math.sqrt(fo / (math.sqrt(3) * tau_cr)), 0.65, 0.4)
    rx, rt, ru = cxv * fo / GM1, ctv * fo / GM1, cuv * fo / (math.sqrt(3) * GM1)
    for name, e in uls_combos(p):
        sx, st, tau = abs(e[0]), math.hypot(e[3], e[4]), math.hypot(e[1], e[2])
        put("buckle", sx / rx)
        put("ring", st / rt)
        put("shear", tau / ru)
        kx, kt, ku = 1.25 + 0.75 * cxv, 1.25 + 0.75 * ctv, 1.75 + 0.25 * cuv
        ki = (cxv * ctv) ** 2
        ax_, at_ = sx / rx, st / rt
        put("int", max(ax_ ** kx - ki * ax_ * at_ + at_ ** kt + (tau / ru) ** ku, 0.0))
    put("regime", 0.0)
    uncovered = any(a["gKLine"] or a["qKLine"] for a in sl["actions"])
    for k_, v in lib.items():
        out.append({"id": k_, "utilization": v, **({"partlyCovered": True} if uncovered else {})})


def ring_checks(rings, shells, out):
    """⭕ Ring stiffeners (EN 1999-1-5 5, unverified width factor and margin): position inside the shell and flexural stability w_Ed against w_cr = 3·E·I/r³ of the ring with its effective shell strip b_e = factor·sqrt(r·t)."""
    factor = ndp("ring-stiffener.effective-width-factor")
    margin = ndp("ring-stiffener.required-inertia-factor")
    gamma_r = 1.0 if margin is None else margin
    for ring in rings:
        sl = shells.get(ring["shellId"])
        if sl is None:
            continue
        r, t, length = sl["radius"], sl["thickness"], sl["length"]
        x = ring["x"]
        inside = 0 < x < length
        out.append({"id": f"en1999.1-5.stiffener-position.{ring['id']}", "utilization": 0.0 if inside else abs(x) / max(length, 1e-9), "status": "info" if inside else "fail"})
        b_e = (0.0 if factor is None else factor) * math.sqrt(r * t)
        a_s, a_b = b_e * t, ring["depth"] * ring["thickness"]
        z_b = 0.5 * t + 0.5 * ring["depth"]
        z_c = a_b * z_b / max(a_s + a_b, 1e-30)
        inertia = b_e * t ** 3 / 12 + a_s * z_c ** 2 + ring["thickness"] * ring["depth"] ** 3 / 12 + a_b * (z_b - z_c) ** 2
        at = sorted({o["x"] for o in rings if o["shellId"] == sl["id"] and 0 < o["x"] < length})
        before = max([v for v in at if v < x] + [0.0])
        after = min([v for v in at if v > x] + [length])
        sigma = max(math.hypot(e[3], e[4]) for _, e in uls_combos(stress_proxy(sl["id"], length, sl["actions"])))
        w_ed = sigma * t / max(r, 1e-9) * 0.5 * (after - before)
        w_cr = 3 * E * inertia / max(r ** 3, 1e-18)
        u = gamma_r * w_ed / max(w_cr, 1e-9)
        out.append({"id": f"en1999.1-5.stiffener.{ring['id']}", "utilization": u, "status": "unverifiedBasis"})


def torsion_modulus(s):
    tf, tw = s["flangeThickness"], s["webThickness"]
    k = s["kind"]
    if k in ("tube", "chs"):
        d = max(s["outerDiameter"], s.get("width", 0.0))
        t = max(tw, tf)
        return 2 * math.pi * ((d - t) / 2) ** 2 * t
    if k in ("box", "rhs"):
        return 2 * max(s["width"] - tw, 0.0) * max(s["height"] - tf, 0.0) * min(tf, tw)
    return geometry(s)["it"] / max(tf, tw, 1e-12)


def patch_rd(hw, tw, bf, tf, ss, a_sp, fo):
    if hw <= 0 or tw <= 0:
        return 0.0
    k0, k1, c_cr, chi0, m2f, m2_from = TRANSVERSE
    kf = k0 + (k1 * (hw / a_sp) ** 2 if a_sp > 0 else 0.0)
    fcr = c_cr * kf * E * tw ** 3 / hw
    m1 = bf / tw
    cap = a_sp if a_sp > 0 else math.inf

    def ly(m2):
        return min(ss + 2 * tf * (1 + math.sqrt(m1 + m2)), cap)

    l = ly(0.0)
    lf = math.sqrt(l * tw * fo / fcr)
    if lf > m2_from:
        l = ly(m2f * (hw / max(tf, 1e-12)) ** 2)
        lf = math.sqrt(l * tw * fo / fcr)
    chi = min(chi0 / max(lf, 1e-9), 1.0)
    return fo * chi * l * tw / GM1


def bolt_shear(grade, d, gm2):
    f = FU[grade.lower()]
    if grade.lower().startswith("rivet-"):
        return ndp("bolt.alpha-v") * f * math.pi / 4 * d0_of(d) ** 2 / gm2
    return ndp("bolt.alpha-v-10-9" if grade == "10.9" else "bolt.alpha-v") * f * stress_area(d) / gm2


def bolt_bearing(e1, p1, e2, d, t, fu, fub, gm2):
    d0 = d0_of(d)
    divisor = ndp("bolt.alpha-b-divisor")
    ab = max(0.0, min(e1 / (divisor * d0), p1 / (divisor * d0) - ndp("bolt.alpha-b-offset"), fub / fu, 1.0))
    return max(0.0, min(ndp("bolt.k1-slope") * e2 / d0 - ndp("bolt.k1-offset"), ndp("bolt.k1-max"))) * ab * fu * d * t / gm2


def bolt_tension(grade, d, gm2):
    return ndp("bolt.k2") * FU[grade.lower()] * stress_area(d) / gm2


def sn_corner_d(dc, m1):
    return dc * (NC / ND) ** (1 / m1)


def sn_corner_l(dc, m1, m2):
    return sn_corner_d(dc, m1) * (ND / NL) ** (1 / m2)


def damage_block(ds, n, dc, m1, m2, gff, gmf):
    e = endurance(ds * gff * gmf, dc, m1, m2)
    return 0.0 if math.isinf(e) else n / e


def sigma_x_cr(r, t, L):
    w = L / math.sqrt(r * t)
    cx = max(ndp("shell-cx.constant") - ndp("shell-cx.linear") / w + ndp("shell-cx.square") / w ** 2, ndp("shell-cx.floor")) if w < ndp("shell-regime.short") else 1.0 if w <= ndp("shell-regime.long-per-r-over-t") * r / t else max(1 + ndp("shell-cx.long-factor") * (1 - 2 * w / (r / t)), ndp("shell-cx.long-floor"))
    return 0.605 * E * cx * t / r


VECTORS = {
    "rho_c": lambda b, a, o, w: rho_c(b, a, o, w),
    "n_cr": lambda i, L: math.pi ** 2 * E * i / L ** 2,
    "chi": chi_ap,
    "m_cr": lambda c1, iz, iw, it, L: c1 * math.pi ** 2 * E * iz / L ** 2 * math.sqrt(iw / iz + L ** 2 * G * it / (math.pi ** 2 * E * iz)),
    "bolt_shear": bolt_shear,
    "bolt_bearing": bolt_bearing,
    "bolt_tension": bolt_tension,
    "delta_sigma_d": sn_corner_d,
    "delta_sigma_l": sn_corner_l,
    "cycles": endurance,
    "damage": damage_block,
    "fire_step": lambda th0, amv, dur: member_temperature(amv, dur, th0) - th0,
    "sigma_x_rcr": sigma_x_cr,
    "haz_width": haz_width,
    "shear_rho": lambda r, fo, hw, a: web_rho_v(r, fo, hw, a),
    "haz_width_for": lambda t, process, tj: haz_width_for({"thickness": t, "weldProcess": process, "weldTJunction": tj}),
    "patch_rd": patch_rd,
    "stress_area": stress_area,
}


def run_vectors(path):
    """🧪️ Evaluates the language-agnostic worked examples with this implementation; returns the list of mismatches."""
    failures = []
    for v in json.load(open(path, encoding="utf-8"))["vectors"]:
        got = VECTORS[v["fn"]](*v["args"])
        if abs(got - v["expected"]) > v["relTol"] * max(abs(v["expected"]), 1e-12):
            failures.append(f"{v['id']}: expected {v['expected']} got {got}")
    return failures


def evaluate(doc):
    annex = doc.get("annex", "En").lower()
    RELIABILITY["k_fi"] = K_FI[doc["reliabilityClass"]]
    secs = {s["id"]: s for s in doc.get("sections", [])}
    mats = {m["id"]: m for m in doc.get("materials", [])}
    mems = {m["id"]: m for m in doc.get("members", [])}
    out = []
    runs = doc.get("weldRuns", [])
    vertices = doc.get("outlineVertices", [])
    for m in doc.get("members", []):
        s, mat = secs.get(m["sectionId"]), mats.get(m["materialId"])
        if s and mat and s["kind"] == "free":
            free_member_checks(m, s, mat, annex, vertices, out)
        elif s and mat:
            rm, rs = apply_runs(m, s, [r for r in runs if r["memberId"] == m["id"]])
            member_checks(rm, resisting(rs), mat, annex, out, [v["position"] for v in doc.get("transverseStiffeners", []) if v["girderId"] == m["id"]])
    for c in doc.get("connections", []):
        mat = mats.get(c["materialId"])
        if mat:
            connection_checks(c, mat, mems.get(c["memberId"]), annex, out)
    for f in doc.get("fireScenarios", []):
        m = mems.get(f["memberId"])
        s = secs.get(m["sectionId"]) if m else None
        mat = mats.get(m["materialId"]) if m else None
        if m and s and mat:
            fire_checks(f, m, resisting(s), mat, out, next((q for q in doc.get("fireInsulations", []) if q["fireId"] == f["id"]), None))
    for fd in doc.get("fatigueDetails", []):
        fatigue_checks(fd, mems.get(fd["memberId"]), annex, out)
    categories = doc.get("fatigueCategories", [])
    keyed = {(c["memberId"], c["detailCategory"]) for c in categories}
    fatigue_spectra([d for d in doc.get("fatigueDetails", []) if (d["memberId"], d["detailCategory"]) not in keyed], mems, annex, out)
    category_checks(categories, doc.get("fatigueDetails", []), mems, annex, out)
    patch_checks(doc.get("patchLoads", []), mems, secs, mats, out, doc.get("transverseStiffeners", []))
    stiffener_checks(doc.get("transverseStiffeners", []), mems, secs, mats, out)
    for sh in doc.get("coldFormed", []):
        mat = mats.get(sh["materialId"])
        if mat:
            profile = next(({"pitch": q["pitch"], "top": q["topFlange"], "bottom": q["bottomFlange"], "height": q["webHeight"]} for q in doc.get("sheetProfiles", []) if q["sheetId"] == sh["id"]), None)
            sheet_checks(sh, mat, out, profile)
    named = {c["memberId"] for c in doc.get("fireScenarios", [])}
    for kind in ("members", "connections", "coldFormed", "shells"):
        for owner in doc.get(kind, []):
            if kind != "members" or owner["id"] not in named:
                out.extend({"id": f"en1999.1-2.fire-action.{owner['id']}.{a['id']}", "utilization": 0.0, "status": "unverifiedBasis"} for a in owner["actions"] if a["kind"] == "fire")
    fire_ids = {c["id"] for c in doc.get("fireScenarios", [])}
    for q in doc.get("fireInsulations", []):
        if q["fireId"] not in fire_ids:
            out.append({"id": f"en1999.1-2.insulation-ref.{q['id']}", "utilization": 1.0, "status": "fail"})
        else:
            ok = all(0 < q[k] <= limit for k, limit in (("thickness", 1e4), ("conductivity", 1e3), ("specificHeat", 1e5), ("density", 23e3)))
            out.append({"id": f"en1999.1-2.insulation.{q['id']}", "utilization": 0.0 if ok else 2.0, "status": "info" if ok else "fail"})
    sheet_ids = {c["id"] for c in doc.get("coldFormed", [])}
    for q in doc.get("sheetProfiles", []):
        if q["sheetId"] not in sheet_ids:
            out.append({"id": f"en1999.1-4.profile-ref.{q['id']}", "utilization": 1.0, "status": "fail"})
        else:
            ok = all(0 < q[k] <= 1e4 for k in ("pitch", "topFlange", "bottomFlange", "webHeight")) and q["pitch"] >= q["topFlange"] + q["bottomFlange"]
            u = (q["topFlange"] + q["bottomFlange"]) / max(q["pitch"], 1e-9)
            out.append({"id": f"en1999.1-4.profile.{q['id']}", "utilization": 0.0 if ok else max(u, 1.0), "status": "info" if ok else "fail"})
    for sl in doc.get("shells", []):
        mat = mats.get(sl["materialId"])
        if mat:
            shell_checks(sl, mat, out)
    ring_checks(doc.get("ringStiffeners", []), {s_["id"]: s_ for s_ in doc.get("shells", [])}, out)
    return {"checks": out}


def web_edits(path):
    """🌍️ The edits a visitor of the web page makes in the example it opens: every named row of the fixture is recomputed after its edit; returns the list of mismatches."""
    global SOLID
    SOLID = True
    path = pathlib.Path(path)
    fixture = json.load(open(path, encoding="utf-8"))
    example = path.parent / fixture["document"]
    failures = []
    for edit in fixture["edits"]:
        doc = json.load(open(example, encoding="utf-8"))
        for change in edit["changes"]:
            row = next(row for row in doc[change["collection"]] if row["id"] == change["id"])
            assert change["field"] in row
            row[change["field"]] = change["value"]
        got = {c["id"]: c["utilization"] for c in evaluate(doc)["checks"]}
        for name, expected in edit["utilisation"].items():
            if abs(got[name] - expected) > 5e-4:
                failures.append(f"{edit['name']}: {name}: expected {expected} got {got[name]}")
    return failures


def combination_vectors(shared, own):
    """🧮️ The combinations of this norm against the shared vectors of the EN 1990 rule (Eq. 6.10: xi = 1) and against its own cases (6.10a/b, fire with psi2). Permanent loads of one source are one action; accidental loads act one at a time as an action of kind `fire`. Returns the differences and the situations without a counterpart in this norm."""
    global GG, GQ, XI
    names = ("nK", "vYK", "mYK")
    slots = (0, 1, 3)
    xi, off, skipped, compared = XI, [], [], 0
    GG, GQ = (shared["factors"]["fundamental"][k] for k in ("permanentSup", "variable"))
    assert GG_INF == shared["factors"]["fundamental"]["permanentInf"]
    RELIABILITY["k_fi"] = 1.0

    def members(case):
        rows = {}
        for load in case["loads"]:
            values = {n: e["characteristic"][load["id"]] for n, e in zip(names, case["effects"])}
            key = load["source"] if load["class"] == "permanent" else load["id"]
            kind = {"variable": "imposed", "accidental": "fire"}.get(load["class"], "permanent")
            row = rows.setdefault(key, {"id": key, "kind": kind, "category": "vector:" + load["id"], **dict.fromkeys(("gKLine", "qKLine", "nK", "vYK", "vZK", "mYK", "mZK", "torsionK", "localLoadK"), 0.0)})
            for n, v in values.items():
                row[n] += v
            if load.get("psi"):
                PSI["vector:" + load["id"]] = tuple(load["psi"])
        fires = [r for r in rows.values() if r["kind"] == "fire"]
        rest = [r for r in rows.values() if r["kind"] != "fire"]
        return [{"id": "vector", "length": 1.0, "support": "simplySupported", "actions": rest + event} for event in ([[f] for f in fires] or [[]])]

    def compare(name, case, expected, combos):
        nonlocal compared
        column = {e["id"]: slot for e, slot in zip(case["effects"], slots)}
        weights = {i["id"]: i["weights"] for i in case["interactions"]}
        peaks = {e: (max(c[column[e]] for c in combos), min(c[column[e]] for c in combos)) for e in expected["effects"]}
        pairs = [(f"{e}.{side}", got, expected["effects"][e][side]["value"]) for e in peaks for side, got in zip(("max", "min"), peaks[e])]
        pairs += [(i, max(sum(w * c[column[e]] for e, w in weights[i].items()) for c in combos), v["value"]) for i, v in expected.get("interactions", {}).items()]
        pairs += [(f"{e}.utilisation", max(peaks[e][0] / r["positive"], -peaks[e][1] / r["negative"]), expected["utilisations"][e]) for e, r in expected.get("resistances", {}).items()]
        compared += len(pairs)
        off.extend({"case": name, "target": t, "got": g, "expected": v} for t, g, v in pairs if abs(g - v) > 1e-8 * max(1.0, abs(v)))

    def combos_of(case, situation):
        found = []
        for member in members(case):
            found += {"fundamental": lambda: [e for _, e in uls_combos(member)], "accidental": lambda: fire_combos(member)}.get(situation, lambda: sls_combos(member, situation))()
        return found

    by_id = {case["id"]: case for case in shared["cases"]}
    XI = 1.0
    for case in shared["cases"]:
        for expected in case["situations"]:
            situation = expected["situation"]
            if situation in ("equilibrium", "seismic", "accidental"):
                skipped.append(f"{case['id']}/{situation}")
            else:
                compare(f"{case['id']}/{situation}", case, expected, combos_of(case, situation))
    XI = own["xi"]
    for expected in own["cases"]:
        case = by_id[expected["shared"]]
        compare(expected["id"], case, expected, combos_of(case, expected["situation"]))
    XI = xi
    return {"compared": compared, "skipped": skipped, "failures": off}


if __name__ == "__main__":
    if len(sys.argv) > 3 and sys.argv[1] == "--combination-vectors":
        print(json.dumps(combination_vectors(*(json.load(open(path, encoding="utf-8")) for path in sys.argv[2:4])), ensure_ascii=False))
        sys.exit(0)
    if len(sys.argv) > 2 and sys.argv[1] == "--vectors":
        bad = run_vectors(sys.argv[2])
        print(json.dumps({"failures": bad}))
        sys.exit(1 if bad else 0)
    if len(sys.argv) > 2 and sys.argv[1] == "--web-edits":
        bad = web_edits(sys.argv[2])
        print(json.dumps({"failures": bad}))
        sys.exit(1 if bad else 0)
    args = [a for a in sys.argv[1:] if a != "--json"]
    doc = json.load(open(args[0], encoding="utf-8") if args else sys.stdin)
    print(json.dumps(evaluate(doc)))
