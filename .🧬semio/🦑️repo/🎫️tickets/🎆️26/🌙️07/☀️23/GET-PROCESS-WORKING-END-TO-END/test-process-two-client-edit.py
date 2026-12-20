"""🧪 Exercise the Process collaboration gate with portable report vectors."""

import copy
import hashlib
import tempfile
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import unittest

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("process_collaboration", TICKET / "run-process-two-client-edit.py")
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)
VECTORS = json.loads((TICKET / "process-two-client-edit.json").read_text(encoding="utf-8"))


class ProcessCollaborationTest(unittest.TestCase):
    def test_owned_browser_report_binds_canonical_joined_serve(self):
        hub, serve = GATE.endpoints()
        report = copy.deepcopy(VECTORS["report"])
        report["hub"] = hub
        report["serves"] = [serve.rstrip("/") + "/"] * 2
        receipt = GATE.verify_report(report, hub, serve, "process-edit")
        self.assertEqual(receipt["artifactId"], "document")
        report["serves"][1] = "http://127.0.0.1:1/"
        with self.assertRaises(ValueError):
            GATE.verify_report(report, hub, serve, "process-edit")
        self.assertEqual(GATE.joined_serve_url("http://[::1]:6031"), "http://127.0.0.1:6031/")
        with self.assertRaises(ValueError):
            GATE.joined_serve_url("http://example.test:6031")

    @unittest.skipIf(os.name == "nt", "POSIX cooperative signal fixture")
    def test_browser_timeout_delivers_cooperative_stop_before_reaping(self):
        source = "import signal,time; signal.signal(signal.SIGTERM, lambda *_: (print('cooperative stop', flush=True), exit(0))); time.sleep(20)"
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            log = Path(folder) / "child.log"
            with log.open("wb") as stream, self.assertRaises(subprocess.TimeoutExpired):
                GATE.run_repo_child([sys.executable, "-c", source], stream, os.environ, 1)
            self.assertEqual(log.read_text().strip(), "cooperative stop")

    def test_forced_stop_reaps_within_a_second_budget_and_refuses_cleanup(self):
        calls = []

        class HungOwner:
            def poll(self):
                return None

            def terminate(self):
                calls.append("cooperate")

            def send_signal(self, _signal):
                calls.append("cooperate")

            def wait(self, timeout):
                calls.append(timeout)
                if timeout == 45:
                    raise subprocess.TimeoutExpired("repo", timeout)

            def kill(self):
                calls.append("kill")

        with self.assertRaisesRegex(RuntimeError, "forced cleanup"):
            GATE.stop_repo_child(HungOwner())
        self.assertEqual(calls, ["cooperate", 45, "kill", 10])

    def test_receipt_vectors(self):
        for case in VECTORS["cases"]:
            with self.subTest(case=case["name"]):
                report = copy.deepcopy(VECTORS["report"])
                for edit in [case, *case.get("also", [])]:
                    parent = report
                    for field in edit["path"][:-1]:
                        parent = parent[field]
                    if edit["path"]:
                        parent[edit["path"][-1]] = edit["value"]
                arguments = (report, report["hub"], report["serves"][0], "process-edit")
                if case["accepted"]:
                    receipt = GATE.verify_report(*arguments)
                    self.assertEqual(receipt["artifactId"], "document")
                    self.assertEqual(receipt["steps"], {"a": "stage-a", "b": "stage-b"})
                else:
                    with self.assertRaises((ValueError, KeyError, TypeError)):
                        GATE.verify_report(*arguments)

    def test_retained_hub_cut_is_tied_to_ready_session_and_publication(self):
        digest, generation = "a" * 64, "b" * 64
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder)
            capability = root / "admin.json"
            capability.write_text("{}")
            catalog = root / "trusted-catalog"
            generation_dir = catalog / "generations" / generation
            generation_dir.mkdir(parents=True)
            bundle = {"profiles": [{"id": "profile", "generationId": generation, "openTargets": [{"package": {"pluginId": "process"}, "target": {"artifactKind": "3d.process", "role": "editor", "surfaceId": "surface"}}]}], "packages": [{"pluginId": "process", "packageId": "semio:process", "component": {"sha256": "component"}}]}
            data = json.dumps(bundle).encode()
            (generation_dir / "trusted-catalog.json").write_bytes(data)
            pointer = {"generationId": generation, "bundleSha256": hashlib.sha256(data).hexdigest(), "profileId": "profile", "sourceCutDigest": digest}
            (catalog / "current.json").write_text(json.dumps(pointer))
            log = root / "hub.log"
            session = {"version": 1, "directory": str(root), "runId": "d" * 32, "origin": "http://hub", "profileId": "developer", "catalogProfileId": "profile", "sourceDigest": digest}
            ready = "[dev-local-hub] ready at http://hub; admin capability in " + str(capability) + "\n"
            log.write_text("[dev-local-hub] retained session " + json.dumps(session) + "\n" + ready)
            class Owner:
                def poll(self): return None
            self.assertEqual(GATE.wait_for_capability(Owner(), log, "http://hub", 1, expected_source_cut=digest), capability)
            publication = GATE.trusted_publication(capability, expected_source_cut=digest)
            self.assertEqual(publication["sourceCutDigest"], digest)
            self.assertEqual(publication["pointer"], pointer)
            observed = {}
            self.assertEqual(GATE.wait_for_capability(Owner(), log, "http://hub", 1, require_retained=True, retained_out=observed), capability)
            self.assertEqual(observed, session)
            for change in ("sourceDigest", "origin", "catalogProfileId", "directory", "runId"):
                log.write_text("[dev-local-hub] retained session " + json.dumps(dict(session, **{change: "wrong"})) + "\n" + ready)
                with self.assertRaises(ValueError): GATE.wait_for_capability(Owner(), log, "http://hub", 1, require_retained=True, retained_out={})
            log.write_text("[dev-local-hub] retained session " + json.dumps(session) + "\n" + ready)
            for change in ("sourceDigest", "origin", "catalogProfileId", "directory", "runId"):
                altered = dict(session, **{change: "wrong"})
                log.write_text("[dev-local-hub] retained session " + json.dumps(altered) + "\n" + ready)
                with self.assertRaises(ValueError): GATE.wait_for_capability(Owner(), log, "http://hub", 1, expected_source_cut=digest)
            log.write_text(ready)
            with self.assertRaises(ValueError): GATE.wait_for_capability(Owner(), log, "http://hub", 1, expected_source_cut=digest)
            pointer["sourceCutDigest"] = "c" * 64
            (catalog / "current.json").write_text(json.dumps(pointer))
            with self.assertRaises(ValueError): GATE.trusted_publication(capability, expected_source_cut=digest)

            del pointer["sourceCutDigest"]
            (catalog / "current.json").write_text(json.dumps(pointer))
            log.write_text("[dev-local-hub] retained session " + json.dumps(session) + "\n" + ready)
            with self.assertRaises(ValueError): GATE.wait_for_capability(Owner(), log, "http://hub", 1, expected_source_cut=digest)
            with self.assertRaises(ValueError): GATE.trusted_publication(capability, expected_source_cut=digest)

            pointer["sourceCutDigest"] = digest
            pointer_path = catalog / "current.json"
            pointer_path.write_bytes(b" " * 65536 + json.dumps(pointer).encode())
            with self.assertRaisesRegex(ValueError, "exceeds.*bound"):
                GATE.trusted_publication(capability, expected_source_cut=digest)
            oversized = b" " * (4 * 1024 * 1024) + data
            pointer["bundleSha256"] = hashlib.sha256(oversized).hexdigest()
            pointer_path.write_text(json.dumps(pointer))
            (generation_dir / "trusted-catalog.json").write_bytes(oversized)
            with self.assertRaisesRegex(ValueError, "exceeds.*bound"):
                GATE.trusted_publication(capability, expected_source_cut=digest)

    def test_ready_scanner_skips_long_diagnostics_without_parsing_their_tails(self):
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder)
            capability = root / "admin.json"
            capability.write_text("{}")
            other_capability = root / "ignored.json"
            other_capability.write_text("{}")
            log = root / "hub.log"
            prefix = "[dev-local-hub] ready at http://hub; admin capability in "
            log.write_text("x" * 65537 + prefix + str(other_capability) + "\n")
            class FailedOwner:
                returncode = 1
                def poll(self): return 1
            with self.assertRaises(RuntimeError):
                GATE.wait_for_capability(FailedOwner(), log, "http://hub", 1)
            class LiveOwner:
                def poll(self): return None
            with log.open("a") as output:
                output.write(prefix + str(capability) + "\n")
            self.assertEqual(GATE.wait_for_capability(LiveOwner(), log, "http://hub", 1), capability)

    def test_reconnect_receipt_vectors(self):
        vectors = json.loads((TICKET / "process-two-client-reconnect.json").read_text(encoding="utf-8"))
        for case in vectors["cases"]:
            with self.subTest(case=case["name"]):
                report = copy.deepcopy(vectors["report"])
                parent = report
                for field in case["path"][:-1]:
                    parent = parent[field]
                if case["path"]:
                    parent[case["path"][-1]] = case["value"]
                arguments = (report, report["hub"], report["serves"][0], "process-reconnect")
                if case["accepted"]:
                    receipt = GATE.verify_reconnect_report(*arguments)
                    self.assertEqual(receipt["steps"], {"a": "step-reconnected-a", "b": "step-offline-b"})
                    self.assertEqual(receipt["frontiers"], [4, 5, 5, 6])
                else:
                    with self.assertRaises((ValueError, KeyError, TypeError)):
                        GATE.verify_reconnect_report(*arguments)

    def test_launch_contract(self):
        provision, verify = GATE.commands("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-edit", TICKET, Path("opaque-capability"))
        self.assertEqual(provision[:4], ["repo", "./📜️script.ts", "dev", "hub"])
        self.assertEqual(verify[:4], ["repo", "run", "@semio-tech/framework-os-dev:two-human", "--"])
        self.assertEqual(provision[-2:], ["--packages", "stdio,gis,space,process"])
        self.assertEqual(verify[verify.index("--kinds") + 1], "3d.process")
        self.assertEqual(verify[verify.index("--journey") + 1], "edit")
        self.assertEqual(verify[verify.index("--admin-capability") + 1], "opaque-capability")
        witness = Path(verify[verify.index("--edit-witness-module") + 1])
        self.assertFalse(witness.is_absolute())
        self.assertEqual(GATE.ROOT / witness, GATE.WITNESS)
        self.assertNotIn("--users", verify)

    def test_hub_capacity_reservation_preserves_the_native_command(self):
        command = ["repo", "./📜️script.ts", "dev", "hub", "http://127.0.0.1:6030"]
        self.assertEqual(GATE.hub_command(command, None), command)
        self.assertEqual(GATE.hub_command(command, 2560),
                         ["repo", "capacity", "run", "--memory=2560", "--", *command])
        self.assertEqual(GATE.hub_command(command, None, source_cut="a" * 64), [*command, "--source-cut=" + "a" * 64])
        self.assertEqual(command[-1], "http://127.0.0.1:6030")
        with self.assertRaises(ValueError): GATE.hub_command(command, None, source_cut="a" * 63)

    def test_reconnect_launch_contract(self):
        _, verify = GATE.commands("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-reconnect",
                                  TICKET, Path("opaque-capability"), journey="reconnect")
        self.assertEqual(verify[verify.index("--journey") + 1], "reconnect")
        self.assertEqual(verify[verify.index("--kinds") + 1], "3d.process")


    def test_both_journeys_share_one_hub_and_have_separate_receipts(self):
        provision, browsers = GATE.plan("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-both",
                                        TICKET, Path("opaque-capability"), journey="both")
        self.assertEqual(provision[-2:], ["--packages", "stdio,gis,space,process"])
        self.assertEqual([row[0] for row in browsers], ["edit", "reconnect"])
        for journey, tag, output, verify in browsers:
            self.assertEqual(verify[verify.index("--journey") + 1], journey)
            self.assertEqual(verify[verify.index("--hub") + 1], provision[4])
            self.assertEqual(output / tag, TICKET / "process-both" / journey)


if __name__ == "__main__":
    unittest.main()
