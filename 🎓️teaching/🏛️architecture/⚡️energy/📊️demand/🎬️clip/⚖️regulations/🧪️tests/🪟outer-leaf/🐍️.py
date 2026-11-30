"""🪟 Demand (fifth video) houses use detailed outer-leaf casements like heating/cooling."""
from __future__ import annotations

import ast
import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
DEMAND_CLIP = Path(__file__).resolve().parents[3]
ROOT = next(path for path in Path(__file__).resolve().parents if any(path.glob("*framework*")))
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))


class DemandOuterLeafWindowsTest(unittest.TestCase):
    def test_every_demand_house_clip_wraps_detail_house_windows(self):
        """🏠 All demand house scenes re-emphasize outer-leaf casements."""
        for name in CASES["clips"]:
            source = DEMAND_CLIP / name / "🐍️.py"
            text = source.read_text(encoding="utf-8")
            for needle in CASES["required"]:
                self.assertIn(needle, text, msg=name)
            self.assertNotIn(CASES["forbidBareRays"], text, msg=name)

    def test_regulations_north_window_is_emphasized_casement(self):
        """🧭 North aperture uses emphasize_casement and joins the house windows list."""
        reg = next(DEMAND_CLIP.glob("*regulations*/🐍️.py")).read_text(encoding="utf-8")
        self.assertIn(CASES["north"]["emphasize"], reg)
        self.assertIn(CASES["north"]["append"], reg)

    def test_house_section_windows_flush_outer_leaf_with_joinery(self):
        """📏 Third-party: sash outer edge coincides with house outer wall; joinery readable."""
        g = CASES["geometry"]
        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        hs = visuals.detail_house_windows(
            visuals.house_section(np.array([0.0, 0.0, 0.0]), scale=g["scale"])
        )
        outer = float(hs["bottom_left"][0])
        for window in hs["windows"]:
            self.assertAlmostEqual(float(window["outer"]), outer, delta=g["outerTolerance"])
            self.assertGreaterEqual(len(window["joinery"]), g["minJoinery"])
            self.assertGreaterEqual(len(window["sash"][1]), g["minMuntins"])
            xs = [float(v[0]) for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(min(xs), outer, delta=g["outerTolerance"])
            self.assertGreaterEqual(float(window["sash"][0].get_stroke_width()), g["minSashStroke"])
        tree = ast.parse((DEMAND_CLIP / CASES["clips"][0] / "🐍️.py").read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, (ast.Import, ast.Assign, ast.ClassDef, ast.FunctionDef)) for n in tree.body))


if __name__ == "__main__":
    unittest.main()
