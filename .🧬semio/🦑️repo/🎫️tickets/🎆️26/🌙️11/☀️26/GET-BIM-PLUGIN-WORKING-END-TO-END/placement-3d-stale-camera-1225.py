"""🔮️ Do the numbers of the 3D placement probe on 1223f follow from the probe projecting with a stale perspective camera while the window draws (and the host picks) orthographically?
Own vector algebra only. Fits distance and scale of the stale camera (and a screen offset, which comes out zero) to the six measured coordinates. usage: python3 -I placement-3d-stale-camera-1225.py"""

import math
import random

TURN = 30.0
EYE = (0.9, -1.1, 0.8)
MEASURED = [((3.0, 2.0), (2.86, 1.96)), ((3.0, 4.0), (None, 3.81)), ((5.0, 0.0), (4.71, None)), ((2.0, 1.5), (1.96, 1.52))]


def unit(a):
    length = math.hypot(*a)
    return tuple(v / length for v in a)


def dot(a, b):
    return sum(i * j for i, j in zip(a, b))


BACK = unit(EYE)
RIGHT = unit((-BACK[1], BACK[0], 0.0))
UP = (BACK[1] * RIGHT[2] - BACK[2] * RIGHT[1], BACK[2] * RIGHT[0] - BACK[0] * RIGHT[2], BACK[0] * RIGHT[1] - BACK[1] * RIGHT[0])
COS, SIN = math.cos(TURN), math.sin(TURN)


def world(x, y, z=0.0):
    east, north = x - 4.0, y - 3.0
    return (COS * east - SIN * north, SIN * east + COS * north, z - 1.5)


def stale_perspective(point, distance):
    spread = distance / (distance - dot(point, BACK))
    return dot(point, RIGHT) * spread, dot(point, UP) * spread


def orthographic_pick(across, upward):
    start = tuple(across * RIGHT[i] + upward * UP[i] for i in range(3))
    travel = (-1.5 - start[2]) / BACK[2]
    found = tuple(start[i] + travel * BACK[i] for i in range(3))
    return (COS * found[0] + SIN * found[1] + 4.0, -SIN * found[0] + COS * found[1] + 3.0)


def predicted(model, plan, height=0.0):
    distance, scale, across, upward = model
    seen = stale_perspective(world(plan[0], plan[1], height), distance)
    return orthographic_pick(seen[0] * scale + across, seen[1] * scale + upward)


def error(model):
    return sum((found - wanted) ** 2 for plan, target in MEASURED for found, wanted in zip(predicted(model, plan), target) if wanted is not None)


random.seed(1)
best = [25.0, 1.0, 0.0, 0.0]
low = error(best)
for step in range(100000):
    size = max(0.002, 1 - step / 100000)
    trial = [min(max(best[0] + random.gauss(0, 5 * size), 12), 80), best[1] + random.gauss(0, 0.05 * size), best[2] + random.gauss(0, 0.3 * size), best[3] + random.gauss(0, 0.3 * size)]
    value = error(trial)
    if value < low:
        best, low = trial, value
count = sum(wanted is not None for _, target in MEASURED for wanted in target)
print("distance %.1f m, scale %.3f, offset (%.2f, %.2f), rms %.3f m" % (*best, math.sqrt(low / count)))
for plan, target in MEASURED:
    print("aimed", plan, "measured", target, "predicted", tuple(round(v, 2) for v in predicted(best, plan)))
for side in (0.15, -0.15):
    print("aimed at the face y =", side, "one metre up: the floor point under that pixel is", tuple(round(v, 2) for v in predicted(best, (5.0, side), 1.0)))
