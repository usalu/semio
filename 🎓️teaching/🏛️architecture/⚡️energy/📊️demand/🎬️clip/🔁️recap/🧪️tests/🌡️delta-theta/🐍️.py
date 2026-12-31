"""🌡️ Δθ measure between the Verlustseite thermometers grows with the fill, not after it."""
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


class DeltaThetaMeasureTimingTest(unittest.TestCase):
    def test_measure_arrow_is_on_scene_before_thermometer_fill(self):
        """📐 Source keeps the dim_arrow with the columns — never a late lone add after the fill play."""
        case = CASES["measureWithFill"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Verlustseite")[1].split("class ")[0]
        dt = beat.split('subtitle_text(self.NARRATION, "dt")')[1].split('subtitle_text(self.NARRATION, "t")')[0]
        self.assertIn(case["addWithColumns"], dt)
        self.assertNotIn(case["forbidLateAdd"], dt)
        self.assertLess(dt.index(case["addWithColumns"]), dt.index(case["levelFill"]))

    def test_authored_levels_match_narrated_ten_kelvin_via_numpy(self):
        """🧮 Independent numpy check: (level_in − level_out) · 40 K equals the narrated 10 K."""
        case = CASES["measureWithFill"]
        authored = 40.0 * (case["levelIn"] - case["levelOut"])
        oracle = float(np.ptp(np.asarray([case["levelIn"], case["levelOut"]], dtype=float)) * case["scaleK"])
        self.assertAlmostEqual(authored, case["deltaK"])
        self.assertAlmostEqual(oracle, case["deltaK"])
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(node, ast.FunctionDef) and node.name == "_thermo_pair" for node in tree.body))


    def test_line_ends_at_both_liquid_levels_during_the_whole_fill(self):
        """📏 The drawn ends agree with the tops of the two drawn columns, and the line stays hidden while there is no span."""
        case = CASES["lineOnLevels"]
        pair = SCENE._thermo_pair(*case["at"], height=case["height"], gap=case["gap"])
        inside, outside, line = pair["in"], pair["out"], pair["arrow"]
        for share in case["fillShares"]:
            with self.subTest(share=share):
                inside["level"].set_value(share * case["levelIn"])
                outside["level"].set_value(share * case["levelOut"])
                for mob in (inside["column"], outside["column"], line):
                    mob.update()
                ends = np.sort([line[0].get_start()[1], line[0].get_end()[1]])
                levels = [outside["column"].get_all_points()[:, 1].max(), inside["column"].get_all_points()[:, 1].max()]
                np.testing.assert_allclose(ends, levels, atol=case["tolerance"])
                self.assertEqual(line[0].get_stroke_opacity() > 0, share > 0)


if __name__ == "__main__":
    unittest.main()
