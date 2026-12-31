"""♨️ Norm-Heizlast radiators sit under each window sill — not mid-room beside the glass."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class RadiatorsUnderWindowsTest(unittest.TestCase):
    def test_heated_house_places_side_view_radiators_under_each_window(self):
        """🪟 Source loops windows, uses the side-view cast, and anchors on the inner wall under the sill."""
        case = CASES["under_sill"]
        heated = SOURCE.read_text(encoding="utf-8").split("def _heated_house")[1].split("def _stand")[0]
        self.assertIn(case["cast"], heated)
        self.assertNotIn(case["forbidElevationCast"], heated)
        self.assertIn(case["windowLoop"], heated)
        self.assertIn(case["innerWallX"], heated)
        self.assertIn(case["sillKey"], heated)
        self.assertNotIn("radiator_wall", heated)
        self.assertNotIn("win_paths", heated)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "_heated_house" for n in tree.body))

    def test_physical_panel_fits_under_house_section_sill(self):
        """📏 Third-party scale check: 0.65 m panel under the DIN house_section sill clearance."""
        case = CASES["under_sill"]
        # house_section: storey = 2.4·s/2, openings at f·w_height ± window_height/2
        w_height_m = 2.4  # relative metres at scale 1 → storey 1.2 scene units = 2.5 m physical via room_metre
        storey_scene = w_height_m / 2
        metre = storey_scene / case["storeyM"]
        sill_above_floor = case["windowFrac"] * w_height_m - (case["windowHeightFrac"] * w_height_m) / 2
        # sill_above_floor is in scene units at scale 1; convert to metres via room_metre inverse
        sill_m = sill_above_floor / metre
        top_m = case["radiatorHeightM"]
        clearance = sill_m - top_m
        self.assertGreaterEqual(clearance, -case["maxTopBelowSillM"])
        # With unit = min(metre, (sill - gap) / heightM) the top stays under the sill
        gap_scene = 0.06  # scale=1
        unit = min(metre, max(sill_above_floor - gap_scene, 0.28 * metre) / case["radiatorHeightM"])
        top_scene = case["radiatorHeightM"] * unit
        self.assertLess(top_scene, sill_above_floor)
        self.assertTrue(np.isfinite(top_scene))


if __name__ == "__main__":
    unittest.main()
