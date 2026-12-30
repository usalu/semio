"""🧪️ Verify that a reused core is bound to the installed and staged packages."""
from pathlib import Path
from tempfile import TemporaryDirectory
import runpy
import unittest

TICKET = Path(__file__).resolve().parent
installer = runpy.run_path(str(TICKET / "install-accepted-pages.py"))

class RetainedCoreLaw(unittest.TestCase):
    def test_only_renderer_stage_uses_reuse_gate(self):
        select = installer["is_retained_core_stage"]
        self.assertTrue(select({"coreSha256": None, "nativeSources": []}))
        self.assertFalse(select({"coreSha256": "fresh", "nativeSources": []}))
        self.assertFalse(select({"coreSha256": None, "nativeSources": [["native", "hash"]]}))
        with self.assertRaises(KeyError): select({})

    def test_requires_matching_packed_manifest_and_checks_both_cores(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder); site = root / "site"; prior = root / "prior"; candidate = root / "candidate"
            for path in (site, prior, candidate): path.mkdir()
            for path in (prior, candidate): (path / "🧾️packed.json").write_text("same")
            (prior / ".semio-site.json").write_text("prior")
            core = root / "core"; core.write_bytes(b"core")
            calls = []
            verify = installer["verify_reused_core"]
            namespace = verify.__globals__
            namespace["verify_installed"] = lambda *args: calls.append(("installed", *args))
            namespace["run"] = lambda args: calls.append(("run", *args))
            verify(site, prior / ".semio-site.json", candidate, core)
            self.assertEqual(len(calls), 3)
            self.assertEqual(calls[0], ("installed", site, prior / ".semio-site.json", core))
            self.assertIn(str(prior), list(map(str, calls[1])))
            self.assertIn(str(candidate), list(map(str, calls[2])))
            (candidate / "🧾️packed.json").write_text("different")
            with self.assertRaises(ValueError): verify(site, prior / ".semio-site.json", candidate, core)

if __name__ == "__main__": unittest.main()
