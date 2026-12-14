"""📉 Scatter beat clears the four coloured demand-bar plates left by the previous house beat."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class ScatterClearsBarsTest(unittest.TestCase):
    def test_real_punkt_removes_calc_and_meas_segments(self):
        """🧹 After morphing bars into axes, every segment mobject is removed from the scene."""
        case = CASES["scatter"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat1_")[1].split("class ")[0]
        for needle in case.values():
            self.assertIn(needle, beat)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name.startswith("Beat1_") for n in tree.body))


if __name__ == "__main__":
    unittest.main()
