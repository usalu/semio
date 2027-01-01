from contextlib import redirect_stderr
from hashlib import sha256
import io
import json
from pathlib import Path
import runpy
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).parent
VERIFY = runpy.run_path(str(HERE / "🐍️qualify-current-block-candidate.py"))
SITE = (HERE / "🗑️generated/site").resolve()
DIGEST = sha256(b"block site fixture").hexdigest()
PUZZLE_RUN = "20261230T050309577Z-49719-uptcvb"
RESULT = {
    "candidate": str(SITE), "receiptSha256": DIGEST, "channel": "chrome",
    "scenarios": ["block2d-puzzle2d"], "failedScenarios": [],
    "puzzle2dReceiptSha256": sha256(b"puzzle site fixture").hexdigest(), "instrumented": False,
}


def receipt(**changes):
    return json.dumps({**RESULT, **changes})


class ReleaseGate(unittest.TestCase):
    def check_receipt(self, *rows, run=PUZZLE_RUN):
        return VERIFY["check_block2d_handoff"](
            io.StringIO("\n".join([f"Waiting for Puzzle release {run}", "test chatter", *rows])),
            SITE, DIGEST, PUZZLE_RUN, RESULT["puzzle2dReceiptSha256"],
        )

    def test_exact_mounted_receipt(self):
        self.check_receipt(receipt())

    def test_rejects_unproven_or_mismatched_results(self):
        for rows, run in [
            ([], PUZZLE_RUN),
            ([receipt(), receipt()], PUZZLE_RUN),
            ([receipt(candidate=str(SITE.parent))], PUZZLE_RUN),
            ([receipt(receiptSha256="0" * 64)], PUZZLE_RUN),
            ([receipt(puzzle2dReceiptSha256=None)], PUZZLE_RUN),
            ([receipt(puzzle2dReceiptSha256="0" * 64)], PUZZLE_RUN),
            ([receipt(instrumented=True)], PUZZLE_RUN),
            ([receipt(channel="webkit")], PUZZLE_RUN),
            ([receipt(scenarios=["website"])], PUZZLE_RUN),
            ([receipt(failedScenarios=[{"scenario": "block2d-puzzle2d", "status": 1}])], PUZZLE_RUN),
            ([receipt()], "another-puzzle-run"),
        ]:
            with self.subTest(rows=rows, run=run), self.assertRaises(ValueError):
                self.check_receipt(*rows, run=run)


    def test_direct_promotion_requires_each_consumer(self):
        release_script = HERE / "🐍️verify-next-block-release.py"
        release = runpy.run_path(str(release_script))
        arguments = {
            "puzzle2d": "--puzzle2d-candidate",
            "puzzle3d": "--puzzle3d-candidate",
            "puzzle5d": "--puzzle-candidate",
        }
        for missing in arguments:
            command = [str(release_script), "--staged", str(SITE), "--component-receipt", str(SITE / "receipt.json"),
                       "--promote-to", str(SITE)]
            for variant, flag in arguments.items():
                if variant != missing:
                    command.extend([flag, str(SITE / variant)])
            errors = io.StringIO()
            with self.subTest(missing=missing), patch.object(sys, "argv", command), redirect_stderr(errors):
                with self.assertRaises(SystemExit) as stopped:
                    release["main"]()
                self.assertEqual(stopped.exception.code, 2)
                self.assertIn("requires Puzzle2D, Puzzle3D and Puzzle5D", errors.getvalue())

if __name__ == "__main__":
    unittest.main()
