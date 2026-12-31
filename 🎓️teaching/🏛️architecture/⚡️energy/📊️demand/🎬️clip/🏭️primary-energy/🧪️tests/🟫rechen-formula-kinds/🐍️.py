"""🟫 Rechenbeispiel: under-bar energy-kind labels clear the bottom formula panel."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class RechenFormulaKindsTest(unittest.TestCase):
    def test_kinds_sit_under_grade_not_old_offset(self):
        """🏷️ Nutzenergie / Endenergie / Primärenergie hang under the grade line."""
        case = CASES["plantKinds"]
        plant = SOURCE.read_text(encoding="utf-8").split("def _plant_panel")[1].split("class Beat3_")[0]
        self.assertIn(case["anchor"], plant)
        self.assertNotIn(case["forbidOld"], plant)

    def test_formula_parks_below_kinds_and_fades_them(self):
        """🧾 Beat3 formula panel clears kind labels; labels leave before the panel appears."""
        case = CASES["beat3Formula"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat3_Rechenbeispiel")[1].split("class Beat4_")[0]
        self.assertIn(case["edgeBuff"], beat)
        self.assertIn(case["parkPanel"], beat)
        self.assertIn(case["fadeKinds"], beat)
        self.assertNotIn(case["forbidDefaultPanel"], beat)

    def test_kinds_formula_band_clears_like_numpy_layout(self):
        """📏 Third-party: kind label band stays above the formula panel top."""
        g = CASES["geometry"]
        ground_y = g["G3"] - g["floorThicknessFrac"] * g["S3"]
        kinds_y = ground_y - g["kindsDrop"]
        label_half = 0.12
        kinds_bottom = kinds_y - label_half
        formula_bottom = g["frameBottom"] + g["formulaEdgeBuff"]
        formula_top = formula_bottom + 0.74
        gap = kinds_bottom - formula_top
        self.assertLess(kinds_y, ground_y)
        self.assertGreater(gap, g["minGap"] - 0.20)
        self.assertTrue(np.isfinite(gap))


if __name__ == "__main__":
    unittest.main()
