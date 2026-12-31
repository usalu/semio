"""🔥️ Heat-loss marks of the design-load house leave the outer faces straight, short and at right angles, so nothing reads as rising air."""
from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
CLIP = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.⚡️demand-power.🐍️")


class LossPathsTest(unittest.TestCase):
    def test_loss_paths_are_straight_short_and_perpendicular(self):
        """📐 Each path is a line along the outward normal of its wall or roof face and starts outside of it."""
        house = CLIP._heated_house(np.array(CASES["house"]["center"]), CASES["house"]["scale"])
        section = house["hs"]
        slope = section["eave_right"] - section["roof_peak"]
        faces = [np.array([0.0, 1.0, 0.0])] * len(house["wall_paths"]) + [slope / np.linalg.norm(slope)]
        self.assertEqual(len(house["paths"]), CASES["paths"])
        for path, face in zip(house["paths"], faces):
            start, end = path.get_start(), path.get_end()
            run = (end - start) / np.linalg.norm(end - start)
            self.assertLessEqual(np.linalg.norm(end - start), CASES["maxLength"])
            self.assertLess(np.degrees(np.arcsin(abs(float(run @ face)))), CASES["maxTiltDeg"])
            for part in np.linspace(0.0, 1.0, 9):
                offset = path.point_from_proportion(part) - start
                self.assertLess(np.linalg.norm(offset - (offset @ run) * run), CASES["maxCurve"])
        for path in house["wall_paths"]:
            self.assertGreater(float(path.get_start()[0]), float(section["bottom_right"][0]))


if __name__ == "__main__":
    unittest.main()
