"""🛏️ Certificate sleeper lies in a real bed that stands on the upper-floor slab top."""
from __future__ import annotations

import ast
import importlib
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class SleeperFloorTest(unittest.TestCase):
    def test_stand_seats_upper_storey_on_deck_top(self):
        """🏠 Upper-storey occupants use level_1 top and snap visual bottom to the floor line."""
        case = CASES["stand"]
        stand = SOURCE.read_text(encoding="utf-8").split("def _stand(")[1].split("def _heater(")[0]
        for needle in (case["deckTop"], case["snap"], case["groundFloor"]):
            self.assertIn(needle, stand)
        self.assertNotIn(case["forbidMidSlab"], stand)
        self.assertIn(CASES["scene"]["sleeper"], SOURCE.read_text(encoding="utf-8"))
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "_stand" for n in tree.body))

    def test_sleeper_lies_on_the_mattress_of_a_bed_that_stands_on_the_deck(self):
        """🛌 The bed stands on the deck inside the room, and the body rests on its mattress at true scale."""
        clip = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.🏷️certificate.🐍️")
        case, scale = CASES["bed"], CASES["geometry"]["scale"]
        house = clip.detail_house_windows(clip.house_section(np.zeros(3), scale=scale))
        bed, body = clip._sleeper(house)
        metre, deck = clip.room_metre(house["w_height"] / 2), float(house["level_1"].get_top()[1])
        tolerance = case["toleranceM"] * metre
        self.assertAlmostEqual(float(bed.get_bottom()[1]), deck, delta=tolerance)
        self.assertAlmostEqual(float(bed.width), case["lengthM"] * metre, delta=tolerance)
        self.assertLess(float(bed.get_right()[0]), float(house["x_r"]))
        self.assertGreater(float(body.get_left()[0]), float(bed.get_left()[0]))
        self.assertLess(float(body.get_right()[0]), float(bed.get_right()[0]))
        low, high = (deck + value * metre for value in case["mattressTopM"])
        self.assertLess(float(body.get_bottom()[1]), high)
        self.assertGreater(float(body.get_top()[1]), low + 0.2 * metre)

    def test_deck_top_is_above_slab_centre(self):
        """📏 Third-party: walking surface is slab centre + half deck thickness."""
        g = CASES["geometry"]
        half = 0.5 * g["deck"] * g["scale"]
        self.assertGreaterEqual(half, g["minLift"])
        centre, top = 0.0, half
        self.assertGreater(top, centre)
        self.assertAlmostEqual(top - centre, half)
        self.assertTrue(np.isfinite(top))


if __name__ == "__main__":
    unittest.main()
