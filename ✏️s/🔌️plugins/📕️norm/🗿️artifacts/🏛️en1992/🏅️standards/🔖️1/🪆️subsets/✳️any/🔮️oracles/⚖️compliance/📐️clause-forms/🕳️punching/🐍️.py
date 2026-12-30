"""🕳 Independent oracle of EN 1992-1-1 6.4 (P-01, P-05, P-06, P-07): control perimeters as the shortest contour that keeps the distance to the loaded area, closed or led to the free slab edges, from convex hulls and buffers of shapely, the punching resistance of Eq. 6.47 from the clause, the foundation perimeter scan by `scipy.optimize.minimize_scalar`."""

import math

from scipy import optimize
from shapely.geometry import LineString, box
from clause_forms_shared import *

POSITION_BETA = {"interior": "ndp.en1992.beta-interior", "edge": "ndp.en1992.beta-edge", "corner": "ndp.en1992.beta-corner", "wall_end": "ndp.en1992.beta-wall-end"}


def contour_to_edges(c1, c2, offset, e1, e2):
    """📏 Length of the shortest contour to the free edges x = -e1 and y = -e2 (None: no edge): the loaded area is stretched to far beyond the edge, so its buffer runs square to the edge, and only the part inside the slab counts."""
    far = 100 * (c1 + c2 + offset)
    stretched = box(0.0 if e1 is None else -e1 - far, 0.0 if e2 is None else -e2 - far, c1, c2)
    slab = box(-1e9 if e1 is None else -e1, -1e9 if e2 is None else -e2, 1e9, 1e9)
    return LineString(stretched.buffer(offset, quad_segs=1024).exterior.coords).intersection(slab).length


def u1_of(position, c1, c2, d, e1=None, e2=None, offset=None):
    first = (e1 or 0.0) if position in ("edge", "corner") else e1
    second = (e2 or 0.0) if position == "corner" else e2
    return min(contour_to_edges(c1, c2, 2 * d if offset is None else offset, a, b) for a in {None, first} for b in {None, second})


def u0_of(position, c1, c2, d):
    return {"interior": 2 * (c1 + c2), "edge": min(c2 + 3 * d, c2 + 2 * c1), "wall_end": min(c2 + 3 * d, c2 + 2 * c1), "corner": min(3 * d, c1 + c2)}[position]


def p01(case):
    n, position = case["num"], case["text"].get("position", "interior")
    c1, d = n["c1"], n["d"]
    c2 = n.get("c2", c1)
    if n.get("circular", 0.0) > 0:
        u0, u1 = math.pi * c1, math.pi * (c1 + 4 * d)
    else:
        head = n.get("capital_l", 0.0)
        u0, u1 = u0_of(position, c1, c2, d), u1_of(position, c1 + 2 * head, c2 + 2 * head, d, *(n[key] - head if key in n else None for key in ("e1", "e2")))
    if "opening_w" in n and n["opening_clear"] <= 6 * d:
        u1 -= n["opening_w"] / n["opening_a"] * u1 / (2 * math.pi)
    return {"u0": u0 * MM, "u1": u1 * MM, "uout_dist": ndp("ndp.en1992.punch-k-out", case["annex"]) * d * MM}


def v_rd_c(annex, fck, d, rho_y, rho_z, sigma_cp, position, u0_over_d):
    gamma = ndp("ndp.en1992.m-01.gamma-c-persistent", annex)
    k = min(1 + math.sqrt(200 / d), 2.0)
    rho = min(math.sqrt(rho_y * rho_z), 0.02)
    if annex == "De":
        rho = min(rho, 0.5 * fcd_of(annex, fck) / fyd_of(annex, 500.0))
    numerator = ndp("ndp.en1992.crd-c-punch", annex)
    if position == "interior" and u0_over_d < ndp("ndp.en1992.punch-small-u0.limit", annex):
        numerator = max(numerator * (ndp("ndp.en1992.punch-small-u0.slope", annex) * u0_over_d + ndp("ndp.en1992.punch-small-u0.offset", annex)), ndp("ndp.en1992.punch-small-u0.floor", annex))
    coefficient = ndp("ndp.en1992.vmin-shear", annex) if annex == "En" else float(np.interp(d, [600, 800], [ndp("ndp.en1992.vmin-shear", annex) / gamma, ndp("ndp.en1992.vmin-shear-d800", annex) / gamma]))
    k1 = ndp("ndp.en1992.k1-punch", annex)
    return max(numerator / gamma * k * (100 * rho * fck) ** (1 / 3) + k1 * sigma_cp, coefficient * k**1.5 * math.sqrt(fck) + k1 * sigma_cp)


def punching_state(case):
    n, annex = case["num"], case["annex"]
    position = case["text"].get("position", "interior")
    c1, d = n["c1"], n["d"]
    c2 = n.get("c2", c1)
    beta = max(ndp(POSITION_BETA[position], annex), 1.0)
    u1 = u1_of(position, c1, c2, d, n.get("e1"), n.get("e2"))
    u0 = u0_of(position, c1, c2, d)
    vrdc = v_rd_c(annex, n["fck"], d, n["rho_ly"], n["rho_lz"], n.get("sigma_cp", 0.0), position, u0 / d)
    return beta, u0, u1, vrdc


def p05(case):
    n, annex = case["num"], case["annex"]
    beta, u0, u1, vrdc = punching_state(case)
    d = n["d"]
    approval = n.get("approval", 0.0) > 0
    if annex == "De":
        limit = ndp("ndp.en1992.punch-vrdmax-factor", annex) * (1.4 if approval else 1.0) * vrdc
        shown = beta * (n["v_ed"] - n.get("delta_v", 0.0)) / (u1 * d)
    else:
        limit = 0.4 * nu_of("En", n["fck"]) * fcd_of(annex, n["fck"])
        shown = beta * (n["v_ed"] - n.get("delta_v", 0.0)) / (u0 * d)
    return {"util_max": shown / limit}


def p06(case):
    n, annex = case["num"], case["annex"]
    fck, d, v_ed, sigma = n["fck"], n["d"], n["v_ed"], n.get("sigma_gd", 0.0)
    c1 = n["c1"]
    c2 = n.get("c2", c1)
    vrdc = v_rd_c(annex, fck, d, n["rho_ly"], n["rho_lz"], 0.0, "interior", math.inf) * (0.15 / 0.18 if annex == "De" else 1.0)
    f1, f2 = n.get("footing_c1", 1e6), n.get("footing_c2", 1e6)
    footing = box(-f1 / 2, -f2 / 2, f1 / 2, f2 / 2)

    def util(a):
        worst = 0.0
        for half1, half2 in ((c1 / 2, c2 / 2), (1e7, c2 / 2), (c1 / 2, 1e7)):
            zone = box(-half1, -half2, half1, half2).buffer(a, quad_segs=256)
            if (half1 < 1e7 and half1 + a > f1 / 2) or (half2 < 1e7 and half2 + a > f2 / 2):
                continue
            length = LineString(zone.exterior.coords).intersection(footing).length
            worst = min(worst, -n.get("beta", 1.0) * (v_ed - sigma * zone.intersection(footing).area) / (length * d) / (vrdc * 2 * d / a))
        return worst

    grid = np.linspace(0.01 * d, 2 * d, 201)
    best = max(-util(a) for a in grid)
    refined = optimize.minimize_scalar(util, bounds=(0.01 * d, 2 * d), method="bounded", options={"xatol": 1e-9})
    crushing = {} if annex == "De" else {"util_max": n.get("beta", 1.0) * v_ed / (2 * (c1 + c2) * d) / (0.4 * nu_of("En", fck) * fcd_of(annex, fck))}
    return {"util": max(best, -refined.fun), **crushing}


def p07(case):
    n = case["num"]
    beta, u0, u1, vrdc = punching_state(case)
    d = n["d"]
    vp = n.get("p_force", 0.0) * math.sin(n.get("tendon_angle", 0.0))
    return {"util": max(beta * (n["v_ed"] - vp) / (u1 * d), 0.0) / vrdc}


def p03_clause(case):
    n = case["num"]
    beta, u0, u1, vrdc = punching_state(case)
    v_ed = beta * (n["v_ed"] - n.get("delta_v", 0.0)) / (u1 * n["d"])
    return {"v_ed": v_ed * MPA, "util": v_ed / vrdc}


def p03(case):
    n = case["num"]
    values = p03_clause(case)
    if "a" in n:
        beta, _, _, vrdc = punching_state(case)
        near = u1_of(case["text"].get("position", "interior"), n["c1"], n.get("c2", n["c1"]), n["d"], n.get("e1"), n.get("e2"), n["a"])
        values["util_near"] = beta * (n["v_ed"] - n.get("delta_v", 0.0)) / (near * n["d"]) / (vrdc * 2 * n["d"] / n["a"])
    return values


def p02_corner(case):
    """🎯 β = u_1/u_1* of a corner column (Eq. 6.46): u_1* leaves min(1.5 d, 0.5 c) of each column side beside the quarter circle."""
    n = case["num"]
    c1, d = n["c1"], n["d"]
    c2 = n.get("c2", c1)
    return {"beta": u1_of("corner", c1, c2, d, n.get("e1"), n.get("e2")) / (min(1.5 * d, 0.5 * c1) + min(1.5 * d, 0.5 * c2) + math.pi * d)}


HANDLERS = {"P-02": p02_corner, "P-03": p03, "P-03@clause": p03_clause, "P-01": p01, "P-05": p05, "P-06": p06, "P-07": p07}
