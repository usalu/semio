#!/usr/bin/env python3
"""🌍️ EN 1998: recomputes the edits of the web page by hand formulas (EN 1998-1 4.3.3.2 lateral force method, 4.3.3.2.4 torsion factor 1.3, 4.4.2.2 second order, 4.4.3.2 drift). Reads the table on stdin."""
import json
import sys

PERMANENT = [2334780.0, 2251395.0, 2168010.0, 2001240.0]
IMPOSED = [1716750.0, 1655437.5, 1594125.0, 1177200.0]
DRIFT = [0.008, 0.009, 0.010, 0.011]
STOREY_RESISTANCE = 400000.0


def utilisations(s_ap_r: float, ground_storey_m: float, resistance_x_n: float) -> dict[str, float]:
    heights = [ground_storey_m, 3.5, 3.5, 3.5]
    levels = [sum(heights[: i + 1]) for i in range(4)]
    weights = [g + 0.3 * q for g, q in zip(PERMANENT, IMPOSED)]
    masses = [(g + (1.0 if i == 3 else 0.8) * 0.3 * q) / 9.81 for i, (g, q) in enumerate(zip(PERMANENT, IMPOSED))]
    a_g, soil, corner, behaviour = s_ap_r / 2.5, 1.25, 0.25, 4.5 * 1.3
    period = 0.075 * levels[-1] ** 0.75
    ordinate = max(a_g * soil * 2.5 / behaviour * corner / period, 0.2 * a_g)
    base = ordinate * sum(masses) * (0.85 if period <= 2 * corner else 1.0)
    moments = [m * z for m, z in zip(masses, levels)]
    shears = [base * sum(moments[i:]) / sum(moments) for i in range(4)]
    out = {"sys-x.baseShear": base / resistance_x_n, "sys-y.baseShear": base / 1200000.0}
    for i in range(4):
        theta = sum(weights[i:]) * DRIFT[i] / (shears[i] * heights[i])
        amplification = 1 / (1 - theta) if theta > 0.1 else 1.0
        out[f"sys-x.storeyForces.s{i + 1}"] = shears[i] * 1.3 * amplification / STOREY_RESISTANCE
        out[f"sys-x.pdelta.s{i + 1}"] = theta / 0.2
        out[f"sys-x.drift.s{i + 1}"] = DRIFT[i] * 0.5 / (0.0075 * heights[i])
    return out


def main() -> None:
    table = json.load(sys.stdin)
    opened = {"site.sApR": 1.5, "heightM": 3.5, "baseShearResistanceN": 1200000.0}
    wrong = []
    for name, changes, expected in [("opened", {}, table["opened"])] + [(e["id"], {k: e["after"] for k in opened if e["path"].endswith(k)}, e["utilisation"]) for e in table["edits"]]:
        found = utilisations(*{**opened, **changes}.values())
        wrong += [f"{name} {row}: {found[row]:.5f} instead of {value}" for row, value in zip(table["rows"], expected) if abs(found[row] - value) > 6e-5]
    json.dump({"ok": not wrong, "wrong": wrong}, sys.stdout)


if __name__ == "__main__":
    main()
