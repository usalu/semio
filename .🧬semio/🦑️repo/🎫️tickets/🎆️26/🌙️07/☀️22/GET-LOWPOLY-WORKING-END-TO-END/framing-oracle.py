# 🔮️ Independent oracle of the lowpoly framing fixture: the fit distance is solved by bisection on the angle the bounding sphere subtends, not by the implementation's arcsine formula. Usage: python3 -I framing-oracle.py <fixture.json>
import json, math, sys

VIEWS = {"front": (0, -1, 0), "back": (0, 1, 0), "right": (1, 0, 0), "left": (-1, 0, 0), "top": (0, 0, 1), "bottom": (0, 0, -1)}

def unit(v):
    n = math.hypot(*v)
    return [c / n for c in v]

def fit_distance(radius, fov):
    low, high = radius * 1.000001, radius * 1e4
    for _ in range(200):
        mid = (low + high) / 2
        subtended = 2 * math.atan2(radius, math.sqrt(mid * mid - radius * radius))
        low, high = (mid, high) if subtended > math.radians(fov) else (low, mid)
    return low

def frame(points, position, target, fov):
    lows = [min(p[i] for p in points) for i in range(3)]
    highs = [max(p[i] for p in points) for i in range(3)]
    center = [(a + b) / 2 for a, b in zip(lows, highs)]
    radius = max(math.dist(lows, highs) / 2, 0.25)
    direction = unit([a - b for a, b in zip(position, target)])
    reach = fit_distance(radius, fov) * 1.1
    return [c + d * reach for c, d in zip(center, direction)], center

def main(path):
    data = json.load(open(path, encoding="utf-8"))
    bad = 0
    for row in data["views"]:
        r = max(math.dist(row["position"], row["target"]), 0.1)
        got = [t + d * r for t, d in zip(row["target"], VIEWS[row["view"]])]
        bad += math.dist(got, row["expected"]) > 1e-6
    for row in data["frames"]:
        position, center = frame(row["points"], row["position"], row["target"], row["fov"])
        bad += math.dist(position, row["expectedPosition"]) > 1e-6 or math.dist(center, row["expectedTarget"]) > 1e-6
    print("oracle mismatches:", bad)
    sys.exit(1 if bad else 0)

main(sys.argv[1])
