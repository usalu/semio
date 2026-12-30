import contextlib
import json
from pathlib import Path
import runpy
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).parent

class Dispatch(unittest.TestCase):
    def test_exact_consumer_and_arguments(self):
        module = runpy.run_path(str(HERE / "🐍️verify-pages-candidate.py"))
        main = module["main"]
        owner = main.__globals__
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as tmp:
            root = Path(tmp)
            block, puzzle = root / "block", root / "puzzle"
            block.mkdir(); puzzle.mkdir()
            (block / ".semio-site.json").write_text("{}")
            (puzzle / ".semio-artifact.json").write_text(json.dumps({"owner": "os-dev:puzzle2d:react"}))
            origins = iter(["http://127.0.0.1:1234/", "http://127.0.0.1:5678/"])
            @contextlib.contextmanager
            def serve(_handler):
                yield next(origins)
            calls = []
            def run(args, **_kwargs):
                calls.append(args)
                return type("Result", (), {"returncode": 0})()
            args = ["verify", str(block), "--scenario", "block2d-puzzle2d", "--puzzle2d-candidate", str(puzzle), "--channel", "chrome"]
            with patch.object(sys, "argv", args), patch.dict(owner, {"serve_pages": serve}), patch.object(owner["subprocess"], "run", run):
                main()
            self.assertEqual(len(calls), 1)
            self.assertEqual(calls[0][-3:], ["http://127.0.0.1:1234/", "http://127.0.0.1:5678/", "chrome"])
            self.assertTrue(calls[0][-4].endswith("🧪️block2d-puzzle2d-mounted.ts"))

if __name__ == "__main__":
    unittest.main()
