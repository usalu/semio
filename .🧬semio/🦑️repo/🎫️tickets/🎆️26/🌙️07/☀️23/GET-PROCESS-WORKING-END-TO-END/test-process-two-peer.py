"""🧪 Exercise the Process two-peer receipt gate with the portable vectors (the independent Ajv/oracle runner is test-process-two-peer.mjs)."""

import copy
import hashlib
import tempfile
from unittest.mock import patch
import importlib.util
import json
import subprocess
import sys
from pathlib import Path
import unittest

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("process_two_peer", TICKET / "run-process-two-peer.py")
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)
VECTORS = json.loads((TICKET / "process-two-peer-receipts.json").read_text(encoding="utf-8"))
REFUSED = (ValueError, KeyError, TypeError)


def mutated(group, case):
    report = copy.deepcopy(VECTORS[group]["report"])
    for edit in [{"path": case["path"], "value": case["value"]}, *case.get("also", [])]:
        if not edit["path"]:
            continue
        parent = report
        for field in edit["path"][:-1]:
            parent = parent[field]
        parent[edit["path"][-1]] = edit["value"]
    return report


class ProcessTwoPeerTest(unittest.TestCase):
    def run_group(self, group, verify):
        for case in VECTORS[group]["cases"]:
            with self.subTest(case=case["name"]):
                report = mutated(group, case)
                arguments = (report, report["hub"], report["serves"][0], report["tag"], case.get("locale", VECTORS[group].get("locale", "de" if group == "concurrent" else "en")))
                if case["accepted"]:
                    verify(*arguments)
                else:
                    with self.assertRaises(REFUSED):
                        verify(*arguments)

    def test_concurrent_receipt_vectors(self):
        self.run_group("concurrent", GATE.verify_concurrent_report)
        receipt = GATE.verify_concurrent_report(mutated("concurrent", VECTORS["concurrent"]["cases"][0]), "http://127.0.0.1:6030", "http://127.0.0.1:6031", "concurrent-de", "de")
        self.assertEqual((receipt["frontiers"], receipt["steps"]), ([4, 6], ["step-seed", "step-a", "step-b"]))

    def test_cross_undo_receipt_vectors(self):
        self.run_group("crossUndo", GATE.verify_cross_undo_report)

    def test_the_matrix_covers_every_journey_in_both_locales_once(self):
        runs = GATE.plan("http://hub", "http://serve", Path("out"), Path("cap"), journeys=list(GATE.JOURNEYS), locales=GATE.LOCALES)
        self.assertEqual([(journey, locale) for journey, locale, _, _ in runs], [(j, l) for j in ("edit", "cross-undo", "concurrent", "reconnect") for l in ("en", "de")])
        self.assertEqual(len({tag for _, _, tag, _ in runs}), len(runs))
        for journey, locale, tag, command in runs:
            self.assertEqual(command[command.index("--locale") + 1], locale)
            self.assertEqual(command[command.index("--journey") + 1], journey)
            self.assertEqual("--edit-witness-module" in command, GATE.JOURNEYS[journey]["witness"] is not None)

    def test_owned_hub_preflight_pins_an_exact_source_cut(self):
        digest = "a" * 64
        script = str(TICKET / "run-process-two-peer.py")
        def preflight(*args):
            return subprocess.run([sys.executable, "-B", script, "--preflight-only", "--journeys", "cross-undo", "--locales", "en,de", *args], capture_output=True, text=True)
        plan = preflight("--source-cut", digest, "--hub-memory-megabytes", "2048")
        self.assertEqual(plan.returncode, 0, plan.stderr)
        result = json.loads(plan.stdout)
        self.assertEqual(result["expectedSourceCut"], digest)
        self.assertEqual(result["hub"][:5], ["repo", "capacity", "run", "--memory=2048", "--"])
        self.assertEqual(result["hub"][-1], "--source-cut=" + digest)
        equals_form = preflight("--source-cut=" + digest)
        self.assertEqual(equals_form.returncode, 0, equals_form.stderr)
        self.assertEqual(json.loads(equals_form.stdout)["hub"][-1], "--source-cut=" + digest)
        self.assertEqual([row[row.index("--locale") + 1] for row in result["browsers"]], ["en", "de"])
        for bad in ("", "a" * 63, "a" * 65, "A" * 64, "g" * 64):
            self.assertNotEqual(preflight("--source-cut", bad).returncode, 0)
        self.assertNotEqual(preflight("--source-cut", digest, "--hub", "http://hub", "--serve", "http://serve", "--admin-capability", "cap").returncode, 0)
        default = preflight()
        self.assertEqual(default.returncode, 0, default.stderr)
        self.assertFalse(any(value.startswith("--source-cut") for value in json.loads(default.stdout)["hub"]))

    def test_capture_source_cut_preflight_is_owned_and_unpinned(self):
        script = str(TICKET / "run-process-two-peer.py")
        def preflight(*args):
            return subprocess.run([sys.executable, "-B", script, "--preflight-only", "--journeys", "edit", "--locales", "en", *args], capture_output=True, text=True)
        result = preflight("--capture-source-cut", "--hub-memory-megabytes", "2048")
        self.assertEqual(result.returncode, 0, result.stderr)
        row = json.loads(result.stdout)
        self.assertEqual(row["hub"][-1], "--source-cut")
        self.assertTrue(row["captureSourceCut"])
        self.assertNotIn("expectedSourceCut", row)
        self.assertNotEqual(preflight("--capture-source-cut", "--source-cut", "a" * 64).returncode, 0)
        self.assertNotEqual(preflight("--capture-source-cut", "--hub", "http://hub", "--serve", "http://serve", "--admin-capability", "cap").returncode, 0)

    def test_capture_main_binds_real_wait_and_catalog_to_each_receipt(self):
        digest, generation = "a" * 64, "b" * 64
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder)
            cap = root / "admin.json"
            cap.write_text("{}")
            target = root / "trusted-catalog" / "generations" / generation
            target.mkdir(parents=True)
            bundle = {"profiles": [{"id": "profile", "generationId": generation, "openTargets": [{"package": {"pluginId": "process"}, "target": {"artifactKind": "3d.process", "role": "editor", "surfaceId": "surface"}}]}], "packages": [{"pluginId": "process", "packageId": "semio:process", "component": {"sha256": "component"}}]}
            data = json.dumps(bundle).encode()
            (target / "trusted-catalog.json").write_bytes(data)
            pointer = {"generationId": generation, "bundleSha256": hashlib.sha256(data).hexdigest(), "profileId": "profile", "sourceCutDigest": digest}
            (root / "trusted-catalog" / "current.json").write_text(json.dumps(pointer))
            session = {"version": 1, "directory": str(root), "runId": "d" * 32, "origin": "http://hub", "profileId": "developer", "catalogProfileId": "profile", "sourceDigest": digest}
            commands = []
            class Owner:
                def __init__(self, command, **options):
                    commands.append(command)
                    options["stdout"].write(("[dev-local-hub] retained session " + json.dumps(session) + "\n[dev-local-hub] ready at http://hub; admin capability in " + str(cap) + "\n").encode())
                    options["stdout"].flush()
                    self.returncode = None
                def poll(self): return self.returncode
                def terminate(self): self.returncode = 0
                def wait(self, timeout=None): return self.returncode
            def browser(command, *_options):
                output = Path(command[command.index("--out") + 1]) / command[command.index("--tag") + 1]
                output.mkdir(parents=True)
                (output / "report.json").write_text("{}")
            with patch.object(GATE, "TICKET", root), patch.object(GATE.BASE, "endpoints", return_value=("http://hub", "http://serve")), \
                    patch.object(GATE.subprocess, "Popen", Owner), patch.object(GATE.BASE, "run_repo_child", browser), \
                    patch.object(GATE, "verifier", return_value=lambda *_args: {"artifactId": "artifact"}), \
                    patch.object(GATE.signal, "signal"), patch.object(sys, "argv", ["runner", "--capture-source-cut", "--tag", "trial", "--journeys", "edit", "--locales", "en", "--hub-budget-seconds", "2"]):
                GATE.main()
            self.assertEqual(commands[0][-1], "--source-cut")
            status = json.loads((root / "🗑️generated" / "trial" / "status.json").read_text())
            self.assertEqual(status["status"], 0)
            self.assertNotIn("localConformanceEvidence", status)
            self.assertEqual(status["sourceCutDigest"], digest)
            receipt, = status["receipts"]
            self.assertEqual(receipt["retainedSession"], session)
            self.assertEqual(receipt["publication"]["pointer"], pointer)
            self.assertNotIn("expectedSourceCut", receipt)
            self.assertEqual(json.loads((root / "🗑️generated" / "trial" / "edit-en" / "verified.json").read_text()), receipt)

    def test_complete_owned_run_emits_local_evidence_only_after_all_verified_cases(self):
        digest, generation = "a" * 64, "b" * 64
        session = {"sourceDigest": digest, "runId": "c" * 32, "profileId": "developer", "catalogProfileId": "release"}
        pointer = {"sourceCutDigest": digest, "profileId": "release", "generationId": generation, "bundleSha256": "d" * 64}
        publication = {"pointer": pointer, "generation": generation, "bundleSha256": "d" * 64, "processComponentSha256": "e" * 64}
        with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder)
            class Owner:
                def __init__(self, *_args, **_kwargs): self.returncode = None
                def poll(self): return self.returncode
                def terminate(self): self.returncode = 0
                def wait(self, timeout=None): return self.returncode
            def ready(*_args, **kwargs):
                kwargs["retained_out"].update(session)
                return root / "admin.json"
            def browser(command, *_options):
                output = Path(command[command.index("--out") + 1]) / command[command.index("--tag") + 1]
                output.mkdir(parents=True)
                (output / "report.json").write_bytes(b"{}")
            with patch.object(GATE, "TICKET", root), patch.object(GATE.BASE, "endpoints", return_value=("http://hub", "http://serve")), \
                    patch.object(GATE.BASE, "wait_for_capability", side_effect=ready), patch.object(GATE.BASE, "trusted_publication", return_value=publication), \
                    patch.object(GATE.subprocess, "Popen", Owner), patch.object(GATE.BASE, "run_repo_child", browser), \
                    patch.object(GATE, "verifier", return_value=lambda *_args: {"artifactId": "artifact"}), \
                    patch.object(GATE.signal, "signal"), patch.object(sys, "argv", ["runner", "--capture-source-cut", "--tag", "full"]):
                GATE.main()
            status = json.loads((root / "🗑️generated" / "full" / "status.json").read_text())
            record = status["localConformanceEvidence"]
            self.assertEqual(record["authentication"], "none-local")
            self.assertEqual(record["evidence"]["sourceDigest"], digest)
            self.assertEqual(record["evidence"]["profileId"], "release")
            self.assertEqual(len(record["evidence"]["cases"]), 8)
            self.assertTrue(all(case["reportSha256"] == hashlib.sha256(b"{}").hexdigest() for case in record["evidence"]["cases"]))
            with patch.object(GATE, "TICKET", root), patch.object(GATE.BASE, "endpoints", return_value=("http://hub", "http://serve")), \
                    patch.object(GATE.BASE, "wait_for_capability", side_effect=ready), patch.object(GATE.BASE, "trusted_publication", return_value=publication), \
                    patch.object(GATE.subprocess, "Popen", Owner), patch.object(GATE.BASE, "run_repo_child", browser), \
                    patch.object(GATE, "verifier", return_value=lambda *_args: {"artifactId": "artifact"}), \
                    patch.object(GATE.BASE, "stop_repo_child", side_effect=RuntimeError("forced cleanup")), \
                    patch.object(GATE.signal, "signal"), patch.object(sys, "argv", ["runner", "--capture-source-cut", "--tag", "cleanup"]):
                with self.assertRaisesRegex(RuntimeError, "forced cleanup"):
                    GATE.main()
            cleanup = json.loads((root / "🗑️generated" / "cleanup" / "status.json").read_text())
            self.assertEqual(cleanup["phase"], "cleanup")
            self.assertEqual(cleanup["status"], 1)
            self.assertEqual(len(cleanup["receipts"]), 8)
            self.assertNotIn("localConformanceEvidence", cleanup)
            def reject(*_args): raise ValueError("bad browser receipt")
            with patch.object(GATE, "TICKET", root), patch.object(GATE.BASE, "endpoints", return_value=("http://hub", "http://serve")), \
                    patch.object(GATE.BASE, "wait_for_capability", side_effect=ready), patch.object(GATE.BASE, "trusted_publication", return_value=publication), \
                    patch.object(GATE.subprocess, "Popen", Owner), patch.object(GATE.BASE, "run_repo_child", browser), \
                    patch.object(GATE, "verifier", return_value=reject), patch.object(GATE.signal, "signal"), \
                    patch.object(sys, "argv", ["runner", "--capture-source-cut", "--tag", "failed"]):
                with self.assertRaises(ValueError): GATE.main()
            failed = json.loads((root / "🗑️generated" / "failed" / "status.json").read_text())
            self.assertNotEqual(failed["status"], 0)
            self.assertNotIn("localConformanceEvidence", failed)

    def test_source_door_routes_only_the_outer_repo_commands(self):
        runtime = str(Path(sys.executable).resolve())
        provision, browser = GATE.BASE.commands("http://hub", "http://serve", "edit-en", TICKET, TICKET / "cap.json")
        hub = GATE.BASE.hub_command(provision, 2048, capture_source_cut=True)
        launch = GATE.repo_command(hub, runtime)
        self.assertEqual(launch[:3], [runtime, str(GATE.REPO_DOOR), "repo"])
        self.assertEqual(launch[3:7], ["capacity", "run", "--memory=2048", "--"])
        self.assertEqual(launch[7:], [runtime, *provision[1:], "--source-cut"])
        self.assertEqual(GATE.repo_command(browser, runtime), [runtime, str(GATE.REPO_DOOR), *browser])
        self.assertEqual(GATE.repo_command(hub, None), hub)

    def test_selection_refuses_unknown_and_duplicate_names(self):
        self.assertEqual(GATE.selection("edit,concurrent", GATE.JOURNEYS, "journey"), ["edit", "concurrent"])
        for bad in ("nope", "edit,edit"):
            with self.assertRaises(ValueError):
                GATE.selection(bad, GATE.JOURNEYS, "journey")


if __name__ == "__main__":
    unittest.main()
