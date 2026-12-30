"""🛟️ Right utilisations of the cases in which the EN 1993 checks once gave results on the unsafe side, calculated from the clause formulas and the printed dimensions, not from the Rust; `python 🐍️.py` prints them as JSON. EN annex: gamma_M0 = gamma_M1 = 1.0, gamma_M2 = 1.25."""
import json
import math

import numpy as np
from scipy.linalg import eig

E, G, GM2 = 210e9, 81e9, 1.25
HEB240 = dict(h=0.24, b=0.24, tw=0.010, tf=0.017, A=106e-4, iy=1.126e-4, iz=3.923e-5, it=1.037e-6, iw=4.762e-7, wy=1.053e-3, wz=4.985e-4)


def chi(lam, alpha):
    phi = 0.5 * (1 + alpha * (lam - 0.2) + lam ** 2)
    return min(1.0, 1 / (phi + math.sqrt(phi ** 2 - lam ** 2))) if lam > 0.2 else 1.0


def slenderness(length, inertia, fy, s=HEB240):
    return length / math.sqrt(inertia / s["A"]) / (math.pi * math.sqrt(E / fy))


def fork_mcr(length, c1, s=HEB240):
    """🌀 ECCS closed form between forks, load at the shear centre."""
    n = math.pi ** 2 * E * s["iz"] / length ** 2
    return c1 * n * math.sqrt(s["iw"] / s["iz"] + G * s["it"] / n)


def annex_b(n, my, fy, ly, lz, cm, cm_lt, chi_lt, s=HEB240):
    """⚙️ Tables B.1 and B.2 for class 1 and 2 sections prone to torsion, without M_z."""
    lam_y, lam_z = slenderness(ly, s["iy"], fy), slenderness(lz, s["iz"], fy)
    ny, nz = n / (chi(lam_y, 0.34) * s["A"] * fy), n / (chi(lam_z, 0.49) * s["A"] * fy)
    kyy = min(cm * (1 + (lam_y - 0.2) * ny), cm * (1 + 0.8 * ny))
    kzy = max(1 - 0.1 * lam_z / (cm_lt - 0.25) * nz, 1 - 0.1 / (cm_lt - 0.25) * nz)
    if lam_z < 0.4:
        kzy = min(0.6 + lam_z, 1 - 0.1 * lam_z / (cm_lt - 0.25) * nz)
    m = my / (chi_lt * s["wy"] * fy)
    return max(ny + kyy * m, nz + kzy * m)


def cantilever_mcr(length, zg, s=HEB240, n=60):
    """🌀 M_cr of a cantilever with a point load at the tip at the height zg above the shear centre: Hermite elements for deflection and twist, the load itself as a point stiffness at the tip."""
    h, size = length / n, 4 * (n + 1)
    k, kg = np.zeros((size, size)), np.zeros((size, size))
    points, weights = np.polynomial.legendre.leggauss(4)
    for el in range(n):
        for p, w in zip(points, weights):
            t, w = (p + 1) / 2, w / 2 * h
            shape = np.array([1 - 3 * t ** 2 + 2 * t ** 3, h * (t - 2 * t ** 2 + t ** 3), 3 * t ** 2 - 2 * t ** 3, h * (t ** 3 - t ** 2)])
            slope = np.array([(6 * t ** 2 - 6 * t) / h, 1 - 4 * t + 3 * t ** 2, (6 * t - 6 * t ** 2) / h, 3 * t ** 2 - 2 * t])
            bend = np.array([(12 * t - 6) / h ** 2, (6 * t - 4) / h, (6 - 12 * t) / h ** 2, (6 * t - 2) / h])
            v, phi, moment = [4 * el, 4 * el + 1, 4 * el + 4, 4 * el + 5], [4 * el + 2, 4 * el + 3, 4 * el + 6, 4 * el + 7], -(length - (el + t) * h)
            k[np.ix_(v, v)] += w * E * s["iz"] * np.outer(bend, bend)
            k[np.ix_(phi, phi)] += w * (E * s["iw"] * np.outer(bend, bend) + G * s["it"] * np.outer(slope, slope))
            kg[np.ix_(v, phi)] += w * moment * np.outer(bend, shape)
            kg[np.ix_(phi, v)] += w * moment * np.outer(shape, bend)
    kg[4 * n + 2, 4 * n + 2] -= zg
    free = range(4, size)
    values = eig(k[np.ix_(free, free)], -kg[np.ix_(free, free)], right=False)
    values = values[np.isfinite(values)].real
    return min(values[values > 1e-6]) * length


def fire(n, my, theta_factors, lengths, beta, fy, s=HEB240):
    """🔥 EN 1993-1-2 Eq. 4.21a and 4.21b with the factors of the worked example of New Steel Construction, Nov/Dec 2025."""
    ky, ke = theta_factors
    shift, alpha = math.sqrt(ky / ke), 0.65 * math.sqrt(235e6 / fy)
    reduced = lambda lam: 1 / (lambda p: p + math.sqrt(p * p - (lam * shift) ** 2))(0.5 * (1 + alpha * lam * shift + (lam * shift) ** 2))
    ly, lz = slenderness(lengths[0], s["iy"], fy), slenderness(lengths[1], s["iz"], fy)
    chi_y, chi_z = reduced(ly), reduced(lz)
    chi_lt = reduced(math.sqrt(s["wy"] * fy / fork_mcr(lengths[2], 1.0)))
    squash = s["A"] * ky * fy
    mu_y = min((2 * beta - 5) * min(ly, 1.1) * shift + 0.44 * beta + 0.29, 0.8)
    mu_lt = min(0.15 * lz * shift * beta - 0.15, 0.9)
    m = my / (chi_lt * s["wy"] * ky * fy)
    return max(n / (min(chi_y, chi_z) * squash) + min(1 - mu_y * n / (chi_y * squash), 3) * m, n / (chi_z * squash) + min(1 - mu_lt * n / (chi_z * squash), 1) * m)


def shell(t, r, length, fy, wk_q, alpha_t):
    """🛢 EN 1993-1-6 Annex D of a medium-long cylinder, C_x = C_tau = 1 (N, mm): sigma_x,Rd and tau_Rd."""
    curve = lambda lam, a, l0: 1.0 if lam <= l0 else (1 - 0.6 * (lam - l0) / (math.sqrt(a / 0.4) - l0) if lam < math.sqrt(a / 0.4) else a / lam ** 2)
    omega = length / math.sqrt(r * t)
    alpha_x = 0.62 / (1 + 1.91 * (math.sqrt(r / t) / wk_q) ** 1.44)
    sx = curve(math.sqrt(fy / (0.605 * 210e3 * t / r)), alpha_x, 0.2) * fy
    tau_y = fy / math.sqrt(3)
    return sx, curve(math.sqrt(tau_y / (0.75 * 210e3 * math.sqrt(1 / omega) * t / r)), alpha_t, 0.4) * tau_y


def panel_shear(a, hw, t, fy, i_sl, part):
    """🧩 EN 1993-1-5 5.3 with A.3, non-rigid end post: V_bw,Rd (N, mm)."""
    k0 = lambda h: 5.34 + 4 * (h / a) ** 2 if a >= h else 4 + 5.34 * (h / a) ** 2
    k = k0(hw) + max(9 * (hw / a) ** 2 * (i_sl / (t ** 3 * hw)) ** 0.75, 2.1 / t * (i_sl / hw) ** (1 / 3))
    eps = math.sqrt(235 / fy)
    lam = max(hw / (37.4 * t * eps * math.sqrt(k)), part / (37.4 * t * eps * math.sqrt(k0(part))))
    return min(1.2 if lam < 0.83 / 1.2 else 0.83 / lam, 1.2) * fy * hw * t / math.sqrt(3)


def bearing(d, d0, t, fu, end, edge, pitch=None, gauge=None):
    alpha = min([end / (3 * d0), 800 / fu, 1.0] + ([pitch / (3 * d0) - 0.25] if pitch else []))
    k1 = min([2.8 * edge / d0 - 1.7, 2.5] + ([1.4 * gauge / d0 - 1.7] if gauge else []))
    return k1 * alpha * fu * d * t / GM2


def cases():
    s, fy = HEB240, 235e6
    out = {}
    out["hollow-torsion"] = 100e3 / (2 * 0.192 ** 2 * 0.008) / (fy / math.sqrt(3))
    out["beam-in-compression"] = 1000e3 / (chi(slenderness(8.0, s["iz"], fy), 0.49) * s["A"] * fy)
    column_lt = chi(math.sqrt(s["wy"] * fy / fork_mcr(8.0, 1.0)), 0.21)
    out["column-in-bending"] = 180e3 / (column_lt * s["wy"] * fy)
    out["column-interaction"] = annex_b(100e3, 180e3, fy, 8.0, 8.0, 1.0, 1.0, column_lt)
    out["weak-axis-deflection"] = 5 * 60e3 * 6.0 ** 2 / (48 * E * s["iz"]) / (6.0 / 300)
    out["fire-interaction"] = fire(500e3 * 0.65, 75e3 * 0.65, (0.625, 0.455), (7.0, 3.5, 3.5), 1.1, fy)
    sway_lt = chi(math.sqrt(s["wy"] * fy / fork_mcr(4.0, 1.77)), 0.21)
    out["sway-column"] = annex_b(600e3, 120e3, fy, 8.0, 4.0, 0.9, 0.6, sway_lt)
    hw, tw, bf, tf = 1.0, 0.009, 0.2, 0.015
    lam_w = hw * 1e3 / (86.4 * tw * 1e3)
    v_bw = (0.83 / lam_w if lam_w < 1.08 else 1.37 / (0.7 + lam_w)) * 235e6 * hw * tw / math.sqrt(3)
    m_f, m_pl = bf * tf * (hw + tf) * fy, (bf * tf * (hw + tf) + tw * hw ** 2 / 4) * fy
    out["bending-with-shear-buckling"] = 1000e3 / m_pl + (1 - m_f / m_pl) * (2 * 750e3 / v_bw - 1) ** 2
    out["cantilever"] = 205e3 / (chi(math.sqrt(s["wy"] * fy / cantilever_mcr(10.0, 0.12)), 0.21) * s["wy"] * fy)
    beta, b0, t0 = 90 / 150, 150.0, 6.0
    k_n = min(1.3 - 0.4 * (284 / 355) / beta, 1.0)
    out["chord-in-compression"] = 300e3 / (8.9 * k_n * 355 * t0 ** 2 * math.sqrt(b0 / (2 * t0)) * beta / math.sin(math.pi / 4))
    sx, tau = shell(4.0, 2000.0, 4000.0, 355.0, 16.0, 0.50)
    out["shell-meridional"], out["shell-shear"] = 50.0 / sx, 25.0 / tau
    n_2 = 2 * 3 / math.sqrt(5) / (2 * math.pi * 1000.0 ** 2) * math.sqrt(210e3 * 8.0 ** 2 / (12 * 0.91 * 7.85e-9))
    out["ovalling"] = 1.25 * 30.0 / (2.0 * n_2 / (2 * 0.18))
    out["sub-panel"] = 2000e3 / panel_shear(2000.0, 2000.0, 8.0, 355.0, 5e7, 1000.0)
    out["cold-formed-bending"] = 1.2
    m, e, t, f_t = 50.0, 60.0, 20.0, 2 * 0.9 * 800 * 353 / GM2
    l_eff = min(2 * math.pi * m, 4 * m + 1.25 * e)
    m_pl_t, free = 0.25 * l_eff * t ** 2 * 235, 300.0 > 8.8 * m ** 3 * 353 / (l_eff * t ** 3)
    n = min(e, 1.25 * m)
    out["anchors-stretch"] = min([2 * m_pl_t / m if free else min(4 * m_pl_t / m, (2 * m_pl_t + n * f_t) / (m + n)), f_t])
    single_t, single_v = 2 * 0.9 * 800 * 353 / GM2, 2 * (0.44 - 0.0003 * 640) * 800 * 353 / GM2
    out["anchors-shear-and-tension"] = 100e3 / single_v + 300e3 / (1.4 * single_t)
    v, z, p = 90e3, 60.0, 70.0
    vertical, horizontal = v / 2, v * z / p
    along, across = bearing(20, 22, 10, 360, 50, 30, pitch=70), bearing(20, 22, 10, 360, 30, 50, gauge=70)
    shear = 0.6 * 800 * 245 / GM2
    out["fin-plate-bearing"] = max(math.hypot(vertical, horizontal) / shear, math.hypot(vertical / along, horizontal / across))
    a, l, v, axial = 4.0, 220.0, 100e3, 300e3
    sigma = (v * z / (a * l ** 2 / 3) + axial / (2 * a * l)) / math.sqrt(2)
    out["fin-plate-weld"] = max(math.sqrt(4 * sigma ** 2 + 3 * (v / (2 * a * l)) ** 2) / (360 / (0.8 * GM2)), sigma / (0.9 * 360 / GM2))
    out["single-lap"] = 130e3 / (2 * min(bearing(20, 22, 8, 360, 60, 40, gauge=60), 1.5 * 360 * 20 * 8 / GM2))
    long = 1 - (7 * 90 - 15 * 20) / (200 * 20)
    out["long-joint"] = 700e3 / (8 * long * shear)
    out["screw-equal-sheets"] = min(3.2 * math.sqrt(3 / 4.8), 2.1) * 390 * 4.8 * 3 / GM2
    out["screw-thin-sheet"] = 3.2 * math.sqrt(0.75 / 5.5) * 360 * 5.5 * 0.75 / GM2
    a_ch, i_ch, h0, a, length, i_b, n, m_first = 3220.0, 148e4, 300.0, 1500.0, 8000.0, 6.67e6, 2, 80e6
    e_mpa, i1 = 210e3, 0.5 * h0 ** 2 * a_ch + 2 * i_ch
    lam = length / math.sqrt(i1 / (2 * a_ch))
    mu = 1.0 if lam <= 75 else max(2 - lam / 75, 0.0)
    i_eff = 0.5 * h0 ** 2 * a_ch + 2 * mu * i_ch
    n_cr = math.pi ** 2 * e_mpa * i_eff / length ** 2
    s_v = min(24 * e_mpa * i_ch / (a ** 2 * (1 + 2 * i_ch / (n * i_b) * h0 / a)), 2 * math.pi ** 2 * e_mpa * i_ch / a ** 2)
    shear = lambda force, first: math.pi / length * (force * length / 500 + first) / (1 - force / n_cr - force / s_v)
    d, b, tf, tw = 200.0, 75.0, 11.5, 8.5
    half = (2 * tf * b + (d - 2 * tf) * tw) / 2
    cut = half / d
    w_pl = d * cut ** 2 / 2 + (tw - cut) * d * ((tw + cut) / 2 - cut) + 2 * tf * (b - tw) * ((b + tw) / 2 - cut) if cut < tw else None
    out["battened-end-panel"] = 200e3 / (a_ch * 235) + shear(400e3, m_first) * a / 4 / (w_pl * 235)
    lam_ch = a / math.sqrt(i_ch / a_ch) / 93.9
    out["battened-chord-curve"] = 450e3 / (chi(lam_ch, 0.49) * a_ch * 235)
    area, polar = 2 * 200.0, 2 * (200.0 ** 3 / 12) + 2 * 200.0 * 50.0 ** 2
    f = 90e3
    out["weld-group"] = math.hypot(f * 200 * 100 / polar, f / area + f * 200 * 50 / polar) / (360 / math.sqrt(3) / (0.8 * GM2) * 4)
    h, b, tw, tf = 400.0, 270.0, 8.0, 10.0
    hw = h - 2 * tf
    w_el = (tw * hw ** 3 / 12 + 2 * b * tf * ((h - tf) / 2) ** 2 + 2 * b * tf ** 3 / 12) / (h / 2)
    rho = (2 * 0.95 - 1) ** 2
    out["class-3-bending-beside-shear"] = 0.97 * w_el / (w_el - rho * hw ** 2 * tw / 4)
    n_rows, p1, p2, e1, e2, d0, t, fu, fy = 3, 70.0, 70.0, 40.0, 40.0, 22.0, 10.0, 360.0, 235.0
    face = e1 + 2 * p1 - 2.5 * d0
    out["fin-plate-two-lines"] = 250e3 / (0.5 * fu * (p2 + e2 - 1.5 * d0) * t / GM2 + fy * face * t / math.sqrt(3))
    out["fin-plate-web-bearing"] = 250e3 / 3 / ((2.5) * min(70 / 66 - 0.25, 1.0) * 360 * 20 * 6.2 / GM2)
    out["fin-plate-shear"] = 200e3 / min(220 * 8 * 235 / 1.27 / math.sqrt(3), (220 - 66) * 8 * 360 / math.sqrt(3) / GM2)
    out["flange-holes"] = 0.97 * 235 / (0.9 * (240 - 2 * 22) / 240 * 360 / GM2)
    out["weak-axis-beside-shear"] = 0.97 / (1 - (2 * 0.95 - 1) ** 2)
    h, b, tw, tf, r = 200.0, 240.0, 10.0, 17.0, 21.0
    hw, fillet = h - 2 * tf, (1 - math.pi / 4) * r * r
    lever = hw / 2 - (10 - 3 * math.pi) / (12 - 3 * math.pi) * r
    out["lower-section-iy"] = (b * h ** 3 - (b - tw) * hw ** 3) / 12 + 4 * ((1 / 3 - math.pi / 16 - 1 / (9 * (4 - math.pi))) * r ** 4 + fillet * lever ** 2)
    out["screw-pull-over"] = 4 * 0.016 * 0.00075 * 360e6 / GM2
    out["rivet-near-the-edge"] = 6000.0 / 4 / (400e6 * 1.5 * 0.0048 * 0.001 / (1.2 * GM2))
    plastic = lambda height: b * tf * (height - tf) + tw * (height - 2 * tf) ** 2 / 4 + 4 * fillet * ((height - 2 * tf) / 2 - (10 - 3 * math.pi) / (12 - 3 * math.pi) * r)
    out["lower-section-bending"] = 0.9 * 1053e3 / plastic(200.0)
    return out


if __name__ == "__main__":
    print(json.dumps(cases()))
