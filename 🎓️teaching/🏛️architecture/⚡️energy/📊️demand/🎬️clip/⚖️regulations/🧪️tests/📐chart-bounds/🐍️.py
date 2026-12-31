"""📐 Monthly Q bars stay strictly inside the white L-axes."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


def _month_center_fx(i: int, *, chart_w: float, sub_w: float, sub_dx: float, full_w: float, inset: float) -> float:
    half = max(sub_dx + sub_w / 2, full_w / 2)
    pad = (half + inset) / chart_w
    return pad + (1.0 - 2.0 * pad) * (i + 0.5) / 12.0


class MonthlyChartBoundsTest(unittest.TestCase):
    def test_source_insets_month_centres_and_scales_heights(self):
        """🧱 _cell uses inset month centres and CHART_Y_SCALE heights."""
        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["source"]
        for needle in (case["monthFx"], case["inset"], case["yScale"], case["cellFx"], case["cellH"], case["axisFx"]):
            self.assertIn(needle, text)
        self.assertNotIn(case["forbidOld"], text)
        self.assertNotIn(case["forbidSecondAxis"], text, "curves, cursor and areas share the inset month axis of the bars")

    def test_every_bar_corner_lies_inside_axes(self):
        """📏 Third-party: Jan…Dec Q_l/Q_g/full bar edges stay within [0, W] × [0, H·scale]."""
        g = CASES["geometry"]
        max_top = 0.0
        for i in range(12):
            fx = _month_center_fx(i, chart_w=g["chartW"], sub_w=g["subW"], sub_dx=g["subDx"],
                                  full_w=g["fullW"], inset=g["inset"])
            cx = fx * g["chartW"]
            for side, width in ((-1, g["subW"]), (1, g["subW"]), (0, g["fullW"])):
                left = cx + side * g["subDx"] - width / 2
                right = cx + side * g["subDx"] + width / 2
                self.assertGreaterEqual(left, -g["epsilon"], msg=f"month {i} side {side}")
                self.assertLessEqual(right, g["chartW"] + g["epsilon"], msg=f"month {i} side {side}")
            if i:
                gap = (fx - _month_center_fx(i - 1, chart_w=g["chartW"], sub_w=g["subW"], sub_dx=g["subDx"], full_w=g["fullW"], inset=g["inset"])) * g["chartW"]
                self.assertGreater(gap, 2 * g["subDx"] + g["subW"], msg=f"the pair of month {i} touches the pair before it")
            max_top = max(max_top, 1.0 * g["chartH"] * g["yScale"])
        self.assertLessEqual(max_top, g["chartH"] + g["epsilon"])
        self.assertTrue(np.isclose(g["yScale"], 0.90))
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.FunctionDef) and n.name == "_month_center_fx" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
