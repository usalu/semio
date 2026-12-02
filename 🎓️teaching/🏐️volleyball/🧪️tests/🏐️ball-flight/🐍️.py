"""🏐️ Oracle of the ball flight: the same force model as the TypeScript module, integrated with scipy.integrate.solve_ivp (DOP853, rtol 1e-10, atol 1e-12).

Writes `🧫️fixtures/🏐️ball-flight/🔣️.json` (`--write`) or checks the stored file (`--check`, default); the catalog is validated against its JSON Schema with jsonschema.
Frame: the canonical frame of the subject (x along the court toward the opponent, y up, z right of a player facing the net); the launches are drawn in the draw frame (across, along, up) and mapped by `frame`, which keeps the seeded sequence stable.
Model: (m + ρV/2) a = (m − ρV) g + ½ρA[−Cd s v + CL s (ω̂×v) + Cf/(1+(S/S0)²) s² (sin φ1 e1 + κ sin φ2 e2)], dω/dt = −k ω|ω|, dφ1/dt = 2π St s/(2r), dφ2 = ratio dφ1.
"""
import json
import math
import sys
from importlib.metadata import version
from pathlib import Path

import numpy as np
try:
    from jsonschema import Draft202012Validator
except ImportError:
    Draft202012Validator = None
from scipy.integrate import solve_ivp

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🏐️ball-flight" / "🔣️.json"
CATALOG = ROOT / "🗂️catalog" / "🏐️balls" / "🔣️.json"
SCHEMA = ROOT / "🧬️schema" / "🏐️ball" / "🔣️.json"
G, RHO, NU = 9.80665, 1.204, 1.516e-5
RTOL = 1e-9


def models():
    catalog = json.loads(CATALOG.read_text(encoding="utf8"))
    if Draft202012Validator:
        Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf8"))).validate(catalog)
    out = {}
    for b in catalog["balls"]:
        a, s = b["aerodynamics"], b["surfaces"]
        out[b["id"]] = {
            "radiusM": b["circumference"]["nominal"] / (2 * math.pi), "massKg": b["mass"]["nominal"],
            "cdSubcritical": a["dragSubcritical"]["value"], "cdSupercritical": a["dragSupercritical"]["value"],
            "reynoldsLow": a["reynoldsCriticalLow"]["value"], "reynoldsHigh": a["reynoldsCriticalHigh"]["value"],
            "liftSlope": a["liftSpinSlope"]["value"], "liftSaturation": a["liftSaturation"]["value"],
            "floatAmplitude": a["floatAmplitude"]["value"], "floatStrouhal": a["floatStrouhal"]["value"], "floatRatio": a["floatFrequencyRatio"]["value"],
            "floatSpinCutoff": a["floatSpinCutoff"]["value"], "spinTorque": a["spinTorque"]["value"],
            "floor": {k: s["floor"][k]["value"] for k in ("restitution", "friction", "sink")}, "sand": {k: s["sand"][k]["value"] for k in ("restitution", "friction", "sink")},
        }
    return out


def smoothstep(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def rhs_factory(m, rho, wind, kappa):
    r = m["radiusM"]
    area = math.pi * r * r
    vol = 4 / 3 * math.pi * r ** 3
    m_eff = m["massKg"] + 0.5 * rho * vol
    g_eff = G * (m["massKg"] - rho * vol) / m_eff
    k_torque = 3 * math.pi * rho * m["spinTorque"] * r ** 3 / (4 * m["massKg"])
    lo, hi = math.log(m["reynoldsLow"]), math.log(m["reynoldsHigh"])
    q = 0.5 * rho * area

    def rhs(_, y):
        v = y[3:6] - wind
        w_vec = y[6:9]
        s = np.linalg.norm(v)
        w = np.linalg.norm(w_vec)
        f = np.zeros(3)
        if s > 1e-9:
            re = 2 * r * s / NU
            t = smoothstep((math.log(max(re, 1.0)) - lo) / (hi - lo))
            cd = m["cdSubcritical"] + (m["cdSupercritical"] - m["cdSubcritical"]) * t
            f += -q * cd * s * v
            if w > 1e-12:
                cl_s = r * w * s / (m["liftSlope"] * r * w + m["liftSaturation"] * s)
                f += q * cl_s * np.cross(w_vec / w, v)
            spin = r * w / s
            amp = q * s * s * m["floatAmplitude"] / (1 + (spin / m["floatSpinCutoff"]) ** 2)
            if amp > 0:
                u = v / s
                e1 = np.cross([0.0, 1.0, 0.0], u)
                if np.linalg.norm(e1) < 1e-6:
                    e1 = np.cross([1.0, 0.0, 0.0], u)
                e1 = e1 / np.linalg.norm(e1)
                e2 = np.cross(u, e1)
                f += amp * math.sin(y[9]) * e1 + amp * kappa * math.sin(y[10]) * e2
        dphi = 2 * math.pi * m["floatStrouhal"] * s / (2 * r)
        acc = f / m_eff - np.array([0.0, g_eff, 0.0])
        return np.concatenate([y[3:6], acc, -k_torque * w * w_vec, [dphi, dphi * m["floatRatio"]]])

    return rhs


def case(models_by_id, rng, index, kind):
    ball = "fivb-beach" if kind == "beach-wind" else "fivb-indoor"
    u = lambda a, b: float(rng.uniform(a, b))
    wind = [0.0, 0.0, 0.0]
    if kind == "float-serve":
        pos, speed, elev = [u(-3, 3), -9.0, u(2.8, 3.2)], u(15, 22), u(2, 8)
        spin = [u(-3, 3), u(-3, 3), u(-3, 3)]
    elif kind == "topspin-serve":
        pos, speed, elev = [u(-3, 3), -9.0, u(2.8, 3.2)], u(20, 26), u(0, 7)
        spin = [-u(60, 110), u(-5, 5), u(-5, 5)]
    elif kind == "jump-serve":
        pos, speed, elev = [u(-3, 3), -10.0, u(3.0, 3.4)], u(24, 30), u(-4, 5)
        spin = [-u(110, 160), u(-8, 8), u(-8, 8)]
    elif kind == "high-set":
        pos, speed, elev = [u(-4, 4), u(-6, -2), u(1.8, 2.6)], u(8, 10.5), u(55, 72)
        spin = [u(-6, 6), u(-6, 6), u(-6, 6)]
    elif kind == "spike":
        pos, speed, elev = [u(-4, 4), u(-3, -0.5), u(3.0, 3.5)], u(18, 30), -u(8, 35)
        spin = [-u(40, 90), u(-12, 12), u(-12, 12)]
    elif kind == "sky-ball":
        pos, speed, elev = [u(-3, 3), -9.0, u(1.5, 2.2)], u(21, 26), u(68, 80)
        spin = [u(-10, 10), u(-10, 10), u(-10, 10)]
    else:
        pos, speed, elev = [u(-3, 3), -8.0, u(2.6, 3.0)], u(13, 20), u(3, 14)
        spin = [u(-6, 6), u(-6, 6), u(-6, 6)] if index % 2 else [-u(25, 55), u(-5, 5), u(-5, 5)]
        wind = [u(-6, 6), u(-6, 6), u(-1, 1)]
    az = math.radians(u(-8, 8))
    el = math.radians(elev)
    vel = [speed * math.cos(el) * math.sin(az), speed * math.cos(el) * math.cos(az), speed * math.sin(el)]
    phase1, phase2, vertical = float(rng.uniform(0, 2 * math.pi)), float(rng.uniform(0, 2 * math.pi)), float(rng.uniform(0.4, 0.8))
    frame = lambda v: [v[1], v[2], v[0]]
    return {"id": f"{kind}-{index}", "kind": kind, "ball": ball, "position": frame(pos), "velocity": frame(vel), "angularVelocity": frame(spin), "wind": frame(wind), "airDensity": RHO,
            "wake": {"phase1": phase1, "phase2": phase2, "vertical": vertical}}


def integrate(c, m):
    duration = 1.4 if c["kind"] in ("float-serve", "topspin-serve", "jump-serve", "spike") else 2.5
    times = [round(duration * i / 14, 12) for i in range(1, 15)]
    y0 = np.array(c["position"] + c["velocity"] + c["angularVelocity"] + [c["wake"]["phase1"], c["wake"]["phase2"]])
    sol = solve_ivp(rhs_factory(m, c["airDensity"], np.array(c["wind"]), c["wake"]["vertical"]), (0, duration), y0, method="DOP853", t_eval=times, rtol=1e-10, atol=1e-12)
    return times, sol.y.T


def build():
    by_id = models()
    rng = np.random.default_rng(20261130)
    kinds = [("float-serve", 4), ("topspin-serve", 3), ("jump-serve", 3), ("high-set", 3), ("spike", 3), ("sky-ball", 3), ("beach-wind", 4)]
    cases = []
    for kind, count in kinds:
        for i in range(count):
            c = case(by_id, rng, i, kind)
            times, ys = integrate(c, by_id[c["ball"]])
            c["times"] = times
            c["expected"] = {"position": ys[:, 0:3].tolist(), "velocity": ys[:, 3:6].tolist(), "angularVelocity": ys[:, 6:9].tolist()}
            cases.append(c)
    return {"case": "🏐️ball-flight", "models": by_id, "cases": cases, "oracle": {"tool": "scipy.integrate.solve_ivp", "method": "DOP853", "rtol": 1e-10, "atol": 1e-12, "version": version("scipy"), "numpy": version("numpy")}}


def close(a, b):
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(close(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(close(x, y) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and not isinstance(a, bool):
        return abs(a - b) <= RTOL * max(1.0, abs(a), abs(b))
    return a == b


def main():
    doc = build()
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    if mode == "--write":
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
        print("wrote", FIXTURE)
        return
    if not close(json.loads(FIXTURE.read_text(encoding="utf8")), doc):
        print("MISMATCH 🏐️ball-flight")
        sys.exit(1)
    print("OK 🏐️ball-flight", doc["oracle"]["tool"], doc["oracle"]["version"])


main()
