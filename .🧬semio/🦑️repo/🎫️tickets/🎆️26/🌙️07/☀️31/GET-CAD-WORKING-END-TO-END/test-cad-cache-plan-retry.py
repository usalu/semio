"""🧪️ Check signed cache preview completion and exactly-once replacement."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("cache_plan", HERE / "watch-cad-fleet-cache-host-plan.py")
plan = importlib.util.module_from_spec(spec)
spec.loader.exec_module(plan)

REQUEST = "30ad33b5e413"
NEXT = "abcdef012345"


class CachePlanTest(unittest.TestCase):
    def test_exact_fresh_cache_survives_a_later_replica_edit(self):
        old, deployed, later = "f16397a71689", "fe8afd1511d7", "7c7d85395b1d"
        now, source = 1000000, 900000
        for expected, running, disk, at, age, started, accepted in (
            (deployed, deployed, later, now - 1000, 3, source + 1, True),
            (None, deployed, later, now - 1000, 3, source + 1, False),
            (None, deployed, deployed, now - 1000, 3, source + 1, True),
            (deployed, old, later, now - 1000, 3, source + 1, False),
            (deployed, deployed, later, now - 110000, 15, source + 1, False),
            (deployed, deployed, later, now - 1000, 3, source, False),
        ):
            row = {"origin":"g1-server","atMs":at,"roles":{"cache":{
                "pid":903,"running":running,"disk":disk,"current":running == disk,
                "startedMs":started,"ageSeconds":age}}}
            with sqlite3.connect(":memory:") as oracle:
                answer, = oracle.execute(
                    "select ? > ? and ? >= ? and ? < 120000 "
                    "and (case when ? is null then ? = ? else ? = ? end)",
                    (started, source, now, at, now-at+age*1000,
                     expected, running, disk, running, expected)).fetchone()
            self.assertEqual(bool(answer), accepted)
            self.assertEqual(plan.cache_after_source(row, source, now, expected), accepted)

    def test_signed_predecessor_cases(self):
        rows = json.loads((HERE / "cad-cache-plan-retry.json").read_text())
        with sqlite3.connect(":memory:") as oracle:
            for row in rows:
                matching = row["matching"]
                result = {"id": REQUEST if matching else NEXT, "origin": "g1-server", "dryRun": row["dry"],
                          "state": row["signedState"], "finishedAtMs": row["finished"], "classes": [
                              {"class": "content-store", "state": row["classState"], "bytes": 12}]}
                report = {"id": REQUEST, "target": "g1-server", "state": row["rowState"], "result": result}
                terminal, completed = oracle.execute(
                    "select a, a and state='done' and class='dry-run' from (select "
                    ":matching and :dry and :finished is not null and :rowState=:signedState "
                    "and :signedState in ('cancelled','done','refused') a, "
                    ":signedState state, :classState class)", row).fetchone()
                self.assertEqual((bool(terminal), bool(completed)), (row["terminal"], row["usable"]))
                accepted = plan.signed_terminal(report, REQUEST)
                self.assertEqual(accepted is not None, row["terminal"])
                self.assertEqual(accepted is not None and plan.usable_plan(accepted), row["usable"])

    def test_failed_predecessor_submits_once_then_follows_exact_id(self):
        replies = [{"state": "cancelled"}, {"state": "done", "classes": [
            {"class": "content-store", "state": "dry-run", "bytes": 12}]}]
        sent = subprocess.CompletedProcess([], 0, json.dumps({"requests": [{"target": "g1-server", "id": NEXT}]}))
        with (patch.object(plan, "wait_for_signed_terminal", side_effect=replies) as watch,
              patch.object(plan, "wait_for_rollout") as rollout, patch.object(plan.subprocess, "run", return_value=sent) as run):
            self.assertEqual(plan.retry_plan_once(HERE, REQUEST, 60), 0)
            self.assertEqual([call.args for call in watch.call_args_list], [(REQUEST, 60), (NEXT, 60)])
            rollout.assert_called_once_with(HERE, 60)
            self.assertEqual(run.call_count, 1)
            self.assertIn("--no-wait", run.call_args.args[0])
            self.assertIn("--dry-run", run.call_args.args[0])

    def test_valid_predecessor_skips_replacement(self):
        result = {"state": "done", "classes": [{"state": "dry-run", "class": "content-store", "bytes": 0}]}
        with (patch.object(plan, "wait_for_signed_terminal", return_value=result),
              patch.object(plan, "wait_for_rollout") as rollout, patch.object(plan.subprocess, "run") as run):
            self.assertEqual(plan.retry_plan_once(HERE, REQUEST, 60), 0)
            rollout.assert_not_called()
            run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
