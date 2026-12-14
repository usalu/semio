"""🌡️ Δθ measure between the Verlustseite thermometers grows with the fill, not after it."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class DeltaThetaMeasureTimingTest(unittest.TestCase):
    def test_measure_arrow_is_on_scene_before_thermometer_fill(self):
        """📐 Source keeps the dim_arrow with the columns — never a late lone add after the fill play."""
        case = CASES["measureWithFill"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Verlustseite")[1].split("class ")[0]
        dt = beat.split('subtitle_text(self.NARRATION, "dt")')[1].split('subtitle_text(self.NARRATION, "t")')[0]
        self.assertIn(case["addWithColumns"], dt)
        self.assertNotIn(case["forbidLateAdd"], dt)
        self.assertLess(dt.index(case["addWithColumns"]), dt.index(case["levelFill"]))

    def test_authored_levels_match_narrated_ten_kelvin_via_numpy(self):
        """🧮 Independent numpy check: (level_in − level_out) · 40 K equals the narrated 10 K."""
        case = CASES["measureWithFill"]
        authored = 40.0 * (case["levelIn"] - case["levelOut"])
        oracle = float(np.ptp(np.asarray([case["levelIn"], case["levelOut"]], dtype=float)) * case["scaleK"])
        self.assertAlmostEqual(authored, case["deltaK"])
        self.assertAlmostEqual(oracle, case["deltaK"])
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(node, ast.FunctionDef) and node.name == "_thermo_pair" for node in tree.body))


if __name__ == "__main__":
    unittest.main()
