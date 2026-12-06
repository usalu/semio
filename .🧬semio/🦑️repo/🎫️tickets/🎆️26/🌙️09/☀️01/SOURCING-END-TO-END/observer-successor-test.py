from pathlib import Path
import importlib.util
import json
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("successor", HERE / "observer-successor.py")
successor = importlib.util.module_from_spec(spec)
spec.loader.exec_module(successor)


class SuccessorTests(unittest.TestCase):
    def test_decisions(self):
        for case in json.loads((HERE / "observer-successor-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                self.assertEqual(successor.decision(*(case[k] for k in ("incumbent", "old_empty", "shadow_empty", "hub_marker", "chain"))), case["expected"])

    def test_target_transition(self):
        for case in json.loads((HERE / "observer-target-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                self.assertEqual(successor.target_authority(*(case[k] for k in ("marker", "pid", "reverse_live", "restart_parent", "restart_grandparent"))), case["expected"])

    def test_reciprocal_socket_custody(self):
        class Result:
            def __init__(self, stdout):
                self.stdout = stdout
        child = "python 1 user 1u unix 0xaa 0t0 ->0xbb\npython 1 user 2u unix 0xcc 0t0 ->0xdd\n"
        parent = "bun 2 user 6u unix 0xbb 0t0 ->0xaa\nbun 2 user 8u unix 0xdd 0t0 ->0xcc\n"
        with patch.object(successor.subprocess, "run", side_effect=[Result(child), Result(parent)]):
            self.assertTrue(successor.relay(1, 2))
        with patch.object(successor.subprocess, "run", side_effect=[Result(child), Result(parent.replace("->0xcc", "->0xee"))]):
            self.assertFalse(successor.relay(1, 2))

    def test_exact_terminal_and_log_replacement(self):
        recovery = successor.load(successor.ROOT / "handoff-recovery.py", "recovery_test")
        with tempfile.TemporaryDirectory(dir=successor.ROOT) as folder:
            log = Path(folder) / "observer.log"
            log.write_text("Claimed isolated handoff output\n" + successor.TIMEOUT + "\n")
            stamp = log.stat().st_dev, log.stat().st_ino
            with patch.object(recovery, "identity", return_value=None):
                self.assertEqual(recovery.owner_status(1, ("start", "cmd"), log, stamp, successor.TIMEOUT), "timeout")
                log.write_text("unexpected death\n")
                self.assertEqual(recovery.owner_status(1, ("start", "cmd"), log, stamp, successor.TIMEOUT), "failed")
                moved = Path(folder) / "prior.log"
                log.rename(moved)
                log.write_text(successor.TIMEOUT + "\n")
                with self.assertRaises(RuntimeError):
                    recovery.owner_status(1, ("start", "cmd"), log, stamp, successor.TIMEOUT)


if __name__ == "__main__":
    unittest.main()
