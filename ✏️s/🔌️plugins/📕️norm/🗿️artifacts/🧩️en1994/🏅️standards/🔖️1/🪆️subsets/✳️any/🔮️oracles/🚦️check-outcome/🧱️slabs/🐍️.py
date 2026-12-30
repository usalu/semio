"""🧱 Independent EN 1994-1-1 9.7 composite slab rows of a committed snapshot per metre width: bending with partial connection (9.7.2, rigid-plastic stress block, bond force from the m-k test values), longitudinal shear by the m-k method (9.7.3) and vertical shear (9.7.5 through EN 1992-1-1 6.2.2). The design moment and shear come from the caller (EN 1990 6.10 on the PyNite statics). SI throughout. Unverified catalogue assumptions, not clauses: the sheeting area 1.2 t per metre, the rib pitch 0.25 m, f_yp = 280 MPa with gamma_ap 1.0, the bar depth d = h - 30 mm."""

import importlib.util
import math
import pathlib

_FACTORS_PATH = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py" for parent in pathlib.Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "⚖️action-factors" / "🐍️.py").is_file())
_SPEC = importlib.util.spec_from_file_location("action_factors", _FACTORS_PATH)
FACTORS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(FACTORS)
_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", pathlib.Path(__file__).resolve().parents[2] / "🔖️registry-rows" / "🐍️.py")
ROWS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(ROWS)
SHEETING_FYP, REBAR_FSK = 280e6, 500e6
GAMMA_AP, GAMMA_VS, GAMMA_C, GAMMA_S = (FACTORS.ndp(row, "en") for row in ("ndp.en1994.gamma-ap", "ndp.en1994.gamma-vs", "ndp.en1994.gamma-c", "ndp.en1994.gamma-s"))
DEVELOPED, RIB_PITCH = 1.2, 0.25
SLAB_MIN, CONCRETE_MIN = (ROWS.value("1-1.slab.min-thickness", name) / 1e3 for name in ("overall", "concrete"))
TOP_BARS_MIN, SAG_DIVISOR = ROWS.number("1-1.slab.min-top-reinforcement"), 250.0
PSI_L, CREEP = 1.1, 2.5
INSULATION = {name.lower(): numbers[0] / 1e3 for name, numbers in ROWS.table("1-2.slab.insulation-thickness").items()}


def against(demand, capacity):
    """⚖️ Demand over capacity; a demand without any capacity never holds."""
    return demand / capacity if capacity > 0 else math.inf if demand > 0 else 0.0


class Slab:
    """🧩 Section constants of one metre of a composite slab."""

    def __init__(self, slab):
        self.s = slab
        sheeting = slab["sheeting"]
        self.h, self.hp = slab["concreteThicknessM"], sheeting["heightM"]
        self.ap = DEVELOPED * sheeting["thicknessM"]
        self.e = self.ep = self.hp / 2
        self.fyp = SHEETING_FYP / GAMMA_AP
        self.fcd = slab["fCkPa"] / GAMMA_C
        self.dp = self.h - self.e
        self.ncf = self.ap * self.fyp
        self.mpa = 0.5 * self.ap * 0.9 * self.hp * self.fyp
        span = slab["spanM"]
        places = [a["xM"] if a.get("xM", 0.0) > 0 else span / 2 for a in slab["actions"] if abs(a["fKN"]) > 1.0 and a["kind"] != "fatigue"]
        near = [max(min(x, span - x), 0.0) for x in places]
        self.ls, self.anchored = max([span / 4] + near), min([span / 2] + near)
        self.bo = min(sheeting["ribWidthM"] / RIB_PITCH, 1.0)

    def bending(self, nc, bars=0.0, d=0.0):
        """📐 Sagging resistance of the sheeting with the concrete force nc (the lever arm z, the sheeting moment M_pr) and of bottom bars at the depth d; one stress block above the ribs balances both."""
        nc = min(max(nc, 0.0), self.ncf)
        bars = min(bars, max(0.85 * self.fcd * (self.h - self.hp) - nc, 0.0))
        x = (nc + bars) / (0.85 * self.fcd)
        z = self.h - 0.5 * x - self.ep
        mpr = 0.0 if nc >= self.ncf - 1e-9 else min(1.25 * self.mpa * (1 - nc / self.ncf), self.mpa)
        return nc * z + mpr + bars * (d - x / 2), z

    def longitudinal_shear(self):
        s = self.s
        return self.dp / GAMMA_VS * (s["mFactor"] * 1e6 * self.ap / self.ls + s["kFactor"] * 1e6)

    def bond_force(self):
        if self.s["sheeting"]["ribsParallelToBeam"]:
            return 0.0
        return self.longitudinal_shear() / self.bending(self.ncf)[1] * self.anchored

    def vertical_shear(self):
        fck = self.s["fCkPa"] / 1e6
        k = min(1 + math.sqrt(200 / (self.dp * 1e3)), 2.0)
        rho = min(self.ap / (self.bo * self.dp), 0.02) if self.bo > 0 else 0.02
        v_c = 0.18 / GAMMA_C * k * (100 * rho * fck) ** (1 / 3)
        v_min = 0.035 * k ** 1.5 * math.sqrt(fck)
        return max(v_c, v_min) * 1e6 * self.bo * self.dp


def formwork(slab):
    """🏗 The sheeting as formwork on a simple span (9.3): wet concrete 25 kN/m3 and its own weight 78.5 kN/m3 with 1.35, the construction area loads (at least 0.75 kN/m2 when none is entered) with 1.5, against the sheeting moment and L/180 under own weight and wet concrete; None with point loads."""
    if any(abs(a["fKN"]) > 1.0 for a in slab["actions"]):
        return None
    placed = lambda name: [a for a in slab["actions"] if a["category"] == name and a["kind"] == "permanent" and a["stage"] in ("construction", "any") and a["qAreaPa"] > 0]
    wet, deck = placed("wet_concrete"), sum(a["qAreaPa"] for a in placed("self_sheeting"))
    q, span, sheeting = Slab(slab), slab["spanM"], slab["sheeting"]
    fill = min((1.25 if sheeting["profile"] == "reEntrant" else 1.0) * q.bo, 1.0)
    own = max(25e3 * (max(q.h - q.hp, 0.04) + q.hp * fill), sum(a["qAreaPa"] for a in wet)) + (0.0 if deck else 78.5e3 * q.ap)
    early = [a for a in slab["actions"] if a not in wet and (a["stage"] in ("construction", "any") or a["kind"] == "construction")]
    fixed = sum(max(1.35 * a["qAreaPa"], a["qAreaPa"]) for a in early if a["kind"] == "permanent")
    loads = [a["qAreaPa"] for a in early if a["kind"] not in ("permanent", "fatigue")]
    moving = sum(max(p, 0.0) for p in loads) if any(loads) else 750.0
    soft = 5 * span ** 4 / (384 * 210e9 * q.ap * q.hp ** 2 / 4) if q.hp > 0 else math.inf
    level = (own + deck) * soft
    own += 0.7 * level * 25e3 if level > q.h / 10 else 0.0
    sag = (own + deck) * soft
    return max(against((1.35 * own + fixed + 1.5 * moving) * span ** 2 / 8, q.mpa), sag / (span / ROWS.number("1-1.sheeting.deflection-divisor")))


def unloaded(slab):
    """👷 Whether no variable area load acts while the concrete is placed, so that the formwork row rests on the assumed 0.75 kN/m2."""
    return not any(a["qAreaPa"] and a["kind"] not in ("permanent", "fatigue") and (a["stage"] in ("construction", "any") or a["kind"] == "construction") for a in slab["actions"])


def rib_fill(slab):
    """🧱 Share of the rib height filled with concrete: b_o over the pitch, 1.25 times as much for re-entrant ribs."""
    return min((1.25 if slab["sheeting"]["profile"] == "reEntrant" else 1.0) * Slab(slab).bo, 1.0)


def insulation(slab, rating):
    """🔥 EN 1994-1-2 thermal insulation: the thickness the fire class asks for over h_eff = h_c + h_p b_o / pitch."""
    q = Slab(slab)
    return INSULATION[rating] / (max(q.h - q.hp, 0.04) + q.hp * rib_fill(slab))


def serviceability(slab, m_char, h_char):
    """📏 9.8 and 9.2.1: the deflection under the characteristic moment (mean of the cracked and the uncracked second moment, creep factor 1 + 1.1 * 2.5 on the modular ratio) against L/250, the least overall and concrete thickness, and over supports the least top reinforcement of 0.2 % of h_c; the worst of them."""
    q, span = Slab(slab), slab["spanM"]
    hc, d = max(q.h - q.hp, 0.04), q.h - q.e
    n = 210e9 / (22e9 * ((slab["fCkPa"] / 1e6 + 8) / 10) ** 0.3) * (1 + PSI_L * CREEP)
    area = hc / n + q.ap
    axis = (hc / n * hc / 2 + q.ap * d) / area
    whole = hc ** 3 / 12 / n + hc / n * (hc / 2 - axis) ** 2 + q.ap * (d - axis) ** 2
    x = n * q.ap * (math.sqrt(1 + 2 * d / (n * q.ap)) - 1)
    split = x ** 3 / 3 / n + q.ap * (d - x) ** 2
    line, shape = {"simplySupported": (8 * m_char / span ** 2, 5 / 384), "cantilever": (2 * h_char / span ** 2, 1 / 8)}.get(slab["support"], (16 * m_char / span ** 2, 0.0054))
    sag = shape * line * span ** 4 / (210e9 * (whole + split) / 2)
    bars = 0.0 if slab["support"] == "simplySupported" else against(TOP_BARS_MIN * hc, slab["asM2PerM"])
    return max(sag / (span / SAG_DIVISOR), SLAB_MIN / q.h, CONCRETE_MIN / hc, bars)


def per_metre(slab, upright):
    """🔨 The slab with every point force divided by the width of the strip that carries it, at most 1 m (9.4.3): footprint 0.2 m and 45 degrees through the concrete, plus the spread along the span, half as much for vertical shear."""
    span, factor = slab["spanM"], 1.0 if upright else 2.0 if slab["support"] == "simplySupported" else 1.33
    depth = max(slab["concreteThicknessM"] - slab["sheeting"]["heightM"], 0.04)

    def width(a):
        x = min(a["xM"], span) if a.get("xM", 0.0) > 0 else span / 2
        near = min(x, span - x)
        return min(0.2 + 2 * depth + factor * near * (1 - near / span), 1.0)

    return {**slab, "actions": [{**a, "fKN": a["fKN"] / width(a)} for a in slab["actions"]]}


def checks(slab, m_ed, m_top, v_ed, v_up):
    """🧩 The formwork, bending, m-k longitudinal shear and vertical shear utilisations of one composite slab."""
    q = Slab(slab)
    d = max(slab["concreteThicknessM"] - 0.03, 0.05)
    simple, bars = slab["support"] == "simplySupported", slab["asM2PerM"] * REBAR_FSK / GAMMA_S
    m_rd = q.bending(q.bond_force(), bars if simple else 0.0, d)[0]
    block = 0.85 * q.fcd * q.bo
    pull = min(bars, block * d)
    m_top_rd = q.mpa if simple else pull * (d - pull / block / 2)
    casting = formwork(slab)
    sid = slab["id"]
    return ([] if casting is None else [(f"en1994.9.3.sheeting.{sid}", casting, unloaded(slab))]) + [
        (f"en1994.9.7.2.mrd.{sid}", max(against(m_ed, m_rd), against(m_top, m_top_rd))),
        (f"en1994.9.7.3.mk.{sid}", against(v_ed, q.longitudinal_shear())),
        (f"en1994.9.7.5.vrd.{sid}", against(v_up, q.vertical_shear())),
    ]


def third_party():
    """🎯️ Spec rows C-34, C-35, C-36 and C-37 against third-party code: the vertical shear V_v,Rd against `structuralcodes` EN 1992-1-1 6.2.2 (`ec2_2004.VRdc`, N_Ed = 0), the sagging resistance with partial connection against the sympy stress block z = h - x/2 - e_p, M_pr = min(1.25 M_pa (1 - N_c/N_cf), M_pa) and the m-k longitudinal shear against sympy; returns the relative deviations, all of which must stay below 1e-9 except the shear (below 1e-9 as well, same formula, other implementation)."""
    import sympy
    from structuralcodes.codes import ec2_2004

    slab = {"id": "s", "concreteThicknessM": 0.13, "fCkPa": 30e6, "spanM": 3.2, "mFactor": 160.0, "kFactor": 0.05, "asM2PerM": 0.0, "support": "simplySupported", "actions": [], "sheeting": {"heightM": 0.06, "thicknessM": 0.001, "ribWidthM": 0.12, "ribsParallelToBeam": False}}
    q = Slab(slab)
    out = {}
    fck, d_mm, b_mm = slab["fCkPa"] / 1e6, q.dp * 1e3, q.bo * 1e3
    v_library = ec2_2004.VRdc(fck=fck, d=d_mm, Asl=q.ap * 1e6, bw=b_mm, NEd=0.0, Ac=b_mm * slab["concreteThicknessM"] * 1e3, fcd=fck / 1.5, gamma_c=GAMMA_C)
    out["c37_vrd"] = abs(q.vertical_shear() - v_library) / v_library
    h, e_p, ap, hp = sympy.symbols("h e_p A_p h_p", positive=True)
    m_pa = 0.5 * ap * 0.9 * hp * SHEETING_FYP / GAMMA_AP
    point = {h: q.h, e_p: q.ep, ap: q.ap, hp: q.hp}
    for share in (0.0, 0.3, 0.7, 1.0):
        n_c = share * q.ncf
        x = n_c / (0.85 * q.fcd)
        m_pr = sympy.Min(1.25 * m_pa * (1 - n_c / q.ncf), m_pa).subs(point)
        reference = float(n_c * (q.h - x / 2 - q.ep) + m_pr)
        out[f"c34_c36_mrd_{share}"] = abs(q.bending(n_c)[0] - reference) / max(abs(reference), 1e-9)
    m, k, ap_, ls, dp = sympy.symbols("m k A_p L_s d_p", positive=True)
    shear = dp / GAMMA_VS * (m * 1e6 * ap_ / ls + k * 1e6)
    reference = float(shear.subs({m: slab["mFactor"], k: slab["kFactor"], ap_: q.ap, ls: q.ls, dp: q.dp}))
    out["c35_vlrd"] = abs(q.longitudinal_shear() - reference) / reference
    return out


if __name__ == "__main__":
    import json
    import sys

    deviations = third_party()
    print(json.dumps({"specRows": {"C-34": ["en1994.9.7.2.mrd"], "C-35": ["en1994.9.7.3.mk"], "C-36": ["en1994.9.7.2.mrd"], "C-37": ["en1994.9.7.5", "en1994.9.7.5.vrd"]}, "deviations": deviations}))
    sys.exit(0 if max(deviations.values()) < 1e-9 else 2)
