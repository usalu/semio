"""🧪 Exercise every operational handoff boundary using fake observations and actions."""
import copy
from hashlib import sha256
import importlib.util
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import MagicMock, mock_open, patch

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("runner", HERE / "operational-handoff.py")
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class Port:
    def __init__(self):
        self.clock = 0
        self.stages = ["running", "reused"]
        self.calls = []
        self.alive = True
        self.drain = True
        old = {key: "1" * 64 for key in runner.decision.IDS}
        current = dict(old, sourcing="2" * 64)
        support = "4" * 64
        receipt = {key: sha256((support + value).encode()).hexdigest() for key, value in current.items()}
        self.evidence = {"exit": "0\n", "marker_lines": [runner.decision.MARKER], "lease": runner.decision.LEASE, "birth": runner.decision.BIRTH, "child_verified": True, "baseline": old, "current": current, "receipt": receipt, "support": support}
        self.observations = []
    def now(self): return self.clock
    def wait(self, seconds): self.clock += seconds
    def preparation(self): return self.stages.pop(0) if len(self.stages) > 1 else self.stages[0]
    def observe(self): return self.observations.pop(0) if self.observations else copy.deepcopy(self.evidence)
    def identities(self): return self.alive
    def terminate(self): self.calls.append("terminate")
    def drained(self): return self.drain
    def launch(self): self.calls.append("launch")


class HandoffTest(unittest.TestCase):
    def test_preparation_binding_and_refusals(self):
        prefix = runner.GENERATED / "fixture"
        port = runner.SystemPort(prefix)
        files = {str(prefix.with_suffix(".launch.json")): '{"supervisor":123,"root":321}', str(prefix.with_suffix(".pid")): "123\n", str(prefix.with_suffix(".root.pid")): "321\n"}
        rows = {123:{"birth":"birth 1", "parent":1, "command":f"python {HERE}/serve-sourcing-current-broker.py {prefix}"}, 321:{"birth":"birth 2", "parent":123, "command":"bun ./📜️script.ts dev playground sourcing react prototype"}}
        def read(path, *args, **kwargs):
            if str(path) not in files: raise FileNotFoundError
            return files[str(path)]
        with patch.object(Path, "read_text", read), patch.object(Path, "is_symlink", return_value=False), patch.object(Path, "exists", lambda path: str(path) in files), patch.object(Path, "open", mock_open(read_data=runner.decision.MARKER + "\n")), patch.object(port, "processes", return_value=rows):
            self.assertEqual(port.preparation(), "running")
            rows[321]["birth"] = "different"
            self.assertEqual(port.preparation(), "refused")
            rows[321]["birth"] = "birth 2"
            files[str(prefix.with_suffix(".root.pid"))] = "322\n"
            self.assertEqual(port.preparation(), "refused")
            files[str(prefix.with_suffix(".root.pid"))] = "321\n"
            files[str(prefix.with_suffix(".exit"))] = "1\n"
            self.assertEqual(port.preparation(), "refused")
            files[str(prefix.with_suffix(".exit"))] = "0\n"
            self.assertEqual(port.preparation(), "reused")
            with patch.object(Path, "open", mock_open(read_data="other reuse\n")):
                self.assertEqual(port.preparation(), "refused")

    def test_listener_census(self):
        port = runner.SystemPort()
        with patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=0, stdout="63030\n", stderr="")):
            self.assertEqual(port.listeners(), {63030})
        with patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=1, stdout="", stderr="")):
            self.assertEqual(port.listeners(), set())
        with patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=0, stdout="p63030\n", stderr="")):
            with self.assertRaises(RuntimeError): port.listeners()

    def test_failed_artifact_observation(self):
        port = runner.SystemPort()
        with patch.object(port, "preparation", return_value="reused"), patch.object(port, "identities", return_value=True):
            with patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=1, stdout="")):
                self.assertIsNone(port.observe())
            with patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=0, stdout='{"verified":true,"fresh":false}\n')):
                self.assertIsNone(port.observe())

    def test_broker_captures_unpinned_child(self):
        broker_spec = importlib.util.spec_from_file_location("broker", HERE / "serve-sourcing-current-broker.py")
        broker = importlib.util.module_from_spec(broker_spec)
        broker_spec.loader.exec_module(broker)
        child = MagicMock(pid=321)
        child.wait.return_value = 0
        with patch.object(Path, "open", mock_open()) as opened, patch.object(broker.subprocess, "Popen", return_value=child) as popen, patch.object(broker.os, "fsync"), patch.object(broker.os, "getpid", return_value=123):
            self.assertEqual(broker.main(["/generated/h-case"]), 0)
            command = popen.call_args.args[0]
            self.assertEqual(command, ["repo", "./📜️script.ts", "dev", "playground", "sourcing", "react", "prototype"])
            self.assertEqual(opened.call_count, 2)

    def test_exact_system_identity(self):
        rows = {81747: {"parent":35254,"birth":"Sat Dec 5 15:50:31 2026","command":"📜️script.ts sourcing prototype"}, 35254:{"parent":34595}, 34595:{"parent":34590}, 34590:{"parent":1}, 63030:{"parent":81747,"birth":"Sat Dec 5 19:08:12 2026","command":"vite"}}
        port = runner.SystemPort()
        with patch.object(runner.LEASE_PATH.__class__, "read_text", return_value=__import__("json").dumps(runner.decision.LEASE)), patch.object(port, "processes", return_value=rows), patch.object(port, "listeners", return_value={63030}):
            self.assertTrue(port.identities())
            rows[63030]["birth"] = "different"
            self.assertFalse(port.identities())
            rows[63030]["birth"] = "Sat Dec 5 19:08:12 2026"
            rows[35254]["parent"] = 1
            self.assertFalse(port.identities())
            rows[35254]["parent"] = 34595
            with patch.object(port, "listeners", return_value={123}): self.assertFalse(port.identities())

    def test_success_and_drain(self):
        port = Port()
        self.assertEqual(runner.orchestration(port), "launched")
        self.assertEqual(port.calls, ["terminate", "launch"])
        port = Port(); port.drain = False
        self.assertEqual(runner.orchestration(port, drain_timeout=2), "drain-exhausted")
        self.assertEqual(port.calls, ["terminate"])

    def test_refusals(self):
        for condition, expected in [("wrong_stage", "preparation-refused"), ("unobserved", "preparation-unobserved"), ("timeout", "preparation-timeout"), ("missing", "observation-refused"), ("wrong_marker", "observation-refused"), ("birth", "observation-refused"), ("stale", "observation-refused"), ("changed", "observation-changed"), ("identity", "identity-refused")]:
            with self.subTest(condition=condition):
                port = Port()
                if condition == "wrong_stage": port.stages = ["failed"]
                if condition == "unobserved": port.stages = ["reused"]
                if condition == "timeout": port.stages = ["running"]
                if condition == "missing": port.observations = [None]
                if condition == "wrong_marker": port.evidence["marker_lines"] = ["other"]
                if condition == "birth": port.evidence["birth"] = "different"
                if condition == "stale": port.evidence["current"]["sourcing"] = port.evidence["baseline"]["sourcing"]
                if condition == "changed": port.observations = [copy.deepcopy(port.evidence), None]
                if condition == "identity": port.alive = False
                self.assertEqual(runner.orchestration(port, timeout=4), expected)
                self.assertEqual(port.calls, [])


if __name__ == "__main__": unittest.main()
