"""🔲 A pulse lights the outline of a box only: fills and lettering stay exactly as they were, so nothing turns cream on cream."""
from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np
from manim import Rectangle, Text, VGroup

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
CLIPS = "🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip"
scenery = importlib.import_module(f"{CLIPS}.🏠️scenery.🐍️")


class BorderPulseTest(unittest.TestCase):
    def test_fill_and_text_are_untouched_while_the_outline_flares(self):
        box = Rectangle(width=CASES["width"], height=CASES["height"], fill_opacity=CASES["fillOpacity"], fill_color=CASES["fill"])
        card = VGroup(box, Text(CASES["text"]).scale(0.4))
        before = [np.array(part.fill_rgbas) for part in card.family_members_with_points()]
        pulse = scenery.border_pulse(box)
        pulse.begin()
        strengths = []
        for alpha in CASES["samples"]:
            pulse.interpolate(alpha)
            for part, rgbas in zip(card.family_members_with_points(), before):
                np.testing.assert_array_equal(part.fill_rgbas, rgbas)
            parts = pulse.mobject.family_members_with_points()
            self.assertTrue(all(np.all(part.fill_rgbas[:, 3] == 0) for part in parts))
            strengths.append(max(float(part.get_stroke_opacity()) for part in parts))
        self.assertAlmostEqual(strengths[0], 0.0)
        self.assertAlmostEqual(strengths[-1], 0.0)
        self.assertAlmostEqual(max(strengths), 1.0, places=2)

    def test_a_whole_card_pulses_at_its_box_and_not_at_its_letters(self):
        box = Rectangle(width=CASES["width"], height=CASES["height"], fill_opacity=CASES["fillOpacity"], fill_color=CASES["fill"])
        pulse = scenery.border_pulse(VGroup(box, Text(CASES["text"], stroke_width=0).scale(0.4)))
        parts = pulse.mobject.family_members_with_points()
        self.assertEqual(len(parts), 1)
        np.testing.assert_allclose(parts[0].points, box.points)


if __name__ == "__main__":
    unittest.main()
