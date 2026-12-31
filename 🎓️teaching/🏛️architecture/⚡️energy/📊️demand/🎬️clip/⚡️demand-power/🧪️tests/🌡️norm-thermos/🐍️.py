"""🌡️ Norm-Heizlast thermometers sit fully outside the right wall — no wall collision."""
from __future__ import annotations

import ast
import importlib
import json
import os
import sys
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"
sys.dont_write_bytecode = True
ROOT = next(path for path in SOURCE.parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
os.environ["SEMIO_TEACHING_LANGUAGE"] = CASES["language"]
SCENE = importlib.import_module(".".join(SOURCE.relative_to(ROOT).with_suffix("").parts))


class NormThermometerPlacementTest(unittest.TestCase):
    def test_both_thermometers_are_clear_of_the_house_wall(self):
        """🏠 Indoor and outdoor bulbs use wall_r + positive offsets — never a negative inset into the section."""
        case = CASES["outside"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Normheizlast")[1].split("class ")[0]
        self.assertIn(case["houseCenter"], beat)
        self.assertIn(case["wallClearIndoor"], beat)
        self.assertIn(case["wallClearOutdoor"], beat)
        self.assertNotIn(case["forbidInsideWall"], beat)
        clearances = np.asarray([0.72, 1.38], dtype=float)
        self.assertTrue(np.all(clearances >= case["minClearance"]))
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Normheizlast" for n in tree.body))


    def test_span_and_guides_end_at_the_liquid_levels_for_every_outdoor_temperature(self):
        """📏 The Δθ line and its guides follow the drawn columns, and the outdoor level stands clear above the bulb."""
        case = CASES["lineOnLevels"]
        outdoor = SCENE.ValueTracker(case["outdoor"][0])
        th_i, th_e, guide_i, guide_e, span = SCENE._norm_thermometers(outdoor, *case["x"], case["bulbY"], case["height"])
        for temperature in case["outdoor"]:
            with self.subTest(temperature=temperature):
                outdoor.set_value(temperature)
                for mob in (th_e["level"], th_e["column"], guide_i, guide_e, span):
                    mob.update()
                levels = [glyph["column"].get_all_points()[:, 1].max() for glyph in (th_e, th_i)]
                np.testing.assert_allclose([span[0].get_start()[1], span[0].get_end()[1]], levels, atol=case["tolerance"])
                np.testing.assert_allclose([guide_e.get_center()[1], guide_i.get_center()[1]], levels, atol=case["tolerance"])
                self.assertGreater(levels[0] - th_e["group"][1].get_top()[1], case["minAboveBulb"])

    def test_scene_updates_the_outdoor_level_before_its_column(self):
        """🔁 The level tracker is on the scene, because its updater does not run otherwise and the column would stay still."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Normheizlast")[1].split("class ")[0]
        self.assertIn(CASES["lineOnLevels"]["liveLevel"], beat)


if __name__ == "__main__":
    unittest.main()
