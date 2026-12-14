#!/usr/bin/env python3
"""🧪️ Verify release custody and reboot fencing without building."""
import importlib.util
import json
import os
import runpy
import sys
import subprocess
import threading
import time
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
GENERATED = HERE / "🗑️generated"
GENERATED.mkdir(exist_ok=True)
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("release_job", HERE / "release-job.py")
job = importlib.util.module_from_spec(spec)
spec.loader.exec_module(job)


class Child:
    def __init__(self, code):
        self.pid = 41234
        self.code = code

    def wait(self):
        return self.code


class ReleaseJobTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(dir=GENERATED)
        self.addCleanup(self.directory.cleanup)
        self.state = Path(self.directory.name)
        self.command = ["repo", "run", "play:build"]

    def call(self, boot, code=0):
        with patch.object(job.subprocess, "Popen", return_value=Child(code)) as spawn:
            receipt = job.run(self.state, boot, self.command, cwd=HERE)
            return receipt, spawn.call_count

    def test_success_and_failure_are_terminal(self):
        for code in (0, 7):
            with self.subTest(code=code), tempfile.TemporaryDirectory(dir=GENERATED) as directory:
                self.state = Path(directory)
                result, count = self.call("boot-a", code)
                self.assertEqual(count, 1)
                self.assertEqual(result["state"], "succeeded" if code == 0 else "failed")
                self.assertEqual(result["exitCode"], code)
                self.assertTrue((self.state / result["log"]).exists())
                replay, count = self.call("boot-b", 0)
                self.assertEqual((replay, count), (result, 0))

    def test_same_boot_fence_and_new_boot_recovery(self):
        result, _ = self.call("old")
        result["state"] = "running"
        result.pop("exitCode")
        previous = json.dumps(result).encode("utf-8")
        (self.state / "receipt.json").write_bytes(previous)
        with self.assertRaisesRegex(RuntimeError, "this boot"):
            self.call("old")
        archive = self.state / ("attempt-" + result["attempt"] + ".json")
        self.assertFalse(archive.exists())
        archive.write_bytes(b"other receipt")
        with patch.object(job.subprocess, "Popen") as spawn:
            with self.assertRaisesRegex(RuntimeError, "archive identity"):
                job.run(self.state, "new", self.command, cwd=HERE)
            spawn.assert_not_called()
        self.assertEqual(archive.read_bytes(), b"other receipt")
        self.assertEqual((self.state / "receipt.json").read_bytes(), previous)
        archive.unlink()
        next_result, count = self.call("new", 0)
        self.assertEqual(count, 1)
        self.assertEqual(next_result["state"], "succeeded")
        self.assertNotEqual(next_result["attempt"], result["attempt"])
        self.assertEqual(archive.read_bytes(), previous)
        self.assertTrue((self.state / result["log"]).exists())

    def test_identity_change_and_held_lock_refuse_spawn(self):
        self.call("boot")
        with patch.object(job.subprocess, "Popen") as spawn:
            with self.assertRaisesRegex(RuntimeError, "identity"):
                job.run(self.state, "boot", ["repo", "run", "other:build"], cwd=HERE)
            with job.held_lock(self.state / "job.lock"):
                with self.assertRaisesRegex(RuntimeError, "already owned"):
                    job.run(self.state, "boot", self.command, cwd=HERE)
            spawn.assert_not_called()

    def test_injected_spawn_preserves_command_and_records_real_exit(self):
        calls = []
        def spawn(argv, **kwargs):
            calls.append((argv, kwargs))
            kwargs["stdout"].write(b"backend output\n")
            return Child(9)
        with patch.object(job.subprocess, "Popen") as default:
            receipt = job.run(self.state, "boot", self.command, cwd=HERE, spawn=spawn)
            default.assert_not_called()
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][0], self.command)
        self.assertEqual(calls[0][1]["cwd"], str(HERE))
        self.assertIs(calls[0][1]["shell"], False)
        self.assertEqual((receipt["state"], receipt["exitCode"], receipt["childPid"]), ("failed", 9, 41234))
        self.assertIn("backend output", (self.state / receipt["log"]).read_text())

    def test_spawn_failure_is_not_success(self):
        with patch.object(job.subprocess, "Popen", side_effect=OSError("executable absent")):
            receipt = job.run(self.state, "boot", self.command, cwd=HERE)
        self.assertEqual(receipt["state"], "failed")
        self.assertIsNone(receipt["exitCode"])
        self.assertIn("executable absent", receipt["error"])

    @unittest.skipIf(os.name == "nt", "symlinked interpreter fixture is Unix-only")
    def test_real_child_exit_and_concurrent_claim(self):
        executable = self.state / "repo"
        executable.symlink_to(sys.executable)
        (self.state / "run").write_text("import time\nprint('started', flush=True)\ntime.sleep(0.5)\nraise SystemExit(7)\n", encoding="utf-8")
        self.command = [str(executable), "run", "play:build"]
        receipts = []
        worker = threading.Thread(target=lambda: receipts.append(job.run(self.state, "boot", self.command, cwd=self.state)))
        worker.start()
        for _ in range(200):
            try:
                current = json.loads((self.state / "receipt.json").read_text(encoding="utf-8"))
                if current["state"] == "running":
                    break
            except (OSError, KeyError, json.JSONDecodeError):
                pass
            time.sleep(0.005)
        else:
            self.fail("child never reached running state")
        with self.assertRaisesRegex(RuntimeError, "already owned"):
            job.run(self.state, "boot", self.command, cwd=self.state)
        worker.join(timeout=3)
        self.assertFalse(worker.is_alive())
        self.assertEqual((receipts[0]["state"], receipts[0]["exitCode"]), ("failed", 7))
        self.assertIn("started", (self.state / receipts[0]["log"]).read_text())

    @unittest.skipIf(os.name == "nt", "symlinked interpreter fixture is Unix-only")
    def test_cli_observes_real_success_and_never_replays_it(self):
        executable = self.state / "repo"
        executable.symlink_to(sys.executable)
        script = self.state / "run"
        script.write_text("print('real success')\n", encoding="utf-8")
        command = [sys.executable, str(HERE / "release-job.py"), "run", "--state", str(self.state), "--boot-id", "boot-a", "--", str(executable), "run", "play:build"]
        first = subprocess.run(command, cwd=self.state, capture_output=True, text=True, check=False)
        self.assertEqual(first.returncode, 0, first.stderr)
        receipt = json.loads(first.stdout)
        self.assertEqual((receipt["state"], receipt["exitCode"]), ("succeeded", 0))
        script.write_text("raise SystemExit(9)\n", encoding="utf-8")
        command[command.index("boot-a")] = "boot-b"
        second = subprocess.run(command, cwd=self.state, capture_output=True, text=True, check=False)
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertEqual(json.loads(second.stdout), receipt)

    def test_retry_requires_exact_failed_attempt_and_preserves_identity(self):
        failed, _ = self.call("boot", 7)
        with self.assertRaises(RuntimeError):
            job.arm_retry(self.state, "0" * 32)
        self.assertTrue((self.state / "receipt.json").exists())
        archived = job.arm_retry(self.state, failed["attempt"])
        self.assertEqual(json.loads(archived.read_text(encoding="utf-8")), failed)
        self.assertFalse((self.state / "receipt.json").exists())
        self.assertTrue((self.state / failed["log"]).exists())
        with patch.object(job.subprocess, "Popen") as spawn:
            with self.assertRaisesRegex(RuntimeError, "identity"):
                job.run(self.state, "boot", ["repo", "run", "other:build"], cwd=HERE)
            spawn.assert_not_called()
        retried, count = self.call("boot", 0)
        self.assertEqual(count, 1)
        self.assertEqual(retried["state"], "succeeded")
        self.assertNotEqual(retried["attempt"], failed["attempt"])
        self.assertTrue(archived.exists())

    def test_retry_rejects_success_nonterminal_and_lock_contention(self):
        receipt, _ = self.call("boot", 0)
        with self.assertRaises(RuntimeError):
            job.arm_retry(self.state, receipt["attempt"])
        receipt["state"] = "running"
        (self.state / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
        with self.assertRaises(RuntimeError):
            job.arm_retry(self.state, receipt["attempt"])
        with job.held_lock(self.state / "job.lock"):
            with self.assertRaisesRegex(RuntimeError, "already owned"):
                job.arm_retry(self.state, receipt["attempt"])
        self.assertTrue((self.state / "receipt.json").exists())

    def test_retry_resumes_archive_after_interrupted_authorization(self):
        failed, _ = self.call("boot", 7)
        link = job.os.link
        calls = 0
        def interrupted(source, destination):
            nonlocal calls
            calls += 1
            if calls == 2:
                raise OSError("interrupted")
            return link(source, destination)
        with patch.object(job.os, "link", side_effect=interrupted):
            with self.assertRaisesRegex(OSError, "interrupted"):
                job.arm_retry(self.state, failed["attempt"])
        self.assertTrue((self.state / "receipt.json").exists())
        archive = job.arm_retry(self.state, failed["attempt"])
        self.assertEqual(json.loads(archive.read_text(encoding="utf-8")), failed)
        self.assertFalse((self.state / "receipt.json").exists())

    def test_retry_cli_archives_exact_failure(self):
        failed, _ = self.call("boot", 7)
        command = [sys.executable, str(HERE / "release-job.py"), "arm-retry", "--state", str(self.state), "--attempt", failed["attempt"]]
        result = subprocess.run(command, cwd=HERE, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["armed"], failed["attempt"])
        self.assertFalse((self.state / "receipt.json").exists())

    def test_interrupted_retry_requires_dead_recorded_pids_and_exact_boot(self):
        receipt, _ = self.call("boot", 7)
        receipt.update(state="running", ownerPid=12340, childPid=12341)
        (self.state / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
        with patch.object(job, "pid_is_dead", return_value=True) as dead:
            with self.assertRaises(RuntimeError):
                job.arm_retry(self.state, receipt["attempt"], "other-boot")
            dead.assert_not_called()
        for statuses in ((False, True), (True, False)):
            with patch.object(job, "pid_is_dead", side_effect=statuses):
                with self.assertRaises(RuntimeError):
                    job.arm_retry(self.state, receipt["attempt"], "boot")
            self.assertTrue((self.state / "receipt.json").exists())
        with patch.object(job, "pid_is_dead", return_value=True):
            archive = job.arm_retry(self.state, receipt["attempt"], "boot")
        self.assertEqual(json.loads(archive.read_text(encoding="utf-8"))["state"], "running")
        self.assertTrue((self.state / receipt["log"]).exists())
        new, count = self.call("boot", 0)
        self.assertEqual((new["state"], count), ("succeeded", 1))

    def test_interrupted_retry_refuses_missing_child_and_live_process(self):
        receipt, _ = self.call("boot", 7)
        receipt.update(state="starting", ownerPid=os.getpid())
        receipt.pop("childPid", None)
        (self.state / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
        with self.assertRaises(RuntimeError):
            job.arm_retry(self.state, receipt["attempt"], "boot")
        self.assertFalse(job.pid_is_dead(os.getpid()))
        receipt.update(state="running", childPid=os.getpid())
        (self.state / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
        with self.assertRaises(RuntimeError):
            job.arm_retry(self.state, receipt["attempt"], "boot")
        self.assertTrue((self.state / "receipt.json").exists())

    def test_interrupted_retry_cli_checks_real_dead_children(self):
        receipt, _ = self.call("boot", 7)
        children = [subprocess.Popen([sys.executable, "-c", "pass"]) for _ in range(2)]
        for child in children:
            self.assertEqual(child.wait(), 0)
        receipt.update(state="running", ownerPid=children[0].pid, childPid=children[1].pid)
        (self.state / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
        command = [sys.executable, str(HERE / "release-job.py"), "arm-retry", "--state", str(self.state), "--attempt", receipt["attempt"], "--boot-id", "boot"]
        result = subprocess.run(command, cwd=HERE, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        archived = json.loads(Path(json.loads(result.stdout)["archive"]).read_text(encoding="utf-8"))
        self.assertEqual(archived["state"], "running")

    def test_invalid_receipt_never_replays(self):
        (self.state / "receipt.json").write_text("{}", encoding="utf-8")
        with patch.object(job.subprocess, "Popen") as spawn:
            with self.assertRaises(RuntimeError):
                job.run(self.state, "boot", self.command, cwd=HERE)
            spawn.assert_not_called()


class LaunchdStatusTest(unittest.TestCase):
    def test_terminal_codes_preserve_launchd_annotations_and_signals(self):
        status = runpy.run_path(str(HERE / "launchd-release-command.py"))["job_status"]
        rows = [("last exit code = 0", 0), ("last exit code = 75: EX_TEMPFAIL", 75),
                ("last terminating signal = Terminated: 15", 143)]
        for field, expected in rows:
            with self.subTest(field=field), patch.object(subprocess, "check_output",
                                                       return_value=f"job = {{\n\tstate = not running\n\truns = 9\n\t{field}\n}}\n"):
                self.assertEqual(status("release.command"), (9, None, "not running", expected))


if __name__ == "__main__":
    unittest.main()
