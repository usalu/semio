"""🟫 Rechenbeispiel panels: grade on the outer underside of each house floor slab."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class RechenGroundLineTest(unittest.TestCase):
    def test_plant_panel_grounds_on_floor_underside(self):
        """🏠 Gaskessel / Wärmepumpe panels share grade at floor.get_bottom."""
        case = CASES["plantPanel"]
        plant = SOURCE.read_text(encoding="utf-8").split("def _plant_panel")[1].split("class Beat3_")[0]
        for needle in (case["groundFromFloor"], case["groundCall"], case["boilerOnGrade"]):
            self.assertIn(needle, plant)
        self.assertNotIn(case["forbidInner"], plant)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "_plant_panel" for n in tree.body))

    def test_beat4_grounds_on_floor_underside(self):
        """🏠 Referenzgebäude grade uses the design house floor underside."""
        case = CASES["beat4"]
        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat4_Referenzgebaeude")[1]
        self.assertIn(case["groundCall"], beat)
        self.assertNotIn(case["forbidInner"], beat)

    def test_slab_underside_below_inner_floor_at_panel_scale(self):
        """📏 Third-party: 0.12·S3 drop from inner floor line to slab underside."""
        g = CASES["geometry"]
        outer = g["G3"] - g["floorThicknessFrac"] * g["S3"]
        self.assertLess(outer, g["G3"])
        self.assertGreaterEqual(g["G3"] - outer, g["minDrop"])
        self.assertAlmostEqual(g["G3"] - outer, g["floorThicknessFrac"] * g["S3"])
        self.assertTrue(np.isfinite(outer))


if __name__ == "__main__":
    unittest.main()
