"""🧪 Exercise the current publication and archive prerequisites without starting a browser."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("viewer_controller", TICKET / "run-viewer-copy-controller.py")
CONTROLLER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CONTROLLER)

NATIVE_SPEC = importlib.util.spec_from_file_location("viewer_native", TICKET / "run-retained-copy-native.py")
NATIVE = importlib.util.module_from_spec(NATIVE_SPEC)
NATIVE_SPEC.loader.exec_module(NATIVE)


class ViewerControllerTest(unittest.TestCase):
    def test_exact_prerequisites(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            candidate, native = "candidate", "native"
            (generated / native).mkdir()
            (generated / native / "archives").mkdir()
            channel = generated / f"{candidate}-controller.status"
            published = generated / f"{candidate}.status"
            self.assertIsNone(CONTROLLER.prerequisites(generated, candidate, native))
            channel.write_text("group status=1")
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)
            channel.unlink()
            published.write_text("build:process status=101")
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)
            published.write_text("published status=0")
            for component in ("process", "robotic"):
                (generated / f"{candidate}-{component}-identity.value").write_text(f"{'a'*64} {'b'*64}")
            self.assertIsNone(CONTROLLER.prerequisites(generated, candidate, native))
            viewer = generated / native / "viewer.json"
            (generated / native / "status").write_text("complete status=0")
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)
            viewer.write_text(json.dumps({"exit": 0, "missing": ["required_case"], "archivePreflightExit": 0}))
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)
            viewer.write_text(json.dumps({"exit": 0, "missing": [], "archivePreflightExit": 0}))
            with self.assertRaises(FileNotFoundError):
                CONTROLLER.prerequisites(generated, candidate, native)
            for count in (200, 250):
                for suffix in ("semio-archive", "json"):
                    (generated / native / "archives" / f"process-copy-{count}.{suffix}").write_text("fixture")
            self.assertEqual(len(CONTROLLER.prerequisites(generated, candidate, native)), 2)
            (generated / f"{candidate}-process-identity.value").write_text("other")
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)

    def test_group_terminal_receipts(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            status = generated / "firefox-controller.status"
            self.assertIsNone(CONTROLLER.group_prerequisite(generated, "firefox"))
            for receipt in ("complete status=0", "grouped-firefox status=1"):
                status.write_text(receipt)
                self.assertTrue(CONTROLLER.group_prerequisite(generated, "firefox"))
            for receipt in ("activation status=1", "source status=1", "grouped-firefox status=0",
                            "complete status=1", "other status=0", "complete status=0 extra"):
                status.write_text(receipt)
                with self.subTest(receipt=receipt), self.assertRaises(ValueError):
                    CONTROLLER.group_prerequisite(generated, "firefox")

    def test_group_phase_releases_viewer_before_source_owner_exits(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            outcome = generated / "firefox-group.status"
            self.assertIsNone(CONTROLLER.group_prerequisite(generated, "firefox", True))
            outcome.write_text("heavy status=1")
            self.assertIsNone(CONTROLLER.group_prerequisite(generated, "firefox", True))
            outcome.write_text("heavy status=1\n")
            self.assertTrue(CONTROLLER.group_prerequisite(generated, "firefox", True))
            self.assertFalse((generated / "firefox-controller.status").exists())
            outcome.write_text("source-custody status=1\n")
            with self.assertRaisesRegex(ValueError, "custody"):
                CONTROLLER.group_prerequisite(generated, "firefox", True)
            outcome.unlink()
            (generated / "candidate-controller.status").write_text("grouped-firefox status=1\n")
            with self.assertRaisesRegex(ValueError, "ended without"):
                CONTROLLER.group_prerequisite(generated, "firefox", True, "candidate")

    def test_wait_requires_the_group_terminal_receipt(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            status = generated / "firefox-controller.status"
            def release(_seconds):
                status.write_text("grouped-firefox status=1")
            with patch.object(CONTROLLER, "GENERATED", generated), \
                 patch.object(CONTROLLER, "prerequisites", return_value={"PROCESS": "a"}), \
                 patch.object(CONTROLLER.time, "sleep", side_effect=release) as sleep:
                self.assertEqual(CONTROLLER.wait_for_prerequisites("candidate", "native", 10, "firefox"), {"PROCESS": "a"})
                sleep.assert_called_once()
            status.write_text("activation status=1")
            with patch.object(CONTROLLER, "GENERATED", generated), \
                 patch.object(CONTROLLER, "prerequisites", return_value={"PROCESS": "a"}), \
                 self.assertRaises(ValueError):
                CONTROLLER.wait_for_prerequisites("candidate", "native", 10, "firefox")

    def test_group_is_waited_before_preview_and_verified_before_mount(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            events = []
            class Preview:
                returncode = None
                def __enter__(self):
                    events.append("preview")
                    return self
                def __exit__(self, *args):
                    pass
                def poll(self):
                    return 0
            def run(args, **options):
                env = options["env"]
                self.assertEqual(env["PROCESS_ACCEPTANCE_SOURCE_TAG"], "candidate")
                if "--verify" in args:
                    self.assertIn("activate-published-process.ts", args[-2])
                    self.assertEqual(env["PROCESS_URL"], "http://127.0.0.1:1234/")
                    events.append("verify")
                else:
                    events.append("mounted")
            with patch.object(CONTROLLER, "GENERATED", generated), \
                 patch.object(CONTROLLER.sys, "argv", ["controller", "candidate", "native", "viewer", "--after-group", "firefox"]), \
                 patch.object(CONTROLLER, "wait_for_prerequisites", side_effect=lambda *args: events.append(("wait", args[3])) or {"PROCESS": "a", "ROBOTIC": "b"}), \
                 patch.object(CONTROLLER, "preview_port", return_value=1234), \
                 patch.object(CONTROLLER.subprocess, "check_output", return_value="bun"), \
                 patch.object(CONTROLLER.subprocess, "Popen", return_value=Preview()), \
                 patch.object(CONTROLLER, "wait_for_preview"), \
                 patch.object(CONTROLLER.subprocess, "run", side_effect=run):
                CONTROLLER.main()
            self.assertEqual(events, [("wait", "firefox"), "preview", "verify", "mounted"])

    def test_failed_activation_verification_never_mounts(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            class Preview:
                def __enter__(self):
                    return self
                def __exit__(self, *args):
                    pass
                def poll(self):
                    return 0
            with patch.object(CONTROLLER, "GENERATED", generated), \
                 patch.object(CONTROLLER.sys, "argv", ["controller", "candidate", "native", "viewer", "--after-group", "firefox"]), \
                 patch.object(CONTROLLER, "wait_for_prerequisites", return_value={"PROCESS": "a", "ROBOTIC": "b"}), \
                 patch.object(CONTROLLER, "preview_port", return_value=1234), \
                 patch.object(CONTROLLER.subprocess, "check_output", return_value="bun"), \
                 patch.object(CONTROLLER.subprocess, "Popen", return_value=Preview()), \
                 patch.object(CONTROLLER, "wait_for_preview"), \
                 patch.object(CONTROLLER.subprocess, "run", side_effect=RuntimeError("verification failed")) as run, \
                 self.assertRaisesRegex(RuntimeError, "verification failed"):
                CONTROLLER.main()
            self.assertEqual(run.call_count, 1)
            self.assertEqual((generated / "viewer-controller.status").read_text().strip(), "activation-verification status=1")

    def test_archive_receipt_commits_after_the_json_and_fixtures(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            generated = Path(directory)
            candidate, native = "candidate", "native"
            (generated / f"{candidate}.status").write_text("published status=0")
            for component in ("process", "robotic"):
                (generated / f"{candidate}-{component}-identity.value").write_text(f"{'a'*64} {'b'*64}")
            work = generated / native
            (work / "archives").mkdir(parents=True)
            result = work / "viewer.json"
            result.write_text('{"exit":')
            self.assertIsNone(CONTROLLER.prerequisites(generated, candidate, native))
            result.write_text(json.dumps({"exit": 0, "missing": [], "archivePreflightExit": 0}))
            for count in (200, 250):
                for suffix in ("semio-archive", "json"):
                    (work / "archives" / f"process-copy-{count}.{suffix}").write_text("fixture")
            self.assertIsNone(CONTROLLER.prerequisites(generated, candidate, native))
            (work / "status").write_text("viewer status=1")
            with self.assertRaises(ValueError):
                CONTROLLER.prerequisites(generated, candidate, native)
            (work / "status").write_text("complete status=0")
            self.assertEqual(len(CONTROLLER.prerequisites(generated, candidate, native)), 2)

    def test_native_receipt_requires_the_viewer_host_event_law_once(self):
        target = "viewer_host_events_preserve_document_and_history"
        lane = next(row for row in NATIVE.LANES if row[0] == "viewer")
        self.assertIn(target, lane[3])
        self.assertIsNone(lane[2])
        remaining = [name for name in lane[3] if name != target]
        for count in (0, 1, 2):
            with self.subTest(count=count), tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
                def run(arguments, cwd, env, stdout, stderr):
                    self.assertIn("--lib", arguments)
                    self.assertIn("--locked", arguments)
                    self.assertIn("--test", arguments)
                    self.assertIn("mounted-copy-archive", arguments)
                    for name in (*remaining, *[target] * count):
                        outcome = ("Waiting in the scheduler writer queue, position 2; no holder record available\nok" if name == target else "ok")
                        stdout.write(f"test tests::{name} ... {outcome}\n".encode())
                    return NATIVE.subprocess.CompletedProcess(arguments, 0)
                with patch.object(NATIVE.subprocess, "run", side_effect=run):
                    receipt = NATIVE.run_native(lane, Path(directory), {})
                self.assertEqual(receipt["missing"], [] if count == 1 else [target])

    def test_viewer_partition_requires_both_suites_and_archive_pairs(self):
        self.assertEqual(len(NATIVE.VIEWER_LAWS), 21)
        self.assertEqual(len(set(NATIVE.VIEWER_LAWS)), 21)
        suite19 = "test result: ok. 19 passed; 0 failed; 0 ignored"
        suite2 = "test result: ok. 2 passed; 0 failed; 0 ignored"
        self.assertTrue(NATIVE.valid_viewer_suites(suite19 + "\n" + suite2))
        for output in (suite19, suite2, suite19 + "\n" + suite19, suite19 + "\n" + suite2 + "\n" + suite2):
            self.assertFalse(NATIVE.valid_viewer_suites(output))
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            work = Path(directory)
            (work / "archives").mkdir()
            paths = [work / "archives" / f"process-copy-{count}.{suffix}" for count in (200, 250) for suffix in ("semio-archive", "json")]
            for path in paths:
                self.assertFalse(NATIVE.archive_pairs_exist(work))
                path.write_text("fixture")
            self.assertTrue(NATIVE.archive_pairs_exist(work))
            paths[0].write_text("")
            self.assertFalse(NATIVE.archive_pairs_exist(work))

    def test_existing_viewer_run_checks_actual_laws_and_source(self):
        target = "viewer_host_events_preserve_document_and_history"
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
            work = Path(directory)
            (work / "status").write_text("complete status=0\n")
            (work / "viewer.json").write_text(json.dumps({
                "exit": 0, "missing": [], "archivePreflightExit": 0, "log": "viewer.log",
            }))
            log = work / "viewer.log"
            all_laws = [f"test tests::{name} ... ok" for name in NATIVE.VIEWER_LAWS]
            summary = "test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
            (work / "archives").mkdir()
            for count in (200, 250):
                for suffix in ("semio-archive", "json"):
                    (work / "archives" / f"process-copy-{count}.{suffix}").write_text("fixture")
            source = "Result is bound to source snapshot sha256:a40aac025ec0 (root)."
            good = "\n".join((*all_laws, summary, source))
            for broken in (good.replace("test result: ok. 2 passed; 0 failed;", "test result: FAILED. 1 passed; 1 failed;"), good.replace(f"test tests::{target} ... ok", ""),
                           good.replace(source, ""), good + "\n" + source):
                log.write_text(broken)
                with self.assertRaises(ValueError):
                    NATIVE.check_existing_viewer(work)
            log.write_text(good)
            self.assertEqual(NATIVE.check_existing_viewer(work)["source"], "a40aac025ec0")
            with self.assertRaises(ValueError):
                NATIVE.check_existing_viewer(work, require_coherent=True)
            stable = "Source snapshot sha256:a40aac025ec0: 177515 files (177515 copied, 0 removed, 2 rounds, 108.89 s)."
            moved = "Source snapshot sha256:a40aac025ec0 was taken while others kept editing."
            different = stable.replace("a40aac025ec0", "b40aac025ec0")
            for capture in (moved, different, stable + "\n" + stable):
                log.write_text(capture + "\n" + good)
                with self.assertRaises(ValueError):
                    NATIVE.check_existing_viewer(work, require_coherent=True)
            log.write_text(stable + "\n" + good)
            self.assertTrue(NATIVE.check_existing_viewer(work, require_coherent=True)["coherentCapture"])


if __name__ == "__main__":
    unittest.main()
