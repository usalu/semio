"""🔋️ Verify the release supervisor owns and releases its macOS power assertion."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TICKET = Path(__file__).resolve().parent


@unittest.skipUnless(sys.platform == "darwin", "macOS power assertion")
class ReleasePower(unittest.TestCase):
    def test_supervisor_holds_idle_sleep_assertion_while_repo_runs(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="power-test-", dir=generated) as scratch:
            state = Path(scratch)
            fake_repo = state / "repo"
            fake_repo.write_text("#!/bin/sh\nexec /usr/bin/pmset -g assertions\n")
            fake_repo.chmod(0o700)
            launch = [sys.executable, str(TICKET / "start-release-job.py"), str(TICKET / "release-job.py"), str(state), str(fake_repo)]
            result = subprocess.run(launch, capture_output=True, text=True, timeout=15)
            self.assertEqual(result.returncode, 0, result.stderr)
            receipt = json.loads((state / "receipt.json").read_bytes())
            self.assertEqual(receipt["exitCode"], 0)
            assertion = rf'pid {receipt["ownerPid"]}\([^)]*\):[^\n]*PreventUserIdleSystemSleep named: "Semio Play release supervisor"'
            self.assertRegex((state / receipt["log"]).read_text(), assertion)
            after = subprocess.check_output(["/usr/bin/pmset", "-g", "assertions"], text=True)
            self.assertNotRegex(after, assertion)


if __name__ == "__main__":
    unittest.main()
