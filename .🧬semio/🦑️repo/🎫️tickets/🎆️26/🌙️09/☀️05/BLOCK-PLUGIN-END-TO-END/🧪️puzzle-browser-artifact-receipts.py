"""🧪 Check that a mounted Puzzle consumer receipt covers its complete browser artifact."""

from hashlib import sha256
import json
from pathlib import Path
import runpy
import sys
from unittest.mock import patch
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).parent
verification = runpy.run_path(str(TICKET / "🐍️verify-next-block-release.py"))
verifier = verification["verify_puzzle_receipts"]


class ArtifactReceiptTests(unittest.TestCase):
    def setUp(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        temporary = TemporaryDirectory(prefix="puzz-", dir=generated)
        self.addCleanup(temporary.cleanup)
        self.parent = Path(temporary.name)
        self.root = self.parent / "puzzle"
        self.root.mkdir()
        self.candidates = {"puzzle3d": self.root}
        self.guest = json.dumps({
            "schema": "semio.plugin.component-receipt/v1", "pluginId": "puzzle", "packageId": "semio:puzzle",
            "profile": "release", "target": "wasm32-wasip2", "wasmSha256": "a" * 64, "sourceTreeDigest": "b" * 64,
        }).encode()
        self.guest_name = "🔌️plugin-modules/🧩️puzzle/🧾️receipt.json"
        guest = self.root / self.guest_name
        guest.parent.mkdir(parents=True)
        guest.write_bytes(self.guest)
        self.entry = self.root / "index.html"
        self.entry.write_bytes(b"old")
        self.raw = self.root / ".semio-artifact.json"

    def raw_files(self, *files):
        self.raw.write_text(json.dumps({"version": 1, "owner": "os-dev:puzzle3d:react", "files": [self.guest_name, *files]}))

    def test_equal_guest_and_file_names_do_not_hide_changed_browser_bytes(self):
        self.raw_files("index.html")
        original = verifier(self.candidates, self.guest)
        self.assertIn("puzzle3d", original)
        self.entry.write_bytes(b"new")
        self.assertNotEqual(verifier(self.candidates, self.guest), original)

    def test_relative_parent_and_duplicate_file_are_refused(self):
        outside = self.parent / "other.html"
        outside.write_bytes(b"outside")
        for paths in (["../other.html"], ["index.html", "index.html"]):
            self.raw_files(*paths)
            with self.assertRaises(ValueError):
                verifier(self.candidates, self.guest)

    def generation(self, variant, path):
        return {"version": 1, "path": str(path.resolve()), "owner": f"os-dev:{variant}:react", "files": [
            {"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()}
            for name, data in ((self.guest_name, self.guest), ("index.html", b"old"),
                               (".semio-artifact.json", self.raw.read_bytes()))
        ]}

    def test_run_generation_detects_changed_bytes_and_a_missing_file_claim(self):
        self.raw_files("index.html")
        claims = {"puzzle3d": self.generation("puzzle3d", self.root)}
        self.assertIn("puzzle3d", verifier(self.candidates, self.guest, claims))
        self.entry.write_bytes(b"new")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)
        self.entry.write_bytes(b"old")
        claims["puzzle3d"]["files"].pop()
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)

    def test_managed_run_must_name_each_exact_consumer_once(self):
        second = self.parent / "puzzle5d"
        second.mkdir()
        log = self.parent / "run.log"
        self.raw_files("index.html")
        three = self.generation("puzzle3d", self.root)
        five = self.generation("puzzle5d", second)
        def verify_log(*claims):
            log.write_text("Compiler ready\n" + "\n".join(json.dumps({"browserArtifact": claim}) for claim in claims))
            return verification["read_puzzle_builds"](log, self.parent)
        self.assertEqual(verify_log(three, five), {"puzzle3d": three, "puzzle5d": five})
        for claims in ((three,), (three, three, five), (three, {**five, "path": str(self.parent.parent)})):
            with self.assertRaises(ValueError):
                verify_log(*claims)

    def test_strict_gate_stages_puzzle_before_waiting_for_block_and_2d(self):
        qualify = runpy.run_path(str(TICKET / "🐍️qualify-current-block-candidate.py"))["main"]
        stage, puzzle, smoke = (self.parent / name / "run.json" for name in ("block", "puzzle", "smoke"))
        block = stage.parent
        block.mkdir()
        (block / ".semio-site.json").write_bytes(b"fixture")
        component = block / verification["BLOCK_MODULE"] / "🧾️receipt.json"
        component.parent.mkdir(parents=True)
        component.write_bytes(b"component receipt fixture")
        stage.with_name("output.log").write_text(json.dumps({
            "site": str(block), "siteReceipt": sha256(b"fixture").hexdigest(), "guestWasm": "expected",
        }))
        events = []
        def wait(runs, _timeout):
            if stage in runs:
                events.append("wait-block")
            elif smoke in runs:
                events.append("wait-smoke")
                raise InterruptedError("stop before witness or promotion")
            else:
                self.assertEqual(runs, [puzzle])
                events.append("wait-puzzle")
        def copy(_generation, directory):
            events.append("copy-puzzle")
            return {variant: directory / variant for variant in ("puzzle3d", "puzzle5d")}
        verifier = {
            "wait_for_builds": wait, "read_puzzle_builds": lambda _log: {}, "snapshot_puzzle_builds": copy,
            "BLOCK_MODULE": verification["BLOCK_MODULE"], "read_guest_receipt": lambda _bytes: {"wasmSha256": "expected"},
        }
        artifacts = {"run_receipt": lambda name: self.parent / name / "run.json"}
        arguments = [
            "verify", "--stage-run", "block", "--puzzle-run", "puzzle", "--puzzle2d-smoke-run", "smoke",
            "--carriers-run", "carriers", "--open-face-run", "open", "--promote-to", str(self.parent),
        ]
        with patch.object(sys, "argv", arguments), patch.object(runpy, "run_path", side_effect=[verifier, artifacts]):
            with self.assertRaises(InterruptedError):
                qualify()
        self.assertEqual(events, ["wait-puzzle", "copy-puzzle", "wait-block", "wait-smoke"])

    def test_explicit_2d_build_uses_only_the_2d_generation(self):
        self.raw_files("index.html")
        log = self.parent / "run.log"
        three = self.generation("puzzle3d", self.root)
        two = self.generation("puzzle2d", self.root)
        log.write_text(json.dumps({"browserArtifact": two}))
        self.assertEqual(verification["read_puzzle_builds"](log, self.parent, requested=("puzzle2d",)), {"puzzle2d": two})
        log.write_text(json.dumps({"browserArtifact": three}))
        with self.assertRaises(ValueError):
            verification["read_puzzle_builds"](log, self.parent, requested=("puzzle2d",))

    def test_snapshot_retains_the_exact_product_during_a_later_publication(self):
        self.raw_files("index.html")
        claims = {"puzzle3d": self.generation("puzzle3d", self.root)}
        candidates = verification["snapshot_puzzle_builds"](claims, self.parent / "sealed")
        self.entry.write_bytes(b"new")
        self.assertIn("puzzle3d", verifier(candidates, self.guest, claims))
        self.assertEqual((candidates["puzzle3d"] / "index.html").read_bytes(), b"old")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)

    def test_published_site_checks_each_served_file_against_its_receipt(self):
        files = [{"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()} for name, data in ((self.guest_name, self.guest), ("index.html", b"old"))]
        (self.root / ".semio-site.json").write_text(json.dumps({"version": 1, "files": files}))
        self.assertIn("puzzle3d", verifier(self.candidates, self.guest))
        self.entry.write_bytes(b"new")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest)


if __name__ == "__main__":
    unittest.main()
