"""🧪 Conduction beat layout contracts."""

from __future__ import annotations

import json
import os
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"


def _scene_body(text: str, scene: str) -> str:
    start = text.index(f"class {scene}")
    end = text.find("\nclass ", start + 1)
    return text[start:] if end < 0 else text[start:end]


class Beat4WattCaptionTest(unittest.TestCase):
    def test_u_caption_fits_and_clears_the_panel(self):
        case = CASES["beat4WattCaption"]
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), case["sceneClass"])
        self.assertIn(case["requiredDe"], body)
        self.assertIn(case["requiredEn"], body)
        self.assertNotIn(case["forbiddenDe"], body)
        os.environ.setdefault("SEMIO_LANGUAGE", "de")
        visuals = __import__("importlib").import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        narration = __import__("importlib").import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📝️narration.🐍️")
        fonts = __import__("importlib").import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        self.assertIn("edge_buff=COMPARE_PANEL_BUFF", body)
        buff = float(SOURCE.read_text(encoding="utf-8").split("\nCOMPARE_PANEL_BUFF = ")[1].split("\n")[0])
        for clause in (case["requiredDe"], case["requiredEn"]):
            _label, n_lines = visuals._caption_label(
                clause, narration.plain_text(clause), fonts.CAPTION_FONT_SIZE, visuals.P_WHITE
            )
            self.assertLessEqual(n_lines, case["maxLines"], clause)
            _row, box, _items = visuals.math_panel([("r", r"R_{\mathrm{T}} = \Sigma\,\frac{d}{\lambda}", visuals.P_WHITE)], edge_buff=buff)
            gap = float(box.get_bottom()[1] - visuals.caption_bar(clause).get_top()[1])
            self.assertGreaterEqual(gap, case["minPanelGap"], clause)


class BridgeMethodLayoutTest(unittest.TestCase):
    def test_bridge_method_notes_clear_formula_band(self):
        case = CASES["bridgeMethodLayout"]
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), case["sceneClass"])
        self.assertIn(f"base_y, k_h = {case['baseY']}, {case['kH']}", body)
        note_y = case["baseY"] - 0.8
        gap = abs(note_y - (-1.66))
        self.assertGreaterEqual(gap, case["minNoteFormulaGap"])


class BridgePsiDiffPanelTest(unittest.TestCase):
    def test_psi_labels_clear_before_diff_panel(self):
        """📐 Outer ψ fades before inner so formulas never stack on the chart or each other."""
        case = CASES["bridgePsiDiffPanel"]
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), case["sceneClass"])
        for needle in case["required"]:
            self.assertIn(needle, body)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)
        inner_at = body.index(case["required"][0])
        diff_fade_at = body.index(case["required"][1], inner_at)
        self.assertLess(inner_at, diff_fade_at)
        visuals = __import__("importlib").import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        self.assertGreater(1.95, visuals.FORMULA_PANEL_EDGE_BUFF)

if __name__ == "__main__":
    unittest.main()
