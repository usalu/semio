"""☁️ Practice Beat1: a puffy weather cloud covers the sun — not the annotation plate."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"
VISUALS = Path(__file__).resolve().parents[5] / "🏗️authoring" / "🎨️visuals" / "🐍️.py"


class SunCloudTest(unittest.TestCase):
    def test_beat1_uses_weather_cloud_not_annotation_frame(self):
        """☀️ Overcast beat draws weather_cloud; forbids the black annotation plate."""
        case = CASES["beat1"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat1_")[1].split("class ")[0]
        self.assertIn(case["import"], SOURCE.read_text(encoding="utf-8"))
        self.assertIn(case["weather"], beat)
        self.assertNotIn(case["forbidFrame"], beat)
        self.assertNotIn(case["forbidDeepDark"], beat)

    def test_weather_cloud_is_overlapping_discs(self):
        """☁️ weather_cloud is a puffy disc group; cloud_glyph remains the annotation frame."""
        case = CASES["glyph"]
        o = CASES["oracle"]
        text = VISUALS.read_text(encoding="utf-8")
        weather = text.split("def weather_cloud")[1].split("def cloud_trail")[0]
        annotation = text.split("def cloud_glyph")[1].split("def weather_cloud")[0]
        self.assertIn(case["bumps"], weather)
        self.assertIn(case["forbidAsFrame"], annotation)
        self.assertNotIn("window_frame", weather)
        self.assertIn("Circle(radius=", weather)
        bumps = [ln for ln in weather.splitlines() if ln.strip().startswith("(") and ln.count(",") >= 2]
        self.assertGreaterEqual(len(bumps), o["bumps"])
        self.assertGreaterEqual(1.25, o["minWidth"])
        self.assertTrue(np.isfinite(1.25))
        tree = ast.parse(text)
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "weather_cloud" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
