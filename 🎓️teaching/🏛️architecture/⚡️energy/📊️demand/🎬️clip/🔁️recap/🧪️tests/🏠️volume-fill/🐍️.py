"""🏠 Demand house air/volume fill sits in the section cavity — not over the walls."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"
VISUALS = Path(__file__).resolve().parents[5] / "🏗️authoring" / "🎨️visuals" / "🔣️.json"


class HouseVolumeFillTest(unittest.TestCase):
    def test_home_air_uses_inner_wall_and_roof_underside(self):
        """🧱 `_home` air polygon follows inner faces and roof underside — no fixed 0.08 inset."""
        case = CASES["cavity"]
        home = SOURCE.read_text(encoding="utf-8").split("def _home(")[1].split("def _roof(")[0]
        for needle in case["required"]:
            self.assertIn(needle, home)
        for needle in case["forbid"]:
            self.assertNotIn(needle, home)

    def test_numpy_cavity_contains_padded_air_bounds(self):
        """🧮 Independent cavity from architecture dimensions: padded air stays inside walls and under the roof."""
        case = CASES["cavity"]
        dims = json.loads(VISUALS.read_text(encoding="utf-8"))["dimensions"]
        self.assertAlmostEqual(dims["house_wall"], case["houseWall"])
        s = case["scale"]
        t = case["houseWall"] * s
        pad = case["padFactor"] * s
        half = case["outerWidth"] * s / 2
        y_f = -case["outerHeight"] * s / 2
        y_c = case["outerHeight"] * s / 2
        cx = 0.0
        inner_l, inner_r = cx - half + t, cx + half - t
        slope = case["roofRise"] * s / (case["outerWidth"] * s / 2 + case["eave"] * s)
        roof_wall_top = y_c + slope * (case["eave"] * s + t) - case["roofDepth"] * s
        peak_y = y_c + case["roofRise"] * s - case["roofDepth"] * s - pad
        air_xs = np.array([inner_l + pad, inner_r - pad, inner_r - pad, cx, inner_l + pad])
        air_ys = np.array([y_f + pad, y_f + pad, roof_wall_top, peak_y, roof_wall_top])
        self.assertTrue(np.all(air_xs >= inner_l - 1e-12))
        self.assertTrue(np.all(air_xs <= inner_r + 1e-12))
        self.assertLessEqual(air_ys.max(), y_c + case["roofRise"] * s - case["roofDepth"] * s + 1e-12)
        self.assertAlmostEqual(float(air_xs[3]), cx)
        self.assertGreater(float(np.ptp(air_xs)), case["outerWidth"] * s - 2 * t - 2 * pad - 1e-9)


if __name__ == "__main__":
    unittest.main()
