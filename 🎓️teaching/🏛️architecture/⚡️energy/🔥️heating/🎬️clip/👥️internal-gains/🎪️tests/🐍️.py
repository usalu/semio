"""🧪 Internal-gains beat layout contracts."""

from __future__ import annotations

import importlib
import json
import os
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
GAINS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.👥️internal-gains.🐍️")


def _scene_body(text: str, scene: str) -> str:
    start = text.index(f"class {scene}")
    end = text.find("\nclass ", start + 1)
    return text[start:] if end < 0 else text[start:end]


class FormulaEdgeBuffTest(unittest.TestCase):
    def test_formula_edge_buff_clears_caption(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(f"FORMULA_EDGE_BUFF = {CASES['formulaEdgeBuff']['value']}", text)
        self.assertGreaterEqual(CASES["formulaEdgeBuff"]["value"], VISUALS.FORMULA_PANEL_EDGE_BUFF)
        self.assertGreaterEqual(CASES["formulaEdgeBuff"]["value"], CASES["formulaEdgeBuff"]["min"])


class Beat5DinCaptionTest(unittest.TestCase):
    def test_din_caption_is_single_line(self):
        case = CASES["beat5DinCaption"]
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), case["sceneClass"])
        self.assertIn(case["requiredDe"], body)
        self.assertIn(case["requiredEn"], body)
        self.assertNotIn(case["forbiddenDe"], body)
        os.environ.setdefault("SEMIO_LANGUAGE", "de")
        narration = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📝️narration.🐍️")
        fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        for clause in (case["requiredDe"], case["requiredEn"]):
            _label, n_lines = VISUALS._caption_label(
                clause, narration.plain_text(clause), fonts.CAPTION_FONT_SIZE, VISUALS.P_WHITE
            )
            self.assertEqual(n_lines, case["maxLines"], clause)


class OfficeClearsFormulaTest(unittest.TestCase):
    def test_office_floor_and_stack_clear_the_formula_band(self):
        case = CASES["officeClearsFormula"]
        office = GAINS._office()
        self.assertGreaterEqual(office["y_f"] - case["formulaTop"], case["minGap"])
        self.assertAlmostEqual(GAINS.OFFICE_FLOOR_Y, office["y_f"], places=9)
        stack_top = GAINS.OFFICE_FLOOR_Y + GAINS.PHI_INT_W * GAINS.STACK_UNIT
        self.assertLessEqual(stack_top + case["stackHeadroom"], case["safeTop"])

    def test_three_term_panel_stays_below_the_office(self):
        case = CASES["officeClearsFormula"]
        _row, box, _items = GAINS.math_panel(GAINS._sum_parts(["p", "e", "l"], lead="int"), edge_buff=GAINS.FORMULA_EDGE_BUFF)
        self.assertLessEqual(float(box.get_top()[1]), case["formulaTop"])
        self.assertGreaterEqual(GAINS._office()["y_f"] - float(box.get_top()[1]), case["minGap"])


class OfficeColumnsTest(unittest.TestCase):
    def test_room_tokens_stack_and_values_do_not_share_x(self):
        case = CASES["officeColumns"]
        room = GAINS._office()["room"]
        room_right = room["x_r"] + room["wall"]
        token = GAINS._token("e", 0.0, 100.0)
        stack_left = GAINS.STACK_X - GAINS.STACK_W / 2
        value_right = GAINS.STACK_X + GAINS.STACK_W / 2 + 0.2 + case["valueWidth"]
        self.assertGreaterEqual(float(token.get_left()[0]) - room_right, case["minGap"])
        self.assertGreaterEqual(stack_left - float(token.get_right()[0]), 0.05)
        self.assertLessEqual(value_right, case["frameRight"])

    def test_beat2_card_and_split_bar_clear_the_room(self):
        case = CASES["officeColumns"]
        beat2 = CASES["beat2Card"]
        room = GAINS._office()["room"]
        card = GAINS.watt_anchor(GAINS.PHI_P_W, compare="seated", title=GAINS.tr("a seated person", "eine sitzende Person"), color=GAINS.PASTEL_YELLOW)
        card.move_to(np.array([4.65, 1.45, 0.0]))
        self.assertGreaterEqual(float(card.get_left()[0]) - (room["x_r"] + room["wall"]), case["minGap"])
        self.assertLessEqual(float(card.get_right()[0]), case["frameRight"])
        tag_top = GAINS.B2_SPLIT_AT[1] + 0.42 + beat2["tagHalfHeight"]
        self.assertGreaterEqual(float(card.get_bottom()[1]) - tag_top, beat2["minGap"])
        bar_left = GAINS.B2_SPLIT_AT[0] - 1.7
        self.assertGreaterEqual(bar_left - (room["x_r"] + room["wall"]), case["minGap"])
        self.assertLessEqual(bar_left + GAINS.PHI_P_TOTAL_W * GAINS.B2_SPLIT_UNIT, case["frameRight"])


class Beat5PlanTest(unittest.TestCase):
    def test_plan_stays_left_of_the_density_panel_below_its_top(self):
        case = CASES["beat5Plan"]
        plan = GAINS._plan(GAINS.B5_PLAN_UNIT)
        plan["group"].move_to(GAINS.B5_PLAN_C)
        floor = plan["floor"]
        _row, box, _items = GAINS.math_panel([
            ("q_int", r"q_{\mathrm{i}}", GAINS.COLOR_HEAT), (None, "=", GAINS.PASTEL_WHITE),
            ("frac", rf"\frac{{{GAINS._q_dot('int')}}}{{A_{{\mathrm{{N}}}}}}", GAINS.PASTEL_WHITE),
            (None, r"\quad[q_{\mathrm{i}}] = \frac{\mathrm{W}}{\mathrm{m^{2}}}", GAINS.PASTEL_WHITE),
        ], edge_buff=GAINS.FORMULA_EDGE_BUFF)
        self.assertAlmostEqual(float(box.get_left()[0]), case["formulaLeft"], delta=0.05)
        self.assertAlmostEqual(float(box.get_top()[1]), case["formulaTop"], delta=0.05)
        wall_t = GAINS.PLAN_WALL_M * GAINS.B5_PLAN_UNIT
        self.assertLessEqual(float(floor.get_right()[0]), float(box.get_left()[0]) - case["minGap"])
        self.assertGreaterEqual(float(floor.get_bottom()[1]) - wall_t - case["dimOffset"] - case["labelDrop"], -2.3)
        d_dim_x = float(floor.get_right()[0]) + wall_t + case["dimOffset"]
        self.assertTrue(d_dim_x < float(box.get_left()[0]) or float(floor.get_bottom()[1]) >= float(box.get_top()[1]) + case["minGap"])

    def test_plan_measures_five_by_four_metres(self):
        plan = GAINS._plan(GAINS.B5_PLAN_UNIT)
        self.assertAlmostEqual(plan["floor"].width / GAINS.B5_PLAN_UNIT, GAINS.ROOM_W_M, places=9)
        self.assertAlmostEqual(plan["floor"].height / GAINS.B5_PLAN_UNIT, GAINS.ROOM_D_M, places=9)


if __name__ == "__main__":
    unittest.main()
