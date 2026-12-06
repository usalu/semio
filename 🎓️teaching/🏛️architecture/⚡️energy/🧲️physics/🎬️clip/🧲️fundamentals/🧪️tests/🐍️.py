"""🧪 Thermal-mass room keeps the outer-leaf casement for night ventilation."""

from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CURRICULUM = Path(__file__).resolve().parents[4] / "🎬️clip" / "🔣️.json"


class ThermalMassWindowTest(unittest.TestCase):
    def test_beat6_reuses_outer_leaf_casement(self):
        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat6_ThermischeMasse")[1].split("class ")[0]
        self.assertIn(CASES["thermalMassWindow"]["reuse"], beat)
        self.assertIn(CASES["thermalMassWindow"]["wall"], beat)
        for needle in CASES["thermalMassWindow"]["forbid"]:
            self.assertNotIn(needle, beat)

    def test_vacuum_teardown_finishes_before_day_clause(self):
        """🧹 Kühlung excerpts day→lag; vacuum FadeOut must not sit inside day."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat6_ThermischeMasse")[1].split("class ")[0]
        case = CASES["coolingDayExcerpt"]
        room = beat.index(case["roomHold"])
        teardown = beat.index(case["vacuumTeardown"], room)
        day = beat.index(case["dayCaption"], teardown)
        self.assertLess(room, teardown)
        self.assertLess(teardown, day)
        curriculum = json.loads(CURRICULUM.read_text(encoding="utf-8"))
        cooling = next(video for video in curriculum["videos"] if video["id"] == "cooling")
        chapter = next(ch for ch in cooling["chapters"] if ch["scene"] == "Cooling_03_TransmissionHumidity")
        day_excerpt = next(
            segment for segment in chapter["segments"]
            if segment.get("scene") == "Beat6_ThermischeMasse"
            and segment.get("clauses", {}).get("first") == case["coolingFirst"]
        )
        self.assertEqual(day_excerpt["clauses"]["last"], case["coolingLast"])


class KilowattHourSceneTest(unittest.TestCase):
    def beat(self):
        case = CASES["kilowattHourScene"]
        return case, SOURCE.read_text(encoding="utf-8").split(case["scene"])[1].split(case["next"])[0]

    def test_person_stands_beside_the_house_at_its_true_scale(self):
        case, beat = self.beat()
        self.assertIn(case["metreFromHouse"], beat)
        self.assertIn(case["personAtHouseScale"], beat)
        for needle in case["forbid"]:
            self.assertNotIn(needle, beat)

    def test_window_section_is_called_out_at_the_house(self):
        case, beat = self.beat()
        self.assertIn(case["detailCallout"], beat)

    def test_spoken_bubble_is_large_enough_to_read(self):
        case, beat = self.beat()
        self.assertIn(case["bubbleFont"], beat)
        self.assertIn(case["hFont"], beat)
        constants = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        self.assertGreaterEqual(constants.FORMULA_FONT_SIZE / constants.BODY_FONT_SIZE, case["minBubbleFontToBody"])


if __name__ == "__main__":
    unittest.main()
