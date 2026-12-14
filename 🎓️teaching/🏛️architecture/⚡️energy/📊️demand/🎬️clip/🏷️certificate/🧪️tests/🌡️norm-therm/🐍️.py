"""🌡️ Certificate Norm-Randbedingungen thermometer: house-scale height, height-scaled stem/bulb."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"
ENERGY = Path(__file__).resolve().parents[5]
VISUALS = ENERGY / "🏗️authoring" / "🎨️visuals" / "🐍️.py"


class CertNormThermometerTest(unittest.TestCase):
    def test_scene_uses_house_scale_thermometer(self):
        """🏠 Norm house thermometer is short and sits near the floor, not mid-storey."""
        case = CASES["scene"]
        o = CASES["oracle"]
        beat = SOURCE.read_text(encoding="utf-8")
        chunk = beat.split("norm_therm =")[1].split("norm_radiator")[0]
        self.assertIn(case["height"], beat)
        self.assertIn("height=th_h", chunk)
        self.assertIn("floor_y + 0.05", chunk)
        self.assertNotIn(case["forbidLowBulb"], beat)
        self.assertLess(o["sceneHeight"], o["maxSceneHeight"])

    def test_glyph_scales_tube_and_bulb_with_height(self):
        """🧪 thermometer_glyph widths scale with height; default 1.6 keeps historic 0.2 / 0.15."""
        case = CASES["glyph"]
        o = CASES["oracle"]
        glyph = VISUALS.read_text(encoding="utf-8").split("def thermometer_glyph")[1].split("def energy_tank")[0]
        for needle in (case["tubeScale"], case["bulbScale"], case["stem"]):
            self.assertIn(needle, glyph)
        self.assertNotIn(case["forbidFixedTube"], glyph)
        self.assertNotIn(case["forbidFixedBulb"], glyph)
        self.assertAlmostEqual(o["defaultHeight"] * 0.125, o["defaultTubeW"])
        self.assertAlmostEqual(o["defaultHeight"] * 0.09375, o["defaultBulbR"])
        self.assertLess(o["sceneHeight"] * 0.125 / o["sceneHeight"], o["maxAspect"])
        self.assertTrue(np.isfinite(o["sceneHeight"] * 0.125))
        tree = ast.parse(VISUALS.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "thermometer_glyph" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
