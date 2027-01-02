import hashlib
import json
from pathlib import Path
import sys
import tempfile
from subprocess import TimeoutExpired
from types import SimpleNamespace
from unittest.mock import Mock, patch
import unittest

from contextlib import nullcontext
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

    def test_forced_recovery_waits_for_staging_and_keeps_the_candidate_pinned(self):
        record = {"id": runner.STAGE, "command": "watch-draw-release-candidate-dec30.py", "state": "running"}
        observe = Mock(side_effect=[record, {**record, "state": "finished", "exitCode": 0}])
        pin = ("a" * 64, "b" * 64)
        origin = "http://127.0.0.1:31000/"
        order = Mock()
        order.pin.return_value = pin
        order.serve.return_value = nullcontext(origin)
        with (patch.object(sys, "argv", ["acceptance", "--watch-stage", "--forced-recovery"]),
              patch.object(runner, "ticket_script", return_value=SimpleNamespace(producer_record=observe)),
              patch.object(runner.time, "sleep"), patch.object(runner, "verified_candidate", order.verify),
              patch.object(runner, "candidate_pin", order.pin), patch.object(runner, "serve_pages", order.serve),
              patch.object(runner.subprocess, "run", order.run), patch.object(runner, "accept") as full):
            runner.main()
        full.assert_not_called()
        self.assertEqual(observe.call_count, 2)
        self.assertEqual([call[0] for call in order.mock_calls], ["verify", "pin", "serve", "run"])
        order.verify.assert_called_once_with(runner.CANDIDATE, Path.cwd())
        order.serve.assert_called_once_with(runner.CANDIDATE, runner.CANDIDATE)
        order.run.assert_called_once_with(
            ["repo", "tools", "exec", "--light", "node", "--",
             str(runner.TICKET / "draw-force-copy-pages-dec30.mjs"), origin, "release", *pin],
            cwd=Path.cwd(), check=True,
        )

    def test_pattern_preview_checks_both_locales_against_the_staged_release(self):
        record = {"id": runner.STAGE, "command": "watch-draw-release-candidate-dec30.py", "state": "finished", "exitCode": 0}
        pin = ("a" * 64, "b" * 64)
        origin = "http://127.0.0.1:31000/"
        with (patch.object(sys, "argv", ["acceptance", "--pattern-preview"]),
              patch.object(runner, "ticket_script", return_value=SimpleNamespace(producer_record=Mock(return_value=record))),
              patch.object(runner, "verified_candidate") as verified, patch.object(runner, "candidate_pin", return_value=pin),
              patch.object(runner, "serve_pages", return_value=nullcontext(origin)), patch.object(runner.Path, "mkdir"),
              patch.object(runner.subprocess, "run") as run):
            runner.main()
        verified.assert_called_once_with(runner.CANDIDATE, Path.cwd())
        self.assertEqual(run.call_count, 2)
        for locale, call in zip(("en", "de"), run.call_args_list, strict=True):
            command = call.args[0]
            self.assertEqual(command[command.index("--locale")+1], locale)
            self.assertEqual(command[-7:], ["--journey", "patternPreview", "--release-version", pin[0], "--manifest-sha256", pin[1], "--blank-start"])
            self.assertTrue(call.kwargs["check"])

    def test_crop_waits_for_staged_bytes_and_checks_both_inputs_even_when_one_fails(self):
        record = {"id": runner.STAGE, "command": "watch-draw-release-candidate-dec30.py", "state": "running"}
        observe = Mock(side_effect=[record, {**record, "state": "finished", "exitCode": 0}])
        pin = ("a" * 64, "b" * 64)
        origin = "http://127.0.0.1:31000/"
        with (patch.object(sys, "argv", ["acceptance", "--watch-stage", "--crop"]),
              patch.object(runner.time, "sleep"),
              patch.object(runner, "ticket_script", return_value=SimpleNamespace(producer_record=observe)),
              patch.object(runner, "verified_candidate") as verified, patch.object(runner, "candidate_pin", return_value=pin),
              patch.object(runner, "serve_pages", return_value=nullcontext(origin)),
              patch.object(runner.subprocess, "run", side_effect=[SimpleNamespace(returncode=1), SimpleNamespace(returncode=0)]) as run):
            with self.assertRaisesRegex(ValueError, "cropRaster"):
                runner.main()
        self.assertEqual(observe.call_count, 2)
        self.assertEqual(verified.call_count, 2)
        self.assertEqual(run.call_count, 2)
        for (locale, journey, engine), invocation in zip(
            (("en", "cropRaster", "chromium"), ("de", "cropRasterPicker", "webkit")), run.call_args_list, strict=True
        ):
            command = invocation.args[0]
            self.assertEqual(command[command.index("--locale")+1], locale)
            self.assertEqual(command[command.index("--journey")+1], journey)
            self.assertEqual(command[command.index("--release-version")+1], pin[0])
            self.assertEqual(command[command.index("--manifest-sha256")+1], pin[1])
            self.assertEqual(command[command.index("--browser")+1] if "--browser" in command else "chromium", engine)

    def test_full_acceptance_requires_pattern_previews_pen_pressure_and_forced_recovery(self):
        pin = ("a" * 64, "b" * 64)
        origin = "http://127.0.0.1:31000/"
        with (patch.object(runner, "verified_candidate"), patch.object(runner, "candidate_pin", return_value=pin),
              patch.object(runner, "preview_pin", return_value=pin),
              patch.object(runner, "serve_pages", side_effect=lambda *args: nullcontext(origin)),
              patch.object(runner.Path, "mkdir"),
              patch.object(runner, "detail_command", return_value=["detail"]),
              patch.object(runner, "visible_pane_command", return_value=["visible"]),
              patch.object(runner, "raster_handoff_command", return_value=["handoff"]),
              patch.object(runner.subprocess, "run") as run):
            runner.accept(Path.cwd())
        commands = [call.args[0] for call in run.call_args_list]
        pattern = [cmd for cmd in commands if "patternPreview" in cmd]
        self.assertEqual([cmd[cmd.index("--locale") + 1] for cmd in pattern], ["en", "de"])
        for cmd in pattern:
            self.assertEqual(cmd[-7:], ["--journey", "patternPreview", "--release-version", pin[0], "--manifest-sha256", pin[1], "--blank-start"])
        retirement = [cmd for cmd in commands if "canvasRetirement" in cmd]
        self.assertEqual(len(retirement), 1)
        self.assertEqual(retirement[0][-7:], ["--journey", "canvasRetirement", "--release-version", pin[0], "--manifest-sha256", pin[1], "--blank-start"])
        pressure = [cmd for cmd in commands if "brushPressure" in cmd]
        self.assertEqual(len(pressure), 1)
        self.assertEqual(pressure[0][-7:], ["--journey", "brushPressure", "--release-version", pin[0], "--manifest-sha256", pin[1], "--blank-start"])
        forced = [cmd for cmd in commands if any(str(arg).endswith("/draw-force-copy-pages-dec30.mjs") for arg in cmd)]
        self.assertEqual(len(forced), 1)
        self.assertEqual(forced[0][-4:], [origin, "release", *pin])
        for call in run.call_args_list:
            self.assertTrue(call.kwargs["check"])


    def test_full_acceptance_refuses_an_inflight_change_before_recording_success(self):
        pin = ("a" * 64, "b" * 64)
        origin = "http://127.0.0.1:31000/"
        for change in ("manifest", "inventory", "preview"):
            with self.subTest(change=change):
                status = Mock()
                verify = Mock(side_effect=[None, ValueError("unverified inventory")] if change == "inventory" else [None, None])
                candidate = Mock(side_effect=[pin, (pin[0], "c" * 64) if change == "manifest" else pin])
                preview = Mock(side_effect=[pin, ValueError("preview baseline changed")] if change == "preview" else [pin, pin])
                with (patch.object(runner, "verified_candidate", verify), patch.object(runner, "candidate_pin", candidate),
                      patch.object(runner, "preview_pin", preview), patch.object(runner, "serve_pages", side_effect=lambda *args: nullcontext(origin)),
                      patch.object(runner.Path, "mkdir"), patch.object(runner, "detail_command", return_value=["detail"]),
                      patch.object(runner, "visible_pane_command", return_value=["visible"]),
                      patch.object(runner, "raster_handoff_command", return_value=["handoff"]),
                      patch.object(runner.subprocess, "run") as run, patch("builtins.print", status)):
                    message = {"manifest": "candidate changed", "inventory": "unverified inventory", "preview": "preview baseline changed"}[change]
                    with self.assertRaisesRegex(ValueError, message):
                        runner.accept(Path.cwd())
                self.assertIn("--dirty-upgrade", run.call_args.args[0])
                self.assertEqual(verify.call_count, 2)
                status.assert_not_called()

    def test_watch_retries_a_receipt_timeout_without_changing_stage(self):
        record = {"id": runner.STAGE, "command": "watch-draw-release-candidate-dec30.py", "state": "finished", "exitCode": 0}
        observe = Mock(side_effect=[TimeoutExpired("repo", 15), record])
        with patch.object(sys, "argv", ["acceptance", "--watch-stage"]), patch.object(runner, "ticket_script", return_value=SimpleNamespace(producer_record=observe)), patch.object(runner.time, "sleep"), patch.object(runner, "accept") as accept:
            runner.main()
        self.assertEqual([call.args for call in observe.call_args_list], [(runner.STAGE,), (runner.STAGE,)])
        accept.assert_called_once_with(Path.cwd())


if __name__ == "__main__":
    unittest.main()
