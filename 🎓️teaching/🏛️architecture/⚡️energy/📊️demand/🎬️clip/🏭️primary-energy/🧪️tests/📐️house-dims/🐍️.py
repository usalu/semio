"""📐 The height lines of both houses keep clear of the red envelopes, the eaves and the frame."""
from __future__ import annotations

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


def _half_stroke(mob) -> float:
    """🖊️ Half of the drawn stroke width in scene units."""
    return mob.get_stroke_width() / 200


class HouseDimensionLinesTest(unittest.TestCase):
    def setUp(self):
        """🏠 Real houses, envelopes and dimension lines at the places of the scene."""
        self.houses = [SCENE._house(x, SCENE.G4, SCENE.S4) for x in (SCENE.XD, SCENE.XR)]
        self.envelopes = [SCENE._envelope(hs, SCENE.S4) for hs in self.houses]
        self.lines = [SCENE._house_dims(hs, SCENE.S4)[0] for hs in self.houses]

    def test_height_line_is_clear_of_its_red_envelope(self):
        """📏 The gap between the end tick and the outer edge of the red stroke is at least the required distance."""
        for envelope, line in zip(self.envelopes, self.lines):
            gap = envelope.get_all_points()[:, 0].min() - _half_stroke(envelope) - line.get_all_points()[:, 0].max()
            self.assertGreaterEqual(gap, CASES["minGap"])

    def test_reference_line_is_clear_of_the_design_house(self):
        """🏘️ The line between the houses does not touch the eave of the left one."""
        gap = self.lines[1].get_all_points()[:, 0].min() - self.houses[0]["group"].get_all_points()[:, 0].max()
        self.assertGreaterEqual(gap, CASES["minGap"])

    def test_design_line_stays_in_the_safe_area(self):
        """🖼️ The left line does not leave the safe area of the frame."""
        self.assertGreaterEqual(self.lines[0].get_all_points()[:, 0].min(), CASES["safeLeft"] - CASES["tolerance"])

    def test_height_line_spans_the_wall(self):
        """📐 Its ends are the foot and the top of the outer wall."""
        for hs, line in zip(self.houses, self.lines):
            np.testing.assert_allclose([line[0].get_start()[1], line[0].get_end()[1]], [hs["bottom_left"][1], hs["top_left"][1]], atol=CASES["tolerance"])


if __name__ == "__main__":
    unittest.main()
