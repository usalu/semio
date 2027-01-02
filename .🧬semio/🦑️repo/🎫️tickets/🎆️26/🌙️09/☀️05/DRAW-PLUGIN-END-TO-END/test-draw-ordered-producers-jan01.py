from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
SPEC = spec_from_file_location("watch", TICKET / "watch-draw-release-candidate-dec30.py")
watch = module_from_spec(SPEC)
SPEC.loader.exec_module(watch)
CASES = json.loads((TICKET / "draw-ordered-producers.json").read_bytes())
RUN = "20270101T110001234Z-123-abc123"

class OrderedProducers(unittest.TestCase):
    def test_dependency_and_new_exact_frontend_receipt(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        for case in CASES:
            with self.subTest(case=case["name"]), TemporaryDirectory(dir=generated) as scratch:
                workspace = Path(scratch)
                policy = workspace / "policy.json"
                original = {"nativeProducer": {"id": watch.DESCRIBE, "command": watch.PRODUCERS[0][1]}, "viteProducer": {"id": watch.FRONTEND, "command": watch.PRODUCERS[1][1]}, "native": [], "vite": []}
                policy.write_text(json.dumps(original))
                native = {"id": watch.DESCRIBE, "command": watch.PRODUCERS[0][1], "state": "running" if case["native"] == "running" else "finished", "exitCode": 1 if case["native"] == "failed" else 0}
                frontend = {"id": RUN, "command": watch.PRODUCERS[1][1] if case["child"] != "wrong-command" else "repo test", "state": "finished", "exitCode": 1 if case["child"] == "failed" else 0}
                records = lambda run_id: native if run_id == watch.DESCRIBE else frontend
                checked = []
                def native_check(*args):
                    checked.append(True)
                    return {"core": "changed" if case["update"] == "changed" and len(checked) > 1 else "same"}
                def launch(*args):
                    if case["update"] == "changed-policy": policy.write_text(json.dumps({**original, "native": ["other"]}))
                    return RUN
                with (patch.object(watch, "producer_record", side_effect=records),
                      patch.object(watch, "verify_native_publication", side_effect=native_check),
                      patch.object(watch, "verify_frontend_publication") as verify_frontend,
                      patch.object(watch, "launch_frontend", side_effect=launch) as started):
                    if case["valid"]:
                        self.assertEqual(watch.ordered_frontend(workspace, policy), RUN)
                        self.assertEqual(json.loads(policy.read_text())["viteProducer"]["id"], RUN)
                        started.assert_called_once_with(workspace)
                        verify_frontend.assert_called_once()
                    else:
                        with self.assertRaises(ValueError): watch.ordered_frontend(workspace, policy)
                        self.assertEqual(json.loads(policy.read_text())["viteProducer"]["id"], watch.FRONTEND)
                        if case["native"] != "success": started.assert_not_called()

    def test_official_child_command_and_run_identity(self):
        lines = ["Run " + RUN + ": output and log are kept on this machine in /cache", "progress"]
        class Child:
            stdout = iter(line + "\n" for line in lines)
            def wait(self): return 0
        with patch.object(watch.subprocess, "Popen", return_value=Child()) as spawn:
            self.assertEqual(watch.launch_frontend(Path("/workspace")), RUN)
        self.assertEqual(spawn.call_args.args[0], ["repo", "capacity", "run", "--memory=1152", "--", "repo", "./📜️script.ts", "dev", "browser-build", "draw", "release"])

    def test_child_requires_its_run_header_and_success(self):
        class Child:
            def __init__(self, lines, status):
                self.stdout = iter(lines)
                self.status = status
            def wait(self): return self.status
        for lines, status in ((["progress\n"], 0), (["Run " + RUN + ": output and log are kept on this machine in /cache\n"], 1)):
            with self.subTest(status=status), patch.object(watch.subprocess, "Popen", return_value=Child(lines, status)):
                with self.assertRaises(ValueError):
                    watch.launch_frontend(Path("/workspace"))

if __name__ == "__main__": unittest.main()
