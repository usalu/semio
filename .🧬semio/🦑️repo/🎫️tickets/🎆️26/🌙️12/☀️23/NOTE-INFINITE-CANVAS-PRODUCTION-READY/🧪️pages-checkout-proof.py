"""🧪 Exercise Pages checkout verification with a language-neutral sealed inventory."""

import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest


TICKET = Path(__file__).resolve().parent
FIXTURE = json.loads((TICKET / "🧫️pages-checkout-proof.json").read_bytes())
verify = runpy.run_path(str(TICKET / "🐍️verify-pages-checkout.py"))["verify"]


class CheckoutProof(unittest.TestCase):
    def setUp(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        temporary = TemporaryDirectory(prefix="pages-proof-", dir=generated)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.manifest = self.root / "site-release.json"
        self.artifact = FIXTURE["artifact"]
        self.seal(FIXTURE["entries"])
        for name, value in (FIXTURE["managed"] | FIXTURE["unmanaged"]).items():
            file = self.root / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(bytes.fromhex(value))

    def seal(self, entries):
        self.manifest.write_text(json.dumps({
            "profile": "release", "artifact": self.artifact, "entries": entries,
        }), encoding="utf-8")

    def verify(self):
        return verify(self.root, "release", self.artifact, None)

    def test_exact_files_and_unmanaged_edit(self):
        initial = self.verify()
        self.assertEqual(initial["files"], len(FIXTURE["managed"]) + 1)
        (self.root / "README.md").write_text("unmanaged edit", encoding="utf-8")
        self.assertEqual(self.verify(), initial)

    def test_wrong_profile(self):
        with self.assertRaisesRegex(ValueError, "expected profile"):
            verify(self.root, "prototype", self.artifact, None)

    def test_external_http(self):
        with self.assertRaisesRegex(ValueError, "loopback HTTP"):
            verify(self.root, "release", self.artifact, "http://example.test:6083/")

    def test_invalid_inventory_roots(self):
        for entries in (["../other"], FIXTURE["entries"] + FIXTURE["entries"][:1]):
            with self.subTest(entries=entries):
                self.seal(entries)
                with self.assertRaisesRegex(ValueError, "invalid checkout inventory roots"):
                    self.verify()

    def test_changed_offline_worker(self):
        worker = self.root / "offline-worker.js"
        worker.write_bytes(worker.read_bytes() + b"modified")
        with self.assertRaisesRegex(ValueError, "installed inventory differs"):
            self.verify()

    def test_extra_file_under_managed_directory(self):
        (self.root / "bundles" / "extra").write_bytes(b"added")
        with self.assertRaisesRegex(ValueError, "installed inventory differs"):
            self.verify()


if __name__ == "__main__":
    unittest.main()
