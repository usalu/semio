"""🧪 Exercise earliest and fallback diagnostic extraction."""
import importlib.util
import unittest
from pathlib import Path

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("build_failure", TICKET / "process-build-failure.py")
FAILURE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FAILURE)


class BuildFailureTest(unittest.TestCase):
    def test_primary_before_summary(self):
        lines = ["warning: import\n", "error[E0277]: owner is not Sync\n",
                 "  --> copy-work.rs:14:10\n", "    |\n", "    = help: exact constraint\n", "\n",
                 "error[E0308]: another error\n", "error: could not compile\n"]
        receipt = FAILURE.extract(iter(lines))
        self.assertEqual(receipt["line"], 2)
        self.assertEqual(receipt["diagnostic"], lines[1].strip())
        self.assertIn("copy-work.rs:14:10", " ".join(receipt["context"]))
        self.assertNotIn("another error", " ".join(receipt["context"]))

    def test_isolated_generic_error(self):
        receipt = FAILURE.extract(iter(["[capacity] admitted\n", "error: lockfile is stale\n"]))
        self.assertEqual(receipt["diagnostic"], "error: lockfile is stale")

    def test_only_exact_scheduler_loss_allows_a_retry(self):
        loss = "error: scheduler lost the job runner; resubmit\n"
        self.assertTrue(FAILURE.scheduler_loss_only(iter(["Compiling product\n", loss])))
        self.assertFalse(FAILURE.scheduler_loss_only(iter(["error[E0277]: owner is not Sync\n", loss])))
        self.assertFalse(FAILURE.scheduler_loss_only(iter([loss, "error: failed to link\n"])))
        self.assertFalse(FAILURE.scheduler_loss_only(iter(["error: lockfile is stale\n"])))
        self.assertFalse(FAILURE.scheduler_loss_only(iter(["unfinished build\n"])))

    def test_bounded_fallback(self):
        receipt = FAILURE.extract(iter(f"stage {index}\n" for index in range(100)))
        self.assertIsNone(receipt["diagnostic"])
        self.assertEqual(receipt["context"][0], "stage 88")
        self.assertEqual(receipt["context"][-1], "stage 99")


if __name__ == "__main__":
    unittest.main()
