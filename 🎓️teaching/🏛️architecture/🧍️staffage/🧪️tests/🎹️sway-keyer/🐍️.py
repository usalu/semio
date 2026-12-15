"""🎹️ Oracle of the sway keyer: numpy rebuilds the contact intervals from a fine on/off grid of the declared spans (with the wrap of a looping clip), the weights with a polynomial smoother step, the stance target, the fore-aft target of the loaded anchors, the cart-table centre of mass (real FFT) and the hip abduction with arcsin, independently of the keyer.

@see https://numpy.org/doc/stable/reference/generated/numpy.polyval.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DOC = json.loads((ROOT / "🧫️fixtures/🎹️sway-keyer/🔣️.json").read_text(encoding="utf-8"))
D = DOC["durationS"]
FEET = ["foot-l", "foot-r"]
STEP = 1e-4
GRID = np.arange(-D, 2 * D + STEP / 2, STEP)


def rounded(value):
    return round(float(value), 6) + 0.0


def on_mask(foot):
    mask = np.zeros_like(GRID, dtype=bool)
    for span in DOC["spans"]:
        if DOC["footOf"][span["anchor"]] != foot:
            continue
        for shift in (-D, 0.0, D):
            mask |= (GRID >= span["fromS"] + shift - 1e-9) & (GRID <= span["toS"] + shift + 1e-9)
    return mask


MASKS = {foot: on_mask(foot) for foot in FEET}


def run_of(foot, t):
    mask = MASKS[foot]
    at = int(round((t - GRID[0]) / STEP))
    if not mask[at]:
        return None
    start, end = at, at
    while start > 0 and mask[start - 1]:
        start -= 1
    while end < len(mask) - 1 and mask[end + 1]:
        end += 1
    return GRID[start], GRID[end]


def smoother(u):
    return float(np.polyval([6, -15, 10, 0, 0, 0], np.clip(u, 0, 1)))


def weights(t):
    runs = {foot: run_of(foot, t) for foot in FEET}
    live = {foot: run for foot, run in runs.items() if run is not None}
    w = {foot: 0.0 for foot in FEET}
    if not live:
        return w
    if len(live) == 1:
        w[next(iter(live))] = 1.0
        return w
    lo = max(run[0] for run in live.values())
    hi = min(run[1] for run in live.values())
    rise = smoother((t - lo) / (hi - lo))
    for foot, run in live.items():
        w[foot] = (rise if abs(run[0] - lo) < 1e-6 else 1.0) * (1.0 - rise if abs(run[1] - hi) < 1e-6 else 1.0)
    total = sum(w.values())
    return {foot: value / total for foot, value in w.items()}


def stance_weights(ctx):
    return Outcome([{"t": t, "weights": [rounded(weights(t)[foot]) for foot in FEET]} for t in DOC["times"]])


def stance_target(ctx):
    half = DOC["stepHalfWidthM"]
    placed = np.array([np.clip(DOC["footZM"][foot], -half, half) for foot in FEET])
    return Outcome([{"t": t, "targetM": rounded(DOC["reach"] * np.array([weights(t)[foot] for foot in FEET]) @ placed)} for t in DOC["times"]])


def anchor_weight(anchor, t):
    ramp = DOC["along"]["rampS"]
    best = 0.0
    for span in DOC["spans"]:
        if span["anchor"] != anchor:
            continue
        for shift in (-D, 0.0, D):
            best = max(best, min(smoother((t + shift - span["fromS"]) / ramp + 0.5), smoother((span["toS"] - t - shift) / ramp + 0.5)))
    return best


def along_target(ctx):
    out = []
    for t in DOC["times"]:
        foot_w = weights(t)
        anchors = list(DOC["along"]["anchorXM"])
        w = np.array([foot_w[DOC["footOf"][a]] * anchor_weight(a, t) for a in anchors])
        x = np.array([DOC["along"]["anchorXM"][a] for a in anchors])
        out.append({"t": t, "targetM": rounded(w @ x / w.sum())})
    return Outcome(out)


def hip_abduction(ctx):
    return Outcome([rounded(np.degrees(np.arcsin(shift / DOC["hip"]["legM"]))) for shift in DOC["hip"]["shiftM"]])


def pendulum_centre(ctx):
    half = DOC["stepHalfWidthM"]
    placed = np.array([np.clip(DOC["footZM"][foot], -half, half) for foot in FEET])
    n = 256
    samples = np.array([DOC["reach"] * np.array([weights(D * j / n)[foot] for foot in FEET]) @ placed for j in range(n)])
    omega = 2 * np.pi * np.fft.rfftfreq(n, d=D / n)
    centre = np.fft.irfft(np.fft.rfft(samples) / (1 + DOC["pendulum"]["heightM"] / DOC["pendulum"]["gravityMS2"] * omega**2), n)
    return Outcome([{"j": j, "centreM": rounded(centre[j])} for j in DOC["pendulum"]["indices"]])


def adapter() -> Adapter:
    return Adapter("python").oracle("stance-weights", stance_weights).oracle("stance-target", stance_target).oracle("along-target", along_target).oracle("hip-abduction", hip_abduction).oracle("pendulum-centre", pendulum_centre)
