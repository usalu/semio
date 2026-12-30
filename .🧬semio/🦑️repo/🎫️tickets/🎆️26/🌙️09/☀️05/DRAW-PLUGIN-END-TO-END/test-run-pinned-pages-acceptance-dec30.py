import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from importlib.util import module_from_spec, spec_from_file_location

spec = spec_from_file_location("acceptance", Path(__file__).with_name("run-pinned-pages-acceptance-dec30.py"))
runner = module_from_spec(spec)
spec.loader.exec_module(runner)


class PinnedPagesAcceptance(unittest.TestCase):
    def test_candidate_pin_and_declared_browsers(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as directory:
            candidate = Path(directory)
            manifest = candidate / "semio-release.json"
            version = "a" * 64
            raw = (json.dumps({"kind": "release", "version": version}) + "\n").encode()
            manifest.write_bytes(raw)
            pin = runner.candidate_pin(candidate)
            self.assertEqual(pin, (version, hashlib.sha256(raw).hexdigest()))
            commands = runner.smoke_commands("http://127.0.0.1:31000/", candidate, pin)
            self.assertEqual([(cmd[13], cmd[14]) for cmd in commands], [("en", "chromium"), ("de", "webkit")])
            for cmd in commands:
                self.assertEqual(cmd[-4:], ["--release-version", version, "--manifest-sha256", pin[1]])
            self.assertIn("--evict-offline-check", commands[0])
            self.assertNotIn("--evict-offline-check", commands[1])
            receipt = candidate / "🔌️plugin-modules" / "🖍️draw" / "🧾️receipt.json"
            receipt.parent.mkdir(parents=True)
            wasm = "b" * 64
            receipt.write_text(json.dumps({"wasmSha256": wasm}))
            detail = runner.detail_command("http://127.0.0.1:31000/", candidate, candidate / "zoom", pin)
            self.assertEqual(detail[-6:], ["http://127.0.0.1:31000/", "en", str(candidate / "zoom"), wasm, *pin])
            display = runner.detail_command("http://127.0.0.1:31000/", candidate, candidate / "display-scale", pin, display_scale_only=True)
            self.assertEqual(display[-7:], ["http://127.0.0.1:31000/", "en", str(candidate / "display-scale"), wasm, *pin,
                                           "--display-scale-only"])
            visible = runner.visible_pane_command("http://127.0.0.1:31000/", candidate, candidate / "visible-pane", pin)
            self.assertEqual(Path(visible[-7]).name, "draw-visible-pane-raster-journey-dec30.mjs")
            self.assertEqual(visible[-6:], ["http://127.0.0.1:31000/", "en", str(candidate / "visible-pane"), wasm, *pin])
            receipt.write_text(json.dumps({"wasmSha256": "bad digest"}))
            with self.assertRaisesRegex(ValueError, "component receipt"):
                runner.detail_command("http://127.0.0.1:31000/", candidate, candidate / "zoom", pin)
            for journey in ("tabHandover", "mobileTouch"):
                command = runner.journey_command("http://127.0.0.1:31000/", candidate / journey, pin, journey)
                self.assertEqual(command[-7:], ["--journey", journey, "--release-version", version, "--manifest-sha256", pin[1], "--blank-start"])
            manifest.write_text(json.dumps({"kind": "preview", "version": version}))
            with self.assertRaisesRegex(ValueError, "production"):
                runner.candidate_pin(candidate)

    def test_preview_upgrade_pins_the_inputs_and_refuses_a_substitution(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as directory:
            baseline = Path(directory)
            manifest = baseline / "semio-release.json"
            version = "a" * 64
            raw = (json.dumps({"kind": "preview", "version": version}) + "\n").encode()
            manifest.write_bytes(raw)
            old_pin = (version, hashlib.sha256(raw).hexdigest())
            new_pin = ("b" * 64, "c" * 64)
            self.assertEqual(runner.preview_pin(baseline, old_pin), old_pin)
            self.assertEqual(runner.upgrade_command("http://127.0.0.1:31000/", baseline / "upgrade.png", old_pin, new_pin)[-10:], [
                "--online", new_pin[0], "--dirty-upgrade", "--preview-upgrade-baseline", "--release-version",
                old_pin[0], "--manifest-sha256", old_pin[1], "--upgrade-manifest-sha256", new_pin[1],
            ])
            manifest.write_bytes(raw.rstrip())
            with self.assertRaisesRegex(ValueError, "baseline changed"):
                runner.preview_pin(baseline, old_pin)


if __name__ == "__main__":
    unittest.main()
