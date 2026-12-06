"""🧪 Kühlung solar scenes aim rays and the frame factor box at the outer sash."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CURRICULUM = Path(__file__).resolve().parents[4] / "🎬️clip" / "🔣️.json"


class CoolingSolarWindowTest(unittest.TestCase):
    def test_house_uses_detailed_outer_leaf_casements(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["casements"]["required"], text)

    def test_house_and_room_rays_use_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["houseRays"]["required"], text)
        self.assertNotIn(CASES["houseRays"]["forbid"], text)
        self.assertIn(CASES["roomRays"]["required"], text)
        self.assertNotIn(CASES["roomRays"]["forbid"], text)

    def test_frame_factor_hugs_outer_sash(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["frame"]["required"], text)
        self.assertNotIn(CASES["frame"]["forbid"], text)

    def test_electromagnetic_intro_keeps_straight_sun_rays(self):
        """☀️ EM caption stays; no sine-wave overlay among the house rays."""
        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat1_SolarIrradiance")[1].split("class ")[0]
        case = CASES["straightRays"]
        self.assertIn(case["required"], beat)
        self.assertIn(case["keepLabel"], beat)
        for needle in case["forbid"]:
            self.assertNotIn(needle, beat)
        shared = (Path(__file__).resolve().parents[4] / "🏗️authoring" / "🎨️visuals" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn("Parallel straight sun rays", shared)

    def test_cooling_solar_chapter_is_complete_without_heating_midcuts(self):
        """🎬 Cooling_04 keeps only native beats; Beat5 finishes every factor readout."""
        case = CASES["solarChapter"]
        curriculum = json.loads(CURRICULUM.read_text(encoding="utf-8"))
        cooling = next(video for video in curriculum["videos"] if video["id"] == "cooling")
        chapter = next(ch for ch in cooling["chapters"] if ch["scene"] == "Cooling_04_SolarRadiation")
        scenes = [segment["scene"] for segment in chapter["segments"]]
        self.assertEqual(scenes, case["scenes"])
        for name in case["forbidHeatingExcerpts"]:
            self.assertNotIn(name, scenes)
        beat5 = SOURCE.read_text(encoding="utf-8").split("class Beat5_SolarCoolingLoad")[1]
        self.assertNotIn(case["forbidWinMidY"], beat5)
        self.assertIn(case["gReadout"], beat5)
        self.assertIn(case["coolingNativeIntro"], beat5)

    def test_fc_uses_fundamentals_raffstore_glyph(self):
        """🪟 F_C drops the shared Raffstore glyph — not hand-drawn Line slats."""
        beat5 = SOURCE.read_text(encoding="utf-8").split("class Beat5_SolarCoolingLoad")[1]
        case = CASES["raffstore"]
        for needle in case["required"]:
            self.assertIn(needle, beat5)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, beat5)
        visuals = (Path(__file__).resolve().parents[4] / "🏗️authoring" / "🎨️visuals" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn("def raffstore_glyph(", visuals)
        glyph = __import__("importlib").import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        ).raffstore_glyph(0.0, 1.0, -1.0)
        self.assertAlmostEqual(glyph["ys"][0] - glyph["ys"][1], 0.07 * glyph["metre"], places=6)
        self.assertGreater(glyph["group"].height, 0)

    def test_solar_beats_hold_each_clause_at_reading_pace(self):
        """⏱️ Each caption gets its own hold; day-path and factors are not rushed under one line."""
        import importlib
        import os
        import re

        os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")
        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")

        text = SOURCE.read_text(encoding="utf-8")
        beat1 = text.split("class Beat1_SolarIrradiance")[1].split("class ")[0]
        beat5 = text.split("class Beat5_SolarCoolingLoad")[1]
        pace = CASES["pacing"]
        for key in pace["beat1Holds"]:
            self.assertIn(f'hold_for(self, self.NARRATION, "{key}"', beat1)
        self.assertIn(pace["beat1ChartDuring"], beat1)
        self.assertIn(pace["beat1Settle"], beat1)
        for key in pace["beat5Holds"]:
            self.assertIn(f'hold_for(self, self.NARRATION, "{key}"', beat5)
        self.assertIn(pace["beat5Settle"], beat5)
        self.assertNotIn(pace["forbidRushedResult"], beat5)

        found = re.findall(
            r'\(\s*"([^"]+)"\s*,\s*\n\s*r?"((?:[^"\\]|\\.)*)"\s*,\s*\n\s*r?"((?:[^"\\]|\\.)*)"\s*,?\s*\)',
            beat5.split("NARRATION = [", 1)[1].split("\n    ]", 1)[0],
            flags=re.S,
        )
        self.assertEqual([key for key, _, _ in found], pace["beat5Holds"])
        for key, en, de in found:
            seconds = visuals.subtitle_read_seconds([(key, en, de)], key)
            self.assertGreaterEqual(seconds, visuals.SUBTITLE_MIN_SECONDS)


if __name__ == "__main__":
    unittest.main()
