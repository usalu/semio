"""🌀 The heat pump outdoors has its real size at any metre, stands on its feet and shows a fan inside its casing."""
from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np
from manim import Rectangle

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
CLIPS = "🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip"
scenery = importlib.import_module(f"{CLIPS}.🏠️scenery.🐍️")


def bounds(mob):
    """📐 Outline (x0, x1, y0, y1) of everything drawn, measured from the points."""
    points = np.concatenate([part.points for part in mob.family_members_with_points()])
    return points[:, 0].min(), points[:, 0].max(), points[:, 1].min(), points[:, 1].max()


class OutdoorUnitTest(unittest.TestCase):
    def test_size_foot_and_fan(self):
        for metre in CASES["metres"]:
            with self.subTest(metre=metre):
                foot = np.array(CASES["foot"])
                unit = scenery.outdoor_unit(foot, metre)
                oracle = Rectangle(width=CASES["widthM"] * metre, height=CASES["heightM"] * metre).move_to(foot + np.array([0.0, CASES["heightM"] * metre / 2, 0.0]))
                np.testing.assert_allclose(bounds(unit), bounds(oracle), atol=1e-6)
                fan, case = bounds(unit[-1]), bounds(oracle)
                self.assertTrue(case[0] < fan[0] and fan[1] < case[1] and case[2] < fan[2] and fan[3] < case[3])


if __name__ == "__main__":
    unittest.main()
