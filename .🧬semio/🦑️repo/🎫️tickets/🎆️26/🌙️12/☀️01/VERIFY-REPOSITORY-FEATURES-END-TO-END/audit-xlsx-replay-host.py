"""🧪 Exercise actual replay recovery with synthetic managed process exits."""

import contextlib
import importlib.util
import io
from pathlib import Path
import subprocess
import sys
import unittest

spec = importlib.util.spec_from_file_location("xlsx_replay", Path(__file__).with_name("xlsx-replay.py"))
replay_driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(replay_driver)
replay_driver.check_core = lambda _: None


class Host:
    def __init__(self):
        self.status = None

    def poll(self):
        return self.status


class ReplayHostTests(unittest.TestCase):
    def exercise(self, scenario):
        hosts = []
        calls = []

        def start():
            hosts.append(Host())
            return hosts[-1]

        def replay(name, source, saved, retry):
            calls.append((name, retry))
            scenario(name, hosts[-1], retry)

        cases = [(name, name) for name in ("first", "second")]
        with contextlib.redirect_stdout(io.StringIO()):
            replay_driver.replay_cases("strict", "pin", cases, ["one", "two"], start, replay)
        return len(hosts), calls

    def test_retries_interrupted_case_and_continues(self):
        def scenario(name, host, retry):
            if name == "first" and not retry:
                host.status = -15
                raise RuntimeError("interrupted browser")

        self.assertEqual(self.exercise(scenario), (2, [("first", False), ("first", True), ("second", False)]))

    def test_restarts_between_cases(self):
        def scenario(name, host, retry):
            if name == "first":
                host.status = -15

        self.assertEqual(self.exercise(scenario), (2, [("first", False), ("second", False)]))

    def test_does_not_retry_product_failure(self):
        def scenario(name, host, retry):
            if name == "first":
                self.assertFalse(retry)
                raise ValueError("invalid saved package")

        with self.assertRaisesRegex(RuntimeError, "Failed strict cases: first"):
            self.exercise(scenario)

    def test_stops_after_second_host_exit(self):
        def scenario(name, host, retry):
            host.status = -15
            raise RuntimeError("browser interrupted")

        with self.assertRaisesRegex(RuntimeError, "Replay host exited again"):
            self.exercise(scenario)

    def test_recovers_a_real_child_exit(self):
        children = []
        calls = []

        def start():
            child = subprocess.Popen(
                [sys.executable, "-c", "import sys; sys.stdin.buffer.read(1); raise SystemExit(75)"],
                stdin=subprocess.PIPE,
            )
            children.append(child)
            return child

        def replay(name, source, saved, retry):
            calls.append((name, retry))
            if name == "first" and not retry:
                children[-1].stdin.write(b"q")
                children[-1].stdin.flush()
                self.assertEqual(children[-1].wait(timeout=5), 75)
                raise RuntimeError("interrupted browser")

        try:
            with contextlib.redirect_stdout(io.StringIO()):
                replay_driver.replay_cases("strict", "pin", [("first", None), ("second", None)], ["one", "two"], start, replay)
            self.assertEqual(len(children), 2)
            self.assertEqual(calls, [("first", False), ("first", True), ("second", False)])
        finally:
            for child in children:
                child.stdin.close()
                child.wait(timeout=5)

    def test_source_digest_drift_is_never_retried(self):

        def scenario(name, host, retry):
            self.assertFalse(retry)
            host.status = -15
            raise replay_driver.CoreDigestMismatch("digest changed")

        with self.assertRaises(replay_driver.CoreDigestMismatch):
            self.exercise(scenario)


if __name__ == "__main__":
    unittest.main()
