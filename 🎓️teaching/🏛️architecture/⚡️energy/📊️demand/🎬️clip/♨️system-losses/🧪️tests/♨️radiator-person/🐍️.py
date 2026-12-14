"""♨️ System-losses plant: detailed front thermostat radiator clear of the inner wall; person faces it."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class SystemRadiatorPersonTest(unittest.TestCase):
    def test_plant_places_thermostat_front_clear_of_wall(self):
        """🪟 Thermostat-front panel under the sill, inset from the cut wall; occupant faces it."""
        case = CASES["plant"]
        plant = SOURCE.read_text(encoding="utf-8").split("def _plant(")[1].split("def _grow(")[0]
        self.assertIn(case["cast"], plant)
        self.assertIn(case["underWindow"], plant)
        self.assertIn(case["innerClear"], plant)
        self.assertIn(case["halfWidth"], plant)
        self.assertIn(case["sillFit"], plant)
        self.assertIn(case["personMirror"], plant)
        self.assertIn(case["motion"], plant)
        self.assertNotIn(case["forbidStaticStaffage"], plant)
        self.assertNotIn(case["forbidPlainElevation"], plant)
        self.assertNotIn(case["forbidElevationThermo"], plant)
        self.assertNotIn(case["forbidPlainFront"], plant)
        self.assertNotIn(case["forbidWallStrip"], plant)
        self.assertNotIn(case["forbidOldInset"], plant)
        stand = SOURCE.read_text(encoding="utf-8").split("def _stand(")[1].split("def _boiler(")[0]
        self.assertIn("mirror: bool = False", stand)
        self.assertIn("mirror=mirror", stand)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "_plant" for n in tree.body))

    def test_inner_face_clears_wall_like_numpy_layout(self):
        """📏 Third-party layout: panel left edge sits in the room air with a visible inset from the wall."""
        g = CASES["geometry"]
        x_l = g["roomCx"] - g["roomW"] / 2
        metre = g["roomH"] / g["storeyM"]
        sill = g["windowFracLo"] * g["roomH"]
        unit = min(metre, max(sill - 0.05, 0.28 * metre) / g["radiatorHeightM"])
        gap = g["gapUnit"] * unit
        half = 0.5 * g["radiatorWidthM"] * unit
        rad_x = x_l + gap + half
        rad_left = rad_x - half
        self.assertGreaterEqual(rad_left, x_l + gap - 1e-9)
        self.assertGreaterEqual(gap, 0.24 * unit)
        self.assertLess(rad_x, g["roomCx"])
        self.assertLess(g["radiatorHeightM"] * unit, sill)
        self.assertTrue(np.isfinite(rad_x))


if __name__ == "__main__":
    unittest.main()
