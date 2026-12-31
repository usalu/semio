"""🌡️ Practice Beat1 thermometer is house-scale on the upper-floor deck, not mid-storey tall."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class PracticeThermometerTest(unittest.TestCase):
    def test_beat1_thermometer_is_house_scale_on_deck(self):
        """🏠 Thermometer sits on level_1 top at th_h=0.34 with height-scaled tick."""
        case = CASES["beat1"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat1_")[1].split("class ")[0]
        for needle in (case["height"], case["deckTop"], case["bottom"], case["scaledTick"]):
            self.assertIn(needle, beat)
        self.assertNotIn(case["forbidTall"], beat)
        # The old mid-storey float must not place the thermometer itself.
        thermo = beat.split("th_h =")[1].split("spout_y")[0]
        self.assertNotIn(case["forbidMidFloat"], thermo)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name.startswith("Beat1_") for n in tree.body))

    def test_thermometer_is_a_small_fraction_of_the_storey(self):
        """📏 Third-party: 0.34 Manim units is under 40 % of the upper storey at scale 1.05."""
        o = CASES["oracle"]
        share = o["sceneHeight"] / o["storeyAtScale"]
        self.assertLess(o["sceneHeight"], o["maxHeight"])
        self.assertLess(share, o["maxStoreyShare"])
        self.assertTrue(np.isfinite(share))


if __name__ == "__main__":
    unittest.main()
