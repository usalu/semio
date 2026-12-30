import hashlib
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("site_source_patch", Path(__file__).with_name("site-source-patch.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class SitePatchTest(unittest.TestCase):
    def test_exact_and_rejections(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as tmp:
            root = Path(tmp)
            (root / "a").write_bytes(b"one two")
            sha = lambda data: hashlib.sha256(data).hexdigest()
            row = {"version": 1, "path": "a", "baseSha256": sha(b"one two"), "resultSha256": sha(b"one three"), "replacements": [{"before": "two", "after": "three"}]}
            manifest = root / "manifest.json"
            def write(): manifest.write_text(json.dumps(row))
            write()
            binding, data = module.read_site_patch(manifest, root)
            self.assertEqual(data, b"one three")
            self.assertEqual(binding["sourceSha256"], sha(data))
            row["path"] = "../a"; write()
            with self.assertRaises(ValueError): module.read_site_patch(manifest, root)
            row["path"] = "a"; row["resultSha256"] = "0" * 64; write()
            with self.assertRaises(ValueError): module.read_site_patch(manifest, root)
            row["resultSha256"] = sha(b"one three"); row["replacements"][0]["before"] = "o"; write()
            with self.assertRaises(ValueError): module.read_site_patch(manifest, root)

if __name__ == "__main__": unittest.main()
