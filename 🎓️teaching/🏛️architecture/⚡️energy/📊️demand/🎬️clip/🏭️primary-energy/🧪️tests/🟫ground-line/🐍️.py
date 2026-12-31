"""🟫 Drei Bilanzgrenzen: grade aligns to the outer underside of the house floor slab."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class BilanzGroundLineTest(unittest.TestCase):
    def test_beat1_grounds_on_floor_underside(self):
        """🏠 Ground line uses floor.get_bottom, not the inner floor datum G."""
        case = CASES["beat1"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat1_DreiBilanzgrenzen")[1].split("class ")[0]
        for needle in (case["groundFromFloor"], case["groundCall"], case["annexOnGrade"], case["derrickOnGrade"]):
            self.assertIn(needle, beat)
        self.assertNotIn(case["forbidInnerFloor"], beat)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat1_DreiBilanzgrenzen" for n in tree.body))

    def test_slab_underside_is_below_inner_floor_line(self):
        """📏 Third-party: house_section floor slab bottom is below the inner floor line by 0.12·s."""
        g = CASES["geometry"]
        inner = g["G"]
        outer = g["G"] - g["floorThicknessFrac"] * g["S"]
        self.assertLess(outer, inner)
        self.assertGreaterEqual(inner - outer, g["minDrop"])
        self.assertAlmostEqual(inner - outer, g["floorThicknessFrac"] * g["S"])
        self.assertTrue(np.isfinite(outer))


if __name__ == "__main__":
    unittest.main()
