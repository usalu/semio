"""🧪 Thermal-mass room keeps the outer-leaf casement for night ventilation."""

from __future__ import annotations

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


if __name__ == "__main__":
    unittest.main()
