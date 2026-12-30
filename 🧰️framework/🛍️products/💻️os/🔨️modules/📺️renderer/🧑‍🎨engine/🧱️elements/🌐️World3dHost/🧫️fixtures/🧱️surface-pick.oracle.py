"""🔮️ Writes `🧱️surface-pick.json` from plain vector algebra, without any code of ours or of three.js: the pixel a world point is painted at, where the ray of that pixel enters a turned box
(slab test in the box's own frame, the section keeping dot(p - origin, normal) <= 0) and where it meets the floor. `python3 -I 🧱️surface-pick.oracle.py` rewrites it, `--check` compares."""

import json
import math
import sys
from pathlib import Path

WIDTH, HEIGHT = 1400, 900
TARGET = (10.0, 12.0, 543.5)
POSITION = (TARGET[0] + 11.0, TARGET[1] - 13.4, TARGET[2] + 9.8)
FOV, HALF_HEIGHT, FLOOR = 50.0, 11.5, 542.0
TURN = -1.4159265358979312
ORIGIN = (6.0, 9.0, FLOOR)
WALL = ((0.0, -0.15, 0.0), (8.0, 0.15, 3.0))


def sub(a, b):
    return tuple(i - j for i, j in zip(a, b))


def add(*vectors):
    return tuple(sum(parts) for parts in zip(*vectors))


def scaled(a, s):
    return tuple(i * s for i in a)


def dot(a, b):
    return sum(i * j for i, j in zip(a, b))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    return scaled(a, 1 / math.sqrt(dot(a, a)))


BACK = unit(sub(POSITION, TARGET))
RIGHT = unit(cross((0.0, 0.0, 1.0), BACK))
UP = cross(BACK, RIGHT)


def turned(point, angle):
    c, s = math.cos(angle), math.sin(angle)
    return (c * point[0] - s * point[1], s * point[0] + c * point[1], point[2])


def world(point):
    return add(turned(point, TURN), ORIGIN)


def pixel(camera, point):
    d = sub(point, POSITION)
    if camera == "orthographic":
        x, y = dot(d, RIGHT) / (HALF_HEIGHT * WIDTH / HEIGHT), dot(d, UP) / HALF_HEIGHT
    else:
        spread = -dot(d, BACK) * math.tan(math.radians(FOV / 2))
        x, y = dot(d, RIGHT) / (spread * WIDTH / HEIGHT), dot(d, UP) / spread
    return ((x + 1) / 2 * WIDTH, (1 - y) / 2 * HEIGHT)


def ray(camera, at):
    x, y = at[0] / WIDTH * 2 - 1, 1 - at[1] / HEIGHT * 2
    if camera == "orthographic":
        return add(POSITION, scaled(RIGHT, x * HALF_HEIGHT * WIDTH / HEIGHT), scaled(UP, y * HALF_HEIGHT)), scaled(BACK, -1)
    spread = math.tan(math.radians(FOV / 2))
    return POSITION, unit(add(scaled(BACK, -1), scaled(RIGHT, x * spread * WIDTH / HEIGHT), scaled(UP, y * spread)))


def floor_hit(camera, at):
    origin, direction = ray(camera, at)
    return add(origin, scaled(direction, (FLOOR - origin[2]) / direction[2]))


def box_hit(camera, at, section):
    """📦️ The first point of the pixel's ray on a face of the wall that the section keeps."""
    origin, direction = ray(camera, at)
    local, towards = turned(sub(origin, ORIGIN), -TURN), turned(direction, -TURN)
    hits = []
    for axis in range(3):
        for bound in (WALL[0][axis], WALL[1][axis]):
            if abs(towards[axis]) < 1e-12:
                continue
            t = (bound - local[axis]) / towards[axis]
            found = add(local, scaled(towards, t))
            if t > 0 and all(WALL[0][k] - 1e-9 <= found[k] <= WALL[1][k] + 1e-9 for k in range(3) if k != axis):
                hit = add(origin, scaled(direction, t))
                if section is None or dot(sub(hit, section["origin"]), section["normal"]) <= 1e-6:
                    hits.append((t, hit))
    return min(hits)[1] if hits else None


def near_face():
    return -0.15 if dot(turned((0.0, 1.0, 0.0), TURN), BACK) < 0 else 0.15


def fixture():
    face = near_face()
    cut = {"origin": [0.0, 0.0, FLOOR + 0.9], "normal": [0.0, 0.0, 1.0]}
    rows = []
    for camera in ("orthographic", "perspective"):
        aims = [("door-on-wall-face", world((5.0, face, 1.0)), None), ("near-the-wall-end", world((7.6, face, 2.4)), None), ("cut-below-the-click", world((5.0, face, 1.0)), cut), ("beside-the-model", world((5.0, -6.0, 0.0)), None)]
        for name, aim, section in aims:
            at = pixel(camera, aim)
            surface = box_hit(camera, at, section)
            rows.append({"id": f"{camera}-{name}", "projection": camera, "pointer": list(at), "section": section, "surface": None if surface is None else list(surface), "floor": list(floor_hit(camera, at))})
        for name, plan in (("floor-3-2", (3.0, 2.0, 0.0)), ("floor-3-4", (3.0, 4.0, 0.0))):
            at = pixel(camera, world(plan))
            surface = box_hit(camera, at, None)
            rows.append({"id": f"{camera}-{name}", "projection": camera, "pointer": list(at), "section": None, "surface": None if surface is None else list(surface), "floor": list(world(plan))})
    corners = [[WALL[(i >> k) & 1][k] for k in range(3)] for i in range(8)]
    quads = ((0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5))
    return {
        "viewport": {"width": WIDTH, "height": HEIGHT},
        "camera": {"position": list(POSITION), "target": list(TARGET), "up": [0, 0, 1], "fov": FOV, "halfHeight": HALF_HEIGHT},
        "floor": FLOOR,
        "mesh": {"id": "wall", "positions": [v for corner in corners for v in corner], "indices": [q[i] for q in quads for i in (0, 1, 2, 0, 2, 3)]},
        "instance": {"id": "w-south", "meshId": "wall", "position": list(ORIGIN), "rotation": [0.0, 0.0, math.sin(TURN / 2), math.cos(TURN / 2)], "scale": [1, 1, 1]},
        "cases": rows,
    }


def close(a, b):
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(close(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(map(close, a, b))
    return abs(a - b) < 1e-9 if isinstance(a, float) else a == b


if __name__ == "__main__":
    path = Path(__file__).with_name("🧱️surface-pick.json")
    if "--check" in sys.argv:
        sys.exit(0 if close(fixture(), json.loads(path.read_text(encoding="utf-8"))) else 1)
    path.write_text(json.dumps(fixture(), indent=1) + "\n", encoding="utf-8")
