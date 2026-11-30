"""☁️ Klimadaten orientation uses a weather cloud, not an annotation plate with stray rays."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class KlimaSkyCloudTest(unittest.TestCase):
    def test_orientation_drops_annotation_box_for_weather_cloud(self):
        """🗑️ No cloud_glyph plate; diffuse sky aims at the north sash."""
        beat = SOURCE.read_text(encoding="utf-8").split("def _orientation")[1].split("class Beat4")[0]
        text = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["required"]:
            self.assertIn(needle, text if "weather_cloud =" in needle else beat)
        for needle in CASES["forbid"]:
            self.assertNotIn(needle, beat)
        tree = ast.parse(text)
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat3_Klimadaten" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
