"""ISO 7730 Annex D reference program, written from the standard, to cross-check `comfort::pmv`."""
import math


def pmv(ta, tr, vel, rh, met, clo, wme=0.0):
    pa = rh * 10 * math.exp(16.6536 - 4030.183 / (ta + 235))
    icl = 0.155 * clo
    m = met * 58.15
    mw = m - wme * 58.15
    fcl = 1 + 1.29 * icl if icl <= 0.078 else 1.05 + 0.645 * icl
    hcf = 12.1 * math.sqrt(vel)
    taa, tra = ta + 273, tr + 273
    tcla = taa + (35.5 - ta) / (3.5 * icl + 0.1)
    p1 = icl * fcl
    p2, p3, p4 = p1 * 3.96, p1 * 100, p1 * taa
    p5 = 308.7 - 0.028 * mw + p2 * (tra / 100) ** 4
    xn, xf = tcla / 100, tcla / 50
    for _ in range(150):
        if abs(xn - xf) <= 0.000015:
            break
        xf = (xf + xn) / 2
        hcn = 2.38 * abs(100 * xf - taa) ** 0.25
        hc = max(hcf, hcn)
        xn = (p5 + p4 * hc - p2 * xf**4) / (100 + p3 * hc)
    tcl = 100 * xn - 273
    hl1 = 3.05e-3 * (5733 - 6.99 * mw - pa)
    hl2 = 0.42 * (mw - 58.15) if mw > 58.15 else 0
    hl3 = 1.7e-5 * m * (5867 - pa)
    hl4 = 0.0014 * m * (34 - ta)
    hl5 = 3.96 * fcl * (xn**4 - (tra / 100) ** 4)
    hl6 = fcl * hc * (tcl - ta)
    ts = 0.303 * math.exp(-0.036 * m) + 0.028
    return ts * (mw - hl1 - hl2 - hl3 - hl4 - hl5 - hl6)


ISO_7730_TABLE_D1 = [
    (22, 22, 0.10, 60, 1.2, 0.5, -0.75), (27, 27, 0.10, 60, 1.2, 0.5, 0.77), (27, 27, 0.30, 60, 1.2, 0.5, 0.44),
    (23.5, 25.5, 0.10, 60, 1.2, 0.5, -0.01), (23.5, 25.5, 0.30, 60, 1.2, 0.5, -0.55), (19, 19, 0.10, 40, 1.2, 1.0, -0.60),
    (23.5, 23.5, 0.30, 40, 1.2, 1.0, 0.12), (23, 21, 0.10, 40, 1.2, 1.0, 0.05),
    (22, 22, 0.10, 60, 1.6, 0.5, 0.05), (27, 27, 0.10, 60, 1.6, 0.5, 1.17), (27, 27, 0.30, 60, 1.6, 0.5, 0.95),
]

if __name__ == "__main__":
    for ta, tr, vel, rh, met, clo, expected in ISO_7730_TABLE_D1:
        value = pmv(ta, tr, vel, rh, met, clo)
        print(ta, tr, vel, rh, met, clo, expected, round(value, 3), "ok" if abs(value - expected) < 0.05 else "DIFF")
