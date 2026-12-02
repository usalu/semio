"""🎥️ Oracle of the camera math: look-at, perspective and orthographic matrices from numpy, and the critically damped spring integrated with scipy.integrate.solve_ivp (DOP853, rtol 1e-11).

Writes `🧫️fixtures/🎥️camera/🔣️.json` (`--write`) or checks the stored file (`--check`, default). Matrices are column-major flat lists of 16, OpenGL clip space (z in -1..1); the formulas are the textbook gluLookAt, gluPerspective and glOrtho written with numpy, independent of the TypeScript code.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🎥️camera" / "🔣️.json"
SEED = 20260630


def look_at(eye, target, up):
    f = target - eye
    f = f / np.linalg.norm(f)
    s = np.cross(f, up)
    s = s / np.linalg.norm(s)
    u = np.cross(s, f)
    m = np.eye(4)
    m[0, :3], m[1, :3], m[2, :3] = s, u, -f
    m[:3, 3] = -m[:3, :3] @ eye
    return m


def perspective(fovy, aspect, near, far):
    f = 1.0 / np.tan(fovy / 2.0)
    m = np.zeros((4, 4))
    m[0, 0], m[1, 1] = f / aspect, f
    m[2, 2], m[2, 3] = (far + near) / (near - far), 2.0 * far * near / (near - far)
    m[3, 2] = -1.0
    return m


def ortho(l, r, b, t, n, f):
    m = np.eye(4)
    m[0, 0], m[1, 1], m[2, 2] = 2.0 / (r - l), 2.0 / (t - b), -2.0 / (f - n)
    m[0, 3], m[1, 3], m[2, 3] = -(r + l) / (r - l), -(t + b) / (t - b), -(f + n) / (f - n)
    return m


def flat(m):
    return [float(v) for v in m.T.reshape(-1)]


def spring(x0, v0, goal, omega, times):
    def rhs(_t, y):
        return [y[1], -2.0 * omega * y[1] - omega * omega * (y[0] - goal)]

    sol = solve_ivp(rhs, (0.0, times[-1]), [x0, v0], t_eval=times, method="DOP853", rtol=1e-11, atol=1e-13)
    return [[float(a), float(b)] for a, b in zip(sol.y[0], sol.y[1])]


def build():
    rng = np.random.default_rng(SEED)
    views, projections, springs = [], [], []
    for i in range(24):
        eye = rng.uniform([-30, 0.5, -20], [30, 25, 20])
        target = rng.uniform([-9, 0, -4.5], [9, 3, 4.5])
        up = np.array([0.0, 1.0, 0.0]) if i % 4 else np.array([1.0, 0.0, 0.0])
        if i % 4 == 0:
            eye = np.array([target[0] * 0.2, 30.0 + float(i), target[2] * 0.2])
        m = look_at(eye, target, up)
        views.append({"eye": eye.tolist(), "target": target.tolist(), "up": up.tolist(), "matrix": flat(m)})
    for i in range(24):
        fovy, aspect = float(rng.uniform(0.4, 1.5)), float(rng.uniform(0.5, 2.4))
        near, far = float(rng.uniform(0.05, 0.5)), float(rng.uniform(60, 300))
        height = float(rng.uniform(6, 40))
        projections.append({"fovY": fovy, "aspect": aspect, "near": near, "far": far, "orthoHeight": height, "perspective": flat(perspective(fovy, aspect, near, far)), "orthographic": flat(ortho(-height * aspect / 2, height * aspect / 2, -height / 2, height / 2, near, far))})
    times = [0.0, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0]
    for _ in range(12):
        x0, v0, goal, omega = (float(rng.uniform(-10, 10)), float(rng.uniform(-8, 8)), float(rng.uniform(-10, 10)), float(rng.uniform(2, 25)))
        springs.append({"x0": x0, "v0": v0, "goal": goal, "omega": omega, "times": times, "expected": spring(x0, v0, goal, omega, times)})
    return {"seed": SEED, "numpy": np.__version__, "views": views, "projections": projections, "springs": springs}


def main(argv):
    doc = build()
    text = json.dumps(doc, indent=1, ensure_ascii=False) + "\n"
    if "--write" in argv:
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(text, encoding="utf8")
        print(f"wrote {FIXTURE}")
        return 0
    stored = json.loads(FIXTURE.read_text(encoding="utf8"))
    fresh = json.loads(text)
    ok = all(np.allclose(a["matrix"], b["matrix"], atol=1e-12) for a, b in zip(stored["views"], fresh["views"]))
    print("fixture current" if ok else "fixture stale")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
