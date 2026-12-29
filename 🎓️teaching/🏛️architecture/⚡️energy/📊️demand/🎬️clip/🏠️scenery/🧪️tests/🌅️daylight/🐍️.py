"""🌅️ One sun for every window: the demand clips' rays are parallel, pass the pane without crossing eave, wall or slab, and end on the floor or the first piece of furniture."""
from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")


class DaylightTest(unittest.TestCase):
    def each(self):
        for scale in CASES["scales"]:
            house = visuals.house_section(np.array(CASES["center"]), scale=scale)
            for season in CASES["seasons"]:
                with self.subTest(scale=scale, season=season):
                    yield house, scale, scenery.SEASON_ELEVATION[season], scenery.SEASON_OFFSETS[season]

    def test_all_rays_share_one_direction(self):
        for house, _, elevation, offsets in self.each():
            rays = scenery.daylight(house, elevation, offsets)
            for start, hit, land in rays["paths"]:
                for a, b in ((start, hit), (hit, land)):
                    angle = np.degrees(np.arctan2(a[1] - b[1], b[0] - a[0]))
                    self.assertAlmostEqual(angle, elevation, delta=1e-3)

    def test_rays_cross_only_the_pane(self):
        for house, _, elevation, offsets in self.each():
            rays = scenery.daylight(house, elevation, offsets)
            for start, _, land in rays["paths"]:
                track = np.linspace(start, land, CASES["samples"])[:, :2]
                for x0, x1, y0, y1 in scenery.solids(house):
                    inside = (track[:, 0] > x0) & (track[:, 0] < x1) & (track[:, 1] > y0) & (track[:, 1] < y1)
                    self.assertFalse(inside.any())

    def test_rays_end_on_the_floor_of_their_storey(self):
        for house, _, elevation, offsets in self.each():
            rays = scenery.daylight(house, elevation, offsets)
            floors = (float(house["y_f"]), float(house["level_1"].get_top()[1]))
            for k, (_, _, land) in enumerate(rays["paths"]):
                self.assertAlmostEqual(land[1], floors[k // len(offsets)] + 0.02, delta=CASES["tolerance"])
                self.assertLess(land[0], float(house["x_r"]))

    def test_furniture_stops_a_ray(self):
        for house, scale, elevation, offsets in self.each():
            case = CASES["furniture"]
            box = (house["x_l"] + case["x"][0] * scale, house["x_l"] + case["x"][1] * scale, house["y_f"], house["y_f"] + case["height"] * scale)
            rays = scenery.daylight(house, elevation, offsets, boxes=[box], windows=(0,))
            for _, hit, land in rays["paths"]:
                track = np.linspace(hit, land, CASES["samples"])[:-1]
                self.assertFalse(((track[:, 0] > box[0] + 1e-9) & (track[:, 0] < box[1]) & (track[:, 1] < box[3] - 1e-9)).any())


if __name__ == "__main__":
    unittest.main()
