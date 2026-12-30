"""🧪️ Verify that a Pages promotion only follows acceptance of the same candidate bytes."""
import json
from pathlib import Path
import tempfile
import unittest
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
