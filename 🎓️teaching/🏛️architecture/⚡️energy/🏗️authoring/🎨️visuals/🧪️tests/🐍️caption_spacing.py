"""🧪 A temperature reads the same however its degree sign is written, a leading minus stays with its number, and text that touches a formula in a subtitle keeps a letter gap.

https://docs.gtk.org/Pango/
"""

from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
FONTS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️caption_spacing.json").read_text(encoding="utf-8"))


def glyphs(mobject):
    return sorted((part for part in mobject.family_members_with_points() if max(part.width, part.height) > CASES["markerSize"]), key=lambda part: part.get_left()[0])


def degree(mobject):
    sign, letter = glyphs(mobject)[-2:]
    return letter.get_left()[0] - sign.get_right()[0], sign.get_top()[1] - letter.get_top()[1]


class CaptionSpacingTest(unittest.TestCase):
    def setUp(self):
        FONTS.apply_body_font()
        self.size = FONTS.CAPTION_FONT_SIZE

    def test_degree_sign_matches_the_plain_text_of_pango(self):
        gap, lift = degree(FONTS.body_text(CASES["degree"]["reference"], font_size=self.size, color=VISUALS.P_WHITE))
        for source in CASES["degree"]["formulas"]:
            with self.subTest(source=source):
                found_gap, found_lift = degree(VISUALS.math_text(source, font_size=self.size))
                self.assertAlmostEqual(found_gap, gap, delta=CASES["tolerance"])
                self.assertAlmostEqual(found_lift, lift, delta=CASES["tolerance"])

    def test_leading_minus_stays_with_its_number(self):
        def gap(mobject):
            minus, digit = glyphs(mobject)[-3:-1]
            return digit.get_left()[0] - minus.get_right()[0]

        case = CASES["sign"]
        expected = gap(FONTS.body_text(case["reference"], font_size=self.size, color=VISUALS.P_WHITE))
        for source in case["leading"]:
            with self.subTest(source=source):
                self.assertAlmostEqual(gap(VISUALS.math_text(source, font_size=self.size)), expected, delta=case["tolerance"])
        for source in case["between"]:
            with self.subTest(source=source):
                self.assertGreater(gap(VISUALS.math_text(source, font_size=self.size)), case["betweenGapPerCap"] * VISUALS._math_metrics(float(self.size))["cap"])

    def test_text_touching_a_formula_keeps_a_letter_gap(self):
        case, cap = CASES["joint"], VISUALS._math_metrics(float(self.size))["cap"]
        for text in case["captions"]:
            with self.subTest(text=text):
                row, lines = VISUALS._caption_label(text, VISUALS._narration.plain_text(text), self.size, VISUALS.P_WHITE)
                self.assertEqual(lines, 1)
                boxes = [box for box in row if glyphs(box)]
                chunks = VISUALS._narration.line_chunks(VISUALS._narration.clusters(text))
                self.assertEqual(len(boxes), len(chunks))
                for before, after, (_, _, spaced) in zip(boxes, boxes[1:], chunks[1:]):
                    if not spaced:
                        gap = glyphs(after)[0].get_left()[0] - max(part.get_right()[0] for part in glyphs(before))
                        self.assertGreaterEqual(gap, case["minimumGapPerCap"] * cap)
                        self.assertLessEqual(gap, case["maximumGapPerCap"] * cap)


if __name__ == "__main__":
    unittest.main()
