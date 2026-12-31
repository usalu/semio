import hashlib
import json
from pathlib import Path
import sys
import tempfile
from subprocess import TimeoutExpired
from types import SimpleNamespace
from unittest.mock import Mock, patch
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
            handoff = runner.raster_handoff_command("http://127.0.0.1:31000/", candidate, candidate / "raster-handoff", pin)
            self.assertEqual(Path(handoff[-7]).name, "draw-raster-handoff-journey-dec30.mjs")
            self.assertEqual(handoff[-6:], ["http://127.0.0.1:31000/", "en", str(candidate / "raster-handoff"), wasm, *pin])
            receipt.write_text(json.dumps({"wasmSha256": "bad digest"}))
            with self.assertRaisesRegex(ValueError, "component receipt"):
                runner.detail_command("http://127.0.0.1:31000/", candidate, candidate / "zoom", pin)
            for journey in ("tabHandover", "mobileTouch"):
                command = runner.journey_command("http://127.0.0.1:31000/", candidate / journey, pin, journey)
                self.assertEqual(command[-7:], ["--journey", journey, "--release-version", version, "--manifest-sha256", pin[1], "--blank-start"])
            for journey in ("gradientHandles", "keyboardShapeModifiers", "clipboardSource"):
                for locale in ("en", "de"):
                    command = runner.journey_command("http://127.0.0.1:31000/", candidate / (journey + "-" + locale), pin, journey, locale=locale)
                    self.assertEqual(command[command.index("--locale")+1], locale)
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

    def test_watch_retries_a_receipt_timeout_without_changing_stage(self):
        record = {"id": runner.STAGE, "command": "watch-draw-release-candidate-dec30.py", "state": "finished", "exitCode": 0}
        observe = Mock(side_effect=[TimeoutExpired("repo", 15), record])
        with patch.object(sys, "argv", ["acceptance", "--watch-stage"]), patch.object(runner, "ticket_script", return_value=SimpleNamespace(producer_record=observe)), patch.object(runner.time, "sleep"), patch.object(runner, "accept") as accept:
            runner.main()
        self.assertEqual([call.args for call in observe.call_args_list], [(runner.STAGE,), (runner.STAGE,)])
        accept.assert_called_once_with(Path.cwd())


if __name__ == "__main__":
    unittest.main()
