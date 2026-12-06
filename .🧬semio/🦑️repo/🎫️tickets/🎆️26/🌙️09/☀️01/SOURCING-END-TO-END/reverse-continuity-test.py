from pathlib import Path
import contextlib
import hashlib
import importlib.util
import io
import json
import os
import tempfile
import time
import unittest
from types import SimpleNamespace
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("continuity", HERE / "reverse-continuity.py")
continuity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(continuity)


class ContinuityTests(unittest.TestCase):
    def test_decisions(self):
        for case in json.loads((HERE / "reverse-continuity-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                self.assertEqual(continuity.decision(*(case[k] for k in ("reverse", "journey", "clean", "claimed", "launched"))), case["expected"])

    def test_barrier_cases(self):
        for case in json.loads((HERE / "reverse-barrier-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                self.assertEqual(continuity.ready_for_release(*(case[k] for k in ("ready", "pid", "coordinator", "child", "launcher", "custody", "relay", "target_clear"))), case["expected"])

    def test_fast_terminal_hub(self):
        markers = {"dev": 301, "http": 302, "browser": 303}
        self.assertFalse(continuity.ready_for_release("", 101, 42, True, True, True, True, True))
        self.assertTrue(continuity.ready_for_release("101 42\n", 101, 42, True, True, True, True, True))
        self.assertFalse(continuity.launch_evidence(["Barrier ready 101"], markers))
        self.assertTrue(continuity.launch_evidence(["Barrier ready 101", "Hub owner 80444 reached terminal status 0", json.dumps(markers)], markers))
        self.assertFalse(continuity.launch_evidence([json.dumps(markers)], dict(markers, browser=304)))
        self.assertFalse(continuity.launch_evidence([json.dumps(markers), json.dumps(markers)], markers))

    def test_launch_evidence_cases(self):
        for case in json.loads((HERE / "reverse-launch-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                self.assertEqual(continuity.launch_evidence(case["lines"], case["markers"]), case["expected"])

    def test_waiter_executes_only_after_release(self):
        barrier = continuity.load(HERE / "reverse-waiter-barrier.py", "barrier_test")
        with tempfile.TemporaryDirectory(dir=continuity.ROOT) as folder:
            custody = Path(folder)
            waiter = custody / "waiter.py"
            source = b"raise SystemExit(73)\n"
            waiter.write_bytes(source)
            with patch.object(barrier, "CUSTODY", custody), patch.object(barrier, "WAITER", waiter), patch.object(barrier, "DIGEST", hashlib.sha256(source).hexdigest()), patch.object(barrier.time, "monotonic", side_effect=[0, 31]), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(RuntimeError, "release timed out"):
                    barrier.main(os.getpid())
            (custody / "ready").unlink()
            (custody / "release").write_text(f"{os.getpid()} {os.getpid()}\n")
            with patch.object(barrier, "CUSTODY", custody), patch.object(barrier, "WAITER", waiter), patch.object(barrier, "DIGEST", hashlib.sha256(source).hexdigest()), patch.object(barrier.sys, "argv", []), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(SystemExit) as result:
                    barrier.main(os.getpid())
                self.assertEqual(result.exception.code, 73)

    def test_release_is_published_only_after_complete_write(self):
        with tempfile.TemporaryDirectory(dir=continuity.ROOT) as folder:
            custody = Path(folder)
            link = os.link
            def verify_link(source, destination):
                self.assertEqual(Path(source).read_text(), "101 42\n")
                self.assertFalse(Path(destination).exists())
                link(source, destination)
            with patch.object(continuity.os, "link", side_effect=verify_link):
                continuity.publish_release(custody, "101 42\n")
            self.assertEqual((custody / "release").read_text(), "101 42\n")
            self.assertEqual(continuity.stamp(custody / "release"), continuity.stamp(custody / "release-staged"))
            with self.assertRaises(FileExistsError):
                continuity.publish_release(custody, "different\n")
            self.assertEqual((custody / "release").read_text(), "101 42\n")

    def test_missing_launch_evidence_stops_after_relay_drains(self):
        self.assertEqual(continuity.launch_proof_state(False, False), "wait")
        self.assertEqual(continuity.launch_proof_state(False, True), "abort")
        self.assertEqual(continuity.launch_proof_state(True, True), "ready")

    def test_owner_drain_timeout_and_inode(self):
        with tempfile.TemporaryDirectory(dir=continuity.ROOT) as folder:
            log = Path(folder) / "owner.log"
            log.write_text("")
            identities = {1: ("start", "child"), 2: ("start", "launcher")}
            recovery = SimpleNamespace(identity=lambda pid: identities.get(pid), owns_log=lambda pid, path: True)
            observer = SimpleNamespace(absent=lambda pid: pid not in identities, parent=lambda pid: 2, relay=lambda child, parent: True)
            owner = continuity.Incumbent.__new__(continuity.Incumbent)
            owner.recovery, owner.observer, owner.child, owner.launcher, owner.log = recovery, observer, 1, 2, log
            owner.child_id, owner.launcher_id, owner.stamp = identities[1], identities[2], continuity.stamp(log)
            owner.drain, owner.last_relay = None, time.monotonic()
            self.assertEqual(owner.sample([[continuity.TIMEOUT]]), "live")
            del identities[1]
            self.assertEqual(owner.sample([[continuity.TIMEOUT]]), "live")
            del identities[2]
            log.write_text(continuity.TIMEOUT + "\n")
            self.assertEqual(owner.sample([[continuity.TIMEOUT]]), "terminal")
            log.write_text("unexpected death\n")
            self.assertEqual(owner.sample([[continuity.TIMEOUT]]), "failed")
            log.rename(Path(folder) / "previous.log")
            log.write_text(continuity.TIMEOUT + "\n")
            with self.assertRaisesRegex(RuntimeError, "identity or log changed"):
                owner.sample([[continuity.TIMEOUT]])

    def test_zombie_is_bounded_and_not_terminal(self):
        with tempfile.TemporaryDirectory(dir=continuity.ROOT) as folder:
            log = Path(folder) / "owner.log"
            log.write_text(continuity.TIMEOUT + "\n")
            owner = continuity.Incumbent.__new__(continuity.Incumbent)
            owner.recovery = SimpleNamespace(identity=lambda pid: None)
            owner.observer = SimpleNamespace(absent=lambda pid: pid != 1)
            owner.child, owner.launcher, owner.log = 1, 2, log
            owner.child_id, owner.launcher_id, owner.stamp = ("start", "child"), ("start", "launcher"), continuity.stamp(log)
            owner.drain, owner.last_relay = None, time.monotonic()
            with patch.object(continuity, "zombie", return_value=True):
                self.assertEqual(owner.sample([[continuity.TIMEOUT]]), "live")
                owner.drain = time.monotonic() - 31
                with self.assertRaisesRegex(RuntimeError, "zombie did not clear"):
                    owner.sample([[continuity.TIMEOUT]])


if __name__ == "__main__":
    unittest.main()
