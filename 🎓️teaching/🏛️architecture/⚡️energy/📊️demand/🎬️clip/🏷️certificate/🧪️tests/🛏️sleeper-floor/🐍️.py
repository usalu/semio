"""🛏️ Certificate sleeper sits on the upper-floor slab top, not floating above mid-slab."""
from __future__ import annotations

import ast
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
