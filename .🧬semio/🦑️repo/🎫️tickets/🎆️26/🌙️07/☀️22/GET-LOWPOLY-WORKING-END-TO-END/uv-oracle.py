import json, sys
from pathlib import Path
import numpy as np

live = Path(__file__).resolve()
root = Path(str(live).split("/.🧬semio/")[0])
out = root / "🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/🧰️uv-tools.json"

def f32(a):
    return [float(np.float32(v)) for v in a]

def transform(points, pivot, translate, angle, scale):
    c, s = np.cos(angle), np.sin(angle)
    r = np.array([[c, -s], [s, c]])
    return (r @ np.diag(scale) @ (points - pivot).T).T + pivot + translate

quad = np.array([[0.1, 0.1], [0.3, 0.1], [0.3, 0.2], [0.1, 0.2]])
transforms = []
for name, pivot, translate, angle, scale in [
    ("move", [0, 0], [0.25, 0.5], 0.0, [1, 1]),
    ("rotate", [0.2, 0.15], [0, 0], np.pi / 2, [1, 1]),
    ("scale", [0.1, 0.1], [0, 0], 0.0, [2, 3]),
    ("mirror", [0.2, 0.15], [0, 0], 0.0, [-1, 1]),
    ("combined", [0.2, 0.15], [0.05, -0.02], 0.4, [1.5, 0.5]),
]:
    transforms.append({"name": name, "pivot": pivot, "translate": translate, "angle": float(angle), "scale": scale, "expected": [f32(p) for p in transform(quad, np.array(pivot, float), np.array(translate, float), angle, scale)]})

squares = [np.array([[x, y], [x + w, y], [x + w, y + h], [x, y + h]]) for x, y, w, h in [(0.05, 0.1, 0.1, 0.2), (0.4, 0.3, 0.2, 0.1), (0.75, 0.55, 0.15, 0.15)]]
aligned = {}
for name, axis, pick in [("left", 0, "low"), ("right", 0, "high"), ("bottom", 1, "low"), ("top", 1, "high"), ("centerU", 0, "mid"), ("centerV", 1, "mid")]:
    low = min(s[:, axis].min() for s in squares)
    high = max(s[:, axis].max() for s in squares)
    moved = []
    for s in squares:
        shift = np.zeros(2)
        if pick == "low":
            shift[axis] = low - s[:, axis].min()
        elif pick == "high":
            shift[axis] = high - s[:, axis].max()
        else:
            shift[axis] = (low + high) / 2 - (s[:, axis].min() + s[:, axis].max()) / 2
        moved.append([f32(p) for p in s + shift])
    aligned[name] = moved

distributed = {}
for name, axis in [("u", 0), ("v", 1)]:
    order = sorted(range(3), key=lambda i: squares[i][:, axis].mean())
    used = sum(np.ptp(s[:, axis]) for s in squares)
    gap = (squares[order[-1]][:, axis].max() - squares[order[0]][:, axis].min() - used) / 2
    cursor = squares[order[0]][:, axis].min()
    moved = [None] * 3
    for i in order:
        shift = np.zeros(2)
        shift[axis] = cursor - squares[i][:, axis].min()
        cursor += np.ptp(squares[i][:, axis]) + gap
        moved[i] = [f32(p) for p in squares[i] + shift]
    distributed[name] = moved

positions = np.array([[-1.0, -0.5, 0.0], [1.0, -0.5, 0.0], [1.0, 0.5, 0.0], [-1.0, 0.5, 0.0]])
planar = (positions[:, :2] - positions[:, :2].min(0)) / np.ptp(positions[:, :2], axis=0).max()
eye, fov = np.array([0.5, 0.25, 3.0]), 40.0
forward = -eye / np.linalg.norm(eye)
right = np.cross(forward, [0, 1, 0]); right /= np.linalg.norm(right)
up = np.cross(right, forward)
rel = positions - eye
view = np.stack([rel @ right, rel @ up], 1) / (rel @ forward)[:, None] / np.tan(np.radians(fov) / 2)
camera = (view - view.min(0)) / np.ptp(view, axis=0).max()

data = {
    "quad": [f32(p) for p in quad],
    "squares": [[f32(p) for p in s] for s in squares],
    "transforms": transforms,
    "align": aligned,
    "distribute": distributed,
    "snap": {"texels": 16, "points": [[0.1, 0.49], [0.52, 0.03]], "expected": [f32(p) for p in np.round(np.array([[0.1, 0.49], [0.52, 0.03]]) * 16) / 16]},
    "projection": {"positions": positions.tolist(), "planar": [f32(p) for p in planar], "eye": eye.tolist(), "target": [0, 0, 0], "up": [0, 1, 0], "fov": fov, "camera": [f32(p) for p in camera]},
    "charts": [
        {"name": "box", "margin": 0.0078125, "islands": 6},
        {"name": "box", "margin": 0.05, "islands": 6},
        {"name": "cylinder", "margin": 0.0078125},
        {"name": "sphere", "margin": 0.0078125},
        {"name": "cone", "margin": 0.0078125},
    ],
}
out.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n")
print(out)
