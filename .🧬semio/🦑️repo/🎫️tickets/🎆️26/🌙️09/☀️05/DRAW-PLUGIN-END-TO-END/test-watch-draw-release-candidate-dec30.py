"""🧪️ Verify the receipt decision without staging a synthetic product candidate."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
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

            WATCH.stage(workspace, candidate)
            pack, verify = run.call_args_list
            self.assertEqual(pack.args[0], ["repo", "./📜️script.ts", "dev", "browser-pack", "draw", str(vite), str(candidate)])
            self.assertEqual(pack.kwargs["env"]["SEMIO_RELEASE_KIND"], "release")
            self.assertEqual(
                verify.args[0],
                [
                    "repo", "tools", "exec", "--light", "python", "--", "-B",
                    str(TICKET / "verify-pages-inventory-dec28.py"), str(candidate),
                    "--release", "--workspace", str(workspace), "--draw-core", str(issued), "--vite-dist", str(vite),
                ],
            )
            self.assertTrue(pack.kwargs["check"] and verify.kwargs["check"])


if __name__ == "__main__":
    unittest.main()
