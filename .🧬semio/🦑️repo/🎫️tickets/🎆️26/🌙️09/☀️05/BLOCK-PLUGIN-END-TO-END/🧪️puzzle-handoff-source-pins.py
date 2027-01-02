"""🧪 Verify real Puzzle source pins around a mocked mounted handoff."""
import contextlib
from hashlib import sha256
import io
import json
from pathlib import Path
import runpy
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
HANDOFF = runpy.run_path(str(TICKET / "🐍️verify-release-puzzle-handoffs.py"))
RELEASE = HANDOFF["release_verifier"]
VERIFY = RELEASE["verify_puzzle_receipts"]
VARIANTS = ("puzzle2d", "puzzle3d", "puzzle5d")


class HandoffSourcePins(unittest.TestCase):
    def setUp(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        temporary = TemporaryDirectory(prefix="source-pin-", dir=generated)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.workspace = self.root / "workspace"
        self.workspace.mkdir()
        fixture = json.loads((TICKET / "🧪️release-source-cut.json").read_bytes())
        self.required = tuple(Path(name) for name, _ in fixture["files"])
        for name, value in fixture["files"]:
            source = self.workspace / name
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(value.encode())
        guest = json.dumps({"schema": "semio.plugin.component-receipt/v1", "pluginId": "puzzle",
            "packageId": "semio:puzzle", "profile": "release", "target": "wasm32-wasip2",
            "wasmSha256": "a" * 64, "sourceTreeDigest": fixture["sourceTreeDigest"]}).encode()
        provenance = json.dumps({"schema": "semio.plugin.component-sources/v1",
            "sourceTreeDigest": fixture["sourceTreeDigest"], "rows": fixture["rows"]}, ensure_ascii=False).encode()
        self.products = self.root / "products"
        receipt = self.products / "browser/release/modules/🧩️puzzle/🧾️receipt.json"
        receipt.parent.mkdir(parents=True)
        receipt.write_bytes(guest)
        self.candidates = {}
        self.generations = {}
        for variant in VARIANTS:
            candidate = self.root / variant
            module = candidate / RELEASE["PUZZLE_MODULE"]
            module.mkdir(parents=True)
            (module / "🧾️receipt.json").write_bytes(guest)
            (module / "🧾️sources.json").write_bytes(provenance)
            (candidate / "index.html").write_bytes(b"fixture")
            names = [(RELEASE["PUZZLE_MODULE"] / name).as_posix() for name in ("🧾️receipt.json", "🧾️sources.json")] + ["index.html"]
            (candidate / ".semio-artifact.json").write_text(json.dumps({"version": 1, "owner": f"os-dev:{variant}:react", "files": names}))
            rows = []
            for name in [*names, ".semio-artifact.json"]:
                data = (candidate / name).read_bytes()
                rows.append({"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()})
            self.candidates[variant] = candidate
            self.generations[variant] = {"version": 1, "owner": f"os-dev:{variant}:react", "path": str(candidate), "files": rows}
        self.block = self.root / "block"
        self.block.mkdir()
        (self.block / ".semio-site.json").write_bytes(b"block fixture")
        self.checks = []
        def verify(*args, **kwargs):
            self.checks.append(kwargs.get("source_workspace"))
            return VERIFY(*args, **kwargs)
        self.release = {**RELEASE, "verify_puzzle_receipts": verify, "wait_for_builds": lambda *_: None,
            "verify_signed_protocol": lambda *_: b"signed protocol", "verify_exchange_descriptor": lambda *_a, **_k: None,
            "read_browser_builds": lambda *_a, **_k: self.generations}

    def edit_source(self):
        (self.workspace / self.required[0]).write_bytes(b"changed after guest build")

    def run_handoff(self, *, change_before=False, change_on=None):
        main = HANDOFF["main"]
        if change_before:
            self.edit_source()
        calls = []
        def browser(command, **_):
            calls.append(command)
            if change_on == len(calls):
                self.edit_source()
        args = ["handoff", "--build-puzzle-after-block", "--block-run", "20270101T010000000Z-1-test", "--block-site", str(self.block)]
        output = io.StringIO()
        with patch.object(Path, "cwd", return_value=self.workspace), patch.object(sys, "argv", args), \
             patch.dict(main.__globals__, {"release_verifier": self.release, "products": self.products}), \
             patch.dict(VERIFY.__globals__, {"PUZZLE_HANDOFF_INPUTS": {variant: self.required for variant in VARIANTS}}), \
             patch("subprocess.Popen") as popen, patch("subprocess.run", side_effect=browser), contextlib.redirect_stdout(output):
            process = popen.return_value.__enter__.return_value
            process.stdout = iter(())
            process.wait.return_value = 0
            try:
                main()
                error = None
            except Exception as failure:
                error = failure
        return calls, output.getvalue(), error

    def test_exact_sources_checked_before_and_after(self):
        calls, output, error = self.run_handoff()
        self.assertIsNone(error)
        self.assertEqual(len(calls), 4)
        self.assertEqual(self.checks, [self.workspace, self.workspace])
        self.assertEqual(set(json.loads(output.splitlines()[-1])["puzzleConsumers"]), set(VARIANTS))

    def test_stale_source_refuses_before_browser(self):
        calls, output, error = self.run_handoff(change_before=True)
        self.assertIsInstance(error, ValueError)
        self.assertIn("changed since the guest build", str(error))
        self.assertEqual(calls, [])
        self.assertNotIn('"puzzleConsumers"', output)

    def test_source_change_during_browser_checks_refuses_receipt(self):
        calls, output, error = self.run_handoff(change_on=1)
        self.assertIsInstance(error, ValueError)
        self.assertIn("changed since the guest build", str(error))
        self.assertEqual(len(calls), 4)
        self.assertEqual(self.checks, [self.workspace, self.workspace])
        self.assertNotIn('"puzzleConsumers"', output)

    def test_missing_source_manifest_refuses_before_browser(self):
        (self.candidates["puzzle5d"] / RELEASE["PUZZLE_MODULE"] / "🧾️sources.json").unlink()
        calls, output, error = self.run_handoff()
        self.assertIsInstance(error, FileNotFoundError)
        self.assertEqual(calls, [])
        self.assertNotIn('"puzzleConsumers"', output)


if __name__ == "__main__":
    unittest.main()
