from __future__ import annotations

import json
import os
import runpy
import unittest
from pathlib import Path

HERE = Path(__file__).parent
module = runpy.run_path(str(HERE / "draw-pages-promotion-check-dec28.py"))
fixture = json.loads((HERE / "draw-install-path-budget-dec30.json").read_text())

def length(value):
    return len(value.encode("utf-16-le")) // 2

class InstallationPathTest(unittest.TestCase):
    def test_journal_boundary(self):
        target = (Path.cwd() / ".cache" / "path-budget-fixture").resolve()
        prefix = os.path.join(str(target) + ".publishing", "new", "")
        for case in fixture["cases"]:
            with self.subTest(case=case["id"]):
                available = case["units"] - length(prefix)
                name = ("😀" * (available // 2) + "x" * (available % 2)) if case["emoji"] else "x" * available
                self.assertEqual(length(os.path.join(prefix, name)), case["units"])
                if case["valid"]:
                    module["assert_installation_path_budget"](target, [name])
                else:
                    with self.assertRaisesRegex(ValueError, "256"):
                        module["assert_installation_path_budget"](target, [name])

if __name__ == "__main__":
    unittest.main()
