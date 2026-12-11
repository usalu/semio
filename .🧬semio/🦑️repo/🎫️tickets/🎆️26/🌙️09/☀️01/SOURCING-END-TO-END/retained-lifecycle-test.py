"""🧪 Exercise managed lifecycle using independent subprocesses."""
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
import unittest

ticket = Path(__file__).resolve().parent
root = Path.cwd()
generated = ticket / "🗑️generated"


class LifecycleTest(unittest.TestCase):
    def test_terminal_results(self):
        generated.mkdir(exist_ok=True)
        for scenario, expected in (("pass", 0), ("fail", 7), ("owner", 1)):
            with self.subTest(scenario=scenario), tempfile.TemporaryDirectory(dir=generated) as path:
                result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "retained-lifecycle-fixture.ts"), scenario, path], cwd=root, capture_output=True, text=True, timeout=30)
                self.assertEqual(result.returncode, expected, result.stderr)
                row = json.loads((Path(path) / "results.json").read_text())
                self.assertEqual(row["result"], expected)
                self.assertEqual(row["acceptance"]["kind"], "cancelled" if scenario == "owner" else "exited")
                self.assertEqual(row["owner"]["kind"], "exited" if scenario == "owner" else "cancelled")

    def test_nested_supervisor_propagates_browser_failure_and_retires_both_owners(self):
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as path:
            result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "retained-lifecycle-fixture.ts"), "nested", path], cwd=root, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 7, result.stderr)
            for level in (Path(path), Path(path) / "inner"):
                verdict = json.loads((level / "results.json").read_text())
                self.assertEqual(verdict["result"], 7)
                self.assertEqual(verdict["owner"]["kind"], "cancelled")
                self.assertEqual(verdict["acceptance"]["code"], 7)

    @unittest.skipIf(os.name == "nt", "POSIX interrupt delivery")
    def test_interruption_leaves_unrelated_process_alive(self):
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as path:
            unrelated = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", "-c", "import time; time.sleep(20)"])
            process = subprocess.Popen(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "retained-lifecycle-fixture.ts"), "interrupt", path], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                deadline = time.monotonic() + 10
                while not (Path(path) / "owner.pid").exists() and time.monotonic() < deadline:
                    time.sleep(.05)
                self.assertTrue((Path(path) / "owner.pid").exists())
                process.send_signal(signal.SIGINT)
                self.assertEqual(process.wait(timeout=10), 130)
                self.assertIsNone(unrelated.poll())
                row = json.loads((Path(path) / "results.json").read_text())
                self.assertEqual(row["result"], 130)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                unrelated.send_signal(signal.SIGINT)
                unrelated.wait(timeout=10)


if __name__ == "__main__":
    unittest.main()
