"""🧪 Exercise continuation custody and verdict decisions without processes or network."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
from unittest.mock import Mock, patch

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("continuation", HERE / "hub-continuation.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class ContinuationTest(unittest.TestCase):
    def test_owner_configuration(self):
        g = module.GENERATED
        args = ["--run", "retained-attempt", str(g / "owner.log"), str(g / "owner.pid"), str(g / "owner.exit"), "Sun Dec  6 02:45:45 2026"]
        with patch.object(Path, "read_text", return_value="1234\n"):
            config = module.configuration(args)
            self.assertEqual(config[0], "retained-attempt")
            self.assertEqual(config[-1], 1234)
            self.assertEqual(module.configuration(["--run"])[-1], 78594)
            for index, value in [(1, "../escape"), (2, "/outside/log"), (5, "invalid")]:
                changed = args.copy()
                changed[index] = value
                with self.assertRaises(ValueError):
                    module.configuration(changed)

    def test_listener_must_be_single_owned_native_process(self):
        response = Mock(stdout=b"42\n")
        with patch.object(module.subprocess, "run", return_value=response), patch.object(module, "descendant", return_value=True), patch.object(module, "ps", return_value="birth"), patch.object(module, "process_executable", return_value=("/owned/os-hub", 7, 9)):
            self.assertEqual(module.listener_identity(1234), (42, "birth", "/owned/os-hub", 7, 9))
            response.stdout = b"42\n43\n"
            with self.assertRaises(ValueError): module.listener_identity(1234)
            response.stdout = b"42\n"
            with patch.object(module, "descendant", return_value=False):
                with self.assertRaises(ValueError): module.listener_identity(1234)

    def test_owner_loss_stops_attempt_group(self):
        process = Mock(pid=999999, returncode=None)
        process.poll.return_value = None
        with patch.object(module.subprocess, "Popen", return_value=process), patch.object(module.os, "killpg") as kill:
            with self.assertRaises(RuntimeError):
                module.execute(["unused"], {"TMPDIR": "unused"}, lambda _: False, 10)
            self.assertEqual(kill.call_count, 2)
            process.wait.assert_called_once()

    def test_prefix_custody(self):
        self.assertTrue(module.stable_prefix(b"owned", b"owned appended"))
        self.assertFalse(module.stable_prefix(b"owned", b"owNed appended"))
        self.assertFalse(module.stable_prefix(b"owned", b"own"))

    def test_verdict_cases(self):
        generation = "a" * 64
        base = [{"step": "en: " + step, "pass": True, "evidence": {}} for step in module.REQUIRED]
        base[3]["evidence"]["generationId"] = generation
        for case in json.loads((HERE / "hub-continuation-cases.json").read_text()):
            rows = copy.deepcopy(base)
            change = case["change"]
            if change == "missing": rows.pop()
            if change == "failed": rows[-1]["pass"] = False
            if change == "duplicate": rows.append(copy.deepcopy(rows[0]))
            if change == "generation": rows[3]["evidence"]["generationId"] = "b" * 64
            if change == "language": rows[0]["step"] = rows[0]["step"].replace("en:", "de:")
            with self.subTest(case=case["name"]):
                self.assertEqual(module.valid_verdict(rows, "en", generation), case["expected"])


if __name__ == "__main__": unittest.main()
