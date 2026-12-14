"""🌡️ Verlustseite innen/außen thermometers sit higher above the formula band."""
from __future__ import annotations

import ast
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[2] / "🐍️.py"


class VerlustThermoHigherTest(unittest.TestCase):
    def test_thermo_pair_bottom_raised(self):
        """⬆️ Beat2 places the pair at a higher baseline than the old -1.15 landing."""
        case = CASES["placement"]
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat2_Verlustseite")[1].split("class ")[0]
        self.assertIn(case["required"], beat)
        self.assertNotIn(case["forbid"], beat)
        self.assertAlmostEqual(case["newBottom"] - case["oldBottom"], case["lift"], places=2)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        self.assertTrue(any(isinstance(n, ast.ClassDef) and n.name == "Beat2_Verlustseite" for n in tree.body))


if __name__ == "__main__":
    unittest.main()
