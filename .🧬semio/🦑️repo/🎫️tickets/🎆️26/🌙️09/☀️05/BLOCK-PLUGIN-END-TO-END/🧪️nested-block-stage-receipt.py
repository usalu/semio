"""🧪 Verify the managed parent frame boundary for a nested Block build."""
import json
from pathlib import Path
import runpy
import unittest

TICKET = Path(__file__).parent
recover = runpy.run_path(str(TICKET / "🐍️recover-owned-block-stage.py"))["block_stage_frame"]


class StageReceiptTests(unittest.TestCase):
    def setUp(self):
        self.parent = {"state": "failed", "exitCode": 1, "command": "repo tools exec --light python -- -B 🐍️retry-after-compiler-replacement.py --retry-storage"}
        self.stage = {"site": "staged", "guestWasm": "a" * 64}
        self.lines = [json.dumps(self.stage), "RuntimeError: No managed run ID for 🐍️build-current-block-candidate.py; exit code 0"]

    def test_completed_child_without_native_run_id(self):
        self.assertEqual(recover(self.parent, self.lines), self.stage)

    def test_failed_or_terminated_child_refuses_capture(self):
        for status in ("1", "-15"):
            with self.subTest(status=status), self.assertRaises(ValueError):
                recover(self.parent, [self.lines[0], self.lines[1][:-1] + status])

    def test_wrong_parent_and_duplicate_or_mutated_frame_refuse(self):
        with self.assertRaises(ValueError):
            recover({**self.parent, "command": "other"}, self.lines)
        with self.assertRaises(ValueError):
            recover(self.parent, [*self.lines, self.lines[0]])
        with self.assertRaises(ValueError):
            recover(self.parent, [json.dumps({**self.stage, "guestWasm": "invalid"}), self.lines[1]])


if __name__ == "__main__":
    unittest.main()
