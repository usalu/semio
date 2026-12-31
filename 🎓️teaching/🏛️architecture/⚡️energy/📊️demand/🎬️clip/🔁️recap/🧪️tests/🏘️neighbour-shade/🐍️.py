"""🏘️ The neighbouring building in the shading clause really takes sun away: the lowest ray of the lower window ends on its roof, every other ray passes over it, and a street is left between the two houses."""
from __future__ import annotations

import importlib
import json
import os
import sys
import unittest
from pathlib import Path

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")
import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
RECAP = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🔁️recap.🐍️")


class NeighbourShadeTests(unittest.TestCase):
    """⛱️ Geometry of what overhang and neighbour take from the sun."""

    def setUp(self):
        """🏠 The house, its sun and its shade as the gain scene builds them."""
        self.house = RECAP._home(np.array(CASES["house"]["center"]), CASES["house"]["scale"])
        self.sun = RECAP._solar(self.house, CASES["house"]["sun_reach"])
        self.shade = RECAP._shaded(self.house, self.sun)
        self.right, self.roof = self.shade["neighbour"][0].get_right()[0], self.shade["neighbour"][0].get_top()[1]

    def test_lowest_ray_ends_on_the_roof(self):
        """🎯 The caught ray touches the roof between its two edges."""
        end = self.shade["caught"].get_end()
        self.assertAlmostEqual(end[1], self.roof, delta=CASES["roof_tolerance"])
        self.assertLess(end[0], self.right)
        self.assertGreater(end[0], self.shade["neighbour"][0].get_left()[0])

    def test_other_rays_pass_over_the_roof(self):
        """🌤️ At the roof's edge every other ray is above it."""
        for k, (start, hit, _land) in enumerate(self.sun["paths"]):
            if k == 2:
                continue
            with self.subTest(ray=k):
                height = np.interp(self.right, [start[0], hit[0]], [start[1], hit[1]])
                self.assertGreater(height, self.roof + CASES["clear_above_roof"])

    def test_street_and_remaining_rays(self):
        """🛣️ The buildings stay apart and the rays that still enter are counted per window."""
        self.assertGreater(self.house["eave_l"][0] - self.right, CASES["street_min"])
        entering = [path[2][0] > self.house["lo"]["outer"] for path in self.shade["paths"]]
        self.assertEqual({"lower": sum(entering[:3]), "upper": sum(entering[3:])}, CASES["rays_left"])


if __name__ == "__main__":
    unittest.main()
