"""🧪 Exercise Draw promotion against a pinned candidate without changing the Pages checkout."""
from importlib.util import module_from_spec, spec_from_file_location
import inspect
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import sys
import unittest
from subprocess import TimeoutExpired
from unittest.mock import Mock, call, patch

PROMOTION_FILE = Path(__file__).with_name("promote-accepted-draw-dec30.py")
SPEC = spec_from_file_location("draw_promotion", PROMOTION_FILE)
promotion = module_from_spec(SPEC)
SPEC.loader.exec_module(promotion)


class PromotionContract(unittest.TestCase):
    def test_running_acceptance_does_not_read_or_promote_a_candidate(self):
        record = {"id": promotion.ACCEPTANCE_ID, "command": str(promotion.ACCEPTANCE_SCRIPT), "state": "running"}
        self.assertFalse(promotion.acceptance_ready(record, "", None))

    def test_success_receipt_must_name_the_exact_candidate_digest(self):
        record = {"id": promotion.ACCEPTANCE_ID, "command": str(promotion.ACCEPTANCE_SCRIPT), "state": "finished", "exitCode": 0}
        pin = ("version", "manifest-digest")
        with self.assertRaisesRegex(ValueError, "current candidate pins"):
            promotion.acceptance_ready(record, "Draw Pages browser acceptance passed for version (other-digest)", pin)
        self.assertTrue(promotion.acceptance_ready(
            record, "Draw Pages browser acceptance passed for version (manifest-digest)", pin,
        ))

    def test_acceptance_verifier_accepts_candidate_and_workspace_paths(self):
        acceptance = promotion.script(promotion.ACCEPTANCE_SCRIPT)
        inspect.signature(acceptance.verified_candidate).bind(acceptance.CANDIDATE, PROMOTION_FILE.parent)

    def test_promotes_the_candidate_verified_for_the_workspace(self):
        generated = PROMOTION_FILE.parent / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=generated) as temporary:
            workspace = Path(temporary)
            candidate = workspace / "release" / "stage"
            candidate.parent.mkdir()
            destination = workspace / "pages"
            pin = ("version", "manifest-digest")
            checks = []

            def verify_candidate(path, root, *, installed=False):
                self.assertEqual((path, root), (destination if installed else candidate, workspace))
                self.assertFalse((candidate.parent / "r0548-promoted.json").exists())
                checks.append("installed" if installed else "candidate")

            acceptance = SimpleNamespace(
                CANDIDATE=candidate,
                BASELINE=destination,
                BASELINE_PIN=("preview", "preview-digest"),
                verified_candidate=verify_candidate,
                candidate_pin=Mock(return_value=pin),
                preview_pin=Mock(),
            )
            plan = {"receiptSha256": "receipt-digest", "adoptions": ["index.html"], "protected": ["CNAME"]}
            checker = SimpleNamespace(inspect=Mock(return_value=plan))
            with patch.object(promotion, "script", return_value=checker), patch.object(promotion.subprocess, "run") as run:
                promotion.promote(workspace, acceptance, pin)
                self.assertEqual(run.call_args_list, [
                    call(promotion.promotion_command(candidate, destination, plan, dry_run=True, previous_manifest_sha256=acceptance.BASELINE_PIN[1]), cwd=workspace, check=True),
                    call(promotion.promotion_command(candidate, destination, plan, previous_manifest_sha256=acceptance.BASELINE_PIN[1]), cwd=workspace, check=True),
                ])
            self.assertEqual(checks, ["candidate", "installed"])
            self.assertEqual(acceptance.candidate_pin.call_args_list, [call(candidate), call(destination)])
            self.assertEqual(checker.inspect.call_args_list, [call(candidate, destination, False), call(candidate, destination, True)])
            receipt = json.loads((candidate.parent / "r0548-promoted.json").read_text(encoding="utf-8"))
            self.assertEqual((receipt["version"], receipt["manifestSha256"]), pin)

    def test_recovers_an_installed_candidate_after_verification_was_interrupted(self):
        generated = PROMOTION_FILE.parent / "🗑️generated"
        with TemporaryDirectory(dir=generated) as temporary:
            workspace = Path(temporary)
            candidate = workspace / "release"
            destination = workspace / "pages"
            pin = ("version", "manifest-digest")
            baseline_pin = ("preview", "preview-digest")
            plan = {"receiptSha256": "receipt-digest", "adoptions": [], "protected": {"README.md": "original"}}
            acceptance = SimpleNamespace(
                CANDIDATE=candidate, BASELINE=destination, BASELINE_PIN=baseline_pin,
                verified_candidate=Mock(side_effect=[None, OSError("installed verification interrupted"), None, None, None, None]),
                candidate_pin=Mock(return_value=pin),
                preview_pin=Mock(side_effect=[baseline_pin, ValueError("preview changed"), ValueError("preview changed")]),
            )
            checker = SimpleNamespace(inspect=Mock(return_value=plan))
            with patch.object(promotion, "script", return_value=checker), patch.object(promotion.subprocess, "run") as run:
                with self.assertRaisesRegex(OSError, "interrupted"):
                    promotion.promote(workspace, acceptance, pin)
                receipt = workspace / "r0548-promoted.json"
                self.assertFalse(receipt.exists())
                promotion.promote(workspace, acceptance, pin)
                promotion.promote(workspace, acceptance, pin)
                self.assertEqual(len(run.call_args_list), 2)
                self.assertEqual(acceptance.verified_candidate.call_args_list, [
                    call(candidate, workspace), call(destination, workspace, installed=True),
                ] * 3)
                self.assertEqual(checker.inspect.call_args_list, [
                    call(candidate, destination, False),
                    call(candidate, destination, True), call(candidate, destination, True),
                ])
                self.assertEqual(json.loads(receipt.read_text())["manifestSha256"], pin[1])

    def test_recovery_refuses_an_unrecorded_install_or_changed_protected_file(self):
        generated = PROMOTION_FILE.parent / "🗑️generated"
        with TemporaryDirectory(dir=generated) as temporary:
            workspace = Path(temporary)
            candidate, destination = workspace / "release", workspace / "pages"
            pin, baseline_pin = ("version", "manifest-digest"), ("preview", "preview-digest")
            acceptance = SimpleNamespace(
                CANDIDATE=candidate, BASELINE=destination, BASELINE_PIN=baseline_pin,
                verified_candidate=Mock(), candidate_pin=Mock(return_value=pin), preview_pin=Mock(side_effect=ValueError("preview changed")),
            )
            installed = {"receiptSha256": "receipt-digest", "protected": {"README.md": "changed"}}
            checker = SimpleNamespace(inspect=Mock(return_value=installed), protected_files=Mock(return_value=installed["protected"]))
            with patch.object(promotion, "script", return_value=checker), patch.object(promotion.subprocess, "run") as run:
                with self.assertRaisesRegex(ValueError, "preview changed"):
                    promotion.promote(workspace, acceptance, pin)
                checker.inspect.assert_not_called()
                (workspace / "r0548-promoting.json").write_text(json.dumps({
                    "version": pin[0], "manifestSha256": pin[1], "destination": str(destination.resolve()),
                    "previewVersion": baseline_pin[0], "previewManifestSha256": baseline_pin[1],
                    "receiptSha256": "receipt-digest", "protected": {"README.md": "original"}, "adoptions": [],
                }))
                journal = Path(str(destination) + ".publishing") / "journal.json"
                journal.parent.mkdir()
                journal.write_text("{}")
                with self.assertRaisesRegex(ValueError, "protected"):
                    promotion.promote(workspace, acceptance, pin)
                checker.inspect.assert_not_called()
                journal.unlink()
                with self.assertRaisesRegex(ValueError, "protected"):
                    promotion.promote(workspace, acceptance, pin)
                run.assert_not_called()
                self.assertFalse((workspace / "r0548-promoted.json").is_file())

    def test_resumes_the_recorded_promotion_through_the_pinned_publisher(self):
        generated = PROMOTION_FILE.parent / "🗑️generated"
        with TemporaryDirectory(dir=generated) as temporary:
            workspace = Path(temporary)
            candidate, destination = workspace / "release", workspace / "pages"
            pin, baseline = ("version", "manifest-digest"), ("preview", "preview-digest")
            plan = {"receiptSha256": "receipt-digest", "protected": {"README.md": "original"}, "adoptions": ["index.html=prior"]}
            record = {
                "version": pin[0], "manifestSha256": pin[1], "destination": str(destination.resolve()),
                "previewVersion": baseline[0], "previewManifestSha256": baseline[1], **plan,
            }
            (workspace / "r0548-promoting.json").write_text(json.dumps(record))
            journal = Path(str(destination) + ".publishing") / "journal.json"
            journal.parent.mkdir()
            journal.write_text("{}")
            acceptance = SimpleNamespace(
                CANDIDATE=candidate, BASELINE=destination, BASELINE_PIN=baseline,
                verified_candidate=Mock(), candidate_pin=Mock(return_value=pin), preview_pin=Mock(),
            )
            checker = SimpleNamespace(inspect=Mock(return_value=plan), protected_files=Mock(return_value=plan["protected"]))
            with (patch.object(promotion, "script", return_value=checker),
                  patch.object(promotion.subprocess, "run", side_effect=lambda *args, **kwargs: journal.unlink()) as run):
                promotion.promote(workspace, acceptance, pin)
                run.assert_called_once_with(
                    promotion.promotion_command(candidate, destination, record, previous_manifest_sha256=baseline[1]),
                    cwd=workspace, check=True,
                )
                acceptance.preview_pin.assert_not_called()
                checker.inspect.assert_called_once_with(candidate, destination, True)
                self.assertTrue((workspace / "r0548-promoted.json").is_file())

    def test_watch_retries_a_timeout_and_still_refuses_failed_acceptance(self):
        record = {"id": promotion.ACCEPTANCE_ID, "command": str(promotion.ACCEPTANCE_SCRIPT), "state": "failed", "exitCode": 1}
        crop = {"id": promotion.CROP_ID, "command": str(promotion.ACCEPTANCE_SCRIPT.relative_to(Path.cwd())) + " --watch-stage --crop", "state": "running"}
        observe = Mock(side_effect=[TimeoutExpired("repo", 15), record, crop])
        acceptance = SimpleNamespace(ticket_script=lambda name: SimpleNamespace(producer_record=observe))
        with patch.object(sys, "argv", ["promotion", "--watch-acceptance"]), patch.object(promotion, "script", return_value=acceptance), patch.object(promotion.time, "sleep"), patch.object(promotion, "promote") as publish:
            with self.assertRaisesRegex(ValueError, "did not succeed"):
                promotion.main()
        self.assertEqual(observe.call_args_list, [call(promotion.ACCEPTANCE_ID), call(promotion.ACCEPTANCE_ID), call(promotion.CROP_ID)])
        publish.assert_not_called()


if __name__ == "__main__":
    unittest.main()
