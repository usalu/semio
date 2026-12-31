"""♨️ System-losses plant: side-view radiator on the wall under the window, occupant facing it, soil without diagonal ticks."""
from __future__ import annotations

import importlib
import json
import os
import sys
import unittest
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class SystemRadiatorPersonTest(unittest.TestCase):
    def test_plant_draws_the_side_view_under_the_window(self):
        """🪟 The section shows the panel edge-on, never its front, and the ground as a soil band."""
        case = CASES["plant"]
        plant = SOURCE.read_text(encoding="utf-8").split("def _plant(")[1].split("def _grow(")[0]
        for key in ("cast", "underWindow", "sillFit", "personMirror", "motion", "soil"):
            self.assertIn(case[key], plant, key)
        for needle in (*case["forbidFrontViews"], case["forbidStaticStaffage"], case["forbidWallStrip"], case["forbidTicks"]):
            self.assertNotIn(needle, plant)

    def test_radiator_touches_the_inner_wall_below_the_sill(self):
        """📏 Measured with numpy over the filled parts: left edge on the wall face, slim depth, top below the sill, feet above the floor."""
        losses = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.♨️system-losses.🐍️")
        plant, g = losses._plant(), CASES["geometry"]
        points = np.vstack([m.points for m in plant["radiator"].get_family() if len(getattr(m, "points", [])) and m.get_fill_opacity() > 0])
        room, metre = plant["room"], losses.room_metre(plant["room"]["h"])
        self.assertAlmostEqual(points[:, 0].min(), float(room["x_l"]) + g["wallGapU"], delta=g["tolerance"])
        self.assertLessEqual(np.ptp(points[:, 0]), g["maxDepthM"] * metre)
        self.assertLessEqual(points[:, 1].max(), float(room["win_lo"]))
        self.assertGreaterEqual(points[:, 1].min(), float(room["y_f"]) - g["tolerance"])


if __name__ == "__main__":
    unittest.main()
