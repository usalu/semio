"""📅 Monthly chart sits above the formula band; Beat2 pacing is eased."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class MonthlyChartLayoutTest(unittest.TestCase):
    def test_chart_month_labels_clear_formula_band(self):
        """📐 CHART_ORIGIN + month offset keep labels above SAFE_BOTTOM_FORMULA with clearance."""
        case = CASES["layout"]
        src = SOURCE.read_text(encoding="utf-8")
        self.assertIn(case["originLine"], src)
        self.assertIn(case["heightLine"], src)
        self.assertIn(case["legendLine"], src)
        self.assertIn(case["offsetLine"], src)
        label_y = case["originY"] + case["monthOffset"]
        self.assertGreater(label_y - case["safeBottomFormula"], case["formulaClearanceMin"])
        stack = np.asarray([case["originY"], case["originY"] + case["chartH"], case["legendY"]], dtype=float)
        self.assertGreater(float(stack[1]), float(stack[0]))
        self.assertGreaterEqual(float(stack[2]), float(stack[1]) - 0.05)
        tree = ast.parse(src)
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Monatsbilanz" for n in tree.body))

    def test_beat2_sudden_beats_use_smoother_durations(self):
        """⏳ Intro, surplus flight and formula appear with longer smooth run_times — not the old snaps."""
        case = CASES["pacing"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Monatsbilanz")[1].split("class Beat3")[0]
        self.assertIn(case["introCreate"], beat)
        self.assertIn(case["chunkFlight"], beat)
        self.assertIn(case["formelCreate"], beat)
        self.assertNotIn(case["forbidFastRestore"], beat)


if __name__ == "__main__":
    unittest.main()
