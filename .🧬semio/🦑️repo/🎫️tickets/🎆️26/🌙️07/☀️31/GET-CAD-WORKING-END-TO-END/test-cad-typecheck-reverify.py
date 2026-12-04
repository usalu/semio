"""🧪️ Verify the queued typecheck recovery requires exact non-dispatch and stable fresh proof."""
from pathlib import Path
import json
import runpy
import sqlite3
import subprocess
import sys
import unittest
from tempfile import TemporaryDirectory
from unittest.mock import Mock, patch

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))
WATCHER = runpy.run_path(str(HERE / "watch-cad-typecheck-admission.py"))
CURRENT_PROOF = WATCHER["current_proof"]


class RearmLaws(unittest.TestCase):
    def test_exact_predecessor_refusal(self):
        rows = json.loads((HERE / "cad-typecheck-reverify-vectors.json").read_text())
        with sqlite3.connect(":memory:") as oracle:
            for row in rows:
                with self.subTest(row["id"]):
                    pid = 123 if row["sameOwner"] else 456
                    lines = [f"Owner PID {pid}; tested source hashes {{}}"]
                    if row["dispatch"]:
                        lines.append("Starting one normal owner command: []")
                    if row["stale"]:
                        lines.append("SKIPPED: tested compiler source changed while waiting")
                    (value,) = oracle.execute(
                        "select ? and ? and not ?", (row["sameOwner"], row["stale"], row["dispatch"])
                    ).fetchone()
                    self.assertEqual(bool(value), row["expected"])
                    self.assertEqual(WATCHER["stale_terminal"](lines, 123), row["expected"])

    def test_current_proof_requires_tests_and_matching_source(self):
        exact = subprocess.CompletedProcess([], 0, "9 pass\n0 fail\n", "")
        for result, after, accepted in (
            (exact, {"source": "a"}, True),
            (exact, {"source": "b"}, False),
            (subprocess.CompletedProcess([], 0, "8 pass\n0 fail\n", ""), {"source": "a"}, False),
            (subprocess.CompletedProcess([], 1, "9 pass\n1 fail\n", ""), {"source": "a"}, False),
        ):
            with self.subTest(result=result, after=after):
                hashes = Mock(side_effect=[{"source": "a"}, after])
                with patch.dict(CURRENT_PROOF.__globals__, {"source_hashes": hashes}):
                    with patch.object(subprocess, "run", return_value=result) as run:
                        if accepted:
                            self.assertEqual(CURRENT_PROOF(lambda _: None), {"source": "a"})
                        else:
                            with self.assertRaises(ValueError):
                                CURRENT_PROOF(lambda _: None)
                        self.assertEqual(run.call_args.args[0][:3], ["repo", "capacity", "run"])


    def test_explicit_fresh_proof_dispatches_the_normal_typecheck(self):
        main = WATCHER["main"]
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=generated) as temp:
            path = Path(temp)
            proof = Mock(return_value={})
            terminal = Mock(side_effect=AssertionError("unexpected predecessor-terminal check"))
            locate = subprocess.CompletedProcess([], 0, str(path), "")
            finished = subprocess.CompletedProcess([], 0, "", "")
            warden = Mock(side_effect=[True, False, False, True])
            with patch.dict(main.__globals__, {
                "OUTPUT": path / "cad-typecheck-default.log",
                "source_hashes": lambda _: {},
                "current_proof": proof,
                "stale_terminal": terminal,
                "alive": lambda _: False,
                "warden_ready": warden,
            }), patch.object(WATCHER["time"], "sleep") as sleep, patch.object(subprocess, "run", side_effect=[locate, finished]) as run, patch.object(sys, "argv", [
                "watcher", "--label", "fresh", "--wait-pid", "123", "--verify-current",
            ]):
                self.assertEqual(main(), 0)
            proof.assert_called_once()
            self.assertEqual(sleep.call_count, 2)
            terminal.assert_not_called()
            self.assertEqual(run.call_args.args[0][:5], ["repo", "typecheck", "--lang=en", "--json", "--"])
            log = (path / "cad-typecheck-fresh.log").read_text()
            self.assertLess(log.index("Priority deferred-123 PID 123 ended"), log.index("Just-in-time focused source hashes"))
            self.assertLess(log.index("Just-in-time focused source hashes"), log.index("Starting one normal owner command"))


if __name__ == "__main__":
    unittest.main()
