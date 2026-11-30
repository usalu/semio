"""🟠 Thermal-bridge dots leave the scene once they have become the Wärmebrücken stack bar."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name('🔣️.cases.json').read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class BridgeDotsClearTest(unittest.TestCase):
    def test_dots_are_removed_immediately_after_stack_morph(self):
        """🧹 After bridge-dots-into-stack-bar, every Dot is removed — GrowFromCenter left them as top-level scene mobjects."""
        case = CASES["clearAfterMorph"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Verlustseite")[1].split("class ")[0]
        wb = beat.split('subtitle_text(self.NARRATION, "wb_wert")')[1].split('subtitle_text(self.NARRATION, "lueftung")')[0]
        self.assertIn(case["morph"], wb)
        self.assertIn(case["remove"], wb)
        self.assertLess(wb.index(case["morph"]), wb.index(case["remove"]))
        self.assertLess(wb.index(case["remove"]), wb.index(case["forbidAfter"]))
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Verlustseite" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
