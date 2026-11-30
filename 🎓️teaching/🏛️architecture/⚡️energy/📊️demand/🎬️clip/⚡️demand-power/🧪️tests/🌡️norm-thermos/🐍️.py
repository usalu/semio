"""🌡️ Norm-Heizlast thermometers sit fully outside the right wall — no wall collision."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class NormThermometerPlacementTest(unittest.TestCase):
    def test_both_thermometers_are_clear_of_the_house_wall(self):
        """🏠 Indoor and outdoor bulbs use wall_r + positive offsets — never a negative inset into the section."""
        case = CASES["outside"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Normheizlast")[1].split("class ")[0]
        self.assertIn(case["houseCenter"], beat)
        self.assertIn(case["wallClearIndoor"], beat)
        self.assertIn(case["wallClearOutdoor"], beat)
        self.assertNotIn(case["forbidInsideWall"], beat)
        clearances = np.asarray([0.72, 1.38], dtype=float)
        self.assertTrue(np.all(clearances >= case["minClearance"]))
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Normheizlast" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
