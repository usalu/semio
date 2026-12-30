"""🧪️ Verify multi-file release overlay custody."""
import hashlib
import json
from pathlib import Path
import runpy
import tempfile
import sys
from contextlib import redirect_stdout
from io import StringIO
import unittest

read = runpy.run_path(str(Path(__file__).with_name("site-source-patch.py")))["read_site_patch"]
sha = lambda x: hashlib.sha256(x.encode()).hexdigest()

class OverlayLaw(unittest.TestCase):
    def test_multiple_and_tamper(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as folder:
            root = Path(folder)
            (root / "a").write_text("one")
            (root / "b").write_text("two")
            rows = [{"path": name, "baseSha256": sha(before), "resultSha256": sha(after), "replacements": [{"before": before, "after": after}]} for name, before, after in [("a", "one", "ONE"), ("b", "two", "TWO")]]
            manifest = root / "overlay.json"
            manifest.write_text(json.dumps({"version": 2, "patches": rows}))
            binding, rendered = read(manifest, root)
            self.assertEqual(rendered, {"a": b"ONE", "b": b"TWO"})
            self.assertEqual(set(binding["targets"]), {"a", "b"})
            (root / "b").write_text("changed")
            with self.assertRaises(ValueError): read(manifest, root)
            rows[1] = rows[0]
            manifest.write_text(json.dumps({"version": 2, "patches": rows}))
            with self.assertRaises(ValueError): read(manifest, root)

    def test_batch_is_validated_before_writes(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as folder:
            root = Path(folder)
            source, frozen = root / "source", root / "frozen"
            source.mkdir(); frozen.mkdir()
            rows = []
            for name, before, after in [("a", "one", "ONE"), ("b", "two", "TWO")]:
                (source / name).write_text(before)
                (frozen / name).write_text(before)
                rows.append({"path": name, "baseSha256": sha(before), "resultSha256": sha(after), "replacements": [{"before": before, "after": after}]})
            manifest = root / "overlay.json"
            manifest.write_text(json.dumps({"version": 2, "patches": rows}))
            tool = runpy.run_path(str(Path(__file__).with_name("site-source-patch.py")))
            previous = sys.argv
            sys.argv = ["site-source-patch.py", str(manifest), str(source), str(frozen)]
            try:
                (frozen / "b").write_text("altered")
                with self.assertRaises(ValueError): tool["main"]()
                self.assertEqual((frozen / "a").read_text(), "one")
                (frozen / "b").write_text("two")
                with redirect_stdout(StringIO()): tool["main"]()
                self.assertEqual([(frozen / name).read_text() for name in ("a", "b")], ["ONE", "TWO"])
            finally:
                sys.argv = previous

if __name__ == "__main__": unittest.main()
