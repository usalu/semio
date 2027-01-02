"""🧪️ Verify that a Pages promotion only follows acceptance of the same candidate bytes."""
import json
from pathlib import Path
import tempfile
import unittest
import sys
from types import SimpleNamespace
from unittest.mock import Mock, patch
from importlib.util import module_from_spec, spec_from_file_location

HERE = Path(__file__).parent
spec = spec_from_file_location("promotion", HERE / "promote-accepted-draw-dec30.py")
runner = module_from_spec(spec)
spec.loader.exec_module(runner)


class AcceptedDrawPromotion(unittest.TestCase):
    def test_acceptance_needs_the_expected_command_and_success_for_both_pins(self):
        pin = ("a" * 64, "b" * 64)
        accepted = f"Draw Pages browser acceptance passed for {pin[0]} ({pin[1]})"
        cases = json.loads((HERE / "draw-acceptance-promotion-dec30.json").read_text())
        for case in cases:
            with self.subTest(case=case["id"]):
                record = {
                    "id": runner.ACCEPTANCE_ID if case["sameRun"] else "different",
                    "command": str(runner.ACCEPTANCE_SCRIPT) if case["sameCommand"] else "repo test",
                    "state": case["state"],
                    "exitCode": case["exitCode"],
                }
                report = accepted if case["samePins"] else accepted.replace(pin[1], "c" * 64)
                if case["result"] == "refused":
                    with self.assertRaises(ValueError):
                        runner.acceptance_ready(record, report, pin)
                else:
                    self.assertEqual(runner.acceptance_ready(record, report, pin), case["result"] == "ready")

    def test_promotion_waits_for_the_matching_crop_probe(self):
        workspace = Path.cwd()
        pin = ("a" * 64, "b" * 64)
        accepted = {"id": runner.ACCEPTANCE_ID, "command": str(runner.ACCEPTANCE_SCRIPT), "state": "finished", "exitCode": 0}
        crop = {"id": runner.CROP_ID, "command": str(runner.ACCEPTANCE_SCRIPT.relative_to(workspace)) + " --watch-stage --crop", "state": "running"}
        observe = Mock(side_effect=[accepted, crop, accepted, {**crop, "state": "finished", "exitCode": 0}])
        acceptance = SimpleNamespace(ticket_script=lambda _: SimpleNamespace(producer_record=observe), candidate_pin=Mock(return_value=pin), CANDIDATE=workspace / "candidate")
        reports = Mock(side_effect=[
            f"Draw Pages browser acceptance passed for {pin[0]} ({pin[1]})",
            f"Draw Pages browser acceptance passed for {pin[0]} ({pin[1]})",
            f"Draw browser crop verification passed for {pin[0]} ({pin[1]})",
        ])
        with (patch.object(sys, "argv", ["promotion", "--watch-acceptance"]),
              patch.object(runner.time, "sleep") as sleep, patch.object(runner, "script", return_value=acceptance),
              patch.object(runner, "verification_report", reports), patch.object(runner, "promote") as install):
            runner.main()
        self.assertEqual(observe.call_count, 4)
        sleep.assert_called_once()
        install.assert_called_once_with(workspace, acceptance, pin)

    def test_crop_reports_cannot_be_substituted(self):
        workspace = Path.cwd()
        pin = ("a" * 64, "b" * 64)
        command = str(runner.ACCEPTANCE_SCRIPT.relative_to(workspace)) + " --watch-stage --crop"
        record = {"id": runner.CROP_ID, "command": command, "state": "finished", "exitCode": 0}
        report = f"Draw browser crop verification passed for {pin[0]} ({pin[1]})"
        self.assertTrue(runner.crop_ready(record, report, pin, workspace))
        for change in ({"id": runner.ACCEPTANCE_ID}, {"command": command.removesuffix(" --crop")}, {"exitCode": 1}):
            with self.assertRaises(ValueError):
                runner.crop_ready({**record, **change}, report, pin, workspace)
        with self.assertRaisesRegex(ValueError, "current candidate pins"):
            runner.crop_ready(record, report.replace(pin[1], "c" * 64), pin, workspace)

    def test_dry_run_and_install_share_all_exact_adoption_arguments(self):
        with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as directory:
            candidate = Path(directory) / "candidate"
            destination = Path(directory) / "destination"
            plan = {"receiptSha256": "a" * 64, "adoptions": ["index.html=" + "b" * 64, "asset.js=" + "c" * 64]}
            install = runner.promotion_command(candidate, destination, plan)
            self.assertEqual(runner.promotion_command(candidate, destination, plan, dry_run=True), [*install, "--dry-run"])
            self.assertIn(str(candidate), install)
            self.assertIn(str(destination), install)
            self.assertEqual(install[install.index("--receipt-sha256") + 1], plan["receiptSha256"])
            self.assertEqual(install[-4:], ["--adopt", plan["adoptions"][0], "--adopt", plan["adoptions"][1]])


if __name__ == "__main__":
    unittest.main()
