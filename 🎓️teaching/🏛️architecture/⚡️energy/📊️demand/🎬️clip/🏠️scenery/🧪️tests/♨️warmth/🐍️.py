"""♨️ Everything warm in a room ripples together: ripples of heads, radiators and lamps share one colour and one beat and stop at the slab above or below them."""
from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np
from manim import ManimColor

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
scenery = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏠️scenery.🐍️")
visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")


class WarmthTest(unittest.TestCase):
    def test_ripples_stay_between_the_slabs_and_share_the_colour(self):
        for scale in CASES["scales"]:
            with self.subTest(scale=scale):
                house = visuals.house_section(np.array(CASES["center"]), scale=scale)
                metre = visuals.room_metre(house["storey_height"])
                floors = (float(house["y_f"]), float(house["level_1"].get_top()[1]))
                ceilings = (float(house["level_1"].get_bottom()[1]), float(house["y_c"]))
                figures = [visuals.furnish(cast, metre, floor, left=float(house["x_l"]) + scale) for cast, floor in zip(CASES["people"], floors)]
                bulb = np.array([0.0, ceilings[0] - 0.5 * metre, 0.0])
                waves = scenery.warmth(house, 2.8, [scenery.warm_top(figure) for figure in figures], [bulb])
                self.assertEqual(len(waves), 2)
                for wave in waves:
                    wave.begin()
                    for alpha in CASES["samples"]:
                        wave.interpolate(alpha)
                        arcs = [arc for arc in wave.mobject if len(arc.points)]
                        self.assertEqual({arc.get_stroke_color().to_hex() for arc in arcs}, {ManimColor(scenery.WARMTH).to_hex()})
                        for arc in arcs:
                            storey = 0 if arc.get_center()[1] < ceilings[0] else 1
                            self.assertGreater(float(arc.get_bottom()[1]), floors[storey])
                            self.assertLess(float(arc.get_top()[1]), ceilings[storey])


if __name__ == "__main__":
    unittest.main()
