"""🧪 Kühlung summer strategy blinds and purge tracks sit on the outer leaf."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"


class CoolingSummerWindowTest(unittest.TestCase):
    def test_blinds_and_through_use_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["required"]:
            self.assertIn(needle, text)
        for needle in CASES["forbid"]:
            self.assertNotIn(needle, text)

    def test_house_windows_detailed_outer_leaf_casements(self):
        """🪟 Overview house sash sits on the outer leaf with joinery like the improved heating houses."""
        import importlib

        import numpy as np

        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["casements"]
        for needle in case["required"]:
            self.assertIn(needle, text)

        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        module = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️"
        )
        hs = module.detail_house_windows(
            visuals.house_section(np.array([-3.85, -0.05, 0.0]), scale=case["scale"])
        )
        outer = hs["bottom_left"][0]
        for window in hs["windows"]:
            self.assertAlmostEqual(window["outer"], outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(len(window["joinery"]), case["min_joinery"])
            self.assertGreaterEqual(len(window["sash"][1]), case["min_muntins"])
            xs = [v[0] for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(min(xs), outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(float(window["sash"][0].get_stroke_width()), case["min_sash_stroke"])
            for line in window["joinery"]:
                self.assertEqual(line.get_stroke_color(), window["sash"][0].get_stroke_color())

    def test_window_shading_uses_shared_raffstore_glyph(self):
        """🪟 Sonnenschutz on the house is raffstore_glyph — not the old staffage cast boxes."""
        import importlib

        text = SOURCE.read_text(encoding="utf-8")
        blinds_fn = text.split("def _blinds(")[1].split("\ndef ")[0]
        case = CASES["blinds"]
        for needle in case["required"]:
            self.assertIn(needle, blinds_fn)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, blinds_fn)
        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        hs = visuals.house_section(__import__("numpy").array([-3.85, -0.05, 0.0]), scale=0.8)
        for win in hs["windows"]:
            height = win["lintel"] - win["sill"]
            depth = min(0.20, 0.45 * height)
            glyph = visuals.raffstore_glyph(win["outer"] - depth * 0.35, win["lintel"] + 0.02, win["sill"] - 0.02)
            metre = glyph["metre"]
            chord = float(__import__("numpy").linalg.norm(glyph["slats"][0][1] - glyph["slats"][0][0]))
            self.assertAlmostEqual(chord, visuals.RAFFSTORE_LAMELLA_M * metre)
            self.assertLess(glyph["group"].width, height)

    def test_envelope_stroke_tracks_house_outer_silhouette(self):
        """🏠 Red Hülle path uses house_section.outer — no offset past the white eaves."""
        import importlib

        import numpy as np

        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat1_LastZuerstSenken")[1].split("\nclass ")[0]
        case = CASES["envelope"]
        for needle in case["required"]:
            self.assertIn(needle, beat)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, beat)

        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        hs = visuals.house_section(np.array([0.0, 0.0, 0.0]), scale=0.8)
        outer = hs["outer"]
        case_pts = CASES["envelope"]["silhouette"]
        self.assertEqual(len(outer), case_pts["count"])
        drop = np.array([0.0, -case_pts["roof_depth"] * case_pts["scale"], 0.0])
        self.assertTrue(np.allclose(outer[2], hs["eave_left"] + drop))
        self.assertTrue(np.allclose(outer[3], hs["eave_left"]))
        self.assertTrue(np.allclose(outer[4], hs["roof_peak"]))
        self.assertTrue(np.allclose(outer[5], hs["eave_right"]))
        self.assertTrue(np.allclose(outer[6], hs["eave_right"] + drop))
        self.assertAlmostEqual(outer[0][0], hs["bottom_left"][0], places=9)
        self.assertAlmostEqual(outer[0][1], hs["floor"].get_bottom()[1], places=9)
        self.assertAlmostEqual(outer[1][1], hs["roof_wall_outer_top"], places=9)
        self.assertAlmostEqual(outer[7][1], hs["roof_wall_outer_top"], places=9)
        self.assertAlmostEqual(outer[8][0], hs["bottom_right"][0], places=9)
        self.assertLessEqual(outer[3][0], hs["bottom_left"][0] + 1e-9)
        self.assertGreaterEqual(outer[5][0], hs["bottom_right"][0] - 1e-9)
        self.assertAlmostEqual(outer[3][0], hs["bottom_left"][0] - case_pts["eave"] * case_pts["scale"], places=9)
        self.assertAlmostEqual(outer[5][0], hs["bottom_right"][0] + case_pts["eave"] * case_pts["scale"], places=9)

    def test_narration_feedback_phrases(self):
        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["narration"]
        for token in case["required"]:
            with self.subTest(required=token):
                self.assertIn(token, text)
        for token in case["forbid"]:
            with self.subTest(forbid=token):
                self.assertNotIn(token, text)


if __name__ == "__main__":
    unittest.main()
