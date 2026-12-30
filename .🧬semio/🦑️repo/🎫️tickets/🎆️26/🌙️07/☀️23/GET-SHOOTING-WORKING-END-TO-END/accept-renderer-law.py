"""🧪️ Verify that the supervised transition requires both browser gates."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from subprocess import CalledProcessError
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch
import json
import unittest

TICKET = Path(__file__).resolve().parent
SOURCE = (TICKET / "accept-renderer-cohort.py").read_text()

class AcceptanceLaw(unittest.TestCase):
    def run_case(self, layer_failure=False, normal_failure=False):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
            root = Path(folder); generated = root / "🗑️generated"; generated.mkdir()
            candidate = generated / "p"; candidate.mkdir()
            (candidate / ".semio-site.json").write_text("receipt")
            (generated / "renderer-stage.json").write_text(json.dumps({"receiptSha256": "pin"}))
            installed = []
            def run(command):
                if layer_failure: raise CalledProcessError(1, command)
            def accept(args):
                if normal_failure: raise ValueError("normal acceptance failed")
                return "pin"
            def load(path):
                name = Path(path).name
                if name == "release-after-native.py": return {"sha": lambda path: "pin" if path.name == ".semio-site.json" else "checkpoint", "verify_stage_inputs": lambda *args: None, "run": run, "BROWSER": [], "PYTHON": []}
                if name == "stage-accessibility-update.py": return {"WORKSPACE": root, "SIBLING": root, "CORE": root / "core"}
                if name == "accept-startup-update.py": return {"main": accept}
                if name == "install-accepted-pages.py": return {"main": lambda args, **kwargs: installed.append((args, kwargs))}
                raise AssertionError(name)
            with patch("runpy.run_path", side_effect=load), patch("sys.argv", ["accept-renderer-cohort.py", "--install"]), redirect_stdout(StringIO()):
                if layer_failure or normal_failure:
                    with self.assertRaises(ValueError): exec(compile(SOURCE, str(root / "accept-renderer-cohort.py"), "exec"), {"__file__": str(root / "accept-renderer-cohort.py")})
                else:
                    exec(compile(SOURCE, str(root / "accept-renderer-cohort.py"), "exec"), {"__file__": str(root / "accept-renderer-cohort.py")})
            return installed

    def test_refuses_install_after_either_failure(self):
        self.assertEqual(self.run_case(layer_failure=True), [])
        self.assertEqual(self.run_case(normal_failure=True), [])

    def test_install_uses_accepted_receipt_and_prior(self):
        calls = self.run_case()
        self.assertEqual(len(calls), 1)
        args, keywords = calls[0]
        self.assertEqual(args[args.index("--candidate-sha256") + 1], "pin")
        self.assertEqual(args[args.index("--prior-sha256") + 1], "a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673")
        self.assertEqual(keywords["accepted_run"]["receiptSha256"], "pin")

if __name__ == "__main__": unittest.main()
