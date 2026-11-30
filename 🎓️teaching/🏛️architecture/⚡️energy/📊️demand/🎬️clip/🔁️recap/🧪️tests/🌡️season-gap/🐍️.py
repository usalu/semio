"""🌡️ Winter→summer balance gap morphs live and slowly — no sudden FadeOut/FadeIn of the difference."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class SeasonGapSmoothTest(unittest.TestCase):
    def test_summer_pans_morph_with_live_gap_over_four_seconds(self):
        """⏳ One always_redraw gap stays on scene; season tracker eases over 4.2 s so Q_h→Q_c is readable."""
        case = CASES["smoothSummer"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat4_WinterUndSommer")[1].split("class ")[0]
        self.assertIn(case["liveGap"], beat)
        self.assertIn(case["addGap"], beat)
        self.assertIn(case["seasonDuration"], beat)
        self.assertIn(case["climateDuration"], beat)
        self.assertNotIn(case["forbidFadeOutGap"], beat)
        self.assertNotIn(case["forbidSecondGap"], beat)
        schalen = beat.split('subtitle_text(self.NARRATION, "juli_schalen")')[1].split('subtitle_text(self.NARRATION, "juli_ueberschuss")')[0]
        self.assertIn(case["seasonDuration"], schalen)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat4_WinterUndSommer" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
