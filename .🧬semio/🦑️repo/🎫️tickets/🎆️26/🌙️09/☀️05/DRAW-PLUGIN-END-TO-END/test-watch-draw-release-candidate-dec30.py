"""🧪️ Verify the receipt decision without staging a synthetic product candidate."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
from subprocess import CalledProcessError, TimeoutExpired
import sqlite3
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("draw_release_watch", TICKET / "watch-draw-release-candidate-dec30.py")
WATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(WATCH)


class ProducerDecisionTest(unittest.TestCase):
    def test_receipt_identity_and_success(self):
        run_id, command = WATCH.PRODUCERS[0]
        rows = json.loads((TICKET / "draw-release-producer-receipts-dec30.json").read_text())
        with sqlite3.connect(":memory:") as sql:
            for row in rows:
                with self.subTest(row=row["name"]):
                    record = {"id": run_id if row["sameId"] else "elsewhere", "command": command if row["sameCommand"] else "repo test-file"}
                    record.update(state=row["state"], exitCode=row["exit"])
                    expected, = sql.execute(
                        "select case when not ? or not ? then 'reject' when ? = 'running' then 'waiting' "
                        "when ? = 'finished' and ? = 0 then 'ready' else 'reject' end",
                        (row["sameId"], row["sameCommand"], row["state"], row["state"], row["exit"]),
                    ).fetchone()
                    if expected == "reject":
                        with self.assertRaises(ValueError):
                            WATCH.producer_ready(record, run_id, command)
                    else:
                        self.assertEqual(WATCH.producer_ready(record, run_id, command), expected == "ready")


    def test_local_managed_receipt_preserves_pins_during_cli_observation_failure(self):
        run_id, command = WATCH.PRODUCERS[0]
        errors = [TimeoutExpired(["repo", "run-record"], 15), CalledProcessError(1, ["repo", "run-record"])]
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            workspace = Path(temporary)
            path = workspace / ".cache" / "f" / "runs" / run_id / "run.json"
            path.parent.mkdir(parents=True)
            for error in errors:
                with (self.subTest(error=type(error)), patch.object(WATCH.subprocess, "run", side_effect=error),
                      patch.object(WATCH.Path, "cwd", return_value=workspace)):
                    record = {"version": 1, "id": run_id, "command": command, "state": "running"}
                    path.write_text(json.dumps(record))
                    self.assertFalse(WATCH.producer_ready(WATCH.producer_record(run_id), run_id, command))
                    record.update(state="finished", exitCode=0)
                    path.write_text(json.dumps(record))
                    self.assertTrue(WATCH.producer_ready(WATCH.producer_record(run_id), run_id, command))
                    path.write_text(json.dumps({**record, "command": "repo test"}))
                    with self.assertRaisesRegex(ValueError, "mismatch"):
                        WATCH.producer_ready(WATCH.producer_record(run_id), run_id, command)
                    for raw in ("{", json.dumps({**record, "id": "different"}), json.dumps({**record, "version": 2})):
                        path.write_text(raw)
                        with self.assertRaises(type(error)):
                            WATCH.producer_record(run_id)
                    path.unlink()
                    with self.assertRaises(type(error)):
                        WATCH.producer_record(run_id)


    def test_only_a_witnessed_release_is_staged_and_verified(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary, patch.object(WATCH.subprocess, "run") as run:
            workspace = Path(temporary)
            vite = workspace / WATCH.VITE_OUTPUT
            issued = workspace / WATCH.DRAW_CORE
            candidate = workspace / "r"
            vite.mkdir(parents=True)
            issued.parent.mkdir(parents=True)
            issued.write_bytes(bytes.fromhex("0061736d01000000"))
            with self.assertRaisesRegex(ValueError, "source witness"):
                WATCH.stage(workspace, candidate)
            run.assert_not_called()

            (vite / ".semio-vite-sources.json").write_text("{}")
            candidate.mkdir()
            with self.assertRaisesRegex(ValueError, "already exists"):
                WATCH.stage(workspace, candidate)
            run.assert_not_called()
            candidate.rmdir()

            def commands(args, **kwargs):
                self.assertFalse(candidate.exists())
                if "browser-pack" in args:
                    Path(args[-1]).mkdir()
                    (Path(args[-1]) / "semio-release.json").write_text("{}")
                else:
                    self.assertTrue((Path(args[8]) / "semio-release.json").is_file())

            run.side_effect = commands
            WATCH.stage(workspace, candidate)
            self.assertTrue((candidate / "semio-release.json").is_file())
            pack, verify = run.call_args_list
            staged = Path(pack.args[0][-1])
            self.assertNotEqual(staged, candidate)
            self.assertFalse(staged.exists())
            self.assertEqual(pack.args[0], ["repo", "./📜️script.ts", "dev", "browser-pack", "draw", str(vite), str(staged)])
            self.assertEqual(pack.kwargs["env"]["SEMIO_RELEASE_KIND"], "release")
            self.assertEqual(
                verify.args[0],
                [
                    "repo", "tools", "exec", "--light", "python", "--", "-B",
                    str(TICKET / "verify-pages-inventory-dec28.py"), str(staged),
                    "--release", "--workspace", str(workspace), "--draw-core", str(issued), "--vite-dist", str(vite),
                ],
            )
            self.assertTrue(pack.kwargs["check"] and verify.kwargs["check"])


    def test_verifier_refusal_does_not_leave_a_candidate(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary, patch.object(WATCH.subprocess, "run") as run:
            workspace = Path(temporary)
            vite = workspace / WATCH.VITE_OUTPUT
            issued = workspace / WATCH.DRAW_CORE
            candidate = workspace / "r"
            vite.mkdir(parents=True)
            (vite / ".semio-vite-sources.json").write_text("{}")
            issued.parent.mkdir(parents=True)
            issued.write_bytes(bytes.fromhex("0061736d01000000"))

            def commands(args, **kwargs):
                if "browser-pack" not in args:
                    raise CalledProcessError(1, args)
                Path(args[-1]).mkdir()
                (Path(args[-1]) / "semio-release.json").write_text("{}")

            run.side_effect = commands
            with self.assertRaises(CalledProcessError):
                WATCH.stage(workspace, candidate)
            self.assertFalse(candidate.exists())
            self.assertFalse(Path(run.call_args_list[0].args[0][-1]).exists())

if __name__ == "__main__":
    unittest.main()
