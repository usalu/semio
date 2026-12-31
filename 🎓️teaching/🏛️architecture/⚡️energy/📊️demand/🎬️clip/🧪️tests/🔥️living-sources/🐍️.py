"""🔥 Every warm thing on screen radiates: the houses of the demand clips name one ripple point for each person, reader, device, lamp and radiator they hold, right on top of it."""
from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np
from manim import ValueTracker

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
CLIPS = "🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip"
scenery = importlib.import_module(f"{CLIPS}.🏠️scenery.🐍️")
visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
recap = importlib.import_module(f"{CLIPS}.🔁️recap.🐍️")
primary = importlib.import_module(f"{CLIPS}.🏭️primary-energy.🐍️")


def shown(ring) -> int:
    """👁️ Number of arcs really drawn at this moment."""
    return sum(float(arc.get_stroke_opacity()) > 0 for arc in ring)


class LivingSourcesTest(unittest.TestCase):
    def assert_on_top(self, spot, piece):
        points = np.concatenate([part.points for part in piece.family_members_with_points()])
        self.assertGreaterEqual(float(spot[0]), points[:, 0].min())
        self.assertLessEqual(float(spot[0]), points[:, 0].max())
        self.assertAlmostEqual(float(spot[1]), points[:, 1].max(), delta=CASES["lift"])

    def test_recap_names_every_internal_source(self):
        for scale in CASES["scales"]:
            with self.subTest(scale=scale):
                H = recap._home(np.zeros(3), scale)
                G = recap._gains(H)
                for spot, piece in zip(G["people"], (G["person"], G["reader"]), strict=True):
                    self.assert_on_top(spot, piece)
                self.assertEqual(len(G["bulbs"]), CASES["lamps"])
                life = recap._gain_life(H, G)
                sources = len(G["people"]) + 1 + len(G["bulbs"])
                self.assertEqual(sum(shown(ring) for _level, ring in life), 0)
                for level, ring in life:
                    level.set_value(1.0)
                    ring.update()
                self.assertEqual(sum(shown(ring) for _level, ring in life), CASES["rings"] * sources)

    def test_every_furnished_house_of_primary_energy_is_alive(self):
        house = visuals.house_section(np.zeros(3), scale=CASES["primaryScale"])
        self.assertEqual(len(primary._furnish(house, -0.3)["warm"]), CASES["primarySources"])

    def test_the_level_turns_the_ripples_off_and_on(self):
        house, level = visuals.house_section(np.zeros(3), scale=1.0), ValueTracker(0.0)
        ring = scenery.glow(house, [np.array([0.0, float(house["y_f"]) + 0.3, 0.0])], level=level.get_value)
        for value, expected in ((0.0, 0), (1.0, CASES["rings"]), (0.0, 0)):
            level.set_value(value)
            ring.update()
            self.assertEqual(shown(ring), expected)


if __name__ == "__main__":
    unittest.main()
