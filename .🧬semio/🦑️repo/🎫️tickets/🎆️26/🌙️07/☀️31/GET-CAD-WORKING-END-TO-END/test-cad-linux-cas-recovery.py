"""🧪️ Verify that a retired Linux CAS refusal only resumes after a later accepted write."""
import json
from pathlib import Path
import re
import runpy
import sqlite3
import subprocess
import sys
import unittest
from contextlib import closing
from tempfile import TemporaryDirectory
from unittest.mock import Mock, patch

TICKET = Path(__file__).resolve().parent
owner = runpy.run_path(str(TICKET / "watch-cad-linux-cas-recovery.py"))

class Laws(unittest.TestCase):
    def test_status_command_parses_in_the_repo_runtime(self):
        for name in ("STATUS", "SCHEDULER_WORKER"):
            command = owner[name]
            for module in re.findall(r'from "(\./[^"]+)"', command[-1]):
                self.assertTrue((owner["ROOT"] / module).is_file(), module)
            probe = "new Bun.Transpiler({loader:'ts'}).transformSync(" + json.dumps(command[-1]) + ");"
            result = subprocess.run([*command[:-1], probe], cwd=owner["ROOT"], capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_pane_fleet_receipt_is_bound_to_the_mac_and_full_suite(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        worker = "g1-m11"
        row = {"file": pane["PANE_FILE"], "status": "passed", "pass": 2, "fail": 0}
        raw = {"version": 1, "kind": "done", "operation": "test-file", "worker": worker,
               "result": {"version": 1, "kind": "operation", "origin": worker, "status": "done",
                          "exitCode": 0, "result": {"version": 1, "status": "passed", "files": [row]}}}
        with closing(sqlite3.connect(":memory:")) as db:
            for tests in (0, 1, 2, 20):
                row["pass"] = tests
                expected, = db.execute("select ? >= 2", (tests,)).fetchone()
                self.assertEqual(pane["pane_passed"](raw, worker), bool(expected))
        self.assertTrue(pane["pane_passed"](raw))
        self.assertFalse(pane["pane_passed"]({**raw, "worker": "any"}))
        self.assertFalse(pane["pane_passed"](raw, "g1-m14"))
        row["unverified"] = True
        self.assertFalse(pane["pane_passed"](raw, worker))
        command = owner["scheduler_worker_command"](worker, pane["PLATFORM"])
        self.assertIn('origin="g1-m11"', command[-1])
        self.assertIn('host("darwin-arm64")', command[-1])

    def test_import_media_fleet_requires_the_exact_unrun_predecessor_and_its_full_suite(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        suite = pane["IMPORT_MEDIA_FILE"]
        old = {"version":1,"status":"incomplete","counts":{"passed":0,"failed":0,"skipped":0,"notRun":1},
               "files":[{"file":suite,"status":"not-run","notRun":"capacity","waitedMs":900000}]}
        self.assertTrue(pane["import_media_unrun"](old))
        for change in ({"file":pane["PANE_FILE"]}, {"status":"failed"}, {"notRun":"other"}):
            self.assertFalse(pane["import_media_unrun"]({**old,"files":[{**old["files"][0],**change}]}))
        worker = "g1-m17"
        row = {"file":suite,"status":"passed","pass":8,"fail":0}
        result = {"version":1,"kind":"done","operation":"test-file","worker":worker,
                  "result":{"version":1,"kind":"operation","origin":worker,"status":"done","exitCode":0,
                            "result":{"version":1,"status":"passed","files":[row]}}}
        for change in ({}, {"pass":7}, {"file":pane["PANE_FILE"]}, {"unverified":1}, {"fail":1}):
            candidate = {**row, **change}
            with closing(sqlite3.connect(":memory:")) as database:
                expected, = database.execute("select ? = ? and ? >= 8 and ? = 0 and not ?",
                    (candidate["file"], suite, candidate["pass"], candidate["fail"], candidate.get("unverified",0))).fetchone()
            result["result"]["result"]["files"] = [candidate]
            self.assertEqual(pane["import_media_passed"](result), bool(expected))
        result["result"]["result"]["files"] = [row]
        self.assertFalse(pane["import_media_passed"]({**result,"worker":"any"}))

    def test_pane_offer_requires_the_requested_memory(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        healthy = {"registered": True, "compatible": True, "headroom": True,
                   "draining": False, "running": 0, "concurrency": 10, "loadAge": 3,
                   "pressure": "normal", "cutCovered": True, "workerState": {"state": "idle"},
                   "operationRequiredMemoryMegabytes": 4096}
        with closing(sqlite3.connect(":memory:")) as db:
            for units, per_file in ((0, 1536), (1, 1536), (2, 1536), (3, 1536), (2, 0), (None, 1536)):
                row = {**healthy, "claimWidth": {"memory": units, "perFileMegabytes": per_file}}
                expected, = db.execute("select coalesce(? * ? >= ?, 0)", (units, per_file, healthy["operationRequiredMemoryMegabytes"])).fetchone()
                self.assertEqual(pane["pane_worker_ready"](row), bool(expected))
        self.assertFalse(pane["pane_worker_ready"](healthy))
        self.assertFalse(pane["pane_worker_ready"]({**healthy, "cutCovered": False,
                                                    "claimWidth": {"memory": 3, "perFileMegabytes": 1536}}))

    def test_pane_offer_keeps_worker_evidence_through_cache_watermark_fluctuation(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        main = pane["main"]
        first = {"puts": 5, "room": False}
        later = {"puts": 8, "room": True}
        eligible = {"eligible": True, "operationRequiredMemoryMegabytes": 4096}
        cache_samples, events = iter((first, later, later)), []
        def observe(command, _environment=None):
            events.append(command[0])
            return next(cache_samples) if command == ["cache"] else eligible

        launch = Mock(return_value=True)
        ports = {**pane["RECOVERY"], "STATUS": ["cache"],
                 "write_recovered": lambda _, status: status["puts"] > 0,
                 "cache_has_physical_room": lambda status, _: status["room"],
                 "scheduler_worker_command": lambda *_: ["worker"], "attempt": launch}
        with TemporaryDirectory(dir=pane["OUT"]) as temp:
            path = Path(temp)
            (path / "cad-cache-backing-recovery-rollout.log").write_text("{}\n")
            with patch.dict(main.__globals__, {"OUT": path, "RECOVERY": ports,
                                                "observation": observe,
                                                "pane_worker_ready": lambda row: row.get("eligible") is True}), \
                    patch.object(pane["time"], "sleep"):
                self.assertEqual(main(), 0)
        launch.assert_called_once()
        self.assertEqual(launch.call_args.kwargs["worker"], "any")
        self.assertEqual(launch.call_args.kwargs["headroom"], 4096)
        self.assertEqual(events, ["cache", "worker", "cache", "worker", "cache"])

    def test_pane_retries_only_confirmed_admission_refusals(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        fault = {"version": 1, "operation": "test-file", "kind": "fault"}
        for code, message, expected in (
            ("fleet-store-full", "cache capacity", "fleet-store-full"),
            ("no-headroom", "worker memory", "no-headroom"),
            ("unavailable", "no worker could take the operation: No other machine has headroom: run locally", "no-headroom"),
            ("unavailable", "upload timed out", None),
            ("failed", "assertion failed", None),
        ):
            self.assertEqual(pane["pane_retry_reason"]({**fault, "fault": {"code": code, "en": message}}), expected)
        self.assertIsNone(pane["pane_retry_reason"]({**fault, "kind": "done", "fault": {"code": "no-headroom"}}))
        self.assertIsNone(pane["pane_retry_reason"]({**fault, "operation": "browser", "fault": {"code": "no-headroom"}}))

    def test_pane_capacity_retry_waits_for_additional_writes(self):
        pane = runpy.run_path(str(TICKET / "watch-cad-pane-fleet-recovery.py"))
        main = pane["main"]
        samples = iter((1, 1, 1, 1, 2, 2, 2))
        dispatches = []
        def observe(command, _environment=None):
            return {"puts": next(samples)} if command == ["cache"] else {"operationRequiredMemoryMegabytes": 4096}

        with TemporaryDirectory(dir=pane["OUT"]) as temp:
            path = Path(temp)
            (path / "cad-cache-backing-recovery-rollout.log").write_text('{"puts":0}\n')
            def launch(*args, label, **kwargs):
                dispatches.append(label)
                if len(dispatches) == 1:
                    (path / f"{label}.json").write_text(json.dumps({
                        "version": 1, "kind": "fault", "operation": "test-file",
                        "fault": {"code": "fleet-store-full"},
                    }))
                    return False
                return True

            ports = {**pane["RECOVERY"], "STATUS": ["cache"],
                     "write_recovered": lambda before, after: after["puts"] > before["puts"],
                     "cache_has_physical_room": lambda *_: True,
                     "scheduler_worker_command": lambda *_: ["worker"], "attempt": launch,
                     "fleet_attempt_output": lambda _kind, label, _platform: path / label}
            with patch.dict(main.__globals__, {"OUT": path, "RECOVERY": ports,
                                                "observation": observe, "pane_worker_ready": lambda _: True}), \
                    patch.object(pane["time"], "sleep"):
                self.assertEqual(main(), 0)
        self.assertEqual(dispatches, [pane["LABEL"], pane["LABEL"] + "-2"])
        self.assertIsNone(next(samples, None))

    def test_linux_retry_uses_the_preflight_upload_evidence(self):
        with TemporaryDirectory(dir=owner["OUT"]) as temp:
            path = Path(temp)
            baseline = {"startedAt": "previous", "sessionCAS": {"puts": 123}}
            label = "after-cap-diagnostic"
            (path / f"cad-linux-{label}-watch.log").write_text(
                "Observed newer accepted CAS writes " + json.dumps(baseline) + "\n"
                "preflight process exited 2\nLinux preflight unverified. No browser submitted.\n")
            reply = path / f"cad-linux-{label}-preflight.json"
            fault = {"version": 1, "operation": "test-file", "kind": "fault", "fault": {"code": "fleet-store-full"}}
            reply.write_text(json.dumps(fault))
            self.assertEqual(owner["linux_upload_retry_baseline"](label, path), baseline)
            reply.write_text(json.dumps({**fault, "fault": {"code": "no-headroom"}}))
            self.assertRaises(ValueError, owner["linux_upload_retry_baseline"], label, path)

    def test_positive_cas_writes_do_not_override_the_physical_reserve(self):
        now = 1000000
        for free, reserve, age, expected in (
            (990, 1000, 1000, False),
            (1000, 1000, 1000, False),
            (1001, 1000, 1000, True),
            (1001, 1000, 60000, False),
            (1001, 1000, -1000, False),
        ):
            row = {"casCapacity":{"sampledAtMs":now-age,"freeBytes":free,"reserveBytes":reserve},
                   "sessionCAS":{"puts":52233}}
            with closing(sqlite3.connect(":memory:")) as database:
                oracle, = database.execute("select ? > ? and ? >= 0 and ? < 30000",
                                           (free, reserve, age, age)).fetchone()
            self.assertEqual(bool(oracle), expected)
            self.assertEqual(owner["cache_has_physical_room"](row, now), expected)
        self.assertFalse(owner["cache_has_physical_room"]({"sessionCAS":{"puts":52233}}, now))

    def test_linux_offer_requires_registration_and_headroom(self):
        for registered, compatible, room, draining, running, slots, expected in (
            (False, False, True, False, 0, 12, False),
            (True, False, True, False, 0, 12, False),
            (True, True, False, False, 0, 12, False),
            (True, True, True, True, 0, 12, False),
            (True, True, True, False, 12, 12, False),
            (True, True, True, False, 0, 12, True),
        ):
            row = {"registered":registered, "compatible":compatible, "headroom":room,
                   "draining":draining, "running":running, "concurrency":slots}
            with closing(sqlite3.connect(":memory:")) as database:
                oracle, = database.execute("select ? and ? and ? and not ? and ? < ?",
                                           (registered, compatible, room, draining, running, slots)).fetchone()
            self.assertEqual(bool(oracle), expected)
            self.assertEqual(owner["worker_has_slot"](row), expected)

    def test_write_recovery(self):
        before = {"startedAt":"old","sampledAt":"2026-12-04T10:37:12.802Z","sessionCAS":{"puts":0}}
        cases = json.loads((TICKET / "cad-linux-cas-recovery-vectors.json").read_text())
        with closing(sqlite3.connect(":memory:")) as database:
            for case in cases:
                expected, = database.execute("select ? and not ? and ?>0", (case["configured"], case["readOnly"], case["puts"])).fetchone()
                self.assertEqual(bool(expected), case["expected"])
                row = {"configured":case["configured"],"source":"fleet-facts","readOnly":case["readOnly"],"serverFault":None,
                       "sampledAt":"2026-12-04T10:39:12.802Z","startedAt":"new" if case["changedServer"] else "old","sessionCAS":{"puts":case["puts"]}}
                self.assertEqual(owner["write_recovered"](before, row), bool(expected), case)

    def test_each_attempt_owns_distinct_evidence_files(self):
        attempt = owner["attempt"]
        with TemporaryDirectory(dir=owner["OUT"]) as directory:
            output = Path(directory)
            def process(command, *, stdout, **options):
                stdout.write('{"ok": true}')
                return Mock(wait=Mock(return_value=0))
            with (patch.dict(attempt.__globals__, {"OUT": output, "CANONICAL": {"stop": lambda child: None}}),
                  patch.object(subprocess, "Popen", side_effect=process)):
                for label in ("first", "second"):
                    self.assertTrue(attempt("preflight", ["a"], 5, lambda row: row["ok"], lambda line: None, label=label))
            self.assertEqual(sorted(path.name for path in output.iterdir()), [
                "cad-linux-first-preflight.json", "cad-linux-first-preflight.stderr.log",
                "cad-linux-second-preflight.json", "cad-linux-second-preflight.stderr.log",
            ])

    def test_linux_offer_waits_for_the_requesters_replica_cut(self):
        slot = {"registered":True, "compatible":True, "headroom":True,
                "draining":False, "running":0, "concurrency":12, "pressure":"normal"}
        self.assertFalse(owner["preflight_can_start"]({**slot, "cutCovered":False, "behind":["g1-m13"]}))
        self.assertTrue(owner["preflight_can_start"]({**slot, "cutCovered":True, "behind":[]}))
        self.assertFalse(owner["preflight_can_start"]({**slot, "cutCovered":True, "pressure":"warn"}))
        self.assertFalse(owner["preflight_can_start"](slot))

    def test_scheduler_convergence_requires_the_running_closure(self):
        old = "6d0c2419ea0a"
        expected = "54985197b7c7"
        for running, disk, current, age, accepted in (
            (old, expected, False, 2, False),
            (old, old, True, 2, False),
            (expected, old, True, 2, False),
            (expected, expected, False, 2, False),
            (expected, expected, True, 121, False),
            (expected, expected, True, 2, True),
        ):
            now = 1_000_000
            row = {"origin": "g1-server", "atMs": now - age * 1000, "roles": {
                "scheduler": {"running":running, "disk":disk, "current":current, "ageSeconds":age, "pid":82484},
            }}
            with closing(sqlite3.connect(":memory:")) as database:
                oracle, = database.execute("select ? and ? = ? and ? = ? and ? < 120",
                                           (current, running, expected, disk, expected, age)).fetchone()
            self.assertEqual(bool(oracle), accepted)
            self.assertEqual(owner["scheduler_code_ready"](row, expected, now), accepted)

    def test_scheduler_handover_accepts_a_fresh_current_successor_after_rollout(self):
        expected, successor = "54985197b7c7", "2b2501455b84"
        now = 1000000
        for pending, running, disk, age, accepted in (
            (expected, successor, successor, 1, False),
            (None, successor, successor, 1, True),
            (None, expected, successor, 1, False),
            (None, successor, successor, 120, False),
            (None, "invalid", "invalid", 1, False),
        ):
            row = {"origin":"g1-server", "atMs":now, "roles":{"scheduler":{
                "running":running, "disk":disk, "current":running == disk, "pid":25731, "ageSeconds":age}}}
            with closing(sqlite3.connect(":memory:")) as database:
                oracle, = database.execute(
                    "select ? = ? and length(?) = 12 and ? not glob '*[^0-9a-f]*' and ? < 120 and (? is null or ? = ?)",
                    (running, disk, running, running, age, pending, pending, running)).fetchone()
            self.assertEqual(bool(oracle), accepted, (pending, running, disk, age, oracle))
            self.assertEqual(owner["scheduler_code_ready"](row, pending, now), accepted, row)

    def test_cache_sampling_stays_live_during_scheduler_reload(self):
        main = owner["main"]
        with TemporaryDirectory(dir=owner["OUT"]) as directory:
            output = Path(directory)
            host = output / "g1-server"
            host.mkdir()
            (host / "sidecar-code.json").write_text(json.dumps({"origin":"g1-server","atMs":1000000,"roles":{
                "scheduler":{"running":"2b2501455b84","disk":"0ebe827e3b9f","current":False,"pid":25731,"ageSeconds":1}}}))
            (output / "cad-linux-cache-host-status-after-507.json").write_text("{}")
            status = Mock(returncode=0, stdout=json.dumps({"casCapacity":{
                "sampledAtMs":1000000,"freeBytes":1024,"reserveBytes":1024}}))
            with (patch.dict(main.__globals__, {"OUT":output,"ORIGINS":output,"original_unsubmitted":lambda:True}),
                  patch.object(sys, "argv", ["watcher", "--label", "reload-test"]),
                  patch.object(owner["time"], "monotonic", side_effect=[0,0,14401]),
                  patch.object(owner["time"], "time_ns", return_value=1000000000000),
                  patch.object(owner["time"], "sleep"),
                  patch.object(subprocess, "run", return_value=status) as run):
                self.assertEqual(main(), 124)
            run.assert_called_once()
            self.assertIn("CAS partition held", (output / "cad-linux-reload-test-watch.log").read_text())

    def test_departure_retry_requires_one_typed_terminal_and_a_fresh_replacement(self):
        with TemporaryDirectory(dir=owner["OUT"]) as directory:
            output = Path(directory)
            prefix = output / "cad-linux-departed"
            prefix.with_name(prefix.name + "-preflight.json").write_text(json.dumps({
                "version":1,"operation":"test-file","kind":"fault","fault":{"code":"unavailable","en":
                "no worker could take the operation: 14 Worker workstation-717106 left and no other machine can take the action; run the action locally"}}))
            lines = ["Observed newer accepted CAS writes " + json.dumps({
                "sampledAt":"1970-01-01T00:15:00Z","sessionCAS":{"puts":14979}}),
                "preflight process exited 2", "Linux preflight unverified. No browser submitted."]
            prefix.with_name(prefix.name + "-preflight.stderr.log").write_text("test-file accepted by g1-m04.\n")
            watch = prefix.with_name(prefix.name + "-watch.log")
            watch.write_text("\n".join(lines))
            before, departed, sampled = owner["linux_worker_departure_baseline"]("departed", output)
            self.assertEqual((before["sessionCAS"]["puts"], departed, sampled), (14979,717106,900000))
            watch.write_text("\n".join([lines[0], "Starting browser []", *lines[1:]]))
            with self.assertRaises(ValueError):
                owner["linux_worker_departure_baseline"]("departed", output)
        now = 1000000
        for pid, started, age, origin in (
            (717106, 950000, 1, "g1-m04"), (720000, 880000, 1, "g1-m04"),
            (720000, 950000, 120, "g1-m04"), (720000, 950000, 1, "g1-m17"),
            (720000, 950000, 1, "g1-m04"),
        ):
            mirror = {"origin":origin,"atMs":now,"roles":{"agent":{"pid":pid,"startedMs":started,"ageSeconds":age}}}
            with closing(sqlite3.connect(":memory:")) as database:
                expected, = database.execute(
                    "select case when ? != ? and ? > ? and ? < 120 and ? = 'g1-m04' then ? end",
                    (pid, departed, started, sampled, age, origin, pid)).fetchone()
            self.assertEqual(owner["replacement_agent"](mirror, departed, sampled, now), expected)

    def test_preflight_has_exact_executed_files(self):
        files = owner["PREFLIGHT"]["TESTS"]
        raw = {"version":1,"kind":"done","operation":"test-file","worker":"g1-m04","result":{"version":1,"kind":"operation","origin":"g1-m04","status":"done","exitCode":0,
               "result":{"version":1,"status":"passed","files":[{"file":name,"status":"passed","pass":2,"fail":0} for name in files]}}}
        self.assertTrue(owner["preflight_passed"](raw))
        raw["result"]["result"]["files"][1]["pass"] = 0
        self.assertFalse(owner["preflight_passed"](raw))
        raw["result"]["result"]["files"][1]["pass"] = 2
        raw["result"]["result"]["files"][1]["file"] = files[0]
        self.assertFalse(owner["preflight_passed"](raw))

if __name__ == "__main__":
    unittest.main()
