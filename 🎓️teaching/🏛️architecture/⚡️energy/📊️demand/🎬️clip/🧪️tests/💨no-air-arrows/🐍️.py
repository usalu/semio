"""💨 The demand video draws no air movement: no ventilation, infiltration or exhaust stream, guide or arrow in any clip."""
from __future__ import annotations

import ast
import json
import re
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
DEMAND = next(path for path in Path(__file__).resolve().parents if path.name == "🎬️clip")


def tree(clip):
    return ast.parse((DEMAND / clip / "🐍️.py").read_text(encoding="utf-8"))


def called_name(node):
    func = node.func
    return func.id if isinstance(func, ast.Name) else func.attr if isinstance(func, ast.Attribute) else None


class NoAirArrowsTest(unittest.TestCase):
    def test_no_air_flow_is_drawn(self):
        pattern = re.compile(CASES["airPattern"], re.IGNORECASE)
        found = [f"{clip}:{node.lineno}" for clip in CASES["clips"] for node in ast.walk(tree(clip))
                 if isinstance(node, ast.Call) and called_name(node) in CASES["flowCalls"] and pattern.search(ast.unparse(node))]
        self.assertEqual(found, [])

    def test_no_air_flow_names_remain(self):
        removed = set(CASES["removedNames"])
        found = []
        for clip in CASES["clips"]:
            for node in ast.walk(tree(clip)):
                name = node.id if isinstance(node, ast.Name) else node.name if isinstance(node, (ast.FunctionDef, ast.ClassDef)) else \
                    node.arg if isinstance(node, ast.arg) else node.value if isinstance(node, ast.Constant) and isinstance(node.value, str) else None
                if name in removed:
                    found.append(f"{clip}:{node.lineno} {name}")
        self.assertEqual(found, [])


if __name__ == "__main__":
    unittest.main()
