"""🚦️ Independent EN 1992 document oracle: a committed snapshot (JSON on stdin or a path) to the utilisation of flexure, shear, crack width, elastic steel and concrete stresses (7.2), span-to-depth, deflection and the stress limits and the decompression (compression positive) of prestressed members (5.10.2, 7.3.1, tendon resolved from its control points) per member (`--json`, default: `{"checks":[{"id","utilization"}]}`; `--self-check`: the formulas against structuralcodes and concreteproperties). Written from EN 1990 6.10 to 6.16, EN 1992-1-1 2.4.2.4, 3.1, 5.8.8, 6.1, 6.2.2, 6.2.3, 7.3.4, 7.4.2, 7.4.3, Annex B and DIN EN 1992-1-1/NA by strain compatibility with horizontal strip integration (shapely, numpy), not from the Rust. Units inside: N, mm, MPa; the snapshot is SI and N is positive in tension. Section moments are about the gross centroid."""

import copy
import importlib.util
import itertools
import json
import math
import sys
from pathlib import Path
from typing import NamedTuple

import numpy as np
from shapely import affinity
from shapely.geometry import Polygon, box

_FACTORS_PATH = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py").is_file())
_SPEC = importlib.util.spec_from_file_location("action_factors", _FACTORS_PATH)
FACTORS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(FACTORS)


_FAMILIES_PATH = Path(__file__).resolve().parent / "🧭️families" / "🐍️.py"
_FAMILIES_SPEC = importlib.util.spec_from_file_location("en1992_families", _FAMILIES_PATH)
FAMILIES = importlib.util.module_from_spec(_FAMILIES_SPEC)
_FAMILIES_SPEC.loader.exec_module(FAMILIES)


_KERNEL_PATH = next(parent / "🧮️mechanics" / "🔮️oracles" / "🔩️fastening" / "🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧮️mechanics" / "🔮️oracles" / "🔩️fastening" / "🐍️.py").is_file())
_KERNEL_SPEC = importlib.util.spec_from_file_location("fastening_twin", _KERNEL_PATH)
KERNEL = importlib.util.module_from_spec(_KERNEL_SPEC)
_KERNEL_SPEC.loader.exec_module(KERNEL)


def material(annex):
    """🧱 α_cc, γ_c and γ_s (persistent and accidental) of the annex from the registry rows the Rust reads."""
    n = lambda row: FACTORS.ndp(row, annex)
    return dict(annex=annex, node_k1=n("ndp.en1992.node-k1"), node_k2=n("ndp.en1992.node-k2"), strut_cracked=n("ndp.en1992.strut-cracked"), alpha_cc=n("ndp.en1992.m-01.alpha-cc-persistent"), gamma_c=n("ndp.en1992.m-01.gamma-c-persistent"), gamma_s=n("ndp.en1992.gamma-s"), alpha_cc_acc=n("ndp.en1992.m-01.alpha-cc-accidental"), gamma_c_acc=n("ndp.en1992.m-01.gamma-c-accidental"), gamma_s_acc=n("ndp.en1992.gamma-s-acc"))


NDP = {
    "en": dict(material("en"), crd=0.18, k1=0.15, vmin=(0.035, 0.035), nu_de=None, alpha_cw=None, cot_max=2.5, wk=0.3, wk_xc1=0.4, ld_cap=None),
    "de": dict(material("de"), crd=0.15, k1=0.12, vmin=(0.0525, 0.0375), nu_de=0.75, alpha_cw=1.0, cot_max=3.0, wk=0.3, wk_xc1=0.4, ld_cap=35.0),
}
PSI_KEYS = {"office": "office", "residential": "residential", "congregation": "congregation", "shopping": "retail", "storage": "storage", "snow": "snow", "snowhigh": "snow_high", "wind": "wind", "temperature": "temperature", "accidental": ""}
K_SUPPORT = {"SimplySupported": 1.0, "Continuous": 1.3, "Fixed": 1.5, "Cantilever": 0.4}
TABLE_3_1 = {12: (27.0, 1.6), 16: (29.0, 1.9), 20: (30.0, 2.2), 25: (31.0, 2.6), 30: (33.0, 2.9), 35: (34.0, 3.2), 40: (35.0, 3.5), 45: (36.0, 3.8), 50: (37.0, 4.1), 55: (38.0, 4.2), 60: (39.0, 4.4), 70: (41.0, 4.6), 80: (42.0, 4.8), 90: (44.0, 5.0)}
FCTK_5_TABLE_3_1 = {12: 1.1, 16: 1.3, 20: 1.5, 25: 1.8, 30: 2.0, 35: 2.2, 40: 2.5, 45: 2.7, 50: 2.9, 55: 3.0, 60: 3.1}
STRIPS = 1500
E_P, EPS_UD_P = 195000.0, 0.02
AT_TOP = ("Top", "Compression")


def psi(category, factors):
    """🎚️ The (ψ0, ψ1, ψ2) of the registry rows `ndp.en1990.psi.*` for an action category; an unknown category follows offices."""
    return factors.psi(PSI_KEYS.get(str(category).lower().replace("_", ""), "office"))


def concrete(fck):
    """🧱 The Table 3.1 properties used by the oracle (MPa)."""
    fcm = fck + 8.0
    q = max((90.0 - fck) / 100.0, 0.0) ** 4
    hi = fck > 50.0
    ecm, fctm = TABLE_3_1.get(int(round(fck)), (22.0 * (fcm / 10.0) ** 0.3, 0.3 * fck ** (2 / 3) if not hi else 2.12 * math.log(1 + fcm / 10.0)))
    return dict(fck=fck, fcm=fcm, ecm=ecm * 1e3, fctm=fctm, eps_c2=2.0 + 0.085 * (fck - 50.0) ** 0.53 if hi else 2.0, eps_cu2=2.6 + 35.0 * q if hi else 3.5, n=1.4 + 23.4 * q if hi else 2.0)


def sigma_c(c, fcd, eps):
    """📈 Parabola-rectangle stress (Figure 3.3) for a strain in permille."""
    if eps <= 0.0 or eps > c["eps_cu2"] + 1e-12:
        return 0.0
    return fcd * (1.0 - (1.0 - eps / c["eps_c2"]) ** c["n"]) if eps < c["eps_c2"] else fcd


def sigma_s(fyd, es, k, eps_ud, eps):
    """🔩 Hardening reinforcement stress (Figure 3.8: k f_yd at eps_uk = eps_ud / 0.9) for a strain in permille."""
    ey = fyd / es
    a = abs(eps) / 1000.0
    s = es * a if a <= ey else fyd + (k - 1.0) * fyd * (min(a, eps_ud / 1000.0) - ey) / (eps_ud / 900.0 - ey)
    return math.copysign(s, eps)


class Tendon(NamedTuple):
    """🧵 A bonded tendon in mm, MPa and strain: level, area, pre-strain from the final force and the 0.1 % and tensile strengths of the prestressing steel (3.3.6, 5.10.9)."""

    z: float
    area: float
    pre: float
    fp01k: float
    fpk: float

    def stress(self, eps, gamma_s):
        """📈 Tension from the inclined bilinear law for the tension strain `eps` (up to eps_ud = 0.02)."""
        fpd, a = self.fp01k / gamma_s, abs(eps)
        ey = fpd / E_P
        return math.copysign(E_P * a if a <= ey else fpd + (self.fpk / gamma_s - fpd) * (min(a, EPS_UD_P) - ey) / (EPS_UD_P / 0.9 - ey), eps)


class Section:
    """🧮 A polygon section with bars: strip integration for M_Rd and the cracked elastic state."""

    def __init__(self, polygon, bars, conc, fcd, fyd, es, k, eps_ud):
        self.polygon, self.bars, self.c, self.fcd, self.fyd, self.es, self.k, self.eps_ud = polygon, bars, conc, fcd, fyd, es, k, eps_ud
        self.tendon, self.gamma_s = None, 1.0
        self.xmin, self.zmin, self.xmax, self.zmax = polygon.bounds
        self.zc = polygon.centroid.y
        edges = np.linspace(self.zmin, self.zmax, STRIPS + 1)
        self.area_strip = np.array([polygon.intersection(box(self.xmin - 1, a, self.xmax + 1, b)).area for a, b in zip(edges[:-1], edges[1:])])
        self.z_strip = 0.5 * (edges[:-1] + edges[1:])

    @property
    def depth(self):
        return self.zmax - self.zmin

    def tension_bars(self):
        return [b for b in self.bars if b[1] < self.zc]

    def tension_area(self):
        return sum(b[2] for b in self.tension_bars())

    def effective_depth(self, fallback):
        a = self.tension_area()
        return self.zmax - sum(b[1] * b[2] for b in self.tension_bars()) / a if a > 0 else fallback

    def width_at(self, z):
        """📏️ Mean width of a strip 0.2 µm high: a thinner one loses the width to cancellation in its area."""
        return self.polygon.intersection(box(self.xmin - 1, z - 1e-4, self.xmax + 1, z + 1e-4)).area / 2e-4

    def web_width(self):
        a = self.tension_area()
        zs = sum(b[1] * b[2] for b in self.tension_bars()) / a if a > 0 else self.zmin + 0.1 * self.depth
        lo, hi = min(zs, self.zc), max(zs, self.zc)
        eps = 1e-6 * self.depth
        cuts = sorted({p[1] for p in self.polygon.exterior.coords if lo < p[1] < hi} | {lo, hi})
        widths = [self.width_at(z) for u, v in zip(cuts[:-1], cuts[1:]) if v - u > 2 * eps for z in (u + eps, v - eps)]
        return min(widths) if widths else self.width_at(self.zc)

    def top_strain(self, x):
        if x <= self.depth:
            e = self.c["eps_cu2"]
            for _, z, _ in self.bars:
                u = self.zmax - z
                if u > x:
                    e = min(e, self.eps_ud * x / (u - x))
            if self.tendon and self.zmax - self.tendon.z > x:
                e = min(e, max(EPS_UD_P - self.tendon.pre, 0.0) * 1e3 * x / (self.zmax - self.tendon.z - x))
            return max(e, 1e-12)
        uc = self.depth * (1.0 - self.c["eps_c2"] / self.c["eps_cu2"])
        return self.c["eps_c2"] * x / (x - uc)

    def forces(self, x):
        etop = self.top_strain(x)
        strain = lambda u: etop * (x - u) / x
        u_mid = self.zmax - self.z_strip
        e = np.where(u_mid <= x, strain(u_mid), 0.0)
        sig = np.array([sigma_c(self.c, self.fcd, v) for v in e])
        n = float(np.sum(sig * self.area_strip))
        m = float(np.sum(sig * self.area_strip * self.z_strip))
        for _, z, a in self.bars:
            eb = strain(self.zmax - z)
            s = sigma_s(self.fyd, self.es, self.k, self.eps_ud, eb) - (sigma_c(self.c, self.fcd, eb) if eb > 0 else 0.0)
            n += s * a
            m += s * a * z
        if self.tendon:
            pull = self.tendon.stress(self.tendon.pre - strain(self.zmax - self.tendon.z) / 1e3, self.gamma_s) * self.tendon.area
            n -= pull
            m -= pull * self.tendon.z
        return n, m - n * self.zc

    def m_rd(self, n_comp):
        lo, hi = 1e-3 * self.depth, 1e4 * self.depth
        n_lo, n_hi = self.forces(lo)[0], self.forces(hi)[0]
        if n_comp < n_lo - 1e-9 * abs(n_lo) - 1.0 or n_comp > n_hi + 1e-9 * abs(n_hi) + 1.0:
            return 0.0
        for _ in range(70):
            mid = math.sqrt(lo * hi)
            lo, hi = (mid, hi) if self.forces(mid)[0] < n_comp else (lo, mid)
        return self.forces(math.sqrt(lo * hi))[1]

    def axial_excess(self, n_comp):
        """🧵 (|N|, the largest force of its sign the section carries) for a normal force beyond the resistance range, else None: the ends of the range of [`forces`]."""
        least, most = self.forces(1e-3 * self.depth)[0], self.forces(1e4 * self.depth)[0]
        carried = max(-least if n_comp < 0 else most, 0.0)
        return (abs(n_comp), carried) if abs(n_comp) > carried + 1.0 + 1e-9 * carried else None

    def mirrored(self):
        """🙃 The section upside down, so that a hogging moment compresses its top."""
        other = copy.copy(self)
        other.polygon = affinity.scale(self.polygon, yfact=-1.0, origin=(0.0, 0.0))
        other.bars = [(y, -z, a) for y, z, a in self.bars]
        other.tendon = self.tendon and self.tendon._replace(z=-self.tendon.z)
        other.zmin, other.zmax, other.zc = -self.zmax, -self.zmin, -self.zc
        other.area_strip, other.z_strip = self.area_strip[::-1], -self.z_strip[::-1]
        return other

    def across(self):
        """↪️ The section for bending about its other axis."""
        return Section(affinity.rotate(self.polygon, 90.0, origin=(0.0, 0.0)), [(-z, y, a) for y, z, a in self.bars], self.c, self.fcd, self.fyd, self.es, self.k, self.eps_ud)

    def second_moment(self):
        return float(np.sum(self.area_strip * (self.z_strip - self.zc) ** 2))

    def uncracked(self, m, n_comp, ec):
        """🧊 State I: the largest steel tension and the stress of the top fibre of the transformed section (bars with E_s / E_c, the tendon with E_p / E_c and its pre-strain)."""
        m, n_comp, stiff = self.prestressed(m, n_comp)
        areas = np.concatenate([self.area_strip, [ea / ec for _, ea in stiff]])
        levels = np.concatenate([self.z_strip - self.zc, [z for z, _ in stiff]])
        e0, kappa = np.linalg.solve(ec * np.array([[areas.sum(), areas @ levels], [areas @ levels, areas @ levels**2]]), [n_comp, m])
        return dict(sigma_s=max((-self.es * (e0 + kappa * (z - self.zc)) for _, z, _ in self.bars), default=0.0), sigma_c=ec * (e0 + kappa * (self.zmax - self.zc)))

    def prestressed(self, m, n_comp):
        """🧵 The loads and the elastic reinforcement (level about the centroid, E A) with the tendon: its pre-strain is an outer compression at its level, its own strain adds E_p A_p."""
        stiff = [(z - self.zc, self.es * a) for _, z, a in self.bars]
        if not self.tendon:
            return m, n_comp, stiff
        force, level = E_P * self.tendon.pre * self.tendon.area, self.tendon.z - self.zc
        return m + force * level, n_comp + force, stiff + [(level, E_P * self.tendon.area)]

    def cracked(self, m, n_comp, ec):
        z_rel, moment = self.z_strip - self.zc, m
        m, n_comp, stiff = self.prestressed(m, n_comp)

        def resultants(e0, kappa):
            comp = np.maximum(e0 + kappa * z_rel, 0.0)
            n = float(np.sum(ec * comp * self.area_strip))
            mm = float(np.sum(ec * comp * self.area_strip * z_rel))
            for z, ea in stiff:
                f = ea * (e0 + kappa * z)
                n += f
                mm += f * z
            return n, mm

        def balance(kappa):
            lo, hi = -0.5, 0.5
            if resultants(lo, kappa)[0] > n_comp or resultants(hi, kappa)[0] < n_comp:
                return None
            for _ in range(60):
                mid = 0.5 * (lo + hi)
                lo, hi = (mid, hi) if resultants(mid, kappa)[0] < n_comp else (lo, mid)
            return 0.5 * (lo + hi)

        lo, hi = -0.05 / self.depth, 0.05 / self.depth
        if balance(lo) is None or balance(hi) is None or not resultants(balance(lo), lo)[1] <= m <= resultants(balance(hi), hi)[1]:
            return None
        for _ in range(70):
            mid = 0.5 * (lo + hi)
            lo, hi = (mid, hi) if resultants(balance(mid), mid)[1] < m else (lo, mid)
        kappa = 0.5 * (lo + hi)
        e0 = balance(kappa)
        if abs(kappa) < 1e-15:
            x = 0.0 if e0 < 0.0 else self.depth
        else:
            x = min(max(self.zmax - self.zc + e0 / kappa if kappa > 0 else -e0 / kappa - (self.zmin - self.zc), 0.0), self.depth)
        fibres = [-(e0 + kappa * (z - self.zc)) for z in (self.zmin, self.zmax)]
        return dict(x=x, tension=(max(fibres), max(min(fibres), 0.0)), sigma_s=max((-self.es * (e0 + kappa * (z - self.zc)) for _, z, _ in self.bars), default=0.0), sigma_c=ec * (e0 + kappa * (self.zmax - self.zc)), i2=moment / (ec * kappa) if abs(kappa) > 1e-18 else 0.0)


def build_section(member, conc, reinf, fcd, fyd):
    """🏗️ The member section in mm: the outline or b x h about its centre and the bars of every layer, whose cover is that of the link plus the link."""
    b, h, d, cover = (member[k] * 1e3 for k in ("width", "height", "effectiveDepth", "cover"))
    points = member.get("sectionPoints") or []
    outline = Polygon([(p["y"] * 1e3, p["z"] * 1e3) for p in points]) if len(points) >= 3 else box(-b / 2, -h / 2, b / 2, h / 2)
    xmin, zmin, xmax, zmax = outline.bounds
    bars = []
    cover += member["stirrups"]["diameter"] * 1e3 if member.get("stirrups") else 0.0
    for layer in member["longitudinal"]:
        mine = [x for x in member.get("bars") or [] if x["layerId"] == layer["id"]]
        phi, n = layer["diameter"] * 1e3, max(layer["count"], 1)
        if mine:
            bars += [(x["y"] * 1e3, x["z"] * 1e3, math.pi * (x["diameter"] * 1e3) ** 2 / 4) for x in mine]
            continue
        z = zmax - (cover + phi / 2) if layer["position"] in AT_TOP else max(zmax - d, zmin + cover + phi / 2)
        inset = cover + phi / 2
        chord = outline.intersection(box(xmin - 1, z - 1e-9, xmax + 1, z + 1e-9)).bounds
        y0, y1 = (chord[0], chord[2]) if chord else (-b / 2, b / 2)
        lo, hi = (y0 + inset, y1 - inset) if y1 - y0 > 2 * inset else (0.5 * (y0 + y1),) * 2
        bars += [(0.5 * (lo + hi) if n == 1 else lo + (hi - lo) * i / (n - 1), z, math.pi * phi ** 2 / 4) for i in range(n)]
    return Section(outline, bars, conc, fcd, fyd, reinf["eS"] / 1e6, reinf["k"], 0.9 * reinf["epsUk"] * 1000.0)


def german_steel(k, eps_ud, fyd, es):
    """🇩🇪 k at eps_uk = eps_ud / 0.9 and eps_ud (permille) of the steel branch of the national annex to 3.2.7(2): no more than 1.05 f_yd, at most 25 permille."""
    ey, limited = fyd / es * 1e3, min(eps_ud, 25.0)
    gain = min((k - 1) * (limited - ey) / (eps_ud / 0.9 - ey), 0.05)
    return 1 + gain * (limited / 0.9 - ey) / (limited - ey), limited


def member_tendon(doc, member, sec):
    """🧵 The bonded tendon at mid-span with the strain of the force after all losses, None without a tendon area or a known prestressing steel."""
    ps, steel = member.get("prestress"), next((s for s in doc["prestressSteels"] if s["id"] == member["prestressSteelId"]), None)
    if not ps or steel is None or ps["area"] <= 0.0:
        return None
    area = ps["area"] * 1e6
    pre = ps["force"] * (1 - min(max(ps["lossRatio"], 0.0), 1.0)) / area / E_P
    return Tendon((0.0 if member.get("sectionPoints") else sec.zc) - tendon_eccentricity(member, ps) * 1e3, area, pre, steel["fP01k"] / 1e6, steel["fPk"] / 1e6)


def end_span_moment(span, q, p, s):
    """📐 Moment at x = s L of an end span by equilibrium: the simple beam under q and a mid-span p less the clamping moment of two equal fully loaded spans, q L²/8 + 3 p L/16, which grows linearly from the outer support."""
    simple = q * span ** 2 * s * (1 - s) / 2 + p * span * min(s, 1 - s) / 2
    return simple - s * (q * span ** 2 / 8 + 3 * p * span / 16)


def largest_span_moment(span, q, p):
    """🎯 The largest moment between the supports of an end span, by sampling 2000 sections."""
    return max((end_span_moment(span, q, p, i / 2000) for i in range(1600)), key=abs)


def line_effects(support, span, q, p, in_span):
    """📐 Moment (sagging positive) and shear of a line load q and a point load p at mid-span (the tip of a cantilever) in SI: mid-span of a simple beam, the clamped end of a cantilever, the end or the middle of a beam clamped at both ends."""
    l = max(span, 1e-6)
    if support == "SimplySupported":
        return q * l * l / 8 + p * l / 4, q * l / 2 + p / 2
    if support == "Cantilever":
        return -(q * l * l / 2 + p * l), q * l + p
    if support == "Continuous":
        return (end_span_moment(l, q, p, 0.375), 5 * p / 16) if in_span else (end_span_moment(l, q, p, 1.0), 5 * q * l / 8 + 11 * p / 16)
    return (q * l * l / 24 + p * l / 8, p / 2) if in_span else (-(q * l * l / 12 + p * l / 8), q * l / 2 + p / 2)


class Effect(NamedTuple):
    """📦 One combination in SI: moment (sagging positive), normal force (tension positive), shear, torsion, punching shear, the line and the point load that cause them, the checked section (mid-span or support) and whether the accidental resistance factors apply."""

    m: float
    n: float
    v: float
    t: float
    punch: float
    line: float
    point: float
    in_span: bool = True
    accidental: bool = False


def checked_sections(member):
    """📍 The support and the span of a member clamped at both ends whose moments are derived from loads, else one section; `True` is the span."""
    derived = not member["useFem"] and (member["udl"] != 0.0 or any(a["source"] != "External" for a in member["actions"]))
    if member["support"] in ("Continuous", "Fixed") and derived:
        return (True, False)
    return (member["support"] != "Cantilever",)


def characteristic(member, a, in_span):
    """🏋️ The characteristic (M, N, V, T, V_punch, line, point) of one action in SI at one section; a moment given for a member with a support and a span section belongs to the section of its sign."""
    if a["source"] == "External" or member["useFem"]:
        elsewhere = len(checked_sections(member)) > 1 and (a["mK"] < 0.0) == in_span
        return np.array([0.0 if elsewhere else a["mK"], a["nK"], a["vK"], a["tK"], a["vKPunch"], 0.0, 0.0])
    q = a["gKLine"] if a["kind"] in ("Permanent", "Prestress") else a["qKLine"]
    m, v = line_effects(member["support"], member["span"], q, a["pointForce"], in_span)
    return np.array([m, a["nK"], v, a["tK"], a["vKPunch"], q, a["pointForce"]])


def combined(permanents, pre, var, acc, fac, psi_of=None):
    """⚖️ The effects of the characteristic vectors `permanents`, `pre`, `var` (action, vector) and `acc` by situation; `psi_of` replaces the ψ of the registry. A variable action counts only where it is unfavourable (EN 1990 6.4.3.1(4), Table A1.2: 0 where favourable), in every situation: every subset of them acts, with each of its sources leading (imposed loads of one category, all snow, all wind). Ultimate 6.10 with gamma_G,sup or gamma_G,inf for each permanent action (Table A1.2(B), Note 3: one factor per source) and either gamma_P, accidental 6.11b, characteristic 6.14b, frequent 6.15b, quasi-permanent 6.16b."""
    gg, gi, gq, gp = fac.gamma_g_sup(), fac.gamma_g_inf(), fac.gamma_q(), (fac.gamma_p(False), fac.gamma_p(True))
    subsets = [s for n in range(len(var) + 1) for s in itertools.combinations(range(len(var)), n)]
    source = lambda j: (var[j][0]["kind"], var[j][0]["category"] if var[j][0]["kind"] == "Imposed" else "")
    led = [(s, lead) for s in subsets for lead in (sorted({source(j) for j in s}) or (None,))]
    g, zero = sum(permanents, np.zeros(7)), np.zeros(7)
    acting = lambda s, lead, first, rest: sum((var[j][1] * (first(var[j][0]) if source(j) == lead else rest(var[j][0])) for j in s), zero)
    ratio = lambda i: lambda a: (psi_of(a) if psi_of else psi(a["category"], fac))[i]
    one = lambda a: 1.0
    return dict(
        uls=[sum((f * e for f, e in zip(chosen, permanents)), zero) + q * pre + acting(s, lead, lambda a: gq, lambda a: gq * ratio(0)(a)) for chosen in itertools.product((gg, gi), repeat=len(permanents)) for q in gp for s, lead in led],
        accidental=[g + pre + e + acting(s, lead, ratio(1), ratio(2)) for e in acc for s, lead in led],
        char=[g + pre + acting(s, lead, one, ratio(0)) for s, lead in led],
        freq=[g + pre + acting(s, lead, ratio(1), ratio(2)) for s, lead in led],
        qp=[g + pre + acting(s, None, one, ratio(2)) for s in subsets],
    )


def sorted_actions(actions, effect):
    """🧺 Permanent vectors, prestress sum, variable (action, vector) and accidental vectors of `actions`."""
    vectors = [(a, effect(a)) for a in actions]
    total = lambda kind: sum((e for a, e in vectors if a["kind"] == kind), np.zeros(7))
    return [e for a, e in vectors if a["kind"] == "Permanent" and e.any()], total("Prestress"), [(a, e) for a, e in vectors if a["kind"] not in ("Permanent", "Prestress", "Accidental")], [e for a, e in vectors if a["kind"] == "Accidental"]


def combinations(member, annex, reliability_class):
    """⚖️ The distinct ultimate, accidental, characteristic, frequent and quasi-permanent effects of a member at its checked sections, `design` the first two together."""
    fac = FACTORS.ActionFactors(annex, reliability_class=int(str(reliability_class)[-1]))
    out = {}
    for in_span in checked_sections(member):
        g, pre, var, acc = sorted_actions(member["actions"], lambda a: characteristic(member, a, in_span))
        if member["udl"] != 0.0 and not member["useFem"]:
            m, v = line_effects(member["support"], member["span"], member["udl"], 0.0, in_span)
            g = g + [np.array([m, 0, v, 0, 0, member["udl"], 0])]
        for key, vectors in combined(g, pre, var, acc, fac).items():
            if in_span and member["support"] == "Continuous" and len(checked_sections(member)) > 1:
                vectors = [e + np.array([largest_span_moment(member["span"], e[5], e[6]) - end_span_moment(member["span"], e[5], e[6], 0.375), 0, 0, 0, 0, 0, 0]) for e in vectors]
            out.setdefault(key, []).extend(Effect(*map(float, e), in_span=in_span, accidental=key == "accidental") for e in vectors)
    out = {key: list(dict.fromkeys(effects)) for key, effects in out.items()}
    return dict(out, design=out["uls"] + out["accidental"])


class Held:
    """🧭 What a combination is held against: the strengths of its situation (EN 1992-1-1 2.4.2.4, Table 2.1N) and the section seen from its compressed face."""

    def __init__(self, section, p, fck, fyk):
        self.annex = "De" if p["nu_de"] else "En"
        self.section, self.fck, self.fyk, self.known, self.moments = section, fck, fyk, {}, {}
        self.strengths = {False: p, True: dict(p, alpha_cc=p["alpha_cc_acc"], gamma_c=p["gamma_c_acc"], gamma_s=p["gamma_s_acc"], concrete_rows=("ndp.en1992.m-01.alpha-cc-accidental", "ndp.en1992.m-01.gamma-c-accidental"))}

    def at(self, e):
        return self.face(e.accidental, hogs(e))

    def face(self, accidental, hogging):
        key = (accidental, hogging)
        if key not in self.known:
            p, s = self.strengths[accidental], copy.copy(self.section)
            s.fcd, s.fyd, s.gamma_s = p["alpha_cc"] * self.fck / p["gamma_c"], self.fyk / p["gamma_s"], p["gamma_s"]
            if self.annex == "De":
                s.k, s.eps_ud = german_steel(s.k, s.eps_ud, s.fyd, s.es)
            self.known[key] = (p, s.mirrored() if hogging else s)
        return self.known[key]

    def m_rd(self, e):
        """💪 M_Rd(N_Ed) in N m, at least 1."""
        key = (e.accidental, hogs(e), e.n)
        if key not in self.moments:
            self.moments[key] = max(self.at(e)[1].m_rd(-e.n) / 1e3, 1.0)
        return self.moments[key]


def hogs(e):
    """🙃 Whether the moment pulls the top fibre."""
    return e.m < -1e-3


def worst_rows(lists):
    """🥇 Per row id the row with the highest utilisation."""
    best = {}
    for row in (r for rows in lists for r in rows):
        if row[0] not in best or row[1] > best[row[0]][1]:
            best[row[0]] = row
    return list(best.values())


def governing(effects, key):
    """🎯 The effect with the largest key, ties to the last."""
    return max(reversed(effects), key=key)


def shear_resistance_without_links(p, fck, bw, d, asl, sigma_cp):
    """✂️ V_Rd,c (Eq. 6.2a/b) in N for mm and MPa, with the DE/EN C_Rd,c, k1 and v_min."""
    k = min(1 + math.sqrt(200.0 / d), 2.0)
    rho = min(asl / (bw * d), 0.02)
    fcd = p["alpha_cc"] * fck / p["gamma_c"]
    scp = min(sigma_cp, 0.2 * fcd)
    t = min(max((d - 600.0) / 200.0, 0.0), 1.0)
    vmin = ((1 - t) * p["vmin"][0] + t * p["vmin"][1]) / (p["gamma_c"] if p["nu_de"] else 1.0) * k ** 1.5 * math.sqrt(fck)
    return max(p["crd"] / p["gamma_c"] * k * (100 * rho * fck) ** (1 / 3) + p["k1"] * scp, vmin + p["k1"] * scp) * bw * d


def shear_resistance_with_links(p, fck, fyk, bw, z, asw_s, sigma_cp, v_ed):
    """➰ V_Rd,s at the steepest strut inclination that still keeps V_Rd,s at most V_Rd,max (Eq. 6.8, 6.9) in N, with cot theta."""
    fcd = p["alpha_cc"] * fck / p["gamma_c"]
    r = sigma_cp / fcd
    acw = p["alpha_cw"] or (1.0 if r <= 0 else 1 + r if r <= 0.25 else 1.25 if r <= 0.5 else 2.5 * (1 - r))
    nu = p["nu_de"] * min(1.1 - fck / 500.0, 1.0) if p["nu_de"] else 0.6 * (1 - fck / 250)
    cmax = p["cot_max"]
    if p["nu_de"]:
        vcc = 0.5 * 0.48 * fck ** (1 / 3) * (1 - 1.2 * sigma_cp / fcd) * bw * z
        den = 1.0 - vcc / max(v_ed, 1.0)
        cmax = cmax if den <= 0 else min((1.2 + 1.4 * sigma_cp / fcd) / den, cmax)
    fywd = fyk / p["gamma_s"]
    vs = lambda cot: asw_s * z * fywd * cot
    vm = lambda cot: acw * bw * z * nu * fcd * cot / (1 + cot * cot)
    if vs(1.0) >= vm(1.0):
        return vm(1.0), 1.0
    if vs(cmax) <= vm(cmax):
        return vs(cmax), cmax
    lo, hi = 1.0, cmax
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if vs(mid) < vm(mid) else (lo, mid)
    return vs(lo), lo


def limiting_span_to_depth(p, fck, rho, rho_prime, k):
    """📉 K [11 + 1.5 sqrt(fck) rho0/rho + ...] of Eq. 7.16a/b, capped by K x 35 under the DE annex."""
    s = math.sqrt(fck)
    rho0 = s * 1e-3
    basic = 11 + 1.5 * s * rho0 / rho + 3.2 * s * (rho0 / rho - 1) ** 1.5 if rho <= rho0 else 11 + 1.5 * s * rho0 / (rho - rho_prime) + s / 12 * math.sqrt(rho_prime / rho0)
    return min(k * basic, k * p["ld_cap"]) if p["ld_cap"] else k * basic


def creep_coefficient(fcm, rh, h0, t0, t):
    """⏳ φ(t, t0) of Annex B.1 for cement class N (t0 unadjusted)."""
    a1, a2, a3 = ((35.0 / fcm) ** e if fcm > 35 else 1.0 for e in (0.7, 0.2, 0.5))
    phi_rh = (1 + (1 - rh / 100) / (0.1 * h0 ** (1 / 3)) * a1) * a2
    beta_h = min(1.5 * (1 + (0.012 * rh) ** 18) * h0 + 250 * a3, 1500 * a3)
    return phi_rh * 16.8 / math.sqrt(fcm) / (0.1 + t0 ** 0.2) * ((t - t0) / (beta_h + t - t0)) ** 0.3


def elastic_line(support, span, line, point, s):
    """🌊 The deflection times EI at x = s L of a line load and a point load at mid-span (the tip of a cantilever)."""
    l, x = span, s * span
    h = min(x, l - x)
    if support == "SimplySupported":
        return line * x * (l ** 3 - 2 * l * x * x + x ** 3) / 24 + point * h * (3 * l * l - 4 * h * h) / 48
    if support == "Cantilever":
        return line * x * x * (6 * l * l - 4 * l * x + x * x) / 24 + point * x * x * (3 * l - x) / 6
    if support == "Continuous":
        clamping = line * l * l / 8 + 3 * point * l / 16
        return elastic_line("SimplySupported", span, line, point, s) - clamping * x * (l * l - x * x) / (6 * l)
    return line * (x * (l - x)) ** 2 / 24 + point * h * h * (3 * l - 4 * h) / 48


def shear_check(member, p, sec, fck, fyk, e):
    """✂️ The utilisation |V_Ed|/V_Rd of one combination with its own normal force (tension lowers V_Rd,c through sigma_cp < 0, Eq. 6.2), the strut inclination of its links and its rank |V_Ed|/max(V_Rd,c, V_Rd,cs) (6.2.2, 6.2.3); the rank orders combinations, because a force below V_Rd,c is held against V_Rd,c alone although the links would carry more."""
    fcd = p["alpha_cc"] * fck / p["gamma_c"]
    d, bw, area = sec.effective_depth(member["effectiveDepth"] * 1e3), sec.web_width(), sec.polygon.area
    stirrups = member.get("stirrups")
    asw_s = stirrups["legs"] * math.pi * stirrups["diameter"] ** 2 / 4 / stirrups["spacing"] if stirrups and stirrups["spacing"] > 0 else 0.0
    sigma_cp, v_ed = -e.n / area, abs(e.v)
    vrdc = shear_resistance_without_links(p, fck, bw, d, sec.tension_area(), sigma_cp)
    vcs, cot = shear_resistance_with_links(p, fck, fyk, bw, 0.9 * d, asw_s * 1e3, max(sigma_cp, 0.0), v_ed)
    limit = (vrdc if v_ed <= vrdc else vcs) if asw_s > 0 else min(vrdc, 0.5 * bw * d * 0.6 * (1 - fck / 250) * fcd)
    return v_ed / max(limit, 1.0), cot, v_ed / max(vrdc if asw_s > 0 else limit, vcs, 1.0)


def governing_shear(member, held, combos):
    """✂️ The ultimate or accidental combination with the highest shear rank against the strengths of its situation."""
    return governing(combos["design"], lambda e: shear_of(member, held, e)[2])


def shear_of(member, held, e):
    """✂️ [`shear_check`] of one combination on its face with its strengths."""
    p, sec = held.at(e)
    return shear_check(member, p, sec, held.fck, held.fyk, e)


def flexure_ratio(held, e):
    """💪 |M_Ed|/M_Rd(N_Ed) of one combination with its coincident normal force, |N_Ed|/N_Rd for a force the section cannot carry at any moment, and where one-sided steel balances N_Ed only with a moment also the distance of a smaller moment from the middle of the admissible ones over half their range (6.1)."""
    if held.m_rd(e) <= 1.0:
        beyond = held.at(e)[1].axial_excess(-e.n)
        if beyond:
            return beyond[0] / max(beyond[1], 1.0)
    elif e.n:
        least = -held.at(e)[1].mirrored().m_rd(-e.n) / 1e3
        if least > 1.0:
            most = held.m_rd(e)
            return max((least + most - 2 * abs(e.m)) / max(most - least, 1.0), abs(e.m) / most)
    return abs(e.m) / held.m_rd(e)


def flexure_and_shear(member, held, combos):
    """💪✂️ The ULS flexure, accidental flexure and shear utilisations of a member, each the worst over its combinations with the strengths of their situation."""
    mid = member["id"]
    out = [(f"en1992.6.1.flexure.{mid}", max(flexure_ratio(held, e) for e in combos["uls"])), (f"en1992.6.2.shear.{mid}", shear_of(member, held, governing_shear(member, held, combos))[0])]
    if combos["accidental"]:
        out.append((f"en1992.6.1.flexure.acc.{mid}", max(flexure_ratio(held, e) for e in combos["accidental"])))
    return out


def crack_width(member, sec, c, es, e, characteristic, annex):
    """🪓 The crack width w_k (mm) of 7.3.4 (cover of the longitudinal bars, equivalent diameter 7.12 and area within A_c,eff of the tension bars, k_2 from the fibre strains 7.13, Eq. 7.14 for bars farther apart than 5 (c + phi/2), in DE at least the spacing of the national annex) under one quasi-permanent combination, infinite without tension steel, 0 for a section that neither it nor one of the `characteristic` combinations with tension on the same face at the same place has cracked (state I below M_cr = (f_ctm + N/A) W; cracks do not close again); without any characteristic effect the section is taken as cracked. The prestress of a tendon is left out (safe side)."""
    sec = copy.copy(sec)
    sec.tendon = None
    h, state = sec.depth, sec.cracked(abs(e.m) * 1e3, -e.n, c["ecm"])
    if sec.tension_area() <= 0:
        return math.inf
    cracks = lambda x: abs(x.m) * 1e3 > (c["fctm"] - x.n / sec.polygon.area) * sec.second_moment() / (sec.zc - sec.zmin)
    entered = [x for x in characteristic if x.m or x.n]
    cracked = not entered or any(cracks(x) for x in [e] + [x for x in entered if (x.in_span, hogs(x)) == (e.in_span, hogs(e))])
    if state is None or state["x"] >= h - 1e-6 or not cracked:
        return 0.0
    pulled = sec.tension_bars()
    diameters = [math.sqrt(4 * a / math.pi) for _, _, a in pulled]
    phi, d = sum(x * x for x in diameters) / sum(diameters), sec.effective_depth(0.9 * h)
    hc = max(min(2.5 * (h - d), (h - state["x"]) / 3, h / 2), 1e-6)
    rho = sum(a for _, _, a in [b for b in pulled if b[1] <= sec.zmin + hc + 1e-6] or pulled) / sec.polygon.intersection(box(sec.xmin - 1e4, sec.zmin, sec.xmax + 1e4, sec.zmin + hc)).area
    eps = max((state["sigma_s"] - 0.4 * c["fctm"] / rho * (1 + es / c["ecm"] * rho)) / es, 0.6 * state["sigma_s"] / es)
    cover = (member["cover"] + (member["stirrups"]["diameter"] if member.get("stirrups") else 0.0)) * 1e3
    k2 = sum(state["tension"]) / (2 * state["tension"][0]) if state["tension"][0] > 0 else 0.5
    spacing = 3.4 * cover + 0.8 * k2 * 0.425 * phi / rho
    if annex == "De":
        spacing = max(spacing, min(phi / (3.6 * rho), state["sigma_s"] * phi / (3.6 * c["fctm"])))
    places = sorted(b[0] for b in pulled)
    if max((b - a for a, b in zip(places, places[1:])), default=0.0) > 5 * (cover + phi / 2):
        spacing = 1.3 * (h - state["x"])
    return spacing * eps


def notional_creep(member, sec, fck):
    """⏳ φ(50 years, 28 days) of the member (Annex B.1)."""
    return creep_coefficient(fck + 8, 100 * min(max(member["relativeHumidity"], 0.2), 1.0), 2 * sec.polygon.area / sec.polygon.exterior.length, 28, 18250)


def shrinkage_strain(fck, rh, h0, t=18250.0, start=3.0):
    """📉 ε_cs(t) = ε_cd(t) + ε_ca(t) of 3.1.4(6) and Annex B.2 for cement class N."""
    drying = 0.85 * (220 + 110 * 4) * math.exp(-0.12 * (fck + 8) / 10) * 1e-6 * 1.55 * (1 - (rh / 100) ** 3)
    k_h = float(np.interp(h0, [100, 200, 300, 500], [1.0, 0.85, 0.75, 0.70]))
    return (t - start) / (t - start + 0.04 * h0 ** 1.5) * k_h * drying + (1 - math.exp(-0.2 * math.sqrt(t))) * 2.5 * (fck - 10) * 1e-6


def deflection(member, sec, c, fck, e, characteristic):
    """🌊 The largest |w| (m) along the span of one quasi-permanent combination (7.4.3) with its own loads and the uniform shrinkage curvature ε_cs α_e S/I (Eq. 7.21), interpolated like the curvature of the loads; a section that a `characteristic` combination cracked on this face at this place stays cracked. Shrinkage does not move a span clamped at both ends."""
    h, area, m, n_comp, i1 = sec.depth, sec.polygon.area, abs(e.m) * 1e3, -e.n, sec.second_moment()
    e_eff = c["ecm"] / (1 + notional_creep(member, sec, fck))
    cracked = sec.cracked(m, n_comp, e_eff)
    i2 = cracked["i2"] if cracked and cracked["x"] < h - 1e-6 else i1
    m_cr = (c["fctm"] + n_comp / area) * i1 / (sec.zc - sec.zmin)
    opened = m > m_cr or any(abs(x.m) * 1e3 > (c["fctm"] - x.n / area) * i1 / (sec.zc - sec.zmin) for x in characteristic if (x.in_span, hogs(x)) == (e.in_span, hogs(e)))
    zeta = max(1 - 0.5 * (m_cr / max(m, 1e-6)) ** 2, 0.0) if opened else 0.0
    strain = shrinkage_strain(fck, 100 * min(max(member["relativeHumidity"], 0.2), 1.0), 2 * area / sec.polygon.exterior.length)
    bend = lambda axis, inertia: max(strain * sec.es / e_eff * sum(a * (axis - z) for _, z, a in sec.bars) / inertia, 0.0) * 1e3
    kappa = zeta * bend(sec.zmax - (cracked["x"] if cracked and cracked["x"] < h - 1e-6 else sec.zmax - sec.zc), i2) + (1 - zeta) * bend(sec.zc, i1)
    shape = {"SimplySupported": lambda s: s * (1 - s) / 2, "Cantilever": lambda s: s * s / 2, "Continuous": lambda s: s * (1 - s) / 2 - s * (1 - s * s) / 4}.get(member["support"], lambda s: 0.0)
    ei = e_eff * 1e6 / ((1 - zeta) / (i1 * 1e-12) + zeta / max(i2 * 1e-12, 1e-18))
    return max(abs(elastic_line(member["support"], member["span"], e.line, e.point, i / 10)) / ei + kappa * member["span"] ** 2 * shape(i / 10) for i in range(11))


def crack_and_deflection(member, p, held, c, es, combos, fck):
    """🪓🌊 The crack width (7.3.4) and deflection along the span (7.4.3) utilisations, each of the worst quasi-permanent combination."""
    mid = member["id"]
    w_max = p["wk_xc1"] if member["exposure"] in ("X0", "Xc1") else p["wk"]
    out = [(f"en1992.7.3.crack.{mid}", max(crack_width(member, held.at(e)[1], c, es, e, combos["char"], held.annex) for e in combos["qp"]) / w_max)]
    derived = not member["useFem"] and all(a["source"] != "External" or a["kind"] == "Accidental" for a in member["actions"])
    loaded = [e for e in combos["qp"] if e.line != 0.0 or e.point != 0.0]
    if member["kind"] in ("Beam", "Slab", "FlatSlab", "RibbedSlab", "Bridge", "LiquidRetaining") and derived and member["span"] > 0 and loaded:
        limit = (2 if member["support"] == "Cantilever" else 1) * member["span"] / 250
        out.append((f"en1992.7.4.deflection.{mid}", max(deflection(member, held.at(e)[1], c, fck, e, combos["char"]) for e in loaded) / limit))
    return out


def elastic_stresses(member, held, c, combos, fck, fyk):
    """🔩 The worst elastic steel and concrete stress of the characteristic combinations (7.2(2), (5)) against 0.8 f_yk and 0.6 f_ck and the worst quasi-permanent concrete stress (7.2(3)) against 0.45 f_ck, in state II, for a section that stays compressed in state I."""
    if not held.section.bars:
        return []

    def stresses(e):
        sec = held.at(e)[1]
        state = sec.cracked(abs(e.m) * 1e3, -e.n, c["ecm"])
        return state if state is not None and state["x"] < sec.depth - 1e-6 else sec.uncracked(abs(e.m) * 1e3, -e.n, c["ecm"])

    char, qp, mid = [stresses(e) for e in combos["char"]], [stresses(e) for e in combos["qp"]], member["id"]
    return [(f"en1992.7.2.sigma-s.{mid}", max(max(s["sigma_s"], 0.0) for s in char) / (0.8 * fyk)), (f"en1992.7.2.sigma-c.{mid}", max(max(s["sigma_c"], 0.0) for s in char) / (0.6 * fck)), (f"en1992.7.2.creep.{mid}", max(max(s["sigma_c"], 0.0) for s in qp) / (0.45 * fck))]


def slenderness_row(member, held, c, es, combos, annex):
    """🏛️ Second-order moment over M_Rd(N_Ed) of a column or wall (5.8.8, nominal curvature) as the worst of every ultimate and accidental combination in both bending planes. First order: |M_Ed| in the plane of the height, at least N max(h/30, 20 mm) in both (6.1(4)); e_i = l0/400 (5.2(7)); above λ_lim = 20 · 0.7 · sqrt(1 + 2 ω) · 0.7 / sqrt(n) (5.8.3.1; DE 25 from n = 0.41 and at most 16/sqrt(n) below) e_2 = K_r K_φ ε_yd / (0.45 d) l0²/π² with d = h/2 + i_s, K_r = (1 + ω - n) / (1 + ω - 0.4) and K_φ = 1 + (0.35 + f_ck/200 - λ/150) φ_ef, φ_ef = φ M_0Eqp / M_0Ed (5.8.4(2))."""
    l0 = member["bucklingLength"] * 1e3
    upright, compressed = member["kind"] in ("Column", "Wall"), any(e.n < 0.0 for e in combos["design"])
    if not (upright or compressed):
        return []
    if l0 <= 0:
        return [(f"en1992.5.8.slender.{member['id']}", 0.0, {"status": "notApplicable" if not compressed else "fail" if upright else "unverifiedBasis"})]
    fck, worst, sections, resistances, planes = held.fck, 0.0, {}, {}, []
    for e, across in itertools.product(combos["design"], (False, True)):
        p, face = held.at(e)
        side = (e.accidental, hogs(e), across)
        sec = sections.setdefault(side, face) if not across else sections.get(side) or sections.setdefault(side, face.across())
        h, area, n_ed = sec.depth, sec.polygon.area, max(-e.n, 0.0)
        first = lambda x: max(0.0 if across else abs(x.m) * 1e3, max(-x.n, 0.0) * max(h / 30, FACTORS.ndp("ndp.en1992.min-eccentricity", annex)))
        a_s, fcd, fyd = sum(b[2] for b in sec.bars), sec.fcd, sec.fyd
        omega, n = a_s * fyd / (area * fcd), n_ed / (area * fcd)
        lam = l0 / math.sqrt(sec.second_moment() / area)
        limit = 20 * 0.7 * math.sqrt(1 + 2 * omega) * 0.7 / math.sqrt(max(n, 1e-6))
        if annex == "De":
            limit = 25.0 if n >= 0.41 else min(limit, 16 / math.sqrt(max(n, 1e-6)))
        m0, e2 = first(e), 0.0
        if lam > limit:
            i_s = math.sqrt(sum(a * (z - sec.zc) ** 2 for _, z, a in sec.bars) / a_s)
            phi_ef = notional_creep(member, sec, fck) * min(max(first(x) for x in combos["qp"]) / m0, 1.0)
            k_r = min(max((1 + omega - n) / (1 + omega - 0.4), 0.0), 1.0)
            k_phi = max(1 + (0.35 + fck / 200 - lam / 150) * phi_ef, 1.0)
            e2 = k_r * k_phi * fyd / es / (0.45 * (h / 2 + i_s)) * l0**2 / math.pi**2
        key = side + (e.n,)
        if key not in resistances:
            resistances[key] = max(sec.m_rd(-e.n), 1e3)
        worst = max(worst, (m0 + n_ed * (l0 / 400 + e2)) / resistances[key])
        planes.append((e, lam, n_ed, n_ed * e2, resistances[key], n / (1 + omega)))
    return [(f"en1992.5.8.slender.{member['id']}", worst)] + biaxial_row(member, planes, l0)


def biaxial_row(member, planes, l0):
    """🧭️ Bending about both axes (5.8.9), `planes` in pairs (in the plane of the actions, across it): with |M_Ed| + N e_2 in the plane, N e_2 across and the imperfection N l0/400 in either one, Eq. 5.39 counts unless the slendernesses differ by at most 2 and one relative eccentricity e/h_eq is at most 0.2 times the other (5.38a, 5.38b); not applicable when it never counts, no row without compression."""
    pairs = [(y, z) for y, z in zip(planes[::2], planes[1::2]) if y[2] > 0.0]
    if not pairs:
        return []
    found = []
    for (e, lam_y, n_ed, second_y, rd_y, share), (_, lam_z, _, second_z, rd_z, _) in pairs:
        a = float(np.interp(share, [0.1, 0.7, 1.0], [1.0, 1.5, 2.0]))
        for tilt_y, tilt_z in ((l0 / 400, 0.0), (0.0, l0 / 400)):
            m_y, m_z = abs(e.m) * 1e3 + second_y + n_ed * tilt_y, second_z + n_ed * tilt_z
            relative = sorted((m_y * lam_y, m_z * lam_z))
            if max(lam_y, lam_z) > 2 * min(lam_y, lam_z) or relative[0] > 0.2 * relative[1]:
                found.append((m_y / rd_y) ** a + (m_z / rd_z) ** a)
    row = f"en1992.5.8.biaxial.{member['id']}"
    return [(row, max(found))] if found else [(row, 0.0, {"status": "notApplicable"})]


def parabolic_through(points, x):
    """〰️ Parabolic interpolation through control points sorted by x: a line for two points, from three on each interval blends the parabola through the three points ending at its right end with the one starting at its left end by the position in the interval (Overhauser); passes through every point, exact on a parabola, x clamped to the range."""
    n = len(points)
    if n == 0:
        return 0.0
    if n == 1:
        return points[0][1]
    x = min(max(x, points[0][0]), points[-1][0])
    if n == 2:
        return float(np.interp(x, [points[0][0], points[1][0]], [points[0][1], points[1][1]]))
    i = max(next((k for k, q in enumerate(points) if q[0] >= x), n - 1), 1)

    def through(a):
        (x0, y0), (x1, y1), (x2, y2) = points[a], points[a + 1], points[a + 2]
        return y0 * (x - x1) * (x - x2) / ((x0 - x1) * (x0 - x2)) + y1 * (x - x0) * (x - x2) / ((x1 - x0) * (x1 - x2)) + y2 * (x - x0) * (x - x1) / ((x2 - x0) * (x2 - x1))

    t = (x - points[i - 1][0]) / (points[i][0] - points[i - 1][0])
    if i >= 2 and i + 1 < n:
        return (1 - t) * through(i - 2) + t * through(i - 1)
    return through(i - 2) if i >= 2 else through(i - 1)


def tendon_eccentricity(member, ps):
    """🧵 The eccentricity of the tendon at midspan, positive below the centroid: parabolic through the control points (a line for two, clamped at the ends), else the stored value."""
    points = sorted(((q["x"], q["z"]) for q in member.get("tendonPoints") or []), key=lambda q: q[0])
    if not points:
        return ps["eccentricity"]
    return -parabolic_through(points, member["span"] / 2)


def prestress_row(doc, member, sec, fck):
    """🧵 The stress limits of 5.10.2: initial and final tendon stress and the concrete stress at the tendon side as the worst of five ratios (all in MPa)."""
    ps, mid = member.get("prestress"), member["id"]
    steel = next((s for s in doc["prestressSteels"] if s["id"] == member["prestressSteelId"]), None)
    if not ps or steel is None:
        return []
    area, ecc = sec.polygon.area * 1e-6, tendon_eccentricity(member, ps)
    fpk, fp01k = steel["fPk"] / 1e6, steel["fP01k"] / 1e6
    sigma_0, sigma_inf = ps["force"] / max(ps["area"], 1e-12) / 1e6, ps["force"] * (1 - min(max(ps["lossRatio"], 0.0), 1.0)) / max(ps["area"], 1e-12) / 1e6
    lever = (sec.zc - sec.zmin) if ecc >= 0 else (sec.zmax - sec.zc)
    sigma_c = ps["force"] / area / 1e6 + ps["force"] * abs(ecc) * (lever * 1e-3) / (sec.second_moment() * 1e-12) / 1e6
    ratios = [sigma_0 / (0.75 * fpk), sigma_0 / (0.85 * fp01k), sigma_0 / min(0.8 * fpk, 0.9 * fp01k), sigma_c / (FACTORS.ndp("ndp.en1992.prestress-sigma-c-transfer", doc["annex"]) * fck), sigma_inf / min(0.75 * fpk, 0.85 * fp01k)]
    return [(f"en1992.5.10.prestress.{mid}", max(ratios))]


def decompression_stresses(force, loss, ecc, moment, sec):
    """🗜️ The fibre stresses (bottom, top; MPa, compression positive) of the section under the final prestress force (N), the tendon eccentricity (m, positive below the centroid) and the sagging quasi-permanent moment (N m): P/A + P e/W_bottom - M/W_bottom and P/A - P e/W_top + M/W_top (EN 1992-1-1 7.3.1, 5.10)."""
    p_inf, area, inertia = force * (1 - min(max(loss, 0.0), 1.0)), sec.polygon.area, sec.second_moment()
    w_bot, w_top = inertia / (sec.zc - sec.zmin), inertia / (sec.zmax - sec.zc)
    mean, e, m = p_inf / area, ecc * 1e3, moment * 1e3
    return mean + p_inf * e / w_bot - m / w_bot, mean - p_inf * e / w_top + m / w_top


def load_tensions(e, sec):
    """🗜️ The tension (MPa) that one quasi-permanent combination puts on the bottom and the top fibre: ±M/W and the normal force where it pulls; a compressive normal force is left out (safe side)."""
    inertia, pull = sec.second_moment(), max(e.n, 0.0) / sec.polygon.area
    return e.m * 1e3 * (sec.zc - sec.zmin) / inertia + pull, -e.m * 1e3 * (sec.zmax - sec.zc) / inertia + pull


def decompression_row(doc, member, sec, combos):
    """🗜️ Decompression under every quasi-permanent combination: per fibre the load tension against the compression the prestress alone gives (a fibre the prestress puts in tension is measured against the mean prestress), the worse fibre decides; at most 1 keeps the net stress compressive. The row stays open on both sides of 1, because the member does not state that decompression is required."""
    ps, mid = member.get("prestress"), member["id"]
    if not ps or next((s for s in doc["prestressSteels"] if s["id"] == member["prestressSteelId"]), None) is None:
        return []
    p_inf, inertia, ecc = ps["force"] * (1 - min(max(ps["lossRatio"], 0.0), 1.0)), sec.second_moment(), tendon_eccentricity(member, ps) * 1e3
    mean, ratios = p_inf / sec.polygon.area, []
    fibres = (mean + p_inf * ecc * (sec.zc - sec.zmin) / inertia, mean - p_inf * ecc * (sec.zmax - sec.zc) / inertia)
    for prestress, load in (pair for e in combos["qp"] for pair in zip(fibres, load_tensions(e, sec))):
        if prestress > 0.0:
            ratios.append(max(load, 0.0) / prestress)
        else:
            reference = max(mean, 1e-6)
            ratios.append(max(reference + load - prestress, 0.0) / reference)
    return [(f"en1992.5.10.decompression.{mid}", max(ratios), {"status": "unverifiedBasis"})]


def span_to_depth(member, p, held, combos, fck):
    """📏 The 7.4.2 span-to-depth utilisation of a beam or slab at mid-span, for a cantilever at the clamped end: no required compression steel, K at most 1.2 for a flat slab, 310 MPa f_yk/500 for a stronger steel and 7 m or 8.5 m over the span with sensitive partitions (7.4.2(2))."""
    if not (member["span"] > 0 and member["kind"] in ("Beam", "Slab", "FlatSlab")):
        return []
    hogging = member["support"] == "Cantilever" and any(hogs(e) for key in ("uls", "char", "freq", "qp") for e in combos[key])
    sec = held.face(False, hogging)[1]
    d = sec.effective_depth(member["effectiveDepth"] * 1e3) / 1e3
    b_c, bw = sec.width_at(sec.zmax - 1e-6 * sec.depth) / 1e3, sec.web_width() / 1e3
    b_ref = max(b_c, bw)
    area_s = sec.tension_area() / 1e6
    rho = max(area_s / (b_ref * d), 1e-4) if b_ref * d > 0 else 1e-4
    flat = member["kind"] == "FlatSlab"
    k = min(K_SUPPORT[member["support"]], 1.2) if flat else K_SUPPORT[member["support"]]
    reach = 8.5 if flat else 7.0
    table = (0.8 if bw > 0 and b_c / bw > 3.0 else 1.0) * limiting_span_to_depth(p, fck, rho, 0.0, k) * min(500 / held.fyk, 1.0) * (min(reach / member["span"], 1.0) if member["deflectionSensitive"] else 1.0)
    cap = k * p["ld_cap"] if p["ld_cap"] else math.inf
    if p["ld_cap"] and member["deflectionSensitive"]:
        cap = min(cap, k * k * 150 / member["span"])
    return [(f"en1992.7.4.ld.{member['id']}", member["span"] / d / max(min(table, cap), 1.0))]


def reinforcement_limits(member, sec, c, fyk, annex="En", pressed=0.0):
    """📉 The whole longitudinal steel of a column against the greater of k N_Ed/f_yd and its share of A_c (9.5.2, `pressed` the greatest design compression in N) or of a wall against its shares of A_c (9.6.2); for the other kinds the 9.2.1.1 minimum (Eq. 9.1N) as the ratio of required to provided tension steel and the maximum as the ratio of provided steel to it."""
    ndp = lambda key: FACTORS.ndp(f"ndp.en1992.{key}", annex)
    if member.get("kind") in ("Column", "Wall"):
        least, most = ("col-asmin-floor", "col-asmax-share") if member["kind"] == "Column" else ("wall-asvmin-share", "wall-asvmax-share")
        area, whole = sec.polygon.area, sum(a for _, _, a in sec.bars)
        loaded = FACTORS.ndp("ndp.en1992.col-asmin-n", annex) * pressed / (fyk / FACTORS.ndp("ndp.en1992.gamma-s", annex)) if member["kind"] == "Column" else 0.0
        a_min = max(loaded, ndp(least) * area)
        return [(f"en1992.9.minas.{member['id']}", a_min / whole if whole > 0 else math.inf), (f"en1992.9.maxas.{member['id']}", whole / (ndp(most) * area))]
    a_s = sec.tension_area()
    d = sec.effective_depth(member["effectiveDepth"] * 1e3)
    b_t = sec.polygon.intersection(box(sec.xmin - 1, sec.zmin, sec.xmax + 1, sec.zc)).area / (sec.zc - sec.zmin)
    a_min = max(ndp("asmin-tensile-factor") * c["fctm"] / fyk * b_t * d, ndp("asmin-floor") * b_t * d)
    return [(f"en1992.9.minas.{member['id']}", a_min / a_s if a_s > 0 else math.inf), (f"en1992.9.maxas.{member['id']}", a_s / (ndp("asmax-share") * sec.polygon.area))]


def ring_perimeter(position, c1, c2, radius):
    """⭕ Closed form of the line at distance `radius` from the face of a c1 x c2 column (c1 normal to the free edge): interior all around, edge flush in one free edge, corner flush in two; checked against shapely in `--self-check`."""
    return {"Edge": c2 + 2.0 * c1 + math.pi * radius, "Corner": c1 + c2 + 0.5 * math.pi * radius}.get(position, 2.0 * (c1 + c2) + 2.0 * math.pi * radius)


def column_frame(position, c1, c2):
    """🧭 Column box, slab box (None for an interior column) and the column centre in the shapely frame where the free edges are x = 0 and y = 0 and the column lies at x <= 0, y <= 0 (corner)."""
    column, slab = {"Edge": (box(-c1, -c2 / 2, 0.0, c2 / 2), box(-100.0, -100.0, 0.0, 100.0)), "Corner": (box(-c1, -c2, 0.0, 0.0), box(-100.0, -100.0, 0.0, 0.0))}.get(position, (box(-c1 / 2, -c2 / 2, c1 / 2, c2 / 2), None))
    return column, slab, (column.centroid.x, column.centroid.y)


def perimeter_line(position, c1, c2, offset):
    """⭕ The line at distance `offset` from a column face, by shapely: the buffered column cut by the slab (the free edges) without the part on the free edges."""
    column, slab, _ = column_frame(position, c1, c2)
    region = column.buffer(offset, quad_segs=256)
    if slab is None:
        return region.boundary
    region = region.intersection(slab)
    return region.boundary.difference(slab.boundary)


def control_perimeter(position, c1, c2, offset):
    """⭕ Length of the line at distance `offset` from a column face, by shapely: the buffered column cut by the slab (the free edges) without the part on the free edges."""
    column, slab, _ = column_frame(position, c1, c2)
    region = column.buffer(offset, quad_segs=256)
    if slab is None:
        return region.length
    region = region.intersection(slab)
    return region.length - region.boundary.intersection(slab.boundary).length


def opening_wedges(position, c1, c2, d, openings):
    """🕳️ EN 1992-1-1 6.4.2(3): for every opening within 6 d of the column periphery (shapely distance) the triangle spanned from the column centre by the two tangents to the opening outline, found as the two hull edges that meet in the centre of the convex hull of the centre and the four corners (openings in the column frame, origin at the column centre, converted to the shapely frame)."""
    from shapely.geometry import MultiPoint, Point
    column, _, (cx, cy) = column_frame(position, c1, c2)
    wedges = []
    for o in openings:
        rect = box(cx + o["x"] - o["width"] / 2, cy + o["y"] - o["depth"] / 2, cx + o["x"] + o["width"] / 2, cy + o["y"] + o["depth"] / 2)
        if column.distance(rect) > 6.0 * d:
            continue
        assert not rect.contains(Point(cx, cy)), "the opening contains the column centre"
        ring = list(MultiPoint([(cx, cy)] + list(rect.exterior.coords)[:4]).convex_hull.exterior.coords)[:-1]
        k = next(i for i, q in enumerate(ring) if abs(q[0] - cx) < 1e-12 and abs(q[1] - cy) < 1e-12)
        a, b = ring[(k - 1) % len(ring)], ring[(k + 1) % len(ring)]
        far = lambda q: (cx + 1000.0 * (q[0] - cx), cy + 1000.0 * (q[1] - cy))
        wedges.append(Polygon([(cx, cy), far(a), far(b)]))
    return wedges


def effective_perimeter(position, c1, c2, offset, d, openings):
    """📏 Length of the perimeter at `offset` without the part between the tangents of the openings within 6 d (shapely difference with the tangent triangles)."""
    line = perimeter_line(position, c1, c2, offset)
    for wedge in opening_wedges(position, c1, c2, d, openings):
        line = line.difference(wedge)
    return line.length


def w1_of_perimeter(position, c1, c2, offset, steps=4000, axis=0):
    """🧮 W1 = integral of |e| dl (EN 1992-1-1 Eq. 6.40) along the control perimeter at `offset` by shapely: the buffered column cut by the slab without the free edge part, e the distance of dl from the axis through the column centroid normal to c1 (interior columns only: for edge and corner columns 6.4.3(4) measures e from the perimeter centroid, not asserted yet), integrated on a fine resampling of the boundary."""
    column, slab = {"Edge": (box(-c1, -c2 / 2, 0.0, c2 / 2), box(-100.0, -100.0, 0.0, 100.0)), "Corner": (box(-c1, -c2, 0.0, 0.0), box(-100.0, -100.0, 0.0, 0.0))}.get(position, (box(-c1 / 2, -c2 / 2, c1 / 2, c2 / 2), None))
    region = column.buffer(offset, quad_segs=512)
    line = region.boundary if slab is None else region.intersection(slab).boundary.difference(slab.boundary)
    lines = list(getattr(line, "geoms", [line]))
    centre = (column.centroid.x, column.centroid.y)[axis]
    return sum(abs((g.interpolate(t, normalized=True).x, g.interpolate(t, normalized=True).y)[axis] - centre) * g.length / steps for g in lines for t in (np.arange(steps) + 0.5) / steps)


def centroidal_w1(position, c1, c2, offset, axis=0, steps=20000):
    """🧭 Shapely sampling of the control perimeter at `offset` of a flush edge or corner column: W1 = integral of |e| dl (EN 1992-1-1 Eq. 6.40) of the full perimeter about the axis through the perimeter centroid normal to `axis` (0 = c1, perpendicular to the first free edge), used for an outward eccentricity."""
    column, slab = {"Edge": (box(-c1, -c2 / 2, 0.0, c2 / 2), box(-100.0, -100.0, 0.0, 100.0)), "Corner": (box(-c1, -c2, 0.0, 0.0), box(-100.0, -100.0, 0.0, 0.0))}[position]
    line = column.buffer(offset, quad_segs=512).intersection(slab).boundary.difference(slab.boundary)
    parts = list(getattr(line, "geoms", [line]))
    points = [(g.interpolate(t, normalized=True), g.length / steps) for g in parts for t in (np.arange(steps) + 0.5) / steps]
    values = np.array([(q.x, q.y)[axis] for q, _ in points])
    weights = np.array([w for _, w in points])
    centroid = float((values * weights).sum() / weights.sum())
    return float((np.abs(values - centroid) * weights).sum())


def column_position(spec):
    """🧭 The perimeter position of a punching spec; for a wall end no source gives one, so the full perimeter stands in as an upper bound that can only prove a failure."""
    return {"Interior": "Interior", "Edge": "Edge", "Corner": "Corner", "WallEnd": "Interior"}[spec["columnPosition"]]


def stud_face_distance(angle, c1, c2):
    """🔩 Distance from the column centre to the column face along the ray at `angle`, by shapely (the ray cut with the column rectangle)."""
    from shapely.geometry import LineString, Point
    ray = LineString([(0.0, 0.0), (100.0 * math.cos(angle), 100.0 * math.sin(angle))])
    return ray.intersection(box(-c1 / 2.0, -c2 / 2.0, c1 / 2.0, c2 / 2.0).exterior).distance(Point(0.0, 0.0))


def over_column(held, e):
    """🕳️ The section over the column and whether its top steel is entered: the top layers carry the tension there whatever sign the moment has; without them the section of the combination stands in."""
    top = held.face(e.accidental, True)[1]
    return (top, True) if top.tension_area() > 0 else (held.at(e)[1], False)


def punching_depth(member, held, combos):
    """📏 Effective depth (m) of the section bent by the combination with the largest column load."""
    section = over_column(held, governing(combos["uls"], lambda e: abs(e.punch)))[0] if combos["uls"] else held.section
    return section.effective_depth(member["effectiveDepth"] * 1e3) / 1e3


def stud_layout_row(member, d):
    """🔩 Utilisation of the stud layout (EN 1992-1-1 6.4.5 and 9.4.3, limits unverified): first stud 0.3 d to 0.5 d from the column face, radial spacing at most 0.75 d, tangential spacing (distance of the k-th studs of angularly adjacent rows by shapely, wrapping around an interior column only) at most 1.5 d within 2 d of the face and 2 d beyond, no stud beyond a free slab edge (flush at +x / +y)."""
    punching = member.get("punching")
    rows = sorted((r for r in member.get("studRows", []) if r["count"] > 0 and r["diameter"] > 0), key=lambda r: r["angle"] % (2.0 * math.pi))
    if member["kind"] != "FlatSlab" or not punching or not rows:
        return []
    from shapely.geometry import Point
    c1, c2, position = punching["columnWidth"], punching["columnDepth"], column_position(punching)
    at = lambda r, k: Point((stud_face_distance(r["angle"], c1, c2) + r["spacingFirst"] + k * r["spacingRadial"]) * math.cos(r["angle"]), (stud_face_distance(r["angle"], c1, c2) + r["spacingFirst"] + k * r["spacingRadial"]) * math.sin(r["angle"]))
    first = max(max(r["spacingFirst"] / (0.5 * d), 0.3 * d / max(r["spacingFirst"], 1e-9) if r["spacingFirst"] < 0.3 * d else 0.0) for r in rows)
    s_r = max([r["spacingRadial"] for r in rows if r["count"] > 1] or [0.0])
    s_t, outside = 0.0, False
    for k in range(max(r["count"] for r in rows)):
        here = [r for r in rows if r["count"] > k]
        outside = outside or any((position == "Edge" and at(r, k).x > c1 / 2 + 1e-9) or (position == "Corner" and (at(r, k).x > c1 / 2 + 1e-9 or at(r, k).y > c2 / 2 + 1e-9)) for r in here)
        pairs = len(here) if position == "Interior" else max(len(here) - 1, 0)
        for j in range(pairs):
            a, b = here[j], here[(j + 1) % len(here)]
            open_side = len(here) == 1 or (b["angle"] - a["angle"]) % (2.0 * math.pi) >= math.pi - 1e-9
            chord = at(a, k).distance(Point(0, 0)) + at(b, k).distance(Point(0, 0)) if open_side else at(a, k).distance(at(b, k))
            s_t = max(s_t, chord / ((1.5 if a["spacingFirst"] + k * a["spacingRadial"] <= 2.0 * d else 2.0) * d))
    if punching["columnPosition"] == "WallEnd":
        certain = max(first, s_r / (0.75 * d))
        return [(f"en1992.9.4.3.studs.{member['id']}", certain)] if certain > 1.0 + 1e-9 else []
    return [(f"en1992.9.4.3.studs.{member['id']}", max(first, s_r / (0.75 * d), s_t, 1.0 + 1e-6 if outside else 0.0))]


def reduced_perimeter(position, c1, c2, d):
    """📏 u1* of an edge or corner column (EN 1992-1-1 Figure 6.20, unverified reading): the shapely perimeter at 2 d with the legs along the column sides cut to min(1.5 d, 0.5 c)."""
    leg = lambda c: min(1.5 * d, 0.5 * c)
    cut = {"Edge": 2.0 * (c1 - leg(c1)), "Corner": (c1 - leg(c1)) + (c2 - leg(c2))}[position]
    return control_perimeter(position, c1, c2, 2.0 * d) - cut


def beta_unbalanced(position, c1, c2, d, load, m1, m2):
    """🎯 β from the unbalanced column moments m1 (eccentricity along c1, perpendicular to the free edge) and m2 (along c2), EN 1992-1-1 6.4.3(3) to (5): interior Eq. 6.39 (k of Table 6.1 by numpy interpolation, W1 by the shapely integral of |e| dl) for one axis and Eq. 6.43 for both, edge and corner u1/u1* (Eq. 6.44, 6.46) plus k u1/W1 e_par for an edge moment parallel to the edge (Eq. 6.45); an outward eccentricity (negative moment) of an edge or corner column uses Eq. 6.39 with the full u1 about the shapely perimeter centroid (M_Ed taken about it) and never gives less than the inward value."""
    k_of = lambda ratio: float(np.interp(ratio, [0.5, 1.0, 2.0, 3.0], [0.45, 0.60, 0.70, 0.80]))
    u1 = control_perimeter(position, c1, c2, 2.0 * d)
    if position == "Interior":
        if m1 == 0.0 and m2 == 0.0:
            return 1.0
        if m1 != 0.0 and m2 != 0.0:
            return 1.0 + 1.8 * math.hypot(abs(m1) / load / (c2 + 4.0 * d), abs(m2) / load / (c1 + 4.0 * d))
        along_c1 = m1 != 0.0
        a, b = (c1, c2) if along_c1 else (c2, c1)
        return 1.0 + k_of(a / b) * abs(m1 if along_c1 else m2) / load * u1 / w1_of_perimeter("Interior", a, b, 2.0 * d, axis=0)
    base = u1 / reduced_perimeter(position, c1, c2, d)
    if position == "Edge":
        parallel = k_of(c1 / (2.0 * c2)) * u1 / w1_of_perimeter("Edge", c1, c2, 2.0 * d, axis=1) * abs(m2) / load if m2 != 0.0 else 0.0
        if m1 >= 0.0:
            return base + parallel
        w1 = centroidal_w1("Edge", c1, c2, 2.0 * d, axis=0)
        return max(1.0 + k_of(c1 / c2) * u1 / w1 * abs(m1) / load + parallel, base + parallel)
    if m1 >= 0.0 and m2 >= 0.0:
        return base
    terms = 0.0
    for axis, (a, b, m) in enumerate(((c1, c2, m1), (c2, c1, m2))):
        terms += k_of(a / b) * u1 / centroidal_w1("Corner", c1, c2, 2.0 * d, axis=axis) * max(-m, 0.0) / load
    return max(1.0 + terms, base)


def missing_punching(member, effects):
    """🚨️ The punching row of a member whose column load and punching data do not belong together: a failure for a load without data, an unverified basis for data without a load, for a flat slab without both and for a load on another member kind."""
    flat, spec, loaded = member["kind"] == "FlatSlab", bool(member.get("punching")), any(e.punch != 0.0 for e in effects)
    if (flat and spec and loaded) or not (flat or loaded):
        return []
    failed = flat and loaded
    return [(f"en1992.6.4.punching.{member['id']}", 0.0, {"status": "fail" if failed else "unverifiedBasis"})]


def idle_actions(actions, reads, record=False):
    """🫥 The ids of the actions that enter the combinations with 0 in every value that `reads` names and hold no value it leaves unread; `record` keeps unread loads as a mere record."""
    values = ("gKLine", "qKLine", "pointForce", "mK", "nK", "vK", "tK", "vKPunch")
    return [a["id"] for a in actions if not any(a[k] for k in values if reads(a, k) or not record)]


def member_reads(member, a, key):
    """🙈 Whether the combinations read a value of an action: internal forces of external actions and finite element results, the line load of its kind and the point load of derived actions, N, T and the punching force always."""
    external = member["useFem"] or a["source"] == "External"
    line = "gKLine" if a["kind"] in ("Permanent", "Prestress") else "qKLine"
    return key in ("nK", "tK", "vKPunch") or (key in ("mK", "vK") if external else key in (line, "pointForce"))


LENGTH_REACH, COUNT_REACH = 1000.0, {"longitudinal": 1000, "studRows": 100, "legs": 100}
FIRE_SIDES = (0.02, 2.5)


def reach_rows(owner, base, lengths, tables):
    """📏️ The open rows of the lengths, coordinates and counts beyond the reach of the model of the program, one per number under its field name; they replace every other row of their owner."""
    found = [(field, base) for field in lengths if abs(owner.get(field) or 0.0) > LENGTH_REACH]
    for table, fields in tables.items():
        rows = owner.get(table) or []
        for row, path in [(rows, f"{base}.{table}")] if isinstance(rows, dict) else [(x, f"{base}.{table}.{x['id']}") for x in rows]:
            found += [(field, path) for field in fields if abs(row.get(field) or 0.0) > LENGTH_REACH]
            found += [("count", path)] if (row.get("count") or 0) > COUNT_REACH.get(table, math.inf) else []
            found += [("legs", path)] if (row.get("legs") or 0) > COUNT_REACH["legs"] else []
    return [(f"en1992.input.{field}.{path}", 0.0, {"status": "unverifiedBasis"}) for field, path in found]


MEMBER_LENGTHS = ("width", "height", "effectiveDepth", "cover", "span", "bucklingLength", "liquidSRMax", "bearingWidth")
MEMBER_TABLES = {"longitudinal": ("diameter", "aggregateSize", "anchorageLength", "lapLength"), "bars": ("diameter", "length", "y", "z"), "studRows": ("spacingFirst", "spacingRadial", "diameter"), "openings": ("width", "depth", "x", "y"), "sectionPoints": ("y", "z"), "tendonPoints": ("x", "y", "z"), "stirrups": ("diameter", "spacing"), "punching": ("columnWidth", "columnDepth"), "prestress": ("eccentricity",), "fire": ("axisDistance",)}


def fire_range_rows(member):
    """🔥️ The open row of a section with a side below, or a side between heated faces above, what the fire field of the program resolves."""
    if not member.get("fire") or not member["longitudinal"]:
        return []
    ring = [(p["y"], p["z"]) for p in member.get("sectionPoints") or []]
    width, height = [max(v) - min(v) for v in zip(*ring)] if len(ring) >= 3 else (member["width"], member["height"])
    kind = member["kind"]
    across, along = (True, True) if kind == "Column" else (False, True) if kind in ("Slab", "FlatSlab") else (True, False) if kind in ("Wall", "LiquidRetaining") else (True, True)
    inside = min(width, height) >= FIRE_SIDES[0] and all(side <= FIRE_SIDES[1] for side, heated in ((width, across), (height, along)) if heated)
    return [] if inside else [(f"en1992.1-2.range.{member['id']}", 0.0, {"status": "unverifiedBasis"})]


def missing_load_rows(member):
    """🫙 The rows of missing loads and of a missing span: no action value at all, an action with only zeros, and a member with loads, a tendon profile or a span-to-depth limit but without a span."""
    mid, open_row, actions = member["id"], (0.0, {"status": "unverifiedBasis"}), member["actions"]
    fem, udl = member["useFem"], member.get("udl") or 0.0
    idle = idle_actions(actions, lambda a, k: member_reads(member, a, k), record=fem)
    rows = [(f"en1992.5.1.no-load.{mid}", *open_row)] if len(idle) == len(actions) and (fem or not udl) else [(f"en1992.5.1.unread-action.{mid}.{i}", *open_row) for i in idle]
    loaded = not fem and (udl or any(a["source"] != "External" and (a["gKLine"] or a["qKLine"] or a["pointForce"]) for a in actions))
    profile = member.get("prestress") and len(member.get("tendonPoints") or []) > 1
    if member["span"] <= 0 and (loaded or profile or member["kind"] in ("Beam", "Slab", "FlatSlab")):
        rows.append((f"en1992.5.3.span.{mid}", 0.0, {"status": "fail" if loaded else "unverifiedBasis"}))
    return rows


def entered_data_rows(member):
    """🚨️ The rows of data that are not entered: no prestressing force, no fire requirement (not applicable), a fire rating without bars, external internal forces of a kind whose deflection needs the loads (7.4.3) and a tendon force without losses (5.10.6)."""
    mid, open_row, ps = member["id"], (0.0, {"status": "unverifiedBasis"}), member.get("prestress")
    external = member["useFem"] or any(a["source"] == "External" for a in member["actions"])
    rows = [(f"en1992.1-2.requirement.{mid}", 0.0, {"status": "notApplicable"})] if not member.get("fire") else [(f"en1992.1-2.requirement.{mid}", *open_row)] if not member["longitudinal"] else []
    rows += [(f"en1992.7.4.deflection.{mid}", *open_row)] if external and member["kind"] in ("RibbedSlab", "Bridge", "LiquidRetaining") else []
    rows += [(f"en1992.5.10.force.{mid}", *open_row)] if ps and ps["force"] <= 0 else []
    return rows + missing_load_rows(member) + ([(f"en1992.5.10.losses.{mid}", *open_row)] if ps and ps["force"] > 0 and ps["lossRatio"] <= 0 else [])


def punching_rows(doc, member, held, e):
    """🕳️ Punching utilisations of a flat slab (EN 1992-1-1 6.4.3, 6.4.4, 6.4.5): v_Ed = beta |V_Ed|/(u1 d) of one combination with the strengths of its situation over v_Rd,cs = 0.75 v_Rd,c + 1.5 d/s_r A_sw f_ywd,ef/(u1 d) with s_r the largest radial spacing of a stud row with two or more studs (0.75 d without) and A_sw the stud area of one perimeter (one stud of every row), u1 from shapely; the crushing limit 1.4 v_Rd,c at u1 in DE and 0.4 nu f_cd at the column in EN, where v_Rd,cs is at most 1.5 v_Rd,c (A1:2014); in DE the first stud row needs 2.5 times the area. Depth and ratio are those of the top steel over the column; without it or without stud rows a held limit stays open."""
    spec = member.get("punching")
    if member["kind"] != "FlatSlab" or not spec:
        return []
    wall_end = spec["columnPosition"] == "WallEnd"
    annex, p = doc["annex"], held.at(e)[0]
    grade = next(g for g in doc["concreteGrades"] if g["id"] == member["concreteGradeId"])
    reinf = next(g for g in doc["reinforcementGrades"] if g["id"] == member["reinforcementGradeId"])
    fck, fyd = grade["fCk"] / 1e6, reinf["fYk"] / 1e6 / p["gamma_s"]
    slab, topped = over_column(held, e)
    d_mm, position = slab.effective_depth(member["effectiveDepth"] * 1e3), column_position(spec)
    d = d_mm / 1e3
    openings = member.get("openings") or []
    u1 = effective_perimeter(position, spec["columnWidth"], spec["columnDepth"], 2.0 * d, d, openings)
    area = slab.tension_area() * 1e-6
    rho = min(area / (slab.web_width() / 1e3 * d), 0.02)
    if annex == "De":
        rho = min(rho, 0.5 * p["alpha_cc"] * fck / p["gamma_c"] / fyd)
    k = min(1.0 + math.sqrt(200.0 / d_mm), 2.0)
    vmin = float(np.interp(d_mm, [600.0, 800.0], [v / p["gamma_c"] for v in p["vmin"]]) if annex == "De" else p["vmin"][0]) * k**1.5 * math.sqrt(fck)
    c1, c2 = spec["columnWidth"], spec["columnDepth"]
    u0 = {"Interior": 2.0 * (c1 + c2), "Edge": min(c2 + 3.0 * d, c2 + 2.0 * c1), "Corner": min(3.0 * d, c1 + c2)}[position]
    crd = FACTORS.ndp("ndp.en1992.crd-c-punch", annex)
    if position == "Interior" and not wall_end and u0 / d < FACTORS.ndp("ndp.en1992.punch-small-u0.limit", annex):
        crd = max(crd * (FACTORS.ndp("ndp.en1992.punch-small-u0.slope", annex) * u0 / d + FACTORS.ndp("ndp.en1992.punch-small-u0.offset", annex)), FACTORS.ndp("ndp.en1992.punch-small-u0.floor", annex))
    v_rd_c = max(crd / p["gamma_c"] * k * (100.0 * rho * fck) ** (1.0 / 3.0), vmin) * 1e6
    valid = [r for r in member.get("studRows") or [] if r["count"] > 0 and r["diameter"] > 0]
    asw = sum(math.pi * (r["diameter"] / 2) ** 2 for r in valid) or spec["asw"]
    fywd_ef = min(250.0 + 0.25 * d_mm, fyd) * 1e6
    s_r = max([r["spacingRadial"] for r in valid if r["count"] > 1] or [0.0]) or 0.75 * d
    first_row, most = (2.5, FACTORS.ndp("ndp.en1992.punch-vrdmax-factor", annex)) if annex == "De" else (1.0, 1.5)
    v_rd_cs = min(0.75 * v_rd_c + 1.5 * (d / s_r) * asw / first_row * fywd_ef / (u1 * d), most * v_rd_c) if asw > 0 else v_rd_c
    u0 -= perimeter_line(position, c1, c2, 1e-9).length - effective_perimeter(position, c1, c2, 1e-9, d, openings) if openings else 0.0
    load = abs(e.punch)
    if wall_end:
        bounded = punching_ratios(member, annex, p, position, d, u0, u1, fck, load, 1.0, v_rd_c, v_rd_cs, valid, openings)
        failed = [(i, u) for i, u in bounded if u > 1.0 + 1e-9]
        row = f"en1992.6.4.punching.{member['id']}"
        return failed if any(i == row for i, _ in failed) else [(row, 0.0, {"status": "unverifiedBasis" if load else "notApplicable"})] + failed
    def settled(rows):
        studless = asw > 0 and not valid and rows and rows[0][1] * v_rd_cs > v_rd_c
        return [(i, u, {"status": "unverifiedBasis"}) if u <= 1.0 + 1e-9 and (not topped or (studless and ".punching." in i)) else (i, u, *extra) for i, u, *extra in rows]

    simplified, moments = spec["betaMethod"] == "Simplified", bool(spec["momentC1"] or spec["momentC2"])
    if simplified:
        beta = FACTORS.ndp(f"ndp.en1992.beta-{position.lower()}", annex)
    elif load <= 0.0 and (spec["momentC1"] or spec["momentC2"]):
        return []
    else:
        beta = beta_unbalanced(position, c1, c2, d, load, spec["momentC1"], spec["momentC2"])
    rows = punching_ratios(member, annex, p, position, d, u0, u1, fck, load, beta, v_rd_c, v_rd_cs, valid, openings)
    if not simplified and not moments and load > 0.0:
        return settled([(i, u, {"status": "unverifiedBasis"}) if u <= 1.0 + 1e-9 else (i, u) for i, u in rows])
    if not (simplified and moments and load > 0.0):
        return settled(rows)
    entered = beta_unbalanced(position, c1, c2, d, load, spec["momentC1"], spec["momentC2"])
    computed = punching_ratios(member, annex, p, position, d, u0, u1, fck, load, entered, v_rd_c, v_rd_cs, valid, openings)
    return settled([(i, u, {"status": "unverifiedBasis"}) if entered > beta and u <= 1.0 + 1e-9 < other else (i, u) for (i, u), (_, other) in zip(rows, computed)])


def punching_ratios(member, annex, p, position, d, u0, u1, fck, load, beta, v_rd_c, v_rd_cs, valid, openings):
    """🎯 The punching, crushing and outer-perimeter utilisations of one load increase factor β."""
    c1, c2 = member["punching"]["columnWidth"], member["punching"]["columnDepth"]
    v_ed = beta * load / (u1 * d)
    rows = [(f"en1992.6.4.punching.{member['id']}", v_ed / max(v_rd_cs, 1.0))]
    if annex == "De":
        rows.append((f"en1992.6.4.punching-max.{member['id']}", v_ed / max(FACTORS.ndp("ndp.en1992.punch-vrdmax-factor", annex) * v_rd_c, 1.0)))
    else:
        rows.append((f"en1992.6.4.punching-max.{member['id']}", beta * load / (u0 * d) / max(0.4 * 0.6 * (1.0 - fck / 250.0) * p["alpha_cc"] * fck / p["gamma_c"] * 1e6, 1.0)))
    if valid:
        u_out = beta * load / (max(v_rd_c, 1.0) * d)
        lo, hi = 0.0, 100.0
        for _ in range(60):
            mid = 0.5 * (lo + hi)
            lo, hi = (mid, hi) if effective_perimeter(position, c1, c2, mid, d, openings) < u_out else (lo, mid)
        a_out = 0.0 if u_out <= effective_perimeter(position, c1, c2, 0.0, d, openings) else 0.5 * (lo + hi)
        rows.append((f"en1992.6.4.uout.{member['id']}", a_out / (max(r["spacingFirst"] + (r["count"] - 1) * r["spacingRadial"] for r in valid) + FACTORS.ndp("ndp.en1992.punch-k-out", annex) * d)))
    return rows


def anchorage_rows(doc, member, fyk, p):
    """⚓ EN 1992-1-1 8.4 and 8.7 per longitudinal layer: f_bd = 2.25 eta_1 eta_2 f_ctd (8.2, f_ctd with the C60/75 cap, f_ctk,0.05 = 0.7 f_ctm), l_b,rqd = phi/4 sigma_sd/f_bd (8.3), l_bd = max(alpha_2 l_b,rqd, l_b,min) with l_b,min = max(0.3 l_b,rqd, 10 phi, 100 mm) and alpha_2 = 1 - 0.15 (c_d - phi)/phi in [0.7, 1] (Table 8.2), l_0 = max(alpha_2 alpha_6 l_b,rqd, 0.3 alpha_6 l_b,rqd, 15 phi, 200 mm) with alpha_6 = sqrt(rho_1/25) in [1, 1.5] (8.10, Table 8.3), in DE 1.2 to 2.0 of Table 8.3DE, 1 without a lapped bar; the utilisation is the required over the provided length, a passing row stays `unverifiedBasis` (the registry rows b-01.1 and b-04.1 carry no value)."""
    grade = next(g for g in doc["concreteGrades"] if g["id"] == member["concreteGradeId"])
    annex = doc["annex"].lower()
    fck = grade["fCk"] / 1e6
    f_ctd = FACTORS.ndp("ndp.en1992.m-01.alpha-ct", annex) * FCTK_5_TABLE_3_1.get(int(round(min(fck, 60.0))), 0.7 * concrete(min(fck, 60.0))["fctm"]) / p["gamma_c"]
    sigma_sd = fyk / p["gamma_s"]
    rows = []
    for layer in member["longitudinal"]:
        phi, cover = layer["diameter"], member["cover"]
        eta1 = 0.7 if layer["bondCondition"] == "Poor" else 1.0
        eta2 = 1.0 if phi * 1000 <= 32 else (132 - phi * 1000) / 100
        f_bd = FACTORS.ndp("ndp.en1992.fbd-eta", annex) * eta1 * eta2 * f_ctd
        l_rqd = phi / 4 * sigma_sd / f_bd
        spacing = (member["width"] - 2 * cover - phi) / (layer["count"] - 1) if layer["count"] > 1 else math.inf
        c_d = max(min((spacing - phi) / 2, cover), phi)
        alpha2 = min(max(1 - 0.15 * (c_d - phi) / phi, 0.7), 1.0)
        l_bd = max(alpha2 * l_rqd, 0.3 * l_rqd, 10 * phi, 0.1)
        share = min(max(layer["lapShare"], 0.0), 1.0)
        alpha6 = min(max(math.sqrt(100 * share / 25), 1.0), 1.5) if annex == "en" or share == 0.0 else ((1.2, 1.4), (1.4, 2.0))[phi >= 0.016 - 1e-12][share > 1 / 3]
        l_0 = max(alpha2 * alpha6 * l_rqd, 0.3 * alpha6 * l_rqd, 15 * phi, 0.2)
        for key, required, provided in (("anchorage", l_bd, layer["anchorageLength"]), ("lap", l_0, layer["lapLength"])):
            u = min(required / provided, 1e6) if provided > 0 else 1e6
            open_row = u <= 1 + 1e-9 and layer["count"] <= 0
            rows.append((f"en1992.8.{4 if key == 'anchorage' else 7}.{key}.{member['id']}.{layer['id']}", u, *([{"status": "unverifiedBasis"}] if open_row else [])))
    return rows


def bar_length_rows(member):
    """📏️ The placed bars with an entered length: a bar as long as the member between its covers passes, a shorter one stays open (no moment line for 9.2.1.3), and one below twice max(10 phi, 100 mm) (8.4.4) fails; the bar with the largest utilisation reports, a short one before one that runs through."""
    whole = member["span"] - 2.0 * member["cover"]
    bars = [(b["length"], 2.0 * max(10.0 * b["diameter"], 0.1)) for b in member.get("bars") or [] if b["length"] > 0.0]
    short = [(length, min(need, whole) if whole > 0.0 else need) for length, need in bars if whole <= 0.0 or length < whole - 1e-6]
    if not bars:
        return []
    u = max(need / length for length, need in short) if short else whole / min(length for length, _ in bars)
    return [(f"en1992.8.4.bar-length.{member['id']}", u, {"status": "pass" if not short else "fail" if u > 1.0 + 1e-9 else "unverifiedBasis"})]


def torsion_and_truss_rows(member, held, combos):
    """🌀🕸️ The torsion rows, each the worst over the combinations with torsion, every one with its own shear, strut inclination, bending ratio and strengths, and the strut-and-tie rows, each the worse of the largest |V_Ed| of the ultimate and of the accidental combinations."""
    fck, fyk = held.fck, held.fyk

    def torsion(e):
        p, sec = held.at(e)
        middle = 0.5 * (sec.zmax + sec.zmin)
        below, above = sum(a for _, z, a in sec.bars if z <= middle), sum(a for _, z, a in sec.bars if z > middle)
        return FAMILIES.torsion_rows(member, p, fck, fyk, sec.web_width(), sec.effective_depth(member["effectiveDepth"] * 1e3), below, above, e.t, e.v, flexure_ratio(held, e), shear_of(member, held, e)[1], member.get("stirrups"))

    def truss(accidental, effects):
        rows = FAMILIES.strut_and_tie_rows(member, held.strengths[accidental], fck, fyk, max(abs(e.v) for e in effects), held.section.tension_area(), held.section.effective_depth(member["effectiveDepth"] * 1e3))
        return [(r["id"], r["utilization"], {k: v for k, v in r.items() if k not in ("id", "utilization")}) for r in rows]

    trusses = worst_rows(truss(accidental, effects) for accidental, effects in ((False, combos["uls"]), (True, combos["accidental"])) if effects)
    return worst_rows(torsion(e) for e in combos["design"] if e.t != 0.0) + [(i, u) if not extra else (i, u, extra) for i, u, extra in trusses]


def bridge_and_liquid_rows(doc, member, reinf, held, combos):
    """🌉💧 EN 1992-2 6.8.4 bridge reinforcement fatigue (delta sigma_s over the Table 6.3N straight-bar range 162.5 MPa at N* = 10^7 divided by gamma_s,fat) and EN 1992-3 7.3 liquid-retaining crack width (w_k = s_r,max (eps_sm - eps_cm) of Eq. 7.9 with k_t = 0.4 and alpha_e = E_s / E_cm of the member's concrete) over the Table 7.105 limit, 0.2 mm up to h_D/h = 5 falling linearly to 0.05 mm at 35."""
    annex, rows = doc["annex"], []
    if member.get("bridgeDeltaSigmaS", 0.0) > 0.0:
        limit = FACTORS.ndp("ndp.en1992.fatigue-straight", annex) * 1e6 / FACTORS.ndp("ndp.en1992.gamma-s-fat", annex)
        rows.append((f"en1992-2.6.8.{member['id']}", member["bridgeDeltaSigmaS"] / limit))
    elif member["kind"] == "Bridge":
        rows.append((f"en1992-2.6.8.{member['id']}", 0.0, {"status": "unverifiedBasis"}))
    tightness = member.get("tightness")
    unentered = any(member[field] <= 0.0 for field in ("liquidSigmaS", "liquidSRMax", "liquidRhoPEff", "hdOverH"))
    limit, derived = math.inf, 0.0
    if tightness in ("Tc1", "Tc2") and member["hdOverH"] > 0.0:
        limit = float(np.interp(member["hdOverH"], [5.0, 35.0], [FACTORS.ndp("ndp.en1992.tightness-wk-high", annex), FACTORS.ndp("ndp.en1992.tightness-wk-low", annex)])) / 1000.0
        widths = [crack_width(member, held.at(e)[1], concrete(held.fck), reinf["eS"] / 1e6, e, combos["char"], annex) for e in combos["qp"]]
        derived = max(widths) / 1000.0 if widths and all(map(math.isfinite, widths)) else 0.0
    if (tightness is None and member["kind"] == "LiquidRetaining") or (tightness in ("Tc1", "Tc2") and unentered and derived <= limit):
        rows.append((f"en1992-3.crack.{member['id']}", 0.0, {"status": "unverifiedBasis"}))
    elif tightness in ("Tc1", "Tc2"):
        grade = next(g for g in doc["concreteGrades"] if g["id"] == member["concreteGradeId"])
        ecm = concrete(grade["fCk"] / 1e6)["ecm"] * 1e6
        es, rho, sigma = reinf["eS"], max(member["liquidRhoPEff"], 1e-4), member["liquidSigmaS"]
        strain = max((sigma - 0.4 * member["liquidFCtEff"] / rho * (1 + es / ecm * rho)) / es, 0.6 * sigma / es)
        rows.append((f"en1992-3.crack.{member['id']}", max(member["liquidSRMax"] * strain, derived) / limit))
    return rows


FROM_LOADS = ("en1992.6.1.", "en1992.6.2.", "en1992.6.3.", "en1992.6.5.", "en1992.7.2.", "en1992.7.3.", "en1992.7.4.deflection.", "en1992-3.crack.")


def end_span_assumption(member, rows):
    """🧷 A held limit of a continuous member stays open where its effects are derived from loads: they are those of an end span with an equal neighbour under full load, a load on this span only has a larger span moment."""
    loaded = not member["useFem"] and (member["udl"] or any(a["source"] != "External" and (a["gKLine"] or a["qKLine"] or a["pointForce"]) for a in member["actions"]))
    if member["support"] != "Continuous" or not loaded:
        return rows
    held = lambda row: row[0].startswith(FROM_LOADS) and row[1] <= 1.0 + 1e-9 and not (len(row) > 2 and row[2].get("status") in ("fail", "notApplicable"))
    return [(row[0], row[1], {"status": "unverifiedBasis"}) if held(row) else row for row in rows]


def member_checks(doc, member):
    """🏛️ Every check the oracle recomputes for one member, plus the bridge fatigue and liquid-retaining rows."""
    beyond = reach_rows(member, member["id"], MEMBER_LENGTHS, MEMBER_TABLES)
    if beyond:
        return beyond
    p = NDP[doc["annex"].lower()]
    grade = next((g for g in doc["concreteGrades"] if g["id"] == member["concreteGradeId"]), None)
    reinf = next((g for g in doc["reinforcementGrades"] if g["id"] == member["reinforcementGradeId"]), None)
    if grade is None or reinf is None:
        return []
    fck, fyk, es = grade["fCk"] / 1e6, reinf["fYk"] / 1e6, reinf["eS"] / 1e6
    c = concrete(fck)
    sec = build_section(member, c, reinf, p["alpha_cc"] * fck / p["gamma_c"], fyk / p["gamma_s"])
    sec.tendon = member_tendon(doc, member, sec)
    held, combos = Held(sec, p, fck, fyk), combinations(member, doc["annex"], doc["reliabilityClass"])
    out = flexure_and_shear(member, held, combos)
    bent = [held.face(False, side)[1] for side in sorted({hogs(e) for e in combos["uls"]})]
    out += worst_rows(reinforcement_limits(member, s, c, fyk, doc["annex"], max(max(-e.n, 0.0) for e in combos["uls"])) for s in bent)
    if sec.bars:
        out += crack_and_deflection(member, p, held, c, es, combos, fck) + elastic_stresses(member, held, c, combos, fck, fyk) + slenderness_row(member, held, c, es, combos, doc["annex"])
    punched = missing_punching(member, combos["design"]) or worst_rows(punching_rows(doc, member, held, governing(effects, lambda e: abs(e.punch))) for effects in (combos["uls"], combos["accidental"]) if effects)
    return end_span_assumption(member, out + entered_data_rows(member) + fire_range_rows(member) + FAMILIES.fire_rows(member, sec, any(e.n < 0.0 for key in ("freq", "qp") for e in combos[key])) + torsion_and_truss_rows(member, held, combos) + anchorage_rows(doc, member, fyk, p) + bar_length_rows(member) + punched + stud_layout_row(member, punching_depth(member, held, combos)) + span_to_depth(member, p, held, combos, fck) + prestress_row(doc, member, sec, fck) + decompression_row(doc, member, sec, combos) + bridge_and_liquid_rows(doc, member, reinf, held, combos))


def anchor_effects(anchor, fac):
    """⚓ The combinations of an anchor in N by situation as (N, V): line and point sources add to N_k, M_k acts as a force couple over h_ef, the magnitudes of T_k over c1 and of the punching shear add to V_k in its direction."""

    def effect(a):
        n = a["nK"] + (abs(a["gKLine"]) + abs(a["qKLine"]) if a["source"] == "Udl" else abs(a["pointForce"]) if a["source"] == "Point" else 0.0)
        n += abs(a["mK"]) / anchor["hEf"] if anchor["hEf"] > 0 else 0.0
        extra = (abs(a["tK"]) / anchor["c1"] if anchor["c1"] > 0 else 0.0) + abs(a["vKPunch"])
        return np.array([0.0, n, a["vK"] + math.copysign(extra, a["vK"]), 0.0, 0.0, 0.0, 0.0])

    return {key: [(float(e[1]), float(e[2])) for e in effects] for key, effects in combined(*sorted_actions(anchor["actions"], effect), fac).items()}


def anchor_checks(doc, anchor):
    """⚓ The EN 1992-4 anchor utilisations (N, mm, MPa through the Python twin of the mechanics fastening kernel): steel tension, its quasi-permanent force as information without a limit, concrete cone, pull-out (k2 A_h f_ck), splitting (min of cone and pull-out times 0.5 + 0.5 min(c1, c_cr)/c_cr), side-face blow-out 8.7 c1 sqrt(A_h) sqrt(f_ck) for c1 up to 0.5 h_ef, pry-out (k8 N_Rd,c), edge breakout with the member thickness 2 h_ef, steel shear, and the tension-shear interactions (concrete over the smaller tension and shear resistances, steel, each with the exponent of its registry row). Tension checks take the largest N_Ed, shear checks the largest |V_Ed|, the interaction the worst coincident pair of all ultimate and accidental combinations; the concrete modes take gamma_Mc of the situation, steel the persistent gamma_Ms (safe side)."""
    annex, aid = doc["annex"], anchor["id"]
    beyond = reach_rows(anchor, aid, ("hEf", "c1", "headDiameter", "d"), {})
    if beyond:
        return beyond
    idle = idle_actions(anchor["actions"], lambda a, k: k not in ("gKLine", "qKLine", "pointForce") or a["source"] == ("Point" if k == "pointForce" else "Udl"))
    if len(idle) == len(anchor["actions"]):
        return [(f"en1992-4.no-load.{aid}", 0.0, {"status": "unverifiedBasis"})]
    levers = [(f"en1992-4.lever-{field}.{aid}", 0.0, {"status": "fail"}) for field, load in (("hEf", "mK"), ("c1", "tK")) if anchor[field] <= 0 and any(a[load] for a in anchor["actions"])]
    if levers:
        return levers
    fac = FACTORS.ActionFactors(annex, reliability_class=int(str(doc["reliabilityClass"])[-1]))
    effects = anchor_effects(anchor, fac)
    pairs = [(max(n, 0.0), abs(v), key) for key, situation in (("persistent", "uls"), ("accidental", "accidental")) for n, v in effects[situation]]
    n_ed, v_ed = max(n for n, _, _ in pairs), max(v for _, v, _ in pairs)
    ndp = lambda key: FACTORS.ndp(key, annex)
    g_mc = {key: ndp(f"ndp.en1992.m-01.gamma-c-{key}") * ndp("ndp.en1992.gamma-inst") for key in ("persistent", "accidental")}
    f_ck, hef, c1, d = anchor["fCk"] / 1e6, anchor["hEf"] * 1e3, anchor["c1"] * 1e3, anchor["d"] * 1e3
    f_uk, f_yk, a_s = anchor["fUk"] / 1e6, anchor["fYk"] / 1e6, anchor["aS"] * 1e6
    cracked = anchor["cracked"]
    steel = KERNEL.steel({"a_s": a_s, "f_uk": f_uk, "f_yk": f_yk})
    n_rd_s, v_rd_s = steel["n_rk_s"] / max(1.2 * f_uk / f_yk, 1.4), 0.5 * a_s * f_uk / steel["gamma_v"]
    ratio = lambda ed, rd: ed / max(rd, 1.0)
    out = [(f"en1992-4.unread-action.{aid}.{i}", 0.0, {"status": "unverifiedBasis"}) for i in idle]
    out += [(f"en1992-4.steel.{aid}", ratio(n_ed, n_rd_s)), (f"en1992-4.steel.sls.{aid}", 0.0, {"status": "info"})]
    cone = KERNEL.cone({"h_ef": hef, "c1": c1, "k1": ndp("ndp.en1992.cone-k-cast-cracked" if cracked else "ndp.en1992.cone-k-cast-uncracked"), "f_ck": f_ck, "anchors": [(0.0, 0.0)], "e_nx": 0.0, "e_ny": 0.0})["n_rk_c"]
    head = anchor["headDiameter"] * 1e3 if anchor["headDiameter"] > anchor["d"] else 2.0 * d
    pull = KERNEL.pullout({"k2": ndp("ndp.en1992.pullout-k2-cracked" if cracked else "ndp.en1992.pullout-k2-uncracked"), "d_h": head, "d": d, "f_ck": f_ck})["n_rk_p"]
    c_cr = 1.5 * hef
    split = min(cone, pull) * (min(c1, c_cr) / c_cr * 0.5 + 0.5)
    blow = 8.7 * c1 * math.sqrt(math.pi / 4 * (head**2 - d**2)) * math.sqrt(f_ck) if 0 < c1 <= 0.5 * hef else math.inf
    pry = KERNEL.pryout({"h_ef": hef, "n_rk_c": cone})["v_rk_cp"]
    edge = KERNEL.edge({"c1": c1 if c1 > 0 else 1.0, "d_nom": d, "h_ef": hef, "k9": 1.7 if cracked else 2.4, "f_ck": f_ck, "h": 2.0 * hef})["v_rk_c"]
    out += [(f"en1992-4.{mode}.{aid}", max(ratio(n, rk / g_mc[key]) for n, _, key in pairs)) for mode, rk in (("cone", cone), ("pullout", pull), ("splitting", split)) + ((("blowout", blow),) if blow < math.inf else ())]
    if anchor["headDiameter"] <= anchor["d"]:
        out = [(i, u, {"status": "unverifiedBasis"}) if ".pullout." in i and u <= 1.0 + 1e-9 else (i, u, *extra) for i, u, *extra in out]
    out += [(f"en1992-4.{mode}.{aid}", max(ratio(v, rk / g_mc[key]) for _, v, key in pairs)) for mode, rk in (("pryout", pry), ("edge", edge))]
    out.append((f"en1992-4.steel-shear.{aid}", ratio(v_ed, v_rd_s)))
    term = lambda ed, rd, p: (ed / rd) ** p if rd > 0 else 0.0
    concrete_pair = lambda n, v, key: term(n, min(cone, pull, split, blow) / g_mc[key], ndp("ndp.en1992.anchor-interaction-concrete")) + term(v, min(edge, pry) / g_mc[key], ndp("ndp.en1992.anchor-interaction-concrete"))
    out.append((f"en1992-4.interaction.{aid}", max(max(concrete_pair(n, v, key), term(n, n_rd_s, ndp("ndp.en1992.anchor-interaction-steel")) + term(v, v_rd_s, ndp("ndp.en1992.anchor-interaction-steel"))) for n, v, key in pairs)))
    if c1 <= 0:
        needed, bound = (f"en1992-4.edge.{aid}", f"en1992-4.interaction.{aid}"), tuple(f"en1992-4.{mode}.{aid}" for mode in ("cone", "splitting", "pryout"))
        out = [row for row in out if row[0] not in needed and (row[0] not in bound or row[1] > 1.0)] + [(f"en1992-4.edge-distance.{aid}", 0.0, {"status": "unverifiedBasis"})]
    return out


CITES = (
    (".6.1.flexure.acc.", ("ndp.en1992.m-01.alpha-cc-accidental", "ndp.en1992.m-01.gamma-c-accidental")),
    (".6.1.flexure.", ("ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.alpha-ct", "ndp.en1992.m-01.gamma-c-persistent")),
    (".5.8.slender.", ("ndp.en1992.a-09.1", "ndp.en1992.gamma-s", "ndp.en1992.min-eccentricity")),
    (".7.2.creep.", ("ndp.en1992.sl-02.1",)),
    (".6.2.shear.", ("ndp.en1992.v-01.1", "ndp.en1992.v-02.1", "ndp.en1992.v-03.1", "ndp.en1992.v-03.2", "ndp.en1992.e-03.1")),
    (".6.4.punching-max.", ("ndp.en1992.p-03.3", "ndp.en1992.p-04.1", "ndp.en1992.p-05.1")),
    (".6.4.uout.", ("ndp.en1992.punch-k-out", "ndp.en1992.p-04.1")),
    (".6.4.punching.", ("ndp.en1992.p-03.1", "ndp.en1992.p-03.2", "ndp.en1992.p-03.3", "ndp.en1992.p-04.1")),
    (".9.4.3.studs.", ("ndp.en1992.p-04.1",)),
    (".7.3.crack.", ("ndp.en1992.sl-06.1",)),
    (".7.4.ld.", ("ndp.en1992.sl-07.1", "ndp.en1992.defl-limit-qp")),
    (".7.4.deflection.", ("ndp.en1992.defl-limit-qp", "ndp.en1992.sigma-s-char")),
    (".7.2.sigma-s.", ("ndp.en1992.sl-02.1",)),
    (".7.2.sigma-c.", ("ndp.en1992.sl-02.1", "ndp.en1992.sigma-c-qp")),
    (".5.10.prestress.", ("ndp.en1992.pr-01.1", "ndp.en1992.pr-05.1", "ndp.en1992.sl-02.1", "ndp.en1992.prestress-sigma-c-transfer")),
    (".9.minas.", ("ndp.en1992.asmin-tensile-factor", "ndp.en1992.asmin-floor", "ndp.en1992.col-asmin-floor", "ndp.en1992.wall-asvmin-share")),
    (".9.maxas.", ("ndp.en1992.asmax-share", "ndp.en1992.col-asmax-share", "ndp.en1992.wall-asvmax-share")),
    ("en1992-4.interaction.", ("ndp.en1992.anchor-interaction-concrete", "ndp.en1992.anchor-interaction-steel", "ndp.en1992.gamma-s")),
    (".5.10.decompression.", ("ndp.en1992.pr-05.1", "ndp.en1992.sl-02.1")),
    (".8.4.anchorage.", ("ndp.en1992.b-01.1",)),
    (".8.7.lap.", ("ndp.en1992.b-04.1",)),
    ("en1992-4.", ("ndp.en1992.gamma-s",)),
    ("en1992-2.6.8.", ("ndp.en1992.f-03.1",)),
    ("en1992-3.crack.", ("ndp.en1992.lq-01.1",)),
)


def cited(row_id):
    """🔖 The registry rows the Rust check of `row_id` cites (its `ndps` list plus the values it reads); empty for the strut-and-tie tie. The bridge concrete stress has no row here."""
    return next((ids for key, ids in CITES if key in row_id), ())


def evaluate(doc):
    """🚦️ The check rows of every member of a snapshot, with the status rule: a held limit is `unverifiedBasis` when it cites an unverified registry row or none at all, a failure stays a failure."""
    outcome = lambda i, u: {"status": "fail" if u > 1.0 + 1e-9 else "unverifiedBasis"} if not cited(i) or any(c not in FAMILIES._VERIFIED for c in cited(i)) else {}
    return {"checks": [{"id": i, "utilization": u, **outcome(i, u), **(extra[0] if extra else {})} for member in doc["members"] for i, u, *extra in member_checks(doc, member)] + [{"id": i, "utilization": u, **outcome(i, u), **(extra[0] if extra else {})} for anchor in doc.get("anchors", []) for i, u, *extra in anchor_checks(doc, anchor)]}


def _concreteproperties_section(ecm, width, height, bars, fck):
    from concreteproperties import Concrete, ConcreteLinear, ConcreteSection, EurocodeParabolicUltimate, SteelBar, SteelElasticPlastic, add_bar
    from sectionproperties.pre.library import rectangular_section

    concrete = Concrete(name="c", density=2.4e-6, stress_strain_profile=ConcreteLinear(elastic_modulus=ecm), colour="lightgrey", ultimate_stress_strain_profile=EurocodeParabolicUltimate(compressive_strength=0.85 * fck / 1.5, compressive_strain=0.002, ultimate_strain=0.0035, n=2.0), flexural_tensile_strength=3.2)
    steel = SteelBar(name="s", density=7.85e-6, stress_strain_profile=SteelElasticPlastic(yield_strength=500.0 / 1.15, elastic_modulus=200000.0, fracture_strain=0.05), colour="grey")
    geometry = rectangular_section(d=height, b=width, material=concrete)
    for y, z, area in bars:
        geometry = add_bar(geometry, area=area, material=steel, x=y + width / 2, y=z)
    from sectionproperties.pre import CompoundGeometry

    return ConcreteSection(geometry if bars else CompoundGeometry([geometry]))


def concreteproperties_stress(fck, ecm, width, height, bars, moment, normal_comp, es):
    """📚 The cracked steel and concrete stress of concreteproperties (MPa, tension positive for the steel) for bars given as (y, z from the bottom, area)."""
    section = _concreteproperties_section(ecm, width, height, bars, fck)
    cracked = section.calculate_cracked_properties(theta=0)
    stress = section.calculate_cracked_stress(cracked_results=cracked, n=-normal_comp, m=moment)
    return {"sigma_s": -min(float(v) for v in stress.lumped_reinforcement_stresses), "sigma_c": max(float(v.max()) for v in stress.concrete_stresses)}


def concreteproperties_uncracked_fibres(fck, ecm, width, height, normal, moment):
    """📚 The least and the greatest fibre stress (MPa, compression positive) of the uncracked section under a normal force (compression negative) and a moment (N mm, positive compresses the bottom), by concreteproperties."""
    section = _concreteproperties_section(ecm, width, height, [], fck)
    stress = section.calculate_uncracked_stress(n=normal, m_x=moment)
    return -float(max(v.max() for v in stress.concrete_stresses)), -float(min(v.min() for v in stress.concrete_stresses))


def concreteproperties_uncracked(fck, ecm, width, height, normal, moment):
    """📚 The extreme compressive concrete stress (MPa) of the uncracked section under a normal force (compression negative) and a moment, by concreteproperties."""
    return concreteproperties_uncracked_fibres(fck, ecm, width, height, normal, moment)[1]


def combination_vectors_check():
    """🧮️ The shared vectors of EN 1990 through [`combined`]: every extreme, interaction and utilisation of the situations that EN 1992 has; returns how many values were compared."""
    root = next(parent / "📇️registry" for parent in Path(__file__).resolve().parents if (parent / "📇️registry" / "🧮️combination-vectors").exists())
    document, compared = json.loads((root / "🧮️combination-vectors" / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf8")), 0
    fac, given = FACTORS.ActionFactors("En", reliability_class=2), document["factors"]["fundamental"]
    assert (fac.gamma_g_sup(), fac.gamma_g_inf(), fac.gamma_q()) == (given["permanentSup"], given["permanentInf"], given["variable"])
    names = {"fundamental": "uls", "accidental": "accidental", "characteristic": "char", "frequent": "freq", "quasiPermanent": "qp"}
    for case in document["cases"]:
        share = lambda load: np.array([e["characteristic"][load["id"]] for e in case["effects"]] + [0.0] * (7 - len(case["effects"])))
        of = lambda role: [load for load in case["loads"] if load["class"] == role]
        permanents = [sum(share(load) for load in of("permanent") if load["source"] == source) for source in dict.fromkeys(load["source"] for load in of("permanent"))]
        variable = [({"kind": "Imposed", "category": load["source"], "psi": load["psi"]}, share(load)) for load in of("variable")]
        found = combined(permanents, np.zeros(7), variable, [share(load) for load in of("accidental")], fac, lambda a: a["psi"])
        for expected in case["situations"]:
            if expected["situation"] not in names:
                continue
            values = np.array(found[names[expected["situation"]]])
            weights = lambda interaction: np.array([interaction["weights"].get(e["id"], 0.0) for e in case["effects"]] + [0.0] * (7 - len(case["effects"])))
            pairs = [(extreme(values[:, k]), expected["effects"][e["id"]][side]["value"]) for k, e in enumerate(case["effects"]) for side, extreme in (("max", max), ("min", min))]
            pairs += [(max(values @ weights(i)), expected["interactions"][i["id"]]["value"]) for i in case["interactions"]]
            order = [e["id"] for e in case["effects"]]
            pairs += [(max(v / expected["resistances"][e]["positive"] if v > 0.0 else -v / expected["resistances"][e]["negative"] for v in values[:, order.index(e)]), u) for e, u in expected["utilisations"].items()]
            assert all(abs(ours - hand) <= 1e-9 * max(abs(hand), 1.0) for ours, hand in pairs), (case["id"], expected["situation"], pairs)
            compared += len(pairs)
    lone = lambda value: np.array([value] + [0.0] * 6)
    office = lambda value: ({"kind": "Imposed", "category": "Office"}, lone(value))
    moments = [e[0] for e in combined([lone(45.0), lone(-15.0)], np.zeros(7), [office(27.0)], [], fac)["uls"]]
    assert abs(max(moments) - (1.35 * 45.0 - 15.0 + 1.5 * 27.0)) < 1e-9 and abs(min(moments) - (45.0 - 1.35 * 15.0)) < 1e-9, "two permanent sources: only the relieving one takes gamma_G,inf"
    assert abs(max(e[0] for e in combined([], np.zeros(7), [office(20.0), office(10.0)], [], fac)["uls"]) - 1.5 * 30.0) < 1e-9, "two rows of one imposed category lead together"
    return compared


def names_check():
    """🏷️ Every committed `-pass` document has no failing row and every `-fail` document at least one."""
    root = Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"
    failing = {}
    for path in sorted(root.glob("*/🔣️.json")):
        if path.parent.name.endswith(("-pass", "-fail")):
            rows = evaluate(json.loads(path.read_text(encoding="utf8")))["checks"]
            failing[path.parent.name] = [r["id"] for r in rows if (r.get("status") or ("fail" if r["utilization"] > 1.0 + 1e-9 else "pass")) == "fail"]
    broken = {name: ids for name, ids in failing.items() if bool(ids) != name.endswith("-fail")}
    assert failing and not broken, broken
    return len(failing)


def self_check():
    """🧪 The shared combination vectors, V_Rd,c, the creep coefficient and M_Rd of a tank wall section against structuralcodes."""
    from structuralcodes.codes import ec2_2004 as ec2

    triangle = Section(Polygon([(0, 0), (300, 0), (150, 600)]), [(150, 50, 1000)], concrete(35.0), 20.0, 435.0, 200000.0, 1.08, 50.0)
    limits = dict(reinforcement_limits({"id": "triangle", "effectiveDepth": 0.5}, triangle, {"fctm": 3.2}, 500.0))
    assert abs(limits["en1992.9.minas.triangle"] - 0.26 * 3.2 / 500.0 * 250.0 * 550.0 / 1000.0) < 1e-12
    assert abs(limits["en1992.9.maxas.triangle"] - 1000.0 / (0.04 * 90000.0)) < 1e-12
    square = Section(Polygon([(0, 0), (300, 0), (300, 300), (0, 300)]), [(40, 40, 400), (260, 40, 400), (40, 260, 400), (260, 260, 400)], concrete(35.0), 20.0, 435.0, 200000.0, 1.08, 50.0)
    of = lambda kind, annex, n: [u for _, u in reinforcement_limits({"id": "square", "kind": kind, "effectiveDepth": 0.26}, square, {"fctm": 3.2}, 500.0, annex, n)]
    expected = {("Column", "De", 2.0e6): 0.15 * 2.0e6 * 1.15 / 500.0, ("Column", "En", 2.0e6): 0.10 * 2.0e6 * 1.15 / 500.0, ("Column", "De", 0.0): 180.0, ("Wall", "De", 2.0e6): 180.0}
    for (kind, annex, n), a_min in expected.items():
        least, most = of(kind, annex, n)
        assert abs(least - a_min / 1600.0) < 1e-12 and abs(most - 1600.0 / 3600.0) < 1e-12, (kind, annex, n, least, most)

    p = NDP["en"]
    ours = shear_resistance_without_links(p, 30.0, 300.0, 500.0, 1500.0, 100e3 / (300.0 * 550.0)) / 1e3
    theirs = ec2.VRdc(30.0, 500.0, 1500.0, 300.0, 100e3, 300.0 * 550.0, 30.0 / 1.5) / 1e3
    assert abs(ours - theirs) <= 5e-3 * theirs, (ours, theirs)
    for fck, table in FCTK_5_TABLE_3_1.items():
        formula = ec2.fctk_5(ec2.fctm(float(fck)))
        assert abs(table - formula) <= 0.04 * formula, (fck, table, formula)
    fcm, rh, h0 = 38.0, 50.0, 200.0
    theirs_phi = ec2.phi_0(ec2.phi_RH(h0, fcm, rh, ec2.alpha_1(fcm), ec2.alpha_2(fcm)), ec2.beta_fcm(fcm), ec2.beta_t0(28.0))
    ours_phi = creep_coefficient(fcm, rh, h0, 28.0, 1e9)
    assert abs(ours_phi - theirs_phi) <= 5e-3 * theirs_phi and ours_phi > 0, (ours_phi, theirs_phi)
    from shapely import Polygon as ShapelyPolygon
    column = ShapelyPolygon([(-0.2, -0.15), (0.2, -0.15), (0.2, 0.15), (-0.2, 0.15)])
    assert all(abs(ring_perimeter("Interior", 0.4, 0.3, r) - column.buffer(r, quad_segs=2048).length) <= 1e-5 for r in (0.1, 0.2, 0.4)), "ring perimeter against shapely buffer"
    assert all(abs(ring_perimeter(position, 0.4, 0.3, r) - control_perimeter(position, 0.4, 0.3, r)) <= 1e-4 for position in ("Interior", "Edge", "Corner") for r in (0.1, 0.2, 0.4, 0.84)), "closed-form ring perimeters against the shapely cut buffer"
    near, far = [{"x": 1.0, "y": 0.0, "width": 0.2, "depth": 0.2}], [{"x": 2.5, "y": 0.0, "width": 0.2, "depth": 0.2}]
    assert abs(control_perimeter("Interior", 0.3, 0.3, 0.5) - effective_perimeter("Interior", 0.3, 0.3, 0.5, 0.25, near) - 2.0 * 0.65 / 9.0) <= 1e-6, "6.4.2(3) worked example: the tangents y = +-x/9 cut 2 * 0.65 / 9 m from the right side of the 2 d perimeter"
    assert abs(control_perimeter("Interior", 0.3, 0.3, 0.5) - effective_perimeter("Interior", 0.3, 0.3, 0.5, 0.25, far)) <= 1e-9, "an opening beyond 6 d leaves the perimeter whole"
    c1, c2, a = 0.4, 0.3, 0.51
    assert abs(w1_of_perimeter("Interior", c1, c2, a) - (c1**2 / 2 + c1 * c2 + 2 * a * c2 + math.pi * a * c1 + 4 * a**2)) <= 5e-4, "W1 of Eq. 6.40 against the shapely integral (Interior, d = a/2; tolerance of the 4000-step midpoint rule)"
    assert abs(w1_of_perimeter("Edge", c1, c2, a, axis=1) - (c2**2 / 4 + c1 * c2 + 2 * a * c1 + 2 * a**2 + math.pi * (a / 2) * c2)) <= 5e-4, "W1 of the edge column (6.4.3(4)) against the shapely integral of |y| dl"
    hand = dict(interior_c1=1.1077500, interior_both=1.1286452, edge=1.1362267, corner=1.2723, edge_parallel=1.1935251)
    sq, dd, v = 0.3, 0.255, 500e3
    assert abs(beta_unbalanced("Interior", sq, sq, dd, v, 40e3, 0.0) - hand["interior_c1"]) <= 2e-4, "beta Eq. 6.39 worked example (c = 300 mm, d = 255 mm, V = 500 kN, M = 40 kNm)"
    assert abs(beta_unbalanced("Interior", sq, sq, dd, v, 40e3, 25e3) - hand["interior_both"]) <= 1e-6, "beta Eq. 6.43 worked example"
    assert abs(beta_unbalanced("Edge", sq, sq, dd, v, 0.0, 0.0) - hand["edge"]) <= 1e-4 and abs(beta_unbalanced("Edge", sq, sq, dd, v, 10e3, 30e3) - hand["edge_parallel"]) <= 2e-3, "beta Eq. 6.44/6.45 worked examples"
    assert abs(beta_unbalanced("Corner", sq, sq, dd, v, 0.0, 0.0) - (sq * 2 + math.pi * dd) / (2 * min(1.5 * dd, 0.5 * sq) + math.pi * dd)) <= 1e-4 and beta_unbalanced("Edge", sq, sq, dd, v, -1.0, 0.0) >= hand["edge"], "beta Eq. 6.46 and the outward floor"
    free = KERNEL.cone({"h_ef": 100.0, "c1": 0.0, "k1": 12.7, "f_ck": 30.0, "anchors": [(0.0, 0.0)], "e_nx": 0.0, "e_ny": 0.0})["n_rk_c"]
    assert abs(free - 12.7 * math.sqrt(30.0) * 100.0**1.5) <= 1e-6 * free, "EN 1992-4 7.2.1.4 isolated anchor without edge: N0_Rk,c = k1 sqrt(fck) hef^1.5"
    edge_cone = KERNEL.cone({"h_ef": 100.0, "c1": 75.0, "k1": 12.7, "f_ck": 30.0, "anchors": [(0.0, 0.0)], "e_nx": 0.0, "e_ny": 0.0})["n_rk_c"]
    assert abs(edge_cone - free * (75.0 + 150.0) / 300.0 * (0.7 + 0.3 * 75.0 / 150.0)) <= 1e-6 * free, "one free edge at 75 mm: A_c,N/A0 = (c1 + c_cr)/(2 c_cr) and psi_s = 0.7 + 0.3 c1/c_cr"
    from structuralcodes.geometry import SurfaceGeometry, add_reinforcement_line
    from structuralcodes.materials.concrete import ConcreteEC2_2004
    from structuralcodes.materials.reinforcement import ReinforcementEC2_2004
    from structuralcodes.sections import GenericSection

    pde = NDP["de"]
    conc = concrete(35.0)
    mine = build_section({"width": 0.35, "height": 0.5, "effectiveDepth": 0.45, "cover": 0.04, "longitudinal": [{"id": "l", "diameter": 0.016, "count": 6, "position": "bottom"}]}, conc, {"eS": 200e9, "k": 1.08, "epsUk": 0.05}, pde["alpha_cc"] * 35.0 / 1.5, 500.0 / 1.15)
    m_ours = mine.m_rd(-63e3) / 1e6
    geometry = SurfaceGeometry(ShapelyPolygon([(-175, -250), (175, -250), (175, 250), (-175, 250)]), ConcreteEC2_2004(fck=35.0, alpha_cc=0.85, gamma_c=1.5))
    geometry = add_reinforcement_line(geometry, (-175 + 55, -250 + 50), (175 - 55, -250 + 50), 16.0, ReinforcementEC2_2004(fyk=500.0, Es=200000.0, density=7850, ftk=540.0, epsuk=0.05, gamma_s=1.15), n=6)
    m_theirs = abs(GenericSection(geometry).section_calculator.calculate_bending_strength(n=63e3).m_y) / 1e6
    assert abs(m_ours - m_theirs) <= 5e-3 * m_theirs, (m_ours, m_theirs)
    cracked_ours = mine.cracked(150e6, 0.0, conc["ecm"])
    cp_stress = concreteproperties_stress(35.0, conc["ecm"], 350.0, 500.0, [(y, z + 250.0, a) for y, z, a in mine.bars], 150e6, 0.0, 200e3)
    assert abs(cracked_ours["sigma_s"] - cp_stress["sigma_s"]) <= 5e-3 * cp_stress["sigma_s"], (cracked_ours, cp_stress)
    assert abs(cracked_ours["sigma_c"] - cp_stress["sigma_c"]) <= 5e-3 * cp_stress["sigma_c"], (cracked_ours, cp_stress)
    force, ecc = 1.0e6, 0.12
    ours_c = force / (mine.polygon.area * 1e-6) / 1e6 + force * ecc * (mine.zc - mine.zmin) * 1e-3 / (mine.second_moment() * 1e-12) / 1e6
    cp_uncracked = concreteproperties_uncracked(35.0, conc["ecm"], 350.0, 500.0, -force, force * ecc * 1e3)
    assert abs(ours_c - cp_uncracked) <= 5e-3 * cp_uncracked, (ours_c, cp_uncracked)
    xs = [0.0, 2.0, 5.0, 8.0, 10.0]
    parabola = lambda v: -0.05 - 0.4 * (1 - ((v - 5.0) / 5.0) ** 2)
    pts = [(v, parabola(v)) for v in xs]
    assert all(abs(parabolic_through(pts, v) - parabola(v)) < 1e-12 for v in (0.0, 1.0, 3.3, 5.0, 7.7, 10.0)), "parabolic_through on a parabola"
    three = [(0.0, 0.0), (3.75, -0.12), (7.5, 0.0)]
    fit = np.polyfit([q[0] for q in three], [q[1] for q in three], 2)
    assert all(abs(parabolic_through(three, v) - np.polyval(fit, v)) < 1e-12 for v in (0.5, 2.0, 3.75, 6.1)), "three points equal the polyfit parabola"
    moment = 115.0e3
    bottom, top = decompression_stresses(force, 0.0, ecc, moment, mine)
    cp_least, cp_greatest = concreteproperties_uncracked_fibres(35.0, conc["ecm"], 350.0, 500.0, -force, force * ecc * 1e3 - moment * 1e3)
    assert abs(min(bottom, top) - cp_least) <= 5e-3 * abs(cp_least) and abs(max(bottom, top) - cp_greatest) <= 5e-3 * abs(cp_greatest), (bottom, top, cp_least, cp_greatest)
    print(json.dumps({"examplesThatKeepTheirName": names_check(), "combinationVectorValues": combination_vectors_check(), "decompressionBottomMPa": bottom, "decompressionTopMPa": top, "concretepropertiesDecompressionLeastMPa": cp_least, "vRdc": ours, "structuralcodesVRdc": theirs, "phi": ours_phi, "structuralcodesPhi": theirs_phi, "mRdKNm": m_ours, "structuralcodesMRdKNm": m_theirs, "sigmaSMPa": cracked_ours["sigma_s"], "concretepropertiesSigmaSMPa": cp_stress["sigma_s"], "sigmaCMPa": cracked_ours["sigma_c"], "concretepropertiesSigmaCMPa": cp_stress["sigma_c"], "prestressSigmaCMPa": ours_c, "concretepropertiesPrestressSigmaCMPa": cp_uncracked}))


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        self_check()
    else:
        paths = [a for a in sys.argv[1:] if not a.startswith("--")]
        print(json.dumps(evaluate(json.load(open(paths[0], encoding="utf8") if paths else sys.stdin))))
