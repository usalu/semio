from __future__ import annotations

import json
import runpy
import tempfile
import unittest
from pathlib import Path
from urllib.parse import urljoin

HERE = Path(__file__).parent
verify = runpy.run_path(str(HERE / "verify-pages-inventory-dec28.py"))["verify_launch_pages"]
fixture = json.loads((HERE / "pages-404-gate-dec30.json").read_text())

class RecoveryPageTest(unittest.TestCase):
    def test_base_and_noindex(self):
        digest = "a" * 64
        boot = "semio-boot-" + digest[:16] + ".js"
        paths = {boot: {"start": True, "sha256": digest}}
        with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as folder:
            root = Path(folder)
            index = '<html><head><link rel="icon" href="./icon.svg"><script type="module" src="/' + boot + '"></script></head></html>'
            (root / "index.html").write_text(index)
            for case in fixture["cases"]:
                with self.subTest(case=case["id"]):
                    (root / "404.html").write_text(index.replace("<head>", "<head>" + case["head"]))
                    if case["valid"]:
                        self.assertEqual(verify(root, paths), boot)
                        self.assertEqual(urljoin("https://example.test/", "./icon.svg"), "https://example.test/icon.svg")
                    else:
                        with self.assertRaisesRegex(ValueError, "404"):
                            verify(root, paths)

if __name__ == "__main__":
    unittest.main()
