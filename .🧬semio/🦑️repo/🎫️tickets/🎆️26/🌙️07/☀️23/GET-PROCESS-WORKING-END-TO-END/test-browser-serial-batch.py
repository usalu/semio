"""🧪 Exercise serial batch admission, selection, reports and cancellation without browsers."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import signal
import tempfile
from unittest.mock import patch

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
spec = importlib.util.spec_from_file_location("batch", ticket / "browser-serial-batch.py")
batch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(batch)
process = "a" * 64 + " " + "b" * 64
robotic = "c" * 64 + " " + "d" * 64
env = {"SEMIO_HOST_CAPACITY_GRANT": "grant", "SEMIO_HOST_CAPACITY_PLAN": json.dumps({"id": "grant", "memoryMegabytes": 2600}), "SEMIO_HOST_CAPACITY_DIRECTORY": "/mock/ledger", "SEMIO_SCHEDULER_DIRECTORY": "/mock/outer-scheduler", "EXPECTED_PROCESS_IDENTITY": process, "EXPECTED_ROBOTIC_IDENTITY": robotic}
assert len(batch.selection("light", [])) == 10 and len(batch.selection("heavy", [])) == 16
assert batch.selection("heavy", ["machines-closed-glb", "reconnect"]) == [("machines-closed-glb", 9540), ("reconnect", 9543)]
assert batch.scenario("reconnect") == "process-actions-reconnect.json"
with patch.dict(os.environ, {"PROCESS_BROWSER_HISTORY_REFERENCE": "1"}):
    assert len(batch.selection("heavy", [])) == 17
    assert batch.selection("heavy", ["history-reference"]) == [("history-reference", 9533)]
    assert batch.scenario("history-reference") == "process-actions-history-reference.json"

capability_scenario = "🗑️generated/acceptance-scenario-inputs/history-capability.json"
with patch.dict(os.environ, {"PROCESS_BROWSER_HISTORY_REFERENCE": "1", "PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO": capability_scenario}):
    assert len(batch.selection("heavy", [])) == 18
    assert batch.selection("heavy", ["history-capability"]) == [("history-capability", 9533)]
    assert batch.scenario("history-capability") == capability_scenario

assert batch.selection("heavy", ["edited-roundtrip"]) == [("edited-roundtrip", 9545)]
assert batch.scenario("edited-roundtrip") == "process-actions-edited-roundtrip.json"
assert batch.selection("heavy", ["viewer-copy"]) == [("viewer-copy", 9546)]
assert batch.scenario("viewer-copy") == "process-actions-viewer-copy.json"
assert [name for name, _ in batch.selection("heavy", ["machines-all", "viewer-copy", "edited-roundtrip"])] == ["viewer-copy", "edited-roundtrip", "machines-all"]
assert batch.selection("light", ["tutorial-recording"]) == [("tutorial-recording", 9544)]
assert batch.scenario("tutorial-recording") == "process-actions-tutorial-recording.json"
assert batch.selection("light", ["locale", "responsive"]) == [("responsive", 9541), ("locale", 9542)]
assert [name for name, _ in batch.selection("light", ["viewer", "panels"])] == ["panels", "viewer"]
for stage, requested in (("light", ["panels", "panels"]), ("light", ["unknown"]), ("heavy", ["panels"]), ("wrong", [])):
    try:
        batch.selection(stage, requested)
        raise AssertionError("invalid selection accepted")
    except ValueError:
        pass

with tempfile.TemporaryDirectory(dir=generated) as folder:
    batch.GENERATED = Path(folder)
    calls = []
    cancel = [False]

    class FakeProcess:
        def __init__(self, _command, *, cwd, env, **_kwargs):
            calls.append(env)
            self.env = env
            self.signals = []
            assert cwd == ticket
            assert env["SEMIO_HOST_CAPACITY_GRANT"] == "grant"
            assert env["SEMIO_HOST_CAPACITY_DIRECTORY"] == "/mock/ledger"
            assert env["SEMIO_SCHEDULER_DIRECTORY"] != "/mock/outer-scheduler"

        def poll(self): return None
        def send_signal(self, sig): self.signals.append(sig)
        def wait(self):
            if cancel[0]:
                os.kill(os.getpid(), signal.SIGTERM)
                assert self.signals == [signal.SIGTERM]
                return 143
            tag = self.env["TAG"]
            scenario_path = Path(self.env["SCENARIO"])
            source = batch.GENERATED / scenario_path.relative_to("🗑️generated") if scenario_path.parts[0] == "🗑️generated" else ticket / scenario_path
            definition = source.read_bytes().rstrip(b"\n")
            steps = json.loads(definition)
            report = {"consoleErrors": [], "run": {"tag": tag, "scenario": self.env["SCENARIO"], "scenarioSha256": hashlib.sha256(definition).hexdigest(), "passed": True, "expectedSteps": len(steps), "ranSteps": len(steps), "failures": [], "hubReceipt": {"wasmSha256": "a" * 64, "provenanceSha256": "b" * 64}, "roboticReceipt": {"wasmSha256": "c" * 64, "provenanceSha256": "d" * 64}}}
            preload = self.env["PRELOAD_FILE"]
            default = b'() => { window.__ctx = []; for (const t of ["webglcontextlost","webglcontextrestored","webglcontextcreationerror"]) document.addEventListener(t, e => window.__ctx.push([t, Math.round(performance.now())]), true); }'
            report["run"]["preloadSha256"] = hashlib.sha256((ticket / preload).read_bytes().rstrip(b"\n") if preload else default).hexdigest()
            if tag.endswith("steps"): report["run"]["roboticReceipt"]["wasmSha256"] = "e" * 64
            (batch.GENERATED / f"{tag}-report.json").write_text(json.dumps(report))
            (batch.GENERATED / f"{tag}.status").write_text("1\n" if tag.endswith("panels") else "0\n")
            return 1 if tag.endswith("panels") else 0

    with patch.dict(os.environ, env, clear=True), patch.object(batch.subprocess, "Popen", FakeProcess):
        assert batch.main(["mock", "light", "viewer", "steps", "panels"]) == 1
        assert [row["TAG"] for row in calls] == ["mock-panels", "mock-steps", "mock-viewer"]
        assert len({row["SEMIO_SCHEDULER_DIRECTORY"] for row in calls}) == 3
        assert all(row["BROWSER_MEMORY"] == "1800" and row["PRELOAD_FILE"] == "actions-preload.js" for row in calls)
        state = json.loads((batch.GENERATED / "mock-light-batch.json").read_text())
        assert state["cases"]["panels"]["status"] == "failed" and state["cases"]["steps"]["status"] == "failed" and state["cases"]["viewer"]["status"] == "passed"
        path = batch.GENERATED / "mock-viewer-report.json"
        original = json.loads(path.read_text())
        original["run"]["preloadSha256"] = "0" * 64
        path.write_text(json.dumps(original))
        assert not batch.verify("mock-viewer", "viewer", process, robotic)
        definition = (ticket / "process-actions-reconnect.json").read_bytes().rstrip(b"\n")
        count = len(json.loads(definition))
        report = {"consoleErrors": [], "run": {"tag": "reconnect", "scenario": "process-actions-reconnect.json", "scenarioSha256": hashlib.sha256(definition).hexdigest(), "preloadSha256": hashlib.sha256((ticket / "actions-preload.js").read_bytes().rstrip(b"\n")).hexdigest(), "reconnectPreloadSha256": hashlib.sha256((ticket / "reconnect-preload.js").read_bytes()).hexdigest(), "passed": True, "expectedSteps": count, "ranSteps": count, "failures": [], "hubReceipt": {"wasmSha256": "a" * 64, "provenanceSha256": "b" * 64}, "roboticReceipt": {"wasmSha256": "c" * 64, "provenanceSha256": "d" * 64}}}
        (batch.GENERATED / "reconnect-report.json").write_text(json.dumps(report))
        assert batch.verify("reconnect", "reconnect", process, robotic)
        report["run"]["reconnectPreloadSha256"] = "0" * 64
        (batch.GENERATED / "reconnect-report.json").write_text(json.dumps(report))
        assert not batch.verify("reconnect", "reconnect", process, robotic)
        cancel[0] = True
        assert batch.main(["cancel", "heavy", "world", "role-cycle"]) == 143
        state = json.loads((batch.GENERATED / "cancel-heavy-batch.json").read_text())
        assert state["cases"]["world"]["status"] == "cancelled" and state["cases"]["role-cycle"]["status"] == "pending"
        assert calls[-1]["BROWSER_MEMORY"] == "2600"
        try:
            batch.main(["mock", "light", "panels"])
            raise AssertionError("reused tag accepted")
        except ValueError:
            pass
    calls.clear()
    cancel[0] = False
    staged = batch.GENERATED / Path(capability_scenario).relative_to("🗑️generated")
    staged.parent.mkdir()
    staged.write_text('[{"name":"capability"}]')
    with patch.dict(os.environ, env | {"PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO": capability_scenario}, clear=True), patch.object(batch.subprocess, "Popen", FakeProcess), patch.object(batch, "verify", return_value=True) as verify:
        assert batch.main(["acceptance", "light", "history"]) == 0
        assert batch.main(["acceptance", "heavy", "history-capability"]) == 0
        assert [row["TAG"] for row in calls] == ["acceptance-history", "acceptance-history-capability"]
        assert calls[-1]["SCENARIO"] == capability_scenario and verify.call_count == 2

    calls.clear()
    with patch.dict(os.environ, env | {"BROWSER_PREVIEW_PID": "123"}, clear=True), patch.object(batch.subprocess, "Popen", FakeProcess), patch.object(batch, "wait_for_preview", side_effect=[None, TimeoutError("preview deadline")]) as ready:
        assert batch.main(["preview", "light", "panels", "viewer"]) == 1
        state = json.loads((batch.GENERATED / "preview-light-batch.json").read_text())
        assert ready.call_count == 2 and len(calls) == 1
        assert state["cases"]["panels"]["status"] == "failed"
        assert state["cases"]["viewer"]["status"] == "failed" and "deadline" in state["cases"]["viewer"]["error"]
    with patch.object(batch.os, "kill"), patch.object(batch.time, "monotonic", side_effect=[0, 0, 0, 0, 1]), patch.object(batch.time, "sleep"), patch.object(batch.urllib.request, "urlopen", side_effect=[OSError("down"), OSError("down")]) as probe:
        try:
            batch.wait_for_preview(123, "http://127.0.0.1:6022/", 1, lambda: False)
            raise AssertionError("deadline accepted")
        except TimeoutError:
            assert probe.call_count == 2
    with patch.object(batch.os, "kill", side_effect=ProcessLookupError), patch.object(batch.urllib.request, "urlopen") as probe:
        try:
            batch.wait_for_preview(123, "http://127.0.0.1:6022/", 1, lambda: False)
            raise AssertionError("dead supervisor accepted")
        except ProcessLookupError:
            assert probe.call_count == 0
    class Ready:
        status = 200
        def __enter__(self): return self
        def __exit__(self, *_args): pass
    with patch.object(batch.os, "kill"), patch.object(batch.time, "monotonic", side_effect=[0, 0, 0, 0]), patch.object(batch.time, "sleep"), patch.object(batch.urllib.request, "urlopen", side_effect=[OSError("down"), Ready()]) as probe:
        batch.wait_for_preview(123, "http://127.0.0.1:6022/", 5, lambda: False)
        assert probe.call_count == 2
    with patch.object(batch.os, "kill") as alive:
        try:
            batch.wait_for_preview(123, "http://127.0.0.1:6022/", 1, lambda: True)
            raise AssertionError("cancelled wait accepted")
        except InterruptedError:
            assert alive.call_count == 0
print("batch selection, fresh claims, serial continuation, grant/scheduler propagation and cancellation passed")
