"""🏛 Independent EN 1994-1-1 6.7 composite column rows of a committed snapshot: the simplified method (N_pl,Rd, buckling resistance chi N_pl,Rd, second-order amplified M-N interaction) from the cross-section by horizontal strip integration of the plastic stress blocks (Annex C style polygon A, C, D, B of Fig. 6.19). The concrete-filled and the stored-area encased column use the equivalent square tube of the stored steel area; an encased or partially encased column with its section leaves set uses the I-section with its concrete. SI throughout. Unverified: the equivalent-tube idealisation and the bar level (50 mm from the edge) are catalogue assumptions, not clauses."""

import importlib.util
import itertools
import math
import pathlib

import numpy as np

_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", pathlib.Path(__file__).resolve().parents[2] / "🔖️registry-rows" / "🐍️.py")
ROWS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(ROWS)

E_A = E_S = 210e9
GAMMA = dict(c=1.5, s=1.15, m0=1.0)
STRIPS = 4000
EDGE = 0.05
SWAY_UNCONFIRMED = True
"""📏 Every buckling row that holds stays open: the document has the length only, not whether both ends are held against sway, so nothing confirms the length as buckling length."""
ALPHA_CURVE = {"a": 0.21, "b": 0.34, "c": 0.49}
BOW_SHARE = {0.21: 300.0, 0.34: 200.0, 0.49: 150.0}

WALL_LIMIT = {kind: ROWS.value("1-1.local-buckling.column", name) for kind, name in (("concreteFilled", "filled"), ("partiallyEncased", "partially-encased"), ("encased", "otherwise"))}


def bar_axis(col):
    """📏 The axis distance of the bars from the surface: the entry, or the assumed 50 mm where it is 0."""
    return col.get("rebarCoverM", 0.0) if col.get("rebarCoverM", 0.0) > 1e-6 else EDGE


def ecm_pa(fck):
    return 22e9 * ((fck / 1e6 + 8.0) / 10.0) ** 0.3


def psi0(kind, category):
    if kind == "imposed":
        return {"A": 0.7, "B": 0.7, "C": 0.7, "D": 0.7, "F": 0.7, "G": 0.7, "H": 0.0}.get(category, 1.0)
    return {"snow": 0.5, "wind": 0.6, "construction": 1.0}.get(kind, 0.7)


def combinations(col):
    """⚖️ Every EN 1990 6.10 combination (N, M, N_G) of the composite-stage actions, by brute force: each permanent action with 1.35 or 1.0, every subset of the variable loads, each source of the subset leading (imposed loads by category, others by kind)."""
    source = lambda a: (a["kind"], a["category"] if a["kind"] == "imposed" else "")
    staged = [a for a in col["actions"] if a["stage"] in ("composite", "any")]
    permanent = [a for a in staged if a["kind"] == "permanent"]
    variable = [a for a in staged if a["kind"] in ("imposed", "snow", "wind", "construction")]
    for gammas in itertools.product((1.35, 1.0), repeat=len(permanent)):
        n_g, m_g = (sum(g * a[key] for g, a in zip(gammas, permanent)) for key in ("nKN", "mKNm"))
        yield n_g, m_g, n_g
        for size in range(1, len(variable) + 1):
            for acting in itertools.combinations(variable, size):
                for lead in {source(a) for a in acting}:
                    shares = [1.5 * (1.0 if source(a) == lead else psi0(a["kind"], a["category"])) for a in acting]
                    yield n_g + sum(w * a["nKN"] for w, a in zip(shares, acting)), m_g + sum(w * a["mKNm"] for w, a in zip(shares, acting)), n_g


def design_effects(col):
    """⚖️ The largest axial force and the largest moment magnitude, each from its own combination, and the permanent axial force."""
    found = list(combinations(col))
    lead = max(found, key=lambda c: abs(c[0]))
    return abs(lead[0]), max(abs(c[1]) for c in found), abs(lead[2])


class Section:
    """🧱 A section as strips: per strip height, the steel width, concrete width and the two bar layers; resultants for a plastic neutral axis at height `xi` above the centroid (compression above)."""

    def __init__(self, ys, steel_w, conc_w, bar_area, bar_y, fyd, fcd, fsd):
        self.ys, self.steel_w, self.conc_w, self.bar_area, self.bar_y = ys, steel_w, conc_w, bar_area, bar_y
        self.dy = ys[1] - ys[0]
        self.fyd, self.fcd, self.fsd = fyd, fcd, fsd

    def resultant(self, xi):
        up = self.ys > xi
        steel = self.fyd * self.steel_w * self.dy
        conc = self.fcd * self.conc_w * self.dy
        f = np.where(up, steel + conc, -steel)
        n, m = float(np.sum(f)), float(np.sum(f * self.ys))
        for y in (self.bar_y, -self.bar_y):
            fb = self.bar_area / 2 * self.fsd * (1.0 if y > xi else -1.0)
            n, m = n + fb, m + fb * y
        return n, m

    def n_pl(self):
        return float(np.sum(self.fyd * self.steel_w * self.dy + self.fcd * self.conc_w * self.dy)) + self.bar_area * self.fsd

    def n_pm(self):
        return float(np.sum(self.fcd * self.conc_w * self.dy))

    def polygon(self):
        """📐 (N, M) of A, C, D, B."""
        top = float(self.ys[-1] + self.dy / 2)
        lo, hi = -top, top
        for _ in range(80):
            mid = 0.5 * (lo + hi)
            lo, hi = (mid, hi) if self.resultant(mid)[0] > 0 else (lo, mid)
        m_pl = self.resultant(0.5 * (lo + hi))[1]
        m_max = self.resultant(0.0)[1]
        npm = self.n_pm()
        return [(self.n_pl(), 0.0), (npm, m_pl), (npm / 2, m_max), (0.0, m_pl)]


def tube(col, fyd, fcd, fsd):
    """🧱 The equivalent square tube of the stored steel area with its concrete core and two bar layers."""
    b = col["outerSizeM"]
    t = min(max((b - math.sqrt(max(b * b - col["steelAM2"], 0.0))) / 2, 1e-4), b / 4)
    ys = (np.arange(STRIPS) + 0.5) * b / STRIPS - b / 2
    wall = np.abs(ys) >= b / 2 - t
    steel_w = np.where(wall, b, 2 * t)
    conc_w = np.where(wall, 0.0, b - 2 * t)
    return Section(ys, steel_w, conc_w, col["reinforcementAsM2"], max(b / 2 - bar_axis(col), 0.0), fyd, fcd, fsd), t


def encased(col, fyd, fcd, fsd):
    """🧱 The I-section with its concrete from the section leaves (full encasement between flanges and around), or None when the leaves are not set."""
    h, w, tw, tf = col["sectionHeightM"], col["sectionWidthM"], col["sectionTwM"], col["sectionTfM"]
    if min(h, w, tw, tf) <= 1e-6 or col["kind"] not in ("encased", "partiallyEncased"):
        return None
    full = col["kind"] == "encased"
    bc = hc = col["outerSizeM"]
    ext = hc if full else h
    top = max(ext, h) / 2
    ys = (np.arange(STRIPS) + 0.5) * 2 * top / STRIPS - top
    flange = (np.abs(ys) >= h / 2 - tf) & (np.abs(ys) <= h / 2)
    web = np.abs(ys) < h / 2 - tf
    steel_w = np.where(flange, w, np.where(web, tw, 0.0))
    gross = np.where(np.abs(ys) <= ext / 2, bc if full else w, 0.0)
    conc_w = np.maximum(gross - steel_w, 0.0) if full else np.where(web, w - tw, 0.0)
    area_steel = 2 * w * tf + (h - 2 * tf) * tw
    gross_area = bc * hc - area_steel if full else (w - tw) * (h - 2 * tf)
    net = max(gross_area - col["reinforcementAsM2"], 0.0) / max(gross_area, 1e-12)
    cover = bar_axis(col)
    limit = ext / 2 if full else ext / 2 - tf
    return Section(ys, steel_w, conc_w * net, col["reinforcementAsM2"], min(max(ext / 2 - cover, 0.0), max(limit, 0.0)), fyd, fcd, fsd)


def across(col, fyd, fcd, fsd):
    """🧱 The I-section with its concrete as strips across the width, for bending about the weak axis."""
    h, w, tw, tf = col["sectionHeightM"], col["sectionWidthM"], col["sectionTwM"], col["sectionTfM"]
    full = col["kind"] == "encased"
    width, height = (col["outerSizeM"], col["outerSizeM"]) if full else (w, h)
    xs = (np.arange(STRIPS) + 0.5) * max(width, w) / STRIPS - max(width, w) / 2
    web, flange = np.abs(xs) <= tw / 2, np.abs(xs) <= w / 2
    steel = np.where(web, h, np.where(flange, 2 * tf, 0.0))
    gross = np.where(np.abs(xs) <= width / 2, np.maximum(height - steel, 0.0), 0.0) if full else np.where(flange & ~web, h - 2 * tf, 0.0)
    area = float(np.sum(gross)) * (xs[1] - xs[0])
    net = max(area - col["reinforcementAsM2"], 0.0) / max(area, 1e-12)
    return Section(xs, steel, gross * net, col["reinforcementAsM2"], max(width / 2 - bar_axis(col), 0.0), fyd, fcd, fsd)


def weak_plates(col):
    """📐 The second moment of the I-section about its weak axis by strips across the width: both flanges over the whole width, the web within its thickness."""
    h, w, tw, tf = col["sectionHeightM"], col["sectionWidthM"], col["sectionTwM"], col["sectionTfM"]
    strip = lambda width: ((np.arange(STRIPS) + 0.5) * width / STRIPS - width / 2, width / STRIPS)
    (xf, df), (xw, dw) = strip(w), strip(tw)
    return float(np.sum(xf ** 2) * df * 2 * tf + np.sum(xw ** 2) * dw * (h - 2 * tf))


def mu_d(poly, n):
    """📐 mu_d(N) along A-C-D-B, the polygon normalised by M_pl,Rd."""
    m_pl = poly[3][1]
    pts = [(poly[0][0], 0.0), (poly[1][0], poly[1][1] / m_pl), (poly[2][0], poly[2][1] / m_pl), (poly[3][0], 1.0)]
    if n >= pts[0][0]:
        return 0.0
    for (n0, m0), (n1, m1) in zip(pts, pts[1:]):
        if n1 <= n <= n0:
            return m0 + (n - n0) / (n1 - n0) * (m1 - m0)
    return 1.0


EPS_C2, EPS_CU = 0.002, 0.0035


def strain_curve(sec, points=400):
    """🌡️ Independent strain-compatibility N-M curve of a strip section (EN 1992-1-1 3.1.7 parabola-rectangle concrete without tension, elastic perfectly plastic steel and bars, plane sections, compression positive): the strain plane runs from tension at the bottom edge through pivot B (eps_cu at the top) to pivot C (eps_c2 at 3/7 of the depth from the top)."""
    top, h = float(sec.ys[-1] + sec.dy / 2), float(sec.ys[-1] - sec.ys[0] + sec.dy)
    depth = top - sec.ys
    curve = []
    for bottom in np.concatenate([np.linspace(-0.02, 0.0, points // 2, endpoint=False), np.linspace(0.0, EPS_C2, points // 2 + 1)]):
        e_top = EPS_CU if bottom <= 0.0 else EPS_C2 + (EPS_C2 - bottom) * 0.75
        strain = lambda d: e_top + (bottom - e_top) * d / h
        e = strain(depth)
        ratio = np.clip(e / EPS_C2, 0.0, 1.0)
        concrete = sec.fcd * (1.0 - (1.0 - ratio) ** 2) * (e > 0)
        steel = np.clip(E_A * e, -sec.fyd, sec.fyd)
        f = concrete * sec.conc_w * sec.dy + steel * sec.steel_w * sec.dy
        n, m = float(np.sum(f)), float(np.sum(f * sec.ys))
        for y in (sec.bar_y, -sec.bar_y):
            fb = sec.bar_area / 2 * float(np.clip(E_S * strain(top - y), -sec.fsd, sec.fsd))
            n, m = n + fb, m + fb * y
        curve.append((n, m))
    return curve


def plastic_curve(sec, points=600):
    """🧱 The exact rigid-plastic N-M curve (plastic neutral axis swept from the top to the bottom edge, no polygon chords)."""
    top = float(sec.ys[-1] + sec.dy / 2)
    return [sec.resultant(xi) for xi in np.linspace(top, -top, points)]


def moment_at(curve, n):
    """📐 The largest |M| of the curve (mirrored about M = 0) at the axial force `n`, 0 outside the curve."""
    best = 0.0
    for (n0, m0), (n1, m1) in zip(curve, curve[1:]):
        if min(n0, n1) <= n <= max(n0, n1) and n0 != n1:
            best = max(best, abs(m0 + (n - n0) / (n1 - n0) * (m1 - m0)))
    return best


def strain_compatibility_bound(col):
    """🔒 (N_Ed, strain-compatible M, exact plastic-curve M, polygon M_Rd) at the first-order axial force of a column. The exact rigid-plastic curve bounds the strain-compatible resistance from above, and the polygon chords lie inside the plastic curve."""
    fy, fyk = col["steelFYPa"], col["reinforcementFYkPa"]
    filled = col["kind"] == "concreteFilled"
    fyd, fcd, fsd = fy / GAMMA["m0"], (1.0 if filled else 0.85) * col["concreteFCkPa"] / GAMMA["c"], fyk / GAMMA["s"]
    sec = tube(col, fyd, fcd, fsd)[0] if encased(col, fyd, fcd, fsd) is None else encased(col, fyd, fcd, fsd)
    n_ed = design_effects(col)[0]
    poly = sec.polygon()
    return n_ed, moment_at(strain_curve(sec), n_ed), moment_at(plastic_curve(sec), n_ed), mu_d(poly, n_ed) * poly[3][1]


def bounds(col):
    """📏 The largest steel area, concrete area and second moment the outer dimensions allow, each with its tolerated factor: a square tube by its outer and inner square, an I-section by strip integration (10 % for the root fillets), otherwise the concrete beside the entered steel."""
    b, inner = col["outerSizeM"], max(col["outerSizeM"] - 2 * col["wallThicknessM"], 0.0)
    if col["kind"] == "concreteFilled":
        return {"steelAM2": (b ** 2 - inner ** 2, 1.01), "concreteAM2": (inner ** 2, 1.01), "iM4": ((b ** 4 - inner ** 4) / 12, 1.01)}
    sec = encased({**col, "reinforcementAsM2": 0.0}, 1.0, 1.0, 1.0)
    if sec is None:
        return {"concreteAM2": (max(b * b - col["steelAM2"], 0.0), 1.01)}
    total = lambda widths, power: float(np.sum(widths * sec.ys ** power) * sec.dy)
    return {"steelAM2": (total(sec.steel_w, 0), 1.1), "concreteAM2": (total(sec.conc_w, 0), 1.01), "iM4": (total(sec.steel_w, 2), 1.1)}


def overruled(col):
    """⚖️ The entered section values that are more favourable than the outer dimensions allow, with the value that governs instead."""
    return {field: limit for field, (limit, factor) in bounds(col).items() if col[field] > limit * factor}


def narrowed(col):
    """📉️ The column whose I-section loses flange width and web thickness by the share of its plates that the entered steel area leaves, and that share."""
    h, w, tw, tf = (col.get(key, 0.0) for key in ("sectionHeightM", "sectionWidthM", "sectionTwM", "sectionTfM"))
    if col["kind"] == "concreteFilled" or min(h, w, tw, tf) <= 1e-6:
        return col, 1.0
    share = min(col["steelAM2"] / (2 * w * tf + (h - 2 * tf) * tw), 1.0)
    return {**col, "sectionWidthM": share * w, "sectionTwM": share * tw}, share


def checks(doc, col, forces=None):
    """🧩 The N_pl,Rd buckling and the M-N interaction utilisations of one composite column, with the section values the outer dimensions allow and at most 6 % of the concrete area as bars; every overruled entry is a row of its own, and outside the simplified method (6.7.1: steel contribution 0.2 to 0.9, slenderness up to 2.0, up to S460) both rows may fail but never pass."""
    replaced = overruled(col)
    notices = [(f"en1994.input.section.{field}.{col['id']}", col[field] / limit) for field, limit in replaced.items() if limit > 0]
    smallest = {field: min(col[field], limit) for field, (limit, _) in bounds(col).items()}
    col = {**col, **smallest, "reinforcementAsM2": min(col["reinforcementAsM2"], 0.06 * min(col["concreteAM2"], col["outerSizeM"] ** 2))}
    fy, fyk = col["steelFYPa"], col["reinforcementFYkPa"]
    filled = col["kind"] == "concreteFilled"
    factor = 1.0 if filled else 0.85
    fyd, fcd, fsd = fy / GAMMA["m0"], factor * col["concreteFCkPa"] / GAMMA["c"], fyk / GAMMA["s"]
    sec, t = tube(col, fyd, fcd, fsd)
    b = col["outerSizeM"]
    n_pl = col["steelAM2"] * fyd + col["concreteAM2"] * fcd + col["reinforcementAsM2"] * fsd
    n_pl_rk = col["steelAM2"] * fy + factor * col["concreteAM2"] * col["concreteFCkPa"] + col["reinforcementAsM2"] * fyk
    ecm = ecm_pa(col["concreteFCkPa"])
    i_s = col["reinforcementAsM2"] * max(b / 2 - bar_axis(col), 0.0) ** 2
    i_c = (b - 2 * t) ** 4 / 12 if filled else max(b ** 4 / 12 - col["iM4"], 1e-9)
    length = max(col["lengthM"], 0.1)
    resisting, share = narrowed(col)
    true = encased(resisting, fyd, fcd, fsd)
    poly = sec.polygon() if true is None else true.polygon()
    if true is None:
        poly = [(n * n_pl / poly[0][0], m) for n, m in poly]
    bending = (0.9 if fy <= 355.1e6 else 0.8) * poly[3][1]
    n_t = col["steelAM2"] * fyd + col["reinforcementAsM2"] * fsd
    entered = ALPHA_CURVE.get(col["bucklingCurve"], 0.76)
    entered = max(entered, ALPHA_CURVE["b"]) if filled and col["reinforcementAsM2"] > 0.03 * col["concreteAM2"] else entered
    strong = (col["iM4"], i_s, i_c, entered if filled else max(entered, ALPHA_CURVE["b"]))
    weak = (col["iM4"], i_s, i_c, entered if filled else max(entered, ALPHA_CURVE["c"]))
    if true is not None:
        plates = weak_plates(col) * share
        width, height = (b, b) if col["kind"] == "encased" else (col["sectionWidthM"], col["sectionHeightM"])
        strong = (col["iM4"], col["reinforcementAsM2"] * true.bar_y ** 2, width * height ** 3 / 12 - col["iM4"], strong[3])
        weak = (plates, col["reinforcementAsM2"] * max(width / 2 - bar_axis(col), 0.0) ** 2, height * width ** 3 / 12 - plates, weak[3])
        side = across(resisting, fyd, fcd, fsd).polygon()

    def ncr(axis, modulus, ke, reduction=1.0):
        steel, bars, concrete, _ = axis
        return math.pi ** 2 * reduction * (E_A * steel + E_S * bars + ke * modulus * concrete) / length ** 2

    def softened(axis, n, n_g):
        slender = math.sqrt(n_pl_rk / max(ncr(axis, ecm, 0.6), 1.0)) > (0.8 if filled else 0.5)
        return ecm / (1 + abs(n_g) / n * 2.5) if n > 0 and slender else ecm

    def amplified(axis, n, n_g):
        share = n / ncr(axis, softened(axis, n, n_g), 0.5, 0.9)
        return 1e6 if share >= 1 else 1.0 if share <= 0.1 else 1 / (1 - share)

    def reduction_factor(axis, n, n_g):
        lam = math.sqrt(n_pl_rk / max(ncr(axis, softened(axis, n, n_g), 0.6), 1.0))
        phi = 0.5 * (1 + axis[3] * (lam - 0.2) + lam * lam)
        return min(1.0 / (phi + math.sqrt(max(phi * phi - lam * lam, 0.0))), 1.0)

    def rows(n, m, n_g):
        m = abs(m)
        if n < 0:
            return -n / n_t, -n / n_t + m / bending
        chi = min(reduction_factor(axis, n, n_g) for axis in (strong, weak))
        k, m_rd = amplified(strong, n, n_g), bending * mu_d(poly, n)
        m_ed = k * (m + n * length / BOW_SHARE.get(strong[3], 100.0))
        bent = n / n_pl if m_ed < 1.0 else 1e6 if m_rd < 1.0 else m_ed / m_rd
        if true is not None and n > 0:
            factor_m = bending / poly[3][1]
            sideways = amplified(weak, n, n_g) * n * length / BOW_SHARE.get(weak[3], 100.0) / max(factor_m * mu_d(side, n) * side[3][1], 1.0)
            along = k * m / max(m_rd, 1.0)
            bent = max(bent, sideways, along, factor_m * (sideways + along))
        return n / (chi * n_pl), min(bent, 1e6)

    found = [rows(*c) for c in forces or combinations(col)]
    slender = plate_slenderness(col) / (WALL_LIMIT.get(col["kind"], WALL_LIMIT["encased"]) * math.sqrt(235e6 / col.get("plateFy", fy)))
    npl = max(f[0] for f in found)
    return [(f"en1994.6.7.3.npl.{col['id']}", max(npl, slender) if slender > 1 else npl, SWAY_UNCONFIRMED), (f"en1994.6.7.3.mn.{col['id']}", max(f[1] for f in found), SWAY_UNCONFIRMED), (f"en1994.6.7.4.introduction.{col['id']}", introduction(doc, col, n_pl, fyd), not filled and true is None)] + notices


#: 🔗 EN 1994-1-1 Table 6.6: tau_Rd [Pa] of a rectangular filled tube, a fully encased section and the flanges of a partially encased one (its web carries nothing).
TAU_RD = {"concreteFilled": 0.40e6, "encased": 0.30e6, "partiallyEncased": 0.20e6}


def introduction(doc, col, n_pl, fyd):
    """🔗 EN 1994-1-1 6.7.4: the concrete and bar share of the largest axial force (or a larger entered force) over min(2 d, L / 3) and the surface where steel and concrete touch, against tau_Rd; without section dimensions the surface of a square bar of the steel area."""
    axial = max(abs(n) for n, *_ in combinations(col))
    force = max(axial * (1 - col["steelAM2"] * fyd / n_pl), col.get("introducedForceN", 0.0))
    h, b, tw = (col.get(key, 0.0) for key in ("sectionHeightM", "sectionWidthM", "sectionTwM"))
    if col["kind"] == "concreteFilled":
        surface = 4 * (col["outerSizeM"] - 2 * col["wallThicknessM"])
    elif min(h, b, tw, col.get("sectionTfM", 0.0)) <= 1e-6:
        surface = 4 * math.sqrt(col["steelAM2"])
    else:
        surface = 2 * (b - tw) if col["kind"] == "partiallyEncased" else 2 * h + 4 * b - 2 * tw
    return force / max(surface * min(2 * col["outerSizeM"], col["lengthM"] / 3), 1e-9) / TAU_RD[col["kind"]]


#: 🔥 EN 1994-1-2 Table 4.7 by rating: (load level, outer size [mm], bar axis from the inner face [mm], bars / core [%]).
TABLE_4_7 = {
    "r30": ((0.28, 160, 0, 0), (0.47, 260, 0, 0), (0.66, 260, 25, 3.0)),
    "r60": ((0.28, 200, 30, 1.5), (0.47, 260, 30, 3.0), (0.66, 450, 30, 6.0)),
    "r90": ((0.28, 220, 40, 3.0), (0.47, 400, 40, 6.0), (0.66, 550, 40, 6.0)),
    "r120": ((0.28, 260, 50, 6.0), (0.47, 450, 50, 6.0)),
}
#: 🎛️ EN 1990 Table A1.1 (psi_1, psi_2); anything else counts in full.
PSI_FIRE = {"A": (0.5, 0.3), "B": (0.5, 0.3), "C": (0.7, 0.6), "D": (0.7, 0.6), "F": (0.7, 0.5), "G": (0.5, 0.3), "H": (0.0, 0.0), "snow": (0.2, 0.0), "wind": (0.2, 0.0)}


def hollow_fire(doc, col):
    """🔥 The worst ratio of Table 4.7 for a filled tube: the lowest load level whose share of the ambient resistance with S235 and at most 3 % bars carries every fire combination, or None outside the table."""
    b, wall, bars = col["outerSizeM"], col["wallThicknessM"], col["reinforcementAsM2"]
    if min(b, wall) <= 0 or b / wall < 25 - 1e-9 or (bars > 0 and col["reinforcementFYkPa"] != 500e6):
        return None
    cases, fixed = [], [a for a in col["actions"] if a["stage"] in ("composite", "any") and a["kind"] == "permanent"]
    moving = [a for a in col["actions"] if a["stage"] in ("composite", "any") and a["kind"] in ("imposed", "snow", "wind", "construction")]
    source = lambda a: (a["kind"], a["category"] if a["kind"] == "imposed" else "")
    share = lambda a: PSI_FIRE.get(a["category"] if a["kind"] == "imposed" else a["kind"], (1.0, 1.0))
    n_g, m_g = (sum(a[key] for a in fixed) for key in ("nKN", "mKNm"))
    for acting in itertools.product((0, 1), repeat=len(moving)):
        for lead in {source(a) for a in moving} or {None}:
            parts = [on * share(a)[0 if source(a) == lead else 1] for on, a in zip(acting, moving)]
            cases.append((n_g + sum(w * a["nKN"] for w, a in zip(parts, moving)), m_g + sum(w * a["mKNm"] for w, a in zip(parts, moving)), n_g))
    if min(n for n, *_ in cases) < 0 or max(n for n, *_ in cases) <= 1:
        return None
    cold = {**col, "steelFYPa": min(235e6, col["steelFYPa"]), "reinforcementAsM2": min(bars, 0.03 / 0.97 * col["concreteAM2"])}
    for level, size, axis, percent in TABLE_4_7.get(doc["fireRating"], ()):
        npl, mn = (row[1] for row in checks(doc, cold, [tuple(x / level for x in case) for case in cases])[:2])
        if max(npl, mn) <= 1:
            core = max(col["concreteAM2"], math.pi / 4 * (b - 2 * wall) ** 2)
            held = lambda needed, value: 0.0 if needed <= 0 else needed / max(value, 1e-9)
            return min(max(size / 1e3 / b, held(axis / 1e3, bar_axis(col) - wall if bars > 0 else 0.0), held(percent / 100, bars / (bars + core))), 1e6)
    return None


def plate_slenderness(col):
    """🧱 The slenderness of the plate that can buckle: the wall of a tube or of a column without its section leaves, the flange of an I-section, and none where concrete of at least 40 mm and a sixth of the flange width lies around the flanges."""
    if encased(col, 1.0, 1.0, 1.0) is None:
        return col["outerSizeM"] / col["wallThicknessM"] if col["wallThicknessM"] > 0 else math.inf
    width = col["sectionWidthM"]
    around = (col["outerSizeM"] - max(width, col["sectionHeightM"])) / 2 if col["kind"] == "encased" else 0.0
    return 0.0 if around >= max(0.04, width / 6) - 1e-9 else width / col["sectionTfM"]


def self_check():
    """🧪 The steel-only plastic moment of the strip tube against the plastic modulus of a sectionproperties square hollow section, and the filled tube against the closed form of a concrete core."""
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import rectangular_hollow_section

    col = {"outerSizeM": 0.3, "steelAM2": 4 * 0.01 * (0.3 - 0.01), "reinforcementAsM2": 0.0}
    sec, t = tube(col, 355e6, 0.0, 0.0)
    ours = sec.polygon()[3][1] / 355e6
    geometry = rectangular_hollow_section(d=300.0, b=300.0, t=t * 1e3, r_out=0.0, n_r=1)
    geometry.create_mesh(mesh_sizes=[20.0])
    section = Section(geometry)
    section.calculate_geometric_properties()
    section.calculate_plastic_properties()
    theirs = section.get_s()[0] * 1e-9
    assert abs(ours - theirs) <= 5e-3 * theirs, (ours, theirs)
    core = (0.3 - 2 * t) ** 2
    filled, _ = tube(col, 355e6, 20e6, 0.0)
    n_pm = filled.n_pm()
    assert abs(n_pm - core * 20e6) <= 1e-3 * n_pm, (n_pm, core * 20e6)
    curve, plastic = strain_curve(filled), plastic_curve(filled)
    for n in (0.5e6, 1.5e6, 3.0e6):
        assert moment_at(curve, n) <= 1.01 * moment_at(plastic, n), n
    return {"tubeWpl": ours, "sectionproperties": theirs}
