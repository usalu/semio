"""📊 Monthly chart layers no longer paint unused/rest on top of each other."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class MonthlyChartLayersTest(unittest.TestCase):
    def test_unused_replaces_gain_column_instead_of_recolouring_it(self):
        """🧹 Ungenutzt fades Q_g and draws only the unused tops in their own colour — never in the teal of the losses Q_l."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Monatsbilanz")[1].split("class Beat3")[0]
        for needle in CASES["required"]:
            self.assertIn(needle, beat)
        for needle in CASES["forbid"]:
            self.assertNotIn(needle, beat)

    def test_summer_zone_matches_inset_bar_band(self):
        """📐 Summer band uses inset month edges and CHART_Y_SCALE height, not the raw axis unit square."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Monatsbilanz")[1].split("class Beat3")[0]
        self.assertIn('_month_fx(dry[0])', beat)
        self.assertIn("CHART_Y_SCALE)", beat)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Monatsbilanz" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
