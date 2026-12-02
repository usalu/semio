"""🧪 Verify rollout validation errors and exact authored-scale coverage."""
import contextlib
import io
import json
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("🧰️rollout-status.py")
FIXTURE = json.loads(Path(__file__).with_name("🧫️rollout-status.json").read_text(encoding="utf-8"))
CASES = FIXTURE["cases"]


class RolloutValidationTest(unittest.TestCase):
    def run_status(self, result, case, flag, selected="goofy"):
        manifest = {"categories": [{"id": "humans", "folder": "humans"}], "entries": [{"category": "humans", "id": "example"}]}
        authored = {"status": "authored"}
        asset = {"representations": {"50": authored, "500": {"status": "unavailable"}}, "volumes": {"50": authored, "500": authored}}
        rendition = {"representations": dict.fromkeys(case["drawings"], {}), "volumes": dict.fromkeys(case["volumes"], {})}
        documents = {
            ("🗂️catalog", "🔣️.json"): manifest,
            ("example", "🔣️.json"): {"asset": asset},
            ("goofy", "🔣️.json"): {"rendition": rendition},
            (SCRIPT.parent.name, "🗂️queue.json"): {"chunks": [{"id": "01-humans", "assets": case["queue"]}]},
        }

        def read_text(path, **_):
            return json.dumps(documents[tuple(path.parts[-2:])])

        def is_file(path):
            if path.name == "🔣️.json" and path.parent.parent.name == "🎭️styles":
                return path.parent.name == "goofy"
            if path.name == "done":
                return "done" in case["reviews"]
            if path.parent.name == "🧾️goofy":
                return "report" in case["reviews"]
            return True

        output = io.StringIO()
        style_args = [] if selected is None else ["--style", selected]
        with (
            patch.object(sys, "argv", [str(SCRIPT), *style_args, flag]),
            patch.object(Path, "is_file", is_file),
            patch.object(Path, "read_text", read_text),
            patch("subprocess.run", return_value=result) as run,
            contextlib.redirect_stdout(output),
            contextlib.redirect_stderr(output),
        ):
            try:
                runpy.run_path(str(SCRIPT), run_name="__main__")
                code = 0
            except SystemExit as error:
                code = error.code
        return code, output.getvalue(), run

    def test_success_uses_repo_managed_bun(self):
        result = subprocess.CompletedProcess([], 0, "renditions 1, scales 4, problems 0", "")
        code, output, run = self.run_status(result, CASES[0], "--validate")
        self.assertEqual(code, 0)
        self.assertEqual(run.call_count, 1)
        self.assertEqual(run.call_args.args[0][:5], ["repo", "tools", "exec", "bun", "--"])
        self.assertEqual(run.call_args.args[0][6:], ["--style", "goofy"])
        self.assertIn("renditions 1, scales 4, problems 0", output)

    def test_unfiltered_validation_keeps_manifest_strict(self):
        result = subprocess.CompletedProcess([], 0, "renditions 1, scales 4, problems 0", "")
        code, _, run = self.run_status(result, CASES[0], "--validate", selected=None)
        self.assertEqual(code, 0)
        self.assertEqual(run.call_args.args[0][6:], [])

    def test_exact_coverage(self):
        for case in CASES:
            with self.subTest(case=case["name"]):
                code, _, run = self.run_status(None, case, "--require-complete")
                self.assertEqual(code, case["exit"])
                run.assert_not_called()

    def test_failed_or_unparseable_validation_fails(self):
        for result in (subprocess.CompletedProcess([], 1, "renditions 1, scales 4, problems 1", ""), subprocess.CompletedProcess([], 0, "unexpected output", "")):
            with self.subTest(result=result):
                code, _, _ = self.run_status(result, CASES[0], "--validate")
                self.assertEqual(code, 1)


class ManifestWatchTest(unittest.TestCase):
    def test_completed_chunks_are_synced_and_retry_on_failure(self):
        watcher = SCRIPT.with_name("🧰️watch.py")
        first = SCRIPT.parent / "🔒️claims" / "goofy" / "04-humans" / "done"
        second = SCRIPT.parent / "🔒️claims" / "manga" / "03-humans" / "done"
        results = [subprocess.CompletedProcess([], 1, "", "busy"), subprocess.CompletedProcess([], 0, "synced", "")]
        output = io.StringIO()
        scans = iter([[], [first, second], [first, second]])

        def glob(_, pattern):
            return next(scans) if pattern == "🔒️claims/*/*/done" else []

        with (
            patch.object(Path, "glob", glob),
            patch("subprocess.run", side_effect=results) as run,
            patch("time.sleep", side_effect=[None, StopIteration]),
            contextlib.redirect_stdout(output),
            self.assertRaises(StopIteration),
        ):
            runpy.run_path(str(watcher), run_name="__main__")

        self.assertEqual(run.call_count, 2)
        command = run.call_args.args[0]
        self.assertEqual(command[:6], ["repo", "tools", "exec", "--light", "python", "--"])
        self.assertTrue(Path(command[6]).is_file())
        self.assertTrue((Path(command[7]) / "🗂️catalog" / "🔣️.json").is_file())
        self.assertEqual(output.getvalue().splitlines()[:3], ["MANIFEST ERROR busy", "DONE goofy 04-humans", "DONE manga 03-humans"])


class QueueClaimTest(unittest.TestCase):
    def test_explicit_and_next_claims(self):
        ticket = SCRIPT.parent
        claim = runpy.run_path(str(ticket / "🧰️queue.py"))["claim"]
        chunks = [{"id": name, "assets": [], "scales": ["50"]} for name in FIXTURE["claimChunks"]]
        generated = ticket / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as folder, patch.dict(claim.__globals__, {"HERE": Path(folder), "CHUNKS": chunks}):
            for case in FIXTURE["claims"]:
                with self.subTest(case=case):
                    output = io.StringIO()
                    with contextlib.redirect_stdout(output):
                        requested = case["requested"]
                        claim("goofy", "test-worker", *([requested] if requested else []))
                    value = output.getvalue().strip()
                    self.assertEqual(None if value == "EMPTY" else json.loads(value)["id"], case["expected"])


if __name__ == "__main__":
    unittest.main()
