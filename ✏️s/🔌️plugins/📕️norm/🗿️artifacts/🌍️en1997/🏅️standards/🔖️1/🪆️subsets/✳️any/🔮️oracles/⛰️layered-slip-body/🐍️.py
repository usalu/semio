"""⛰️ Independent oracle of the extruded slip body in layered ground (EN 1997-1 11.5, our own simplification): the simplified Bishop factor of one circle from scipy `quad` and `fixed_point` and the moment of the two end faces from scipy `dblquad`, without slices and without code of the other oracles. `python3 -I 🐍️.py <case file>` prints `{case: {plane, gain, extruded}}` as utilisations of the less favourable water table (`gain` as a factor); `--self-check` compares the committed documents with the compliance oracle."""
from __future__ import annotations

import importlib.util
import json
import math
import pathlib
import sys

from scipy import integrate, optimize

WATER = 9810.0
GAMMA_GEO3 = 1.25
SUBSET = pathlib.Path(__file__).resolve().parents[2]


class Body:
    """🌀️ The sliding mass of one circle: centre abscissa from the crest edge, centre elevation above the toe."""

    def __init__(self, layers, slope, gwl, table, circle):
        self.layers, self.h, self.gwl, self.table = layers, slope["height"], gwl, table
        self.tan = math.tan(math.radians(slope["angleDeg"]))
        self.xc, self.yc, self.r = circle
        level = lambda x: self.ground(x) - self.base(x)
        inside = [x for x in (self.xc - self.r + 2.0 * self.r * k / 5000.0 for k in range(1, 5000)) if level(x) > 0.0]
        step = 2.0 * self.r / 5000.0
        self.xa = optimize.brentq(level, inside[0] - step, inside[0]) if inside[0] - step > self.xc - self.r else inside[0]
        self.xb = optimize.brentq(level, inside[-1], inside[-1] + step) if inside[-1] + step < self.xc + self.r else inside[-1]

    def ground(self, x):
        return min(self.h, max(self.h - x * self.tan, 0.0))

    def base(self, x):
        return self.yc - math.sqrt(max(self.r**2 - (x - self.xc) ** 2, 0.0))

    def water(self, x):
        return self.ground(x) - self.gwl if self.table == "parallel" else min(self.h - self.gwl, self.ground(x))

    def layer(self, y):
        return next(l for l in self.layers if l["depthTop"] - 1e-9 <= self.h - y <= l["depthBottom"] + 1e-9)

    def breaks(self):
        """🪓️ Abscissas where the integrands kink: crest, toe, and the arc or the surface crossing a layer boundary or the water table."""
        levels = [self.h - l["depthBottom"] for l in self.layers] + [self.h - self.gwl]
        points = [0.0, self.h / self.tan] + [(self.h - y) / self.tan for y in levels]
        for y in levels:
            reach = self.r**2 - (y - self.yc) ** 2
            points += [self.xc - math.sqrt(reach), self.xc + math.sqrt(reach)] if reach > 0.0 else []
        return sorted({self.xa, self.xb, *(p for p in points if self.xa < p < self.xb)})

    def along(self, f):
        cuts = self.breaks()
        return sum(integrate.quad(f, a, b, epsabs=1e-6, epsrel=1e-9, limit=200)[0] for a, b in zip(cuts, cuts[1:]))

    def weight(self, x):
        total, top, bottom, water = 0.0, self.ground(x), self.base(x), self.water(x)
        for l in self.layers:
            upper, lower = min(top, self.h - l["depthTop"]), max(bottom, self.h - l["depthBottom"])
            if upper > lower:
                wet = min(max(water - lower, 0.0), upper - lower)
                total += l["gamma"] * (upper - lower - wet) + (l["gammaPrime"] + WATER) * wet
        return total

    def drive(self):
        return self.along(lambda x: self.weight(x) * (self.xc - x) / self.r)

    def plane_factor(self):
        """📐️ F = Σ (c b + (W − u b) tan φ) / m_α / Σ W sin α in the limit of infinitely thin slices."""
        drive = self.drive()

        def resist(x, f):
            l, sin = self.layer(self.base(x)), (self.xc - x) / self.r
            t = math.tan(math.radians(l["phiPrimeDeg"])) / GAMMA_GEO3
            u = WATER * max(self.water(x) - self.base(x), 0.0)
            return (l["cohesionEffective"] / GAMMA_GEO3 + max(self.weight(x) - u, 0.0) * t) / (math.sqrt(1.0 - sin * sin) + sin * t / f)

        return float(optimize.fixed_point(lambda f: self.along(lambda x: resist(x, f)) / drive, 1.5, xtol=1e-10, method="iteration"))

    def end_gain(self, width):
        """🧱️ 2 ∬ c_d ρ dA / (R Σ W sin α · B): the design cohesion of the layer at every point of the two end faces, no friction."""
        moment = 0.0
        for l in self.layers:
            if l["cohesionEffective"] <= 0.0:
                continue
            low = lambda x, l=l: min(max(self.base(x), self.h - l["depthBottom"]), self.ground(x))
            high = lambda x, l=l: max(min(self.ground(x), self.h - l["depthTop"]), low(x))
            cuts = self.breaks()
            for a, b in zip(cuts, cuts[1:]):
                moment += l["cohesionEffective"] / GAMMA_GEO3 * integrate.dblquad(lambda y, x: math.hypot(x - self.xc, y - self.yc), a, b, low, high, epsabs=1e-6, epsrel=1e-8)[0]
        return 2.0 * moment / (self.r * self.drive() * width)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def factors(document, slope_id, table):
    slope = next(s for s in document["slopes"] if s["id"] == slope_id)
    body = Body(document["layers"], slope, document["groundwaterLevel"], table, (slope["circleCentreX"], slope["circleCentreZ"], slope["circleRadius"]))
    plane = body.plane_factor()
    return {"plane": plane, "gain": body.end_gain(slope["width"]), "extruded": plane + body.end_gain(slope["width"])}


def case_file(path):
    """🗂️ Every case names a committed outcome document, a slope and, for a circle of the search, that circle; the ground is the resolved one of the document."""
    outcome = load("en1997_check_outcome", SUBSET / "🔮️oracles" / "🚦️check-outcome" / "🐍️.py")
    answers = {}
    for name, case in json.loads(pathlib.Path(path).read_text(encoding="utf-8"))["cases"].items():
        document = json.loads((SUBSET / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome" / case["document"] / "🔣️.json").read_text(encoding="utf-8"))
        ground = outcome.resolved(document)[0]
        slope = next(s for s in ground["slopes"] if s["id"] == case["slope"])
        if "circle" in case:
            slope["circleCentreX"], slope["circleCentreZ"], slope["circleRadius"] = case["circle"]
        found = min((factors(ground, case["slope"], table) for table in ("parallel", "horizontal")), key=lambda f: f["extruded"])
        answers[name] = {"plane": 1.0 / found["plane"], "gain": found["gain"], "extruded": 1.0 / found["extruded"]}
    return answers


def self_check():
    outcome = load("en1997_check_outcome", SUBSET / "🔮️oracles" / "🚦️check-outcome" / "🐍️.py")
    for fixture, slope_id in (("slope-extruded-pass", "slope-S1"), ("slope-extruded-fail", "slope-S1"), ("slope-extruded-layered", "slope-S1"), ("slope-entered-circle-favourable", "slope-S1"), ("ground-showcase-pass", "slope-S2")):
        document = json.loads((SUBSET / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome" / fixture / "🔣️.json").read_text(encoding="utf-8"))
        ground = outcome.resolved(document)[0]
        found = min((factors(ground, slope_id, table) for table in ("parallel", "horizontal")), key=lambda f: f["plane"])
        rows = {row["id"]: row["utilization"] for row in outcome.evaluate(document)}
        for check, value in ((f"en1997.11.bishop-entered.{slope_id}", found["plane"]), (f"en1997.11.bishop3d-entered.{slope_id}", found["extruded"])):
            print(fixture, check, "independent", round(1.0 / value, 9), "oracle", round(rows[check], 9))
            assert abs(rows[check] * value - 1.0) < 1e-2, (fixture, check, 1.0 / value, rows[check])


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        self_check()
    else:
        print(json.dumps(case_file(sys.argv[1])))
